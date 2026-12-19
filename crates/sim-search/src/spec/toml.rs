//! TOML 子集解析器與 `ExperimentSpec` 建構（零外部依賴）。

use std::fmt;

use sim_core::params::WindowKind;

use super::{
    ExperimentSpec, GeometrySpec, SchemeKind, SpecError, Stage1Spec, Stage2Spec,
    SPEC_SCHEMA_VERSION,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecLoadError {
    /// 檔案讀取失敗。
    Io(String),
    /// 語法解析失敗（1-based 行號）。
    Parse {
        /// 出錯行號（1-based）。
        line: usize,
        /// 人類可讀原因。
        message: String,
    },
    /// 規格語意驗證失敗（欄位路徑 + 原因）。
    Validation(String),
}

impl fmt::Display for SpecLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(f, "spec io error: {message}"),
            Self::Parse { line, message } => {
                write!(f, "spec parse error at line {line}: {message}")
            }
            Self::Validation(message) => write!(f, "spec validation error: {message}"),
        }
    }
}

impl std::error::Error for SpecLoadError {}

/// 實驗設定檔載入器抽象：把「文字內容」轉成可驗證的 ExperimentSpec。
///
/// 刻意把 I/O 與規格格式解耦：
/// - 本票 Priority 1 實作零依賴 `TomlSubsetLoader`；
/// - 未來 v0.2 若換官方 `toml`/`serde` 或 Web Playground JSON 載入器，
///   只需新增 trait 實作，執行引擎與 CLI 完全不必改。
pub trait ExperimentSpecLoader {
    /// 由設定檔原文載入並驗證 ExperimentSpec。
    fn load_str(&self, content: &str) -> Result<ExperimentSpec, SpecLoadError>;

    /// 由檔案路徑載入，並回傳 (spec, 原文字串) 供呼叫端計算 `spec_sha256`。
    fn load_file(&self, path: &std::path::Path) -> Result<(ExperimentSpec, String), SpecLoadError> {
        let content = std::fs::read_to_string(path)
            .map_err(|error| SpecLoadError::Io(format!("{}: {error}", path.display())))?;
        let spec = self.load_str(&content)?;
        Ok((spec, content))
    }
}

// =============================================================================
// TOML 子集解析器（零外部依賴；Priority 1）
// =============================================================================

/// TOML 值（本子集支援的五種型別）。
#[derive(Debug, Clone, PartialEq)]
pub enum TomlValue {
    /// 雙引號字串。
    Str(String),
    /// 64-bit 有號整數。
    Integer(i64),
    /// FP64 浮點。
    Float(f64),
    /// 布林。
    Bool(bool),
    /// 陣列（元素可為上述任一型別；由建構器檢查同質性）。
    Array(Vec<TomlValue>),
}

/// 帶行號的 TOML 條目（完整鍵名 = `section.key`）。
#[derive(Debug, Clone, PartialEq)]
pub struct TomlEntry {
    /// 完整鍵名。
    pub key: String,
    /// 解析後的值。
    pub value: TomlValue,
    /// 1-based 行號。
    pub line: usize,
}

/// 解析後的 TOML 文件（保序）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TomlDocument {
    entries: Vec<TomlEntry>,
}

impl TomlDocument {
    /// 取得完整鍵名的條目。
    pub fn entry(&self, key: &str) -> Option<&TomlEntry> {
        self.entries.iter().find(|entry| entry.key == key)
    }

    /// 全部條目（保序）。
    pub fn entries(&self) -> &[TomlEntry] {
        &self.entries
    }
}

/// 去掉字串外的 `#` 註解（回傳該行有效內容）。
fn toml_strip_comment(line: &str, line_number: usize) -> Result<String, SpecLoadError> {
    let mut out = String::with_capacity(line.len());
    let mut in_string = false;
    let mut escaped = false;
    for ch in line.chars() {
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_string = true;
                out.push(ch);
            }
            '#' => break,
            _ => out.push(ch),
        }
    }
    if in_string {
        return Err(toml_parse_error(line_number, "unterminated string"));
    }
    Ok(out)
}

fn toml_parse_error(line: usize, message: impl Into<String>) -> SpecLoadError {
    SpecLoadError::Parse {
        line,
        message: message.into(),
    }
}

fn toml_find_unquoted(
    text: &str,
    needle: char,
    line_number: usize,
) -> Result<Option<usize>, SpecLoadError> {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in text.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
        } else if ch == needle {
            return Ok(Some(index));
        }
    }
    if in_string {
        return Err(toml_parse_error(line_number, "unterminated string"));
    }
    Ok(None)
}

/// 把 `[a, b, [c, d]]` 這類陣列文字切成元素文字（保留巢狀括號）。
fn toml_split_array_elements(body: &str, line_number: usize) -> Result<Vec<String>, SpecLoadError> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for ch in body.chars() {
        if in_string {
            current.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => {
                in_string = true;
                current.push(ch);
            }
            '[' => {
                depth += 1;
                current.push(ch);
            }
            ']' => {
                if depth == 0 {
                    return Err(toml_parse_error(line_number, "unbalanced ']' inside array"));
                }
                depth -= 1;
                current.push(ch);
            }
            ',' => {
                if depth == 0 {
                    parts.push(current.trim().to_string());
                    current.clear();
                } else {
                    current.push(ch);
                }
            }
            _ => current.push(ch),
        }
    }
    if in_string {
        return Err(toml_parse_error(line_number, "unterminated string"));
    }
    if depth != 0 {
        return Err(toml_parse_error(line_number, "unbalanced '[' inside array"));
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    Ok(parts)
}

fn toml_parse_string(text: &str, line_number: usize) -> Result<(String, &str), SpecLoadError> {
    debug_assert!(text.starts_with('"'));
    let mut out = String::new();
    let mut escaped = false;
    for (offset, ch) in text.char_indices().skip(1) {
        if escaped {
            match ch {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => {
                    return Err(toml_parse_error(
                        line_number,
                        format!("unsupported escape '\\{other}'"),
                    ))
                }
            }
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' => {
                let rest_start = offset + 1;
                return Ok((out, &text[rest_start..]));
            }
            other => out.push(other),
        }
    }
    Err(toml_parse_error(line_number, "unterminated string"))
}

fn toml_parse_value(text: &str, line_number: usize) -> Result<(TomlValue, &str), SpecLoadError> {
    let text = text.trim_start();
    if text.is_empty() {
        return Err(toml_parse_error(line_number, "missing value"));
    }
    if text.starts_with('"') {
        let (value, rest) = toml_parse_string(text, line_number)?;
        return Ok((TomlValue::Str(value), rest));
    }
    if text.starts_with('[') {
        let mut depth = 0usize;
        let mut in_string = false;
        let mut escaped = false;
        let mut end = None;
        for (offset, ch) in text.char_indices() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_string = false;
                }
                continue;
            }
            match ch {
                '"' => in_string = true,
                '[' => depth += 1,
                ']' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        end = Some(offset);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            return Err(toml_parse_error(line_number, "unterminated array"));
        };
        let body = &text[1..end];
        let mut values = Vec::new();
        for element in toml_split_array_elements(body, line_number)? {
            if element.is_empty() {
                return Err(toml_parse_error(line_number, "empty array element"));
            }
            let (value, rest) = toml_parse_value(&element, line_number)?;
            if !rest.trim().is_empty() {
                return Err(toml_parse_error(
                    line_number,
                    format!("trailing characters after array element: '{}'", rest.trim()),
                ));
            }
            values.push(value);
        }
        return Ok((TomlValue::Array(values), &text[end + 1..]));
    }
    let end = text
        .char_indices()
        .find(|(_, ch)| ch.is_whitespace() || *ch == ',')
        .map(|(offset, _)| offset)
        .unwrap_or(text.len());
    let token = &text[..end];
    let rest = &text[end..];
    if token == "true" {
        return Ok((TomlValue::Bool(true), rest));
    }
    if token == "false" {
        return Ok((TomlValue::Bool(false), rest));
    }
    if let Ok(integer) = token.parse::<i64>() {
        return Ok((TomlValue::Integer(integer), rest));
    }
    if let Ok(float) = token.parse::<f64>() {
        if !float.is_finite() {
            return Err(toml_parse_error(
                line_number,
                format!("non-finite float '{token}' is not allowed"),
            ));
        }
        return Ok((TomlValue::Float(float), rest));
    }
    Err(toml_parse_error(
        line_number,
        format!("invalid value '{token}'"),
    ))
}

fn toml_valid_bare_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// 解析標準 TOML 子集（平坦分節）。
/// 忽略字串內容的方括號深度（用於多行陣列續行）。
fn toml_bracket_depth(text: &str, _line_number: usize) -> Result<i64, SpecLoadError> {
    let mut depth = 0i64;
    let mut in_string = false;
    let mut escaped = false;
    for ch in text.chars() {
        match ch {
            '"' if !escaped => in_string = !in_string,
            '[' if !in_string => depth += 1,
            ']' if !in_string => depth -= 1,
            _ => {}
        }
        escaped = ch == '\\' && !escaped;
    }
    Ok(depth)
}

/// 把 `key = [ ... ]` 的跨行陣列合併為單一邏輯行（保留起始行號）。
fn join_multiline_arrays(text: &str) -> Result<Vec<(usize, String)>, SpecLoadError> {
    let raw: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < raw.len() {
        let start = index + 1;
        let mut buffer = toml_strip_comment(raw[index], start)?;
        let mut depth = toml_bracket_depth(&buffer, start)?;
        while depth > 0 {
            index += 1;
            if index >= raw.len() {
                return Err(toml_parse_error(start, "unterminated array"));
            }
            let next = toml_strip_comment(raw[index], index + 1)?;
            buffer.push('\n');
            buffer.push_str(&next);
            depth += toml_bracket_depth(&next, index + 1)?;
            if depth < 0 {
                return Err(toml_parse_error(index + 1, "unexpected ']'"));
            }
        }
        out.push((start, buffer));
        index += 1;
    }
    Ok(out)
}

pub fn parse_toml(text: &str) -> Result<TomlDocument, SpecLoadError> {
    let mut entries: Vec<TomlEntry> = Vec::new();
    let mut section = String::new();
    let mut seen_sections: Vec<String> = Vec::new();
    let mut seen_keys: Vec<String> = Vec::new();
    for (line_number, stripped) in join_multiline_arrays(text)? {
        let trimmed = stripped.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.starts_with('[') {
            if !trimmed.ends_with(']') {
                return Err(toml_parse_error(line_number, "unterminated section header"));
            }
            let name = trimmed[1..trimmed.len() - 1].trim();
            if !toml_valid_bare_key(name) {
                return Err(toml_parse_error(
                    line_number,
                    format!("invalid section name '[{name}]'"),
                ));
            }
            if seen_sections.iter().any(|existing| existing == name) {
                return Err(toml_parse_error(
                    line_number,
                    format!("duplicate section '[{name}]'"),
                ));
            }
            seen_sections.push(name.to_string());
            section = name.to_string();
            continue;
        }
        let Some(equal) = toml_find_unquoted(trimmed, '=', line_number)? else {
            return Err(toml_parse_error(line_number, "expected 'key = value'"));
        };
        let key = trimmed[..equal].trim();
        if !toml_valid_bare_key(key) {
            return Err(toml_parse_error(
                line_number,
                format!("invalid key '{key}'"),
            ));
        }
        let full_key = if section.is_empty() {
            key.to_string()
        } else {
            format!("{section}.{key}")
        };
        if seen_keys.contains(&full_key) {
            return Err(toml_parse_error(
                line_number,
                format!("duplicate key '{full_key}'"),
            ));
        }
        seen_keys.push(full_key.clone());
        let (value, rest) = toml_parse_value(trimmed[equal + 1..].trim(), line_number)?;
        if !rest.trim().is_empty() {
            return Err(toml_parse_error(
                line_number,
                format!("trailing characters after '{full_key}': '{}'", rest.trim()),
            ));
        }
        entries.push(TomlEntry {
            key: full_key,
            value,
            line: line_number,
        });
    }
    Ok(TomlDocument { entries })
}

fn map_validation(error: SpecError) -> SpecLoadError {
    SpecLoadError::Validation(format!("{}: {}", error.field, error.message))
}

// =============================================================================
// ExperimentSpec 建構器（純資料 -> 規格；缺欄位／型別錯誤附行號）
// =============================================================================

/// 已知欄位（未知欄位一律拒絕，避免打字錯誤被靜默忽略）。
const KNOWN_KEYS: &[&str] = &[
    "experiment.kind",
    "experiment.name",
    "experiment.description",
    "experiment.seed",
    "geometry.r_par_cut",
    "geometry.a_tau",
    "geometry.window_kinds",
    "geometry.w0_min",
    "geometry.w0_max",
    "geometry.w0_steps",
    "geometry.sigma_w_values",
    "stage1_geom_dsi.enabled",
    "stage1_geom_dsi.n_scales",
    "stage1_geom_dsi.m_phason",
    "stage1_geom_dsi.phason_radius",
    "stage1_geom_dsi.pruning_mode",
    "stage2_spectrum.enabled",
    "stage2_spectrum.schemes",
    "stage2_spectrum.kappa_perp_values",
    "stage2_spectrum.lambda",
    "stage2_spectrum.dirac_mass_m0",
    "stage2_spectrum.n_scales_2a",
    "stage2_spectrum.m_phason_2a",
    "stage2_spectrum.top_k_window_kinds",
    "stage2_spectrum.top_k_per_window",
    "stage2_spectrum.canonical_w0",
    "stage2_spectrum.canonical_controls",
    "stage2_spectrum.stratified_slices",
    "stage2_spectrum.stratified_per_slice",
    "stage2_spectrum.refined_top_n",
    "stage2_spectrum.refined_m_phason",
    "stage2_spectrum.refine_a1_over_mean_below",
    "stage2_spectrum.pruning_mode",
    "stage2_photon.enable_g5",
    "stage2_photon.g5_a1_over_mean_below",
    "stage2_photon.g5_top_n",
    "stage2_photon.g5_max_candidates",
    "stage2_photon.g5_seed",
    "stage2_photon.enable_caliper",
    "stage2_photon.caliper_r_win",
    "stage2_photon.caliper_n_half",
    "stage2_photon.caliper_max_candidates",
    "stage2_photon.caliper_m_gamma_below",
    "stage2_photon.caliper_control_kappa",
];

pub(crate) fn require_toml<'a>(
    doc: &'a TomlDocument,
    key: &str,
) -> Result<&'a TomlEntry, SpecLoadError> {
    doc.entry(key).ok_or_else(|| {
        SpecLoadError::Validation(format!(
            "{key}: missing required field (add it to the experiment .toml)"
        ))
    })
}

pub(crate) fn wrong_toml_type(entry: &TomlEntry, expected: &str) -> SpecLoadError {
    SpecLoadError::Validation(format!(
        "{}: line {}: expected {expected}",
        entry.key, entry.line
    ))
}

pub(crate) fn as_f64(doc: &TomlDocument, key: &str) -> Result<f64, SpecLoadError> {
    let entry = require_toml(doc, key)?;
    match entry.value {
        TomlValue::Float(value) => Ok(value),
        TomlValue::Integer(value) => Ok(value as f64),
        _ => Err(wrong_toml_type(entry, "a number")),
    }
}

pub(crate) fn as_usize(doc: &TomlDocument, key: &str) -> Result<usize, SpecLoadError> {
    let entry = require_toml(doc, key)?;
    match entry.value {
        TomlValue::Integer(value) if value >= 0 => Ok(value as usize),
        TomlValue::Integer(_) => Err(SpecLoadError::Validation(format!(
            "{}: line {}: must be a non-negative integer",
            entry.key, entry.line
        ))),
        _ => Err(wrong_toml_type(entry, "an integer")),
    }
}

pub(crate) fn as_u64(doc: &TomlDocument, key: &str) -> Result<u64, SpecLoadError> {
    let entry = require_toml(doc, key)?;
    match entry.value {
        TomlValue::Integer(value) if value >= 0 => Ok(value as u64),
        TomlValue::Integer(_) => Err(SpecLoadError::Validation(format!(
            "{}: line {}: must be a non-negative integer",
            entry.key, entry.line
        ))),
        _ => Err(wrong_toml_type(entry, "an integer")),
    }
}

pub(crate) fn as_bool(doc: &TomlDocument, key: &str) -> Result<bool, SpecLoadError> {
    let entry = require_toml(doc, key)?;
    match entry.value {
        TomlValue::Bool(value) => Ok(value),
        _ => Err(wrong_toml_type(entry, "a boolean")),
    }
}

pub(crate) fn as_str(doc: &TomlDocument, key: &str) -> Result<String, SpecLoadError> {
    let entry = require_toml(doc, key)?;
    match &entry.value {
        TomlValue::Str(value) => Ok(value.clone()),
        _ => Err(wrong_toml_type(entry, "a string")),
    }
}

pub(crate) fn optional_str(doc: &TomlDocument, key: &str) -> Result<Option<String>, SpecLoadError> {
    match doc.entry(key) {
        None => Ok(None),
        Some(_) => as_str(doc, key).map(Some),
    }
}

pub(crate) fn optional_f64(doc: &TomlDocument, key: &str) -> Result<Option<f64>, SpecLoadError> {
    match doc.entry(key) {
        None => Ok(None),
        Some(_) => as_f64(doc, key).map(Some),
    }
}

pub(crate) fn as_array<'a>(
    doc: &'a TomlDocument,
    key: &str,
) -> Result<&'a [TomlValue], SpecLoadError> {
    let entry = require_toml(doc, key)?;
    match &entry.value {
        TomlValue::Array(values) => Ok(values),
        _ => Err(wrong_toml_type(entry, "an array")),
    }
}

pub(crate) fn window_kind_from_name(
    entry: &TomlEntry,
    name: &str,
) -> Result<WindowKind, SpecLoadError> {
    match name {
        "HardStep" => Ok(WindowKind::HardStep),
        "SmoothCos2" => Ok(WindowKind::SmoothCos2),
        "SmoothCos4" => Ok(WindowKind::SmoothCos4),
        "SmoothGaussian" => Ok(WindowKind::SmoothGaussian),
        other => Err(SpecLoadError::Validation(format!(
            "{}: line {}: unknown window kind '{other}' (allowed: HardStep, SmoothCos2, SmoothCos4, SmoothGaussian)",
            entry.key, entry.line
        ))),
    }
}

pub(crate) fn window_kind_array(
    doc: &TomlDocument,
    key: &str,
) -> Result<Vec<WindowKind>, SpecLoadError> {
    let entry = require_toml(doc, key)?;
    let values = as_array(doc, key)?;
    let mut kinds = Vec::with_capacity(values.len());
    for value in values {
        match value {
            TomlValue::Str(name) => kinds.push(window_kind_from_name(entry, name)?),
            _ => return Err(wrong_toml_type(entry, "an array of window-kind strings")),
        }
    }
    Ok(kinds)
}

pub(crate) fn scheme_array(
    doc: &TomlDocument,
    key: &str,
) -> Result<Vec<SchemeKind>, SpecLoadError> {
    let entry = require_toml(doc, key)?;
    let values = as_array(doc, key)?;
    let mut schemes = Vec::with_capacity(values.len());
    for value in values {
        match value {
            TomlValue::Str(name) => match name.as_str() {
                "SchemeB" => schemes.push(SchemeKind::SchemeB),
                "SchemeA" => schemes.push(SchemeKind::SchemeA),
                other => {
                    return Err(SpecLoadError::Validation(format!(
                        "{}: line {}: unknown scheme '{other}' (allowed: SchemeB, SchemeA)",
                        entry.key, entry.line
                    )))
                }
            },
            _ => return Err(wrong_toml_type(entry, "an array of scheme strings")),
        }
    }
    Ok(schemes)
}

pub(crate) fn f64_array(doc: &TomlDocument, key: &str) -> Result<Vec<f64>, SpecLoadError> {
    let entry = require_toml(doc, key)?;
    let values = as_array(doc, key)?;
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        match value {
            TomlValue::Float(number) => out.push(*number),
            TomlValue::Integer(number) => out.push(*number as f64),
            _ => return Err(wrong_toml_type(entry, "an array of numbers")),
        }
    }
    Ok(out)
}

/// 把解析後的 TOML 文件建成並驗證 ExperimentSpec。
pub fn build_experiment_spec(doc: &TomlDocument) -> Result<ExperimentSpec, SpecLoadError> {
    for entry in doc.entries() {
        if !KNOWN_KEYS.contains(&entry.key.as_str()) {
            return Err(SpecLoadError::Validation(format!(
                "{}: line {}: unknown field",
                entry.key, entry.line
            )));
        }
    }
    if let Some(entry) = doc.entry("experiment.kind") {
        let kind = match &entry.value {
            TomlValue::Str(value) => value.clone(),
            _ => {
                return Err(SpecLoadError::Validation(format!(
                    "experiment.kind: line {}: expected string",
                    entry.line
                )))
            }
        };
        if kind != "c1" {
            return Err(SpecLoadError::Validation(format!(
                "experiment.kind: line {}: load_str only accepts kind='c1' (use load_suite_str for '{kind}')",
                entry.line
            )));
        }
    }
    let name = as_str(doc, "experiment.name")?;
    let description = optional_str(doc, "experiment.description")?.unwrap_or_default();
    let seed = as_u64(doc, "experiment.seed")?;
    let geometry = GeometrySpec {
        r_par_cut: as_f64(doc, "geometry.r_par_cut")?,
        a_tau: as_f64(doc, "geometry.a_tau")?,
        window_kinds: window_kind_array(doc, "geometry.window_kinds")?,
        w0_min: as_f64(doc, "geometry.w0_min")?,
        w0_max: as_f64(doc, "geometry.w0_max")?,
        w0_steps: as_usize(doc, "geometry.w0_steps")?,
        sigma_w_values: f64_array(doc, "geometry.sigma_w_values")?,
    };
    let stage1 = Stage1Spec {
        enabled: as_bool(doc, "stage1_geom_dsi.enabled")?,
        n_scales: as_usize(doc, "stage1_geom_dsi.n_scales")?,
        m_phason: as_usize(doc, "stage1_geom_dsi.m_phason")?,
        phason_radius: as_f64(doc, "stage1_geom_dsi.phason_radius")?,
        pruning_mode: as_str(doc, "stage1_geom_dsi.pruning_mode")?,
    };
    let stage2 = Stage2Spec {
        enabled: as_bool(doc, "stage2_spectrum.enabled")?,
        schemes: scheme_array(doc, "stage2_spectrum.schemes")?,
        kappa_perp_values: f64_array(doc, "stage2_spectrum.kappa_perp_values")?,
        lambda: as_f64(doc, "stage2_spectrum.lambda")?,
        dirac_mass_m0: optional_f64(doc, "stage2_spectrum.dirac_mass_m0")?
            .unwrap_or(sim_fields::dirac::DIRAC_MASS_M0),
        n_scales_2a: as_usize(doc, "stage2_spectrum.n_scales_2a")?,
        m_phason_2a: as_usize(doc, "stage2_spectrum.m_phason_2a")?,
        top_k_window_kinds: window_kind_array(doc, "stage2_spectrum.top_k_window_kinds")?,
        top_k_per_window: as_usize(doc, "stage2_spectrum.top_k_per_window")?,
        canonical_w0: as_f64(doc, "stage2_spectrum.canonical_w0")?,
        canonical_controls: window_kind_array(doc, "stage2_spectrum.canonical_controls")?,
        stratified_slices: as_usize(doc, "stage2_spectrum.stratified_slices")?,
        stratified_per_slice: as_usize(doc, "stage2_spectrum.stratified_per_slice")?,
        refined_top_n: as_usize(doc, "stage2_spectrum.refined_top_n")?,
        refined_m_phason: as_usize(doc, "stage2_spectrum.refined_m_phason")?,
        refine_a1_over_mean_below: as_f64(doc, "stage2_spectrum.refine_a1_over_mean_below")?,
        g5_enabled: as_bool(doc, "stage2_photon.enable_g5")?,
        g5_a1_over_mean_below: as_f64(doc, "stage2_photon.g5_a1_over_mean_below")?,
        g5_top_n: as_usize(doc, "stage2_photon.g5_top_n")?,
        g5_max_candidates: as_usize(doc, "stage2_photon.g5_max_candidates")?,
        g5_seed: as_u64(doc, "stage2_photon.g5_seed")?,
        caliper_enabled: as_bool(doc, "stage2_photon.enable_caliper")?,
        caliper_r_win: as_f64(doc, "stage2_photon.caliper_r_win")?,
        caliper_n_half: as_usize(doc, "stage2_photon.caliper_n_half")?,
        caliper_max_candidates: as_usize(doc, "stage2_photon.caliper_max_candidates")?,
        caliper_m_gamma_below: as_f64(doc, "stage2_photon.caliper_m_gamma_below")?,
        caliper_control_kappa: as_f64(doc, "stage2_photon.caliper_control_kappa")?,
        pruning_mode: as_str(doc, "stage2_spectrum.pruning_mode")?,
    };
    let spec = ExperimentSpec {
        schema_version: SPEC_SCHEMA_VERSION.to_string(),
        name,
        description,
        seed,
        geometry,
        stage1,
        stage2,
    };
    spec.validate().map_err(map_validation)?;
    Ok(spec)
}
