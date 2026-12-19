//! E8SIM-10B：\`ExperimentSpec\`（實驗即資料）純資料結構、驗證與確定性網格推導。
//!
//! 設計紅線（TA 架構校正「實驗即資料」）：本模組**不得**出現任何單一實驗的
//! 掃描盒數值或選點配額；所有 \`w0\` 範圍／點數、\`sigma_w\` 清單、\`kappa_perp\` 清單、
//! 取樣數與配額一律由 \`.toml\` 實驗設定檔載入後填入欄位。
//!
//! 本模組只做三件事：
//! 1. 定義通用 \`ExperimentSpec\` 資料形狀（純資料，零 I/O、零 serde）；
//! 2. 驗證欄位（必填、範圍、互斥）並回報可追溯錯誤；
//! 3. 由 spec 推導確定性網格：\`w0\` 均勻格點（canonical 精確對齊）、
//!    SmoothGaussian 的 \`(sigma_w, w_cut)\` 去重、Stage 1 候選清單與幾何分組數。
//!
//! 輸入 I/O 抽象（TA 定案）：本模組同時提供 \`ExperimentSpecLoader\` trait 與
//! Priority 1 的零依賴 \`TomlSubsetLoader\`（標準 TOML 子集）；\`sim-cli\` 只依賴
//! trait 與 loader，未來換 JSON／Web Playground 載入器時引擎與 CLI 皆不必改。

use std::collections::HashSet;
use std::fmt;

use sim_core::params::{
    GeomKnobVector, WindowKind, SMOOTH_GAUSSIAN_MAX_SIGMA, SMOOTH_GAUSSIAN_MAX_WCUT,
};

use crate::dsi::DsiConfig;
use crate::pipeline::DsiCandidate;

/// 實驗設定檔 schema 版本（\`.toml\` 的 \`schema_version\` 欄位）。
pub const SPEC_SCHEMA_VERSION: &str = "e8spec/v1";

/// 實驗規格驗證錯誤（可追溯欄位名；不 panic、不靜默預設）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecError {
    /// 出錯欄位（以 \`\` 分節的完整鍵名，如 \`stage2.kappa_perp_values\`）。
    pub field: String,
    /// 人類可讀原因。
    pub message: String,
}

impl SpecError {
    /// 建立驗證錯誤。
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "spec field '{}': {}", self.field, self.message)
    }
}

impl std::error::Error for SpecError {}

/// 加權方案（方案 B 為主路徑、方案 A 為對照；方案 X 禁止）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SchemeKind {
    /// 方案 B：內空間束縛勢牆 \`V_perp·β\`。
    SchemeB = 0,
    /// 方案 A：共形測度加權（獨立對照路徑）。
    SchemeA = 1,
}

impl SchemeKind {
    /// 穩定字串（meta／報表用）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SchemeB => "SchemeB",
            Self::SchemeA => "SchemeA",
        }
    }
}

/// 幾何掃描盒（完全由 spec 檔填入，不含任何預設魔數）。
#[derive(Debug, Clone, PartialEq)]
pub struct GeometrySpec {
    /// 平行空間截斷半徑（腔體大小）。
    pub r_par_cut: f64,
    /// 離散時間鏈間距。
    pub a_tau: f64,
    /// 視窗形態清單（順序決定 Stage 1 候選編號）。
    pub window_kinds: Vec<WindowKind>,
    /// \`w0\` 起點。
    pub w0_min: f64,
    /// \`w0\` 終點。
    pub w0_max: f64,
    /// \`w0\` 均勻格點數（含兩端）。
    pub w0_steps: usize,
    /// \`sigma_w\` 清單（僅 SmoothGaussian 使用）。
    pub sigma_w_values: Vec<f64>,
}

/// Stage 1（幾何 DSI）規格。
#[derive(Debug, Clone, PartialEq)]
pub struct Stage1Spec {
    /// 是否啟用。
    pub enabled: bool,
    /// 一個 Pisot 週期內的縮放取樣數 \`N_s\`。
    pub n_scales: usize,
    /// 每個縮放點的相子取樣數 \`M_ph\`。
    pub m_phason: usize,
    /// 相子球半徑。
    pub phason_radius: f64,
    /// 剪枝模式宣告（\`unpruned_sweep\` 或 \`explicit_bounds\`，原樣寫入 meta）。
    pub pruning_mode: String,
}

/// Stage 2（Dirac 頻譜／光子漏斗）規格。
#[derive(Debug, Clone, PartialEq)]
pub struct Stage2Spec {
    /// 是否啟用。
    pub enabled: bool,
    /// 要跑的加權方案（順序固定；方案 B 為主路徑）。
    pub schemes: Vec<SchemeKind>,
    /// 方案 B 的 \`kappa_perp\` 清單。
    pub kappa_perp_values: Vec<f64>,
    /// 譜作用量密度的譜尺度 \`Lambda\`。
    pub lambda: f64,
    /// Dirac 質量 m0（預設 `DIRAC_MASS_M0`；以 wall 偏移實作）。
    pub dirac_mass_m0: f64,
    /// Stage 2A 縮放取樣數 \`N_s_2a\`（半開 \`0..N\`）。
    pub n_scales_2a: usize,
    /// Stage 2A 相子取樣數 \`M_ph_2a\`（取前 \`M\` 組非原點偏移）。
    pub m_phason_2a: usize,
    /// 需要 Top-K 選點的分窗清單。
    pub top_k_window_kinds: Vec<WindowKind>,
    /// 每個分窗取前 K 名（依 Stage 1 \`dsi_amp\` 由低到高）。
    pub top_k_per_window: usize,
    /// 正典對照的 \`w0\`（必須落在 \`w0\` 格點上）。
    pub canonical_w0: f64,
    /// 正典對照的視窗形態清單。
    pub canonical_controls: Vec<WindowKind>,
    /// 分層掃描的 \`w0\` 切片數。
    pub stratified_slices: usize,
    /// 每切片取幾個方向（1 = 只取最低；2 = 最低與最高）。
    pub stratified_per_slice: usize,
    /// Top-5 高解析複核名額。
    pub refined_top_n: usize,
    /// 高解析複核的相子取樣數。
    pub refined_m_phason: usize,
    /// 進入高解析複核的 \`A1/mean\` 門檻。
    pub refine_a1_over_mean_below: f64,
    /// 是否啟用 G5 光子零質量層。
    pub g5_enabled: bool,
    /// G5 選點的 \`A1/mean\` 門檻。
    pub g5_a1_over_mean_below: f64,
    /// G5 Top-N 名額。
    pub g5_top_n: usize,
    /// G5 候選上限。
    pub g5_max_candidates: usize,
    /// G5 純規範 Duhamel 固定種子。
    pub g5_seed: u64,
    /// 是否啟用 4D 光子卡尺層。
    pub caliper_enabled: bool,
    /// 卡尺場窗半徑 \`r_win\`（\`active_rows\` 嚴格跟隨）。
    pub caliper_r_win: f64,
    /// 卡尺 Matsubara 半頻數 \`n_half\`。
    pub caliper_n_half: usize,
    /// 卡尺候選上限（幸存點）。
    pub caliper_max_candidates: usize,
    /// 卡尺 \`m_gamma\` 門檻（低於此值才進入卡尺層）。
    pub caliper_m_gamma_below: f64,
    /// 正典對照使用的 \`kappa_perp\`。
    pub caliper_control_kappa: f64,
    /// Stage 2 產物的剪枝模式宣告（\`unpruned_sweep\` 或 \`explicit_bounds\`，原樣寫入 meta）。
    pub pruning_mode: String,
}

/// 完整實驗規格（\`.toml\` 的純資料映射）。
#[derive(Debug, Clone, PartialEq)]
pub struct ExperimentSpec {
    /// schema 版本。
    pub schema_version: String,
    /// 實驗名稱。
    pub name: String,
    /// 實驗描述。
    pub description: String,
    /// 隨機種子（本管線目前僅記錄，不影響確定性物理路徑）。
    pub seed: u64,
    /// 幾何掃描盒。
    pub geometry: GeometrySpec,
    /// Stage 1 規格。
    pub stage1: Stage1Spec,
    /// Stage 2 規格。
    pub stage2: Stage2Spec,
}

impl ExperimentSpec {
    /// 驗證所有必填欄位與範圍（唯一驗證入口）。
    pub fn validate(&self) -> Result<(), SpecError> {
        if self.schema_version != SPEC_SCHEMA_VERSION {
            return Err(SpecError::new(
                "schema_version",
                format!("must be '{SPEC_SCHEMA_VERSION}'"),
            ));
        }
        if self.name.trim().is_empty() {
            return Err(SpecError::new("experiment.name", "must not be empty"));
        }
        self.validate_geometry()?;
        self.validate_stage1()?;
        self.validate_stage2()?;
        Ok(())
    }

    fn validate_geometry(&self) -> Result<(), SpecError> {
        let geometry = &self.geometry;
        if !(geometry.r_par_cut.is_finite() && geometry.r_par_cut > 3.0) {
            return Err(SpecError::new(
                "geometry.r_par_cut",
                "must be finite and > 3.0 (interior buffer)",
            ));
        }
        if !(geometry.a_tau.is_finite() && geometry.a_tau > 0.0) {
            return Err(SpecError::new(
                "geometry.a_tau",
                "must be finite and positive",
            ));
        }
        if geometry.window_kinds.is_empty() {
            return Err(SpecError::new(
                "geometry.window_kinds",
                "must contain at least one window kind",
            ));
        }
        let mut kinds: Vec<WindowKind> = Vec::new();
        for kind in &geometry.window_kinds {
            if kinds.contains(kind) {
                return Err(SpecError::new(
                    "geometry.window_kinds",
                    "duplicate window kind",
                ));
            }
            kinds.push(*kind);
        }
        if !(geometry.w0_min.is_finite() && geometry.w0_min > 0.0) {
            return Err(SpecError::new(
                "geometry.w0_min",
                "must be finite and positive",
            ));
        }
        if geometry.w0_steps == 1 {
            if !(geometry.w0_max.is_finite() && geometry.w0_max == geometry.w0_min) {
                return Err(SpecError::new(
                    "geometry.w0_max",
                    "single-point scan requires w0_max == w0_min",
                ));
            }
        } else {
            if !(geometry.w0_max.is_finite() && geometry.w0_max > geometry.w0_min) {
                return Err(SpecError::new(
                    "geometry.w0_max",
                    "must be finite and greater than w0_min",
                ));
            }
            if geometry.w0_steps < 2 {
                return Err(SpecError::new(
                    "geometry.w0_steps",
                    "must be >= 2 (inclusive endpoints)",
                ));
            }
        }
        if kinds.contains(&WindowKind::SmoothGaussian) {
            if geometry.sigma_w_values.is_empty() {
                return Err(SpecError::new(
                    "geometry.sigma_w_values",
                    "required when SmoothGaussian is scanned",
                ));
            }
            for &sigma in &geometry.sigma_w_values {
                if !(sigma.is_finite() && sigma > 0.0) {
                    return Err(SpecError::new(
                        "geometry.sigma_w_values",
                        "every sigma_w must be finite and positive",
                    ));
                }
                if sigma > SMOOTH_GAUSSIAN_MAX_SIGMA {
                    return Err(SpecError::new(
                        "geometry.sigma_w_values",
                        "sigma_w exceeds the SmoothGaussian guardrail",
                    ));
                }
                if 4.0 * sigma > SMOOTH_GAUSSIAN_MAX_WCUT {
                    return Err(SpecError::new(
                        "geometry.sigma_w_values",
                        "4 * sigma_w exceeds the SmoothGaussian cutoff guardrail",
                    ));
                }
            }
            if geometry.w0_max > SMOOTH_GAUSSIAN_MAX_WCUT {
                return Err(SpecError::new(
                    "geometry.w0_max",
                    "exceeds the SmoothGaussian cutoff guardrail",
                ));
            }
        }
        Ok(())
    }

    fn validate_stage1(&self) -> Result<(), SpecError> {
        let stage1 = &self.stage1;
        if stage1.enabled {
            if stage1.n_scales == 0 {
                return Err(SpecError::new("stage1_geom_dsi.n_scales", "must be >= 1"));
            }
            if stage1.m_phason == 0 {
                return Err(SpecError::new("stage1_geom_dsi.m_phason", "must be >= 1"));
            }
            if !(stage1.phason_radius.is_finite() && stage1.phason_radius >= 0.0) {
                return Err(SpecError::new(
                    "stage1_geom_dsi.phason_radius",
                    "must be finite and non-negative",
                ));
            }
            if stage1.pruning_mode.is_empty() {
                return Err(SpecError::new(
                    "stage1_geom_dsi.pruning_mode",
                    "must not be empty",
                ));
            }
        }
        Ok(())
    }

    fn validate_stage2(&self) -> Result<(), SpecError> {
        let stage2 = &self.stage2;
        if !stage2.enabled {
            // Stage-1-only spec 不消費相子參數，不應被 Stage 2 的取樣契約擋下。
            return Ok(());
        }
        // 協議契約：Stage 2A／高解析複核的相子取樣必須全部為「非原點」Halton 偏移。
        // phason_shifts(m) 在 m 為奇數時會加入原點（m = 1 即純原點），那是協議明文
        // 禁止的假訊號來源，故規格只接受 >= 2 的偶數。
        if stage2.m_phason_2a < 2 || stage2.m_phason_2a % 2 != 0 {
            return Err(SpecError::new(
                "stage2_spectrum.m_phason_2a",
                "must be an even number >= 2 (non-origin phason shifts only)",
            ));
        }
        if stage2.refined_m_phason < 2 || stage2.refined_m_phason % 2 != 0 {
            return Err(SpecError::new(
                "stage2_spectrum.refined_m_phason",
                "must be an even number >= 2 (non-origin phason shifts only)",
            ));
        }
        if stage2.schemes.is_empty() {
            return Err(SpecError::new(
                "stage2_spectrum.schemes",
                "must contain at least one scheme",
            ));
        }
        let mut schemes = HashSet::new();
        for scheme in &stage2.schemes {
            if !schemes.insert(*scheme) {
                return Err(SpecError::new(
                    "stage2_spectrum.schemes",
                    "duplicate scheme",
                ));
            }
        }
        if stage2.kappa_perp_values.is_empty() {
            return Err(SpecError::new(
                "stage2_spectrum.kappa_perp_values",
                "must contain at least one value (SchemeB)",
            ));
        }
        let mut kappas = HashSet::new();
        for &kappa in &stage2.kappa_perp_values {
            if !(kappa.is_finite() && kappa >= 0.0) {
                return Err(SpecError::new(
                    "stage2_spectrum.kappa_perp_values",
                    "every kappa_perp must be finite and non-negative",
                ));
            }
            if !kappas.insert(kappa.to_bits()) {
                return Err(SpecError::new(
                    "stage2_spectrum.kappa_perp_values",
                    "duplicate kappa_perp value",
                ));
            }
        }
        if !(stage2.lambda.is_finite() && stage2.lambda > 0.0) {
            return Err(SpecError::new(
                "stage2_spectrum.lambda",
                "must be finite and positive",
            ));
        }
        if !stage2.dirac_mass_m0.is_finite() {
            return Err(SpecError::new(
                "stage2_spectrum.dirac_mass_m0",
                "must be finite",
            ));
        }
        if stage2.n_scales_2a == 0 {
            return Err(SpecError::new(
                "stage2_spectrum.n_scales_2a",
                "must be >= 1",
            ));
        }
        for kind in &stage2.top_k_window_kinds {
            let found = self
                .geometry
                .window_kinds
                .iter()
                .any(|candidate| candidate == kind);
            if !found {
                return Err(SpecError::new(
                    "stage2_spectrum.top_k_window_kinds",
                    "top-k window kind not present in geometry.window_kinds",
                ));
            }
        }
        if let Some(kind) = stage2.top_k_window_kinds.first() {
            let _ = kind;
            if stage2.top_k_per_window == 0 {
                return Err(SpecError::new(
                    "stage2_spectrum.top_k_per_window",
                    "must be >= 1 when top-k window kinds are declared",
                ));
            }
        }
        if !(stage2.canonical_w0.is_finite()
            && stage2.canonical_w0 >= self.geometry.w0_min
            && stage2.canonical_w0 <= self.geometry.w0_max)
        {
            return Err(SpecError::new(
                "stage2_spectrum.canonical_w0",
                "must lie within [w0_min, w0_max]",
            ));
        }
        if stage2.canonical_controls.is_empty() {
            return Err(SpecError::new(
                "stage2_spectrum.canonical_controls",
                "must contain at least one window kind",
            ));
        }
        for kind in &stage2.canonical_controls {
            let found = self
                .geometry
                .window_kinds
                .iter()
                .any(|candidate| candidate == kind);
            if !found {
                return Err(SpecError::new(
                    "stage2_spectrum.canonical_controls",
                    "canonical control window kind not present in geometry.window_kinds",
                ));
            }
        }
        if stage2.stratified_slices == 0 {
            return Err(SpecError::new(
                "stage2_spectrum.stratified_slices",
                "must be >= 1",
            ));
        }
        if stage2.stratified_per_slice > 2 {
            return Err(SpecError::new(
                "stage2_spectrum.stratified_per_slice",
                "must be <= 2 (lowest / highest dsi_amp per slice)",
            ));
        }
        if !(stage2.refine_a1_over_mean_below.is_finite()
            && (0.0..=1.0).contains(&stage2.refine_a1_over_mean_below))
        {
            return Err(SpecError::new(
                "stage2_spectrum.refine_a1_over_mean_below",
                "must be a finite fraction in [0, 1]",
            ));
        }
        if !(stage2.g5_a1_over_mean_below.is_finite()
            && (0.0..=1.0).contains(&stage2.g5_a1_over_mean_below))
        {
            return Err(SpecError::new(
                "stage2_photon.g5_a1_over_mean_below",
                "must be a finite fraction in [0, 1]",
            ));
        }
        if stage2.g5_max_candidates == 0 {
            return Err(SpecError::new(
                "stage2_photon.g5_max_candidates",
                "must be >= 1",
            ));
        }
        if stage2.g5_top_n > stage2.g5_max_candidates {
            return Err(SpecError::new(
                "stage2_photon.g5_top_n",
                "must be <= g5_max_candidates",
            ));
        }
        if !(stage2.caliper_r_win.is_finite() && stage2.caliper_r_win > 0.0) {
            return Err(SpecError::new(
                "stage2_photon.caliper_r_win",
                "must be finite and positive",
            ));
        }
        let interior = self.geometry.r_par_cut - 3.0;
        if stage2.caliper_r_win >= interior {
            return Err(SpecError::new(
                "stage2_photon.caliper_r_win",
                "must be smaller than the interior radius r_par_cut - 3.0",
            ));
        }
        if stage2.caliper_n_half == 0 {
            return Err(SpecError::new(
                "stage2_photon.caliper_n_half",
                "must be >= 1",
            ));
        }
        if stage2.caliper_max_candidates == 0 {
            return Err(SpecError::new(
                "stage2_photon.caliper_max_candidates",
                "must be >= 1",
            ));
        }
        if !(stage2.caliper_m_gamma_below.is_finite() && stage2.caliper_m_gamma_below > 0.0) {
            return Err(SpecError::new(
                "stage2_photon.caliper_m_gamma_below",
                "must be finite and positive",
            ));
        }
        let control_kappa_known = stage2
            .kappa_perp_values
            .iter()
            .any(|&kappa| kappa.to_bits() == stage2.caliper_control_kappa.to_bits());
        if !control_kappa_known {
            return Err(SpecError::new(
                "stage2_photon.caliper_control_kappa",
                "must be one of stage2_spectrum.kappa_perp_values",
            ));
        }
        if stage2.pruning_mode.is_empty() {
            return Err(SpecError::new(
                "stage2_spectrum.pruning_mode",
                "must not be empty",
            ));
        }
        Ok(())
    }

    /// 推導 \`w0\` 均勻格點（含兩端）；canonical \`w0\` 精確吸附到格點。
    pub fn w0_grid(&self) -> Vec<f64> {
        let geometry = &self.geometry;
        if geometry.w0_steps == 1 {
            return vec![geometry.w0_min];
        }
        let span = geometry.w0_max - geometry.w0_min;
        let denominator = (geometry.w0_steps - 1) as f64;
        let step = span / denominator;
        let canonical = self.stage2.canonical_w0;
        (0..geometry.w0_steps)
            .map(|index| {
                let value = geometry.w0_min + span * (index as f64 / denominator);
                if (value - canonical).abs() < step * 0.5 {
                    canonical
                } else {
                    value
                }
            })
            .collect()
    }

    /// Stage 1 幾何 DSI 掃描設定。
    pub fn dsi_config(&self) -> DsiConfig {
        DsiConfig {
            n_s: self.stage1.n_scales,
            m_ph: self.stage1.m_phason,
            phason_radius: self.stage1.phason_radius,
            r_par_cut: self.geometry.r_par_cut,
        }
    }

    /// 由 spec 推導完整的 Stage 1 候選清單（含 SmoothGaussian 有效幾何去重）。
    ///
    /// 去重鍵 = \`(window_kind, w_cut, sigma_w)\`：\`SmoothGaussian\` 在 \`4*sigma > w0\` 時
    /// \`w_cut = 4*sigma\` 且權重與 \`w0\` 無關，故同 \`(sigma, 4*sigma)\` 只保留一個代表
    /// （代表 \`w0\` 取不超過 \`4*sigma\` 的最大格點）。
    pub fn stage1_candidates(&self) -> Result<Vec<DsiCandidate>, SpecError> {
        let grid = self.w0_grid();
        let mut candidates: Vec<DsiCandidate> = Vec::new();
        let mut representative: std::collections::HashMap<(u8, u64, u64), usize> =
            std::collections::HashMap::new();
        for &kind in &self.geometry.window_kinds {
            let sigmas: Vec<f64> = match kind {
                WindowKind::SmoothGaussian => self.geometry.sigma_w_values.clone(),
                _ => vec![0.0],
            };
            for sigma in sigmas {
                for &w0 in &grid {
                    let knobs = GeomKnobVector {
                        w0,
                        sigma_w: sigma,
                        kappa_perp: 0.0,
                        window_kind: kind,
                        a_tau: self.geometry.a_tau,
                        r_par_cut: self.geometry.r_par_cut,
                    };
                    let w_cut = knobs.effective_perp_cutoff().map_err(|_| {
                        SpecError::new(
                            "geometry",
                            "generated candidate violates the window cutoff guardrail",
                        )
                    })?;
                    let key = (kind as u8, w_cut.to_bits(), sigma.to_bits());
                    match representative.get(&key) {
                        Some(&index) => {
                            // 同一 (sigma, w_cut) 只算一次：代表 w0 取格點中最大者。
                            if sigma > 0.0 && w0 > candidates[index].knobs.w0 {
                                candidates[index] = DsiCandidate {
                                    id: candidates[index].id,
                                    knobs,
                                };
                            }
                        }
                        None => {
                            let id = crate::pipeline::DsiCandidate {
                                id: sim_core::units::CandidateId(candidates.len() as u64),
                                knobs,
                            };
                            representative.insert(key, candidates.len());
                            candidates.push(id);
                        }
                    }
                }
            }
        }
        Ok(candidates)
    }

    /// Stage 1 幾何分組數（相異 \`(r_par_cut, w_cut)\`）；掃描成本的主要量度。
    pub fn geometry_group_count(&self, candidates: &[DsiCandidate]) -> Result<usize, SpecError> {
        let mut groups = HashSet::new();
        for candidate in candidates {
            let w_cut = candidate.knobs.effective_perp_cutoff().map_err(|_| {
                SpecError::new("geometry", "candidate violates the window cutoff guardrail")
            })?;
            groups.insert((candidate.knobs.r_par_cut.to_bits(), w_cut.to_bits()));
        }
        Ok(groups.len())
    }

    /// 找出 canonical 對照的旋鈕（\`w0 == canonical_w0\` 且視窗形態相符）。
    ///
    /// SmoothGaussian 取 \`4*sigma == canonical_w0\` 的代表（若無，取同 \`w0\` 中
    /// 最大的合法 \`sigma\`），確保 \`w_cut\` 與 canonical \`w0\` 對齊。
    pub fn canonical_knobs(&self, kind: WindowKind) -> Option<GeomKnobVector> {
        let candidates = self.stage1_candidates().ok()?;
        let canonical = self.stage2.canonical_w0;
        let mut best: Option<GeomKnobVector> = None;
        for candidate in &candidates {
            let knobs = candidate.knobs;
            if knobs.window_kind != kind || knobs.w0.to_bits() != canonical.to_bits() {
                continue;
            }
            match kind {
                WindowKind::SmoothGaussian => {
                    let aligned = (4.0 * knobs.sigma_w).to_bits() == canonical.to_bits();
                    let replace = match best {
                        None => true,
                        Some(current) => {
                            if aligned && (4.0 * current.sigma_w).to_bits() != canonical.to_bits() {
                                true
                            } else {
                                knobs.sigma_w > current.sigma_w
                            }
                        }
                    };
                    if replace {
                        best = Some(knobs);
                    }
                }
                _ => {
                    if knobs.sigma_w == 0.0 {
                        best = Some(knobs);
                    }
                }
            }
        }
        best
    }
}

// =============================================================================
// 實驗設定檔載入抽象（TA 定案：輸入 I/O 抽象）
// =============================================================================

/// 實驗設定檔載入錯誤（可追溯行號與欄位）。
pub mod suites;
pub mod toml;

pub use suites::{C2Spec, C3Spec, G2Spec, G3Spec, M1Spec, SuiteSpec, V06Spec, V06_SUITES};
pub use toml::{
    parse_toml, ExperimentSpecLoader, SpecLoadError, TomlDocument, TomlEntry, TomlValue,
};

use self::toml::build_experiment_spec;

/// Priority 1 載入器：標準 TOML 子集（零外部依賴）。
#[derive(Debug, Clone, Copy, Default)]
pub struct TomlSubsetLoader;

impl TomlSubsetLoader {
    /// 建構載入器（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

impl ExperimentSpecLoader for TomlSubsetLoader {
    fn load_str(&self, content: &str) -> Result<ExperimentSpec, SpecLoadError> {
        let document = parse_toml(content)?;
        build_experiment_spec(&document)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ExperimentSpec, ExperimentSpecLoader, GeometrySpec, SchemeKind, Stage1Spec, Stage2Spec,
    };
    use sim_core::params::WindowKind;

    fn sample_spec() -> ExperimentSpec {
        ExperimentSpec {
            schema_version: super::SPEC_SCHEMA_VERSION.to_string(),
            name: "unit-test".to_string(),
            description: String::new(),
            seed: 0,
            geometry: GeometrySpec {
                r_par_cut: 5.0,
                a_tau: 1.0,
                window_kinds: vec![WindowKind::HardStep, WindowKind::SmoothGaussian],
                w0_min: 0.4,
                w0_max: 0.8,
                w0_steps: 5,
                sigma_w_values: vec![0.05, 0.1, 0.2],
            },
            stage1: Stage1Spec {
                enabled: true,
                n_scales: 2,
                m_phason: 2,
                phason_radius: 0.5,
                pruning_mode: "unpruned_sweep".to_string(),
            },
            stage2: Stage2Spec {
                enabled: true,
                schemes: vec![SchemeKind::SchemeB, SchemeKind::SchemeA],
                kappa_perp_values: vec![0.0, 0.5],
                lambda: 1.2,
                dirac_mass_m0: 0.05,
                n_scales_2a: 2,
                m_phason_2a: 2,
                top_k_window_kinds: vec![WindowKind::SmoothGaussian],
                top_k_per_window: 1,
                canonical_w0: 0.4,
                canonical_controls: vec![WindowKind::HardStep],
                stratified_slices: 1,
                stratified_per_slice: 2,
                refined_top_n: 1,
                refined_m_phason: 4,
                refine_a1_over_mean_below: 0.005,
                g5_enabled: true,
                g5_a1_over_mean_below: 0.005,
                g5_top_n: 1,
                g5_max_candidates: 2,
                g5_seed: 7,
                caliper_enabled: true,
                caliper_r_win: 1.5,
                caliper_n_half: 2,
                caliper_max_candidates: 2,
                caliper_m_gamma_below: 1.0e-12,
                caliper_control_kappa: 0.0,
                pruning_mode: "explicit_bounds".to_string(),
            },
        }
    }

    #[test]
    fn multiline_arrays_parse_with_comments() {
        let doc = super::parse_toml("arr = [\n  1, # one\n  2,\n  3,\n]\n").unwrap();
        match &doc.entry("arr").unwrap().value {
            super::TomlValue::Array(items) => assert_eq!(items.len(), 3),
            other => panic!("unexpected value {other:?}"),
        }
    }

    #[test]
    fn single_point_w0_steps_one_is_valid() {
        let mut spec = sample_spec();
        spec.geometry.w0_min = 0.8;
        spec.geometry.w0_max = 0.8;
        spec.geometry.w0_steps = 1;
        spec.stage2.canonical_w0 = 0.8;
        spec.validate().expect("single-point spec");
        assert_eq!(spec.w0_grid(), vec![0.8]);
    }

    #[test]
    fn suite_loader_dispatches_all_canonical_templates() {
        let loader = super::TomlSubsetLoader::new();
        let cases: [(&str, &str); 5] = [
            (
                "c2",
                include_str!("../../../../experiments/c2_harmonic_rge.toml"),
            ),
            ("c3", include_str!("../../../../experiments/c3_dwave.toml")),
            (
                "m1",
                include_str!("../../../../experiments/m1_monopole.toml"),
            ),
            (
                "g2",
                include_str!("../../../../experiments/g1_g2_tidal.toml"),
            ),
            (
                "g3",
                include_str!("../../../../experiments/g3_self_gravity.toml"),
            ),
        ];
        for (kind, text) in cases {
            let suite = loader.load_suite_str(text).expect("suite");
            let actual = match suite {
                super::SuiteSpec::C2(_) => "c2",
                super::SuiteSpec::C3(_) => "c3",
                super::SuiteSpec::M1(_) => "m1",
                super::SuiteSpec::G2(_) => "g2",
                super::SuiteSpec::G3(_) => "g3",
                super::SuiteSpec::V06(_) => "v06",
                super::SuiteSpec::C1(_) => "c1",
            };
            assert_eq!(actual, kind);
        }
    }

    #[test]
    fn suite_loader_rejects_unknown_keys_and_accepts_legacy_c1() {
        let loader = super::TomlSubsetLoader::new();
        let bad = "[experiment]\nkind = \"c2\"\nname = \"x\"\n[c2]\nr_perps = [83.0]\nb_kks = [1.0]\ninclude_discrete_d6 = true\nr_cut = 8.2\nbogus = 1\n";
        assert!(loader.load_suite_str(bad).is_err());
        let legacy = include_str!("../../../../experiments/c1_smooth_window_v1_1.toml");
        assert!(loader.load_str(legacy).is_ok());
    }

    #[test]
    fn sample_spec_validates() {
        sample_spec().validate().expect("sample spec must validate");
    }

    #[test]
    fn invalid_field_is_reported_with_path() {
        let mut spec = sample_spec();
        spec.stage2.kappa_perp_values = vec![-1.0];
        let error = spec.validate().expect_err("must reject");
        assert!(
            error.field.starts_with("stage2_spectrum"),
            "field = {}",
            error.field
        );
        assert!(error.to_string().contains("stage2_spectrum"));
    }

    #[test]
    fn w0_grid_snaps_canonical_exactly() {
        let mut spec = sample_spec();
        spec.stage2.canonical_w0 = 0.6;
        let grid = spec.w0_grid();
        assert_eq!(grid.len(), 5);
        assert!(
            grid.iter().any(|value| value.to_bits() == 0.6f64.to_bits()),
            "canonical w0 must be exactly on the grid: {grid:?}"
        );
    }

    #[test]
    fn gaussian_dedup_keeps_one_config_per_sigma_and_cutoff() {
        let spec = sample_spec();
        let candidates = spec.stage1_candidates().expect("candidates");
        // 硬性去重：同一 (window_kind, w_cut, sigma) 只能出現一次。
        let mut keys = std::collections::HashSet::new();
        for candidate in &candidates {
            let w_cut = candidate.knobs.effective_perp_cutoff().unwrap();
            assert!(keys.insert((
                candidate.knobs.window_kind as u8,
                w_cut.to_bits(),
                candidate.knobs.sigma_w.to_bits()
            )));
        }
        assert!(spec.geometry_group_count(&candidates).unwrap() >= 1);
    }
}
