#![forbid(unsafe_code)]
//! Zone A sparse engine (spec v0.5.1).
//!
//! This module is the auditable reference sparse linear-algebra kernel used by
//! the DEC Hamiltonian / Chebyshev time-evolution path:
//!
//! - CsrReal: real u32-indexed CSR matrix with SpMV, blocked SpMM,
//!   Gershgorin / Lanczos spectral bounds and PCG (Jacobi preconditioned).
//! - CsrComplex: complex (Hermitian-capable) CSR matrix with complex SpMV.
//! - lanczos_lowest_real / lanczos_lowest_complex: block, thick-restarted
//!   Lanczos with DGKS reorthogonalization (a second Gram-Schmidt pass runs
//!   only when the first loses more than 30% of the norm), one projected solve
//!   per expansion round, cached Ritz residuals, Jacobi-preconditioned
//!   expansion directions and a zero-SpMV thick restart; the small projected
//!   eigenproblem is solved by an injected solver trait object.
//! - bessel_j_all and ChebyshevPlanReal / ChebyshevPlanComplex: exact spectral
//!   evolution through a Chebyshev expansion (Miller-normalized Bessel
//!   coefficients, stable Clenshaw summation, time-reversal aware).
//! - pcg_solve_real: diagonal-preconditioned conjugate gradients with warm
//!   start in place.
//!
//! Submodules: csr (matrix types), lanczos (drivers), chebyshev (evolution) and
//! pcg (iterative kernels, spectral-bound estimation and DEC assembly); the
//! shared orthogonalization / block-application / projected-solve / Ritz
//! residual primitives stay in this module.
//!
//! Invariants: zero external dependencies, zero unsafe, no printing, and all
//! constructors / input validation return crate::FieldsError instead of
//! panicking. unwrap / expect are forbidden in library code.

use sim_core::traits::{HermitianEigensolver, SymmetricEigensolver};

use crate::FieldsError;

/// Canonical number of Lanczos steps used for spectral-bound estimation.
pub const SPECTRAL_LANCZOS_STEPS: usize = 12;

/// Relative expansion applied around the extremal Ritz values (2%).
pub const SPECTRAL_MARGIN_FRAC: f64 = 0.02;

/// A direction whose length falls below this relative threshold is treated as
/// linearly dependent during reorthogonalization.
const BREAKDOWN_RTOL: f64 = 1.0e-13;

/// DGKS reorthogonalization criterion: repeat the Gram-Schmidt pass when the
/// norm drops by more than this factor.
const DGKS_RECOMPUTE_RATIO: f64 = 0.7;

/// Upper bound on the internally generated Miller order (memory guard).
const BESSEL_MAX_ORDER: usize = 4_000_000;

/// Relative tolerance used to truncate the internal Bessel series.
const BESSEL_TRUNCATION_TOL: f64 = 1.0e-15;

/// Maximum size of u32-indexed CSR structures.
const U32_INDEX_LIMIT: usize = u32::MAX as usize;

// =============================================================================
// Small scalar helpers
// =============================================================================

fn dot_real(a: &[f64], b: &[f64]) -> f64 {
    // Independent accumulators keep the FP add pipeline busy (a single
    // sequential reduction is latency-bound by the add dependency chain).
    let len = a.len().min(b.len());
    let mut acc = [0.0f64; 8];
    let mut chunks = 0usize;
    for (x, y) in a[..len].chunks_exact(8).zip(b[..len].chunks_exact(8)) {
        acc[0] += x[0] * y[0];
        acc[1] += x[1] * y[1];
        acc[2] += x[2] * y[2];
        acc[3] += x[3] * y[3];
        acc[4] += x[4] * y[4];
        acc[5] += x[5] * y[5];
        acc[6] += x[6] * y[6];
        acc[7] += x[7] * y[7];
        chunks += 1;
    }
    let mut sum = ((acc[0] + acc[1]) + (acc[2] + acc[3])) + ((acc[4] + acc[5]) + (acc[6] + acc[7]));
    for i in (chunks * 8)..len {
        sum += a[i] * b[i];
    }
    sum
}

fn norm2_real(a: &[f64]) -> f64 {
    dot_real(a, a).sqrt()
}

fn dot_complex(a: &[[f64; 2]], b: &[[f64; 2]]) -> [f64; 2] {
    // conj(a) * b with four independent accumulators per component.
    let len = a.len().min(b.len());
    let mut re = [0.0f64; 4];
    let mut im = [0.0f64; 4];
    let mut chunks = 0usize;
    for (x, y) in a[..len].chunks_exact(4).zip(b[..len].chunks_exact(4)) {
        re[0] += x[0][0] * y[0][0] + x[0][1] * y[0][1];
        re[1] += x[1][0] * y[1][0] + x[1][1] * y[1][1];
        re[2] += x[2][0] * y[2][0] + x[2][1] * y[2][1];
        re[3] += x[3][0] * y[3][0] + x[3][1] * y[3][1];
        im[0] += x[0][0] * y[0][1] - x[0][1] * y[0][0];
        im[1] += x[1][0] * y[1][1] - x[1][1] * y[1][0];
        im[2] += x[2][0] * y[2][1] - x[2][1] * y[2][0];
        im[3] += x[3][0] * y[3][1] - x[3][1] * y[3][0];
        chunks += 1;
    }
    let mut re_sum = (re[0] + re[1]) + (re[2] + re[3]);
    let mut im_sum = (im[0] + im[1]) + (im[2] + im[3]);
    for i in (chunks * 4)..len {
        let (x, y) = (a[i], b[i]);
        re_sum += x[0] * y[0] + x[1] * y[1];
        im_sum += x[0] * y[1] - x[1] * y[0];
    }
    [re_sum, im_sum]
}

fn norm2_complex(a: &[[f64; 2]]) -> f64 {
    let mut acc = [0.0f64; 4];
    let mut chunks = 0usize;
    for x in a.chunks_exact(4) {
        acc[0] += x[0][0] * x[0][0] + x[0][1] * x[0][1];
        acc[1] += x[1][0] * x[1][0] + x[1][1] * x[1][1];
        acc[2] += x[2][0] * x[2][0] + x[2][1] * x[2][1];
        acc[3] += x[3][0] * x[3][0] + x[3][1] * x[3][1];
        chunks += 1;
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    for x in &a[chunks * 4..] {
        sum += x[0] * x[0] + x[1] * x[1];
    }
    sum.sqrt()
}

fn is_finite_complex(a: &[[f64; 2]]) -> bool {
    a.iter().all(|z| z[0].is_finite() && z[1].is_finite())
}

fn axpy_real(alpha: f64, x: &[f64], y: &mut [f64]) {
    let len = x.len().min(y.len());
    let mut chunks = 0usize;
    for (y4, x4) in y[..len].chunks_exact_mut(4).zip(x[..len].chunks_exact(4)) {
        y4[0] += alpha * x4[0];
        y4[1] += alpha * x4[1];
        y4[2] += alpha * x4[2];
        y4[3] += alpha * x4[3];
        chunks += 1;
    }
    for i in (chunks * 4)..len {
        y[i] += alpha * x[i];
    }
}

fn axpy_complex(alpha: [f64; 2], x: &[[f64; 2]], y: &mut [[f64; 2]]) {
    let ar = alpha[0];
    let ai = alpha[1];
    let len = x.len().min(y.len());
    let mut chunks = 0usize;
    for (y4, x4) in y[..len].chunks_exact_mut(4).zip(x[..len].chunks_exact(4)) {
        for k in 0..4 {
            let xr = x4[k][0];
            let xi = x4[k][1];
            y4[k][0] += ar * xr - ai * xi;
            y4[k][1] += ar * xi + ai * xr;
        }
        chunks += 1;
    }
    for i in (chunks * 4)..len {
        let xr = x[i][0];
        let xi = x[i][1];
        y[i][0] += ar * xr - ai * xi;
        y[i][1] += ar * xi + ai * xr;
    }
}

fn checked_n(n: usize) -> Result<usize, FieldsError> {
    if n > U32_INDEX_LIMIT {
        return Err(FieldsError::SparseInvalidParameter(
            "matrix dimension exceeds u32 CSR index limit",
        ));
    }
    Ok(n)
}

// =============================================================================
// Deterministic pseudo-random fill (no external RNG dependency)
// =============================================================================

fn fill_pseudo_random(dst: &mut [f64], seed: u64) {
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    if state == 0 {
        state = 1;
    }
    for slot in dst.iter_mut() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let unit = ((state >> 11) as f64) * (1.0 / ((1u64 << 53) as f64));
        *slot = unit - 0.5;
    }
}

fn fill_pseudo_random_complex(dst: &mut [[f64; 2]], seed: u64) {
    let mut state = seed ^ 0xD1B5_4A32_D192_ED03;
    if state == 0 {
        state = 1;
    }
    for slot in dst.iter_mut() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        slot[0] = ((state >> 11) as f64) * (1.0 / ((1u64 << 53) as f64)) - 0.5;
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        slot[1] = ((state >> 11) as f64) * (1.0 / ((1u64 << 53) as f64)) - 0.5;
    }
}

// =============================================================================
// Reorthogonalization primitives (DGKS two-pass)
// =============================================================================

fn orthogonalize_real_once(q: &[f64], m: usize, n: usize, v: &mut [f64]) {
    // Modified Gram-Schmidt: each coordinate is projected out immediately,
    // which is more accurate and reads the basis once per column.
    for j in 0..m {
        let qj = &q[j * n..(j + 1) * n];
        let d = dot_real(qj, v);
        if d != 0.0 {
            axpy_real(-d, qj, v);
        }
    }
}

fn orthogonalize_complex_once(q: &[[f64; 2]], m: usize, n: usize, v: &mut [[f64; 2]]) {
    for j in 0..m {
        let qj = &q[j * n..(j + 1) * n];
        let d = dot_complex(qj, v);
        if d[0] != 0.0 || d[1] != 0.0 {
            axpy_complex([-d[0], -d[1]], qj, v);
        }
    }
}

fn reorthogonalize_real(q: &[f64], m: usize, n: usize, v: &mut [f64]) {
    orthogonalize_real_once(q, m, n, v);
    orthogonalize_real_once(q, m, n, v);
}

fn reorthogonalize_complex(q: &[[f64; 2]], m: usize, n: usize, v: &mut [[f64; 2]]) {
    orthogonalize_complex_once(q, m, n, v);
    orthogonalize_complex_once(q, m, n, v);
}

/// Orthonormalize v against the first m columns of q and append it as column m.
/// Returns false (and leaves q/m untouched) when v is numerically dependent.
/// The second Gram-Schmidt pass is only executed when the first one lost more
/// than DGKS_RECOMPUTE_RATIO of the norm (DGKS criterion).
fn try_append_orthonormal_real(q: &mut [f64], m: &mut usize, n: usize, v: &mut [f64]) -> bool {
    let pre = norm2_real(v);
    if !(pre.is_finite() && pre > 0.0) {
        return false;
    }
    let columns = *m;
    orthogonalize_real_once(q, columns, n, v);
    let mut post = norm2_real(v);
    if post.is_finite() && post < DGKS_RECOMPUTE_RATIO * pre {
        orthogonalize_real_once(q, columns, n, v);
        post = norm2_real(v);
    }
    if !post.is_finite() || post <= BREAKDOWN_RTOL * pre {
        return false;
    }
    for slot in v.iter_mut() {
        *slot /= post;
    }
    let base = columns * n;
    q[base..base + n].copy_from_slice(v);
    *m = columns + 1;
    true
}

fn try_append_orthonormal_complex(
    q: &mut [[f64; 2]],
    m: &mut usize,
    n: usize,
    v: &mut [[f64; 2]],
) -> bool {
    let pre = norm2_complex(v);
    if !(pre.is_finite() && pre > 0.0) {
        return false;
    }
    let columns = *m;
    orthogonalize_complex_once(q, columns, n, v);
    let mut post = norm2_complex(v);
    if post.is_finite() && post < DGKS_RECOMPUTE_RATIO * pre {
        orthogonalize_complex_once(q, columns, n, v);
        post = norm2_complex(v);
    }
    if !post.is_finite() || post <= BREAKDOWN_RTOL * pre {
        return false;
    }
    for slot in v.iter_mut() {
        slot[0] /= post;
        slot[1] /= post;
    }
    let base = columns * n;
    q[base..base + n].copy_from_slice(v);
    *m = columns + 1;
    true
}

// =============================================================================
// Block application helpers
// =============================================================================

#[allow(clippy::too_many_arguments)]
fn apply_real_block(
    h: &CsrReal,
    n: usize,
    q: &[f64],
    w: &mut [f64],
    bx: &mut [f64],
    by: &mut [f64],
    start: usize,
    count: usize,
) -> Result<(), FieldsError> {
    if count == 0 {
        return Ok(());
    }
    for row in 0..n {
        for c in 0..count {
            bx[row * count + c] = q[(start + c) * n + row];
        }
    }
    h.spmm_block(count, &bx[..n * count], &mut by[..n * count])?;
    for row in 0..n {
        for c in 0..count {
            w[(start + c) * n + row] = by[row * count + c];
        }
    }
    Ok(())
}

fn apply_complex_block(
    h: &CsrComplex,
    n: usize,
    q: &[[f64; 2]],
    w: &mut [[f64; 2]],
    start: usize,
    count: usize,
) -> Result<(), FieldsError> {
    for c in 0..count {
        let base = (start + c) * n;
        h.spmv_complex(&q[base..base + n], &mut w[base..base + n])?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn extend_projected_real(
    t: &mut [f64],
    stride: usize,
    q: &[f64],
    w: &[f64],
    n: usize,
    old_m: usize,
    new_m: usize,
) {
    for i in 0..new_m {
        for j in i..new_m {
            if i < old_m && j < old_m {
                continue;
            }
            let d = dot_real(&q[i * n..(i + 1) * n], &w[j * n..(j + 1) * n]);
            t[i * stride + j] = d;
            t[j * stride + i] = d;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn extend_projected_complex(
    t: &mut [[f64; 2]],
    stride: usize,
    q: &[[f64; 2]],
    w: &[[f64; 2]],
    n: usize,
    old_m: usize,
    new_m: usize,
) {
    for i in 0..new_m {
        for j in i..new_m {
            if i < old_m && j < old_m {
                continue;
            }
            let d = dot_complex(&q[i * n..(i + 1) * n], &w[j * n..(j + 1) * n]);
            if i == j {
                t[i * stride + j] = [d[0], 0.0];
            } else {
                t[i * stride + j] = d;
                t[j * stride + i] = [d[0], -d[1]];
            }
        }
    }
}

// =============================================================================
// Projected eigenproblems
// =============================================================================

fn solve_projected_real(
    t: &[f64],
    stride: usize,
    m: usize,
    solver: &dyn SymmetricEigensolver,
) -> Result<(Vec<f64>, Vec<f64>), FieldsError> {
    if m == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    let mut dense = vec![0.0; m * m];
    for i in 0..m {
        for j in 0..m {
            dense[i * m + j] = t[i * stride + j];
        }
    }
    let (evals, evecs) = solver
        .solve_real_symmetric(m, &dense)
        .map_err(FieldsError::SparseSolverRejected)?;
    if evals.len() != m || evecs.len() != m * m {
        return Err(FieldsError::SparseSolverRejected(
            "projected solver returned inconsistent dimensions",
        ));
    }
    if evals.iter().any(|v| !v.is_finite()) || evecs.iter().any(|v| !v.is_finite()) {
        return Err(FieldsError::SparseSolverRejected(
            "projected solver returned non-finite values",
        ));
    }
    Ok((evals, evecs))
}

fn solve_projected_complex(
    t: &[[f64; 2]],
    stride: usize,
    m: usize,
    solver: &dyn HermitianEigensolver,
) -> Result<(Vec<f64>, Vec<[f64; 2]>), FieldsError> {
    if m == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    let mut dense = vec![[0.0, 0.0]; m * m];
    for i in 0..m {
        for j in 0..m {
            dense[i * m + j] = t[i * stride + j];
        }
    }
    let (evals, evecs) = solver
        .solve_complex_hermitian(m, &dense)
        .map_err(FieldsError::SparseSolverRejected)?;
    if evals.len() != m || evecs.len() != m * m {
        return Err(FieldsError::SparseSolverRejected(
            "projected solver returned inconsistent dimensions",
        ));
    }
    if evals.iter().any(|v| !v.is_finite()) || !is_finite_complex(&evecs) {
        return Err(FieldsError::SparseSolverRejected(
            "projected solver returned non-finite values",
        ));
    }
    Ok((evals, evecs))
}

#[allow(clippy::too_many_arguments)]
fn ritz_residual_real(
    q: &[f64],
    w: &[f64],
    m: usize,
    n: usize,
    evecs: &[f64],
    index: usize,
    theta: f64,
    out: &mut [f64],
) -> f64 {
    out.fill(0.0);
    let base = index * m;
    for j in 0..m {
        let c = evecs[base + j];
        if c != 0.0 {
            let wj = &w[j * n..(j + 1) * n];
            let qj = &q[j * n..(j + 1) * n];
            for row in 0..n {
                out[row] += c * (wj[row] - theta * qj[row]);
            }
        }
    }
    norm2_real(out)
}

#[allow(clippy::too_many_arguments)]
fn ritz_residual_complex(
    q: &[[f64; 2]],
    w: &[[f64; 2]],
    m: usize,
    n: usize,
    evecs: &[[f64; 2]],
    index: usize,
    theta: f64,
    out: &mut [[f64; 2]],
) -> f64 {
    for slot in out.iter_mut() {
        *slot = [0.0, 0.0];
    }
    let base = index * m;
    for j in 0..m {
        let c = evecs[base + j];
        if c[0] != 0.0 || c[1] != 0.0 {
            let wj = &w[j * n..(j + 1) * n];
            let qj = &q[j * n..(j + 1) * n];
            for row in 0..n {
                let rr = wj[row][0] - theta * qj[row][0];
                let ri = wj[row][1] - theta * qj[row][1];
                out[row][0] += c[0] * rr - c[1] * ri;
                out[row][1] += c[0] * ri + c[1] * rr;
            }
        }
    }
    norm2_complex(out)
}

// =============================================================================
// Gershgorin spectral bounds (shared matrix helper)
// =============================================================================

impl CsrReal {
    /// Gershgorin disc bounds (low, high): a rigorous superset of the spectrum
    /// for Hermitian matrices. Returns (0, 0) for an empty matrix.
    pub fn gershgorin_bounds(&self) -> (f64, f64) {
        let n = self.nrows();
        if n == 0 || self.row_ptr.len() != n + 1 {
            return (0.0, 0.0);
        }
        let nnz = self.col_idx.len().min(self.val.len());
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for row in 0..n {
            let start = self.row_ptr[row] as usize;
            let end = (self.row_ptr[row + 1] as usize).min(nnz);
            if start > end {
                continue;
            }
            let mut diag = 0.0;
            let mut radius = 0.0;
            for k in start..end {
                let col = self.col_idx[k] as usize;
                let v = self.val[k];
                if !v.is_finite() || col >= n {
                    continue;
                }
                if col == row {
                    diag += v;
                } else {
                    radius += v.abs();
                }
            }
            low = low.min(diag - radius);
            high = high.max(diag + radius);
        }
        if low.is_finite() && high.is_finite() {
            (low, high)
        } else {
            (0.0, 0.0)
        }
    }
}

impl CsrComplex {
    /// Gershgorin disc bounds (low, high) using the complex row radii.
    pub fn gershgorin_bounds(&self) -> (f64, f64) {
        let n = self.nrows();
        if n == 0 || self.row_ptr.len() != n + 1 {
            return (0.0, 0.0);
        }
        let nnz = self.col_idx.len().min(self.val.len());
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for row in 0..n {
            let start = self.row_ptr[row] as usize;
            let end = (self.row_ptr[row + 1] as usize).min(nnz);
            if start > end {
                continue;
            }
            let mut diag = 0.0;
            let mut radius = 0.0;
            for k in start..end {
                let col = self.col_idx[k] as usize;
                let v = self.val[k];
                if !v[0].is_finite() || !v[1].is_finite() || col >= n {
                    continue;
                }
                if col == row {
                    diag += v[0];
                } else {
                    radius += (v[0] * v[0] + v[1] * v[1]).sqrt();
                }
            }
            low = low.min(diag - radius);
            high = high.max(diag + radius);
        }
        if low.is_finite() && high.is_finite() {
            (low, high)
        } else {
            (0.0, 0.0)
        }
    }
}

// -----------------------------------------------------------------------------
// Public facade and module wiring
// -----------------------------------------------------------------------------

mod chebyshev;
mod csr;
mod lanczos;
mod pcg;

pub use chebyshev::{
    bessel_j_all, chebyshev_step_complex, chebyshev_step_real, ChebyshevPlanComplex,
    ChebyshevPlanReal, ChebyshevWorkspace,
};
pub use csr::{CsrComplex, CsrReal};
pub use lanczos::{lanczos_lowest_complex, lanczos_lowest_real};
pub use pcg::pcg_solve_real;

#[cfg(test)]
mod tests {
    use super::*;
    use sim_geom::PureRustSymmetricEigensolver;

    fn dense_tridiagonal(n: usize, diag: &[f64], off: &[f64]) -> Vec<f64> {
        let mut dense = vec![0.0; n * n];
        for i in 0..n {
            dense[i * n + i] = diag[i];
        }
        for i in 0..(n - 1) {
            dense[i * n + i + 1] = off[i];
            dense[(i + 1) * n + i] = off[i];
        }
        dense
    }

    fn check_bounds_contain(n: usize, dense: &[f64], label: &str) {
        let solver = PureRustSymmetricEigensolver::new();
        let (evals, _) = solver.solve_real_symmetric(n, dense).expect("eigensolve");
        let matrix = CsrReal::from_dense(n, dense).expect("csr");
        let (lo, hi) = matrix
            .estimate_spectral_bounds(SPECTRAL_LANCZOS_STEPS)
            .expect("bounds");
        let true_lo = evals[0];
        let true_hi = evals[n - 1];
        assert!(
            lo <= true_lo + 1.0e-9,
            "{label}: estimated low {lo} > true low {true_lo}"
        );
        assert!(
            hi >= true_hi - 1.0e-9,
            "{label}: estimated high {hi} < true high {true_hi}"
        );
    }

    #[test]
    fn gershgorin_and_estimate_bounds_contain_spectrum() {
        let solver = PureRustSymmetricEigensolver::new();
        for (case, n) in [12usize, 24, 40, 60].iter().enumerate() {
            let n = *n;
            let mut dense = vec![0.0; n * n];
            fill_pseudo_random(&mut dense, 0xB0A7 + case as u64);
            for i in 0..n {
                for j in 0..=i {
                    let v = 0.5 * (dense[i * n + j] + dense[j * n + i]);
                    dense[i * n + j] = v;
                    dense[j * n + i] = v;
                }
                dense[i * n + i] += 2.0 + i as f64 * 0.05;
            }
            let (evals, _) = solver.solve_real_symmetric(n, &dense).expect("eigensolve");
            let matrix = CsrReal::from_dense(n, &dense).expect("csr");
            let (g_lo, g_hi) = matrix.gershgorin_bounds();
            assert!(g_lo <= evals[0] + 1.0e-12);
            assert!(g_hi >= evals[n - 1] - 1.0e-12);
            check_bounds_contain(n, &dense, "random");
        }
        let diag: Vec<f64> = (0..48).map(|i| 0.2 + i as f64 * 0.11).collect();
        let off: Vec<f64> = (0..47)
            .map(|i| if i % 2 == 0 { 0.3 } else { -0.17 })
            .collect();
        let dense = dense_tridiagonal(48, &diag, &off);
        check_bounds_contain(48, &dense, "tridiagonal");
    }
}
