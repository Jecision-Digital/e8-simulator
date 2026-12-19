//! E8SIM-4 黃金回歸鎖：Paper 5 G2/G3/G5 與複數厄米特徵解。
//!
//! 唯一權威來源：`phase11/e8_stage0a_spectral_action_smoke.rs`（PO 裁決）。
//! wave2/wave3 不作為實作來源。
//!
//! 1. `test_dirac_is_hermitian`：canonical 7.50（V=303、E=1290、4V=1212）厄米性
//! 2. `test_u1_gauge_covariance`：stage0a 固定種子 gauge 軌道精確協變（rel < 1e-14）
//! 3. `test_pure_gauge_s_second_derivative`：debug 友善小腔體，M_γ 定案公式
//!    （`denom > 1e-6`、`m_gamma = max(|S''|, |S''|/denom)`、退化回 NaN）
//! 4. `test_hermitian_eigensolver_residuals`：n = 8..64 殘差 < 1e-12、升序、欄連續
//! 5. `test_deterministic_links`：同種子相位逐位元相同＋SplitMix64 已知向量
//! 6. `test_smooth_cos4_gauge_and_m_gamma`：SmoothCos4 真加權＋方案 B（譜與 HardStep 實質相異、G2/G3 < 1e-14、G5 m_gamma < 1e-12）
//! 7. `test_window_wall_degenerate_continuity_is_bitwise`：κ = 0／HardStep 逐位元退化鎖
//! 8. `test_window_wall_never_touches_off_diagonal_blocks`：方案 X 負向鎖
//! 9. `test_window_wall_numerical_guardrails`：`W_MIN`／`V_MAX` 邊界與錯誤路徑
//! 10. `test_eigensolver_injection_entry_points`：`&dyn HermitianEigensolver` 注入入口
//! 11. `test_paper5_table2_canonical_m_gamma`（`#[ignore]`，release 專用）：正典 1212×1212 全譜 Duhamel，對照 Paper 5 Table 2（|S''|≈1.21e-13、rel≈8.05e-15）
//! 12. `test_scheme_a_hardstep_is_bitwise_identical_to_unweighted`：方案 A（E8SIM-8C）退化連續性，HardStep 矩陣全元素 to_bits 一致
//! 13. `test_scheme_a_smooth_cos4_spectrum_and_gates`：方案 A 真加權譜差＋G2/G3/G5 鎖
//! 14. `test_scheme_a_extreme_weights_never_collapse_to_m0`：W = 1e-12／0.0 極端退耦鎖（嚴防方案 X 假輕模）
//! 15. `test_scheme_a_eigensolver_injection_entry_points`：方案 A 求解器注入入口（CountingSolver）
//!
//! 尺寸策略：G2/G3 用引擎正典 `r_par_cut = 7.5 -> r_int = 4.5`（4V=1212）。
//! G5 的預設 debug 測試用小腔體（`r_par_cut = 5.0`，4V=124），因為 stage0a 的
//! G5 需要 H_W[1] 全譜；1212×1212 的 Householder+QL 在 debug 模式不可行。
//! 正典 Table 2 對照以 release 模式、`--ignored` 一次性執行（見 gates.log 附錄）。

use std::sync::atomic::{AtomicUsize, Ordering};

use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::traits::{BackendKind, GeometryEngine, HermitianEigensolver, SolverDescriptor};
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};

use sim_fields::dirac::{
    assemble_wilson_dirac, assemble_wilson_dirac_scheme_a, assemble_wilson_dirac_with_wall,
    duhamel_second_variation, gauge_covariance_error_scheme_a, hermiticity_error,
    interior_diag_sum, measure_g5_scheme_a, measure_g5_scheme_a_with_solver,
    scheme_a_diagonal_mass, spectrum_scheme_a, DIRAC_MASS_M0, SPECTRAL_LAMBDA_MAIN, WILSON_RW,
};
use sim_fields::eigensolver::{
    eigen_residual, orthonormality_error, PureRustHermitianEigensolver, MAX_AUDIT_ABS_ERROR,
    SOLVER_NAME,
};
use sim_fields::gates::{
    m_gamma_from_duhamel, measure_g2_window_wall, measure_g3_window_wall, measure_g5_detailed,
    measure_g5_detailed_window_wall, measure_g5_detailed_window_wall_with_solver,
    measure_g5_detailed_with_solver, FieldGateErrors, G2_HERMITICITY_TOL, G3_GAUGE_COV_TOL,
    M_GAMMA_DENOM_FLOOR, M_GAMMA_TOL,
};
use sim_fields::links::{
    gauge_covariance_error, gauge_covariance_error_seeded, gauge_transform_phases,
    generate_gauge_angles, pure_gauge_phases, u1_link, u1_phases, SplitMix64,
};
use sim_fields::window_wall::{
    assemble_wilson_dirac_window_wall, effective_window_weight, perp_wall_potential,
    perp_wall_potentials, spectrum_window_wall, V_MAX, W_MIN,
};
use sim_fields::FieldsError;

/// 引擎正典 Paper 5 腔體（stage0a:60-62：R_BOX=7.5 -> R_INT=4.5）。
const CANONICAL_R_PAR_CUT: f64 = 7.5;

/// G5 debug 小腔體（僅縮小尺寸；公式與門檻不變）。
const SMALL_CAVITY_R_PAR_CUT: f64 = 5.0;

/// stage0a:725 的 G3 gauge 固定種子。
const STAGE0A_GAUGE_SEED: u64 = 0x0A11_CE55_1234_5678;

/// stage0a:1788 的 G5 純規範固定種子。
const STAGE0A_G5_SEED: u64 = 0x5EED_0A5A_0000_0002;

/// E8SIM-8B 真加權測試的內空間背景勢曲率 `kappa_perp`（FP64 精確可表示）。
const SMOOTH_COS4_KAPPA_PERP: f64 = 0.25;

/// Paper 5 Table 2 正典基準（R_int=4.5, V=303, Λ=1.20）。
const TABLE2_TERM_ABS: f64 = 7.505_264;
const TABLE2_ABS_S2: f64 = 1.208e-13;
const TABLE2_REL: f64 = 8.047e-15;
const TABLE2_MIN_ABS_LAMBDA: f64 = 0.514_820;
const TABLE2_LAMBDA_MAX: f64 = 5.106_139;

fn build_snapshot(r_par_cut: f64, window_kind: WindowKind) -> DecMeshSnapshot {
    let knobs = GeomKnobVector {
        window_kind,
        ..GeomKnobVector::canonical_hard(r_par_cut)
    };
    D6LatticeEngine::new()
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("canonical D6->H3 geometry must build")
}

#[test]
fn test_dirac_is_hermitian() {
    let snap = build_snapshot(CANONICAL_R_PAR_CUT, WindowKind::HardStep);
    let n_v = snap.vertex_count();
    let n_e = snap.edge_count();
    let n = 4 * n_v;
    println!("[G2] canonical r_par_cut = {CANONICAL_R_PAR_CUT}: V = {n_v}, E = {n_e}, 4V = {n}");
    assert_eq!(n_v, 303, "DoR 正典錨點 V 應為 303");
    assert_eq!(n_e, 1290, "DoR 正典錨點 E 應為 1290");
    assert_eq!(n, 1212, "票面黃金鎖：canonical 4V 應為 1212");

    let h = assemble_wilson_dirac(&snap, None).expect("H_W[1] assembly must succeed");
    let (max_err, max_abs) = hermiticity_error(&h, n);
    let rel = if max_abs > 0.0 {
        max_err / max_abs
    } else {
        0.0
    };
    println!(
        "[G2] max|H-H†| = {max_err:.3e}, max|H| = {max_abs:.3e}, rel = {rel:.3e} (threshold {G2_HERMITICITY_TOL:.0e})"
    );
    assert!(
        rel < G2_HERMITICITY_TOL,
        "G2 relative hermiticity {rel:.3e} exceeds {G2_HERMITICITY_TOL:.0e}"
    );
}

/// E8SIM-3A：確認 Wilson 對角吃到 `snapshot.diag_sum` 的邊界增量。
#[test]
fn test_dirac_diagonal_includes_boundary_diag() {
    let snap = build_snapshot(CANONICAL_R_PAR_CUT, WindowKind::HardStep);
    let n_v = snap.vertex_count();
    assert_eq!(n_v, 303);
    let view = snap.as_view();
    let interior = interior_diag_sum(&view);

    let mut with_boundary = 0usize;
    let mut non_increasing = 0usize;
    let mut max_increment = 0.0_f64;
    let mut max_increment_vertex = 0usize;
    let mut min_diff = f64::INFINITY;
    let mut min_diff_vertex = 0usize;
    for v in 0..n_v {
        let inc = snap.diag_sum[v] - interior[v];
        if inc < min_diff {
            min_diff = inc;
            min_diff_vertex = v;
        }
        if inc > 0.0 {
            with_boundary += 1;
            if inc > max_increment {
                max_increment = inc;
                max_increment_vertex = v;
            }
        } else {
            non_increasing += 1;
        }
    }
    println!(
        "[diag] {with_boundary}/{n_v} vertices carry boundary increment (non-increasing {non_increasing}); max increment = {max_increment:.6e} at v={max_increment_vertex}; min diff = {min_diff:.6e} at v={min_diff_vertex}"
    );
    assert!(
        with_boundary > 0,
        "no vertex carries a boundary diag increment"
    );
    // 實測 232/303（71 個內域頂點在 roundoff 內相等；DoR 舉例 170，照實回報差異）。
    assert_eq!(
        with_boundary, 232,
        "邊界增量頂點數偏離本輪鎖定值 232/303（實際 {with_boundary}）"
    );
    assert!(
        min_diff > -1.0e-12,
        "interior-only sum exceeded diag_sum beyond roundoff at v={min_diff_vertex}: {min_diff:.3e}"
    );

    let h = assemble_wilson_dirac(&snap, None).expect("H_W[1] must assemble");
    let n = 4 * n_v;
    let mut probes = vec![0usize, max_increment_vertex, n_v / 2, n_v - 1];
    probes.sort_unstable();
    probes.dedup();
    for &v in &probes {
        let expected = DIRAC_MASS_M0 + 0.5 * WILSON_RW * snap.diag_sum[v] / snap.star0[v];
        for i in 0..4 {
            let diag = h[(4 * v + i) * n + (4 * v + i)];
            let beta = if i < 2 { 1.0 } else { -1.0 };
            assert!(
                (diag[0] - beta * expected).abs() < 1.0e-15,
                "H diagonal mismatch at v={v}, i={i}: {} vs {}",
                diag[0],
                beta * expected
            );
            assert_eq!(diag[1], 0.0);
        }
    }
    // 至少一個 fixed-point probe 必須落在有邊界增量的頂點上。
    assert!(snap.diag_sum[max_increment_vertex] > interior[max_increment_vertex]);
}

#[test]
fn test_u1_gauge_covariance() {
    let snap = build_snapshot(CANONICAL_R_PAR_CUT, WindowKind::HardStep);
    let n = 4 * snap.vertex_count();
    let phi = generate_gauge_angles(snap.vertex_count(), STAGE0A_GAUGE_SEED);
    let (max_err, max_abs) =
        gauge_covariance_error(&snap, &phi).expect("gauge covariance measurement must succeed");
    let rel = if max_abs > 0.0 {
        max_err / max_abs
    } else {
        0.0
    };
    println!(
        "[G3] canonical V = {}, 4V = {n}: max|H[U^g] - G H[1] G†| = {max_err:.3e}, max|H| = {max_abs:.3e}, rel = {rel:.3e} (threshold {G3_GAUGE_COV_TOL:.0e})",
        snap.vertex_count()
    );
    assert!(
        rel < G3_GAUGE_COV_TOL,
        "G3 gauge covariance {rel:.3e} exceeds {G3_GAUGE_COV_TOL:.0e}"
    );

    // 便捷入口必須使用同一 stage0a 固定種子，量到同一個誤差。
    let (seeded_err, seeded_abs) = gauge_covariance_error_seeded(&snap, STAGE0A_GAUGE_SEED)
        .expect("seeded covariance must succeed");
    assert_eq!(seeded_err.to_bits(), max_err.to_bits());
    assert_eq!(seeded_abs.to_bits(), max_abs.to_bits());

    // 票面連結級規範變換 U_e -> exp(i(lambda_v - lambda_u)) U_e：
    // A_e -> A_e + lambda_v - lambda_u（與 G3 的 stage0a 慣例只差參數反號）。
    let lambda = generate_gauge_angles(snap.vertex_count(), STAGE0A_GAUGE_SEED ^ 0xF00D);
    let zero_phases = vec![0.0_f64; snap.edge_count()];
    let transformed = gauge_transform_phases(&snap, &zero_phases, &lambda)
        .expect("ticket-spec gauge transform must succeed");
    for eid in 0..snap.edge_count() {
        let u = snap.edge_u[eid] as usize;
        let v = snap.edge_v[eid] as usize;
        assert_eq!(
            transformed[eid].to_bits(),
            (lambda[v] - lambda[u]).to_bits()
        );
        let link = u1_link(transformed[eid]);
        assert!((link[0].hypot(link[1]) - 1.0).abs() < 1.0e-15);
    }
}

#[test]
fn test_pure_gauge_s_second_derivative() {
    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let n_v = snap.vertex_count();
    let n = 4 * n_v;
    println!(
        "[G5] small cavity r_par_cut = {SMALL_CAVITY_R_PAR_CUT}: V = {n_v}, 4V = {n} (debug-friendly size)"
    );

    let g5 = measure_g5_detailed(&snap, STAGE0A_G5_SEED)
        .expect("G5 pipeline (eigensolve + Duhamel) must succeed");
    let denom = g5.term_h1.abs() + g5.term_h2.abs();
    println!(
        "[G5] pure-gauge field: H_2 term = {:+.6e}, H_1 term = {:+.6e}, S'' = {:+.3e}",
        g5.term_h2, g5.term_h1, g5.s_second
    );
    println!(
        "[G5] denom = |H_1|+|H_2| = {denom:.6e}, rel = {:.3e}, m_gamma = {:.6e} (threshold {M_GAMMA_TOL:.0e})",
        g5.s_second.abs() / denom,
        g5.m_gamma
    );
    assert!(
        denom > M_GAMMA_DENOM_FLOOR,
        "small-cavity denom should be healthy"
    );
    assert!(
        !g5.m_gamma.is_nan(),
        "m_gamma must not be NaN for a healthy operator"
    );
    assert!(
        g5.s_second.abs() < M_GAMMA_TOL,
        "G5 |S''| = {:.3e} exceeds {M_GAMMA_TOL:.0e}",
        g5.s_second.abs()
    );
    assert!(
        g5.m_gamma < M_GAMMA_TOL,
        "PO/TA m_gamma = {:.3e} exceeds {M_GAMMA_TOL:.0e}",
        g5.m_gamma
    );

    // 公式與防呆條件的單元鎖：denom <= 1e-6 => NaN；否則 max(abs, rel)。
    assert_eq!(M_GAMMA_DENOM_FLOOR, 1.0e-6);
    assert!(m_gamma_from_duhamel(0.0, 0.0).is_nan());
    assert!(m_gamma_from_duhamel(1.0e-9, -1.0e-9).is_nan());
    assert_eq!(m_gamma_from_duhamel(-7.0, 7.0), 0.0);
    let relative_dominated = m_gamma_from_duhamel(-1.0, 1.0 - 1.0e-11);
    assert!(
        (relative_dominated - 1.0e-11).abs() < 1.0e-15,
        "relative branch mismatch: {relative_dominated:.3e}"
    );
    let nan_gate = FieldGateErrors {
        hermiticity_rel_err: 0.0,
        gauge_cov_rel_err: 0.0,
        m_gamma: m_gamma_from_duhamel(0.0, 0.0),
    };
    assert!(
        !nan_gate.g5_m_gamma_passed(),
        "NaN m_gamma must fail the gate"
    );
}

fn deterministic_hermitian(n: usize, seed: u64) -> Vec<[f64; 2]> {
    let mut rng = SplitMix64::new(seed);
    let mut h = vec![[0.0_f64, 0.0_f64]; n * n];
    for row in 0..n {
        for col in 0..n {
            if row == col {
                // 對角優勢確保 QL 快速收斂且數值條件良好。
                h[row * n + col] = [2.0 + rng.next_signed_unit(), 0.0];
            } else if row < col {
                let off = [rng.next_signed_unit(), 0.5 * rng.next_signed_unit()];
                h[row * n + col] = off;
                h[col * n + row] = [off[0], -off[1]];
            }
        }
    }
    h
}

#[test]
fn test_hermitian_eigensolver_residuals() {
    let solver = PureRustHermitianEigensolver::new();
    let descriptor = solver.descriptor();
    assert_eq!(descriptor.name, SOLVER_NAME);
    assert_eq!(descriptor.backend, BackendKind::CpuReference);
    assert_eq!(descriptor.max_audit_abs_error, MAX_AUDIT_ABS_ERROR);

    // TA 要求：n = 4..32 的複數厄米矩陣鎖死殘差 < 1e-12（另加 64 作壓力測試）。
    for n in [4usize, 5, 7, 8, 16, 17, 24, 32, 64] {
        let h = deterministic_hermitian(n, 0xE8_51_74_00_00_00_00_00 + n as u64);
        let (herm_err, _) = hermiticity_error(&h, n);
        assert!(
            herm_err < 1.0e-15,
            "test matrix not Hermitian: {herm_err:.3e}"
        );

        let (vals, vecs) = solver
            .solve_complex_hermitian(n, &h)
            .expect("small Hermitian system must solve");
        assert_eq!(vals.len(), n);
        assert_eq!(vecs.len(), n * n);
        for k in 1..n {
            assert!(
                vals[k - 1] <= vals[k],
                "eigenvalues not ascending at k={k}: {} > {}",
                vals[k - 1],
                vals[k]
            );
        }

        let mut max_residual = 0.0_f64;
        for k in 0..n {
            let mut res2 = 0.0_f64;
            for row in 0..n {
                let mut ax_re = 0.0_f64;
                let mut ax_im = 0.0_f64;
                for col in 0..n {
                    let a = h[row * n + col];
                    let v = vecs[k * n + col];
                    ax_re += a[0] * v[0] - a[1] * v[1];
                    ax_im += a[0] * v[1] + a[1] * v[0];
                }
                let d_re = ax_re - vals[k] * vecs[k * n + row][0];
                let d_im = ax_im - vals[k] * vecs[k * n + row][1];
                res2 += d_re * d_re + d_im * d_im;
            }
            max_residual = max_residual.max(res2.sqrt());
        }
        let rel_residual = eigen_residual(&h, &vals, &vecs, n);
        let orth = orthonormality_error(&vecs, n);
        println!(
            "[eigensolver] n = {n}: max ||H v - λ v||_2 = {max_residual:.3e}, rel Frobenius = {rel_residual:.3e}, orthonormality = {orth:.3e}"
        );
        assert!(
            max_residual < 1.0e-12,
            "n={n}: eigenpair residual {max_residual:.3e} exceeds 1e-12"
        );
        assert!(
            rel_residual < 1.0e-12,
            "n={n}: relative eigen residual {rel_residual:.3e} exceeds 1e-12"
        );
        assert!(
            orth < 1.0e-12,
            "n={n}: orthonormality error {orth:.3e} exceeds 1e-12"
        );
    }

    // 欄連續索引契約：對角矩陣的特徵向量必須是標準基底，第 k 欄對應升序第 k 個特徵值。
    let n = 8usize;
    let mut diag = vec![[0.0_f64, 0.0_f64]; n * n];
    for i in 0..n {
        diag[i * n + i] = [(i + 1) as f64, 0.0];
    }
    let (vals, vecs) = solver
        .solve_complex_hermitian(n, &diag)
        .expect("diagonal Hermitian system must solve");
    for k in 0..n {
        let expected = (k + 1) as f64;
        assert!(
            (vals[k] - expected).abs() < 1.0e-12,
            "sorted eigenvalue mismatch at k={k}: {} vs {expected}",
            vals[k]
        );
        for row in 0..n {
            let mag = vecs[k * n + row][0].hypot(vecs[k * n + row][1]);
            let target = if row == k { 1.0 } else { 0.0 };
            assert!(
                (mag - target).abs() < 1.0e-12,
                "index layout mismatch: |vecs[{k}*n+{row}]| = {mag} (expected {target})"
            );
        }
    }
}

#[test]
fn test_deterministic_links() {
    // SplitMix64 參考向量：seed = 0 的前兩個輸出。
    let mut rng = SplitMix64::new(0);
    assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);

    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);

    let phases_a = u1_phases(snap.edge_count(), STAGE0A_G5_SEED);
    let phases_b = u1_phases(snap.edge_count(), STAGE0A_G5_SEED);
    assert_eq!(phases_a.len(), snap.edge_count());
    for i in 0..phases_a.len() {
        assert_eq!(
            phases_a[i].to_bits(),
            phases_b[i].to_bits(),
            "u1_phases bit drift at edge {i}"
        );
    }

    // 純規範場（stage0a LCG）同種子逐位元相同。
    let pure_a = pure_gauge_phases(&snap, STAGE0A_G5_SEED);
    let pure_b = pure_gauge_phases(&snap, STAGE0A_G5_SEED);
    assert_eq!(pure_a.len(), snap.edge_count());
    for i in 0..pure_a.len() {
        assert_eq!(
            pure_a[i].to_bits(),
            pure_b[i].to_bits(),
            "pure_gauge_phases bit drift at edge {i}"
        );
    }

    let phases_c = u1_phases(snap.edge_count(), STAGE0A_G5_SEED ^ 1);
    assert!(
        phases_a
            .iter()
            .zip(phases_c.iter())
            .any(|(a, c)| a.to_bits() != c.to_bits()),
        "different seeds produced identical link phases"
    );

    for &phase in phases_a.iter().take(4) {
        let link = u1_link(phase);
        let norm = link[0].hypot(link[1]);
        assert!((norm - 1.0).abs() < 1.0e-15, "U(1) link not unit modulus");
    }
}

/// E8SIM-8B：真加權測試（SmoothCos4 視窗 + 方案 B 勢牆 `V_perp·β`）。
///
/// 鎖定（D3 拍板）：
/// - 加權幾何的譜與 HardStep **實質相異**（列印最大 `|Δλ|`）；
/// - `G2 < 1e-14`、`G3 < 1e-14`、`G5 m_gamma < 1e-12` 於**帶牆算子**上仍成立；
/// - HardStep 的勢牆逐位元為零（退化連續性），矩陣與未加權組裝逐位元相同。
#[test]
fn test_smooth_cos4_gauge_and_m_gamma() {
    let kappa = SMOOTH_COS4_KAPPA_PERP;
    let smooth = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let hard = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let n_v = smooth.vertex_count();
    let n = 4 * n_v;
    assert_eq!(n_v, 31, "小腔體錨點 V 應為 31（4V = 124）");
    assert_eq!(hard.vertex_count(), n_v);
    println!("[SmoothCos4][8B] small cavity V = {n_v}, 4V = {n}");

    // (0) 幾何必須是真加權：至少一個頂點 W < 1，且 W ∈ [0, 1]。
    let w_min = smooth
        .window_weight
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let w_max = smooth.window_weight.iter().copied().fold(0.0_f64, f64::max);
    let weighted = smooth.window_weight.iter().filter(|&&w| w < 1.0).count();
    assert!(
        weighted > 0,
        "SmoothCos4 snapshot carries no weighted vertex"
    );
    assert!(w_min >= 0.0 && w_max <= 1.0);
    println!(
        "[SmoothCos4][8B] window_weight: min = {w_min:.6e}, max = {w_max:.6}, W<1 = {weighted}/{n_v}"
    );

    // (1) 方案 B 勢牆：SmoothCos4 上必須非零；HardStep 上必須逐位元為零。
    let wall = perp_wall_potentials(kappa, &smooth.window_weight)
        .expect("SmoothCos4 wall potentials must compute");
    let wall_max = wall.iter().copied().fold(0.0_f64, f64::max);
    let wall_active = wall.iter().filter(|&&v| v > 0.0).count();
    assert!(
        wall_active > 0,
        "SmoothCos4 wall must be active for kappa_perp > 0"
    );
    assert!(wall_max <= V_MAX);
    let hard_wall = perp_wall_potentials(kappa, &hard.window_weight)
        .expect("HardStep wall potentials must compute");
    assert!(
        hard_wall.iter().all(|v| v.to_bits() == 0.0_f64.to_bits()),
        "HardStep (W == 1) must yield exactly +0.0 wall potentials"
    );
    println!(
        "[SmoothCos4][8B] V_perp: active = {wall_active}/{n_v}, max = {wall_max:.6e} (V_MAX = {V_MAX}), kappa_perp = {kappa}"
    );

    // (2) G2：帶牆算子厄米性 < 1e-14。
    let g2 = measure_g2_window_wall(&smooth, kappa).expect("G2 (window wall) must measure");
    assert!(
        g2 < G2_HERMITICITY_TOL,
        "G2 (window wall) {g2:.3e} exceeds {G2_HERMITICITY_TOL:.0e}"
    );
    // (3) G3：帶牆算子 U(1) 協變 < 1e-14。
    let g3 = measure_g3_window_wall(&smooth, STAGE0A_GAUGE_SEED, kappa)
        .expect("G3 (window wall) must measure");
    assert!(
        g3 < G3_GAUGE_COV_TOL,
        "G3 (window wall) {g3:.3e} exceeds {G3_GAUGE_COV_TOL:.0e}"
    );
    // (4) G5：帶牆算子全譜 Duhamel m_gamma < 1e-12。
    let g5 = measure_g5_detailed_window_wall(&smooth, STAGE0A_G5_SEED, kappa)
        .expect("G5 (window wall) pipeline must succeed");
    let denom = g5.term_h1.abs() + g5.term_h2.abs();
    assert!(
        denom > M_GAMMA_DENOM_FLOOR,
        "window-wall denom should be healthy"
    );
    assert!(!g5.m_gamma.is_nan());
    assert!(
        g5.m_gamma < M_GAMMA_TOL,
        "window-wall m_gamma = {:.3e} exceeds {M_GAMMA_TOL:.0e}",
        g5.m_gamma
    );
    println!(
        "[SmoothCos4][8B] G2 = {g2:.3e} (< {G2_HERMITICITY_TOL:.0e}), G3 = {g3:.3e} (< {G3_GAUGE_COV_TOL:.0e}), G5 H_2 = {:+.6e}, H_1 = {:+.6e}, S'' = {:+.3e}, m_gamma = {:.6e} (< {M_GAMMA_TOL:.0e})",
        g5.term_h2, g5.term_h1, g5.s_second, g5.m_gamma
    );

    // (5) 頻譜必須與 HardStep 實質相異（同一 κ；HardStep 的牆恰為零）。
    let solver = PureRustHermitianEigensolver::new();
    let smooth_spec =
        spectrum_window_wall(&smooth, kappa, &solver).expect("SmoothCos4 wall spectrum");
    let hard_spec = spectrum_window_wall(&hard, kappa, &solver).expect("HardStep wall spectrum");
    assert_eq!(smooth_spec.evals.len(), n);
    assert_eq!(hard_spec.evals.len(), n);
    let mut max_delta = 0.0_f64;
    let mut sum_delta = 0.0_f64;
    for (a, b) in smooth_spec.evals.iter().zip(hard_spec.evals.iter()) {
        let delta = (a - b).abs();
        max_delta = max_delta.max(delta);
        sum_delta += delta;
    }
    let mean_delta = sum_delta / n as f64;
    let lam_min = smooth_spec.evals[0];
    let lam_max = smooth_spec.evals[n - 1];
    println!(
        "[SmoothCos4][8B] spectrum vs HardStep: max |Δλ| = {max_delta:.6e}, mean |Δλ| = {mean_delta:.6e}; λ ∈ [{lam_min:.6}, {lam_max:.6}]"
    );
    assert!(
        max_delta > 1.0e-3,
        "SmoothCos4 + wall spectrum not substantially different from HardStep: max |Δλ| = {max_delta:.3e}"
    );
    assert!(
        smooth_spec
            .evals
            .iter()
            .zip(hard_spec.evals.iter())
            .any(|(a, b)| a.to_bits() != b.to_bits()),
        "SmoothCos4 and HardStep spectra must not be bitwise identical"
    );

    // (6) HardStep + κ > 0：矩陣必須與未加權組裝逐位元相同（W ≡ 1 ⇒ V_perp ≡ 0）。
    let hard_plain = assemble_wilson_dirac(&hard, None).expect("HardStep H_W[1]");
    let hard_walled =
        assemble_wilson_dirac_window_wall(&hard, None, kappa).expect("HardStep + wall H_W[1]");
    assert_complex_bits_equal(
        &hard_plain,
        &hard_walled,
        "HardStep kappa > 0 vs unweighted",
    );
}

/// 正典 Paper 5 Table 2 對照：release 專用（1212×1212 全譜，debug 模式不可行）。
///
/// 執行（release 專用）：
/// cargo test --release -p sim-fields --test golden_fields \
///   test_paper5_table2_canonical_m_gamma -- --ignored --nocapture
#[test]
#[ignore = "release-only: canonical 1212x1212 full spectrum (Householder+QL); run with --release --ignored"]
fn test_paper5_table2_canonical_m_gamma() {
    let snap = build_snapshot(CANONICAL_R_PAR_CUT, WindowKind::HardStep);
    let n_v = snap.vertex_count();
    let n_e = snap.edge_count();
    let n = 4 * n_v;
    println!("[Table2] canonical V = {n_v}, E = {n_e}, 4V = {n}, Lambda = {SPECTRAL_LAMBDA_MAIN}");
    assert_eq!(n_v, 303);
    assert_eq!(n_e, 1290);
    assert_eq!(n, 1212);

    let s0_mean = snap.star0.iter().sum::<f64>() / n_v as f64;
    let s0_min = snap.star0.iter().copied().fold(f64::INFINITY, f64::min);
    let s0_max = snap.star0.iter().copied().fold(0.0_f64, f64::max);
    let s1_mean = snap.star1.iter().sum::<f64>() / n_e as f64;
    let s1_min = snap.star1.iter().copied().fold(f64::INFINITY, f64::min);
    let s1_max = snap.star1.iter().copied().fold(0.0_f64, f64::max);
    println!(
        "[Table2][diag] star0 mean {s0_mean:.6} min {s0_min:.6} max {s0_max:.6} | star1 mean {s1_mean:.6} min {s1_min:.6} max {s1_max:.6} (stage0a: 1.092059/0.812581/1.918243 | 0.566005/0.070726/1.656140)"
    );

    // 與 stage0a step 2/3 相同流程：H_W[1] 全譜 -> 純規範 Duhamel。
    let h = assemble_wilson_dirac(&snap, None).expect("canonical H_W[1] must assemble");
    let solver = PureRustHermitianEigensolver::new();
    let (evals, evecs) = solver
        .solve_complex_hermitian(n, &h)
        .expect("canonical 1212x1212 eigensolve must succeed");
    let orth = orthonormality_error(&evecs, n);
    let res = eigen_residual(&h, &evals, &evecs, n);
    println!("[Table2][diag] eigensolver: orthonormality = {orth:.3e}, rel residual = {res:.3e}");
    let lam_min = evals[0];
    let lam_max = evals[n - 1];
    let min_abs = evals.iter().map(|x| x.abs()).fold(f64::INFINITY, f64::min);
    let n_lt_lambda = evals
        .iter()
        .filter(|x| x.abs() < SPECTRAL_LAMBDA_MAIN)
        .count();
    println!(
        "[Table2][diag] spectrum: lambda_min = {lam_min:.6}, lambda_max = {lam_max:.6}, min|lambda| = {min_abs:.6}, #|lambda|<Lambda = {n_lt_lambda}"
    );
    let field = pure_gauge_phases(&snap, STAGE0A_G5_SEED);
    let field_max = field.iter().map(|a| a.abs()).fold(0.0_f64, f64::max);
    let field_rms = (field.iter().map(|a| a * a).sum::<f64>() / field.len() as f64).sqrt();
    println!("[Table2][diag] pure-gauge field: max|A| = {field_max:.3e}, rms = {field_rms:.3e}");

    let (term_h2, term_h1, s_second) =
        duhamel_second_variation(&snap, &evals, &evecs, &field, SPECTRAL_LAMBDA_MAIN)
            .expect("canonical Duhamel must succeed");
    let m_gamma = m_gamma_from_duhamel(term_h2, term_h1);
    let denom = term_h1.abs() + term_h2.abs();
    let abs_s2 = s_second.abs();
    let rel = abs_s2 / denom;
    println!(
        "[Table2] measured: H_2 = {:+.6e} (Table2 {:+.6e}), H_1 = {:+.6e} (Table2 {:+.6e})",
        term_h2, -TABLE2_TERM_ABS, term_h1, TABLE2_TERM_ABS
    );
    println!(
        "[Table2] measured: |S''| = {abs_s2:.6e} (Table2 {TABLE2_ABS_S2:.3e}), rel = {rel:.6e} (Table2 {TABLE2_REL:.3e}), m_gamma = {m_gamma:.6e}"
    );
    println!(
        "[Table2] delta: d|S''| = {:.3e}, drel = {:.3e}",
        abs_s2 - TABLE2_ABS_S2,
        rel - TABLE2_REL
    );
    // DoR 硬斷言（E8SIM-3A 合流後）。
    // 註：Table 2 / stage0a 只印 H1/H2 到 6 位小數（半末位 5e-7），故以 1e-6 絕對容差
    // 鎖定（1e-9 在資訊上不可達）；實測差 2.43e-7，落在列印捨入範圍內。
    assert!(
        (term_h2 - (-TABLE2_TERM_ABS)).abs() < 1.0e-6,
        "canonical H_2 term = {term_h2:+.12e}, expected {:+.6e} (abs tol 1e-6, print precision)",
        -TABLE2_TERM_ABS
    );
    assert!(
        (term_h1 - TABLE2_TERM_ABS).abs() < 1.0e-6,
        "canonical H_1 term = {term_h1:+.12e}, expected {:+.6e} (abs tol 1e-6, print precision)",
        TABLE2_TERM_ABS
    );
    // 頻譜指紋與 stage0a 印出的 6 位小數完全一致。
    assert!(
        (lam_max - TABLE2_LAMBDA_MAX).abs() < 1.0e-6,
        "canonical lambda_max = {lam_max:.9}, expected {TABLE2_LAMBDA_MAX:.6}"
    );
    assert!(
        (min_abs - TABLE2_MIN_ABS_LAMBDA).abs() < 1.0e-6,
        "canonical min|lambda| = {min_abs:.9}, expected {TABLE2_MIN_ABS_LAMBDA:.6}"
    );
    // 物理鎖：S'' 殘差為 roundoff 主導（stage0a 1.208e-13、Tester 反事實 2.709e-13、
    // 本作 1.608e-13），故硬斷言鎖「絕對 < 1e-12 且相對 < 1e-6」；與 Table 2 的差值照實列印。
    assert!(
        abs_s2 < M_GAMMA_TOL,
        "canonical |S''| = {abs_s2:.6e} exceeds {M_GAMMA_TOL:.0e}"
    );
    assert!(rel < 1.0e-6, "canonical rel = {rel:.6e} exceeds 1e-6");
    assert!(
        m_gamma < M_GAMMA_TOL,
        "canonical m_gamma = {m_gamma:.6e} exceeds {M_GAMMA_TOL:.0e}"
    );
    println!(
        "[Table2] NOTE: Table2 差值 (d|S''| = {:.3e}, drel = {:.3e}) 為列印精度＋roundoff 主導；物理鎖 |S''|<1e-12、rel<1e-6、m_gamma<1e-12 全數通過",
        abs_s2 - TABLE2_ABS_S2,
        rel - TABLE2_REL
    );
    println!(
        "[Table2] PO/TA gate verdict: m_gamma < {M_GAMMA_TOL:.0e} => passed; min|lambda| = {min_abs:.6}, lambda_max = {lam_max:.6}"
    );
}

// =============================================================================
// E8SIM-8B：方案 B 內空間束縛勢牆（真加權、退化連續性、護欄與求解器注入）
// =============================================================================

/// 逐位元比較兩個複數矩陣（退化連續性／方案 X 鎖用）。
fn assert_complex_bits_equal(lhs: &[[f64; 2]], rhs: &[[f64; 2]], context: &str) {
    assert_eq!(lhs.len(), rhs.len(), "{context}: length mismatch");
    for (index, (a, b)) in lhs.iter().zip(rhs.iter()).enumerate() {
        assert_eq!(
            a[0].to_bits(),
            b[0].to_bits(),
            "{context}: real part mismatch at flat index {index} ({a:?} vs {b:?})"
        );
        assert_eq!(
            a[1].to_bits(),
            b[1].to_bits(),
            "{context}: imaginary part mismatch at flat index {index} ({a:?} vs {b:?})"
        );
    }
}

/// E8SIM-8B 退化連續性鎖（D3）：κ = 0 與 HardStep 必須逐位元退回未加權組裝。
#[test]
fn test_window_wall_degenerate_continuity_is_bitwise() {
    // (a) canonical：SmoothCos4 + κ = 0.0 與 `assemble_wilson_dirac` 逐位元相同。
    let canonical = build_snapshot(CANONICAL_R_PAR_CUT, WindowKind::SmoothCos4);
    assert_eq!(canonical.vertex_count(), 303);
    let baseline = assemble_wilson_dirac(&canonical, None).expect("canonical H_W[1]");
    let kappa_zero = assemble_wilson_dirac_window_wall(&canonical, None, 0.0)
        .expect("canonical κ=0 wall assembly");
    assert_complex_bits_equal(&baseline, &kappa_zero, "kappa=0 canonical SmoothCos4");

    // (a2) 帶 U(1) 相位（非對角路徑）同樣逐位元。
    let small = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let phases = u1_phases(small.edge_count(), 0xE88B_0000_0000_0001);
    let baseline_p = assemble_wilson_dirac(&small, Some(&phases)).expect("phased H_W[1]");
    let kappa_zero_p = assemble_wilson_dirac_window_wall(&small, Some(&phases), 0.0)
        .expect("phased κ=0 wall assembly");
    assert_complex_bits_equal(&baseline_p, &kappa_zero_p, "kappa=0 phased small cavity");
    for &w in &small.window_weight {
        assert_eq!(
            perp_wall_potential(0.0, w).to_bits(),
            0.0_f64.to_bits(),
            "κ=0 must map every weight to exactly +0.0"
        );
    }

    // (b) HardStep：W ≡ 1 使 V_perp ≡ 0；κ > 0 下仍逐位元等於未加權組裝。
    let hard = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let hard_plain = assemble_wilson_dirac(&hard, None).expect("HardStep H_W[1]");
    let hard_walled =
        assemble_wilson_dirac_window_wall(&hard, None, 0.5).expect("HardStep κ=0.5 wall assembly");
    assert_complex_bits_equal(&hard_plain, &hard_walled, "HardStep kappa=0.5");

    // (c) 反向鎖：κ > 0 於 SmoothCos4 必須真的改變矩陣。
    let baseline_small = assemble_wilson_dirac(&small, None).expect("SmoothCos4 H_W[1]");
    let changed = assemble_wilson_dirac_window_wall(&small, None, 0.5)
        .expect("SmoothCos4 κ=0.5 wall assembly");
    let differing = baseline_small
        .iter()
        .zip(changed.iter())
        .filter(|(a, b)| a[0].to_bits() != b[0].to_bits() || a[1].to_bits() != b[1].to_bits())
        .count();
    assert!(differing > 0, "κ > 0 on SmoothCos4 must change the matrix");
    println!(
        "[8B][degeneracy] κ=0 canonical bitwise OK; HardStep κ=0.5 bitwise OK; SmoothCos4 κ=0.5 differs in {differing} entries"
    );
}

/// 方案 X 負向鎖：勢牆只能落在 β 對角，非對角 hopping block 必須逐位元不變。
#[test]
fn test_window_wall_never_touches_off_diagonal_blocks() {
    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let n_v = snap.vertex_count();
    let n = 4 * n_v;
    let kappa = SMOOTH_COS4_KAPPA_PERP;
    let base = assemble_wilson_dirac(&snap, None).expect("SmoothCos4 H_W[1]");
    let walled =
        assemble_wilson_dirac_window_wall(&snap, None, kappa).expect("SmoothCos4 wall H_W[1]");
    let wall = perp_wall_potentials(kappa, &snap.window_weight).expect("wall potentials");
    assert!(wall.iter().any(|&v| v > 0.0));
    let mut changed_diagonal = 0usize;
    for row in 0..n {
        for col in 0..n {
            let a = base[row * n + col];
            let b = walled[row * n + col];
            if row != col {
                assert_eq!(
                    a[0].to_bits(),
                    b[0].to_bits(),
                    "off-diagonal real drift at ({row},{col})"
                );
                assert_eq!(
                    a[1].to_bits(),
                    b[1].to_bits(),
                    "off-diagonal imaginary drift at ({row},{col})"
                );
            } else {
                let vertex = row / 4;
                let spinor = row % 4;
                let base_diag = base[(4 * vertex) * n + (4 * vertex)][0];
                let expected = if spinor < 2 {
                    base_diag + wall[vertex]
                } else {
                    -(base_diag + wall[vertex])
                };
                assert_eq!(
                    b[0].to_bits(),
                    expected.to_bits(),
                    "diagonal mismatch at u={vertex}, i={spinor}"
                );
                assert_eq!(b[1].to_bits(), 0.0_f64.to_bits());
                if b[0].to_bits() != a[0].to_bits() {
                    changed_diagonal += 1;
                }
            }
        }
    }
    println!(
        "[8B][scheme-X guard] every off-diagonal entry is bitwise unchanged; diagonal entries changed = {changed_diagonal}/{n}"
    );
    assert!(changed_diagonal > 0);
}

/// E8SIM-8B 數值護欄鎖：`W_MIN = 1e-4`、`V_MAX = 100.0` 及其邊界行為。
#[test]
fn test_window_wall_numerical_guardrails() {
    assert_eq!(W_MIN, 1.0e-4);
    assert_eq!(V_MAX, 100.0);

    // (a) W_eff = max(W, W_MIN)：W = 0／負值／非有限 → W_MIN；W ∈ [W_MIN, 1] 原樣。
    assert_eq!(effective_window_weight(0.0).to_bits(), W_MIN.to_bits());
    assert_eq!(effective_window_weight(-1.0).to_bits(), W_MIN.to_bits());
    assert_eq!(effective_window_weight(f64::NAN).to_bits(), W_MIN.to_bits());
    assert_eq!(
        effective_window_weight(f64::INFINITY).to_bits(),
        W_MIN.to_bits()
    );
    assert_eq!(effective_window_weight(1.0).to_bits(), 1.0_f64.to_bits());
    assert_eq!(effective_window_weight(0.25).to_bits(), 0.25_f64.to_bits());
    let inv_sqrt_floor = 1.0 / W_MIN.sqrt();
    assert!(
        (inv_sqrt_floor - 100.0).abs() < 1.0e-12,
        "W_MIN must cap W_eff^(-1/2) at 100, got {inv_sqrt_floor}"
    );

    // (b) κ = 1、W = 0 → V = 1 * (100 - 1) = 99（未觸頂）。
    let v = perp_wall_potential(1.0, 0.0);
    assert!((v - 99.0).abs() < 1.0e-12, "V_perp(kappa=1, W=0) = {v}");
    // (c) κ = 2 → 198 > V_MAX → 精確截斷到 100.0。
    assert_eq!(perp_wall_potential(2.0, 0.0).to_bits(), V_MAX.to_bits());
    assert!(perp_wall_potential(1.0e6, 0.0) <= V_MAX);
    // (d) κ = 0 → 逐位元 +0.0（退化連續性來源）。
    for &w in &[0.0, 1.0, 0.5, 1.0e-300] {
        assert_eq!(
            perp_wall_potential(0.0, w).to_bits(),
            0.0_f64.to_bits(),
            "κ=0 must return exactly +0.0 at W={w}"
        );
    }
    // (e) HardStep W ≡ 1 → κ > 0 仍逐位元 +0.0。
    assert_eq!(perp_wall_potential(0.5, 1.0).to_bits(), 0.0_f64.to_bits());
    // (f) 單調性：W 越小 V 越大，且永不高於 V_MAX。
    let v_half = perp_wall_potential(1.0, 0.5);
    let v_tiny = perp_wall_potential(1.0, 1.0e-6);
    assert!(v_half < v_tiny);
    assert!(v_tiny <= V_MAX);
    println!(
        "[8B][guard] W_MIN = {W_MIN:e}, V_MAX = {V_MAX}, V(κ=1,W=0) = {v:.6}, V(κ=2,W=0) = {} (clamped)",
        perp_wall_potential(2.0, 0.0)
    );

    // (g) 顯式錯誤：κ 非有限／負值、權重非有限、勢牆長度不符。
    assert_eq!(
        perp_wall_potentials(-1.0, &[1.0]),
        Err(FieldsError::InvalidKappaPerp)
    );
    assert_eq!(
        perp_wall_potentials(f64::NAN, &[1.0]),
        Err(FieldsError::InvalidKappaPerp)
    );
    assert_eq!(
        perp_wall_potentials(f64::INFINITY, &[1.0]),
        Err(FieldsError::InvalidKappaPerp)
    );
    assert_eq!(
        perp_wall_potentials(0.5, &[f64::NAN]),
        Err(FieldsError::NonFiniteWindowWeight { vertex: 0 })
    );
    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let bad_wall = vec![0.0_f64; snap.vertex_count() - 1];
    assert!(matches!(
        assemble_wilson_dirac_with_wall(&snap, None, Some(&bad_wall)),
        Err(FieldsError::WallLengthMismatch { expected, actual })
            if expected == snap.vertex_count() && actual == snap.vertex_count() - 1
    ));
}

/// 計數型求解器包裝：驗證全譜 API 真的使用注入的 `&dyn HermitianEigensolver`。
#[derive(Default)]
struct CountingSolver {
    calls: AtomicUsize,
}

impl HermitianEigensolver for CountingSolver {
    fn descriptor(&self) -> SolverDescriptor {
        PureRustHermitianEigensolver::new().descriptor()
    }

    fn solve_complex_hermitian(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<(Vec<f64>, Vec<[f64; 2]>), &'static str> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        PureRustHermitianEigensolver::new().solve_complex_hermitian(n, matrix_re_im)
    }
}

/// E8SIM-8B：`measure_g5_detailed` 與方案 B 譜函式的求解器注入入口。
#[test]
fn test_eigensolver_injection_entry_points() {
    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let counting = CountingSolver::default();

    // (1) G5 注入入口真的呼叫外部求解器，且結果與便利入口逐位元一致。
    let injected = measure_g5_detailed_with_solver(&snap, STAGE0A_G5_SEED, &counting)
        .expect("injected G5 must succeed");
    assert_eq!(counting.calls.load(Ordering::SeqCst), 1);
    let baseline = measure_g5_detailed(&snap, STAGE0A_G5_SEED).expect("default G5 must succeed");
    assert_eq!(injected.term_h2.to_bits(), baseline.term_h2.to_bits());
    assert_eq!(injected.term_h1.to_bits(), baseline.term_h1.to_bits());
    assert_eq!(injected.m_gamma.to_bits(), baseline.m_gamma.to_bits());

    // (2) 方案 B 譜函式同樣接受注入，並回報求解器描述子。
    let spec = spectrum_window_wall(&snap, SMOOTH_COS4_KAPPA_PERP, &counting)
        .expect("injected wall spectrum must succeed");
    assert_eq!(counting.calls.load(Ordering::SeqCst), 2);
    assert_eq!(spec.evals.len(), 4 * snap.vertex_count());
    assert_eq!(spec.solver.backend, BackendKind::CpuReference);
    assert_eq!(spec.solver.name, SOLVER_NAME);

    // (3) 方案 B G5 注入入口與便利入口逐位元一致。
    let wall_injected = measure_g5_detailed_window_wall_with_solver(
        &snap,
        STAGE0A_G5_SEED,
        SMOOTH_COS4_KAPPA_PERP,
        &counting,
    )
    .expect("injected window-wall G5 must succeed");
    assert_eq!(counting.calls.load(Ordering::SeqCst), 3);
    let wall_default =
        measure_g5_detailed_window_wall(&snap, STAGE0A_G5_SEED, SMOOTH_COS4_KAPPA_PERP)
            .expect("default window-wall G5 must succeed");
    assert_eq!(
        wall_injected.s_second.to_bits(),
        wall_default.s_second.to_bits()
    );
    assert_eq!(
        wall_injected.m_gamma.to_bits(),
        wall_default.m_gamma.to_bits()
    );
    println!(
        "[8B][injection] external solver called {} times; injected == default bitwise",
        counting.calls.load(Ordering::SeqCst)
    );
}

// =============================================================================
// E8SIM-8C：方案 A 共形測度加權（HardStep 退化、真加權譜差、極端退耦、求解器注入）
// =============================================================================

/// E8SIM-8C 鎖 (a)：`WindowKind::HardStep`（W ≡ 1）下方案 A 與未加權
/// `assemble_wilson_dirac` **逐位元一致**（to_bits 比較，矩陣全元素）。
#[test]
fn test_scheme_a_hardstep_is_bitwise_identical_to_unweighted() {
    // (a1) 引擎正典 7.50：V = 303、E = 1290、4V = 1212，矩陣 1,468,944 個複數元素。
    let canonical = build_snapshot(CANONICAL_R_PAR_CUT, WindowKind::HardStep);
    let n_v = canonical.vertex_count();
    let n = 4 * n_v;
    assert_eq!(n_v, 303);
    assert_eq!(canonical.edge_count(), 1290);
    assert_eq!(n, 1212);
    let baseline = assemble_wilson_dirac(&canonical, None).expect("canonical unweighted H_W[1]");
    let scheme_a =
        assemble_wilson_dirac_scheme_a(&canonical, None).expect("canonical scheme A H_W[1]");
    assert_eq!(baseline.len(), n * n);
    assert_eq!(scheme_a.len(), n * n);
    let differing = baseline
        .iter()
        .zip(scheme_a.iter())
        .filter(|(a, b)| a[0].to_bits() != b[0].to_bits() || a[1].to_bits() != b[1].to_bits())
        .count();
    assert_eq!(
        differing, 0,
        "HardStep scheme A drifted from unweighted assembly in {differing} matrix entries"
    );
    assert_complex_bits_equal(
        &baseline,
        &scheme_a,
        "HardStep canonical scheme A vs unweighted",
    );
    // 幾何前提：HardStep 的加權對角必須與未加權 diag_sum 逐位元相等（W ≡ 1）。
    let weighted_diag_mismatch = canonical
        .diag_sum_weighted
        .iter()
        .zip(canonical.diag_sum.iter())
        .filter(|(weighted, plain)| weighted.to_bits() != plain.to_bits())
        .count();
    assert_eq!(
        weighted_diag_mismatch, 0,
        "HardStep diag_sum_weighted must be bitwise equal to diag_sum"
    );
    println!(
        "[8C][lock-a] HardStep canonical: V = {n_v}, E = {}, 4V = {n}, {} matrix entries bitwise identical (unweighted vs scheme A)",
        canonical.edge_count(),
        n * n
    );

    // (a2) 小腔體 + U(1) 相位：帶相位的非對角路徑同樣逐位元（W ≡ 1 不進相位）。
    let small = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let phases = u1_phases(small.edge_count(), 0xE88C_0000_0000_0001);
    let baseline_p = assemble_wilson_dirac(&small, Some(&phases)).expect("phased unweighted H_W");
    let scheme_a_p =
        assemble_wilson_dirac_scheme_a(&small, Some(&phases)).expect("phased scheme A H_W");
    assert_complex_bits_equal(&baseline_p, &scheme_a_p, "HardStep phased small cavity");
    println!(
        "[8C][lock-a] HardStep small cavity + U(1) phases: {} matrix entries bitwise identical",
        baseline_p.len()
    );
}

/// E8SIM-8C 鎖 (b)：SmoothCos4 的真加權譜與 HardStep 實質相異，且方案 A 算子
/// 仍守 G2 < 1e-14、G3 < 1e-14、G5 m_gamma < 1e-12。
#[test]
fn test_scheme_a_smooth_cos4_spectrum_and_gates() {
    let smooth = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let hard = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let n_v = smooth.vertex_count();
    let n = 4 * n_v;
    assert_eq!(n_v, 31, "小腔體錨點 V 應為 31（4V = 124）");
    assert_eq!(hard.vertex_count(), n_v);

    // (0) 幾何真加權：W ∈ [0, 1] 且至少一個 W < 1；另統計落入兩段護欄的頂點數。
    let w_min = smooth
        .window_weight
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let w_max = smooth.window_weight.iter().copied().fold(0.0_f64, f64::max);
    let weighted = smooth.window_weight.iter().filter(|&&w| w < 1.0).count();
    let below_floor = smooth
        .window_weight
        .iter()
        .filter(|&&w| w > 0.0 && w < W_MIN)
        .count();
    let zero_weight = smooth.window_weight.iter().filter(|&&w| w <= 0.0).count();
    assert!(
        weighted > 0,
        "SmoothCos4 snapshot carries no weighted vertex"
    );
    assert!(w_min >= 0.0 && w_max <= 1.0);
    println!(
        "[8C][smooth] window_weight: min = {w_min:.6e}, max = {w_max:.6}, W<1 = {weighted}/{n_v}, 0<W<W_MIN = {below_floor}, W<=0 = {zero_weight}"
    );

    // (1) 方案 A 對角質量實測分布（HardStep 對照；夾緊頂點計數作為護欄證據）。
    let mut smooth_max_diag = 0.0_f64;
    let mut smooth_max_vertex = 0usize;
    let mut smooth_clamped = 0usize;
    let mut hard_max_diag = 0.0_f64;
    let clamp_bits = (DIRAC_MASS_M0 + V_MAX).to_bits();
    for u in 0..n_v {
        let mass = scheme_a_diagonal_mass(
            smooth.window_weight[u],
            smooth.star0[u],
            smooth.diag_sum_weighted[u],
        );
        assert!(
            mass.is_finite(),
            "scheme A diagonal mass must be finite at u = {u}"
        );
        if mass > smooth_max_diag {
            smooth_max_diag = mass;
            smooth_max_vertex = u;
        }
        if mass.to_bits() == clamp_bits {
            smooth_clamped += 1;
        }
        let hard_mass = scheme_a_diagonal_mass(
            hard.window_weight[u],
            hard.star0[u],
            hard.diag_sum_weighted[u],
        );
        if hard_mass > hard_max_diag {
            hard_max_diag = hard_mass;
        }
    }
    println!(
        "[8C][smooth] scheme A diagonal mass: SmoothCos4 max = {smooth_max_diag:.6} at u = {smooth_max_vertex} (clamped to m0+V_MAX at {smooth_clamped}/{n_v}), HardStep max = {hard_max_diag:.6} (m0 = {DIRAC_MASS_M0}, V_MAX = {V_MAX})"
    );

    // (2) G2：方案 A 算子厄米性 < 1e-14。
    let h = assemble_wilson_dirac_scheme_a(&smooth, None).expect("scheme A H_W[1]");
    let (max_err, max_abs) = hermiticity_error(&h, n);
    let g2 = if max_abs > 0.0 {
        max_err / max_abs
    } else {
        0.0
    };
    assert!(
        g2 < G2_HERMITICITY_TOL,
        "scheme A G2 {g2:.3e} exceeds {G2_HERMITICITY_TOL:.0e}"
    );

    // (2b) 非對角鎖：SmoothCos4 下方案 A 的非對角 block 必須與未加權組裝逐位元相同
    //      （TA 代數：sqrt(W_u W_v) / sqrt(W_u V_u * W_v V_v) 精確相消；W 只准進對角）。
    let plain_smooth = assemble_wilson_dirac(&smooth, None).expect("SmoothCos4 unweighted H_W");
    let mut off_diagonal_differing = 0usize;
    let mut diagonal_differing = 0usize;
    for row in 0..n {
        for col in 0..n {
            let a = plain_smooth[row * n + col];
            let b = h[row * n + col];
            if row == col {
                if a[0].to_bits() != b[0].to_bits() {
                    diagonal_differing += 1;
                }
            } else if a[0].to_bits() != b[0].to_bits() || a[1].to_bits() != b[1].to_bits() {
                off_diagonal_differing += 1;
            }
        }
    }
    assert_eq!(
        off_diagonal_differing, 0,
        "scheme A must not touch off-diagonal hopping blocks: {off_diagonal_differing} entries drifted"
    );
    assert!(
        diagonal_differing > 0,
        "scheme A must change the diagonal on SmoothCos4 (otherwise it degenerates to unweighted)"
    );
    println!(
        "[8C][smooth] scheme A vs unweighted on SmoothCos4: off-diagonal entries changed = {off_diagonal_differing}/{}, diagonal entries changed = {diagonal_differing}/{n} (W 只進對角)",
        n * (n - 1)
    );

    // (3) G3：方案 A 算子 U(1) 協變 < 1e-14。
    let (g3_err, g3_abs) =
        gauge_covariance_error_scheme_a(&smooth, STAGE0A_GAUGE_SEED).expect("scheme A G3");
    let g3 = if g3_abs > 0.0 { g3_err / g3_abs } else { 0.0 };
    assert!(
        g3 < G3_GAUGE_COV_TOL,
        "scheme A G3 {g3:.3e} exceeds {G3_GAUGE_COV_TOL:.0e}"
    );

    // (4) G5：方案 A 全譜 Duhamel m_gamma < 1e-12。
    let g5 = measure_g5_scheme_a(&smooth, STAGE0A_G5_SEED).expect("scheme A G5");
    let denom = g5.term_h1.abs() + g5.term_h2.abs();
    assert!(
        denom > M_GAMMA_DENOM_FLOOR,
        "scheme A denom should be healthy"
    );
    assert!(!g5.m_gamma.is_nan(), "scheme A m_gamma must not be NaN");
    assert!(
        g5.m_gamma < M_GAMMA_TOL,
        "scheme A m_gamma = {:.3e} exceeds {M_GAMMA_TOL:.0e}",
        g5.m_gamma
    );
    println!(
        "[8C][smooth] G2 = {g2:.3e} (< {G2_HERMITICITY_TOL:.0e}), G3 = {g3:.3e} (< {G3_GAUGE_COV_TOL:.0e}), G5 H_2 = {:+.6e}, H_1 = {:+.6e}, S'' = {:+.3e}, m_gamma = {:.6e} (< {M_GAMMA_TOL:.0e})",
        g5.term_h2, g5.term_h1, g5.s_second, g5.m_gamma
    );

    // (5) 譜差：SmoothCos4 vs HardStep（皆走方案 A；HardStep 已鎖定與未加權逐位元相同）。
    let solver = PureRustHermitianEigensolver::new();
    let smooth_spec = spectrum_scheme_a(&smooth, &solver).expect("SmoothCos4 scheme A spectrum");
    let hard_spec = spectrum_scheme_a(&hard, &solver).expect("HardStep scheme A spectrum");
    assert_eq!(smooth_spec.evals.len(), n);
    assert_eq!(hard_spec.evals.len(), n);
    let mut max_delta = 0.0_f64;
    let mut sum_delta = 0.0_f64;
    for (a, b) in smooth_spec.evals.iter().zip(hard_spec.evals.iter()) {
        let delta = (a - b).abs();
        if delta > max_delta {
            max_delta = delta;
        }
        sum_delta += delta;
    }
    let mean_delta = sum_delta / n as f64;
    println!(
        "[8C][lock-b] scheme A spectrum vs HardStep: max |Δλ| = {max_delta:.6e}, mean |Δλ| = {mean_delta:.6e}; SmoothCos4 λ in [{:.6}, {:.6}], HardStep λ in [{:.6}, {:.6}]",
        smooth_spec.evals[0],
        smooth_spec.evals[n - 1],
        hard_spec.evals[0],
        hard_spec.evals[n - 1]
    );
    assert!(
        max_delta > 1.0e-3,
        "SmoothCos4 scheme A spectrum not substantially different from HardStep: max |Δλ| = {max_delta:.3e}"
    );
    assert!(
        smooth_spec
            .evals
            .iter()
            .zip(hard_spec.evals.iter())
            .any(|(a, b)| a.to_bits() != b.to_bits()),
        "SmoothCos4 and HardStep scheme A spectra must not be bitwise identical"
    );
    assert_eq!(smooth_spec.solver.name, SOLVER_NAME);
}

/// E8SIM-8C 鎖 (c)：W_u = 1e-12 與 W_u = 0.0 的極端頂點，對角質量必須被推向
/// `m0 + V_MAX`，不得掉回 `m0`（專門防「方案 X 假輕模」退化）。
#[test]
fn test_scheme_a_extreme_weights_never_collapse_to_m0() {
    let detached = DIRAC_MASS_M0 + V_MAX;

    // (a) 單頂點公式：W = 1e-12（< W_MIN，走 sqrt 消去分支）與 W = 0（完全退耦）。
    let tiny = scheme_a_diagonal_mass(1.0e-12, 1.0, 1.0);
    let zero = scheme_a_diagonal_mass(0.0, 1.0, 1.0);
    assert_eq!(
        tiny.to_bits(),
        detached.to_bits(),
        "W = 1e-12 must be clamped to m0 + V_MAX, got {tiny:.6}"
    );
    assert_eq!(
        zero.to_bits(),
        detached.to_bits(),
        "W = 0.0 must decouple to m0 + V_MAX, got {zero:.6}"
    );
    assert!(tiny > DIRAC_MASS_M0 + 0.5 * V_MAX);
    assert!(zero > DIRAC_MASS_M0 + 0.5 * V_MAX);
    // 非有限輸入不得回退成假輕模（一律 NaN，由組裝入口以顯式錯誤擋下）。
    assert!(scheme_a_diagonal_mass(f64::NAN, 1.0, 1.0).is_nan());
    assert!(scheme_a_diagonal_mass(1.0, 0.0, 1.0).is_nan());

    // (b) 矩陣層級：在真實 SmoothCos4 快照上把兩個頂點改成極端 W（diag_sum_weighted
    //     保持有限正值），斷言組裝後的 β 對角真的被推到 m0 + V_MAX，而不是掉回 m0。
    let smooth = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let n_v = smooth.vertex_count();
    let n = 4 * n_v;
    let mut extreme = smooth.clone();
    let mut tiny_vertex = 0usize;
    for u in 1..n_v {
        if smooth.window_weight[u] < smooth.window_weight[tiny_vertex] {
            tiny_vertex = u;
        }
    }
    let zero_vertex = (tiny_vertex + 1) % n_v;
    extreme.window_weight[tiny_vertex] = 1.0e-12;
    extreme.diag_sum_weighted[tiny_vertex] = 1.0;
    extreme.window_weight[zero_vertex] = 0.0;
    extreme.diag_sum_weighted[zero_vertex] = 1.0;
    let h = assemble_wilson_dirac_scheme_a(&extreme, None).expect("extreme scheme A H_W[1]");
    for vertex in [tiny_vertex, zero_vertex] {
        let w = extreme.window_weight[vertex];
        for i in 0..4 {
            let beta = if i < 2 { 1.0 } else { -1.0 };
            let expected = beta * detached;
            let actual = h[(4 * vertex + i) * n + (4 * vertex + i)];
            assert_eq!(
                actual[0].to_bits(),
                expected.to_bits(),
                "extreme W = {w:e} at u = {vertex}, spinor {i}: diag = {} (expected {expected})",
                actual[0]
            );
            assert_eq!(actual[1].to_bits(), 0.0_f64.to_bits());
            assert!(
                actual[0].abs() > DIRAC_MASS_M0 + 0.5 * V_MAX,
                "extreme W = {w:e} at u = {vertex} collapsed toward m0: |diag| = {} <= m0 + V_MAX/2",
                actual[0].abs()
            );
        }
    }
    // 對照：未被改動的健康頂點仍走正常比例式，證明不是全體硬拉。
    let healthy = (tiny_vertex + 2) % n_v;
    let healthy_mass = scheme_a_diagonal_mass(
        extreme.window_weight[healthy],
        extreme.star0[healthy],
        extreme.diag_sum_weighted[healthy],
    );
    let healthy_diag = h[(4 * healthy) * n + (4 * healthy)];
    assert_eq!(healthy_diag[0].to_bits(), healthy_mass.to_bits());
    assert!(
        healthy_mass < DIRAC_MASS_M0 + 0.5 * V_MAX,
        "healthy vertex must not be pushed to the high-energy floor: {healthy_mass:.6}"
    );

    // (c) 夾緊 C^0 連續：W = W_MIN 與略低於 W_MIN 的對角質量不得跳變。
    let at_floor = scheme_a_diagonal_mass(W_MIN, 1.0, W_MIN);
    let below_floor = scheme_a_diagonal_mass(W_MIN * (1.0 - 1.0e-9), 1.0, W_MIN);
    assert!(
        (at_floor - below_floor).abs() / at_floor < 1.0e-8,
        "W_MIN clamp must be C0-continuous: {at_floor:.12} vs {below_floor:.12}"
    );
    println!(
        "[8C][lock-c] W = 1e-12 -> diag = {tiny:.6}, W = 0 -> diag = {zero:.6} (m0 = {DIRAC_MASS_M0}, V_MAX = {V_MAX}); matrix-level u = {tiny_vertex} (W = 1e-12) and u = {zero_vertex} (W = 0) both at {detached:.6}; healthy u = {healthy} stays at {healthy_mass:.6}; C0 at W_MIN: {at_floor:.12} vs {below_floor:.12}"
    );
}

/// E8SIM-8C 鎖 (d)：方案 A 的譜與 G5 API 接受 `&dyn HermitianEigensolver` 注入；
/// `CountingSolver` 證明真的走注入（且與便利入口逐位元一致）。
#[test]
fn test_scheme_a_eigensolver_injection_entry_points() {
    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let n = 4 * snap.vertex_count();
    let counting = CountingSolver::default();

    // (1) G5 注入入口真的呼叫外部求解器，且結果與便利入口逐位元一致。
    let injected = measure_g5_scheme_a_with_solver(&snap, STAGE0A_G5_SEED, &counting)
        .expect("injected scheme A G5 must succeed");
    assert_eq!(counting.calls.load(Ordering::SeqCst), 1);
    let baseline = measure_g5_scheme_a(&snap, STAGE0A_G5_SEED).expect("default scheme A G5");
    assert_eq!(injected.term_h2.to_bits(), baseline.term_h2.to_bits());
    assert_eq!(injected.term_h1.to_bits(), baseline.term_h1.to_bits());
    assert_eq!(injected.s_second.to_bits(), baseline.s_second.to_bits());
    assert_eq!(injected.m_gamma.to_bits(), baseline.m_gamma.to_bits());

    // (2) 方案 A 譜函式同樣接受注入，並回報求解器描述子。
    let spec = spectrum_scheme_a(&snap, &counting).expect("injected scheme A spectrum");
    assert_eq!(counting.calls.load(Ordering::SeqCst), 2);
    assert_eq!(spec.evals.len(), n);
    assert_eq!(spec.evecs.len(), n * n);
    assert_eq!(spec.solver.backend, BackendKind::CpuReference);
    assert_eq!(spec.solver.name, SOLVER_NAME);
    println!(
        "[8C][lock-d] external solver called {} times; scheme A injected == default bitwise (m_gamma = {:.3e})",
        counting.calls.load(Ordering::SeqCst),
        injected.m_gamma
    );
}
