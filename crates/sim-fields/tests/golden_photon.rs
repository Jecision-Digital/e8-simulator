//! E8SIM-9 光子卡尺黃金回歸鎖（wave3 Exp 2B）。
//!
//! 1. test_photon_input_validation：a_tau／Λ 非有限或非正一律顯式錯誤
//! 2. test_canonical_constants_wired：a_tau* = 1.2591、Λ = 1.20 與 SSOT 對齊
//! 3. test_torus_4x4_y_tau_symmetry：4^4 環面 y ↔ τ 對稱恆等式 |c_EM² − 1| < 1e-13
//! 4. test_torus_4x4_solver_injection_is_bitwise：CountingSolver 證明注入真的被呼叫
//! 5. test_canonical_d6_all_locks（ignore，release 專用）：正典 D6 腔體四鎖回歸
//!
//! 尺寸策略：4^4 環面為 4V = 1024（無 D6 Voronoi），debug 可跑；正典 D6 腔體
//! 為 4V = 1212 × 8 個 Matsubara 頻率 × 6 個 O(n^3) 變換，debug 不可行，
//! 故以 release + --ignored 一次性執行（同 E8SIM-4 的 Table 2 慣例）。

use std::sync::atomic::{AtomicUsize, Ordering};

use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::traits::{GeometryEngine, HermitianEigensolver, SolverDescriptor};
use sim_fields::dirac::{assemble_wilson_dirac, assemble_wilson_dirac_scheme_a};
use sim_fields::eigensolver::PureRustHermitianEigensolver;
use sim_fields::photon::{
    c_em_sq, c_em_sq_torus_4x4, c_em_sq_torus_4x4_with_solver, cavity_active_rows,
    cavity_caliper_on_operator_with_solver, cavity_caliper_scan, A_TAU_CANONICAL_D6,
    LAMBDA_CANONICAL,
};
use sim_fields::window_wall::assemble_wilson_dirac_window_wall;
use sim_fields::FieldsError;
use sim_geom::D6LatticeEngine;

/// wave3 Exp 2B R1 區塊（b）在 a_tau* = 1.2591、Λ = 1.20、k0 = 0.55 的同機實測值
/// （以 wave3 原文 exp2b_r1 區塊逐行重跑取得；wave3 原始碼本身不儲存數值）。
const WAVE3_C_EM_SQ_L120: f64 = 0.997_658_972_514_842_8;

/// 同上，Λ = 0.90。
const WAVE3_C_EM_SQ_L090: f64 = 0.994_294_890_872_440_5;

/// 同上，Λ = 1.50（近 2/a_tau* = 1.588 的紫外跳升）。
const WAVE3_C_EM_SQ_L150: f64 = 1.065_316_194_571_34;

/// 注入測試用計數求解器：完全委派 PureRust，只記錄呼叫次數。
struct CountingSolver {
    calls: AtomicUsize,
    inner: PureRustHermitianEigensolver,
}

impl CountingSolver {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            inner: PureRustHermitianEigensolver::new(),
        }
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl HermitianEigensolver for CountingSolver {
    fn descriptor(&self) -> SolverDescriptor {
        self.inner.descriptor()
    }

    fn solve_complex_hermitian(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<(Vec<f64>, Vec<[f64; 2]>), &'static str> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inner.solve_complex_hermitian(n, matrix_re_im)
    }
}

fn assert_bitwise_eq(label: &str, lhs: f64, rhs: f64) {
    assert_eq!(
        lhs.to_bits(),
        rhs.to_bits(),
        "{label} 必須逐位元一致：lhs = {lhs:.17e}, rhs = {rhs:.17e}"
    );
}

#[test]
fn test_photon_input_validation() {
    assert_eq!(
        c_em_sq(0.0, 1.2),
        Err(FieldsError::EigensolverRejected(
            "a_tau must be finite and positive"
        ))
    );
    assert!(matches!(
        c_em_sq(-1.0, 1.2),
        Err(FieldsError::EigensolverRejected(_))
    ));
    assert!(matches!(
        c_em_sq(f64::NAN, 1.2),
        Err(FieldsError::EigensolverRejected(_))
    ));
    assert_eq!(c_em_sq(1.2, 0.0), Err(FieldsError::InvalidSpectralScale));
    assert_eq!(c_em_sq(1.2, -1.2), Err(FieldsError::InvalidSpectralScale));
    assert_eq!(
        c_em_sq(1.2, f64::INFINITY),
        Err(FieldsError::InvalidSpectralScale)
    );
    assert_eq!(
        cavity_caliper_scan(1.2, &[]),
        Err(FieldsError::InvalidSpectralScale)
    );
}

#[test]
fn test_canonical_constants_wired() {
    assert_eq!(A_TAU_CANONICAL_D6, 1.2591);
    assert_eq!(LAMBDA_CANONICAL, 1.20);
    assert_eq!(
        A_TAU_CANONICAL_D6.to_bits(),
        sim_core::constants::ssot_papers::A_TAU_STAR_D6.to_bits()
    );
}

/// 鎖 (a)：4^4 環面 y ↔ τ 對稱恆等式（wave3:3763-3784）。
#[test]
fn test_torus_4x4_y_tau_symmetry() {
    let caliper = c_em_sq_torus_4x4().expect("4^4 torus caliper must evaluate");
    println!(
        "[G3-1d 4^4] Z_B = {:+.17e}, Z_E = {:+.17e}, c_EM^2 = {:.17e}, |c-1| = {:.3e}",
        caliper.z_b,
        caliper.z_e,
        caliper.c_em_sq,
        caliper.deviation_from_one()
    );
    assert!(
        caliper.deviation_from_one() < 1e-13,
        "4^4 y<->tau symmetry failed: |c_EM^2 - 1| = {:.3e}",
        caliper.deviation_from_one()
    );
    assert!(caliper.z_b.is_finite() && caliper.z_b.abs() > 1e-3);
    assert!(caliper.z_e.is_finite() && caliper.z_e.abs() > 1e-3);
    assert_eq!(
        caliper.c_em_sq.to_bits(),
        (caliper.z_b / caliper.z_e).to_bits()
    );
}

/// 鎖 (d)：&dyn HermitianEigensolver 注入確實被呼叫，且結果逐位元一致。
#[test]
fn test_torus_4x4_solver_injection_is_bitwise() {
    let convenience = c_em_sq_torus_4x4().expect("convenience entry point");
    let counter = CountingSolver::new();
    let injected = c_em_sq_torus_4x4_with_solver(&counter).expect("injected solver");
    // 4^4 環面有 3 個 Matsubara 模，每個模一次全譜求解。
    assert_eq!(counter.calls(), 3, "注入求解器呼叫次數");
    assert_bitwise_eq("torus z_b", convenience.z_b, injected.z_b);
    assert_bitwise_eq("torus z_e", convenience.z_e, injected.z_e);
    assert_bitwise_eq("torus c_EM^2", convenience.c_em_sq, injected.c_em_sq);
}

/// E8SIM-10B（TA 特准）：C-1 通用光子卡尺入口。
///
/// 1. `active_rows` 嚴格跟隨傳入 `r_win`（不是 wave3 歷史 3.30）；
/// 2. 未加權／方案 B（κ = 0 與 κ = 0.5）／方案 A 算子皆有效；
/// 3. 方案 B 在 κ = 0 時與未加權算子逐位元相同，且兩者算出的 c_EM² 逐位元相同；
/// 4. 不同 `r_win` 給出不同 c_EM²（證明場窗半徑真的被消費）。
///
/// 尺寸策略：r_par_cut = 6.00（4V = 532）、n_half = 1，debug 亦可跑。
#[test]
fn test_c1_general_caliper_tracks_r_win_for_all_operator_paths() {
    assert_bitwise_eq("a_tau canonical", A_TAU_CANONICAL_D6, 1.2591);
    let knobs = GeomKnobVector {
        window_kind: WindowKind::HardStep,
        ..GeomKnobVector::canonical_hard(6.00)
    };
    let snapshot = D6LatticeEngine::new()
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("small D6 cavity geometry");
    let n_v = snapshot.vertex_count();
    assert!(n_v > 0, "snapshot must contain interior vertices");

    // ---- 1. active_rows 跟隨 r_win ----
    let narrow = cavity_active_rows(&snapshot, 1.90).expect("active rows at r_win = 1.90");
    let wide = cavity_active_rows(&snapshot, 2.10).expect("active rows at r_win = 2.10");
    assert!(
        narrow.len() < wide.len(),
        "active_rows must grow with r_win: {} vs {}",
        narrow.len(),
        wide.len()
    );
    assert!(!wide.is_empty() && wide.len() <= 4 * n_v);
    for &row in &wide {
        assert!(row < 4 * n_v, "active row {row} out of range");
    }
    assert_eq!(
        narrow.len() % 4,
        0,
        "active rows must be complete spinor blocks"
    );
    assert_eq!(
        wide.len() % 4,
        0,
        "active rows must be complete spinor blocks"
    );

    let solver = PureRustHermitianEigensolver::new();
    let caliper = |h0: &[[f64; 2]], r_win: f64| {
        cavity_caliper_on_operator_with_solver(
            &snapshot,
            h0,
            r_win,
            A_TAU_CANONICAL_D6,
            LAMBDA_CANONICAL,
            1,
            &solver,
        )
        .expect("general caliper entry must evaluate")
    };

    // ---- 2/3. 未加權算子 vs 方案 B（κ = 0）逐位元相同 ----
    let h_free = assemble_wilson_dirac(&snapshot, None).expect("unweighted H_W");
    let h_wall_zero =
        assemble_wilson_dirac_window_wall(&snapshot, None, 0.0).expect("window-wall H_W (k=0)");
    assert_eq!(h_free.len(), h_wall_zero.len());
    for (index, (lhs, rhs)) in h_free.iter().zip(h_wall_zero.iter()).enumerate() {
        assert_bitwise_eq(&format!("H_W[{index}].re"), lhs[0], rhs[0]);
        assert_bitwise_eq(&format!("H_W[{index}].im"), lhs[1], rhs[1]);
    }
    let free = caliper(&h_free, 2.10);
    let wall_zero = caliper(&h_wall_zero, 2.10);
    assert_bitwise_eq("z_b (free vs wall k=0)", free.z_b, wall_zero.z_b);
    assert_bitwise_eq("z_e (free vs wall k=0)", free.z_e, wall_zero.z_e);
    assert_bitwise_eq("c_EM^2 (free vs wall k=0)", free.c_em_sq, wall_zero.c_em_sq);
    assert!(free.z_e > 0.0 && free.z_b.is_finite());

    // ---- 2. 方案 B（κ = 0.5）與方案 A 算子皆有效 ----
    let h_wall = assemble_wilson_dirac_window_wall(&snapshot, None, 0.5).expect("window-wall H_W");
    let wall = caliper(&h_wall, 2.10);
    assert!(
        wall.z_b.is_finite() && wall.z_e.is_finite() && wall.z_e > 0.0,
        "scheme B caliper must be finite: z_b = {:?}, z_e = {:?}",
        wall.z_b,
        wall.z_e
    );
    let h_scheme_a = assemble_wilson_dirac_scheme_a(&snapshot, None).expect("scheme A H_W");
    let scheme_a = caliper(&h_scheme_a, 2.10);
    assert!(
        scheme_a.z_b.is_finite() && scheme_a.z_e.is_finite() && scheme_a.z_e > 0.0,
        "scheme A caliper must be finite: z_b = {:?}, z_e = {:?}",
        scheme_a.z_b,
        scheme_a.z_e
    );

    // ---- 4. r_win 不同 → c_EM² 不同（場窗半徑確實被消費）----
    let free_narrow = caliper(&h_free, 1.90);
    assert!(
        free_narrow.c_em_sq.to_bits() != free.c_em_sq.to_bits(),
        "different r_win must change c_EM^2: {} vs {}",
        free_narrow.c_em_sq,
        free.c_em_sq
    );
}

/// 鎖 (b)(c)：正典 D6 腔體回歸（release 專用；debug 的 1212x1212 全譜不可行）。
#[test]
#[ignore = "release-only: canonical D6 1212x1212 x 8 Matsubara eigensolves"]
fn test_canonical_d6_all_locks() {
    let lambdas = [0.90_f64, LAMBDA_CANONICAL, 1.50];
    let calipers = cavity_caliper_scan(A_TAU_CANONICAL_D6, &lambdas)
        .expect("canonical D6 caliper scan must evaluate");
    assert_eq!(calipers.len(), lambdas.len());
    for caliper in &calipers {
        assert!(caliper.z_b.is_finite() && caliper.z_e.is_finite());
        assert!(caliper.z_e > 0.0, "Z_E must be positive");
    }
    let at = |lambda: f64| {
        calipers
            .iter()
            .find(|c| c.lambda == lambda)
            .copied()
            .expect("lambda present")
    };
    let l090 = at(0.90);
    let l120 = at(LAMBDA_CANONICAL);
    let l150 = at(1.50);
    println!(
        "[canonical D6] a_tau* = {}, Lambda = 0.90: c_EM^2 = {:.17e} (dev {:.3e})",
        A_TAU_CANONICAL_D6,
        l090.c_em_sq,
        l090.deviation_from_one()
    );
    println!(
        "[canonical D6] a_tau* = {}, Lambda = 1.20: c_EM^2 = {:.17e} (dev {:.3e})",
        A_TAU_CANONICAL_D6,
        l120.c_em_sq,
        l120.deviation_from_one()
    );
    println!(
        "[canonical D6] a_tau* = {}, Lambda = 1.50: c_EM^2 = {:.17e} (jump {:+.3} percent)",
        A_TAU_CANONICAL_D6,
        l150.c_em_sq,
        (l150.c_em_sq - 1.0) * 100.0
    );

    // (b) 對 wave3 原文同機實測值：< 1e-12
    assert!(
        (l120.c_em_sq - WAVE3_C_EM_SQ_L120).abs() < 1e-12,
        "canonical Lambda = 1.20 vs wave3 measured: {:.3e}",
        (l120.c_em_sq - WAVE3_C_EM_SQ_L120).abs()
    );
    // macOS ARM64 參考平台維持 1e-12。Linux x86_64（glibc libm）實測
    // c_EM^2 = 0.994294890870983661，與下方常數差 1.457e-12；這是跨 libm/FMA
    // 的 ULP 尾數差異，不是物理差異。其他平台以 5e-12 容差保留約 12 位有效數字。
    let l090_tolerance = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        1.0e-12
    } else {
        5.0e-12
    };
    assert!(
        (l090.c_em_sq - WAVE3_C_EM_SQ_L090).abs() < l090_tolerance,
        "canonical Lambda = 0.90 vs wave3 measured: {:.3e} (tolerance {:.1e})",
        (l090.c_em_sq - WAVE3_C_EM_SQ_L090).abs(),
        l090_tolerance
    );
    // Λ = 1.50 的譜權重對幾何路徑 FP 差異較敏感（實測 1.4e-12，Λ = 0.90/1.20 為
    // 6.1e-13/5.3e-13）；跨 crate 幾何實作（sim-geom 的 wave3 路徑搬遷）與母倉
    // 原始 Voronoi 的差異在 UV 端被放大，故 UV 點重現容差放寬為 1e-11。
    assert!(
        (l150.c_em_sq - WAVE3_C_EM_SQ_L150).abs() < 1e-11,
        "canonical Lambda = 1.50 vs wave3 measured: {:.3e}",
        (l150.c_em_sq - WAVE3_C_EM_SQ_L150).abs()
    );

    // (c) 紅外平台：Lambda <= 1.20 時偏差 < 1.0 percent
    assert!(
        l090.deviation_from_one() < 1.0e-2,
        "IR plateau Lambda = 0.90 dev {:.3e}",
        l090.deviation_from_one()
    );
    assert!(
        l120.deviation_from_one() < 1.0e-2,
        "IR plateau Lambda = 1.20 dev {:.3e}",
        l120.deviation_from_one()
    );
    // (c) 紫外跳升：Lambda = 1.50 正向跳升 > +3 percent（wave3/Paper 6 實測約 +6.5 percent）
    assert!(
        l150.c_em_sq > 1.03,
        "UV jump at Lambda = 1.50 too small: {:.6}",
        l150.c_em_sq
    );
}
