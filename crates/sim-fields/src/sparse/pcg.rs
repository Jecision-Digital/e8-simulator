//! Iterative kernels: Jacobi-preconditioned conjugate gradients, the small
//! dense symmetric Jacobi eigensolver, Lanczos spectral-bound estimation and
//! the scalar / U(1) DEC Hamiltonian assembly helpers.

use super::csr::{build_csr_complex, build_csr_real};
use super::*;

// =============================================================================
// PCG (Jacobi preconditioned conjugate gradients)
// =============================================================================

/// Solve A x = b for a symmetric positive-definite CsrReal matrix with a
/// Jacobi (diagonal) preconditioner and warm start in place.
///
/// Returns (iterations, relative_residual) where
/// relative_residual = ||b - A x||_2 / ||b||_2 (when ||b||_2 == 0 the absolute
/// residual is returned). A tolerance of 0.0 runs up to max_iters.
pub fn pcg_solve_real(
    a: &CsrReal,
    b: &[f64],
    x: &mut [f64],
    tol: f64,
    max_iters: usize,
) -> Result<(usize, f64), FieldsError> {
    let n = a.validate_structure()?;
    if b.len() != n {
        return Err(FieldsError::SparseShapeMismatch {
            expected: n,
            actual: b.len(),
        });
    }
    if x.len() != n {
        return Err(FieldsError::SparseShapeMismatch {
            expected: n,
            actual: x.len(),
        });
    }
    if !tol.is_finite() || tol < 0.0 {
        return Err(FieldsError::SparseInvalidParameter(
            "pcg tolerance must be finite and non-negative",
        ));
    }
    if b.iter().chain(x.iter()).any(|v| !v.is_finite()) {
        return Err(FieldsError::SparseNonFiniteEntry);
    }
    if n == 0 {
        return Ok((0, 0.0));
    }
    let mut inv_diag = vec![0.0; n];
    for row in 0..n {
        let start = a.row_ptr[row] as usize;
        let end = a.row_ptr[row + 1] as usize;
        let mut diag = 0.0;
        let mut found = false;
        for k in start..end {
            if a.col_idx[k] as usize == row {
                diag += a.val[k];
                found = true;
            }
        }
        if !found || diag == 0.0 || !diag.is_finite() {
            return Err(FieldsError::SparseBreakdown(
                "pcg requires a non-zero finite diagonal for the Jacobi preconditioner",
            ));
        }
        inv_diag[row] = 1.0 / diag;
    }
    let b_norm = norm2_real(b);
    let mut r = b.to_vec();
    let mut ap = vec![0.0; n];
    a.spmv(x, &mut ap)?;
    for (ri, api) in r.iter_mut().zip(ap.iter()) {
        *ri -= api;
    }
    let mut r_norm = norm2_real(&r);
    let mut residual = if b_norm > 0.0 {
        r_norm / b_norm
    } else {
        r_norm
    };
    if residual <= tol {
        return Ok((0, residual));
    }
    let mut z: Vec<f64> = r.iter().zip(inv_diag.iter()).map(|(v, d)| v * d).collect();
    let mut p = z.clone();
    let mut rz = dot_real(&r, &z);
    if !rz.is_finite() || rz <= 0.0 {
        return Err(FieldsError::SparseBreakdown(
            "pcg initial residual is outside the SPD range",
        ));
    }
    let mut iterations = 0usize;
    for iter in 1..=max_iters {
        iterations = iter;
        a.spmv(&p, &mut ap)?;
        let pap = dot_real(&p, &ap);
        if !pap.is_finite() || pap <= 0.0 {
            return Err(FieldsError::SparseBreakdown(
                "pcg lost positive definiteness (p^T A p <= 0)",
            ));
        }
        let alpha = rz / pap;
        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
        }
        r_norm = norm2_real(&r);
        residual = if b_norm > 0.0 {
            r_norm / b_norm
        } else {
            r_norm
        };
        if residual <= tol {
            return Ok((iterations, residual));
        }
        for i in 0..n {
            z[i] = inv_diag[i] * r[i];
        }
        let rz_new = dot_real(&r, &z);
        if !rz_new.is_finite() {
            return Err(FieldsError::SparseBreakdown(
                "pcg residual inner product became non-finite",
            ));
        }
        if rz_new <= 0.0 {
            return Err(FieldsError::SparseBreakdown(
                "pcg residual inner product left the SPD range",
            ));
        }
        let beta = rz_new / rz;
        for i in 0..n {
            p[i] = z[i] + beta * p[i];
        }
        rz = rz_new;
    }
    Ok((iterations, residual))
}

// =============================================================================
// Small dense symmetric eigenvalues (Jacobi) used by bound estimation
// =============================================================================

/// Eigenvalues (unsorted) of a real symmetric m x m matrix stored with row
/// stride. Cyclic Jacobi with Numerical-Recipes rotation; m is small (<= 12
/// for spectral bounds), so the stable but simple implementation is preferred.
fn symmetric_eigenvalues_jacobi(input: &[f64], stride: usize, m: usize) -> Vec<f64> {
    if m == 0 {
        return Vec::new();
    }
    let mut a = vec![0.0; m * m];
    for i in 0..m {
        for j in 0..m {
            a[i * m + j] = input[i * stride + j];
        }
    }
    for i in 0..m {
        for j in (i + 1)..m {
            let avg = 0.5 * (a[i * m + j] + a[j * m + i]);
            a[i * m + j] = avg;
            a[j * m + i] = avg;
        }
    }
    for _sweep in 0..100 {
        let mut off = 0.0;
        for i in 0..m {
            for j in (i + 1)..m {
                off += a[i * m + j] * a[i * m + j];
            }
        }
        let mut diag_sum = 0.0;
        for i in 0..m {
            diag_sum += a[i * m + i];
        }
        if off <= 1.0e-30 * (1.0 + diag_sum * diag_sum) || off == 0.0 {
            break;
        }
        for p in 0..m.saturating_sub(1) {
            for q in (p + 1)..m {
                let apq = a[p * m + q];
                if apq == 0.0 {
                    continue;
                }
                let theta = (a[q * m + q] - a[p * m + p]) / (2.0 * apq);
                let t = if theta >= 0.0 {
                    1.0 / (theta + (theta * theta + 1.0).sqrt())
                } else {
                    -1.0 / (-theta + (theta * theta + 1.0).sqrt())
                };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                let tau = s / (1.0 + c);
                for j in 0..m {
                    if j != p && j != q {
                        let ajp = a[j * m + p];
                        let ajq = a[j * m + q];
                        a[j * m + p] = ajp - s * (ajq + ajp * tau);
                        a[j * m + q] = ajq + s * (ajp - ajq * tau);
                        a[p * m + j] = a[j * m + p];
                        a[q * m + j] = a[j * m + q];
                    }
                }
                a[p * m + p] -= t * apq;
                a[q * m + q] += t * apq;
                a[p * m + q] = 0.0;
                a[q * m + p] = 0.0;
            }
        }
    }
    (0..m).map(|i| a[i * m + i]).collect()
}

/// Expand extremal Ritz values by the canonical 2% margin, guaranteeing a
/// non-degenerate and finite interval.
fn expand_spectral_bounds(low: f64, high: f64) -> Result<(f64, f64), FieldsError> {
    if !low.is_finite() || !high.is_finite() {
        return Err(FieldsError::SparseBreakdown(
            "spectral estimate produced non-finite Ritz values",
        ));
    }
    let span = high - low;
    let mut margin = SPECTRAL_MARGIN_FRAC * span;
    if !(margin.is_finite() && margin > 0.0) {
        margin = SPECTRAL_MARGIN_FRAC * low.abs().max(high.abs());
    }
    if !(margin.is_finite() && margin > 0.0) {
        margin = 1.0;
    }
    let expanded_low = low - margin;
    let expanded_high = high + margin;
    if !(expanded_low.is_finite() && expanded_high.is_finite() && expanded_high > expanded_low) {
        return Err(FieldsError::SparseBreakdown(
            "expanded spectral bounds are not finite and increasing",
        ));
    }
    Ok((expanded_low, expanded_high))
}

// =============================================================================
// Real spectral bounds
// =============================================================================

impl CsrReal {
    /// Estimate the spectral interval with at most 12 Lanczos steps (capped by
    /// iters) plus a 2% relative safety margin.
    pub fn estimate_spectral_bounds(&self, iters: usize) -> Result<(f64, f64), FieldsError> {
        let n = self.validate_structure()?;
        if iters == 0 {
            return Err(FieldsError::SparseInvalidParameter(
                "spectral Lanczos requires at least one iteration",
            ));
        }
        if n == 0 {
            return Ok((0.0, 0.0));
        }
        let steps = iters.clamp(1, SPECTRAL_LANCZOS_STEPS).min(n);
        let mut q = vec![0.0; n * steps];
        let mut w = vec![0.0; n];
        let mut t = vec![0.0; steps * steps];
        let mut v = vec![0.0; n];
        fill_pseudo_random(&mut v, 0x5EED_0BAD_1234_5678);
        let mut v_norm = norm2_real(&v);
        if !(v_norm.is_finite() && v_norm > 0.0) {
            v.fill(0.0);
            v[0] = 1.0;
            v_norm = 1.0;
        }
        for slot in v.iter_mut() {
            *slot /= v_norm;
        }
        let mut m = 0usize;
        for j in 0..steps {
            q[j * n..(j + 1) * n].copy_from_slice(&v);
            m = j + 1;
            self.spmv(&q[j * n..(j + 1) * n], &mut w)?;
            for i in 0..m {
                let d = dot_real(&q[i * n..(i + 1) * n], &w);
                t[i * steps + j] = d;
                t[j * steps + i] = d;
            }
            if m == steps {
                break;
            }
            v.copy_from_slice(&w);
            for i in 0..m {
                let d = t[i * steps + j];
                if d != 0.0 {
                    axpy_real(-d, &q[i * n..(i + 1) * n], &mut v);
                }
            }
            reorthogonalize_real(&q, m, n, &mut v);
            v_norm = norm2_real(&v);
            let w_norm = norm2_real(&w);
            if !v_norm.is_finite() || v_norm <= BREAKDOWN_RTOL * w_norm.max(1.0) {
                break;
            }
            for slot in v.iter_mut() {
                *slot /= v_norm;
            }
        }
        let evals = symmetric_eigenvalues_jacobi(&t, steps, m);
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for value in &evals {
            low = low.min(*value);
            high = high.max(*value);
        }
        expand_spectral_bounds(low, high)
    }
}

// =============================================================================
// Complex spectral bounds
// =============================================================================

impl CsrComplex {
    /// Estimate the spectral interval with at most 12 Hermitian Lanczos steps
    /// (capped by iters) plus the canonical 2% margin.
    ///
    /// The Hermitian recurrence is reduced to a real symmetric tridiagonal
    /// matrix with alpha_j = Re(q_j^H w_j) and beta_j = ||v_j||. The imaginary
    /// part of the projection remains in the recurrence vector and is removed
    /// by the full reorthogonalization pass instead of being discarded.
    pub fn estimate_spectral_bounds(&self, iters: usize) -> Result<(f64, f64), FieldsError> {
        let n = self.validate_structure()?;
        if iters == 0 {
            return Err(FieldsError::SparseInvalidParameter(
                "spectral Lanczos requires at least one iteration",
            ));
        }
        if n == 0 {
            return Ok((0.0, 0.0));
        }
        let steps = iters.clamp(1, SPECTRAL_LANCZOS_STEPS).min(n);
        let mut q = vec![[0.0, 0.0]; n * steps];
        let mut w = vec![[0.0, 0.0]; n];
        let mut v = vec![[0.0, 0.0]; n];
        let mut alpha = vec![0.0; steps];
        let mut beta = vec![0.0; steps];
        fill_pseudo_random_complex(&mut v, 0x5EED_0BAD_CAFE_F00D);
        let mut v_norm = norm2_complex(&v);
        if !(v_norm.is_finite() && v_norm > 0.0) {
            for slot in v.iter_mut() {
                *slot = [0.0, 0.0];
            }
            v[0] = [1.0, 0.0];
            v_norm = 1.0;
        }
        for slot in v.iter_mut() {
            slot[0] /= v_norm;
            slot[1] /= v_norm;
        }
        let mut m = 0usize;
        for j in 0..steps {
            q[j * n..(j + 1) * n].copy_from_slice(&v);
            m = j + 1;
            self.spmv_complex(&q[j * n..(j + 1) * n], &mut w)?;
            alpha[j] = dot_complex(&q[j * n..(j + 1) * n], &w)[0];
            v.copy_from_slice(&w);
            axpy_complex([-alpha[j], 0.0], &q[j * n..(j + 1) * n], &mut v);
            let w_norm = norm2_complex(&w);
            reorthogonalize_complex(&q, m, n, &mut v);
            v_norm = norm2_complex(&v);
            if !v_norm.is_finite() || v_norm <= BREAKDOWN_RTOL * w_norm.max(1.0) {
                break;
            }
            beta[j] = v_norm;
            for slot in v.iter_mut() {
                slot[0] /= v_norm;
                slot[1] /= v_norm;
            }
        }
        let mut t = vec![0.0; m * m];
        for i in 0..m {
            t[i * m + i] = alpha[i];
        }
        for i in 0..m.saturating_sub(1) {
            t[i * m + i + 1] = beta[i];
            t[(i + 1) * m + i] = beta[i];
        }
        let evals = symmetric_eigenvalues_jacobi(&t, m, m);
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for value in &evals {
            low = low.min(*value);
            high = high.max(*value);
        }
        expand_spectral_bounds(low, high)
    }
}

// =============================================================================
// DEC operator assembly
// =============================================================================

impl CsrReal {
    /// Assemble the scalar DEC Hamiltonian
    /// `H_uu = diag_sum[u] / vol[u] + potential[u]`,
    /// `H_uv = -star1[e] / sqrt(vol[u] * vol[v])`.
    ///
    /// active_mask (when supplied) restricts the operator to the active
    /// vertices and compresses them into a reduced matrix of dimension
    /// active_count, keeping the original vertex order. Edges touching an
    /// inactive vertex are dropped.
    pub fn from_dec_scalar(
        vol: &[f64],
        diag_sum: &[f64],
        edges: &[(usize, usize)],
        star1: &[f64],
        potential: &[f64],
        active_mask: Option<&[bool]>,
    ) -> Result<Self, FieldsError> {
        let n_full = vol.len();
        if n_full == 0 {
            return Err(FieldsError::EmptyMesh);
        }
        if diag_sum.len() != n_full {
            return Err(FieldsError::DiagSumLengthMismatch {
                expected: n_full,
                actual: diag_sum.len(),
            });
        }
        if potential.len() != n_full {
            return Err(FieldsError::SparsePotentialLengthMismatch {
                expected: n_full,
                actual: potential.len(),
            });
        }
        if star1.len() != edges.len() {
            return Err(FieldsError::SparseEdgeWeightLengthMismatch {
                expected: edges.len(),
                actual: star1.len(),
            });
        }
        if let Some(mask) = active_mask {
            if mask.len() != n_full {
                return Err(FieldsError::SparseActiveMaskLengthMismatch {
                    expected: n_full,
                    actual: mask.len(),
                });
            }
        }
        let mut remap = vec![usize::MAX; n_full];
        let mut n = 0usize;
        for (vertex, slot) in remap.iter_mut().enumerate() {
            if active_mask.map_or(true, |mask| mask[vertex]) {
                *slot = n;
                n += 1;
            }
        }
        if n == 0 {
            return Err(FieldsError::EmptyMesh);
        }
        checked_n(n)?;
        let mut entries = Vec::with_capacity(n + 2 * edges.len());
        for vertex in 0..n_full {
            let reduced = remap[vertex];
            if reduced == usize::MAX {
                continue;
            }
            let volume = vol[vertex];
            if !volume.is_finite() {
                return Err(FieldsError::NonFiniteVolume { vertex });
            }
            if volume <= 0.0 {
                return Err(FieldsError::NonPositiveVolume { vertex });
            }
            if !diag_sum[vertex].is_finite() {
                return Err(FieldsError::NonFiniteDiagSum { vertex });
            }
            if !potential[vertex].is_finite() {
                return Err(FieldsError::NonFinitePotential { vertex });
            }
            let diagonal = diag_sum[vertex] / volume + potential[vertex];
            if !diagonal.is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
            entries.push((reduced, reduced, diagonal));
        }
        for (edge, &(u, v)) in edges.iter().enumerate() {
            if u >= n_full || v >= n_full {
                return Err(FieldsError::SparseIndexOutOfRange {
                    row: u,
                    col: v,
                    n: n_full,
                });
            }
            if u == v {
                return Err(FieldsError::SparseInvalidParameter(
                    "DEC edge must connect two distinct vertices",
                ));
            }
            let weight = star1[edge];
            if !weight.is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
            let ru = remap[u];
            let rv = remap[v];
            if ru == usize::MAX || rv == usize::MAX {
                continue;
            }
            let denom = (vol[u] * vol[v]).sqrt();
            if !denom.is_finite() || denom <= 0.0 {
                return Err(FieldsError::SparseInvalidParameter(
                    "DEC edge volume product is not finite and positive",
                ));
            }
            let coupling = -weight / denom;
            if !coupling.is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
            entries.push((ru, rv, coupling));
            entries.push((rv, ru, coupling));
        }
        build_csr_real(n, entries)
    }
}

impl CsrComplex {
    /// Assemble the U(1) DEC Hamiltonian
    /// `H_uv = -star1[e] * (cos phase, sin phase) / sqrt(vol_u vol_v)`, with the
    /// conjugate on H_vu and a real diagonal.
    ///
    /// active_mask follows the same reduced-ordering convention as
    /// CsrReal::from_dec_scalar.
    #[allow(clippy::too_many_arguments)]
    pub fn from_dec_u1(
        vol: &[f64],
        diag_sum: &[f64],
        edges: &[(usize, usize)],
        star1: &[f64],
        potential: &[f64],
        link_phases: &[f64],
        active_mask: Option<&[bool]>,
    ) -> Result<Self, FieldsError> {
        let n_full = vol.len();
        if n_full == 0 {
            return Err(FieldsError::EmptyMesh);
        }
        if diag_sum.len() != n_full {
            return Err(FieldsError::DiagSumLengthMismatch {
                expected: n_full,
                actual: diag_sum.len(),
            });
        }
        if potential.len() != n_full {
            return Err(FieldsError::SparsePotentialLengthMismatch {
                expected: n_full,
                actual: potential.len(),
            });
        }
        if star1.len() != edges.len() {
            return Err(FieldsError::SparseEdgeWeightLengthMismatch {
                expected: edges.len(),
                actual: star1.len(),
            });
        }
        if link_phases.len() != edges.len() {
            return Err(FieldsError::PhaseCountMismatch {
                expected: edges.len(),
                actual: link_phases.len(),
            });
        }
        if let Some(mask) = active_mask {
            if mask.len() != n_full {
                return Err(FieldsError::SparseActiveMaskLengthMismatch {
                    expected: n_full,
                    actual: mask.len(),
                });
            }
        }
        let mut remap = vec![usize::MAX; n_full];
        let mut n = 0usize;
        for (vertex, slot) in remap.iter_mut().enumerate() {
            if active_mask.map_or(true, |mask| mask[vertex]) {
                *slot = n;
                n += 1;
            }
        }
        if n == 0 {
            return Err(FieldsError::EmptyMesh);
        }
        checked_n(n)?;
        let mut entries = Vec::with_capacity(n + 2 * edges.len());
        for vertex in 0..n_full {
            let reduced = remap[vertex];
            if reduced == usize::MAX {
                continue;
            }
            let volume = vol[vertex];
            if !volume.is_finite() {
                return Err(FieldsError::NonFiniteVolume { vertex });
            }
            if volume <= 0.0 {
                return Err(FieldsError::NonPositiveVolume { vertex });
            }
            if !diag_sum[vertex].is_finite() {
                return Err(FieldsError::NonFiniteDiagSum { vertex });
            }
            if !potential[vertex].is_finite() {
                return Err(FieldsError::NonFinitePotential { vertex });
            }
            let diagonal = diag_sum[vertex] / volume + potential[vertex];
            if !diagonal.is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
            entries.push((reduced, reduced, [diagonal, 0.0]));
        }
        for (edge, &(u, v)) in edges.iter().enumerate() {
            if u >= n_full || v >= n_full {
                return Err(FieldsError::SparseIndexOutOfRange {
                    row: u,
                    col: v,
                    n: n_full,
                });
            }
            if u == v {
                return Err(FieldsError::SparseInvalidParameter(
                    "DEC edge must connect two distinct vertices",
                ));
            }
            let weight = star1[edge];
            let phase = link_phases[edge];
            if !weight.is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
            if !phase.is_finite() {
                return Err(FieldsError::NonFinitePhase { edge });
            }
            let ru = remap[u];
            let rv = remap[v];
            if ru == usize::MAX || rv == usize::MAX {
                continue;
            }
            let denom = (vol[u] * vol[v]).sqrt();
            if !denom.is_finite() || denom <= 0.0 {
                return Err(FieldsError::SparseInvalidParameter(
                    "DEC edge volume product is not finite and positive",
                ));
            }
            let magnitude = -weight / denom;
            let (sin, cos) = phase.sin_cos();
            let forward = [magnitude * cos, magnitude * sin];
            let backward = [magnitude * cos, -magnitude * sin];
            if !forward[0].is_finite() || !forward[1].is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
            entries.push((ru, rv, forward));
            entries.push((rv, ru, backward));
        }
        build_csr_complex(n, entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn max_abs_diff(a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f64, f64::max)
    }

    fn solve_tridiagonal(diag: &[f64], off: &[f64], b: &[f64]) -> Vec<f64> {
        let n = b.len();
        let mut cp = vec![0.0; n];
        let mut dp = vec![0.0; n];
        cp[0] = off[0] / diag[0];
        dp[0] = b[0] / diag[0];
        for i in 1..n {
            let m = diag[i] - off[i - 1] * cp[i - 1];
            cp[i] = if i + 1 < n { off[i] / m } else { 0.0 };
            dp[i] = (b[i] - off[i - 1] * dp[i - 1]) / m;
        }
        let mut x = vec![0.0; n];
        x[n - 1] = dp[n - 1];
        for i in (0..n - 1).rev() {
            x[i] = dp[i] - cp[i] * x[i + 1];
        }
        x
    }

    #[test]
    fn pcg_matches_direct_solve_and_warm_start() {
        let n = 40usize;
        let diag = vec![4.0; n];
        let off = vec![-1.0; n - 1];
        let dense = dense_tridiagonal(n, &diag, &off);
        let matrix = CsrReal::from_dense(n, &dense).expect("csr");
        let mut b = vec![0.0; n];
        fill_pseudo_random(&mut b, 33);
        let direct = solve_tridiagonal(&diag, &off, &b);
        let mut x = vec![0.0; n];
        let (iterations, residual) =
            pcg_solve_real(&matrix, &b, &mut x, 1.0e-12, 500).expect("pcg");
        assert!(iterations > 0 && iterations <= 500);
        assert!(residual < 1.0e-11, "residual {residual}");
        assert!(max_abs_diff(&x, &direct) < 1.0e-9);
        let (warm_iterations, warm_residual) =
            pcg_solve_real(&matrix, &b, &mut x, 1.0e-12, 500).expect("pcg warm");
        assert_eq!(warm_iterations, 0);
        assert!(warm_residual < 1.0e-11);
    }

    #[test]
    fn pcg_rejects_breakdown_inputs() {
        let matrix =
            CsrReal::from_triplets(2, &[(0, 0, 0.0), (0, 1, 1.0), (1, 0, 1.0)]).expect("csr");
        let mut x = vec![0.0; 2];
        assert!(pcg_solve_real(&matrix, &[1.0, 0.0], &mut x, 1.0e-10, 10).is_err());
        let bad = CsrReal::from_triplets(2, &[(0, 1, 1.0), (1, 0, 1.0)]).expect("csr");
        assert!(pcg_solve_real(&bad, &[1.0, 0.0], &mut x, 1.0e-10, 10).is_err());
    }
}
