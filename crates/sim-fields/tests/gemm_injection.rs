//! E8SIM-12：`ComplexGemmEngine` 注入的逐位元回歸鎖（Zone A，不開 feature）。
//!
//! 驗收（DoR B1）：
//! 1. `_with_gemm(PureRust)` 與舊入口**逐位元相同**
//!    （canonical duhamel samples；caliper `z_b`／`z_e`）；
//! 2. caliper 每個 Matsubara 頻率的 **10 次 `V^H Y`** 全部走注入引擎
//!    （`CountingGemm` 精確計數 10；n_half = 1）；
//! 3. 注入引擎確實被呼叫，且結果與舊入口逐位元一致。
//!
//! 尺寸策略：常態測試用小腔體（`r_par_cut = 5.0`，4V = 124）以支援 debug；
//! 正典 7.50（4V = 1212）的完整 Duhamel 逐位元鎖為 release-only `#[ignore]`
//! （與 `golden_fields.rs` 的 Table 2 慣例相同）。

use std::sync::atomic::{AtomicUsize, Ordering};

use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::traits::{
    ComplexGemmEngine, GemmDescriptor, GemmTranspose, GeometryEngine, HermitianEigensolver,
};
use sim_fields::dirac::{
    assemble_wilson_dirac, duhamel_second_variation, duhamel_second_variation_with_gemm,
    SPECTRAL_LAMBDA_MAIN,
};
use sim_fields::eigensolver::PureRustHermitianEigensolver;
use sim_fields::gemm::PureRustComplexGemm;
use sim_fields::links::pure_gauge_phases;
use sim_fields::photon::{
    cavity_caliper_on_operator_with_gemm, cavity_caliper_on_operator_with_solver,
    A_TAU_CANONICAL_D6, LAMBDA_CANONICAL,
};
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};

/// G5 純規範固定種子（stage0a；與 `golden_fields.rs` 相同）。
const STAGE0A_G5_SEED: u64 = 0x5EED_0A5A_0000_0002;
/// 正典 D6 腔體半徑（V = 303、4V = 1212）。
const CANONICAL_R_PAR_CUT: f64 = 7.50;
/// debug 友善小腔體（V = 31、4V = 124）。
const SMALL_CAVITY_R_PAR_CUT: f64 = 5.00;
/// 小腔體 caliper 的場窗半徑。
const SMALL_CAVITY_R_WIN: f64 = 2.10;

fn build_snapshot(r_par_cut: f64) -> DecMeshSnapshot {
    let knobs = GeomKnobVector {
        window_kind: WindowKind::HardStep,
        ..GeomKnobVector::canonical_hard(r_par_cut)
    };
    D6LatticeEngine::new()
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("D6 geometry must build")
}

fn assert_bitwise(label: &str, lhs: f64, rhs: f64) {
    assert_eq!(
        lhs.to_bits(),
        rhs.to_bits(),
        "{label} 必須逐位元一致：lhs = {lhs:.17e}, rhs = {rhs:.17e}"
    );
}

/// 計算一次完整 Duhamel 所需的頻譜與純規範場。
fn duhamel_inputs(snap: &DecMeshSnapshot) -> (Vec<f64>, Vec<[f64; 2]>, Vec<f64>) {
    let h = assemble_wilson_dirac(snap, None).expect("H_W[1] must assemble");
    let n = 4 * snap.vertex_count();
    let (evals, evecs) = PureRustHermitianEigensolver::new()
        .solve_complex_hermitian(n, &h)
        .expect("pure Rust spectrum");
    let field = pure_gauge_phases(snap, STAGE0A_G5_SEED);
    (evals, evecs, field)
}

/// 舊入口 vs `_with_gemm(PureRust)`：Duhamel 三個回傳值逐位元相同。
fn assert_duhamel_bitwise(snap: &DecMeshSnapshot, label: &str) {
    let (evals, evecs, field) = duhamel_inputs(snap);
    let baseline = duhamel_second_variation(snap, &evals, &evecs, &field, SPECTRAL_LAMBDA_MAIN)
        .expect("legacy duhamel must succeed");
    let injected = duhamel_second_variation_with_gemm(
        snap,
        &evals,
        &evecs,
        &field,
        SPECTRAL_LAMBDA_MAIN,
        &PureRustComplexGemm,
    )
    .expect("injected duhamel must succeed");
    assert_bitwise(&format!("{label} term_h2"), baseline.0, injected.0);
    assert_bitwise(&format!("{label} term_h1"), baseline.1, injected.1);
    assert_bitwise(&format!("{label} s_second"), baseline.2, injected.2);
    println!(
        "[E8SIM-12][duhamel-bitwise][{label}] V={} term_h2={:+.17e} term_h1={:+.17e} s_second={:+.17e} (all bits equal)",
        snap.vertex_count(),
        baseline.0,
        baseline.1,
        baseline.2
    );
}

#[test]
fn test_duhamel_with_gemm_pure_rust_is_bitwise() {
    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT);
    assert_eq!(snap.vertex_count(), 31, "small cavity V anchor");
    assert_duhamel_bitwise(&snap, "small-cavity");
}

#[test]
#[ignore = "release-only: canonical 4V = 1212 Duhamel bitwise lock (pure Rust spectrum ~6.4 s)"]
fn test_duhamel_with_gemm_canonical_1212_is_bitwise() {
    if cfg!(debug_assertions) {
        panic!("canonical 4V = 1212 bitwise lock is release-only; run with --release --ignored");
    }
    let snap = build_snapshot(CANONICAL_R_PAR_CUT);
    assert_eq!(snap.vertex_count(), 303, "canonical V anchor");
    assert_duhamel_bitwise(&snap, "canonical-7.50");
}

/// caliper 舊入口 vs `_with_gemm(PureRust)`：`z_b`／`z_e` 逐位元相同。
#[test]
fn test_caliper_with_gemm_pure_rust_is_bitwise() {
    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT);
    let h = assemble_wilson_dirac(&snap, None).expect("H_W[1] must assemble");
    let solver = PureRustHermitianEigensolver::new();
    let baseline = cavity_caliper_on_operator_with_solver(
        &snap,
        &h,
        SMALL_CAVITY_R_WIN,
        A_TAU_CANONICAL_D6,
        LAMBDA_CANONICAL,
        1,
        &solver,
    )
    .expect("legacy caliper must succeed");
    let injected = cavity_caliper_on_operator_with_gemm(
        &snap,
        &h,
        SMALL_CAVITY_R_WIN,
        A_TAU_CANONICAL_D6,
        LAMBDA_CANONICAL,
        1,
        &solver,
        &PureRustComplexGemm,
    )
    .expect("injected caliper must succeed");
    assert_bitwise("caliper z_b", baseline.z_b, injected.z_b);
    assert_bitwise("caliper z_e", baseline.z_e, injected.z_e);
    assert_bitwise("caliper c_EM^2", baseline.c_em_sq, injected.c_em_sq);
    println!(
        "[E8SIM-12][caliper-bitwise] V={} z_b={:+.17e} z_e={:+.17e} c_EM^2={:.17e} (all bits equal)",
        snap.vertex_count(),
        baseline.z_b,
        baseline.z_e,
        baseline.c_em_sq
    );
}

/// 只計數、完全委派 `PureRustComplexGemm` 的注入引擎。
struct CountingGemm {
    calls: AtomicUsize,
    inner: PureRustComplexGemm,
}

impl CountingGemm {
    fn new() -> Self {
        Self {
            calls: AtomicUsize::new(0),
            inner: PureRustComplexGemm,
        }
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[allow(clippy::too_many_arguments)]
impl ComplexGemmEngine for CountingGemm {
    fn descriptor(&self) -> GemmDescriptor {
        self.inner.descriptor()
    }

    fn zgemm(
        &self,
        trans_a: GemmTranspose,
        trans_b: GemmTranspose,
        m: usize,
        n: usize,
        k: usize,
        alpha: [f64; 2],
        a: &[[f64; 2]],
        lda: usize,
        b: &[[f64; 2]],
        ldb: usize,
        beta: [f64; 2],
        c: &mut [[f64; 2]],
        ldc: usize,
    ) -> Result<(), &'static str> {
        assert_eq!(
            trans_a,
            GemmTranspose::ConjTranspose,
            "caliper 的 V^H Y 必須是 ConjTranspose"
        );
        assert_eq!(
            trans_b,
            GemmTranspose::None,
            "caliper 的 V^H Y 右運算元必須是 NoTrans"
        );
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inner.zgemm(
            trans_a, trans_b, m, n, k, alpha, a, lda, b, ldb, beta, c, ldc,
        )
    }
}

/// 每個 Matsubara 頻率恰好 10 次 `V^H Y`（4 × packed Duhamel ＋ 2 × e4_parts × 3）。
#[test]
fn test_caliper_with_gemm_covers_ten_contractions_per_frequency() {
    let snap = build_snapshot(SMALL_CAVITY_R_PAR_CUT);
    let h = assemble_wilson_dirac(&snap, None).expect("H_W[1] must assemble");
    let solver = PureRustHermitianEigensolver::new();
    let counting = CountingGemm::new();
    let injected = cavity_caliper_on_operator_with_gemm(
        &snap,
        &h,
        SMALL_CAVITY_R_WIN,
        A_TAU_CANONICAL_D6,
        LAMBDA_CANONICAL,
        1,
        &solver,
        &counting,
    )
    .expect("counting caliper must succeed");
    assert_eq!(
        counting.calls(),
        10,
        "n_half = 1 時每個頻率必須恰好 10 次 V^H Y（4 packed + 2*3 e4 transform）"
    );
    // 注入引擎與舊入口逐位元一致（證明計數路徑真的被消費）。
    let baseline = cavity_caliper_on_operator_with_solver(
        &snap,
        &h,
        SMALL_CAVITY_R_WIN,
        A_TAU_CANONICAL_D6,
        LAMBDA_CANONICAL,
        1,
        &solver,
    )
    .expect("legacy caliper must succeed");
    assert_bitwise("counting caliper z_b", baseline.z_b, injected.z_b);
    assert_bitwise("counting caliper z_e", baseline.z_e, injected.z_e);
    println!(
        "[E8SIM-12][coverage] n_half=1 -> injected V^H Y calls = {} (expected 10)",
        counting.calls()
    );
}
