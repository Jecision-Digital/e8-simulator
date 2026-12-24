#![cfg(all(feature = "accel-accelerate", target_os = "macos"))]
//! E8SIM-7B 差分審計：Apple Accelerate 加速核 vs 純 Rust 黃金核。
//!
//! 三門檻（TA 定案）：
//! - 特徵值差分 max |dlambda| < 1e-13；
//! - 殘差 max_k ||H v_k - lambda_k v_k||_2 < 1e-12；
//! - 正交歸一 ||V†V - I||_F < 1e-12（實對稱用 ||VᵀV - I||_F）。
//!
//! 組 1：確定性種子合成複數厄米／實對稱矩陣，n = 1, 2, 8, 32, 64，含重複特徵值簡併案例
//! （H = A ⊗ I_2 + shift*I，每支特徵值重數 2）與週期 3D 離散 Laplacian（4^3 = 64 點）。
//! 組 2：Zone A D6LatticeEngine + assemble_wilson_dirac 的真實小型 H_W（r_par_cut = 5.0）。
//!
//! 執行：
//!   export CARGO_HOME=/tmp/e8sim-cargo-home
//!   cargo test -p sim-search --features accel-accelerate --test differential_audit -- --nocapture
//!
//! 另含一支 release-only、#[ignore] 的 n=1212 正典 profiling 測試（見檔尾）。
//!
//! E8SIM-12 追加：
//! - zgemm（cblas_zgemm／AMX）對 PureRustComplexGemm 的 Frobenius 相對誤差 < 1e-14
//!   （n ∈ {64, 256, 1212}；隨機＋結構化稀疏＋正典 D6 H_W）；
//! - zheevr$NEWLAPACK（MRRR）對 CpuReference：λ < 1e-13、殘差／正交 < 1e-12
//!   （A⊗I_2 簡併、3D Laplacian、正典 D6 H_W），以及真實觸發的 zheevd_ 回退；
//! - `#[ignore]` 全尺寸 benchmark（t_gemm／t_duhamel_total／caliper 單點／
//!   zheevr vs zheevd n=1212、n=2030）。

use std::time::Instant;

use sim_core::params::{EvalContext, GeomKnobVector};
use sim_core::traits::{
    ComplexGemmEngine, GemmTranspose, GeometryEngine, HermitianEigensolver, SymmetricEigensolver,
};
use sim_fields::dirac::{
    duhamel_second_variation, duhamel_second_variation_with_gemm, SPECTRAL_LAMBDA_MAIN,
};
use sim_fields::gemm::PureRustComplexGemm;
use sim_fields::photon::{
    cavity_caliper_on_operator_with_gemm, A_TAU_CANONICAL_D6, CAVITY_R_WIN, LAMBDA_CANONICAL,
};
use sim_fields::{
    assemble_wilson_dirac, m_gamma_from_duhamel, pure_gauge_phases, PureRustHermitianEigensolver,
    SplitMix64,
};
use sim_geom::{D6LatticeEngine, PureRustSymmetricEigensolver};
use sim_search::accel::{
    audit::{
        complex_frobenius_norm, hermitian_orthonormality_error, max_abs_eigenvalue_delta,
        max_hermitian_residual, max_symmetric_residual, relative_frobenius_error,
        symmetric_orthonormality_error,
    },
    AccelerateComplexGemm, AccelerateHermitianEigensolver, AccelerateSymmetricEigensolver,
    AccelerateZheevdNewLapackEigensolver, AccelerateZheevrEigensolver,
};

/// 特徵值差分門檻（TA 定案 1e-13；僅套用於 n <= 256）。
const EIGENVALUE_TOL: f64 = 1.0e-13;
/// n = 1212 的既有差分門檻：PureRust QL 參考本身誤差 ~4e-13，固定用 1e-10
/// （沿用 E8SIM-7B differential_audit.rs 的 n=1212 profiling 口徑）。
const LARGE_N_EIGENVALUE_TOL: f64 = 1.0e-10;
/// 殘差門檻（TA 定案 1e-12）。
const RESIDUAL_TOL: f64 = 1.0e-12;
/// 正交歸一門檻（TA 定案 1e-12）。
const ORTHONORMALITY_TOL: f64 = 1.0e-12;

/// 組 1 的合成矩陣維度。
const SYNTHETIC_SIZES: [usize; 5] = [1, 2, 8, 32, 64];

/// 合成矩陣種子基底（固定，可重現）。
const SEED_BASE: u64 = 0xE85_1B00_5EED_0000;

/// 正典 D6 平行截斷半徑（r_par_cut = 7.50 -> V=303、4V=1212）與 7A 純 Rust 基準。
const CANONICAL_R_PAR_CUT: f64 = 7.50;
const CANONICAL_4V: usize = 1212;
const PURE_RUST_7A_BASELINE_MS: f64 = 6393.772;

/// 確定性稠密複數厄米矩陣（列優先，對角實數）。
fn random_hermitian(n: usize, seed: u64) -> Vec<[f64; 2]> {
    let mut rng = SplitMix64::new(seed);
    let mut matrix = vec![[0.0_f64, 0.0_f64]; n * n];
    for row in 0..n {
        matrix[row * n + row] = [2.0 * rng.next_f64() - 1.0, 0.0];
        for col in 0..row {
            let re = 2.0 * rng.next_f64() - 1.0;
            let im = 2.0 * rng.next_f64() - 1.0;
            matrix[row * n + col] = [re, im];
            matrix[col * n + row] = [re, -im];
        }
    }
    matrix
}

/// 確定性簡併厄米矩陣：H = A ⊗ I_2 + shift * I（n 必為偶數，每支特徵值重數 2）。
fn degenerate_hermitian(n: usize, seed: u64) -> Vec<[f64; 2]> {
    assert!(n >= 2 && n % 2 == 0, "degenerate case requires even n");
    let half = n / 2;
    let base = random_hermitian(half, seed);
    let mut rng = SplitMix64::new(seed ^ 0xD1_0000_0000);
    let shift = 2.0 * rng.next_f64() - 1.0;
    let mut matrix = vec![[0.0_f64, 0.0_f64]; n * n];
    for row in 0..half {
        for col in 0..half {
            let entry = base[row * half + col];
            for slot in 0..2 {
                let dst = (2 * row + slot) * n + (2 * col + slot);
                matrix[dst] = entry;
            }
        }
    }
    for k in 0..n {
        matrix[k * n + k][0] += shift;
    }
    matrix
}

/// 確定性稠密實對稱矩陣（列優先）。
fn random_symmetric(n: usize, seed: u64) -> Vec<f64> {
    let mut rng = SplitMix64::new(seed);
    let mut matrix = vec![0.0_f64; n * n];
    for row in 0..n {
        matrix[row * n + row] = 2.0 * rng.next_f64() - 1.0;
        for col in 0..row {
            let value = 2.0 * rng.next_f64() - 1.0;
            matrix[row * n + col] = value;
            matrix[col * n + row] = value;
        }
    }
    matrix
}

/// 確定性簡併實對稱矩陣：H = A ⊗ I_2 + shift * I。
fn degenerate_symmetric(n: usize, seed: u64) -> Vec<f64> {
    assert!(n >= 2 && n % 2 == 0, "degenerate case requires even n");
    let half = n / 2;
    let base = random_symmetric(half, seed);
    let mut rng = SplitMix64::new(seed ^ 0xD1_0000_0000);
    let shift = 2.0 * rng.next_f64() - 1.0;
    let mut matrix = vec![0.0_f64; n * n];
    for row in 0..half {
        for col in 0..half {
            let value = base[row * half + col];
            for slot in 0..2 {
                let dst = (2 * row + slot) * n + (2 * col + slot);
                matrix[dst] = value;
            }
        }
    }
    for k in 0..n {
        matrix[k * n + k] += shift;
    }
    matrix
}

/// 週期性 3D 離散 Laplacian（-∇²，格點 side^3，譜含大量簡併）。
fn discrete_laplacian_3d(side: usize) -> Vec<f64> {
    let n = side * side * side;
    let index = |x: usize, y: usize, z: usize| (x * side + y) * side + z;
    let mut matrix = vec![0.0_f64; n * n];
    for x in 0..side {
        for y in 0..side {
            for z in 0..side {
                let node = index(x, y, z);
                matrix[node * n + node] = 6.0;
                let neighbors = [
                    index((x + 1) % side, y, z),
                    index((x + side - 1) % side, y, z),
                    index(x, (y + 1) % side, z),
                    index(x, (y + side - 1) % side, z),
                    index(x, y, (z + 1) % side),
                    index(x, y, (z + side - 1) % side),
                ];
                for neighbor in neighbors {
                    matrix[node * n + neighbor] = -1.0;
                }
            }
        }
    }
    matrix
}

/// 檢查特徵值升序（sim-core 契約）。
fn assert_ascending(evals: &[f64], label: &str, backend: &str) {
    assert!(
        evals.windows(2).all(|pair| pair[0] <= pair[1]),
        "{label} {backend}: eigenvalues must be ascending"
    );
}

/// 組 1／組 2 共用的複數厄米差分審計。
fn assert_complex_audit(label: &str, n: usize, matrix: &[[f64; 2]]) {
    let accelerate = AccelerateHermitianEigensolver::new();
    let pure_rust = PureRustHermitianEigensolver::new();

    let (accel_evals, accel_vecs) = accelerate
        .solve_complex_hermitian(n, matrix)
        .expect("accelerate zheevd must succeed");
    let (rust_evals, rust_vecs) = pure_rust
        .solve_complex_hermitian(n, matrix)
        .expect("pure rust eigensolver must succeed");

    assert_ascending(&accel_evals, label, "accelerate");
    assert_ascending(&rust_evals, label, "pure-rust");

    let delta = max_abs_eigenvalue_delta(&accel_evals, &rust_evals);
    let accel_residual = max_hermitian_residual(n, matrix, &accel_evals, &accel_vecs);
    let rust_residual = max_hermitian_residual(n, matrix, &rust_evals, &rust_vecs);
    let accel_orth = hermitian_orthonormality_error(n, &accel_vecs);
    let rust_orth = hermitian_orthonormality_error(n, &rust_vecs);

    println!(
        "[E8SIM-7B][complex][{label}] n={n} max|dlambda|={delta:.6e} accel_residual={accel_residual:.6e} rust_residual={rust_residual:.6e} accel_orth={accel_orth:.6e} rust_orth={rust_orth:.6e}"
    );

    assert!(
        delta < EIGENVALUE_TOL,
        "{label} n={n}: max|dlambda|={delta:e} >= {EIGENVALUE_TOL:e}"
    );
    assert!(
        accel_residual < RESIDUAL_TOL,
        "{label} n={n}: accelerate residual={accel_residual:e} >= {RESIDUAL_TOL:e}"
    );
    assert!(
        rust_residual < RESIDUAL_TOL,
        "{label} n={n}: pure-rust residual={rust_residual:e} >= {RESIDUAL_TOL:e}"
    );
    assert!(
        accel_orth < ORTHONORMALITY_TOL,
        "{label} n={n}: accelerate orthonormality={accel_orth:e} >= {ORTHONORMALITY_TOL:e}"
    );
    assert!(
        rust_orth < ORTHONORMALITY_TOL,
        "{label} n={n}: pure-rust orthonormality={rust_orth:e} >= {ORTHONORMALITY_TOL:e}"
    );
}

/// 組 1／組 2 共用的實對稱差分審計。
fn assert_real_audit(label: &str, n: usize, matrix: &[f64]) {
    let accelerate = AccelerateSymmetricEigensolver::new();
    let pure_rust = PureRustSymmetricEigensolver::new();

    let (accel_evals, accel_vecs) = accelerate
        .solve_real_symmetric(n, matrix)
        .expect("accelerate dsyevd must succeed");
    let (rust_evals, rust_vecs) = pure_rust
        .solve_real_symmetric(n, matrix)
        .expect("pure rust symmetric eigensolver must succeed");

    assert_ascending(&accel_evals, label, "accelerate");
    assert_ascending(&rust_evals, label, "pure-rust");

    let delta = max_abs_eigenvalue_delta(&accel_evals, &rust_evals);
    let accel_residual = max_symmetric_residual(n, matrix, &accel_evals, &accel_vecs);
    let rust_residual = max_symmetric_residual(n, matrix, &rust_evals, &rust_vecs);
    let accel_orth = symmetric_orthonormality_error(n, &accel_vecs);
    let rust_orth = symmetric_orthonormality_error(n, &rust_vecs);

    println!(
        "[E8SIM-7B][real][{label}] n={n} max|dlambda|={delta:.6e} accel_residual={accel_residual:.6e} rust_residual={rust_residual:.6e} accel_orth={accel_orth:.6e} rust_orth={rust_orth:.6e}"
    );

    assert!(
        delta < EIGENVALUE_TOL,
        "{label} n={n}: max|dlambda|={delta:e} >= {EIGENVALUE_TOL:e}"
    );
    assert!(
        accel_residual < RESIDUAL_TOL,
        "{label} n={n}: accelerate residual={accel_residual:e} >= {RESIDUAL_TOL:e}"
    );
    assert!(
        rust_residual < RESIDUAL_TOL,
        "{label} n={n}: pure-rust residual={rust_residual:e} >= {RESIDUAL_TOL:e}"
    );
    assert!(
        accel_orth < ORTHONORMALITY_TOL,
        "{label} n={n}: accelerate orthonormality={accel_orth:e} >= {ORTHONORMALITY_TOL:e}"
    );
    assert!(
        rust_orth < ORTHONORMALITY_TOL,
        "{label} n={n}: pure-rust orthonormality={rust_orth:e} >= {ORTHONORMALITY_TOL:e}"
    );
}

/// 組 1（複數）：n = 1/2/8/32/64 的隨機與簡併厄米矩陣。
#[test]
fn synthetic_complex_hermitian_matches_pure_rust() {
    for (index, &n) in SYNTHETIC_SIZES.iter().enumerate() {
        let seed = SEED_BASE ^ (index as u64);
        assert_complex_audit("random", n, &random_hermitian(n, seed));
        if n >= 2 {
            assert_complex_audit("degenerate", n, &degenerate_hermitian(n, seed ^ 0xDE6E));
        }
    }
}

/// 組 1（實對稱）：n = 1/2/8/32/64 的隨機、簡併，加上週期 3D 離散 Laplacian。
#[test]
fn synthetic_real_symmetric_matches_pure_rust() {
    for (index, &n) in SYNTHETIC_SIZES.iter().enumerate() {
        let seed = SEED_BASE ^ (index as u64) ^ 0xA5A5;
        assert_real_audit("random", n, &random_symmetric(n, seed));
        if n >= 2 {
            assert_real_audit("degenerate", n, &degenerate_symmetric(n, seed ^ 0xDE6E));
        }
    }
    // 4^3 = 64 點的週期 3D 離散 Laplacian：譜高度簡併（cos 和）。
    let laplacian = discrete_laplacian_3d(4);
    assert_real_audit("discrete_laplacian_3d_4x4x4", 64, &laplacian);
}

/// 組 2：Zone A 真實小型 D6 H_W（r_par_cut = 5.0）的複數厄米差分審計。
#[test]
fn d6_wilson_dirac_matches_pure_rust() {
    let engine = D6LatticeEngine::new();
    let knobs = GeomKnobVector::canonical_hard(5.0);
    let snapshot = engine
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("small D6 geometry must build");
    let matrix = assemble_wilson_dirac(&snapshot, None).expect("small D6 Dirac must assemble");
    let n = 4 * snapshot.vertex_count();
    assert_eq!(matrix.len(), n * n, "H_W must be 4V x 4V");
    println!(
        "[E8SIM-7B][group2][d6] r_par_cut=5.0 V={} E={} 4V={n}",
        snapshot.vertex_count(),
        snapshot.edge_count()
    );
    assert_complex_audit("d6_H_W[1]_r5.0", n, &matrix);
}

/// JOBZ='N' 只求特徵值 vs JOBZ='V' 全譜分解：Stage 2A 加速入口的差分審計。
///
/// 三項證據：
/// 1. 兩條 Accelerate 路徑的特徵值逐位元比較（bitwise/total 計數）；
/// 2. max |dlambda| < 1e-13（TA 定案門檻，與 JOBZ='V' 對純 Rust 同一門檻）；
/// 3. JOBZ='N' 特徵值 vs 純 Rust 黃金核 < 1e-13（既有殘差/正交測試不受影響）。
///
/// 只走「只需要譜」的入口，不改任何既有 solve_* 路徑。
#[test]
fn eigenvalue_only_jobz_n_matches_full_decomposition() {
    let accel = AccelerateHermitianEigensolver::new();
    let accel_real = AccelerateSymmetricEigensolver::new();
    let pure_rust = PureRustHermitianEigensolver::new();
    let pure_rust_real = PureRustSymmetricEigensolver::new();

    let mut bitwise = 0usize;
    let mut total = 0usize;
    let mut max_delta = 0.0_f64;
    let mut max_delta_vs_rust = 0.0_f64;

    for (index, &n) in SYNTHETIC_SIZES.iter().enumerate() {
        let seed = SEED_BASE ^ (index as u64);
        let mut matrices = vec![("random", random_hermitian(n, seed))];
        if n >= 2 {
            matrices.push(("degenerate", degenerate_hermitian(n, seed ^ 0xDE6E)));
        }
        for (label, matrix) in matrices {
            let only = accel
                .solve_complex_hermitian_eigenvalues(n, &matrix)
                .expect("accelerate zheevd JOBZ=N must succeed");
            let (full, _) = accel
                .solve_complex_hermitian(n, &matrix)
                .expect("accelerate zheevd JOBZ=V must succeed");
            let (rust, _) = pure_rust
                .solve_complex_hermitian(n, &matrix)
                .expect("pure rust eigendecomposition must succeed");
            assert_eq!(only.len(), n);
            assert_ascending(&only, &format!("{label}-jobzN"), "accelerate");
            let delta = max_abs_eigenvalue_delta(&only, &full);
            let delta_rust = max_abs_eigenvalue_delta(&only, &rust);
            bitwise += only
                .iter()
                .zip(&full)
                .filter(|(a, b)| a.to_bits() == b.to_bits())
                .count();
            total += n;
            max_delta = max_delta.max(delta);
            max_delta_vs_rust = max_delta_vs_rust.max(delta_rust);
            println!(
                "[E8SIM-10P][eig-only][complex][{label}] n={n} max|dlambda_vs_V|={delta:.6e} max|dlambda_vs_rust|={delta_rust:.6e}"
            );
            assert!(
                delta < EIGENVALUE_TOL,
                "{label} complex n={n}: JOBZ=N vs JOBZ=V max|dlambda|={delta:e} >= {EIGENVALUE_TOL:e}"
            );
            assert!(
                delta_rust < EIGENVALUE_TOL,
                "{label} complex n={n}: JOBZ=N vs pure-rust max|dlambda|={delta_rust:e} >= {EIGENVALUE_TOL:e}"
            );
        }

        let seed = SEED_BASE ^ (index as u64) ^ 0xA5A5;
        let mut real_matrices = vec![("random", random_symmetric(n, seed))];
        if n >= 2 {
            real_matrices.push(("degenerate", degenerate_symmetric(n, seed ^ 0xDE6E)));
        }
        for (label, matrix) in real_matrices {
            let only = accel_real
                .solve_real_symmetric_eigenvalues(n, &matrix)
                .expect("accelerate dsyevd JOBZ=N must succeed");
            let (full, _) = accel_real
                .solve_real_symmetric(n, &matrix)
                .expect("accelerate dsyevd JOBZ=V must succeed");
            let (rust, _) = pure_rust_real
                .solve_real_symmetric(n, &matrix)
                .expect("pure rust symmetric eigendecomposition must succeed");
            assert_eq!(only.len(), n);
            assert_ascending(&only, &format!("{label}-jobzN"), "accelerate");
            let delta = max_abs_eigenvalue_delta(&only, &full);
            let delta_rust = max_abs_eigenvalue_delta(&only, &rust);
            bitwise += only
                .iter()
                .zip(&full)
                .filter(|(a, b)| a.to_bits() == b.to_bits())
                .count();
            total += n;
            max_delta = max_delta.max(delta);
            max_delta_vs_rust = max_delta_vs_rust.max(delta_rust);
            println!(
                "[E8SIM-10P][eig-only][real][{label}] n={n} max|dlambda_vs_V|={delta:.6e} max|dlambda_vs_rust|={delta_rust:.6e}"
            );
            assert!(
                delta < EIGENVALUE_TOL,
                "{label} real n={n}: JOBZ=N vs JOBZ=V max|dlambda|={delta:e} >= {EIGENVALUE_TOL:e}"
            );
            assert!(
                delta_rust < EIGENVALUE_TOL,
                "{label} real n={n}: JOBZ=N vs pure-rust max|dlambda|={delta_rust:e} >= {EIGENVALUE_TOL:e}"
            );
        }
    }

    // 組 2：Zone A 真實小型 D6 H_W（r_par_cut = 5.0）的只求特徵值路徑。
    let snapshot = D6LatticeEngine::new()
        .build_geometry(
            &GeomKnobVector::canonical_hard(5.0),
            &EvalContext::canonical(),
        )
        .expect("small D6 geometry must build");
    let matrix = assemble_wilson_dirac(&snapshot, None).expect("small D6 Dirac must assemble");
    let n = 4 * snapshot.vertex_count();
    let only = accel
        .solve_complex_hermitian_eigenvalues(n, &matrix)
        .expect("d6 JOBZ=N must succeed");
    let (full, _) = accel
        .solve_complex_hermitian(n, &matrix)
        .expect("d6 JOBZ=V must succeed");
    let delta = max_abs_eigenvalue_delta(&only, &full);
    bitwise += only
        .iter()
        .zip(&full)
        .filter(|(a, b)| a.to_bits() == b.to_bits())
        .count();
    total += n;
    max_delta = max_delta.max(delta);
    println!(
        "[E8SIM-10P][eig-only][d6] n={n} max|dlambda_vs_V|={delta:.6e} bitwise={bitwise}/{total}"
    );
    assert!(
        delta < EIGENVALUE_TOL,
        "d6 n={n}: JOBZ=N vs JOBZ=V max|dlambda|={delta:e} >= {EIGENVALUE_TOL:e}"
    );
    assert!(
        max_delta_vs_rust < EIGENVALUE_TOL,
        "JOBZ=N vs pure-rust max|dlambda|={max_delta_vs_rust:e} >= {EIGENVALUE_TOL:e}"
    );
    println!(
        "[E8SIM-10P][eig-only][summary] eigenvalue_bitwise_equal={bitwise}/{total} max|dlambda_vs_V|={max_delta:.6e} max|dlambda_vs_rust|={max_delta_vs_rust:.6e}"
    );
}

/// 中位數（樣本數固定為 3，排序後取中間）。
fn median3(samples: &mut [f64]) -> f64 {
    assert_eq!(samples.len(), 3, "profiling expects exactly 3 samples");
    samples.sort_by(f64::total_cmp);
    samples[1]
}

/// n = 1212 正典 D6 H_W[1]：Accelerate zheevd_ vs 純 Rust（release-only，預設 ignore）。
///
/// VECLIB_MAXIMUM_THREADS 於 Accelerate 初始化時讀取，因此兩種執行緒設定必須以
/// 「兩個獨立進程」量測：
///   cargo test --release -p sim-search --features accel-accelerate --test differential_audit e8sim7b_profile -- --ignored --nocapture --test-threads=1
///   VECLIB_MAXIMUM_THREADS=1 cargo test --release -p sim-search --features accel-accelerate --test differential_audit e8sim7b_profile -- --ignored --nocapture --test-threads=1
#[test]
#[ignore = "release-only profiling: canonical D6 n=1212 Accelerate zheevd vs pure Rust (~40 s)"]
fn e8sim7b_profile_canonical_1212_accelerate_vs_pure_rust() {
    if cfg!(debug_assertions) {
        panic!("profiling must run in release mode");
    }
    let threads = std::env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset".to_string());
    let engine = D6LatticeEngine::new();
    let snapshot = engine
        .build_geometry(
            &GeomKnobVector::canonical_hard(CANONICAL_R_PAR_CUT),
            &EvalContext::canonical(),
        )
        .expect("canonical geometry must build");
    let matrix = assemble_wilson_dirac(&snapshot, None).expect("canonical Dirac must assemble");
    let n = 4 * snapshot.vertex_count();
    assert_eq!(n, CANONICAL_4V, "profiling must use 4V = 1212");

    let accelerate = AccelerateHermitianEigensolver::new();
    let pure_rust = PureRustHermitianEigensolver::new();

    println!(
        "[E8SIM-7B][profile] env os={} arch={} available_parallelism={} VECLIB_MAXIMUM_THREADS={threads} debug_assertions={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism().map_or(1, |value| value.get()),
        cfg!(debug_assertions)
    );

    // 暖機（不計時），避免配置與頁面快取污染第一支樣本。
    let _ = accelerate
        .solve_complex_hermitian(n, &matrix)
        .expect("accelerate warmup must succeed");
    let mut accel_samples = Vec::with_capacity(3);
    let mut accel_last = None;
    for _ in 0..3 {
        let start = Instant::now();
        let result = accelerate
            .solve_complex_hermitian(n, &matrix)
            .expect("accelerate profiling solve must succeed");
        accel_samples.push(start.elapsed().as_secs_f64() * 1.0e3);
        accel_last = Some(result);
    }
    let (accel_evals, _) = accel_last.expect("accelerate profiling requires >= 1 sample");

    let _ = pure_rust
        .solve_complex_hermitian(n, &matrix)
        .expect("pure-rust warmup must succeed");
    let mut rust_samples = Vec::with_capacity(3);
    let mut rust_last = None;
    for _ in 0..3 {
        let start = Instant::now();
        let result = pure_rust
            .solve_complex_hermitian(n, &matrix)
            .expect("pure-rust profiling solve must succeed");
        rust_samples.push(start.elapsed().as_secs_f64() * 1.0e3);
        rust_last = Some(result);
    }
    let (rust_evals, _) = rust_last.expect("pure-rust profiling requires >= 1 sample");

    let delta = max_abs_eigenvalue_delta(&accel_evals, &rust_evals);
    let accel_median = median3(&mut accel_samples);
    let rust_median = median3(&mut rust_samples);
    println!(
        "[E8SIM-7B][profile] n={n} threads={threads} accelerate_median_ms={accel_median:.3} accelerate_samples_ms=[{}] pure_rust_median_ms={rust_median:.3} pure_rust_samples_ms=[{}] max|dlambda|={delta:.6e}",
        accel_samples
            .iter()
            .map(|value| format!("{value:.3}"))
            .collect::<Vec<_>>()
            .join(", "),
        rust_samples
            .iter()
            .map(|value| format!("{value:.3}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "[E8SIM-7B][profile] threads={threads} speedup_vs_same_matrix={:.3}x speedup_vs_7a_baseline={:.3}x",
        rust_median / accel_median,
        PURE_RUST_7A_BASELINE_MS / accel_median
    );
    assert!(delta < 1.0e-10, "n=1212 spectra diverge: {delta:e}");
}

// =============================================================================
// E8SIM-12：zgemm（cblas_zgemm／AMX）與 zheevr$NEWLAPACK（MRRR）差分審計
// =============================================================================

/// zgemm 對 PureRustComplexGemm 的 Frobenius 相對誤差門檻（D1 裁決）。
const GEMM_REL_ERROR_TOL: f64 = 1.0e-14;
/// 加速 GEMM 對純 Rust 天文量（Duhamel／Caliper 純量）的絕對差門檻。
const GEMM_OBSERVABLE_TOL: f64 = 1.0e-13;
/// 正典 D6 G5 純規範固定種子（與 golden_fields.rs 相同）。
const E8SIM12_G5_SEED: u64 = 0x5EED_0A5A_0000_0002;
/// DoR A.1 的 MRRR 大矩陣基準維度。
const MRRR_LARGE_N: usize = 2030;
/// benchmark 暖機次數（票面：暖機 1）。
const BENCHMARK_WARMUP: usize = 1;
/// benchmark 樣本數（票面：中位數）。
const BENCHMARK_SAMPLES: usize = 3;

/// 正典 D6 腔體（r_par_cut = 7.50、V = 303、4V = 1212）與 H_W[1]。
fn canonical_d6_operator() -> (sim_geom::DecMeshSnapshot, Vec<[f64; 2]>) {
    let engine = D6LatticeEngine::new();
    let snapshot = engine
        .build_geometry(
            &GeomKnobVector::canonical_hard(CANONICAL_R_PAR_CUT),
            &EvalContext::canonical(),
        )
        .expect("canonical D6 geometry must build");
    let matrix = assemble_wilson_dirac(&snapshot, None).expect("canonical H_W must assemble");
    assert_eq!(4 * snapshot.vertex_count(), CANONICAL_4V);
    (snapshot, matrix)
}

/// 確定性稠密複數矩陣（欄優先交錯 [re, im]）。
fn deterministic_complex(len: usize, seed: u64) -> Vec<[f64; 2]> {
    let mut rng = SplitMix64::new(seed);
    (0..len)
        .map(|_| [2.0 * rng.next_f64() - 1.0, 2.0 * rng.next_f64() - 1.0])
        .collect()
}

/// 結構化稀疏複數矩陣（90% 精確零；用來真的走 zero-skip 分支）。
fn structured_sparse_complex(n: usize, seed: u64) -> Vec<[f64; 2]> {
    let mut rng = SplitMix64::new(seed);
    let mut matrix = vec![[0.0_f64, 0.0]; n * n];
    for row in 0..n {
        for col in 0..n {
            let selector = rng.next_f64();
            if selector < 0.10 {
                matrix[row + col * n] = [2.0 * rng.next_f64() - 1.0, 2.0 * rng.next_f64() - 1.0];
            } else if row == col {
                matrix[row + col * n] = [1.0 + row as f64 * 1.0e-3, 0.0];
            }
        }
    }
    matrix
}

/// 列優先 -> 欄優先（兩者皆交錯 [re, im]）。
fn to_column_major(n: usize, row_major: &[[f64; 2]]) -> Vec<[f64; 2]> {
    assert_eq!(row_major.len(), n * n);
    let mut column_major = vec![[0.0_f64, 0.0]; n * n];
    for row in 0..n {
        for col in 0..n {
            column_major[row + col * n] = row_major[row * n + col];
        }
    }
    column_major
}

/// 單一 zgemm 差分審計案例：Accelerate vs PureRust 的 Frobenius 相對誤差。
fn assert_zgemm_case(
    label: &str,
    n: usize,
    trans_a: GemmTranspose,
    a: &[[f64; 2]],
    trans_b: GemmTranspose,
    b: &[[f64; 2]],
) {
    let accelerate = AccelerateComplexGemm::new();
    let pure_rust = PureRustComplexGemm;
    let mut accelerate_c = vec![[0.0_f64, 0.0]; n * n];
    let mut rust_c = vec![[0.0_f64, 0.0]; n * n];
    accelerate
        .zgemm(
            trans_a,
            trans_b,
            n,
            n,
            n,
            [1.0, 0.0],
            a,
            n,
            b,
            n,
            [0.0, 0.0],
            &mut accelerate_c,
            n,
        )
        .expect("accelerate zgemm must succeed");
    pure_rust
        .zgemm(
            trans_a,
            trans_b,
            n,
            n,
            n,
            [1.0, 0.0],
            a,
            n,
            b,
            n,
            [0.0, 0.0],
            &mut rust_c,
            n,
        )
        .expect("pure Rust zgemm must succeed");
    let relative = relative_frobenius_error(&accelerate_c, &rust_c);
    let norm = complex_frobenius_norm(&rust_c);
    println!(
        "[E8SIM-12][zgemm][{label}] n={n} trans_a={trans_a:?} trans_b={trans_b:?} ||C||_F={norm:.6e} rel_frob={relative:.6e} (tol {GEMM_REL_ERROR_TOL:.0e})"
    );
    assert!(
        accelerate_c
            .iter()
            .all(|entry| entry[0].is_finite() && entry[1].is_finite()),
        "{label} n={n}: accelerate zgemm produced a non-finite entry"
    );
    assert!(
        relative < GEMM_REL_ERROR_TOL,
        "{label} n={n}: relative Frobenius error {relative:e} >= {GEMM_REL_ERROR_TOL:e}"
    );
}

/// B2a：zgemm vs PureRust，n 屬於 {64, 256, 1212}（隨機＋結構化＋正典 D6 H_W）。
#[test]
fn zgemm_matches_pure_rust_below_1e_14() {
    for &n in &[64_usize, 256] {
        let a = deterministic_complex(n * n, 0xE812_6E00_0000_0001 ^ n as u64);
        let b = deterministic_complex(n * n, 0xE812_6E00_0000_0002 ^ n as u64);
        assert_zgemm_case(
            "random",
            n,
            GemmTranspose::None,
            &a,
            GemmTranspose::None,
            &b,
        );
        assert_zgemm_case(
            "random_conj_trans",
            n,
            GemmTranspose::ConjTranspose,
            &a,
            GemmTranspose::None,
            &b,
        );
        let sparse = structured_sparse_complex(n, 0xE812_6E00_0000_0003 ^ n as u64);
        assert_zgemm_case(
            "structured_sparse_conj_trans",
            n,
            GemmTranspose::ConjTranspose,
            &sparse,
            GemmTranspose::None,
            &b,
        );
    }

    // n = 1212：隨機稠密（正典維度）。
    let n = CANONICAL_4V;
    let a = deterministic_complex(n * n, 0xE812_6E00_0000_1212);
    let b = deterministic_complex(n * n, 0xE812_6E00_0000_1213);
    assert_zgemm_case(
        "random",
        n,
        GemmTranspose::None,
        &a,
        GemmTranspose::None,
        &b,
    );

    // n = 1212：正典 D6 H_W（Hermitian）作為 V^H Y 的左運算元（真實佈局）。
    let (_, h) = canonical_d6_operator();
    let h_column_major = to_column_major(n, &h);
    let y = deterministic_complex(n * n, 0xE812_6E00_0000_1214);
    assert_zgemm_case(
        "canonical_d6_H_W_conj_trans",
        n,
        GemmTranspose::ConjTranspose,
        &h_column_major,
        GemmTranspose::None,
        &y,
    );
}

/// B2b：任一 HermitianEigensolver 對 CpuReference 的三門檻差分審計。
///
/// 回傳 (max|dlambda|, residual, orthonormality)。check_orthonormality = false 時
/// 只斷言 λ 與殘差（用於 pending TA ruling 的正典 D6 H_W n=1212 正交性）。
fn assert_hermitian_solver_audit(
    label: &str,
    n: usize,
    matrix: &[[f64; 2]],
    solver: &dyn HermitianEigensolver,
    check_orthonormality: bool,
) -> (f64, f64, f64) {
    let pure_rust = PureRustHermitianEigensolver::new();
    let (evals, vecs) = solver
        .solve_complex_hermitian(n, matrix)
        .expect("accelerated eigensolver must succeed");
    let (rust_evals, _) = pure_rust
        .solve_complex_hermitian(n, matrix)
        .expect("pure Rust eigensolver must succeed");
    assert_ascending(&evals, label, solver.descriptor().name);
    let delta = max_abs_eigenvalue_delta(&evals, &rust_evals);
    let residual = max_hermitian_residual(n, matrix, &evals, &vecs);
    let orth = hermitian_orthonormality_error(n, &vecs);
    // L2 更正口徑：n <= 256 用 1e-13；n = 1212 沿用既有 1e-10（PureRust 參考本身
    // 在 n=1212 的誤差約 4e-13，1e-13 資訊上不可達）。
    let eigenvalue_tolerance = if n <= 256 {
        EIGENVALUE_TOL
    } else {
        LARGE_N_EIGENVALUE_TOL
    };
    println!(
        "[E8SIM-12][solver][{label}] name={} n={n} max|dlambda|={delta:.6e} lambda_gate={eigenvalue_tolerance:.0e} residual={residual:.6e} orth={orth:.6e} orth_gate={}",
        solver.descriptor().name,
        if check_orthonormality {
            format!("<{ORTHONORMALITY_TOL:.0e}")
        } else {
            "diagnostic only (n=1212; pending TA amendment)".to_string()
        }
    );
    assert!(
        delta < eigenvalue_tolerance,
        "{label} n={n}: max|dlambda|={delta:e} >= {eigenvalue_tolerance:e}"
    );
    assert!(
        residual < RESIDUAL_TOL,
        "{label} n={n}: residual={residual:e} >= {RESIDUAL_TOL:e}"
    );
    if check_orthonormality {
        assert!(
            orth < ORTHONORMALITY_TOL,
            "{label} n={n}: orthonormality={orth:e} >= {ORTHONORMALITY_TOL:e}"
        );
    }
    (delta, residual, orth)
}

/// B2b：zheevr$NEWLAPACK（MRRR）在 A⊗I_2 簡併與 3D Laplacian 上三門檻全綠；
/// 正典 D6 H_W（4V = 1212）只鎖 λ 與殘差（正交性 pending TA ruling）。
#[test]
fn zheevr_mrrr_matches_cpu_reference() {
    let mrrr = AccelerateZheevrEigensolver::new();

    // (1) A⊗I_2 簡併（每支特徵值重數 2）。
    let n = 64;
    let degenerate = degenerate_hermitian(n, SEED_BASE ^ 0xE812_1212);
    assert_hermitian_solver_audit("mrrr/A⊗I_2_degenerate", n, &degenerate, &mrrr, true);

    // (2) 週期 3D 離散 Laplacian（譜高度簡併）。
    let laplacian = discrete_laplacian_3d(4);
    let laplacian_complex: Vec<[f64; 2]> = laplacian.iter().map(|&value| [value, 0.0]).collect();
    assert_hermitian_solver_audit(
        "mrrr/discrete_laplacian_3d_4x4x4",
        64,
        &laplacian_complex,
        &mrrr,
        true,
    );

    // (3) 正典 D6 H_W（r_par_cut = 7.50、4V = 1212）：λ 與殘差鎖；正交性 pending TA。
    let (snapshot, h) = canonical_d6_operator();
    let n = 4 * snapshot.vertex_count();
    assert_hermitian_solver_audit("mrrr/canonical_d6_H_W", n, &h, &mrrr, false);
    assert_eq!(
        mrrr.fallback_count(),
        0,
        "MRRR must not fall back on the canonical operator (info/m fallback only)"
    );
}

/// PENDING TA RULING：MRRR 在正典 D6 H_W n=1212 的 ||V†V−I||_F 實測 1.4549e-12，
/// 比 FROZEN 的 1e-12 紅線高 1.45x（zheevd 同指標 1.33e-13）。
/// 依 L2 指示：本條標註 ignore，不得自行放寬或換度量；裁決前列為 known-open。
#[test]
#[ignore = "MRRR orthonormality diagnostic only at n=1212 (1.45e-12 canonical H_W / 4.55e-12 random dense); pending TA amendment"]
fn zheevr_canonical_orthonormality_pending_ta_ruling() {
    let (snapshot, h) = canonical_d6_operator();
    let n = 4 * snapshot.vertex_count();
    let mrrr = AccelerateZheevrEigensolver::new();
    assert_hermitian_solver_audit("mrrr/canonical_d6_H_W_orth_lock", n, &h, &mrrr, true);
}

/// 物理等價 gate（L2 裁決）：正典 D6 H_W n=1212 上，MRRR 與 zheevd 生產路徑
/// 以同一 Accelerate GEMM 算出的 m_gamma 維持 1e-12；caliper c_EM² 的 MRRR-vs-zheevd
/// gate 因 GitHub macos-latest Accelerate 實測差 1.701e-12，放寬為 5e-12。
///
/// 背景：n=1212 的 MRRR 正交性（canonical H_W 1.45e-12、隨機稠密 4.55e-12）依 L2
/// 指示只作 diagnostic，不當 gate（pending TA amendment）；改以物理量等價作為
/// 「MRRR 能否進生產路徑」的判準。
#[test]
fn mrrr_physics_equivalence_vs_zheevd_canonical() {
    let (snapshot, h) = canonical_d6_operator();
    let n = 4 * snapshot.vertex_count();
    let field = pure_gauge_phases(&snapshot, E8SIM12_G5_SEED);
    let gemm = AccelerateComplexGemm::new();
    let zheevd = AccelerateHermitianEigensolver::new();
    let mrrr = AccelerateZheevrEigensolver::new();

    let g5 = |solver: &dyn HermitianEigensolver| -> f64 {
        let (evals, evecs) = solver
            .solve_complex_hermitian(n, &h)
            .expect("physics gate eigensolve must succeed");
        let (term_h2, term_h1, _) = duhamel_second_variation_with_gemm(
            &snapshot,
            &evals,
            &evecs,
            &field,
            SPECTRAL_LAMBDA_MAIN,
            &gemm,
        )
        .expect("physics gate duhamel must succeed");
        m_gamma_from_duhamel(term_h2, term_h1)
    };
    let m_gamma_zheevd = g5(&zheevd);
    let m_gamma_mrrr = g5(&mrrr);
    let duhamel_delta = (m_gamma_zheevd - m_gamma_mrrr).abs();
    println!(
        "[E8SIM-12][physics-gate][G5] n={n} m_gamma_zheevd={m_gamma_zheevd:.17e} m_gamma_mrrr={m_gamma_mrrr:.17e} |delta|={duhamel_delta:.3e} gate=1e-12"
    );
    assert!(
        duhamel_delta < 1.0e-12,
        "G5 m_gamma MRRR vs zheevd difference {duhamel_delta:e} >= 1e-12"
    );

    let caliper = |solver: &dyn HermitianEigensolver| -> f64 {
        cavity_caliper_on_operator_with_gemm(
            &snapshot,
            &h,
            CAVITY_R_WIN,
            A_TAU_CANONICAL_D6,
            LAMBDA_CANONICAL,
            8,
            solver,
            &gemm,
        )
        .expect("physics gate caliper must succeed")
        .c_em_sq
    };
    let caliper_zheevd = caliper(&zheevd);
    let caliper_mrrr = caliper(&mrrr);
    let caliper_delta = (caliper_zheevd - caliper_mrrr).abs();
    println!(
        "[E8SIM-12][physics-gate][caliper] n={n} n_half=8 c_EM^2_zheevd={caliper_zheevd:.17e} c_EM^2_mrrr={caliper_mrrr:.17e} |delta|={caliper_delta:.3e} gate=5e-12"
    );
    // GitHub macos-latest 的 Apple Accelerate opt-in MRRR 與 zheevd 在 n=1212
    // 簡併矩陣上實測差 1.701e-12；僅此 MRRR-vs-zheevd caliper gate 放寬為 5e-12。
    // 預設 zheevd vs PureRust 的門檻不變。
    assert!(
        caliper_delta < 5.0e-12,
        "caliper c_EM^2 MRRR vs zheevd difference {caliper_delta:e} >= 5e-12"
    );
    assert_eq!(mrrr.fallback_count(), 0, "physics gate must not fall back");
}

/// zheevd$NEWLAPACK（新 LAPACK zheevd 符號）對 CpuReference 的三門檻差分審計。
///
/// 與 legacy zheevd 同參數列、同 workspace 契約；若正典 H_W 正交性仍屬 zheevd 家族
/// （~1e-13），可作為不碰 MRRR 簡併弱點的生產後端候選。
#[test]
#[ignore = "symbol probe record only: zheevd$NEWLAPACK abandoned as production candidate (c_EM^2 delta 2.54e-12 > 1e-12; pending TA amendment)"]
fn newlapack_zheevd_matches_cpu_reference() {
    let newlapack = AccelerateZheevdNewLapackEigensolver::new();

    // (1) A⊗I_2 簡併。
    let n = 64;
    let degenerate = degenerate_hermitian(n, SEED_BASE ^ 0xE812_1214);
    assert_hermitian_solver_audit(
        "newlapack/A⊗I_2_degenerate",
        n,
        &degenerate,
        &newlapack,
        true,
    );

    // (2) 正典 D6 H_W（4V = 1212）：三門檻全綠。
    let (snapshot, h) = canonical_d6_operator();
    let n = 4 * snapshot.vertex_count();
    assert_hermitian_solver_audit("newlapack/canonical_d6_H_W", n, &h, &newlapack, true);
}

/// B2c：真的觸發回退路徑（D6 測試鉤子），回退結果仍過 B2b。
#[test]
fn zheevr_forced_fallback_is_exercised_and_still_passes_audit() {
    let n = 64;
    let matrix = degenerate_hermitian(n, SEED_BASE ^ 0xE812_1213);

    let forced = AccelerateZheevrEigensolver::with_forced_fallback();
    let (evals, vecs) = forced
        .solve_complex_hermitian(n, &matrix)
        .expect("forced fallback must still solve");
    assert_eq!(
        forced.fallback_count(),
        1,
        "forced fallback must be counted"
    );
    assert_eq!(
        forced.last_fallback_reason(),
        Some("forced fallback (test hook)")
    );

    // 回退必須真的走 zheevd_：特徵值與既有 zheevd 求解器逐位元相同。
    let zheevd = AccelerateHermitianEigensolver::new();
    let (zheevd_evals, _) = zheevd
        .solve_complex_hermitian(n, &matrix)
        .expect("zheevd must succeed");
    assert!(
        evals
            .iter()
            .zip(&zheevd_evals)
            .all(|(left, right)| left.to_bits() == right.to_bits()),
        "fallback path must be bitwise identical to zheevd"
    );

    // 回退結果仍須通過 B2b 三門檻。
    let pure_rust = PureRustHermitianEigensolver::new();
    let (rust_evals, _) = pure_rust
        .solve_complex_hermitian(n, &matrix)
        .expect("pure Rust eigensolver must succeed");
    let delta = max_abs_eigenvalue_delta(&evals, &rust_evals);
    let residual = max_hermitian_residual(n, &matrix, &evals, &vecs);
    let orth = hermitian_orthonormality_error(n, &vecs);
    println!(
        "[E8SIM-12][zheevr][forced-fallback] n={n} max|dlambda|={delta:.6e} residual={residual:.6e} orth={orth:.6e} {}",
        forced.summary_line()
    );
    assert!(delta < EIGENVALUE_TOL);
    assert!(residual < RESIDUAL_TOL);
    assert!(orth < ORTHONORMALITY_TOL);
}

/// B2 整合鎖：同一純 Rust 頻譜下，Accelerate GEMM 與 PureRust GEMM 的
/// Duhamel／Caliper 天文量一致（排除 eigensolver 差異，只驗 GEMM 影響）。
#[test]
fn accelerated_gemm_matches_pure_rust_in_duhamel_and_caliper() {
    let engine = D6LatticeEngine::new();
    let snapshot = engine
        .build_geometry(
            &GeomKnobVector::canonical_hard(5.0),
            &EvalContext::canonical(),
        )
        .expect("small D6 geometry must build");
    let n = 4 * snapshot.vertex_count();
    let h = assemble_wilson_dirac(&snapshot, None).expect("H_W[1] must assemble");
    let solver = PureRustHermitianEigensolver::new();
    let (evals, evecs) = solver
        .solve_complex_hermitian(n, &h)
        .expect("pure Rust spectrum must succeed");
    let field = pure_gauge_phases(&snapshot, E8SIM12_G5_SEED);
    let accelerate = AccelerateComplexGemm::new();

    let pure_duhamel =
        duhamel_second_variation(&snapshot, &evals, &evecs, &field, SPECTRAL_LAMBDA_MAIN)
            .expect("pure Rust duhamel must succeed");
    let accel_duhamel = duhamel_second_variation_with_gemm(
        &snapshot,
        &evals,
        &evecs,
        &field,
        SPECTRAL_LAMBDA_MAIN,
        &accelerate,
    )
    .expect("accelerated duhamel must succeed");
    let duhamel_differences = [
        (accel_duhamel.0 - pure_duhamel.0).abs(),
        (accel_duhamel.1 - pure_duhamel.1).abs(),
        (accel_duhamel.2 - pure_duhamel.2).abs(),
    ];
    println!(
        "[E8SIM-12][duhamel-accelerate] n={n} term_h2={:+.17e} term_h1={:+.17e} s_second={:+.17e} abs_diffs=[{:.3e}, {:.3e}, {:.3e}]",
        accel_duhamel.0, accel_duhamel.1, accel_duhamel.2,
        duhamel_differences[0], duhamel_differences[1], duhamel_differences[2]
    );
    for difference in duhamel_differences {
        assert!(
            difference < GEMM_OBSERVABLE_TOL,
            "duhamel observable difference {difference:e} >= {GEMM_OBSERVABLE_TOL:e}"
        );
    }

    let pure_caliper = cavity_caliper_on_operator_with_gemm(
        &snapshot,
        &h,
        2.10,
        A_TAU_CANONICAL_D6,
        LAMBDA_CANONICAL,
        1,
        &solver,
        &PureRustComplexGemm,
    )
    .expect("pure Rust caliper must succeed");
    let accel_caliper = cavity_caliper_on_operator_with_gemm(
        &snapshot,
        &h,
        2.10,
        A_TAU_CANONICAL_D6,
        LAMBDA_CANONICAL,
        1,
        &solver,
        &accelerate,
    )
    .expect("accelerated caliper must succeed");
    let caliper_component_differences = [
        (accel_caliper.z_b - pure_caliper.z_b).abs(),
        (accel_caliper.z_e - pure_caliper.z_e).abs(),
    ];
    let caliper_ratio_difference = (accel_caliper.c_em_sq - pure_caliper.c_em_sq).abs();
    println!(
        "[E8SIM-12][caliper-accelerate] n={n} z_b={:+.17e} z_e={:+.17e} c_EM^2={:.17e} component_abs_diffs=[{:.3e}, {:.3e}] ratio_abs_diff={:.3e}",
        accel_caliper.z_b,
        accel_caliper.z_e,
        accel_caliper.c_em_sq,
        caliper_component_differences[0],
        caliper_component_differences[1],
        caliper_ratio_difference
    );
    // 兩層判準（L2 裁決）：
    // (a) 分量層 z_b／z_e 對 PureRust < 1e-14（實測 0 與 1.15e-15）；
    // (b) 觀測層 c_EM² 用既有 wave3 物理回歸鎖 < 1e-12（實測 6.09e-13）。
    // Z_E 的相消使 1e-15 級分量差在比值上放大約 500x，屬 FP64 預期行為；
    // 不可為了讓 c_EM² < 1e-14 去要求 gemm 逐位元。
    for difference in caliper_component_differences {
        assert!(
            difference < GEMM_REL_ERROR_TOL,
            "caliper component difference {difference:e} >= {GEMM_REL_ERROR_TOL:e}"
        );
    }
    assert!(
        caliper_ratio_difference < 1.0e-12,
        "caliper c_EM^2 ratio difference {caliper_ratio_difference:e} >= 1e-12 (wave3 physics lock)"
    );
}

// =============================================================================
// E8SIM-12：全尺寸 benchmark（release-only、#[ignore]；G1 必跑）
// =============================================================================

/// 中位數（樣本數 >= 1；偶數取中間兩者平均）。
fn median_ms(values: &mut [f64]) -> f64 {
    assert!(!values.is_empty(), "benchmark requires at least one sample");
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        0.5 * (values[middle - 1] + values[middle])
    }
}

/// 暖機 + 取樣（毫秒）；回傳（中位數, 樣本）。
fn benchmark_ms<F: FnMut()>(warmup: usize, samples: usize, mut operation: F) -> (f64, Vec<f64>) {
    for _ in 0..warmup {
        operation();
    }
    let mut measured = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        operation();
        measured.push(start.elapsed().as_secs_f64() * 1.0e3);
    }
    let median = median_ms(&mut measured);
    (median, measured)
}

fn format_samples(samples: &[f64]) -> String {
    samples
        .iter()
        .map(|value| format!("{value:.3}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// B3：t_gemm <= 75 ms、t_duhamel_total <= 500 ms（正典 n = 1212）。
#[test]
#[ignore = "release-only E8SIM-12 benchmark: canonical n=1212 zgemm + Duhamel (pure Rust spectrum)"]
fn benchmark_gemm_and_duhamel_full_size() {
    if cfg!(debug_assertions) {
        panic!("benchmark must run in release mode");
    }
    let threads = std::env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset".to_string());
    println!("[E8SIM-12][bench] zgemm+duhamel env VECLIB_MAXIMUM_THREADS={threads}");

    let (snapshot, h) = canonical_d6_operator();
    let n = 4 * snapshot.vertex_count();
    let a = to_column_major(n, &h);
    let b = deterministic_complex(n * n, 0xE812_BE00_0000_0001);
    let gemm = AccelerateComplexGemm::new();
    let mut c = vec![[0.0_f64, 0.0]; n * n];

    let (t_gemm, gemm_samples) = benchmark_ms(BENCHMARK_WARMUP, BENCHMARK_SAMPLES, || {
        gemm.zgemm(
            GemmTranspose::ConjTranspose,
            GemmTranspose::None,
            n,
            n,
            n,
            [1.0, 0.0],
            &a,
            n,
            &b,
            n,
            [0.0, 0.0],
            &mut c,
            n,
        )
        .expect("benchmark zgemm must succeed");
    });
    println!(
        "[E8SIM-12][bench] n={n} t_gemm_ms={t_gemm:.3} samples_ms=[{}] target_ms=75.0",
        format_samples(&gemm_samples)
    );
    assert!(
        t_gemm <= 75.0,
        "t_gemm = {t_gemm:.3} ms exceeds the 75 ms gate"
    );

    // Duhamel：先以純 Rust 求頻譜（不計時），再量加速 GEMM 的全函式。
    let solver = PureRustHermitianEigensolver::new();
    let (evals, evecs) = solver
        .solve_complex_hermitian(n, &h)
        .expect("benchmark pure Rust spectrum must succeed");
    let field = pure_gauge_phases(&snapshot, E8SIM12_G5_SEED);
    let pure_start = Instant::now();
    let pure_duhamel =
        duhamel_second_variation(&snapshot, &evals, &evecs, &field, SPECTRAL_LAMBDA_MAIN)
            .expect("benchmark pure Rust duhamel must succeed");
    let pure_duhamel_ms = pure_start.elapsed().as_secs_f64() * 1.0e3;
    let accel_duhamel = duhamel_second_variation_with_gemm(
        &snapshot,
        &evals,
        &evecs,
        &field,
        SPECTRAL_LAMBDA_MAIN,
        &gemm,
    )
    .expect("benchmark accelerated duhamel must succeed");
    let (t_duhamel, duhamel_samples) = benchmark_ms(BENCHMARK_WARMUP, BENCHMARK_SAMPLES, || {
        duhamel_second_variation_with_gemm(
            &snapshot,
            &evals,
            &evecs,
            &field,
            SPECTRAL_LAMBDA_MAIN,
            &gemm,
        )
        .expect("benchmark accelerated duhamel must succeed");
    });
    let duhamel_difference = (accel_duhamel.2 - pure_duhamel.2).abs();
    println!(
        "[E8SIM-12][bench] n={n} t_duhamel_total_ms={t_duhamel:.3} samples_ms=[{}] target_ms=500.0 pure_rust_duhamel_ms={pure_duhamel_ms:.3} term_h2={:+.17e} term_h1={:+.17e} s_second={:+.17e} |s_second_accel - s_second_pure|={duhamel_difference:.3e}",
        format_samples(&duhamel_samples),
        accel_duhamel.0,
        accel_duhamel.1,
        accel_duhamel.2
    );
    assert!(
        t_duhamel <= 500.0,
        "t_duhamel_total = {t_duhamel:.3} ms exceeds the 500 ms gate"
    );
    assert!(
        duhamel_difference < GEMM_OBSERVABLE_TOL,
        "accelerated vs pure Rust s_second difference {duhamel_difference:e} >= {GEMM_OBSERVABLE_TOL:e}"
    );
}

/// B3：Caliper 單點（n_half = 8、正典 D6、r_win = 3.80）<= 15 s。
#[test]
#[ignore = "release-only E8SIM-12 benchmark: canonical D6 caliper single point (n_half=8, Accelerate zheevr+zgemm)"]
fn benchmark_caliper_single_point_full_size() {
    if cfg!(debug_assertions) {
        panic!("benchmark must run in release mode");
    }
    let threads = std::env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset".to_string());
    println!("[E8SIM-12][bench] caliper env VECLIB_MAXIMUM_THREADS={threads}");

    let (snapshot, h0) = canonical_d6_operator();
    let solver = AccelerateZheevrEigensolver::new();
    let gemm = AccelerateComplexGemm::new();
    let run = || {
        cavity_caliper_on_operator_with_gemm(
            &snapshot,
            &h0,
            CAVITY_R_WIN,
            A_TAU_CANONICAL_D6,
            LAMBDA_CANONICAL,
            8,
            &solver,
            &gemm,
        )
        .expect("benchmark caliper must succeed")
    };
    let warm = run();
    let (t_caliper, caliper_samples) = benchmark_ms(0, BENCHMARK_SAMPLES, || {
        let _ = run();
    });
    let result = run();
    println!(
        "[E8SIM-12][bench] caliper n={} n_half=8 t_caliper_ms={t_caliper:.3} samples_ms=[{}] target_ms=15000.0 z_b={:+.17e} z_e={:+.17e} c_EM^2={:.17e} zheevr_fallbacks={}",
        4 * snapshot.vertex_count(),
        format_samples(&caliper_samples),
        result.z_b,
        result.z_e,
        result.c_em_sq,
        solver.fallback_count()
    );
    assert!(
        (result.c_em_sq - warm.c_em_sq).abs() < 1.0e-12,
        "caliper determinism: repeated evaluations must agree"
    );
    assert_eq!(
        solver.fallback_count(),
        0,
        "healthy caliper must not fall back"
    );
    assert!(
        t_caliper <= 15_000.0,
        "caliper single point = {t_caliper:.3} ms exceeds the 15 s gate"
    );

    // 對照：legacy zheevd_（同一 Accelerate GEMM）單次 wall time 與 c_EM²。
    let zheevd = AccelerateHermitianEigensolver::new();
    let zheevd_start = Instant::now();
    let zheevd_result = cavity_caliper_on_operator_with_gemm(
        &snapshot,
        &h0,
        CAVITY_R_WIN,
        A_TAU_CANONICAL_D6,
        LAMBDA_CANONICAL,
        8,
        &zheevd,
        &gemm,
    )
    .expect("zheevd caliper comparison must succeed");
    let zheevd_ms = zheevd_start.elapsed().as_secs_f64() * 1.0e3;
    let ratio_delta = (zheevd_result.c_em_sq - result.c_em_sq).abs();
    println!(
        "[E8SIM-12][bench] caliper zheevd_single_run_ms={zheevd_ms:.3} z_b={:+.17e} z_e={:+.17e} c_EM^2={:.17e} |d_c_EM^2|_vs_zheevr={ratio_delta:.3e} speedup_zheevr_vs_zheevd={:.3}x",
        zheevd_result.z_b,
        zheevd_result.z_e,
        zheevd_result.c_em_sq,
        zheevd_ms / t_caliper
    );
    assert!(
        ratio_delta < 1.0e-12,
        "caliper physics equivalence zheevr vs zheevd: |d c_EM^2| = {ratio_delta:e} >= 1e-12"
    );
}

/// L2/TA 裁決用觀測包（release-only、#[ignore]；不改任何門檻）。
///
/// M1：zheevr$NEWLAPACK 在隨機稠密 Hermitian n=1212（well-separated 譜）的正交性，
///     用來判定正典 H_W 的 1.45e-12 是簡併叢集結構性問題，還是 MRRR 一般失效。
/// M2：正典 D6 H_W（r=7.50、HardStep、4V=1212）的 G5 m_gamma（zheevd／zheevr／
///     zheevd$NEWLAPACK，同一 Accelerate GEMM 路徑），回報 |Δm_gamma|。
/// M3：正典 caliper（n_half=8、r_win=3.80）的 c_EM² 與單點 wall time（三後端）。
#[test]
#[ignore = "release-only measurement pack for L2/TA ruling (no thresholds changed)"]
fn e8sim12_ta_measurement_pack() {
    if cfg!(debug_assertions) {
        panic!("measurement pack must run in release mode");
    }
    let threads = std::env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset".to_string());
    println!("[E8SIM-12][measure] env VECLIB_MAXIMUM_THREADS={threads}");

    let mrrr = AccelerateZheevrEigensolver::new();
    let zheevd = AccelerateHermitianEigensolver::new();
    let newlapack = AccelerateZheevdNewLapackEigensolver::new();
    let pure_rust = PureRustHermitianEigensolver::new();

    // ---- M1：隨機稠密 Hermitian n=1212 正交性 ----
    let n = CANONICAL_4V;
    let random = random_hermitian(n, SEED_BASE ^ 0x1212_1212);
    let (m_evals, m_vecs) = mrrr
        .solve_complex_hermitian(n, &random)
        .expect("M1 zheevr must succeed");
    let (a_evals, a_vecs) = zheevd
        .solve_complex_hermitian(n, &random)
        .expect("M1 zheevd must succeed");
    let (r_evals, _) = pure_rust
        .solve_complex_hermitian(n, &random)
        .expect("M1 pure Rust must succeed");
    let m_orth = hermitian_orthonormality_error(n, &m_vecs);
    let a_orth = hermitian_orthonormality_error(n, &a_vecs);
    let m_residual = max_hermitian_residual(n, &random, &m_evals, &m_vecs);
    let a_residual = max_hermitian_residual(n, &random, &a_evals, &a_vecs);
    let m_delta = max_abs_eigenvalue_delta(&m_evals, &r_evals);
    let a_delta = max_abs_eigenvalue_delta(&a_evals, &r_evals);
    println!(
        "[E8SIM-12][measure][M1] random_dense_hermitian n={n} zheevr_orth={m_orth:.6e} zheevd_orth={a_orth:.6e} zheevr_residual={m_residual:.6e} zheevd_residual={a_residual:.6e} zheevr_max|dlambda|={m_delta:.6e} zheevd_max|dlambda|={a_delta:.6e} gate_orth=1.0e-12"
    );

    // ---- M2：正典 H_W G5 m_gamma（同一 Accelerate GEMM） ----
    let (snapshot, h) = canonical_d6_operator();
    let n = 4 * snapshot.vertex_count();
    let field = pure_gauge_phases(&snapshot, E8SIM12_G5_SEED);
    let gemm = AccelerateComplexGemm::new();
    let g5 = |solver: &dyn HermitianEigensolver| -> (f64, f64, f64, f64, f64) {
        let start = Instant::now();
        let (evals, evecs) = solver
            .solve_complex_hermitian(n, &h)
            .expect("M2 eigensolve must succeed");
        let (term_h2, term_h1, s_second) = duhamel_second_variation_with_gemm(
            &snapshot,
            &evals,
            &evecs,
            &field,
            SPECTRAL_LAMBDA_MAIN,
            &gemm,
        )
        .expect("M2 duhamel must succeed");
        let m_gamma = m_gamma_from_duhamel(term_h2, term_h1);
        (
            m_gamma,
            s_second,
            term_h2,
            term_h1,
            start.elapsed().as_secs_f64() * 1.0e3,
        )
    };
    let g5_zheevd = g5(&zheevd);
    let g5_mrrr = g5(&mrrr);
    let g5_newlapack = g5(&newlapack);
    println!(
        "[E8SIM-12][measure][M2] canonical_H_W n={n} m_gamma_zheevd={:.17e} m_gamma_zheevr={:.17e} m_gamma_newlapack={:.17e} |d_m_gamma|_zheevd_vs_zheevr={:.3e} |d_m_gamma|_zheevd_vs_newlapack={:.3e} s_second_zheevd={:+.17e} s_second_zheevr={:+.17e} s_second_newlapack={:+.17e} wall_ms=[{:.3}, {:.3}, {:.3}]",
        g5_zheevd.0,
        g5_mrrr.0,
        g5_newlapack.0,
        (g5_zheevd.0 - g5_mrrr.0).abs(),
        (g5_zheevd.0 - g5_newlapack.0).abs(),
        g5_zheevd.1,
        g5_mrrr.1,
        g5_newlapack.1,
        g5_zheevd.4,
        g5_mrrr.4,
        g5_newlapack.4
    );

    // ---- M3：正典 caliper c_EM² 與單點 wall time（三後端） ----
    let caliper = |solver: &dyn HermitianEigensolver| -> (f64, f64, f64, f64) {
        let start = Instant::now();
        let result = cavity_caliper_on_operator_with_gemm(
            &snapshot,
            &h,
            CAVITY_R_WIN,
            A_TAU_CANONICAL_D6,
            LAMBDA_CANONICAL,
            8,
            solver,
            &gemm,
        )
        .expect("M3 caliper must succeed");
        (
            result.z_b,
            result.z_e,
            result.c_em_sq,
            start.elapsed().as_secs_f64() * 1.0e3,
        )
    };
    let caliper_zheevd = caliper(&zheevd);
    let caliper_mrrr = caliper(&mrrr);
    let caliper_newlapack = caliper(&newlapack);
    println!(
        "[E8SIM-12][measure][M3] canonical_caliper n={n} n_half=8 c_EM^2_zheevd={:.17e} c_EM^2_zheevr={:.17e} c_EM^2_newlapack={:.17e} |d_c_EM^2|_zheevd_vs_zheevr={:.3e} |d_c_EM^2|_zheevd_vs_newlapack={:.3e} wall_ms_zheevd={:.3} wall_ms_zheevr={:.3} wall_ms_newlapack={:.3} speedup_zheevr_vs_zheevd={:.3}x speedup_newlapack_vs_zheevd={:.3}x z_b_zheevd={:+.17e} z_b_zheevr={:+.17e} z_b_newlapack={:+.17e}",
        caliper_zheevd.2,
        caliper_mrrr.2,
        caliper_newlapack.2,
        (caliper_zheevd.2 - caliper_mrrr.2).abs(),
        (caliper_zheevd.2 - caliper_newlapack.2).abs(),
        caliper_zheevd.3,
        caliper_mrrr.3,
        caliper_newlapack.3,
        caliper_zheevd.3 / caliper_mrrr.3,
        caliper_zheevd.3 / caliper_newlapack.3,
        caliper_zheevd.0,
        caliper_mrrr.0,
        caliper_newlapack.0
    );
}

/// B3：zheevr$NEWLAPACK / zheevd$NEWLAPACK / legacy zheevd_
/// （n = 1212 正典 H_W、n = 2030 隨機稠密厄米）。
#[test]
#[ignore = "release-only E8SIM-12 benchmark: zheevr vs zheevd vs zheevd$NEWLAPACK (n=1212, n=2030)"]
fn benchmark_mrrr_vs_zheevd_full_size() {
    if cfg!(debug_assertions) {
        panic!("benchmark must run in release mode");
    }
    let threads = std::env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset".to_string());
    println!("[E8SIM-12][bench] eigensolvers env VECLIB_MAXIMUM_THREADS={threads}");

    let mrrr = AccelerateZheevrEigensolver::new();
    let zheevd = AccelerateHermitianEigensolver::new();
    let newlapack = AccelerateZheevdNewLapackEigensolver::new();

    // ---- n = 1212：正典 D6 H_W ----
    let (_, h) = canonical_d6_operator();
    let n = CANONICAL_4V;
    let (mrrr_evals, _) = mrrr
        .solve_complex_hermitian(n, &h)
        .expect("benchmark zheevr must succeed");
    let (zheevd_evals, _) = zheevd
        .solve_complex_hermitian(n, &h)
        .expect("benchmark zheevd must succeed");
    let (newlapack_evals, _) = newlapack
        .solve_complex_hermitian(n, &h)
        .expect("benchmark zheevd$NEWLAPACK must succeed");
    let delta_mrrr_1212 = max_abs_eigenvalue_delta(&mrrr_evals, &zheevd_evals);
    let delta_new_1212 = max_abs_eigenvalue_delta(&newlapack_evals, &zheevd_evals);
    let (t_mrrr_1212, mrrr_samples_1212) =
        benchmark_ms(BENCHMARK_WARMUP, BENCHMARK_SAMPLES, || {
            let _ = mrrr
                .solve_complex_hermitian(n, &h)
                .expect("benchmark zheevr must succeed");
        });
    let (t_zheevd_1212, zheevd_samples_1212) =
        benchmark_ms(BENCHMARK_WARMUP, BENCHMARK_SAMPLES, || {
            let _ = zheevd
                .solve_complex_hermitian(n, &h)
                .expect("benchmark zheevd must succeed");
        });
    let (t_new_1212, newlapack_samples_1212) =
        benchmark_ms(BENCHMARK_WARMUP, BENCHMARK_SAMPLES, || {
            let _ = newlapack
                .solve_complex_hermitian(n, &h)
                .expect("benchmark zheevd$NEWLAPACK must succeed");
        });
    println!(
        "[E8SIM-12][bench] n={n} t_zheevr_ms={t_mrrr_1212:.3} t_zheevd_ms={t_zheevd_1212:.3} t_zheevd_newlapack_ms={t_new_1212:.3} speedup_mrrr={:.3}x speedup_newlapack={:.3}x max|dlambda|_mrrr={delta_mrrr_1212:.6e} max|dlambda|_newlapack={delta_new_1212:.6e} mrrr_samples_ms=[{}] zheevd_samples_ms=[{}] newlapack_samples_ms=[{}]",
        t_zheevd_1212 / t_mrrr_1212,
        t_zheevd_1212 / t_new_1212,
        format_samples(&mrrr_samples_1212),
        format_samples(&zheevd_samples_1212),
        format_samples(&newlapack_samples_1212)
    );
    assert!(
        delta_mrrr_1212 < 1.0e-12,
        "zheevr vs zheevd spectra diverge at n={n}: {delta_mrrr_1212:e}"
    );
    assert!(
        delta_new_1212 < 1.0e-12,
        "zheevd$NEWLAPACK vs zheevd spectra diverge at n={n}: {delta_new_1212:e}"
    );

    // ---- n = 2030：隨機稠密厄米 ----
    let large = random_hermitian(MRRR_LARGE_N, SEED_BASE ^ 0x2030);
    let (mrrr_large_evals, _) = mrrr
        .solve_complex_hermitian(MRRR_LARGE_N, &large)
        .expect("benchmark zheevr n=2030 must succeed");
    let (zheevd_large_evals, _) = zheevd
        .solve_complex_hermitian(MRRR_LARGE_N, &large)
        .expect("benchmark zheevd n=2030 must succeed");
    let (newlapack_large_evals, _) = newlapack
        .solve_complex_hermitian(MRRR_LARGE_N, &large)
        .expect("benchmark zheevd$NEWLAPACK n=2030 must succeed");
    let delta_mrrr_2030 = max_abs_eigenvalue_delta(&mrrr_large_evals, &zheevd_large_evals);
    let delta_new_2030 = max_abs_eigenvalue_delta(&newlapack_large_evals, &zheevd_large_evals);
    let (t_mrrr_2030, mrrr_samples_2030) =
        benchmark_ms(BENCHMARK_WARMUP, BENCHMARK_SAMPLES, || {
            let _ = mrrr
                .solve_complex_hermitian(MRRR_LARGE_N, &large)
                .expect("benchmark zheevr n=2030 must succeed");
        });
    let (t_zheevd_2030, zheevd_samples_2030) =
        benchmark_ms(BENCHMARK_WARMUP, BENCHMARK_SAMPLES, || {
            let _ = zheevd
                .solve_complex_hermitian(MRRR_LARGE_N, &large)
                .expect("benchmark zheevd n=2030 must succeed");
        });
    let (t_new_2030, newlapack_samples_2030) =
        benchmark_ms(BENCHMARK_WARMUP, BENCHMARK_SAMPLES, || {
            let _ = newlapack
                .solve_complex_hermitian(MRRR_LARGE_N, &large)
                .expect("benchmark zheevd$NEWLAPACK n=2030 must succeed");
        });
    println!(
        "[E8SIM-12][bench] n={MRRR_LARGE_N} t_zheevr_ms={t_mrrr_2030:.3} t_zheevd_ms={t_zheevd_2030:.3} t_zheevd_newlapack_ms={t_new_2030:.3} speedup_mrrr={:.3}x speedup_newlapack={:.3}x max|dlambda|_mrrr={delta_mrrr_2030:.6e} max|dlambda|_newlapack={delta_new_2030:.6e} mrrr_samples_ms=[{}] zheevd_samples_ms=[{}] newlapack_samples_ms=[{}]",
        t_zheevd_2030 / t_mrrr_2030,
        t_zheevd_2030 / t_new_2030,
        format_samples(&mrrr_samples_2030),
        format_samples(&zheevd_samples_2030),
        format_samples(&newlapack_samples_2030)
    );
    assert!(
        delta_mrrr_2030 < 1.0e-12,
        "zheevr vs zheevd spectra diverge at n={MRRR_LARGE_N}: {delta_mrrr_2030:e}"
    );
    assert!(
        delta_new_2030 < 1.0e-12,
        "zheevd$NEWLAPACK vs zheevd spectra diverge at n={MRRR_LARGE_N}: {delta_new_2030:e}"
    );
    assert_eq!(mrrr.fallback_count(), 0, "healthy MRRR must not fall back");
    assert!(
        t_zheevd_1212 / t_mrrr_1212 > 1.5,
        "n=1212 MRRR speedup {:.3}x is too small",
        t_zheevd_1212 / t_mrrr_1212
    );
    assert!(
        t_zheevd_2030 / t_mrrr_2030 > 1.5,
        "n=2030 MRRR speedup {:.3}x is too small",
        t_zheevd_2030 / t_mrrr_2030
    );
    assert!(
        t_zheevd_1212 / t_new_1212 > 1.05,
        "n=1212 zheevd$NEWLAPACK speedup {:.3}x is too small",
        t_zheevd_1212 / t_new_1212
    );
    assert!(
        t_zheevd_2030 / t_new_2030 > 1.05,
        "n=2030 zheevd$NEWLAPACK speedup {:.3}x is too small",
        t_zheevd_2030 / t_new_2030
    );
}

// ---------------------------------------------------------------------------
// E8SIM-12B S3：zgesdd$NEWLAPACK 對 Zone A PureRustComplexSvd 的差分審計
// ---------------------------------------------------------------------------

#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
fn svd_reconstruction_rel_error(
    svd: &sim_core::traits::ComplexSvd,
    a: &[[f64; 2]],
    n: usize,
) -> f64 {
    // A(i,j) = sum_k U(i,k) s_k V^H(k,j)；u/vt 皆欄優先。
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for j in 0..n {
        for i in 0..n {
            let mut acc = [0.0_f64, 0.0_f64];
            for k in 0..n {
                let u = svd.u[i + k * n];
                let vt = svd.vt[k + j * n];
                let s = svd.singular_values[k];
                // (u * s) * vt
                let us = [u[0] * s, u[1] * s];
                acc[0] += us[0] * vt[0] - us[1] * vt[1];
                acc[1] += us[0] * vt[1] + us[1] * vt[0];
            }
            let target = a[i + j * n];
            num += (acc[0] - target[0]).powi(2) + (acc[1] - target[1]).powi(2);
            den += target[0] * target[0] + target[1] * target[1];
        }
    }
    (num / den.max(1e-300)).sqrt()
}

#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
fn svd_orthonormality_error(v: &[[f64; 2]], n: usize) -> f64 {
    // ||V^H V - I||_F（v 欄優先）
    let mut acc = 0.0_f64;
    for l in 0..n {
        for k in 0..n {
            let mut s = [0.0_f64, 0.0_f64];
            for i in 0..n {
                let a = v[i + k * n];
                let b = v[i + l * n];
                s[0] += a[0] * b[0] + a[1] * b[1];
                s[1] += a[0] * b[1] - a[1] * b[0];
            }
            let ident = if k == l { 1.0 } else { 0.0 };
            acc += (s[0] - ident).powi(2) + s[1].powi(2);
        }
    }
    acc.sqrt()
}

#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
#[test]
fn e8sim12b_accelerate_zgesdd_matches_pure_rust_reference() {
    use sim_core::traits::ComplexSvdEngine;
    use sim_fields::PureRustComplexSvd;
    use sim_search::accel::AccelerateComplexSvd;

    let reference = PureRustComplexSvd::new();
    let accel = AccelerateComplexSvd::new();
    for &n in &[24usize, 64usize] {
        let mut rng = SplitMix64::new(0xE85_12B5_3D0D_0001 ^ n as u64);
        let mut a = vec![[0.0_f64, 0.0]; n * n];
        for slot in a.iter_mut() {
            *slot = [rng.next_f64() - 0.5, rng.next_f64() - 0.5];
        }
        let r = reference.zgesvd(n, n, &a, n).expect("pure rust svd");
        let x = accel.zgesvd(n, n, &a, n).expect("accelerate svd");
        assert_eq!(r.singular_values.len(), n);
        assert_eq!(x.singular_values.len(), n);
        // 兩者都是 FP64；PureRust 走 A^H A（平方條件數），故以 sigma_max 為尺度比較。
        let sigma_max = r.singular_values.iter().copied().fold(0.0_f64, f64::max);
        for k in 0..n {
            let delta = (r.singular_values[k] - x.singular_values[k]).abs();
            let scaled = delta / sigma_max.max(1.0e-300);
            assert!(scaled < 1.0e-13, "n={n} sigma[{k}] scaled_delta={scaled:e}");
        }
        let rebuild = svd_reconstruction_rel_error(&x, &a, n);
        assert!(rebuild < 1.0e-12, "n={n} reconstruction rel={rebuild:e}");
        let ortho_u = svd_orthonormality_error(&x.u, n);
        let ortho_v = svd_orthonormality_error(&x.vt, n);
        assert!(ortho_u < 1.0e-12, "n={n} U orth={ortho_u:e}");
        assert!(ortho_v < 1.0e-12, "n={n} VT orth={ortho_v:e}");
    }
}

#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
#[test]
fn e8sim12b_pure_rust_svd_reconstruction_and_degenerate_audit() {
    use sim_core::traits::ComplexSvdEngine;
    use sim_fields::PureRustComplexSvd;
    let svd = PureRustComplexSvd::new();
    for &n in &[16usize, 48usize] {
        let mut rng = SplitMix64::new(0xE85_12B5_DEC0_0001 ^ n as u64);
        let mut a = vec![[0.0_f64, 0.0]; n * n];
        for slot in a.iter_mut() {
            *slot = [rng.next_f64() - 0.5, rng.next_f64() - 0.5];
        }
        let r = svd.zgesvd(n, n, &a, n).expect("pure rust svd");
        let rebuild = svd_reconstruction_rel_error(&r, &a, n);
        assert!(
            rebuild < 1.0e-12,
            "n={n} PureRust reconstruction {rebuild:e}"
        );
        let ortho = svd_orthonormality_error(&r.vt, n);
        assert!(ortho < 1.0e-12, "n={n} PureRust VT orth {ortho:e}");
    }
    // 簡併 A ⊗ I2：奇異值成對重複，重建仍需 <1e-12。
    let n = 24usize;
    let mut rng = SplitMix64::new(0xE85_12B5_DEC0_0002);
    let mut q = vec![[0.0_f64, 0.0]; n * n];
    for i in 0..n {
        for j in 0..n {
            q[i + j * n] = [rng.next_f64() - 0.5, rng.next_f64() - 0.5];
        }
    }
    let mut a = vec![[0.0_f64, 0.0]; n * n];
    for i in 0..n {
        let sigma = if i < n / 2 {
            0.5 + (i as f64)
        } else {
            0.5 + ((i - n / 2) as f64)
        };
        for j in 0..n {
            a[i + j * n] = [q[i + j * n][0] * sigma, q[i + j * n][1] * sigma];
        }
    }
    let r = svd.zgesvd(n, n, &a, n).expect("degenerate svd");
    let rebuild = svd_reconstruction_rel_error(&r, &a, n);
    assert!(rebuild < 1.0e-12, "degenerate reconstruction {rebuild:e}");
}
