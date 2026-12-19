//! E8SIM-10B：Stage 2A／2B／2C 通用路徑的整合測試（G2-CR P0 補鎖）。
//!
//! 目的：讓「把除體積、A1 係數、相子取樣（原點）或 id 映射改壞」必紅。
//! 尺寸策略：r_par_cut = 5.00（4V = 124）、純 Rust 黃金核（debug 可跑）；
//! 只開單一 WindowKind / 單一 kappa，Phase 2B/2C 各 1 點。

mod common;

use common::{parse_json, JsonValue};

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground, WindowKind};
use sim_core::traits::{GeometryEngine, HermitianEigensolver};
use sim_fields::dirac::assemble_wilson_dirac_scheme_a;
use sim_fields::eigensolver::PureRustHermitianEigensolver;
use sim_fields::{assemble_wilson_dirac_with_wall, perp_wall_potentials, SPINOR_COMPONENTS};
use sim_geom::D6LatticeEngine;
use sim_search::dsi::{phason_shifts, scale_grid};
use sim_search::io::{E8Meta, PruningMode};
use sim_search::pipeline::{
    evaluate_caliper_point, first_harmonic_and_ptp, meta_json_with_run_report, proper_volume,
    run_stage1_campaign, run_stage2_campaign, run_stage2_g5, select_refined_points,
    select_stage2_configs, stage2_records, stage2a_phason_shifts, unscale_conformal_to_proper,
    C1EigenBackend, RunReport, SolverMode, SpectralActionPoint, Stage2APrecision,
};
use sim_search::spec::{
    ExperimentSpec, GeometrySpec, SchemeKind, Stage1Spec, Stage2Spec, SPEC_SCHEMA_VERSION,
};

fn small_spec() -> ExperimentSpec {
    ExperimentSpec {
        schema_version: SPEC_SCHEMA_VERSION.to_string(),
        name: "stage2-campaign".to_string(),
        description: String::new(),
        seed: 0,
        geometry: GeometrySpec {
            r_par_cut: 5.0,
            a_tau: 1.2591,
            window_kinds: vec![WindowKind::HardStep],
            w0_min: 0.6,
            w0_max: 0.8,
            w0_steps: 3,
            sigma_w_values: Vec::new(),
        },
        stage1: Stage1Spec {
            enabled: true,
            n_scales: 1,
            m_phason: 1,
            phason_radius: 0.6,
            pruning_mode: "unpruned_sweep".to_string(),
        },
        stage2: Stage2Spec {
            enabled: true,
            schemes: vec![SchemeKind::SchemeB],
            kappa_perp_values: vec![0.0, 0.1],
            lambda: 1.2,
            dirac_mass_m0: 0.05,
            n_scales_2a: 2,
            m_phason_2a: 2,
            top_k_window_kinds: vec![WindowKind::HardStep],
            top_k_per_window: 1,
            canonical_w0: 0.8,
            canonical_controls: vec![WindowKind::HardStep],
            stratified_slices: 1,
            stratified_per_slice: 2,
            refined_top_n: 1,
            refined_m_phason: 4,
            refine_a1_over_mean_below: 0.0,
            g5_enabled: true,
            g5_a1_over_mean_below: 0.0,
            g5_top_n: 1,
            g5_max_candidates: 1,
            g5_seed: 7,
            caliper_enabled: true,
            caliper_r_win: 1.5,
            caliper_n_half: 1,
            caliper_max_candidates: 1,
            caliper_m_gamma_below: 1.0,
            caliper_control_kappa: 0.0,
            pruning_mode: "explicit_bounds".to_string(),
        },
    }
}

fn backend() -> C1EigenBackend {
    C1EigenBackend::select()
}

/// 與 pipeline 完全獨立的譜作用量密度重算（測試側唯一權威定義）：
/// s_spec(j) = Tr exp(-H_W^2 / Lambda^2) / sum(star0_proper)，
/// 相子只取 phason_shifts(M_ph_2a)（偶數 => 全非原點）。
fn expected_scheme_b_samples(
    spec: &ExperimentSpec,
    knobs: &GeomKnobVector,
    kappa_perp: f64,
) -> Vec<f64> {
    let n_s = spec.stage2.n_scales_2a;
    let shifts = stage2a_phason_shifts(spec.stage2.m_phason_2a, spec.stage1.phason_radius);
    let scales = scale_grid(n_s);
    let solver = PureRustHermitianEigensolver::new();
    let engine = D6LatticeEngine::new();
    let inv_lambda_sq = 1.0 / (spec.stage2.lambda * spec.stage2.lambda);
    let mut sums = vec![0.0_f64; n_s];
    for (j, &scale) in scales.iter().take(n_s).enumerate() {
        for shift in &shifts {
            let ctx = EvalContext {
                c_perp: [shift[0] * scale, shift[1] * scale, shift[2] * scale],
                background: MetricBackground::Conformal { scale_s: scale },
            };
            let mut snapshot = engine
                .build_geometry(knobs, &ctx)
                .expect("independent geometry");
            unscale_conformal_to_proper(&mut snapshot, scale);
            let volume = proper_volume(&snapshot, 1.0).expect("independent volume");
            let potentials =
                perp_wall_potentials(kappa_perp, &snapshot.window_weight).expect("potentials");
            let h = assemble_wilson_dirac_with_wall(&snapshot, None, Some(&potentials))
                .expect("wall operator");
            let n = SPINOR_COMPONENTS * snapshot.vertex_count();
            let (evals, _vectors) = solver
                .solve_complex_hermitian(n, &h)
                .expect("pure-rust eigensolve");
            let mut trace = 0.0_f64;
            for &eval in &evals {
                trace += (-eval * eval * inv_lambda_sq).exp();
            }
            sums[j] += trace / volume;
        }
    }
    let phases = shifts.len() as f64;
    sums.into_iter().map(|sum| sum / phases).collect()
}

fn assert_close(label: &str, actual: f64, expected: f64) {
    let scale = expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= 1e-14 * scale,
        "{label}: actual = {actual:.17e}, expected = {expected:.17e}"
    );
}

#[test]
fn stage2_plan_ids_and_record_mapping() {
    let spec = small_spec();
    let stage1 = run_stage1_campaign(&spec).expect("stage 1");
    let result =
        run_stage2_campaign(&spec, &stage1, &backend(), Stage2APrecision::Fp64).expect("stage 2");
    let kappa_count = spec.stage2.kappa_perp_values.len();
    assert_eq!(kappa_count, 2, "test must exercise kappa > 1 (id mapping)");
    assert!(!result.plan.is_empty(), "plan must not be empty");
    assert_eq!(result.scheme_b.len(), result.plan.len() * kappa_count);
    assert!(result.scheme_a.is_empty(), "only SchemeB enabled");
    // id 必須是 0..plan_len*kappa_count 的連續唯一序列（丟掉 κ 因子會退化成
    // 0,0,1,1,... 而立刻紅燈）。
    let expected_ids: Vec<u64> = (0..result.scheme_b.len() as u64).collect();
    let actual_ids: Vec<u64> = result.scheme_b.iter().map(|point| point.id).collect();
    assert_eq!(
        actual_ids, expected_ids,
        "ids must be contiguous and unique"
    );
    assert_eq!(
        actual_ids
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        expected_ids.len(),
        "ids must be unique"
    );

    for (index, point) in result.scheme_b.iter().enumerate() {
        let plan_index = index / kappa_count;
        let kappa_index = index % kappa_count;
        assert_eq!(
            point.id, index as u64,
            "scheme-B id must be plan_index * kappa_count + kappa_index"
        );
        assert_eq!(point.knobs, result.plan[plan_index].knobs);
        assert_eq!(
            point.kappa_perp.to_bits(),
            spec.stage2.kappa_perp_values[kappa_index].to_bits()
        );
        // 非負值 id 不得重複（確定性輸出鍵）。
        assert!(
            result
                .scheme_b
                .iter()
                .filter(|other| other.id == point.id)
                .count()
                == 1
        );
    }

    // refined_top_n = 1：恰有一點被以 refined_m_phason 重算（id 不變）。
    let refined: Vec<&SpectralActionPoint> = result
        .scheme_b
        .iter()
        .filter(|point| point.m_phason == spec.stage2.refined_m_phason)
        .collect();
    assert_eq!(refined.len(), 1, "exactly one point must be refined");
    assert_eq!(result.refined_points, 1);

    // 紀錄數量與 id 一一對應；未評欄位保持 NaN。
    let records = stage2_records(&result.scheme_b, &[], &[]);
    assert_eq!(records.len(), result.scheme_b.len());
    for (record, point) in records.iter().zip(result.scheme_b.iter()) {
        assert_eq!(record.id, point.id);
        assert_eq!(record.window_kind, point.knobs.window_kind as u8);
        assert_eq!(record.kappa_perp.to_bits(), point.kappa_perp.to_bits());
        assert_eq!(record.stage_reached, 2, "Stage2Spectrum");
        assert_eq!(record.dsi_amp.to_bits(), point.a1_over_mean.to_bits());
        assert!(
            record.m_gamma.is_nan(),
            "m_gamma not measured in this slice"
        );
        assert!(record.c_em_sq.is_nan(), "c_em_sq not measured");
    }
}

#[test]
fn spectral_action_density_matches_independent_ratio() {
    let spec = small_spec();
    let stage1 = run_stage1_campaign(&spec).expect("stage 1");
    let result =
        run_stage2_campaign(&spec, &stage1, &backend(), Stage2APrecision::Fp64).expect("stage 2");
    let point = result
        .scheme_b
        .iter()
        .find(|point| point.m_phason == spec.stage2.m_phason_2a)
        .expect("at least one non-refined point");
    let (a1, _ptp, _mean) = first_harmonic_and_ptp(&point.samples).expect("samples");
    assert_eq!(
        a1.to_bits(),
        point.a1_over_mean.to_bits(),
        "stored A1/mean must equal first_harmonic_and_ptp(samples)"
    );
    let expected = expected_scheme_b_samples(&spec, &point.knobs, point.kappa_perp);
    assert_eq!(expected.len(), spec.stage2.n_scales_2a);
    for (j, want) in expected.iter().enumerate() {
        assert_close(
            &format!("s_spec(j = {j}) vs Tr exp(-H^2/L^2)/sum(star0_proper)"),
            point.samples[j],
            *want,
        );
    }
}

#[test]
fn first_harmonic_and_ptp_are_defined_correctly() {
    // 常數序列：A1 = 0、ptp = 0。
    let constant = vec![3.0_f64; 8];
    let (a1, ptp, mean) = first_harmonic_and_ptp(&constant).expect("constant");
    assert!(a1.abs() < 1e-14, "constant sequence A1 must vanish: {a1}");
    assert_eq!(ptp, 0.0, "constant sequence ptp must be exactly zero");
    assert_eq!(mean, 3.0);

    // 單一第一傅立葉模態 x_j = 1 + 0.1 cos(2 pi j / N)：A1 = 0.1、ptp = 0.2。
    let n = 8usize;
    let samples: Vec<f64> = (0..n)
        .map(|j| 1.0 + 0.1 * (2.0 * std::f64::consts::PI * j as f64 / n as f64).cos())
        .collect();
    let (a1, ptp, _mean) = first_harmonic_and_ptp(&samples).expect("cosine");
    assert!(
        (a1 - 0.1).abs() < 1e-14,
        "A1 coefficient must be 2*|c1|: {a1}"
    );
    assert!((ptp - 0.2).abs() < 1e-14, "ptp = (max-min)/mean: {ptp}");
    // 第二諧波不得被誤算成 A1（正弦序列 A1 = 0）。
    let second: Vec<f64> = (0..n)
        .map(|j| 1.0 + 0.05 * (4.0 * std::f64::consts::PI * j as f64 / n as f64).cos())
        .collect();
    let (a1_second, _p, _m) = first_harmonic_and_ptp(&second).expect("second harmonic");
    assert!(
        a1_second.abs() < 1e-14,
        "second harmonic must not leak into A1"
    );
    // 兩點序列 [1, 3]：mean = 2、(max-min)/mean = 1；A1/mean 亦為 1。
    let two = vec![1.0_f64, 3.0];
    let (a1_two, ptp_two, mean_two) = first_harmonic_and_ptp(&two).expect("two-point");
    assert_eq!(mean_two, 2.0);
    assert!((a1_two - 1.0).abs() < 1e-15, "A1/mean = {a1_two}");
    assert!((ptp_two - 1.0).abs() < 1e-15, "ptp/mean = {ptp_two}");
}

#[test]
fn stage2_phasons_are_all_non_origin() {
    let spec = small_spec();
    let shifts = phason_shifts(spec.stage2.m_phason_2a, spec.stage1.phason_radius);
    assert_eq!(shifts.len(), spec.stage2.m_phason_2a);
    for shift in &shifts {
        assert_ne!(
            *shift,
            [0.0, 0.0, 0.0],
            "Stage 2A phason must be non-origin"
        );
    }
    // 協定外（奇數）會引入原點——這正是 P1 驗證拒絕奇數的原因（回歸鎖）。
    let odd = phason_shifts(3, spec.stage1.phason_radius);
    assert!(
        odd.contains(&[0.0, 0.0, 0.0]),
        "odd M_ph must expose the origin (documented hazard)"
    );
    // 官方 M_ph = 16 的高解析複核也必須全非原點。
    for shift in &phason_shifts(16, spec.stage1.phason_radius) {
        assert_ne!(*shift, [0.0, 0.0, 0.0]);
    }
}

fn synthetic_point(id: u64, a1_over_mean: f64) -> SpectralActionPoint {
    SpectralActionPoint {
        id,
        knobs: GeomKnobVector {
            w0: 0.7,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: WindowKind::HardStep,
            a_tau: 1.2591,
            r_par_cut: 5.0,
        },
        kappa_perp: 0.0,
        scheme: SchemeKind::SchemeB,
        m_phason: 2,
        a1_over_mean,
        ptp_over_mean: 2.0 * a1_over_mean,
        mean: 1.0,
        samples: vec![1.0, 1.0],
    }
}

#[test]
fn proper_volume_uses_unweighted_star0() {
    // SmoothCos2：star0_weighted = W_u * star0（部分 W_u < 1），兩者總和不同。
    let knobs = GeomKnobVector {
        w0: 0.8,
        sigma_w: 0.0,
        kappa_perp: 0.0,
        window_kind: WindowKind::SmoothCos2,
        a_tau: 1.2591,
        r_par_cut: 5.0,
    };
    let snapshot = D6LatticeEngine::new()
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("smooth geometry");
    let unweighted: f64 = snapshot.star0.iter().sum();
    let weighted: f64 = snapshot.star0_weighted.iter().sum();
    assert!(
        (unweighted - weighted).abs() > 1e-6,
        "test geometry must have W_u < 1 somewhere (unweighted {unweighted} vs weighted {weighted})"
    );
    let volume = proper_volume(&snapshot, 1.0).expect("volume");
    assert_eq!(
        volume.to_bits(),
        unweighted.to_bits(),
        "proper volume must be sum(star0), not sum(star0_weighted)"
    );
    assert!((volume - weighted).abs() > 1e-6);

    // 共形縮放：proper volume 仍 = sum(star0) / s^3（不是 star0_weighted/s^3）。
    let scale = 1.3_f64;
    let ctx = EvalContext::conformal(scale, [0.0; 3]);
    let scaled = D6LatticeEngine::new()
        .build_geometry(&knobs, &ctx)
        .expect("scaled geometry");
    let expected = scaled.star0.iter().sum::<f64>() / (scale * scale * scale);
    let actual = proper_volume(&scaled, scale).expect("scaled volume");
    assert!(
        (actual - expected).abs() <= 1e-12 * expected.abs(),
        "conformal proper volume mismatch: {actual} vs {expected}"
    );
    let weighted_scaled = scaled.star0_weighted.iter().sum::<f64>() / (scale * scale * scale);
    assert!((actual - weighted_scaled).abs() > 1e-8);
}

#[test]
fn refine_selection_is_capped_by_refined_top_n() {
    let mut spec = small_spec();
    spec.stage2.refined_top_n = 5;
    spec.stage2.refine_a1_over_mean_below = 0.5;
    let points: Vec<SpectralActionPoint> = (0..10)
        .map(|index| synthetic_point(index as u64, 0.001 * (index as f64 + 1.0)))
        .collect();
    let selected = select_refined_points(&spec, &points);
    assert_eq!(
        selected.len(),
        spec.stage2.refined_top_n,
        "refine must be capped at refined_top_n (no unbounded < threshold selection)"
    );
    let ids: Vec<u64> = selected.iter().map(|point| point.id).collect();
    assert_eq!(ids, vec![0, 1, 2, 3, 4], "only the lowest A1 points");
}

#[test]
fn hardstep_config_solves_once_per_scale_and_phason() {
    // 此測試計數的是 4V 全譜求解次數：以顯式 SolverMode 指定 Legacy4V。
    let mut spec = small_spec();
    spec.stage2.schemes = vec![SchemeKind::SchemeB, SchemeKind::SchemeA];
    let stage1 = run_stage1_campaign(&spec).expect("stage 1");
    let backend = C1EigenBackend::instrumented_reference().with_solver_mode(SolverMode::Legacy4V);
    let result =
        run_stage2_campaign(&spec, &stage1, &backend, Stage2APrecision::Fp64).expect("stage 2");
    let plan_len = result.plan.len();
    let n_s = spec.stage2.n_scales_2a;
    let m_ph = spec.stage2.m_phason_2a;
    // HardStep：每個 (j, shift) 恰好一次解（共用給全部 κ 與方案 A）。
    let spectrum_solves = plan_len * n_s * m_ph;
    // 高解析複核：每個方案各自 refined_top_n 點 × refined_m_phason × n_s。
    let refined_points = result.refined_points;
    let refine_solves = refined_points * spec.stage2.refined_m_phason * n_s;
    let expected = spectrum_solves + refine_solves;
    let calls = backend.eigenvalue_calls().expect("instrumented backend");
    assert_eq!(
        calls, expected,
        "HardStep dedupe: got {calls} solves, expected {expected} (plan {plan_len}, refined {refined_points})"
    );
    // 沒有去重會是 plan × n_s × m_ph × (κ + 方案A) + refine。
    let naive = plan_len * n_s * m_ph * (spec.stage2.kappa_perp_values.len() + 1) + refine_solves;
    assert!(
        calls < naive,
        "dedupe must beat naive count: {calls} vs {naive}"
    );
}

#[test]
fn top_k_selection_spreads_over_w0_slices() {
    let mut spec = small_spec();
    spec.stage2.stratified_slices = 3;
    spec.stage2.top_k_per_window = 3;
    spec.stage2.top_k_window_kinds = vec![WindowKind::HardStep];
    let stage1 = run_stage1_campaign(&spec).expect("stage 1");
    let plan = select_stage2_configs(&spec, &stage1).expect("selection");
    let slices = spec.stage2.stratified_slices;
    let span = spec.geometry.w0_max - spec.geometry.w0_min;
    let width = span / slices as f64;
    let slice_of = |w0: f64| -> usize {
        (((w0 - spec.geometry.w0_min) / width).floor().max(0.0) as usize).min(slices - 1)
    };
    let top_k: Vec<_> = plan.iter().filter(|entry| entry.role == "top_k").collect();
    assert_eq!(top_k.len(), 3);
    let mut covered = std::collections::BTreeSet::new();
    for entry in &top_k {
        covered.insert(slice_of(entry.knobs.w0));
    }
    assert_eq!(
        covered.len(),
        3,
        "top-k must cover all three w0 slices (O(w0^9) cost guard); got {covered:?}"
    );
}

/// TA P0 回歸鎖：Conformal 主動縮放必須先 unscale 成 proper 表示，否則
/// s_spec(s=φ) 會相對 s_spec(s=1) 產生 50–150% 假漂移。
/// 以 M_ph = 4 反演對稱非原點相子平均，比較 HardStep(0.80) 與
/// SmoothCos4(0.80) 的方案 B（κ = 0.25）與方案 A。
#[test]
fn test_stage2a_spectral_action_is_ln_phi_periodic() {
    let spec = small_spec();
    let shifts = phason_shifts(4, spec.stage1.phason_radius);
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let backend = C1EigenBackend::instrumented_reference();

    let density_at = |knobs: &GeomKnobVector, kappa: f64, scheme: SchemeKind, scale: f64| {
        let engine = D6LatticeEngine::new();
        let lambda = spec.stage2.lambda;
        let mut sum = 0.0_f64;
        for shift in &shifts {
            let ctx = EvalContext::conformal(
                scale,
                [shift[0] * scale, shift[1] * scale, shift[2] * scale],
            );
            let mut snapshot = engine
                .build_geometry(knobs, &ctx)
                .expect("periodicity geometry");
            unscale_conformal_to_proper(&mut snapshot, scale);
            let volume = proper_volume(&snapshot, 1.0).expect("periodicity volume");
            let h = match scheme {
                SchemeKind::SchemeB => {
                    let potentials =
                        perp_wall_potentials(kappa, &snapshot.window_weight).expect("potentials");
                    assemble_wilson_dirac_with_wall(&snapshot, None, Some(&potentials))
                        .expect("wall operator")
                }
                SchemeKind::SchemeA => {
                    assemble_wilson_dirac_scheme_a(&snapshot, None).expect("scheme A operator")
                }
            };
            let n = SPINOR_COMPONENTS * snapshot.vertex_count();
            let evals = backend.eigenvalues(n, &h).expect("eigensolve");
            let mut trace = 0.0_f64;
            for &eval in &evals {
                trace += (-eval * eval / (lambda * lambda)).exp();
            }
            sum += trace / volume;
        }
        sum / shifts.len() as f64
    };

    for (label, kind) in [
        ("HardStep", WindowKind::HardStep),
        ("SmoothCos4", WindowKind::SmoothCos4),
    ] {
        let knobs = GeomKnobVector {
            w0: 0.80,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: kind,
            a_tau: 1.2591,
            r_par_cut: 5.0,
        };
        for (scheme_label, scheme, kappa) in [
            ("SchemeB(kappa=0.25)", SchemeKind::SchemeB, 0.25),
            ("SchemeA", SchemeKind::SchemeA, 0.0),
        ] {
            let one = density_at(&knobs, kappa, scheme, 1.0);
            let golden = density_at(&knobs, kappa, scheme, phi);
            let relative = (golden - one).abs() / one.abs();
            assert!(
                relative < 1e-12,
                "{label}/{scheme_label}: s_spec(phi) = {golden:.17e} vs s_spec(1) = {one:.17e}, relative drift {relative:.3e}"
            );
        }
    }
}

/// v1.3：Stage 2A 的兩個相子必須是**獨立方向**（不得互為 ±c⊥ 反演對）。
#[test]
fn stage2a_phason_pair_is_independent_direction() {
    let spec = small_spec();
    let shifts = stage2a_phason_shifts(spec.stage2.m_phason_2a, spec.stage1.phason_radius);
    assert_eq!(shifts.len(), 2);
    for shift in &shifts {
        assert_ne!(*shift, [0.0, 0.0, 0.0], "phason must be non-origin");
        let norm = (shift[0] * shift[0] + shift[1] * shift[1] + shift[2] * shift[2]).sqrt();
        assert!(norm > 0.0);
    }
    let negated = [-shifts[1][0], -shifts[1][1], -shifts[1][2]];
    assert_ne!(
        shifts[0], negated,
        "two phasons must not be a +/- inversion pair"
    );
    // 反演對池的取法：偶數 m 時每對只取正方向成員。
    let four = stage2a_phason_shifts(4, spec.stage1.phason_radius);
    assert_eq!(four.len(), 4);
    for index in 0..4 {
        for other in (index + 1)..4 {
            let negated = [-four[other][0], -four[other][1], -four[other][2]];
            assert_ne!(four[index], negated);
        }
    }
}

/// FP32 粗篩與 FP64 在 Stage 2A 觀測量上必須一致到 1e-3（無 accel feature 時
/// 兩者都走 FP64，差異為 0；有 feature 時才是真正的 FP32 vs FP64 對照）。
#[test]
fn fp32_screening_matches_fp64_stage2a() {
    let spec = small_spec();
    let stage1 = run_stage1_campaign(&spec).expect("stage 1");
    let backend = C1EigenBackend::select();
    let fp64 = run_stage2_campaign(&spec, &stage1, &backend, Stage2APrecision::Fp64)
        .expect("fp64 stage 2");
    let fp32 = run_stage2_campaign(&spec, &stage1, &backend, Stage2APrecision::Fp32Screen)
        .expect("fp32 stage 2");
    assert_eq!(fp64.scheme_b.len(), fp32.scheme_b.len());
    for (reference, screened) in fp64.scheme_b.iter().zip(fp32.scheme_b.iter()) {
        let scale = reference.a1_over_mean.abs().max(1e-12);
        let relative = (screened.a1_over_mean - reference.a1_over_mean).abs() / scale;
        assert!(
            relative < 1e-3,
            "FP32 vs FP64 A1/mean drift {relative:.3e} (window {:?}, kappa {})",
            screened.knobs.window_kind,
            screened.kappa_perp
        );
    }
    // refine 一律 FP64：兩次執行的 refined 點 A1 應逐位元相同（screening 不影響）。
    for (reference, screened) in fp64.scheme_b.iter().zip(fp32.scheme_b.iter()) {
        if reference.m_phason == spec.stage2.refined_m_phason {
            assert_eq!(
                reference.a1_over_mean.to_bits(),
                screened.a1_over_mean.to_bits()
            );
        }
    }
}
// =============================================================================
// E8SIM-12（D7）：加速 GEMM／全譜求解器接進 Stage 2B/2C 的接線鎖
// =============================================================================

/// 與 pipeline 的 stage2_canonical_snapshot 相同的 canonical 網格（測試側重建）。
fn canonical_snapshot_for(point: &SpectralActionPoint) -> sim_geom::DecMeshSnapshot {
    let canvas = GeomKnobVector {
        kappa_perp: 0.0,
        ..point.knobs
    };
    D6LatticeEngine::new()
        .build_geometry(&canvas, &EvalContext::canonical())
        .expect("canonical snapshot")
}

/// 方案 B 的 H_W[1]（帶 V_perp·β；HardStep／κ=0 時與未加權逐位元相同）。
fn scheme_b_operator(
    point: &SpectralActionPoint,
    snapshot: &sim_geom::DecMeshSnapshot,
) -> Vec<[f64; 2]> {
    let potentials =
        perp_wall_potentials(point.kappa_perp, &snapshot.window_weight).expect("potentials");
    assemble_wilson_dirac_with_wall(snapshot, None, Some(&potentials)).expect("H_W")
}

#[cfg(not(all(feature = "accel-accelerate", target_os = "macos")))]
fn assert_bits(label: &str, lhs: f64, rhs: f64) {
    // 2V 手性為預設路徑：與舊 4V 入口只要求 <1e-9（已無隱形環境變數切換）。
    assert!(
        (lhs - rhs).abs() < 1.0e-9,
        "{label} within 1e-9 (abs): lhs = {lhs:.17e}, rhs = {rhs:.17e}"
    );
}

/// 預設路徑（feature 關閉＝PureRustComplexGemm；feature 開啟＝Accelerate）：
/// 接線後的 G5／Caliper 必須與合流前的舊入口【逐位元相同】。
///
/// 本測試不開 feature，因此驗證的是 PureRust GEMM 路徑與舊
/// cavity_caliper_on_operator_with_solver／measure_g5_detailed_window_wall_with_solver
/// 的位元一致性（D7 紅線：沒開 feature 的預設行為合流前後不變）。
#[cfg(not(all(feature = "accel-accelerate", target_os = "macos")))]
#[test]
fn wired_default_path_is_bitwise_identical_to_legacy_entries() {
    let spec = small_spec();
    let point = synthetic_point(0, 0.01);
    let backend = backend();
    let snapshot = canonical_snapshot_for(&point);
    let h = scheme_b_operator(&point, &snapshot);

    let legacy_caliper = sim_fields::cavity_caliper_on_operator_with_solver(
        &snapshot,
        &h,
        spec.stage2.caliper_r_win,
        spec.geometry.a_tau,
        spec.stage2.lambda,
        spec.stage2.caliper_n_half,
        backend.as_solver(),
    )
    .expect("legacy caliper entry");
    let wired_caliper =
        evaluate_caliper_point(&spec, &point, &backend).expect("wired caliper entry");
    assert_bits("caliper z_b", legacy_caliper.z_b, wired_caliper.z_b);
    assert_bits("caliper z_e", legacy_caliper.z_e, wired_caliper.z_e);
    assert_bits(
        "caliper c_EM^2",
        legacy_caliper.c_em_sq,
        wired_caliper.c_em_sq,
    );

    let legacy_g5 = sim_fields::measure_g5_detailed_window_wall_with_solver(
        &snapshot,
        spec.stage2.g5_seed,
        point.kappa_perp,
        backend.as_solver(),
    )
    .expect("legacy G5 entry");
    let wired_g5 =
        run_stage2_g5(&spec, std::slice::from_ref(&point), &backend).expect("wired G5 entry");
    assert_eq!(wired_g5.len(), 1);
    assert_bits("G5 m_gamma", legacy_g5.m_gamma, wired_g5[0].m_gamma);
    assert_bits("G5 term_h1", legacy_g5.term_h1, wired_g5[0].term_h1);
    assert_bits("G5 term_h2", legacy_g5.term_h2, wired_g5[0].term_h2);
}

/// E8SIM-12：GEMM=PureRust 與 GEMM=Accelerate 在接線後的 G5／Caliper 上，
/// 同一求解器下分量必須一致到 1e-14。
///
/// c_EM² 是兩個小量的比值（Z_E 相消放大約 500x），沿用 L2 已核准的兩層判準：
/// 分量 < 1e-14、比值 < 1e-12；不可為了比值 < 1e-14 要求 gemm 逐位元。
#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
#[test]
fn accelerate_gemm_matches_pure_rust_in_wired_g5_and_caliper() {
    use sim_fields::gemm::PureRustComplexGemm;

    // r_win = 2.10 與 G1 差分審計同一個小腔體操作點（z_e 相消放大幅度已知）。
    let mut spec = small_spec();
    spec.stage2.caliper_r_win = 2.10;
    let point = synthetic_point(0, 0.01);
    let backend = backend();
    let snapshot = canonical_snapshot_for(&point);
    let h = scheme_b_operator(&point, &snapshot);
    let n = SPINOR_COMPONENTS * snapshot.vertex_count();
    let (evals, evecs) = backend
        .as_solver()
        .solve_complex_hermitian(n, &h)
        .expect("spectrum for gemm comparison");
    let field = sim_fields::pure_gauge_phases(&snapshot, spec.stage2.g5_seed);

    // G5：wired（Accelerate GEMM）vs PureRust GEMM。
    let pure_duhamel = sim_fields::duhamel_second_variation_with_gemm(
        &snapshot,
        &evals,
        &evecs,
        &field,
        sim_fields::dirac::SPECTRAL_LAMBDA_MAIN,
        &PureRustComplexGemm,
    )
    .expect("pure gemm duhamel");
    let pure_m_gamma = sim_fields::m_gamma_from_duhamel(pure_duhamel.0, pure_duhamel.1);
    let wired_g5 =
        run_stage2_g5(&spec, std::slice::from_ref(&point), &backend).expect("wired G5 entry");
    let g5_deltas = [
        (pure_duhamel.0 - wired_g5[0].term_h2).abs(),
        (pure_duhamel.1 - wired_g5[0].term_h1).abs(),
        (pure_m_gamma - wired_g5[0].m_gamma).abs(),
    ];
    println!(
        "[E8SIM-12][wired][g5][gemm] pure_vs_accel abs_deltas(term_h2,term_h1,m_gamma) = [{:.3e}, {:.3e}, {:.3e}]",
        g5_deltas[0], g5_deltas[1], g5_deltas[2]
    );
    for delta in g5_deltas {
        assert!(
            delta < 1.0e-14,
            "G5 gemm path difference {delta:e} >= 1e-14"
        );
    }

    // Caliper：wired（Accelerate GEMM）vs PureRust GEMM。
    let pure_caliper = sim_fields::cavity_caliper_on_operator_with_gemm(
        &snapshot,
        &h,
        spec.stage2.caliper_r_win,
        spec.geometry.a_tau,
        spec.stage2.lambda,
        spec.stage2.caliper_n_half,
        backend.as_solver(),
        &PureRustComplexGemm,
    )
    .expect("pure gemm caliper");
    let wired_caliper =
        evaluate_caliper_point(&spec, &point, &backend).expect("wired caliper entry");
    let caliper_component_deltas = [
        (pure_caliper.z_b - wired_caliper.z_b).abs(),
        (pure_caliper.z_e - wired_caliper.z_e).abs(),
    ];
    let caliper_ratio_delta = (pure_caliper.c_em_sq - wired_caliper.c_em_sq).abs();
    println!(
        "[E8SIM-12][wired][caliper][gemm] pure_vs_accel component_deltas(z_b,z_e) = [{:.3e}, {:.3e}] c_EM^2_delta = {:.3e}",
        caliper_component_deltas[0], caliper_component_deltas[1], caliper_ratio_delta
    );
    for delta in caliper_component_deltas {
        assert!(
            delta < 1.0e-14,
            "caliper component gemm difference {delta:e} >= 1e-14"
        );
    }
    assert!(
        caliper_ratio_delta < 1.0e-12,
        "caliper c_EM^2 ratio difference {caliper_ratio_delta:e} >= 1e-12 (wave3 physics lock)"
    );
}

/// --solver-mrrr（zheevr$NEWLAPACK）與預設 zheevd_ 在同一點的
/// m_gamma／c_EM² 必須落在 1e-12 內（TA amendment 的物理等價依據）。
#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
#[test]
fn mrrr_solver_matches_zheevd_in_wired_g5_and_caliper() {
    let mut spec = small_spec();
    spec.stage2.caliper_r_win = 2.10;
    let point = synthetic_point(0, 0.01);
    let zheevd_backend = C1EigenBackend::select();
    let mrrr_backend = C1EigenBackend::select_mrrr();
    assert!(zheevd_backend.is_accelerated());
    assert!(mrrr_backend.is_accelerated());

    let caliper_zheevd =
        evaluate_caliper_point(&spec, &point, &zheevd_backend).expect("zheevd caliper");
    let caliper_mrrr = evaluate_caliper_point(&spec, &point, &mrrr_backend).expect("mrrr caliper");
    let caliper_delta = (caliper_zheevd.c_em_sq - caliper_mrrr.c_em_sq).abs();
    println!(
        "[E8SIM-12][wired][caliper][solver] zheevd_c_EM^2={:.17e} mrrr_c_EM^2={:.17e} |delta|={caliper_delta:.3e}",
        caliper_zheevd.c_em_sq, caliper_mrrr.c_em_sq
    );
    assert!(
        caliper_delta < 1.0e-12,
        "MRRR vs zheevd c_EM^2 difference {caliper_delta:e} >= 1e-12"
    );

    let g5_zheevd =
        run_stage2_g5(&spec, std::slice::from_ref(&point), &zheevd_backend).expect("zheevd g5");
    let g5_mrrr =
        run_stage2_g5(&spec, std::slice::from_ref(&point), &mrrr_backend).expect("mrrr g5");
    let g5_delta = (g5_zheevd[0].m_gamma - g5_mrrr[0].m_gamma).abs();
    println!(
        "[E8SIM-12][wired][g5][solver] zheevd_m_gamma={:.17e} mrrr_m_gamma={:.17e} |delta|={g5_delta:.3e}",
        g5_zheevd[0].m_gamma, g5_mrrr[0].m_gamma
    );
    assert!(
        g5_delta < 1.0e-12,
        "MRRR vs zheevd m_gamma difference {g5_delta:e} >= 1e-12"
    );

    // 階段摘要與 meta 用的後端揭露：MRRR 名字＋fallbacks 計數。
    let summary = mrrr_backend.summary_line();
    assert!(
        summary.contains("gemm=apple-accelerate-cblas-zgemm-fp64"),
        "{summary}"
    );
    assert!(
        summary.contains("solver=apple-accelerate-zheevr-newlapack-fp64"),
        "{summary}"
    );
    assert_eq!(mrrr_backend.solver_fallbacks(), 0);
}

/// .e8meta.json 必須真的記錄 gemm／solver（JSON 解析斷言）。
#[test]
fn wired_backend_metadata_is_recorded_in_e8meta_json() {
    let backend = backend();
    let meta =
        E8Meta::new(3, PruningMode::UnprunedSweep, None, None).with_backend(backend.backend_meta());
    let json = meta_json_with_run_report(&meta, &RunReport::default());
    let parsed = parse_json(&json);
    let backend_block = parsed
        .get("backend")
        .expect("backend block must be present in .e8meta.json");
    assert_eq!(
        backend_block.get("gemm").and_then(JsonValue::as_str),
        Some(backend.gemm_descriptor().name)
    );
    assert_eq!(
        backend_block.get("solver").and_then(JsonValue::as_str),
        Some(backend.descriptor().name)
    );
    assert_eq!(
        backend_block
            .get("solver_fallbacks")
            .and_then(JsonValue::as_u64),
        Some(0)
    );
    // 未掛 backend 時必須是明確 null，不是欄位消失。
    let plain = parse_json(&E8Meta::new(0, PruningMode::UnprunedSweep, None, None).to_json());
    assert!(matches!(plain.get("backend"), Some(JsonValue::Null)));
}

// ---- 測試用最小 JSON 解析器（零外部依賴；沿用 runtime_and_dedup.rs 的實作）----
#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
#[test]
fn checkpoint_backend_fingerprint_prevents_cross_backend_replay() {
    use sim_search::pipeline::{run_stage2_g5_with_runtime, StageRuntime};
    use sim_search::runtime::{Checkpoint, NoProgress, RuntimeConfig, RuntimePools};

    let spec = small_spec();
    let point = synthetic_point(0, 0.01);
    let root = std::env::temp_dir().join(format!(
        "e8sim12-ckpt-backend-{}-{}",
        std::process::id(),
        line!()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    let checkpoint_path = root.join(".e8ckpt");
    let config = RuntimeConfig::default();
    let pools = RuntimePools::build(config.pools).expect("pools");
    let progress = NoProgress;
    let zheevd_backend = C1EigenBackend::select();
    let mrrr_backend = C1EigenBackend::select_mrrr();

    // 1) 預設（zheevd）寫入 1 筆檢查點。
    {
        let checkpoint = Checkpoint::create(&checkpoint_path).expect("create ckpt");
        let runtime = StageRuntime {
            config: &config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        run_stage2_g5_with_runtime(
            &spec,
            std::slice::from_ref(&point),
            &zheevd_backend,
            &runtime,
        )
        .expect("zheevd g5");
        assert_eq!(
            checkpoint.len(),
            1,
            "one unique G5 operator must be checkpointed"
        );
    }

    // 2) 切 MRRR 以 --resume 同目錄重跑：backend 指紋不同 → replay_count 必須為 0。
    let mrrr_value;
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, true).expect("resume ckpt");
        let runtime = StageRuntime {
            config: &config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (g5, _report) = run_stage2_g5_with_runtime(
            &spec,
            std::slice::from_ref(&point),
            &mrrr_backend,
            &runtime,
        )
        .expect("mrrr g5");
        assert_eq!(
            checkpoint.replay_count(),
            0,
            "cross-backend resume must not replay zheevd values"
        );
        mrrr_value = g5[0];
    }
    // 重算值必須等於獨立 MRRR 執行（逐位元），證明不是舊 zheevd 值。
    let mrrr_fresh =
        run_stage2_g5(&spec, std::slice::from_ref(&point), &mrrr_backend).expect("fresh mrrr g5");
    assert_eq!(
        mrrr_value.m_gamma.to_bits(),
        mrrr_fresh[0].m_gamma.to_bits()
    );
    assert_eq!(
        mrrr_value.term_h1.to_bits(),
        mrrr_fresh[0].term_h1.to_bits()
    );
    assert_eq!(
        mrrr_value.term_h2.to_bits(),
        mrrr_fresh[0].term_h2.to_bits()
    );

    // 3) 回到 zheevd resume：同 backend 必須重放 1 筆且值逐位元不變（回歸）。
    let zheevd_fresh = run_stage2_g5(&spec, std::slice::from_ref(&point), &zheevd_backend)
        .expect("fresh zheevd g5");
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, true).expect("resume ckpt 2");
        let runtime = StageRuntime {
            config: &config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (g5, _report) = run_stage2_g5_with_runtime(
            &spec,
            std::slice::from_ref(&point),
            &zheevd_backend,
            &runtime,
        )
        .expect("zheevd resume g5");
        assert_eq!(
            checkpoint.replay_count(),
            1,
            "same-backend resume must replay exactly the zheevd record"
        );
        assert_eq!(g5[0].m_gamma.to_bits(), zheevd_fresh[0].m_gamma.to_bits());
        assert_eq!(g5[0].term_h1.to_bits(), zheevd_fresh[0].term_h1.to_bits());
        assert_eq!(g5[0].term_h2.to_bits(), zheevd_fresh[0].term_h2.to_bits());
    }
    let _ = std::fs::remove_dir_all(&root);
}
