//! E8SIM-10B：ExperimentSpec（實驗即資料）驅動通用管線的整合測試。
//!
//! - official_spec_matches_protocol_table：官方 .toml 推導出的網格／去重／canonical
//!   對照必須與 C1_EXPERIMENT_PROTOCOL v1.1 的表格一致（掃描盒全部在資料檔，測試只驗證）。
//! - stage1_bin_is_bitwise_deterministic：同一 spec 兩次 Stage 1 .e8bin 逐位元相同。
//! - gaussian_effective_geometry_is_deduplicated：SmoothGaussian 同 (sigma, 4 sigma)
//!   只保留一個代表，且 canonical Gaussian 對齊 w_cut = w0。

use std::collections::HashMap;
use std::path::PathBuf;

use sim_core::io::CandidateSink;
use sim_core::params::WindowKind;
use sim_search::io::E8BinWriter;
use sim_search::pipeline::{first_harmonic_and_ptp, run_stage1_campaign};
use sim_search::spec::{
    ExperimentSpec, GeometrySpec, SchemeKind, Stage1Spec, Stage2Spec, SPEC_SCHEMA_VERSION,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// 測試專用的極簡平坦 TOML 讀取器（只取 key = value；官方 spec 沒有巢狀表）。
fn read_flat_toml(path: &std::path::Path) -> HashMap<String, String> {
    let text = std::fs::read_to_string(path).expect("official spec must exist");
    let mut section = String::new();
    let mut values = HashMap::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        values.insert(
            format!("{}.{}", section, key.trim()),
            value.trim().to_string(),
        );
    }
    values
}

fn parse_string_array(raw: &str) -> Vec<String> {
    raw.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|item| item.trim().trim_matches('"').to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

fn parse_f64_array(raw: &str) -> Vec<f64> {
    parse_string_array(raw)
        .iter()
        .map(|item| item.parse::<f64>().expect("numeric array element"))
        .collect()
}

fn parse_number(raw: &str) -> f64 {
    raw.parse::<f64>().expect("numeric value")
}

fn parse_usize(raw: &str) -> usize {
    raw.parse::<usize>().expect("integer value")
}

fn window_kind(name: &str) -> WindowKind {
    match name {
        "HardStep" => WindowKind::HardStep,
        "SmoothCos2" => WindowKind::SmoothCos2,
        "SmoothCos4" => WindowKind::SmoothCos4,
        "SmoothGaussian" => WindowKind::SmoothGaussian,
        other => panic!("unknown window kind {other}"),
    }
}

/// 由官方 .toml 建出 ExperimentSpec（測試只做資料映射，不重寫物理）。
fn official_spec() -> ExperimentSpec {
    let path = repo_root().join("experiments/c1_smooth_window_v1_1.toml");
    let values = read_flat_toml(&path);
    let get = |key: &str| values.get(key).unwrap_or_else(|| panic!("missing {key}"));
    let geometry = GeometrySpec {
        r_par_cut: parse_number(get("geometry.r_par_cut")),
        a_tau: parse_number(get("geometry.a_tau")),
        window_kinds: parse_string_array(get("geometry.window_kinds"))
            .iter()
            .map(|name| window_kind(name))
            .collect(),
        w0_min: parse_number(get("geometry.w0_min")),
        w0_max: parse_number(get("geometry.w0_max")),
        w0_steps: parse_usize(get("geometry.w0_steps")),
        sigma_w_values: parse_f64_array(get("geometry.sigma_w_values")),
    };
    let stage1 = Stage1Spec {
        enabled: get("stage1_geom_dsi.enabled") == "true",
        n_scales: parse_usize(get("stage1_geom_dsi.n_scales")),
        m_phason: parse_usize(get("stage1_geom_dsi.m_phason")),
        phason_radius: parse_number(get("stage1_geom_dsi.phason_radius")),
        pruning_mode: get("stage1_geom_dsi.pruning_mode")
            .trim_matches('"')
            .to_string(),
    };
    let stage2 = Stage2Spec {
        enabled: get("stage2_spectrum.enabled") == "true",
        schemes: parse_string_array(get("stage2_spectrum.schemes"))
            .iter()
            .map(|name| match name.as_str() {
                "SchemeB" => SchemeKind::SchemeB,
                "SchemeA" => SchemeKind::SchemeA,
                other => panic!("unknown scheme {other}"),
            })
            .collect(),
        kappa_perp_values: parse_f64_array(get("stage2_spectrum.kappa_perp_values")),
        lambda: parse_number(get("stage2_spectrum.lambda")),
        dirac_mass_m0: 0.05,
        n_scales_2a: parse_usize(get("stage2_spectrum.n_scales_2a")),
        m_phason_2a: parse_usize(get("stage2_spectrum.m_phason_2a")),
        top_k_window_kinds: parse_string_array(get("stage2_spectrum.top_k_window_kinds"))
            .iter()
            .map(|name| window_kind(name))
            .collect(),
        top_k_per_window: parse_usize(get("stage2_spectrum.top_k_per_window")),
        canonical_w0: parse_number(get("stage2_spectrum.canonical_w0")),
        canonical_controls: parse_string_array(get("stage2_spectrum.canonical_controls"))
            .iter()
            .map(|name| window_kind(name))
            .collect(),
        stratified_slices: parse_usize(get("stage2_spectrum.stratified_slices")),
        stratified_per_slice: parse_usize(get("stage2_spectrum.stratified_per_slice")),
        refined_top_n: parse_usize(get("stage2_spectrum.refined_top_n")),
        refined_m_phason: parse_usize(get("stage2_spectrum.refined_m_phason")),
        refine_a1_over_mean_below: parse_number(get("stage2_spectrum.refine_a1_over_mean_below")),
        g5_enabled: get("stage2_photon.enable_g5") == "true",
        g5_a1_over_mean_below: parse_number(get("stage2_photon.g5_a1_over_mean_below")),
        g5_top_n: parse_usize(get("stage2_photon.g5_top_n")),
        g5_max_candidates: parse_usize(get("stage2_photon.g5_max_candidates")),
        g5_seed: parse_usize(get("stage2_photon.g5_seed")) as u64,
        caliper_enabled: get("stage2_photon.enable_caliper") == "true",
        caliper_r_win: parse_number(get("stage2_photon.caliper_r_win")),
        caliper_n_half: parse_usize(get("stage2_photon.caliper_n_half")),
        caliper_max_candidates: parse_usize(get("stage2_photon.caliper_max_candidates")),
        caliper_m_gamma_below: parse_number(get("stage2_photon.caliper_m_gamma_below")),
        caliper_control_kappa: parse_number(get("stage2_photon.caliper_control_kappa")),
        pruning_mode: get("stage2_spectrum.pruning_mode")
            .trim_matches('"')
            .to_string(),
    };
    ExperimentSpec {
        schema_version: SPEC_SCHEMA_VERSION.to_string(),
        name: get("experiment.name").trim_matches('"').to_string(),
        description: String::new(),
        seed: 0,
        geometry,
        stage1,
        stage2,
    }
}

#[test]
fn official_spec_matches_protocol_table() {
    let spec = official_spec();
    spec.validate().expect("official spec must validate");

    // 掃描盒：w0 101 點（含精確 0.80）、sigma 8 值、kappa 6 值、N_s=12、M_ph=32。
    let grid = spec.w0_grid();
    assert_eq!(grid.len(), 101);
    assert!(
        grid.iter()
            .any(|value| value.to_bits() == 0.80f64.to_bits()),
        "canonical w0 = 0.80 must be an exact grid point"
    );
    assert_eq!(spec.geometry.sigma_w_values.len(), 8);
    assert_eq!(spec.stage2.kappa_perp_values, vec![0.1, 0.25, 0.6, 1.5]);
    assert!(
        !spec.stage2.kappa_perp_values.contains(&0.0),
        "v1.3: kappa = 0 is represented by HardStep, not repeated here"
    );
    assert_eq!(spec.stage1.n_scales, 12);
    assert_eq!(spec.stage1.m_phason, 32);
    assert_eq!(spec.stage2.n_scales_2a, 4);
    assert_eq!(spec.stage2.m_phason_2a, 2);
    assert_eq!(spec.stage2.lambda, 1.20);
    assert_eq!(spec.stage2.refined_m_phason, 16);
    assert_eq!(spec.stage2.caliper_r_win, 3.80);
    assert_eq!(spec.stage2.caliper_n_half, 8);

    // 強制去重後的候選數（3 個硬截斷窗 × 101 + 559 Gaussian 去重 = 862）。
    let candidates = spec.stage1_candidates().expect("candidates");
    assert_eq!(candidates.len(), 862);
    // 相異 w_cut = 101 個 w0 格點 + {0.72, 0.88, 0.96} 三個非格點 4 sigma。
    assert_eq!(spec.geometry_group_count(&candidates).unwrap(), 104);

    // canonical 四對照：HardStep/Cos2/Cos4 對齊 w0；Gaussian 取 4 sigma = w0 的代表。
    for kind in [
        WindowKind::HardStep,
        WindowKind::SmoothCos2,
        WindowKind::SmoothCos4,
    ] {
        let knobs = spec.canonical_knobs(kind).expect("canonical control");
        assert_eq!(knobs.w0.to_bits(), 0.80f64.to_bits());
        assert_eq!(knobs.sigma_w, 0.0);
    }
    let gaussian = spec
        .canonical_knobs(WindowKind::SmoothGaussian)
        .expect("canonical gaussian");
    assert_eq!(gaussian.w0.to_bits(), 0.80f64.to_bits());
    assert_eq!(
        gaussian.effective_perp_cutoff().unwrap().to_bits(),
        0.80f64.to_bits()
    );
}

#[test]
fn gaussian_effective_geometry_is_deduplicated() {
    let spec = official_spec();
    let candidates = spec.stage1_candidates().expect("candidates");
    let mut keys = std::collections::HashSet::new();
    for candidate in &candidates {
        let w_cut = candidate.knobs.effective_perp_cutoff().unwrap();
        assert!(
            keys.insert((
                candidate.knobs.window_kind as u8,
                w_cut.to_bits(),
                candidate.knobs.sigma_w.to_bits()
            )),
            "duplicate effective geometry (kind, w_cut, sigma)"
        );
    }
}

#[test]
fn stage1_bin_is_bitwise_deterministic() {
    // 迷你 spec：不讀官方檔，避免測試相依掃描盒；只驗證「同 spec 兩次逐位元」。
    let spec = ExperimentSpec {
        schema_version: SPEC_SCHEMA_VERSION.to_string(),
        name: "determinism".to_string(),
        description: String::new(),
        seed: 0,
        geometry: GeometrySpec {
            r_par_cut: 5.0,
            a_tau: 1.2591,
            window_kinds: vec![WindowKind::HardStep, WindowKind::SmoothCos2],
            w0_min: 0.4,
            w0_max: 0.8,
            w0_steps: 3,
            sigma_w_values: vec![0.1],
        },
        stage1: Stage1Spec {
            enabled: true,
            n_scales: 2,
            m_phason: 2,
            phason_radius: 1.2,
            pruning_mode: "unpruned_sweep".to_string(),
        },
        stage2: Stage2Spec {
            enabled: false,
            schemes: vec![SchemeKind::SchemeB],
            kappa_perp_values: vec![0.0],
            lambda: 1.2,
            dirac_mass_m0: 0.05,
            n_scales_2a: 2,
            m_phason_2a: 2,
            top_k_window_kinds: vec![],
            top_k_per_window: 0,
            canonical_w0: 0.8,
            canonical_controls: vec![WindowKind::HardStep],
            stratified_slices: 1,
            stratified_per_slice: 1,
            refined_top_n: 0,
            refined_m_phason: 2,
            refine_a1_over_mean_below: 0.005,
            g5_enabled: false,
            g5_a1_over_mean_below: 0.005,
            g5_top_n: 0,
            g5_max_candidates: 1,
            g5_seed: 1,
            caliper_enabled: false,
            caliper_r_win: 1.5,
            caliper_n_half: 1,
            caliper_max_candidates: 1,
            caliper_m_gamma_below: 1.0e-12,
            caliper_control_kappa: 0.0,
            pruning_mode: "unpruned_sweep".to_string(),
        },
    };
    let campaign_a = run_stage1_campaign(&spec).expect("stage 1 run A");
    let campaign_b = run_stage1_campaign(&spec).expect("stage 1 run B");
    assert_eq!(campaign_a.records.len(), campaign_b.records.len());
    let base = std::env::temp_dir().join(format!("e8sim10b-spec-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let path_a = base.join("a.e8bin");
    let path_b = base.join("b.e8bin");
    for (path, campaign) in [(&path_a, &campaign_a), (&path_b, &campaign_b)] {
        let writer = E8BinWriter::create(path).expect("writer");
        writer.write_batch(&campaign.records).expect("write");
        writer.flush().expect("flush");
    }
    let bytes_a = std::fs::read(&path_a).expect("read a");
    let bytes_b = std::fs::read(&path_b).expect("read b");
    assert_eq!(bytes_a, bytes_b, ".e8bin must be bitwise identical");
    let _ = std::fs::remove_file(&path_a);
    let _ = std::fs::remove_file(&path_b);
}

#[test]
fn first_harmonic_matches_known_values() {
    // 單一傅立葉模態：x_j = 1 + a cos(2 pi j/N) 時 A1/mean = a、ptp/mean = 2a/(1+...)。
    let n = 8usize;
    let a = 0.1;
    let samples: Vec<f64> = (0..n)
        .map(|j| 1.0 + a * (2.0 * std::f64::consts::PI * j as f64 / n as f64).cos())
        .collect();
    let (a1, ptp, mean) = first_harmonic_and_ptp(&samples).expect("samples");
    assert!((mean - 1.0).abs() < 1e-15);
    assert!((a1 - a).abs() < 1e-14, "A1/mean = {a1}");
    assert!((ptp - 2.0 * a).abs() < 1e-14, "ptp/mean = {ptp}");
}
