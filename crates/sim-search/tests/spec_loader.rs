//! E8SIM-10B：ExperimentSpecLoader 抽象與 TomlSubsetLoader（Priority 1）測試。
//!
//! - load_str 成功：標準 TOML 子集 -> ExperimentSpec；
//! - load_str 錯誤：語法錯誤附 1-based 行號；語意錯誤附欄位；
//! - load_file 回傳 (spec, 原文) 供計算 spec_sha256。

use std::path::PathBuf;

use sim_core::params::WindowKind;
use sim_search::spec::{ExperimentSpecLoader, SpecLoadError, TomlSubsetLoader};

const MINIMAL_TOML: &str = "\
[experiment]\n\
name = \"loader-test\"\n\
seed = 0\n\
\n\
[geometry]\n\
r_par_cut = 5.0\n\
a_tau = 1.2591\n\
window_kinds = [\"HardStep\"]\n\
w0_min = 0.4\n\
w0_max = 0.8\n\
w0_steps = 3\n\
sigma_w_values = []\n\
\n\
[stage1_geom_dsi]\n\
enabled = true\n\
n_scales = 1\n\
m_phason = 1\n\
phason_radius = 1.2\n\
pruning_mode = \"unpruned_sweep\"\n\
\n\
[stage2_spectrum]\n\
enabled = false\n\
schemes = [\"SchemeB\"]\n\
kappa_perp_values = [0.0]\n\
lambda = 1.2\n\
n_scales_2a = 2\n\
m_phason_2a = 2\n\
top_k_window_kinds = []\n\
top_k_per_window = 0\n\
canonical_w0 = 0.8\n\
canonical_controls = [\"HardStep\"]\n\
stratified_slices = 1\n\
stratified_per_slice = 1\n\
refined_top_n = 0\n\
refined_m_phason = 2\n\
refine_a1_over_mean_below = 0.005\n\
pruning_mode = \"unpruned_sweep\"\n\
\n\
[stage2_photon]\n\
enable_g5 = false\n\
g5_a1_over_mean_below = 0.005\n\
g5_top_n = 0\n\
g5_max_candidates = 1\n\
g5_seed = 1\n\
enable_caliper = false\n\
caliper_r_win = 1.5\n\
caliper_n_half = 1\n\
caliper_max_candidates = 1\n\
caliper_m_gamma_below = 1e-12\n\
caliper_control_kappa = 0.0\n";

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("e8sim10b-loader-{}-{name}", std::process::id()))
}

#[test]
fn load_str_builds_validated_spec() {
    let loader = TomlSubsetLoader::new();
    let spec = loader.load_str(MINIMAL_TOML).expect("minimal spec");
    assert_eq!(spec.name, "loader-test");
    assert_eq!(spec.geometry.window_kinds, vec![WindowKind::HardStep]);
    assert!(!spec.stage2.enabled);
    // 由 spec 推導的均勻格點必須含精確 canonical w0。
    let grid = spec.w0_grid();
    assert_eq!(grid.len(), 3);
    assert!(grid.iter().any(|value| value.to_bits() == 0.8f64.to_bits()));
}

#[test]
fn load_str_reports_parse_line_number() {
    let loader = TomlSubsetLoader::new();
    let error = loader
        .load_str("[experiment]\nname = \"x\"\nbroken line\n")
        .expect_err("must fail");
    match error {
        SpecLoadError::Parse { line, message } => {
            assert_eq!(line, 3);
            assert!(message.contains("expected 'key = value'"), "{message}");
        }
        other => panic!("expected Parse error, got {other:?}"),
    }
    let error = loader
        .load_str("[geometry]\nw0_steps = 5\nw0_steps = 6\n")
        .expect_err("duplicate key");
    match error {
        SpecLoadError::Parse { line, message } => {
            assert_eq!(line, 3);
            assert!(message.contains("duplicate key"));
        }
        other => panic!("expected Parse error, got {other:?}"),
    }
}

#[test]
fn load_str_reports_validation_field() {
    let loader = TomlSubsetLoader::new();
    let mutated = MINIMAL_TOML.replace("r_par_cut = 5.0\n", "r_par_cut = 1.0\n");
    let error = loader
        .load_str(&mutated)
        .expect_err("invalid geometry must fail validation");
    match error {
        SpecLoadError::Validation(message) => {
            assert!(message.contains("geometry.r_par_cut"), "{message}");
        }
        other => panic!("expected Validation error, got {other:?}"),
    }
}

#[test]
fn load_file_returns_original_text_for_fingerprint() {
    let path = temp_path("spec.toml");
    std::fs::write(&path, MINIMAL_TOML).expect("write spec");
    let loader = TomlSubsetLoader::new();
    let (spec, text) = loader.load_file(&path).expect("load file");
    assert_eq!(spec.name, "loader-test");
    assert_eq!(text, MINIMAL_TOML, "load_file must return verbatim text");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn phason_2a_must_be_even_and_at_least_two() {
    let loader = TomlSubsetLoader::new();
    // 相子契約只在 stage2 啟用時檢查（Stage-1-only spec 不消費相子參數）。
    let enabled = MINIMAL_TOML.replace("enabled = false", "enabled = true");
    assert!(enabled.contains("[stage2_spectrum]\nenabled = true"));
    for (value, expected_ok) in [
        ("1", false),
        ("3", false),
        ("0", false),
        ("2", true),
        ("4", true),
    ] {
        let mutated = enabled.replace("m_phason_2a = 2", &format!("m_phason_2a = {value}"));
        let outcome = loader.load_str(&mutated);
        if expected_ok {
            outcome.unwrap_or_else(|error| panic!("m_phason_2a = {value} should be Ok: {error}"));
        } else {
            let error = outcome.expect_err(&format!("m_phason_2a = {value} must be rejected"));
            match error {
                SpecLoadError::Validation(message) => assert!(
                    message.contains("stage2_spectrum.m_phason_2a"),
                    "unexpected validation message: {message}"
                ),
                other => panic!("expected Validation, got {other:?}"),
            }
        }
    }
    // 高解析複核也必須是非原點偶數。
    let mutated = enabled.replace("refined_m_phason = 2", "refined_m_phason = 1");
    let error = loader
        .load_str(&mutated)
        .expect_err("odd refined_m_phason must be rejected");
    assert!(matches!(error, SpecLoadError::Validation(_)), "{error:?}");
    // Stage-1-only spec（stage2 關閉）不得被 Stage 2 相子契約擋下。
    loader
        .load_str(MINIMAL_TOML)
        .expect("stage-1-only spec must stay valid");
}

#[test]
fn load_file_reports_io_error() {
    let loader = TomlSubsetLoader::new();
    let missing = temp_path("does-not-exist.toml");
    let error = loader
        .load_file(&missing)
        .expect_err("missing file must fail");
    assert!(matches!(error, SpecLoadError::Io(_)), "{error:?}");
}
