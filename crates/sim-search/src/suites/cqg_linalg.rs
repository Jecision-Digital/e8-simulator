//! Dense linear-algebra helpers for the QG-1 symplectic entropy engine.

use sim_core::traits::SymmetricEigensolver;

use crate::suites::common::SuiteError;

pub(crate) fn matmul(a: &[f64], b: &[f64], n: usize) -> Vec<f64> {
    let mut c = vec![0.0_f64; n * n];
    for i in 0..n {
        for k in 0..n {
            let aik = a[i * n + k];
            if aik == 0.0 {
                continue;
            }
            let row_b = &b[k * n..(k + 1) * n];
            let row_c = &mut c[i * n..(i + 1) * n];
            for j in 0..n {
                row_c[j] += aik * row_b[j];
            }
        }
    }
    c
}

pub(crate) fn matmul_nt(a: &[f64], b: &[f64], n: usize) -> Vec<f64> {
    let mut c = vec![0.0_f64; n * n];
    for i in 0..n {
        let row_a = &a[i * n..(i + 1) * n];
        for j in 0..n {
            let row_b = &b[j * n..(j + 1) * n];
            let mut sum = 0.0_f64;
            for k in 0..n {
                sum += row_a[k] * row_b[k];
            }
            c[i * n + j] = sum;
        }
    }
    c
}

pub(crate) fn eigenvectors_row_major(vecs: &[f64], n: usize) -> Vec<f64> {
    let mut q = vec![0.0_f64; n * n];
    for k in 0..n {
        for i in 0..n {
            q[i * n + k] = vecs[k * n + i];
        }
    }
    q
}

pub(crate) fn symmetric_sqrt(
    solver: &dyn SymmetricEigensolver,
    matrix: &[f64],
    n: usize,
) -> Result<Vec<f64>, SuiteError> {
    let (evals, vecs) = solver
        .solve_real_symmetric(n, matrix)
        .map_err(|err| SuiteError::Eigensolver(err.to_string()))?;
    let mut scaled = vec![0.0_f64; n * n];
    for k in 0..n {
        let factor = evals[k].max(0.0).powf(0.25);
        for i in 0..n {
            scaled[i * n + k] = vecs[k * n + i] * factor;
        }
    }
    Ok(matmul_nt(&scaled, &scaled, n))
}

pub(crate) fn solve_3(a: [[f64; 3]; 3], mut b: [f64; 3]) -> [f64; 3] {
    let mut m = [[0.0_f64; 4]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = a[i][j];
        }
        m[i][3] = b[i];
    }
    for col in 0..3 {
        let mut pivot = col;
        for row in col + 1..3 {
            if m[row][col].abs() > m[pivot][col].abs() {
                pivot = row;
            }
        }
        m.swap(col, pivot);
        let divisor = m[col][col];
        for value in m[col].iter_mut().skip(col) {
            *value /= divisor;
        }
        for row in 0..3 {
            if row == col {
                continue;
            }
            let factor = m[row][col];
            for j in col..4 {
                m[row][j] -= factor * m[col][j];
            }
        }
    }
    b[0] = m[0][3];
    b[1] = m[1][3];
    b[2] = m[2][3];
    b
}
