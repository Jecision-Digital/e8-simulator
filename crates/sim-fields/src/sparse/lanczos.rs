//! Restarted block Lanczos driver with thick restart and Jacobi
//! (Davidson) preconditioned expansion directions.  The shared
//! orthogonalization / projection / Ritz-residual primitives live in
//! the parent sparse module; spectral-bound estimation lives in the
//! solver submodule.

use super::*;
use sim_core::traits::{HermitianEigensolver, SymmetricEigensolver};

// =============================================================================
// Jacobi (Davidson) preconditioning and zero-recomputation thick restart
// =============================================================================

/// Floor applied to the diagonal preconditioner denominator (diag - theta).
const PRECONDITION_FLOOR: f64 = 0.5;

/// res = r / (diag - theta) with the denominator clamped away from zero by
/// PRECONDITION_FLOOR.  When the whole preconditioned vector degenerates
/// (non-finite or zero length) the original residual is restored.
fn jacobi_precondition_real(dst: &mut [f64], src: &[f64], diag: &[f64], theta: f64) {
    for ((out, value), diagonal) in dst.iter_mut().zip(src.iter()).zip(diag.iter()) {
        let shift = *diagonal - theta;
        let denom = if shift.abs() < PRECONDITION_FLOOR {
            if shift < 0.0 {
                -PRECONDITION_FLOOR
            } else {
                PRECONDITION_FLOOR
            }
        } else {
            shift
        };
        *out = *value / denom;
    }
    let norm = norm2_real(dst);
    if !(norm.is_finite() && norm > 0.0) {
        dst.copy_from_slice(src);
    }
}

/// Complex counterpart of jacobi_precondition_real: both the real and the
/// imaginary component are divided by the same real diagonal denominator.
fn jacobi_precondition_complex(dst: &mut [[f64; 2]], src: &[[f64; 2]], diag: &[f64], theta: f64) {
    for ((out, value), diagonal) in dst.iter_mut().zip(src.iter()).zip(diag.iter()) {
        let shift = *diagonal - theta;
        let denom = if shift.abs() < PRECONDITION_FLOOR {
            if shift < 0.0 {
                -PRECONDITION_FLOOR
            } else {
                PRECONDITION_FLOOR
            }
        } else {
            shift
        };
        out[0] = value[0] / denom;
        out[1] = value[1] / denom;
    }
    let norm = norm2_complex(dst);
    if !(norm.is_finite() && norm > 0.0) {
        dst.copy_from_slice(src);
    }
}

/// Replace the first keep columns of the column-major basis block by
/// q_new[:, c] = sum_j evecs[c, j] * q[:, j] (Q <- Q Y).  tmp is scratch of at
/// least keep * n entries; no SpMV and no projected extension is performed.
fn rotate_basis_real(
    q: &mut [f64],
    tmp: &mut [f64],
    evecs: &[f64],
    m: usize,
    keep: usize,
    n: usize,
) {
    for col in 0..keep {
        let base = col * m;
        let out = &mut tmp[col * n..(col + 1) * n];
        out.fill(0.0);
        for j in 0..m {
            let coeff = evecs[base + j];
            if coeff != 0.0 {
                axpy_real(coeff, &q[j * n..(j + 1) * n], out);
            }
        }
    }
    q[..keep * n].copy_from_slice(&tmp[..keep * n]);
}

/// Complex counterpart of rotate_basis_real (Q <- Q Y with complex Ritz
/// coefficients; the scratch buffer is reused for Q and W in sequence).
fn rotate_basis_complex(
    q: &mut [[f64; 2]],
    tmp: &mut [[f64; 2]],
    evecs: &[[f64; 2]],
    m: usize,
    keep: usize,
    n: usize,
) {
    for col in 0..keep {
        let base = col * m;
        let out = &mut tmp[col * n..(col + 1) * n];
        for slot in out.iter_mut() {
            *slot = [0.0, 0.0];
        }
        for j in 0..m {
            let coeff = evecs[base + j];
            if coeff[0] != 0.0 || coeff[1] != 0.0 {
                axpy_complex(coeff, &q[j * n..(j + 1) * n], out);
            }
        }
    }
    q[..keep * n].copy_from_slice(&tmp[..keep * n]);
}

// =============================================================================
// Restarted block Lanczos -- real
// =============================================================================

/// Compute the k algebraically smallest eigenpairs of a real symmetric CSR
/// matrix with block, thick-restarted Lanczos and DGKS reorthogonalization
/// (the second Gram-Schmidt pass runs only when the first loses more than 30%
/// of the norm).
///
/// The projected eigenproblem is solved exactly once per expansion round and
/// each Ritz residual is evaluated once; the residuals are cached for both the
/// convergence test and the expansion candidates.  Expansion directions are
/// Jacobi (diagonal) preconditioned before orthogonalization (block Davidson),
/// and a thick restart rotates the basis (Q <- Q Y, W <- W Y) with
/// T <- diag(evals) instead of repeating any SpMV.
///
/// Returns (evals ascending, evecs row-major k*n, restarts, max_residual) where
/// max_residual is the largest Euclidean residual norm of the returned pairs,
/// recomputed with an explicit SpMV after the final restart.
#[allow(clippy::too_many_arguments)]
pub fn lanczos_lowest_real(
    h: &CsrReal,
    k: usize,
    block_size: usize,
    max_subspace: usize,
    tol: f64,
    max_restarts: usize,
    solver: &dyn SymmetricEigensolver,
    initial_guess: Option<&[f64]>,
) -> Result<(Vec<f64>, Vec<f64>, usize, f64), FieldsError> {
    let n = h.validate_structure()?;
    if !tol.is_finite() || tol <= 0.0 {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos tolerance must be finite and positive",
        ));
    }
    if block_size == 0 {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos block_size must be positive",
        ));
    }
    if k > n {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos k must not exceed the matrix dimension",
        ));
    }
    if k == 0 || n == 0 {
        return Ok((Vec::new(), Vec::new(), 0, 0.0));
    }
    let cap = max_subspace.min(n);
    if cap < k {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos max_subspace must be at least k",
        ));
    }
    if cap < n && cap <= k {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos max_subspace must exceed k when it is smaller than n",
        ));
    }
    let b = block_size.min(cap).max(1);
    let mut q = vec![0.0; n * cap];
    let mut w = vec![0.0; n * cap];
    let mut q_tmp = vec![0.0; n * cap];
    let mut tmat = vec![0.0; cap * cap];
    let mut v = vec![0.0; n];
    let mut res = vec![0.0; n];
    let mut ax = vec![0.0; n];
    let mut bx = vec![0.0; n * cap];
    let mut by = vec![0.0; n * cap];
    let bank_width = k.min(cap).max(1);
    let mut res_bank = vec![0.0; n * bank_width];
    let mut res_norms = vec![0.0; bank_width];

    // Diagonal diag[u] = Re(H_uu) for the Jacobi (Davidson) preconditioner.
    let mut diag = vec![0.0; n];
    for row in 0..n {
        let start = h.row_ptr[row] as usize;
        let end = h.row_ptr[row + 1] as usize;
        let mut value = 0.0;
        for entry in start..end {
            if h.col_idx[entry] as usize == row {
                value += h.val[entry];
            }
        }
        diag[row] = value;
    }

    // Seed the initial block with the optional guess plus deterministic noise.
    let mut guess_used = false;
    if let Some(guess) = initial_guess {
        if guess.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: guess.len(),
            });
        }
        if guess.iter().any(|value| !value.is_finite()) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        v.copy_from_slice(guess);
        guess_used = true;
    }
    let mut col = 0usize;
    let mut m = 0usize;
    while col < b {
        if !(guess_used && col == 0) {
            fill_pseudo_random(&mut v, 0x1234_ABCD_0000_0001 ^ (col as u64));
        }
        let mut accepted = try_append_orthonormal_real(&mut q, &mut m, n, &mut v);
        if !accepted && guess_used && col == 0 {
            fill_pseudo_random(&mut v, 0x0BAD_F00D_0000_0001 ^ (col as u64));
            accepted = try_append_orthonormal_real(&mut q, &mut m, n, &mut v);
        }
        if !accepted || m >= cap {
            break;
        }
        col += 1;
    }
    if m == 0 {
        return Err(FieldsError::SparseBreakdown(
            "could not build an initial Lanczos block",
        ));
    }
    apply_real_block(h, n, &q, &mut w, &mut bx, &mut by, 0, m)?;
    extend_projected_real(&mut tmat, cap, &q, &w, n, 0, m);

    let mut restarts = 0usize;
    let mut evals: Vec<f64>;
    let mut evecs: Vec<f64>;
    let mut injection = 0u64;
    loop {
        // Exactly one projected eigenproblem per expansion round.
        let projected = solve_projected_real(&tmat, cap, m, solver)?;
        evals = projected.0;
        evecs = projected.1;
        let want = k.min(m);
        for i in 0..want {
            let base = i * n;
            res_norms[i] = ritz_residual_real(
                &q,
                &w,
                m,
                n,
                &evecs,
                i,
                evals[i],
                &mut res_bank[base..base + n],
            );
        }
        let mut all_converged = true;
        for (i, &theta) in evals.iter().enumerate().take(want) {
            let scale = theta.abs().max(1.0);
            if res_norms[i] > tol * scale {
                all_converged = false;
            }
        }
        if all_converged && m >= k {
            break;
        }
        if m >= n {
            break;
        }
        if m >= cap {
            if restarts >= max_restarts {
                break;
            }
            restarts += 1;
            // Thick restart keeps the k wanted Ritz vectors (the minimum that
            // stops already-resolved pairs from re-converging); a larger block
            // only adds rotation and Ritz-residual cost per cycle.
            let keep = k.min(cap.saturating_sub(1)).min(m);
            if keep == 0 || keep >= m {
                break;
            }
            // Zero-recomputation thick restart: rotate the existing basis.
            rotate_basis_real(&mut q, &mut q_tmp, &evecs, m, keep, n);
            rotate_basis_real(&mut w, &mut q_tmp, &evecs, m, keep, n);
            tmat.fill(0.0);
            for i in 0..keep {
                tmat[i * cap + i] = evals[i];
            }
            m = keep;
            continue;
        }
        let width = b.min(cap - m);
        let old_m = m;
        let mut added = 0usize;
        // Reuse the cached residuals (no second/third Ritz-residual pass).
        let mut candidates: Vec<(f64, usize)> = Vec::with_capacity(want);
        for i in 0..want {
            let scale = evals[i].abs().max(1.0);
            if res_norms[i] > tol * scale {
                candidates.push((res_norms[i], i));
            }
        }
        candidates.sort_unstable_by(|left, right| right.0.total_cmp(&left.0));
        for &(_, candidate) in &candidates {
            if added >= width {
                break;
            }
            let base = candidate * n;
            jacobi_precondition_real(&mut res, &res_bank[base..base + n], &diag, evals[candidate]);
            if try_append_orthonormal_real(&mut q, &mut m, n, &mut res) {
                added += 1;
            }
        }
        let mut attempts = 0usize;
        while added < width && attempts < width * 4 + 8 {
            injection = injection.wrapping_add(1);
            fill_pseudo_random(&mut res, 0x9999_0000_0000_0001 ^ injection);
            if try_append_orthonormal_real(&mut q, &mut m, n, &mut res) {
                added += 1;
            }
            attempts += 1;
        }
        if added == 0 {
            break;
        }
        apply_real_block(h, n, &q, &mut w, &mut bx, &mut by, old_m, added)?;
        extend_projected_real(&mut tmat, cap, &q, &w, n, old_m, m);
    }

    let return_k = k.min(evals.len()).min(m);
    let mut out_evals = Vec::with_capacity(return_k);
    let mut out_vecs = vec![0.0; return_k * n];
    let mut max_residual = 0.0f64;
    for i in 0..return_k {
        let theta = evals[i];
        out_evals.push(theta);
        let base = i * m;
        for j in 0..m {
            let c = evecs[base + j];
            if c != 0.0 {
                for row in 0..n {
                    out_vecs[i * n + row] += c * q[j * n + row];
                }
            }
        }
        // Recompute the true residual with an explicit SpMV after the restart.
        h.spmv(&out_vecs[i * n..(i + 1) * n], &mut ax)?;
        for row in 0..n {
            ax[row] -= theta * out_vecs[i * n + row];
        }
        max_residual = max_residual.max(norm2_real(&ax));
    }
    Ok((out_evals, out_vecs, restarts, max_residual))
}

// =============================================================================
// Restarted block Lanczos -- complex
// =============================================================================

/// Complex Hermitian counterpart of lanczos_lowest_real.
///
/// The injected HermitianEigensolver solves the small projected problem; the
/// same single-solve / cached-residual / Jacobi-preconditioned block Davidson
/// scheme and the zero-recomputation thick restart are used.
/// Returns (evals ascending, evecs row-major k*n, restarts, max_residual).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn lanczos_lowest_complex(
    h: &CsrComplex,
    k: usize,
    block_size: usize,
    max_subspace: usize,
    tol: f64,
    max_restarts: usize,
    solver: &dyn HermitianEigensolver,
    initial_guess: Option<&[[f64; 2]]>,
) -> Result<(Vec<f64>, Vec<[f64; 2]>, usize, f64), FieldsError> {
    let n = h.validate_structure()?;
    if !tol.is_finite() || tol <= 0.0 {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos tolerance must be finite and positive",
        ));
    }
    if block_size == 0 {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos block_size must be positive",
        ));
    }
    if k > n {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos k must not exceed the matrix dimension",
        ));
    }
    if k == 0 || n == 0 {
        return Ok((Vec::new(), Vec::new(), 0, 0.0));
    }
    let cap = max_subspace.min(n);
    if cap < k {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos max_subspace must be at least k",
        ));
    }
    if cap < n && cap <= k {
        return Err(FieldsError::SparseInvalidParameter(
            "lanczos max_subspace must exceed k when it is smaller than n",
        ));
    }
    let b = block_size.min(cap).max(1);
    let mut q = vec![[0.0, 0.0]; n * cap];
    let mut w = vec![[0.0, 0.0]; n * cap];
    let mut q_tmp = vec![[0.0, 0.0]; n * cap];
    let mut tmat = vec![[0.0, 0.0]; cap * cap];
    let mut v = vec![[0.0, 0.0]; n];
    let mut res = vec![[0.0, 0.0]; n];
    let mut ax = vec![[0.0, 0.0]; n];
    let bank_width = k.min(cap).max(1);
    let mut res_bank = vec![[0.0, 0.0]; n * bank_width];
    let mut res_norms = vec![0.0; bank_width];

    // Diagonal diag[u] = Re(H_uu) for the Jacobi (Davidson) preconditioner.
    let mut diag = vec![0.0; n];
    for row in 0..n {
        let start = h.row_ptr[row] as usize;
        let end = h.row_ptr[row + 1] as usize;
        let mut value = 0.0;
        for entry in start..end {
            if h.col_idx[entry] as usize == row {
                value += h.val[entry][0];
            }
        }
        diag[row] = value;
    }

    let mut guess_used = false;
    if let Some(guess) = initial_guess {
        if guess.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: guess.len(),
            });
        }
        if !is_finite_complex(guess) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        v.copy_from_slice(guess);
        guess_used = true;
    }
    let mut col = 0usize;
    let mut m = 0usize;
    while col < b {
        if !(guess_used && col == 0) {
            fill_pseudo_random_complex(&mut v, 0xC0DE_0000_0000_0001 ^ (col as u64));
        }
        let mut accepted = try_append_orthonormal_complex(&mut q, &mut m, n, &mut v);
        if !accepted && guess_used && col == 0 {
            fill_pseudo_random_complex(&mut v, 0x0BAD_F00D_0000_0002 ^ (col as u64));
            accepted = try_append_orthonormal_complex(&mut q, &mut m, n, &mut v);
        }
        if !accepted || m >= cap {
            break;
        }
        col += 1;
    }
    if m == 0 {
        return Err(FieldsError::SparseBreakdown(
            "could not build an initial Lanczos block",
        ));
    }
    apply_complex_block(h, n, &q, &mut w, 0, m)?;
    extend_projected_complex(&mut tmat, cap, &q, &w, n, 0, m);

    let mut restarts = 0usize;
    let mut evals: Vec<f64>;
    let mut evecs: Vec<[f64; 2]>;
    let mut injection = 0u64;
    loop {
        // Exactly one projected eigenproblem per expansion round.
        let projected = solve_projected_complex(&tmat, cap, m, solver)?;
        evals = projected.0;
        evecs = projected.1;
        let want = k.min(m);
        for i in 0..want {
            let base = i * n;
            res_norms[i] = ritz_residual_complex(
                &q,
                &w,
                m,
                n,
                &evecs,
                i,
                evals[i],
                &mut res_bank[base..base + n],
            );
        }
        let mut all_converged = true;
        for (i, &theta) in evals.iter().enumerate().take(want) {
            let scale = theta.abs().max(1.0);
            if res_norms[i] > tol * scale {
                all_converged = false;
            }
        }
        if all_converged && m >= k {
            break;
        }
        if m >= n {
            break;
        }
        if m >= cap {
            if restarts >= max_restarts {
                break;
            }
            restarts += 1;
            // Thick restart keeps the k wanted Ritz vectors (the minimum that
            // stops already-resolved pairs from re-converging); a larger block
            // only adds rotation and Ritz-residual cost per cycle.
            let keep = k.min(cap.saturating_sub(1)).min(m);
            if keep == 0 || keep >= m {
                break;
            }
            // Zero-recomputation thick restart: rotate the existing basis.
            rotate_basis_complex(&mut q, &mut q_tmp, &evecs, m, keep, n);
            rotate_basis_complex(&mut w, &mut q_tmp, &evecs, m, keep, n);
            for slot in tmat.iter_mut() {
                *slot = [0.0, 0.0];
            }
            for i in 0..keep {
                tmat[i * cap + i] = [evals[i], 0.0];
            }
            m = keep;
            continue;
        }
        let width = b.min(cap - m);
        let old_m = m;
        let mut added = 0usize;
        // Reuse the cached residuals (no second/third Ritz-residual pass).
        let mut candidates: Vec<(f64, usize)> = Vec::with_capacity(want);
        for i in 0..want {
            let scale = evals[i].abs().max(1.0);
            if res_norms[i] > tol * scale {
                candidates.push((res_norms[i], i));
            }
        }
        candidates.sort_unstable_by(|left, right| right.0.total_cmp(&left.0));
        for &(_, candidate) in &candidates {
            if added >= width {
                break;
            }
            let base = candidate * n;
            jacobi_precondition_complex(
                &mut res,
                &res_bank[base..base + n],
                &diag,
                evals[candidate],
            );
            if try_append_orthonormal_complex(&mut q, &mut m, n, &mut res) {
                added += 1;
            }
        }
        let mut attempts = 0usize;
        while added < width && attempts < width * 4 + 8 {
            injection = injection.wrapping_add(1);
            fill_pseudo_random_complex(&mut res, 0x7777_0000_0000_0003 ^ injection);
            if try_append_orthonormal_complex(&mut q, &mut m, n, &mut res) {
                added += 1;
            }
            attempts += 1;
        }
        if added == 0 {
            break;
        }
        apply_complex_block(h, n, &q, &mut w, old_m, added)?;
        extend_projected_complex(&mut tmat, cap, &q, &w, n, old_m, m);
    }

    let return_k = k.min(evals.len()).min(m);
    let mut out_evals = Vec::with_capacity(return_k);
    let mut out_vecs = vec![[0.0, 0.0]; return_k * n];
    let mut max_residual = 0.0f64;
    for i in 0..return_k {
        let theta = evals[i];
        out_evals.push(theta);
        let base = i * m;
        for j in 0..m {
            let c = evecs[base + j];
            if c[0] != 0.0 || c[1] != 0.0 {
                for row in 0..n {
                    let qv = q[j * n + row];
                    out_vecs[i * n + row][0] += c[0] * qv[0] - c[1] * qv[1];
                    out_vecs[i * n + row][1] += c[0] * qv[1] + c[1] * qv[0];
                }
            }
        }
        // Recompute the true residual with an explicit SpMV after the restart.
        h.spmv_complex(&out_vecs[i * n..(i + 1) * n], &mut ax)?;
        for row in 0..n {
            ax[row][0] -= theta * out_vecs[i * n + row][0];
            ax[row][1] -= theta * out_vecs[i * n + row][1];
        }
        max_residual = max_residual.max(norm2_complex(&ax));
    }
    Ok((out_evals, out_vecs, restarts, max_residual))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eigensolver::PureRustHermitianEigensolver;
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

    #[test]
    fn lanczos_real_matches_dense_solver() {
        let n = 32usize;
        let diag: Vec<f64> = (0..n)
            .map(|i| 1.0 + (i as f64 * 0.37).sin().abs() + i as f64 * 0.01)
            .collect();
        let off: Vec<f64> = (0..(n - 1))
            .map(|i| 0.2 * (i as f64 * 0.71).cos() + 0.1)
            .collect();
        let dense = dense_tridiagonal(n, &diag, &off);
        let solver = PureRustSymmetricEigensolver::new();
        let (evals, _) = solver.solve_real_symmetric(n, &dense).expect("eigensolve");
        let matrix = CsrReal::from_dense(n, &dense).expect("csr");
        let k = 4usize;
        let (found, vecs, restarts, max_residual) =
            lanczos_lowest_real(&matrix, k, 2, 14, 1.0e-11, 10, &solver, None).expect("lanczos");
        assert_eq!(found.len(), k);
        assert_eq!(vecs.len(), k * n);
        assert!(restarts <= 10);
        for i in 0..k {
            assert!(
                (found[i] - evals[i]).abs() < 1.0e-7,
                "eval {i}: {} vs {}",
                found[i],
                evals[i]
            );
        }
        assert!(max_residual < 1.0e-6, "residual {max_residual}");
        for i in 0..k {
            for j in 0..k {
                let mut dot = 0.0;
                for row in 0..n {
                    dot += vecs[i * n + row] * vecs[j * n + row];
                }
                let expected = if i == j { 1.0 } else { 0.0 };
                assert!((dot - expected).abs() < 1.0e-9);
            }
        }
        let guess: Vec<f64> = (0..n).map(|i| 1.0 / (1.0 + i as f64)).collect();
        let (found2, _, _, _) =
            lanczos_lowest_real(&matrix, 1, 1, 8, 1.0e-11, 10, &solver, Some(&guess))
                .expect("lanczos guess");
        assert!((found2[0] - evals[0]).abs() < 1.0e-7);
    }

    fn hermitian_test_matrix(n: usize) -> Vec<[f64; 2]> {
        let mut dense = vec![[0.0, 0.0]; n * n];
        for i in 0..n {
            dense[i * n + i] = [2.0 + i as f64 * 0.05, 0.0];
        }
        for i in 0..(n - 1) {
            let re = 0.3 * ((i as f64) * 0.41).cos();
            let im = 0.4 * ((i as f64) * 0.33).sin();
            dense[i * n + i + 1] = [re, im];
            dense[(i + 1) * n + i] = [re, -im];
        }
        for i in 0..n.min(3) {
            let j = n - 1 - i;
            if i < j {
                let re = 0.07;
                let im = -0.05;
                dense[i * n + j] = [re, im];
                dense[j * n + i] = [re, -im];
            }
        }
        dense
    }

    #[test]
    fn lanczos_complex_matches_dense_solver() {
        let n = 20usize;
        let dense = hermitian_test_matrix(n);
        let solver = PureRustHermitianEigensolver::new();
        let (evals, _) = solver
            .solve_complex_hermitian(n, &dense)
            .expect("eigensolve");
        let matrix = CsrComplex::from_dense(n, &dense).expect("csr");
        let k = 3usize;
        let (found, vecs, _, max_residual) =
            lanczos_lowest_complex(&matrix, k, 2, 12, 1.0e-11, 10, &solver, None).expect("lanczos");
        assert_eq!(found.len(), k);
        assert_eq!(vecs.len(), k * n);
        for i in 0..k {
            assert!(
                (found[i] - evals[i]).abs() < 1.0e-7,
                "eval {i}: {} vs {}",
                found[i],
                evals[i]
            );
        }
        assert!(max_residual < 1.0e-6, "residual {max_residual}");
        for i in 0..k {
            for j in 0..k {
                let dot = dot_complex(&vecs[i * n..(i + 1) * n], &vecs[j * n..(j + 1) * n]);
                let expected = if i == j { 1.0 } else { 0.0 };
                assert!((dot[0] - expected).abs() < 1.0e-9);
                assert!(dot[1].abs() < 1.0e-9);
            }
        }
    }

    #[test]
    fn lanczos_full_space_and_zero_matrix() {
        let solver = PureRustSymmetricEigensolver::new();
        let dense = dense_tridiagonal(4, &[3.0, 1.0, 2.0, -1.0], &[0.5, -0.25, 0.75]);
        let matrix = CsrReal::from_dense(4, &dense).expect("csr");
        let (reference, _) = solver.solve_real_symmetric(4, &dense).expect("eigsolve");
        let (found, vecs, _, residual) =
            lanczos_lowest_real(&matrix, 4, 3, 4, 1.0e-13, 0, &solver, None).expect("full");
        assert_eq!(found.len(), 4);
        assert_eq!(vecs.len(), 16);
        for (value, want) in found.iter().zip(reference.iter()) {
            assert!((value - want).abs() < 1.0e-12);
        }
        assert!(residual < 1.0e-11);
        let zero = CsrReal::from_dense(5, &[0.0; 25]).expect("zero");
        let (found, vecs, _, residual) =
            lanczos_lowest_real(&zero, 2, 1, 4, 1.0e-13, 4, &solver, None).expect("zero");
        assert_eq!(found.len(), 2);
        assert_eq!(vecs.len(), 10);
        assert!(found.iter().all(|value| value.abs() < 1.0e-15));
        assert!(residual < 1.0e-13);
    }
}
