//! E8SIM-12B 手性維度減半（4V -> 2V）黃金等價鎖。
//!
//! 全部以既有 4V x 4V 路徑為黃金參考：
//! 1. Gamma_4 基底鎖（{Gamma_4, alpha_k} = 0、Gamma_4^2 = I、photon op=1 代數）；
//! 2. A 直接組裝 vs 4V 切塊 **逐位元**（證明沒有偷組 4V）；
//! 3. 4V 全譜 vs 2V 奇異值、3D 譜作用量跡（< 1e-13）；
//! 4. Kramers 無規範場成對簡併鎖；
//! 5. G5（HardStep／方案 A／方案 B 勢牆）4V vs 2V 差分（m_gamma < 1e-12）。

// 數值測試以多個平行陣列同步索引（i/j 同時索引多個 Vec），故關閉 needless_range_loop。
#![allow(clippy::needless_range_loop)]

use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::traits::{ComplexSvdEngine, GeometryEngine, HermitianEigensolver};
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};

use sim_fields::chiral::{
    chiral_gram_eigenvalues, measure_g5_chiral_scheme_a_with_engines,
    measure_g5_chiral_with_engines, solve_chiral_svd, solve_chiral_svd_with_counters,
    ChiralHalvedOperator, ChiralPath, ChiralPathCounters, PureRustComplexSvd,
    CHIRAL_GRAM_NORM_THRESHOLD,
};
use sim_fields::dirac::{
    alpha_entry, assemble_wilson_dirac, beta_entry, measure_g5_scheme_a_with_solver,
    SPECTRAL_LAMBDA_MAIN,
};
use sim_fields::eigensolver::PureRustHermitianEigensolver;
use sim_fields::gates::{
    measure_g5_detailed_window_wall_with_solver, measure_g5_detailed_with_solver,
};
use sim_fields::gemm::PureRustComplexGemm;
use sim_fields::window_wall::{perp_wall_potentials, V_MAX};

type Cpx = [f64; 2];

#[inline]
fn cpx(re: f64, im: f64) -> Cpx {
    [re, im]
}

#[inline]
fn cadd(a: Cpx, b: Cpx) -> Cpx {
    [a[0] + b[0], a[1] + b[1]]
}

#[inline]
fn cmul(a: Cpx, b: Cpx) -> Cpx {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

/// i * z（與 chiral.rs 的切塊恆等式相同運算）。
#[inline]
fn imag_times(z: Cpx) -> Cpx {
    cpx(-z[1], z[0])
}

const SMALL_CAVITY_R_PAR_CUT: f64 = 5.0;
const STAGE0A_G5_SEED: u64 = 0x5EED_0A5A_0000_0002;

fn build_snapshot(r_par_cut: f64, window_kind: WindowKind) -> DecMeshSnapshot {
    let knobs = GeomKnobVector {
        window_kind,
        ..GeomKnobVector::canonical_hard(r_par_cut)
    };
    D6LatticeEngine::new()
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("canonical D6->H3 geometry must build")
}

fn build_snapshot_with_knobs(
    r_par_cut: f64,
    window_kind: WindowKind,
) -> (GeomKnobVector, DecMeshSnapshot) {
    let knobs = GeomKnobVector {
        window_kind,
        ..GeomKnobVector::canonical_hard(r_par_cut)
    };
    let snapshot = D6LatticeEngine::new()
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("canonical D6->H3 geometry must build");
    (knobs, snapshot)
}

/// Gamma_4 = [[0, -iI], [iI, 0]]（photon.rs op=1 的約定）。
fn gamma4(i: usize, j: usize) -> Cpx {
    if i / 2 == 0 && j / 2 == 1 {
        cpx(0.0, if j == i + 2 { -1.0 } else { 0.0 })
    } else if i / 2 == 1 && j / 2 == 0 {
        cpx(0.0, if j + 2 == i { 1.0 } else { 0.0 })
    } else {
        cpx(0.0, 0.0)
    }
}

fn mat4_mul(a: &[[Cpx; 4]; 4], b: &[[Cpx; 4]; 4]) -> [[Cpx; 4]; 4] {
    let mut out = [[cpx(0.0, 0.0); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            for k in 0..4 {
                out[i][j] = cadd(out[i][j], cmul(a[i][k], b[k][j]));
            }
        }
    }
    out
}

#[test]
fn gamma4_basis_locks() {
    // photon.rs e4_transform_packed 的 op=1 公式 = Gamma_4。
    let probe = [
        cpx(0.3, -1.2),
        cpx(-0.7, 0.4),
        cpx(2.1, 0.9),
        cpx(-1.1, -0.6),
    ];
    let y = [
        cpx(probe[2][1], -probe[2][0]),
        cpx(probe[3][1], -probe[3][0]),
        cpx(-probe[0][1], probe[0][0]),
        cpx(-probe[1][1], probe[1][0]),
    ];
    for i in 0..4 {
        let mut want = cpx(0.0, 0.0);
        for j in 0..4 {
            want = cadd(want, cmul(gamma4(i, j), probe[j]));
        }
        assert_eq!(y[i][0].to_bits(), want[0].to_bits());
        assert_eq!(y[i][1].to_bits(), want[1].to_bits());
    }

    // Gamma_4^2 = I 且與所有 alpha_k、beta 反對易。
    let mut g4 = [[cpx(0.0, 0.0); 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            g4[i][j] = gamma4(i, j);
        }
    }
    let g2 = mat4_mul(&g4, &g4);
    for (i, row) in g2.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            let want = if i == j { 1.0 } else { 0.0 };
            assert_eq!(value[0], want);
            assert_eq!(value[1], 0.0);
        }
    }
    let mut max_anticommutator = 0.0_f64;
    for axis in 0..4 {
        let mut x = [[cpx(0.0, 0.0); 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                x[i][j] = if axis < 3 {
                    alpha_entry(axis, i, j)
                } else {
                    beta_entry(i, j)
                };
            }
        }
        let left = mat4_mul(&g4, &x);
        let right = mat4_mul(&x, &g4);
        for i in 0..4 {
            for j in 0..4 {
                let sum = cadd(left[i][j], right[i][j]);
                max_anticommutator =
                    max_anticommutator.max((sum[0] * sum[0] + sum[1] * sum[1]).sqrt());
            }
        }
    }
    assert_eq!(
        max_anticommutator, 0.0,
        "Gamma_4 must anticommute with all alpha_k/beta"
    );
}

#[test]
fn direct_two_v_assembly_matches_four_v_block_cut_bitwise() {
    for window in [WindowKind::HardStep, WindowKind::SmoothCos4] {
        let (knobs, snapshot) = build_snapshot_with_knobs(SMALL_CAVITY_R_PAR_CUT, window);
        let _ = knobs;
        let nv = snapshot.vertex_count();
        let n2 = 2 * nv;
        let n4 = 4 * nv;
        // 無相位與確定性相位兩種情況都要逐位元。
        let mut phases: Vec<f64> = Vec::with_capacity(snapshot.edge_count());
        for eid in 0..snapshot.edge_count() {
            let raw = ((eid * 37 + 11) % 101) as f64;
            phases.push(0.2 * (raw / 50.0 - 1.0));
        }
        for phase_case in [None, Some(phases.as_slice())] {
            let h = assemble_wilson_dirac(&snapshot, phase_case).expect("4V assemble");
            let op =
                ChiralHalvedOperator::assemble(&snapshot, phase_case, None).expect("2V assemble");
            assert_eq!(op.dimension(), n2);
            let a = op.matrix();
            for i2 in 0..n2 {
                let u = i2 / 2;
                let aa = i2 % 2;
                for j2 in 0..n2 {
                    let v = j2 / 2;
                    let bb = j2 % 2;
                    let h_uu = h[(4 * u + aa) * n4 + (4 * v + bb)];
                    let h_ul = h[(4 * u + aa) * n4 + (4 * v + bb + 2)];
                    let reference = cadd(h_uu, imag_times(h_ul));
                    let got = a[i2 * n2 + j2];
                    assert_eq!(
                        got[0].to_bits(),
                        reference[0].to_bits(),
                        "A[{i2},{j2}] real not bitwise equal (window {window:?})"
                    );
                    assert_eq!(
                        got[1].to_bits(),
                        reference[1].to_bits(),
                        "A[{i2},{j2}] imag not bitwise equal (window {window:?})"
                    );
                }
            }
        }
    }
}

#[test]
fn four_v_spectrum_and_trace_match_chiral_singular_values() {
    let snapshot = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let nv = snapshot.vertex_count();
    let n2 = 2 * nv;
    let n4 = 4 * nv;
    let solver = PureRustHermitianEigensolver::new();
    let gemm = PureRustComplexGemm;
    let op = ChiralHalvedOperator::assemble(&snapshot, None, None).expect("2V assemble");
    let svd = PureRustComplexSvd::new();
    let decomp = solve_chiral_svd(&op, &solver, &gemm, Some(&svd)).expect("chiral svd");
    assert_eq!(decomp.path, ChiralPath::Gram);

    // 4V 全譜（升序）。
    let h = assemble_wilson_dirac(&snapshot, None).expect("4V assemble");
    let (evals, _vecs) = solver.solve_complex_hermitian(n4, &h).expect("4V spectrum");
    // 2V 奇異值升序 = 4V 正半譜（升序）。
    let mut max_abs_diff = 0.0_f64;
    for k in 0..n2 {
        let sigma_asc = decomp.singular_values[n2 - 1 - k];
        let diff = (evals[n2 + k] - sigma_asc).abs();
        max_abs_diff = max_abs_diff.max(diff);
    }
    assert!(
        max_abs_diff < 1.0e-13,
        "4V vs 2V spectrum diff = {max_abs_diff:e}"
    );

    // 3D 譜作用量跡：Tr exp(-H^2/L^2) == 2 sum exp(-sigma^2/L^2)。
    let lambda = SPECTRAL_LAMBDA_MAIN;
    let inv = 1.0 / (lambda * lambda);
    let mut trace_4v = 0.0_f64;
    for value in &evals {
        trace_4v += (-value * value * inv).exp();
    }
    let mut trace_2v = 0.0_f64;
    for &sigma in &decomp.singular_values {
        trace_2v += (-sigma * sigma * inv).exp();
    }
    let trace_2v = 2.0 * trace_2v;
    let rel = (trace_4v - trace_2v).abs() / trace_4v.abs();
    assert!(rel < 1.0e-13, "spectral trace relative diff = {rel:e}");
}

#[test]
fn kramers_paired_singular_values_without_gauge_field() {
    let snapshot = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let gemm = PureRustComplexGemm;
    let solver = PureRustHermitianEigensolver::new();
    let op = ChiralHalvedOperator::assemble(&snapshot, None, None).expect("2V assemble");
    let mut evals = chiral_gram_eigenvalues(&op, &solver, &gemm).expect("gram evals");
    evals.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    let mut max_pair_gap = 0.0_f64;
    let mut m = 0;
    while m + 1 < evals.len() {
        max_pair_gap = max_pair_gap.max((evals[m] - evals[m + 1]).abs());
        m += 2;
    }
    assert!(
        max_pair_gap < 1.0e-12,
        "Kramers pairing gap = {max_pair_gap:e} (ticket lock < 1e-12)"
    );
}

#[test]
fn g5_chiral_matches_four_v_hard_step() {
    let snapshot = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::HardStep);
    let solver = PureRustHermitianEigensolver::new();
    let gemm = PureRustComplexGemm;
    let svd = PureRustComplexSvd::new();
    let reference =
        measure_g5_detailed_with_solver(&snapshot, STAGE0A_G5_SEED, &solver).expect("4V G5");
    let chiral = measure_g5_chiral_with_engines(
        &snapshot,
        STAGE0A_G5_SEED,
        SPECTRAL_LAMBDA_MAIN,
        None,
        &solver,
        &gemm,
        &svd,
    )
    .expect("2V G5");
    assert_eq!(chiral.path, ChiralPath::Gram);
    let m = chiral.measurement;
    eprintln!(
        "G5 4V: h2={:.17e} h1={:.17e} s2={:.17e} mg={:.17e}\nG5 2V: h2={:.17e} h1={:.17e} s2={:.17e} mg={:.17e}",
        reference.term_h2,
        reference.term_h1,
        reference.s_second,
        reference.m_gamma,
        m.term_h2,
        m.term_h1,
        m.s_second,
        m.m_gamma
    );
    assert!((m.term_h2 - reference.term_h2).abs() < 1.0e-12);
    assert!((m.term_h1 - reference.term_h1).abs() < 1.0e-12);
    assert!((m.s_second - reference.s_second).abs() < 1.0e-12);
    assert!((m.m_gamma - reference.m_gamma).abs() < 1.0e-12);
}

#[test]
fn g5_chiral_matches_four_v_scheme_a() {
    let snapshot = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let solver = PureRustHermitianEigensolver::new();
    let gemm = PureRustComplexGemm;
    let svd = PureRustComplexSvd::new();
    let reference =
        measure_g5_scheme_a_with_solver(&snapshot, STAGE0A_G5_SEED, &solver).expect("4V scheme A");
    let chiral = measure_g5_chiral_scheme_a_with_engines(
        &snapshot,
        STAGE0A_G5_SEED,
        SPECTRAL_LAMBDA_MAIN,
        &solver,
        &gemm,
        &svd,
    )
    .expect("2V scheme A G5");
    let m = chiral.measurement;
    assert!((m.term_h2 - reference.term_h2).abs() < 1.0e-12);
    assert!((m.term_h1 - reference.term_h1).abs() < 1.0e-12);
    assert!((m.m_gamma - reference.m_gamma).abs() < 1.0e-12);
}

#[test]
fn g5_chiral_window_wall_and_dual_track_switch() {
    let snapshot = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let kappa = 1.5_f64;
    let weights = snapshot.as_view().window_weight.to_vec();
    let potentials = perp_wall_potentials(kappa, &weights).expect("wall potentials");
    let solver = PureRustHermitianEigensolver::new();
    let gemm = PureRustComplexGemm;
    let svd = PureRustComplexSvd::new();
    let op = ChiralHalvedOperator::assemble(&snapshot, None, Some(&potentials)).expect("2V wall");
    let counters = ChiralPathCounters::new();
    let decomp = solve_chiral_svd_with_counters(&op, &solver, &gemm, Some(&svd), Some(&counters))
        .expect("dual track svd");
    let expected_path = if op.infinity_norm() > CHIRAL_GRAM_NORM_THRESHOLD {
        ChiralPath::DirectSvd
    } else {
        ChiralPath::Gram
    };
    assert_eq!(decomp.path, expected_path);
    assert_eq!(counters.total(), 1);
    if expected_path == ChiralPath::DirectSvd {
        assert_eq!(counters.svd(), 1);
    } else {
        assert_eq!(counters.gram(), 1);
    }
    // 無論走哪條路，G5 都必須與 4V 勢牆路徑一致。
    let reference =
        measure_g5_detailed_window_wall_with_solver(&snapshot, STAGE0A_G5_SEED, kappa, &solver)
            .expect("4V wall G5");
    let chiral = measure_g5_chiral_with_engines(
        &snapshot,
        STAGE0A_G5_SEED,
        SPECTRAL_LAMBDA_MAIN,
        Some(&potentials),
        &solver,
        &gemm,
        &svd,
    )
    .expect("2V wall G5");
    eprintln!(
        "wall norm_inf={:.6} path={:?} 4V mg={:.17e} 2V mg={:.17e}",
        op.infinity_norm(),
        chiral.path,
        reference.m_gamma,
        chiral.measurement.m_gamma
    );
    assert!((chiral.measurement.term_h2 - reference.term_h2).abs() < 1.0e-12);
    assert!((chiral.measurement.term_h1 - reference.term_h1).abs() < 1.0e-12);
    assert!((chiral.measurement.m_gamma - reference.m_gamma).abs() < 1.0e-12);
    assert!(chiral.measurement.m_gamma < 1.0e-12);
}

#[test]
fn direct_svd_and_gram_agree_forces_dual_paths() {
    let snapshot = build_snapshot(SMALL_CAVITY_R_PAR_CUT, WindowKind::SmoothCos4);
    let gemm = PureRustComplexGemm;
    let solver = PureRustHermitianEigensolver::new();
    let svd = PureRustComplexSvd::new();
    let op = ChiralHalvedOperator::assemble(&snapshot, None, None).expect("2V assemble");
    let gram = solve_chiral_svd(&op, &solver, &gemm, Some(&svd)).expect("gram path");
    assert_eq!(gram.path, ChiralPath::Gram);
    let direct = sim_fields::chiral::solve_chiral_svd(
        &ChiralHalvedOperator::assemble(
            &snapshot,
            None,
            Some(&vec![V_MAX; snapshot.vertex_count()]),
        )
        .expect("forced high norm operator"),
        &solver,
        &gemm,
        Some(&svd),
    )
    .expect("svd path");
    assert_eq!(direct.path, ChiralPath::DirectSvd);
    // 同一矩陣、兩條路的奇異值必須一致。
    let direct_same = svd
        .zgesvd(op.dimension(), op.dimension(), op.matrix(), op.dimension())
        .expect("direct svd");
    let mut max_diff = 0.0_f64;
    for k in 0..op.dimension() {
        max_diff = max_diff.max((gram.singular_values[k] - direct_same.singular_values[k]).abs());
    }
    assert!(
        max_diff < 1.0e-13,
        "gram vs direct singular value diff = {max_diff:e}"
    );
}
