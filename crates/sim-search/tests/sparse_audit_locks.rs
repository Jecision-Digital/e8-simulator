//! Zone A sparse engine v0.5.1: four mandatory differential audit locks.
//!
//! Locks:
//! 1. CSR elementwise assembly + blocked SpMM == per-column SpMV + Bessel identity.
//! 2. Lanczos (real k=15 block=6, complex k=6 block=6) vs dense eigensolvers,
//!    max |Delta E| < 1e-12.
//! 3. Chebyshev real/complex dt = 1 vs dense exp(-i H t):
//!    L2 < 1e-12, norm drift < 1e-13, time reversal < 1e-12.
//! 4. PCG on the DEC Dirichlet Laplacian vs dense Cholesky inverse, rel < 1e-12.
//!
//! Geometry: canonical C-3 D6 at r_cut = 7.5 with the HO4 scalar potential.
//! M-1: monopole_hamiltonian(dec, [0.17, 0.29, 0.94], 5.0).

use std::sync::OnceLock;

use sim_core::traits::{HermitianEigensolver, SymmetricEigensolver};
use sim_fields::sparse::{
    bessel_j_all, lanczos_lowest_complex, lanczos_lowest_real, pcg_solve_real,
    ChebyshevPlanComplex, ChebyshevPlanReal, ChebyshevWorkspace, CsrComplex, CsrReal,
};
use sim_fields::PureRustHermitianEigensolver;
use sim_geom::lattice::DecComplex;
use sim_geom::PureRustSymmetricEigensolver;
use sim_search::suites::common::{d6_geometry, hamiltonian, vnorm, Potential};

const D6_R_CUT: f64 = 7.5;
const MONOPOLE_NORTH: [f64; 3] = [0.17, 0.29, 0.94];
const MONOPOLE_N_D: f64 = 5.0;

type RealEig = (Vec<f64>, Vec<f64>);
type ComplexEig = (Vec<f64>, Vec<[f64; 2]>);
type ComplexDense = (Vec<[f64; 2]>, usize);

fn cached_dec() -> &'static DecComplex {
    static CELL: OnceLock<DecComplex> = OnceLock::new();
    CELL.get_or_init(|| d6_geometry(D6_R_CUT, [0.0; 3]))
}

fn ho4_potential() -> Vec<f64> {
    cached_dec()
        .pos
        .iter()
        .map(|p| Potential::Ho4.value(vnorm(*p)))
        .collect()
}

fn cached_scalar_csr() -> &'static CsrReal {
    static CELL: OnceLock<CsrReal> = OnceLock::new();
    CELL.get_or_init(|| {
        let dec = cached_dec();
        let potential = ho4_potential();
        CsrReal::from_dec_scalar(
            &dec.vol,
            &dec.diag_sum,
            &dec.edges,
            &dec.star1,
            &potential,
            None,
        )
        .expect("scalar DEC Hamiltonian CSR")
    })
}

fn cached_real_dense() -> &'static Vec<f64> {
    static CELL: OnceLock<Vec<f64>> = OnceLock::new();
    CELL.get_or_init(|| hamiltonian(cached_dec(), Potential::Ho4, None))
}

fn cached_real_eig() -> &'static RealEig {
    static CELL: OnceLock<RealEig> = OnceLock::new();
    CELL.get_or_init(|| {
        let n = cached_dec().vol.len();
        PureRustSymmetricEigensolver::new()
            .solve_real_symmetric(n, cached_real_dense())
            .expect("dense real eigendecomposition")
    })
}

fn cached_complex_dense() -> &'static ComplexDense {
    static CELL: OnceLock<ComplexDense> = OnceLock::new();
    CELL.get_or_init(|| {
        sim_search::cm1_monopole::monopole_hamiltonian(cached_dec(), MONOPOLE_NORTH, MONOPOLE_N_D)
    })
}

fn cached_complex_eig() -> &'static ComplexEig {
    static CELL: OnceLock<ComplexEig> = OnceLock::new();
    CELL.get_or_init(|| {
        let (h, n) = cached_complex_dense();
        PureRustHermitianEigensolver::new()
            .solve_complex_hermitian(*n, h)
            .expect("dense complex eigendecomposition")
    })
}

fn cached_monopole_csr() -> &'static CsrComplex {
    static CELL: OnceLock<CsrComplex> = OnceLock::new();
    CELL.get_or_init(|| {
        let (h, n) = cached_complex_dense();
        CsrComplex::from_dense(*n, h).expect("monopole complex CSR")
    })
}

fn l2_real_diff(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y) * (x - y))
        .sum::<f64>()
        .sqrt()
}

fn l2_complex_diff(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| {
            let dr = x[0] - y[0];
            let di = x[1] - y[1];
            dr * dr + di * di
        })
        .sum::<f64>()
        .sqrt()
}

fn l2_norm_real(values: &[f64]) -> f64 {
    values.iter().map(|v| v * v).sum::<f64>().sqrt()
}

fn norm_real_imag(re: &[f64], im: &[f64]) -> f64 {
    re.iter()
        .zip(im.iter())
        .map(|(r, i)| r * r + i * i)
        .sum::<f64>()
        .sqrt()
}

fn norm_complex(x: &[[f64; 2]]) -> f64 {
    x.iter()
        .map(|z| z[0] * z[0] + z[1] * z[1])
        .sum::<f64>()
        .sqrt()
}

fn unit_real_state(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut re = Vec::with_capacity(n);
    let mut im = Vec::with_capacity(n);
    for i in 0..n {
        re.push(((i * 37) % 101) as f64 / 101.0 - 0.5);
        im.push(((i * 53) % 97) as f64 / 97.0 - 0.5);
    }
    let norm = norm_real_imag(&re, &im);
    for value in &mut re {
        *value /= norm;
    }
    for value in &mut im {
        *value /= norm;
    }
    (re, im)
}

fn unit_complex_state(n: usize) -> Vec<[f64; 2]> {
    let mut state = Vec::with_capacity(n);
    for i in 0..n {
        state.push([
            ((i * 41) % 89) as f64 / 89.0 - 0.5,
            ((i * 67) % 83) as f64 / 83.0 - 0.5,
        ]);
    }
    let norm = norm_complex(&state);
    for value in &mut state {
        value[0] /= norm;
        value[1] /= norm;
    }
    state
}

fn dense_expm_real(dt: f64, re: &[f64], im: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let (evals, vecs) = cached_real_eig();
    let n = evals.len();
    let mut out_re = vec![0.0; n];
    let mut out_im = vec![0.0; n];
    for k in 0..n {
        let mut ar = 0.0;
        let mut ai = 0.0;
        for row in 0..n {
            let v = vecs[k * n + row];
            ar += v * re[row];
            ai += v * im[row];
        }
        let (s, c) = (dt * evals[k]).sin_cos();
        let rr = c * ar + s * ai;
        let ri = c * ai - s * ar;
        for row in 0..n {
            let v = vecs[k * n + row];
            out_re[row] += v * rr;
            out_im[row] += v * ri;
        }
    }
    (out_re, out_im)
}

fn dense_expm_complex(dt: f64, x: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let (evals, vecs) = cached_complex_eig();
    let n = evals.len();
    let mut out = vec![[0.0, 0.0]; n];
    for k in 0..n {
        let mut ar = 0.0;
        let mut ai = 0.0;
        for row in 0..n {
            let v = vecs[k * n + row];
            let z = x[row];
            ar += v[0] * z[0] + v[1] * z[1];
            ai += v[0] * z[1] - v[1] * z[0];
        }
        let (s, c) = (dt * evals[k]).sin_cos();
        let rr = c * ar + s * ai;
        let ri = c * ai - s * ar;
        for row in 0..n {
            let v = vecs[k * n + row];
            out[row][0] += v[0] * rr - v[1] * ri;
            out[row][1] += v[0] * ri + v[1] * rr;
        }
    }
    out
}

/// Dense Cholesky solve for a symmetric positive-definite row-major matrix.
fn cholesky_solve(dense: &[f64], b: &[f64], n: usize) -> Vec<f64> {
    let mut l = vec![0.0f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = dense[i * n + j];
            for k in 0..j {
                sum -= l[i * n + k] * l[j * n + k];
            }
            if i == j {
                assert!(sum > 0.0, "matrix is not positive definite at pivot {i}");
                l[i * n + j] = sum.sqrt();
            } else {
                l[i * n + j] = sum / l[j * n + j];
            }
        }
    }
    let mut y = vec![0.0f64; n];
    for i in 0..n {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i * n + k] * y[k];
        }
        y[i] = sum / l[i * n + i];
    }
    let mut x = vec![0.0f64; n];
    for i in (0..n).rev() {
        let mut sum = y[i];
        for k in (i + 1)..n {
            sum -= l[k * n + i] * x[k];
        }
        x[i] = sum / l[i * n + i];
    }
    x
}

#[test]
fn lock1_csr_elementwise_spmm_and_bessel() {
    let dec = cached_dec();
    let n = dec.vol.len();
    let dense = cached_real_dense();
    let csr = cached_scalar_csr();
    assert_eq!(csr.nrows(), n);
    assert_eq!(csr.nnz(), n + 2 * dec.edges.len());
    let materialized = csr.to_dense(n);
    assert_eq!(materialized.len(), n * n);
    for (index, (got, want)) in materialized.iter().zip(dense.iter()).enumerate() {
        assert!(
            (got - want).abs() < 1.0e-14,
            "CSR element {index}: {got} vs {want}"
        );
    }
    // Blocked SpMM must equal per-column SpMV for the same interleaved buffer.
    let block = 6usize;
    let mut x = vec![0.0f64; n * block];
    for row in 0..n {
        for col in 0..block {
            x[row * block + col] = ((row * 13 + col * 7) % 103) as f64 / 103.0 - 0.5;
        }
    }
    let mut y_block = vec![0.0f64; n * block];
    csr.spmm_block(block, &x, &mut y_block).expect("block SpMM");
    let mut y_columns = vec![0.0f64; n * block];
    let mut column_in = vec![0.0f64; n];
    let mut column_out = vec![0.0f64; n];
    for col in 0..block {
        for row in 0..n {
            column_in[row] = x[row * block + col];
        }
        csr.spmv(&column_in, &mut column_out).expect("column SpMV");
        for row in 0..n {
            y_columns[row * block + col] = column_out[row];
        }
    }
    for (index, (block_value, column_value)) in y_block.iter().zip(y_columns.iter()).enumerate() {
        assert!(
            (block_value - column_value).abs() < 1.0e-15,
            "SpMM/SpMV mismatch at {index}: {block_value} vs {column_value}"
        );
    }
    // Bessel: Miller-normalized coefficients satisfy J0 + 2(J2 + J4 + ...) = 1.
    for x in [0.5f64, 1.0, 2.5, 5.0, 12.0] {
        let j = bessel_j_all(x, 1.0e-15);
        let mut identity = j[0];
        for value in j.iter().skip(2).step_by(2) {
            identity += 2.0 * value;
        }
        assert!(
            (identity - 1.0).abs() < 1.0e-12,
            "Bessel identity at x={x}: {identity}"
        );
        for (order, value) in j.iter().enumerate().take(6) {
            assert!(value.is_finite(), "non-finite J_{order}({x})");
        }
    }
    let j = bessel_j_all(1.0, 1.0e-15);
    assert!((j[0] - 0.765_197_686_557_966_6).abs() < 1.0e-13);
    assert!((j[1] - 0.440_050_585_744_933_6).abs() < 1.0e-13);
}

#[test]
fn lock2_lanczos_real_and_complex_vs_dense() {
    let real_solver = PureRustSymmetricEigensolver::new();
    let (dense_evals, _) = cached_real_eig();
    let (bound_low, bound_high) = cached_scalar_csr()
        .estimate_spectral_bounds(12)
        .expect("real spectral bounds");
    assert!(
        bound_low <= dense_evals[0] + 1.0e-12,
        "real low bound {bound_low} > {0}",
        dense_evals[0]
    );
    assert!(
        bound_high >= dense_evals[dense_evals.len() - 1] - 1.0e-12,
        "real high bound {bound_high} < {0}",
        dense_evals[dense_evals.len() - 1]
    );
    let (found, _, _, residual) = lanczos_lowest_real(
        cached_scalar_csr(),
        15,
        6,
        96,
        1.0e-14,
        60,
        &real_solver,
        None,
    )
    .expect("real Lanczos");
    assert_eq!(found.len(), 15);
    let mut worst = 0.0f64;
    for (index, (value, reference)) in found.iter().zip(dense_evals.iter()).enumerate() {
        let delta = (value - reference).abs();
        worst = worst.max(delta);
        assert!(
            delta < 1.0e-12,
            "real eval {index}: {value} vs {reference} (delta {delta:e})"
        );
    }
    assert!(
        residual < 1.0e-10,
        "real Lanczos residual {residual:e}, worst delta {worst:e}"
    );

    let complex_solver = PureRustHermitianEigensolver::new();
    let (complex_evals, _) = cached_complex_eig();
    let (bound_low, bound_high) = cached_monopole_csr()
        .estimate_spectral_bounds(12)
        .expect("complex spectral bounds");
    assert!(
        bound_low <= complex_evals[0] + 1.0e-12,
        "complex low bound {bound_low} > {0}",
        complex_evals[0]
    );
    assert!(
        bound_high >= complex_evals[complex_evals.len() - 1] - 1.0e-12,
        "complex high bound {bound_high} < {0}",
        complex_evals[complex_evals.len() - 1]
    );
    let (found, _, _, residual) = lanczos_lowest_complex(
        cached_monopole_csr(),
        6,
        6,
        72,
        1.0e-14,
        60,
        &complex_solver,
        None,
    )
    .expect("complex Lanczos");
    assert_eq!(found.len(), 6);
    for (index, (value, reference)) in found.iter().zip(complex_evals.iter()).enumerate() {
        let delta = (value - reference).abs();
        assert!(
            delta < 1.0e-12,
            "complex eval {index}: {value} vs {reference} (delta {delta:e})"
        );
    }
    assert!(residual < 1.0e-10, "complex Lanczos residual {residual:e}");
}

#[test]
fn lock3_chebyshev_real_and_complex_vs_dense() {
    let n = cached_dec().vol.len();
    let dt = 1.0f64;
    let (mut re, mut im) = unit_real_state(n);
    let initial_re = re.clone();
    let initial_im = im.clone();
    let (dense_re, dense_im) = dense_expm_real(dt, &initial_re, &initial_im);
    let mut workspace = ChebyshevWorkspace::new(n);
    let plan = ChebyshevPlanReal::new(cached_scalar_csr(), dt, None).expect("real plan");
    plan.step(&mut re, &mut im, &mut workspace)
        .expect("real step");
    let error_re = l2_real_diff(&re, &dense_re);
    let error_im = l2_real_diff(&im, &dense_im);
    let l2 = (error_re * error_re + error_im * error_im).sqrt();
    assert!(l2 < 1.0e-12, "real Chebyshev L2 error {l2:e}");
    let drift = (norm_real_imag(&re, &im) - norm_real_imag(&initial_re, &initial_im)).abs();
    assert!(drift < 1.0e-13, "real Chebyshev norm drift {drift:e}");
    let reverse = ChebyshevPlanReal::new(cached_scalar_csr(), -dt, None).expect("real reverse");
    reverse
        .step(&mut re, &mut im, &mut workspace)
        .expect("real reverse step");
    let back_re = l2_real_diff(&re, &initial_re);
    let back_im = l2_real_diff(&im, &initial_im);
    let back = (back_re * back_re + back_im * back_im).sqrt();
    assert!(back < 1.0e-12, "real time reversal error {back:e}");

    let (_, cn) = cached_complex_dense();
    let n = *cn;
    let state = unit_complex_state(n);
    let initial = state.clone();
    let expected = dense_expm_complex(dt, &initial);
    let mut state_re: Vec<f64> = state.iter().map(|z| z[0]).collect();
    let mut state_im: Vec<f64> = state.iter().map(|z| z[1]).collect();
    let mut complex_workspace = ChebyshevWorkspace::new(n);
    let complex_plan =
        ChebyshevPlanComplex::new(cached_monopole_csr(), dt, None).expect("complex plan");
    complex_plan
        .step(&mut state_re, &mut state_im, &mut complex_workspace)
        .expect("complex step");
    let mut actual = vec![[0.0, 0.0]; n];
    for i in 0..n {
        actual[i] = [state_re[i], state_im[i]];
    }
    let l2 = l2_complex_diff(&actual, &expected);
    assert!(l2 < 1.0e-12, "complex Chebyshev L2 error {l2:e}");
    let drift = (norm_complex(&actual) - norm_complex(&initial)).abs();
    assert!(drift < 1.0e-13, "complex Chebyshev norm drift {drift:e}");
    let complex_reverse =
        ChebyshevPlanComplex::new(cached_monopole_csr(), -dt, None).expect("complex reverse");
    complex_reverse
        .step(&mut state_re, &mut state_im, &mut complex_workspace)
        .expect("complex reverse step");
    let mut back_state = vec![[0.0, 0.0]; n];
    for i in 0..n {
        back_state[i] = [state_re[i], state_im[i]];
    }
    let back = l2_complex_diff(&back_state, &initial);
    assert!(back < 1.0e-12, "complex time reversal error {back:e}");
}

#[test]
fn lock4_pcg_dec_laplacian_vs_dense_inverse() {
    let dec = cached_dec();
    let n = dec.vol.len();
    let zero_potential = vec![0.0f64; n];
    let laplacian = CsrReal::from_dec_scalar(
        &dec.vol,
        &dec.diag_sum,
        &dec.edges,
        &dec.star1,
        &zero_potential,
        None,
    )
    .expect("DEC Dirichlet Laplacian");
    let dense = laplacian.to_dense(n);
    let mut b = vec![0.0f64; n];
    for (i, value) in b.iter_mut().enumerate() {
        *value = 1.0 + 0.01 * ((i * 13) % 17) as f64;
    }
    let direct = cholesky_solve(&dense, &b, n);
    let mut x = vec![0.0f64; n];
    let (iterations, residual) =
        pcg_solve_real(&laplacian, &b, &mut x, 1.0e-14, 8 * n).expect("PCG");
    assert!(iterations > 0 && iterations <= 8 * n);
    assert!(residual < 1.0e-12, "PCG residual {residual:e}");
    let error = l2_real_diff(&x, &direct) / l2_norm_real(&direct);
    assert!(error < 1.0e-12, "PCG solution relative error {error:e}");
    let mut ax = vec![0.0f64; n];
    laplacian.spmv(&x, &mut ax).expect("spmv");
    let relative_residual = l2_real_diff(&ax, &b) / l2_norm_real(&b);
    assert!(
        relative_residual < 1.0e-12,
        "PCG relative residual {relative_residual:e}"
    );
}
