#![cfg(feature = "accel-openblas")]
//! OpenBLAS vs PureRust 差分審計（Linux 一等公民）。
//!
//! 覆蓋四個 operator trait：
//! - Hermitian eigensolver（含 JOBZ=N eigenvalues-only 與全譜）；
//! - real symmetric eigensolver；
//! - complex GEMM（ConjTranspose + None）；
//! - complex SVD（singular values 與重建殘差）。
//!
//! 門檻依 Phase L2 規格採 < 1e-12；實際最大差值直接印在 stdout 供報告引用。

use sim_core::traits::{
    ComplexGemmEngine, ComplexSvd, ComplexSvdEngine, GemmTranspose, HermitianEigensolver,
    SymmetricEigensolver,
};
use sim_fields::chiral::PureRustComplexSvd;
use sim_fields::gemm::PureRustComplexGemm;
use sim_fields::PureRustHermitianEigensolver;
use sim_geom::PureRustSymmetricEigensolver;
use sim_search::accel::audit::{
    hermitian_orthonormality_error, max_abs_eigenvalue_delta, max_hermitian_residual,
    max_symmetric_residual, relative_frobenius_error, symmetric_orthonormality_error,
};
use sim_search::accel::{
    OpenBlasComplexGemm, OpenBlasComplexSvd, OpenBlasHermitianEigensolver,
    OpenBlasSymmetricEigensolver,
};
use sim_search::pipeline::{C1EigenBackend, Stage2APrecision};

const TOL: f64 = 1.0e-12;

fn next_unit(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*state >> 11) as f64) / ((1_u64 << 53) as f64) - 0.5
}

fn hermitian_matrix(n: usize, seed: u64) -> Vec<[f64; 2]> {
    let mut state = seed;
    let mut matrix = vec![[0.0_f64; 2]; n * n];
    for row in 0..n {
        for col in 0..=row {
            let re = next_unit(&mut state);
            let im = if row == col {
                0.0
            } else {
                next_unit(&mut state)
            };
            if row == col {
                matrix[row * n + col] = [re + 2.0, 0.0];
            } else {
                matrix[row * n + col] = [re, im];
                matrix[col * n + row] = [re, -im];
            }
        }
    }
    matrix
}

fn symmetric_matrix(n: usize, seed: u64) -> Vec<f64> {
    let mut state = seed;
    let mut matrix = vec![0.0_f64; n * n];
    for row in 0..n {
        for col in 0..=row {
            let value = next_unit(&mut state);
            matrix[row * n + col] = value;
            matrix[col * n + row] = value;
        }
    }
    for row in 0..n {
        matrix[row * n + row] += 2.0;
    }
    matrix
}

fn complex_column_matrix(rows: usize, cols: usize, ld: usize, seed: u64) -> Vec<[f64; 2]> {
    assert!(ld >= rows);
    let mut state = seed;
    let mut matrix = vec![[0.0_f64; 2]; ld * cols];
    for row in 0..rows {
        for col in 0..cols {
            matrix[row + col * ld] = [next_unit(&mut state), next_unit(&mut state)];
        }
    }
    matrix
}

fn svd_reconstruction_relative_error(n: usize, matrix: &[[f64; 2]], svd: &ComplexSvd) -> f64 {
    let mut residual = 0.0_f64;
    let mut norm = 0.0_f64;
    for row in 0..n {
        for col in 0..n {
            let mut reconstructed = [0.0_f64; 2];
            for k in 0..n {
                let u = svd.u[row + k * n];
                let vt = svd.vt[k + col * n];
                let s = svd.singular_values[k];
                reconstructed[0] += s * (u[0] * vt[0] - u[1] * vt[1]);
                reconstructed[1] += s * (u[0] * vt[1] + u[1] * vt[0]);
            }
            let a = matrix[row + col * n];
            let re = reconstructed[0] - a[0];
            let im = reconstructed[1] - a[1];
            residual += re * re + im * im;
            norm += a[0] * a[0] + a[1] * a[1];
        }
    }
    residual.sqrt() / norm.sqrt().max(1e-30)
}

#[test]
fn openblas_hermitian_matches_pure_rust() {
    let n = 24;
    let matrix = hermitian_matrix(n, 0x0E80_B1A5);
    let open = OpenBlasHermitianEigensolver::new();
    let pure = PureRustHermitianEigensolver::new();
    let (evals_open, evecs_open) = open
        .solve_complex_hermitian(n, &matrix)
        .expect("OpenBLAS Hermitian");
    let (evals_pure, _) = pure
        .solve_complex_hermitian(n, &matrix)
        .expect("PureRust Hermitian");
    let evals_only = open
        .solve_complex_hermitian_eigenvalues(n, &matrix)
        .expect("OpenBLAS eigenvalues-only");
    let delta = max_abs_eigenvalue_delta(&evals_open, &evals_pure);
    let only_delta = max_abs_eigenvalue_delta(&evals_open, &evals_only);
    let residual = max_hermitian_residual(n, &matrix, &evals_open, &evecs_open);
    let ortho = hermitian_orthonormality_error(n, &evecs_open);
    println!("openblas hermitian: n={n} eig_delta={delta:.3e} only_delta={only_delta:.3e} residual={residual:.3e} ortho={ortho:.3e}");
    assert!(delta < TOL);
    assert!(only_delta < TOL);
    assert!(residual < TOL);
    assert!(ortho < TOL);
}

#[test]
fn openblas_symmetric_matches_pure_rust() {
    let n = 24;
    let matrix = symmetric_matrix(n, 0x0E80_5172);
    let open = OpenBlasSymmetricEigensolver::new();
    let pure = PureRustSymmetricEigensolver::new();
    let (evals_open, evecs_open) = open
        .solve_real_symmetric(n, &matrix)
        .expect("OpenBLAS symmetric");
    let (evals_pure, _) = pure
        .solve_real_symmetric(n, &matrix)
        .expect("PureRust symmetric");
    let delta = max_abs_eigenvalue_delta(&evals_open, &evals_pure);
    let residual = max_symmetric_residual(n, &matrix, &evals_open, &evecs_open);
    let ortho = symmetric_orthonormality_error(n, &evecs_open);
    println!(
        "openblas symmetric: n={n} eig_delta={delta:.3e} residual={residual:.3e} ortho={ortho:.3e}"
    );
    assert!(delta < TOL);
    assert!(residual < TOL);
    assert!(ortho < TOL);
}

#[test]
fn openblas_gemm_matches_pure_rust() {
    let m = 20;
    let n = 18;
    let k = 22;
    let a = complex_column_matrix(k, m, k, 0xA1);
    let b = complex_column_matrix(k, n, k, 0xB2);
    let initial = complex_column_matrix(m, n, m, 0xC3);
    let mut pure = initial.clone();
    let mut open = initial;
    let alpha = [0.7, -0.2];
    let beta = [0.3, 0.1];
    PureRustComplexGemm
        .zgemm(
            GemmTranspose::ConjTranspose,
            GemmTranspose::None,
            m,
            n,
            k,
            alpha,
            &a,
            k,
            &b,
            k,
            beta,
            &mut pure,
            m,
        )
        .expect("PureRust GEMM");
    OpenBlasComplexGemm::new()
        .zgemm(
            GemmTranspose::ConjTranspose,
            GemmTranspose::None,
            m,
            n,
            k,
            alpha,
            &a,
            k,
            &b,
            k,
            beta,
            &mut open,
            m,
        )
        .expect("OpenBLAS GEMM");
    let error = relative_frobenius_error(&open, &pure);
    println!("openblas gemm: m={m} n={n} k={k} rel_frobenius={error:.3e}");
    assert!(error < TOL);
}

#[test]
fn openblas_svd_matches_pure_rust() {
    let n = 20;
    let matrix = complex_column_matrix(n, n, n, 0xD4);
    let open = OpenBlasComplexSvd::new()
        .zgesvd(n, n, &matrix, n)
        .expect("OpenBLAS SVD");
    let pure = PureRustComplexSvd
        .zgesvd(n, n, &matrix, n)
        .expect("PureRust SVD");
    let delta = max_abs_eigenvalue_delta(&open.singular_values, &pure.singular_values);
    let residual = svd_reconstruction_relative_error(n, &matrix, &open);
    println!("openblas svd: n={n} singular_delta={delta:.3e} reconstruct_rel={residual:.3e}");
    assert!(delta < TOL);
    assert!(residual < TOL);
}

#[test]
fn openblas_feature_selects_expected_default_backend() {
    let backend = C1EigenBackend::select();
    assert!(backend.is_accelerated());
    assert!(backend.descriptor().name.contains("openblas"));
    assert_eq!(backend.default_stage2a_precision(), Stage2APrecision::Fp64);
}
