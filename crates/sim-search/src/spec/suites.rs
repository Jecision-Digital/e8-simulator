//! 多套件 `SuiteSpec` 與各 kind 的白名單載入器。

use super::toml::{
    as_array, as_bool, as_f64, as_str, as_usize, f64_array, optional_str, parse_toml,
    SpecLoadError, TomlDocument, TomlValue,
};
use super::{build_experiment_spec, ExperimentSpec, TomlSubsetLoader};

/// 多套件規格（`[experiment] kind` 分派；缺省 `c1` 完全向後相容）。
#[derive(Debug, Clone, PartialEq)]
pub enum SuiteSpec {
    /// C-1：完整 ExperimentSpec。
    C1(Box<ExperimentSpec>),
    /// C-2：諧振塔／KK-RGE。
    C2(C2Spec),
    /// C-3/C-3b：d/f 波劈裂。
    C3(C3Spec),
    /// M-1：Dirac 磁單極子。
    M1(M1Spec),
    /// G-1/G-2：度規刻度＋潮汐探針。
    G2(G2Spec),
    /// G-3：自重力星體。
    G3(G3Spec),
    /// v0.6 Wave 1–4：Playground 薄接線（`kind` 即套件 id）。
    V06(V06Spec),
}

/// v0.6/v0.7/v0.8/v0.9/v0.9.2 Playground 套件 id 清單（`[experiment] kind` 直接採用此 id）。
pub const V06_SUITES: [&str; 22] = [
    "w1_zeeman",
    "w2_gauge_higgs",
    "w2_su2_monopole",
    "w2_jackiw_rebbi",
    "w3_double_wall",
    "w3_self_consistent_qg",
    "w3_collapse_phase",
    "w3_c1_window_probe",
    "w4_spin2_graviton",
    "w4_quantum_bounce",
    "w4_adaptive_horizon",
    "w7_regge_hmc",
    "w7_double_wall_regge",
    "w7_chiral_quench",
    "w7_collins_and_tower",
    "w8_singlet_rge",
    "w8_sm_bsm_scan",
    "w8_d6_fopt",
    "w9_radion_spectrum",
    "w9_acoustic_universe",
    "w10_lorentzian_wdw_chord",
    "w10_lefschetz_thimble",
];

/// v0.6 Playground 規格：只帶名稱／描述；參數由各套件正典函式自帶。
#[derive(Debug, Clone, PartialEq)]
pub struct V06Spec {
    /// 實驗名稱。
    pub name: String,
    /// 描述。
    pub description: String,
    /// 套件 id（`V06_SUITES` 之一）。
    pub suite: String,
}

/// C-2 規格（r_perps × b_kks）。
#[derive(Debug, Clone, PartialEq)]
pub struct C2Spec {
    /// 實驗名稱。
    pub name: String,
    /// 描述。
    pub description: String,
    /// R_perp 掃描值。
    pub r_perps: Vec<f64>,
    /// b_kk 掃描值。
    pub b_kks: Vec<f64>,
    /// 是否納入離散 D6 分和對照。
    pub include_discrete_d6: bool,
    /// 離散 D6 腔體 r_cut。
    pub r_cut: f64,
}

/// C-3 規格。
#[derive(Debug, Clone, PartialEq)]
pub struct C3Spec {
    /// 實驗名稱。
    pub name: String,
    /// 描述。
    pub description: String,
    /// 位能名稱清單（`ho4`／`woods_saxon`／`coulomb`）。
    pub potentials: Vec<String>,
    /// 腔體 r_cut 清單。
    pub r_cuts: Vec<f64>,
    /// 相子 r_cut。
    pub phason_r_cut: f64,
    /// 相子組數。
    pub n_phason: usize,
    /// 解析度縮放因子（C-3b）。
    pub scale_factors: Vec<f64>,
    /// 是否納入 f-波。
    pub include_f_wave: bool,
}

/// M-1 規格。
#[derive(Debug, Clone, PartialEq)]
pub struct M1Spec {
    /// 實驗名稱。
    pub name: String,
    /// 描述。
    pub description: String,
    /// 腔體 r_cut 清單。
    pub r_cuts: Vec<f64>,
    /// 磁荷 n_D 清單。
    pub charges: Vec<f64>,
    /// 北極方向（正規化）。
    pub n_north: [f64; 3],
    /// 替代北極方向（弦隱身對照）。
    pub n_north_alt: [f64; 3],
    /// 半整數塔能階數。
    pub tower_levels: usize,
}

/// G-1/G-2 規格。
#[derive(Debug, Clone, PartialEq)]
pub struct G2Spec {
    /// 實驗名稱。
    pub name: String,
    /// 描述。
    pub description: String,
    /// 腔體 r_cut。
    pub r_cut: f64,
    /// 四極應變 eps 掃描值。
    pub epsilons: Vec<f64>,
    /// 是否附 G-1 度規摘要。
    pub include_g1_summary: bool,
}

/// G-3 規格。
#[derive(Debug, Clone, PartialEq)]
pub struct G3Spec {
    /// 實驗名稱。
    pub name: String,
    /// 描述。
    pub description: String,
    /// 自重力掃描 g_grav。
    pub g_grav_values: Vec<f64>,
    /// 自重力掃描 r_int。
    pub r_ints: Vec<f64>,
    /// 塌縮掃描 g。
    pub collapse_g_values: Vec<f64>,
    /// 塌縮掃描 r_int。
    pub collapse_r_int: f64,
    /// 軌道 1d 掃描 g。
    pub orbital_g: f64,
    /// 軌道 1d 掃描 r_int 清單。
    pub orbital_r_ints: Vec<f64>,
    /// ADM 掃描 g。
    pub adm_g: f64,
    /// ADM 掃描 r_int。
    pub adm_r_int: f64,
    /// ADM alpha_pn 掃描值。
    pub alpha_pn_values: Vec<f64>,
}

fn suite_kind(doc: &TomlDocument) -> Result<String, SpecLoadError> {
    match doc.entry("experiment.kind") {
        Some(entry) => match &entry.value {
            TomlValue::Str(value) => Ok(value.clone()),
            _ => Err(SpecLoadError::Validation(format!(
                "experiment.kind: line {}: expected string",
                entry.line
            ))),
        },
        None => Ok("c1".to_string()),
    }
}

fn reject_unknown_suite_keys(doc: &TomlDocument, allowed: &[&str]) -> Result<(), SpecLoadError> {
    for entry in doc.entries() {
        if !allowed.contains(&entry.key.as_str()) {
            return Err(SpecLoadError::Validation(format!(
                "{}: line {}: unknown field",
                entry.key, entry.line
            )));
        }
    }
    Ok(())
}

fn array3(doc: &TomlDocument, key: &str) -> Result<[f64; 3], SpecLoadError> {
    let values = f64_array(doc, key)?;
    if values.len() != 3 {
        return Err(SpecLoadError::Validation(format!(
            "{key}: must contain exactly 3 values"
        )));
    }
    Ok([values[0], values[1], values[2]])
}

fn string_array(doc: &TomlDocument, key: &str) -> Result<Vec<String>, SpecLoadError> {
    let mut out = Vec::new();
    for value in as_array(doc, key)? {
        match value {
            TomlValue::Str(text) => out.push(text.clone()),
            _ => {
                return Err(SpecLoadError::Validation(format!(
                    "{key}: expected array of strings"
                )))
            }
        }
    }
    Ok(out)
}

fn build_suite(doc: &TomlDocument, kind: &str) -> Result<SuiteSpec, SpecLoadError> {
    let common = [
        "experiment.kind",
        "experiment.name",
        "experiment.description",
    ];
    let name = as_str(doc, "experiment.name")?;
    let description = optional_str(doc, "experiment.description")?.unwrap_or_default();
    match kind {
        "c2" => {
            let mut allowed = common.to_vec();
            allowed.extend([
                "c2.r_perps",
                "c2.b_kks",
                "c2.include_discrete_d6",
                "c2.r_cut",
            ]);
            reject_unknown_suite_keys(doc, &allowed)?;
            Ok(SuiteSpec::C2(C2Spec {
                name,
                description,
                r_perps: f64_array(doc, "c2.r_perps")?,
                b_kks: f64_array(doc, "c2.b_kks")?,
                include_discrete_d6: as_bool(doc, "c2.include_discrete_d6")?,
                r_cut: as_f64(doc, "c2.r_cut")?,
            }))
        }
        "c3" => {
            let mut allowed = common.to_vec();
            allowed.extend([
                "c3.potentials",
                "c3.r_cuts",
                "c3.phason_r_cut",
                "c3.n_phason",
                "c3.scale_factors",
                "c3.include_f_wave",
            ]);
            reject_unknown_suite_keys(doc, &allowed)?;
            Ok(SuiteSpec::C3(C3Spec {
                name,
                description,
                potentials: string_array(doc, "c3.potentials")?,
                r_cuts: f64_array(doc, "c3.r_cuts")?,
                phason_r_cut: as_f64(doc, "c3.phason_r_cut")?,
                n_phason: as_usize(doc, "c3.n_phason")?,
                scale_factors: f64_array(doc, "c3.scale_factors")?,
                include_f_wave: as_bool(doc, "c3.include_f_wave")?,
            }))
        }
        "m1" => {
            let mut allowed = common.to_vec();
            allowed.extend([
                "m1.r_cuts",
                "m1.charges",
                "m1.n_north",
                "m1.n_north_alt",
                "m1.tower_levels",
            ]);
            reject_unknown_suite_keys(doc, &allowed)?;
            Ok(SuiteSpec::M1(M1Spec {
                name,
                description,
                r_cuts: f64_array(doc, "m1.r_cuts")?,
                charges: f64_array(doc, "m1.charges")?,
                n_north: array3(doc, "m1.n_north")?,
                n_north_alt: array3(doc, "m1.n_north_alt")?,
                tower_levels: as_usize(doc, "m1.tower_levels")?,
            }))
        }
        "g2" => {
            let mut allowed = common.to_vec();
            allowed.extend(["g2.r_cut", "g2.epsilons", "g2.include_g1_summary"]);
            reject_unknown_suite_keys(doc, &allowed)?;
            Ok(SuiteSpec::G2(G2Spec {
                name,
                description,
                r_cut: as_f64(doc, "g2.r_cut")?,
                epsilons: f64_array(doc, "g2.epsilons")?,
                include_g1_summary: as_bool(doc, "g2.include_g1_summary")?,
            }))
        }
        "g3" => {
            let mut allowed = common.to_vec();
            allowed.extend([
                "g3.g_grav_values",
                "g3.r_ints",
                "g3.collapse_g_values",
                "g3.collapse_r_int",
                "g3.orbital_g",
                "g3.orbital_r_ints",
                "g3.adm_g",
                "g3.adm_r_int",
                "g3.alpha_pn_values",
            ]);
            reject_unknown_suite_keys(doc, &allowed)?;
            Ok(SuiteSpec::G3(G3Spec {
                name,
                description,
                g_grav_values: f64_array(doc, "g3.g_grav_values")?,
                r_ints: f64_array(doc, "g3.r_ints")?,
                collapse_g_values: f64_array(doc, "g3.collapse_g_values")?,
                collapse_r_int: as_f64(doc, "g3.collapse_r_int")?,
                orbital_g: as_f64(doc, "g3.orbital_g")?,
                orbital_r_ints: f64_array(doc, "g3.orbital_r_ints")?,
                adm_g: as_f64(doc, "g3.adm_g")?,
                adm_r_int: as_f64(doc, "g3.adm_r_int")?,
                alpha_pn_values: f64_array(doc, "g3.alpha_pn_values")?,
            }))
        }
        // v0.6 Wave 1–4：Playground 薄接線；`kind` 即套件 id，參數由正典函式自帶。
        other if V06_SUITES.contains(&other) => {
            reject_unknown_suite_keys(doc, &common)?;
            Ok(SuiteSpec::V06(V06Spec {
                name,
                description,
                suite: other.to_string(),
            }))
        }
        other => Err(SpecLoadError::Validation(format!(
            "experiment.kind: unknown suite kind '{other}'"
        ))),
    }
}

impl TomlSubsetLoader {
    /// 多套件載入：依 `[experiment] kind` 分派（缺省 `c1`）。
    pub fn load_suite_str(&self, content: &str) -> Result<SuiteSpec, SpecLoadError> {
        let document = parse_toml(content)?;
        let kind = suite_kind(&document)?;
        if kind == "c1" {
            Ok(SuiteSpec::C1(Box::new(build_experiment_spec(&document)?)))
        } else {
            build_suite(&document, &kind)
        }
    }

    /// 多套件檔案載入，回傳 `(SuiteSpec, 原文)`。
    pub fn load_suite_file(
        &self,
        path: &std::path::Path,
    ) -> Result<(SuiteSpec, String), SpecLoadError> {
        let content = std::fs::read_to_string(path)
            .map_err(|error| SpecLoadError::Io(format!("{}: {error}", path.display())))?;
        let suite = self.load_suite_str(&content)?;
        Ok((suite, content))
    }
}
