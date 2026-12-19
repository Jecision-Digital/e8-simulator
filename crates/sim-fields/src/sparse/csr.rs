//! Real and complex CSR matrix types: validation, dense/triplet
//! constructors, SpMV / blocked SpMM, complex SoA application and dense
//! materialisation.  The DEC Hamiltonian constructors live in the solver
//! submodule.

use super::*;

// =============================================================================
// Real CSR matrix
// =============================================================================

/// Real u32-indexed compressed sparse row matrix (rows are sorted by column).
///
/// The fields are public because the differential-audit locks construct the
/// matrix directly; every public method still validates the structure before
/// indexing, so malformed CSR produces FieldsError instead of a panic.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CsrReal {
    /// Row offsets, length n + 1, `row_ptr[0] == 0`.
    pub row_ptr: Vec<u32>,
    /// Column indices, length nnz, each < n.
    pub col_idx: Vec<u32>,
    /// Non-zero values, length nnz.
    pub val: Vec<f64>,
}

impl CsrReal {
    /// Number of rows (zero for an empty matrix).
    pub fn nrows(&self) -> usize {
        self.row_ptr.len().saturating_sub(1)
    }

    /// Number of stored entries.
    pub fn nnz(&self) -> usize {
        self.val.len()
    }

    /// Validate the CSR invariants and return the matrix dimension.
    pub fn validate_structure(&self) -> Result<usize, FieldsError> {
        if self.row_ptr.is_empty() {
            return Err(FieldsError::SparseInvalidParameter(
                "row_ptr must contain at least one entry",
            ));
        }
        let n = self.row_ptr.len() - 1;
        if self.row_ptr[0] != 0 {
            return Err(FieldsError::SparseInvalidParameter("row_ptr[0] must be 0"));
        }
        let nnz = self.col_idx.len();
        if self.row_ptr[n] as usize != nnz || self.val.len() != nnz {
            return Err(FieldsError::SparseShapeMismatch {
                expected: self.row_ptr[n] as usize,
                actual: self.val.len(),
            });
        }
        for row in 0..n {
            if self.row_ptr[row] > self.row_ptr[row + 1] {
                return Err(FieldsError::SparseInvalidParameter(
                    "row_ptr must be non-decreasing",
                ));
            }
        }
        for (k, &col) in self.col_idx.iter().enumerate() {
            if col as usize >= n {
                let mut row = 0usize;
                for candidate in 0..n {
                    if (self.row_ptr[candidate] as usize) <= k
                        && k < self.row_ptr[candidate + 1] as usize
                    {
                        row = candidate;
                        break;
                    }
                }
                return Err(FieldsError::SparseIndexOutOfRange {
                    row,
                    col: col as usize,
                    n,
                });
            }
        }
        for &v in &self.val {
            if !v.is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
        }
        Ok(n)
    }

    /// Build a CSR matrix from a dense row-major n x n slice.
    ///
    /// Exact zeros are dropped; non-finite entries are rejected.
    pub fn from_dense(n: usize, dense: &[f64]) -> Result<Self, FieldsError> {
        checked_n(n)?;
        let expected = n.checked_mul(n).ok_or(FieldsError::SparseInvalidParameter(
            "dense matrix dimension overflow",
        ))?;
        if dense.len() != expected {
            return Err(FieldsError::InvalidMatrixLength {
                expected,
                actual: dense.len(),
            });
        }
        let mut entries = Vec::with_capacity(expected / 4 + 1);
        for row in 0..n {
            for col in 0..n {
                let v = dense[row * n + col];
                if !v.is_finite() {
                    return Err(FieldsError::SparseNonFiniteEntry);
                }
                if v != 0.0 {
                    entries.push((row, col, v));
                }
            }
        }
        build_csr_real(n, entries)
    }

    /// Build a CSR matrix from (row, column, value) triplets.
    ///
    /// Duplicate coordinates are summed; out-of-range indices and non-finite
    /// values are rejected.
    pub fn from_triplets(n: usize, triplets: &[(usize, usize, f64)]) -> Result<Self, FieldsError> {
        checked_n(n)?;
        let mut entries = Vec::with_capacity(triplets.len());
        for &(row, col, v) in triplets {
            if row >= n || col >= n {
                return Err(FieldsError::SparseIndexOutOfRange { row, col, n });
            }
            if !v.is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
            entries.push((row, col, v));
        }
        build_csr_real(n, entries)
    }

    /// y = A x.
    pub fn spmv(&self, x: &[f64], y: &mut [f64]) -> Result<(), FieldsError> {
        let n = self.validate_structure()?;
        if x.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: x.len(),
            });
        }
        if y.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: y.len(),
            });
        }
        if x.iter().any(|v| !v.is_finite()) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        for row in 0..n {
            let start = self.row_ptr[row] as usize;
            let end = self.row_ptr[row + 1] as usize;
            let mut acc = 0.0;
            for k in start..end {
                acc += self.val[k] * x[self.col_idx[k] as usize];
            }
            y[row] = acc;
        }
        Ok(())
    }

    /// Blocked SpMM: y[row * b + col] = (A x)[row * b + col] with x
    /// interleaved the same way. One sparse traversal serves all b RHS.
    pub fn spmm_block(&self, b: usize, x: &[f64], y: &mut [f64]) -> Result<(), FieldsError> {
        let n = self.validate_structure()?;
        let expected = n.checked_mul(b).ok_or(FieldsError::SparseInvalidParameter(
            "block SpMM dimension overflow",
        ))?;
        if x.len() != expected {
            return Err(FieldsError::SparseShapeMismatch {
                expected,
                actual: x.len(),
            });
        }
        if y.len() != expected {
            return Err(FieldsError::SparseShapeMismatch {
                expected,
                actual: y.len(),
            });
        }
        if x.iter().any(|v| !v.is_finite()) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        for row in 0..n {
            let start = self.row_ptr[row] as usize;
            let end = self.row_ptr[row + 1] as usize;
            let out = &mut y[row * b..(row + 1) * b];
            out.fill(0.0);
            for k in start..end {
                let coeff = self.val[k];
                let in_base = self.col_idx[k] as usize * b;
                for (col, out_col) in out.iter_mut().enumerate() {
                    *out_col += coeff * x[in_base + col];
                }
            }
        }
        Ok(())
    }

    /// Apply the matrix to split real/imaginary arrays (no interleaving copy).
    pub fn spmv_on_complex_soa(
        &self,
        re_in: &[f64],
        im_in: &[f64],
        re_out: &mut [f64],
        im_out: &mut [f64],
    ) -> Result<(), FieldsError> {
        let n = self.validate_structure()?;
        for len in [re_in.len(), im_in.len(), re_out.len(), im_out.len()] {
            if len != n {
                return Err(FieldsError::SparseShapeMismatch {
                    expected: n,
                    actual: len,
                });
            }
        }
        if re_in.iter().chain(im_in.iter()).any(|v| !v.is_finite()) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        for row in 0..n {
            let start = self.row_ptr[row] as usize;
            let end = self.row_ptr[row + 1] as usize;
            let mut acc_re = 0.0;
            let mut acc_im = 0.0;
            for k in start..end {
                let coeff = self.val[k];
                let col = self.col_idx[k] as usize;
                acc_re += coeff * re_in[col];
                acc_im += coeff * im_in[col];
            }
            re_out[row] = acc_re;
            im_out[row] = acc_im;
        }
        Ok(())
    }

    /// Materialize a row-major dense n x n matrix (entries outside the stored
    /// dimension are ignored / zero-padded).
    pub fn to_dense(&self, n: usize) -> Vec<f64> {
        let Some(len) = n.checked_mul(n) else {
            return Vec::new();
        };
        let mut dense = vec![0.0; len];
        let rows = self.nrows();
        let nnz = self.col_idx.len().min(self.val.len());
        for row in 0..rows.min(n) {
            let start = self.row_ptr[row] as usize;
            let end = (self.row_ptr[row + 1] as usize).min(nnz);
            if start > end {
                continue;
            }
            for k in start..end {
                let col = self.col_idx[k] as usize;
                if col < n {
                    dense[row * n + col] += self.val[k];
                }
            }
        }
        dense
    }
}

pub(super) fn build_csr_real(
    n: usize,
    entries: Vec<(usize, usize, f64)>,
) -> Result<CsrReal, FieldsError> {
    checked_n(n)?;
    let mut entries = entries;
    for &(row, col, v) in &entries {
        if row >= n || col >= n {
            return Err(FieldsError::SparseIndexOutOfRange { row, col, n });
        }
        if !v.is_finite() {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
    }
    entries.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut merged: Vec<(usize, usize, f64)> = Vec::with_capacity(entries.len());
    for (row, col, v) in entries {
        if let Some(last) = merged.last_mut() {
            if last.0 == row && last.1 == col {
                last.2 += v;
                if !last.2.is_finite() {
                    return Err(FieldsError::SparseNonFiniteEntry);
                }
                continue;
            }
        }
        merged.push((row, col, v));
    }
    merged.retain(|&(_, _, v)| v != 0.0);
    if merged.len() > U32_INDEX_LIMIT {
        return Err(FieldsError::SparseInvalidParameter(
            "nnz exceeds u32 CSR index limit",
        ));
    }
    let mut row_ptr = vec![0u32; n + 1];
    for &(row, _, _) in &merged {
        row_ptr[row + 1] += 1;
    }
    for row in 0..n {
        row_ptr[row + 1] += row_ptr[row];
    }
    let col_idx = merged.iter().map(|&(_, col, _)| col as u32).collect();
    let val = merged.iter().map(|&(_, _, v)| v).collect();
    Ok(CsrReal {
        row_ptr,
        col_idx,
        val,
    })
}

// =============================================================================
// Complex CSR matrix
// =============================================================================

/// Complex u32-indexed CSR matrix; values are interleaved [re, im] pairs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CsrComplex {
    /// Row offsets, length n + 1, `row_ptr[0] == 0`.
    pub row_ptr: Vec<u32>,
    /// Column indices, length nnz, each < n.
    pub col_idx: Vec<u32>,
    /// Complex values (re, im), length nnz.
    pub val: Vec<[f64; 2]>,
}

impl CsrComplex {
    /// Number of rows (zero for an empty matrix).
    pub fn nrows(&self) -> usize {
        self.row_ptr.len().saturating_sub(1)
    }

    /// Number of stored entries.
    pub fn nnz(&self) -> usize {
        self.val.len()
    }

    /// Validate the CSR invariants and return the matrix dimension.
    pub fn validate_structure(&self) -> Result<usize, FieldsError> {
        if self.row_ptr.is_empty() {
            return Err(FieldsError::SparseInvalidParameter(
                "row_ptr must contain at least one entry",
            ));
        }
        let n = self.row_ptr.len() - 1;
        if self.row_ptr[0] != 0 {
            return Err(FieldsError::SparseInvalidParameter("row_ptr[0] must be 0"));
        }
        let nnz = self.col_idx.len();
        if self.row_ptr[n] as usize != nnz || self.val.len() != nnz {
            return Err(FieldsError::SparseShapeMismatch {
                expected: self.row_ptr[n] as usize,
                actual: self.val.len(),
            });
        }
        for row in 0..n {
            if self.row_ptr[row] > self.row_ptr[row + 1] {
                return Err(FieldsError::SparseInvalidParameter(
                    "row_ptr must be non-decreasing",
                ));
            }
        }
        for &col in &self.col_idx {
            if col as usize >= n {
                return Err(FieldsError::SparseIndexOutOfRange {
                    row: 0,
                    col: col as usize,
                    n,
                });
            }
        }
        if !is_finite_complex(&self.val) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        Ok(n)
    }

    /// Build a CSR matrix from a dense row-major n x n interleaved slice.
    pub fn from_dense(n: usize, dense: &[[f64; 2]]) -> Result<Self, FieldsError> {
        checked_n(n)?;
        let expected = n.checked_mul(n).ok_or(FieldsError::SparseInvalidParameter(
            "dense matrix dimension overflow",
        ))?;
        if dense.len() != expected {
            return Err(FieldsError::InvalidMatrixLength {
                expected,
                actual: dense.len(),
            });
        }
        let mut entries = Vec::with_capacity(expected / 4 + 1);
        for row in 0..n {
            for col in 0..n {
                let v = dense[row * n + col];
                if !v[0].is_finite() || !v[1].is_finite() {
                    return Err(FieldsError::SparseNonFiniteEntry);
                }
                if v[0] != 0.0 || v[1] != 0.0 {
                    entries.push((row, col, v));
                }
            }
        }
        build_csr_complex(n, entries)
    }

    /// Build a CSR matrix from (row, column, value) triplets.
    pub fn from_triplets(
        n: usize,
        triplets: &[(usize, usize, [f64; 2])],
    ) -> Result<Self, FieldsError> {
        checked_n(n)?;
        let mut entries = Vec::with_capacity(triplets.len());
        for &(row, col, v) in triplets {
            if row >= n || col >= n {
                return Err(FieldsError::SparseIndexOutOfRange { row, col, n });
            }
            if !v[0].is_finite() || !v[1].is_finite() {
                return Err(FieldsError::SparseNonFiniteEntry);
            }
            entries.push((row, col, v));
        }
        build_csr_complex(n, entries)
    }

    /// y = A x for complex interleaved vectors.
    pub fn spmv_complex(&self, x: &[[f64; 2]], y: &mut [[f64; 2]]) -> Result<(), FieldsError> {
        let n = self.validate_structure()?;
        if x.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: x.len(),
            });
        }
        if y.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: y.len(),
            });
        }
        if !is_finite_complex(x) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        for row in 0..n {
            let start = self.row_ptr[row] as usize;
            let end = self.row_ptr[row + 1] as usize;
            let mut acc_re = 0.0;
            let mut acc_im = 0.0;
            for k in start..end {
                let coeff = self.val[k];
                let col = self.col_idx[k] as usize;
                let xv = x[col];
                acc_re += coeff[0] * xv[0] - coeff[1] * xv[1];
                acc_im += coeff[0] * xv[1] + coeff[1] * xv[0];
            }
            y[row] = [acc_re, acc_im];
        }
        Ok(())
    }

    /// Apply the matrix to split real/imaginary arrays (no interleaving copy).
    pub fn spmv_on_complex_soa(
        &self,
        re_in: &[f64],
        im_in: &[f64],
        re_out: &mut [f64],
        im_out: &mut [f64],
    ) -> Result<(), FieldsError> {
        let n = self.validate_structure()?;
        for len in [re_in.len(), im_in.len(), re_out.len(), im_out.len()] {
            if len != n {
                return Err(FieldsError::SparseShapeMismatch {
                    expected: n,
                    actual: len,
                });
            }
        }
        if re_in.iter().chain(im_in.iter()).any(|v| !v.is_finite()) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        for row in 0..n {
            let start = self.row_ptr[row] as usize;
            let end = self.row_ptr[row + 1] as usize;
            let mut acc_re = 0.0;
            let mut acc_im = 0.0;
            for k in start..end {
                let coeff = self.val[k];
                let col = self.col_idx[k] as usize;
                let re = re_in[col];
                let im = im_in[col];
                acc_re += coeff[0] * re - coeff[1] * im;
                acc_im += coeff[0] * im + coeff[1] * re;
            }
            re_out[row] = acc_re;
            im_out[row] = acc_im;
        }
        Ok(())
    }

    /// Materialize a row-major dense n x n interleaved matrix.
    pub fn to_dense_complex(&self, n: usize) -> Vec<[f64; 2]> {
        let Some(len) = n.checked_mul(n) else {
            return Vec::new();
        };
        let mut dense = vec![[0.0, 0.0]; len];
        let rows = self.nrows();
        let nnz = self.col_idx.len().min(self.val.len());
        for row in 0..rows.min(n) {
            let start = self.row_ptr[row] as usize;
            let end = (self.row_ptr[row + 1] as usize).min(nnz);
            if start > end {
                continue;
            }
            for k in start..end {
                let col = self.col_idx[k] as usize;
                if col < n {
                    dense[row * n + col][0] += self.val[k][0];
                    dense[row * n + col][1] += self.val[k][1];
                }
            }
        }
        dense
    }
}

pub(super) fn build_csr_complex(
    n: usize,
    entries: Vec<(usize, usize, [f64; 2])>,
) -> Result<CsrComplex, FieldsError> {
    checked_n(n)?;
    let mut entries = entries;
    for &(row, col, v) in &entries {
        if row >= n || col >= n {
            return Err(FieldsError::SparseIndexOutOfRange { row, col, n });
        }
        if !v[0].is_finite() || !v[1].is_finite() {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
    }
    entries.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut merged: Vec<(usize, usize, [f64; 2])> = Vec::with_capacity(entries.len());
    for (row, col, v) in entries {
        if let Some(last) = merged.last_mut() {
            if last.0 == row && last.1 == col {
                last.2[0] += v[0];
                last.2[1] += v[1];
                if !last.2[0].is_finite() || !last.2[1].is_finite() {
                    return Err(FieldsError::SparseNonFiniteEntry);
                }
                continue;
            }
        }
        merged.push((row, col, v));
    }
    merged.retain(|&(_, _, v)| v[0] != 0.0 || v[1] != 0.0);
    if merged.len() > U32_INDEX_LIMIT {
        return Err(FieldsError::SparseInvalidParameter(
            "nnz exceeds u32 CSR index limit",
        ));
    }
    let mut row_ptr = vec![0u32; n + 1];
    for &(row, _, _) in &merged {
        row_ptr[row + 1] += 1;
    }
    for row in 0..n {
        row_ptr[row + 1] += row_ptr[row];
    }
    let col_idx = merged.iter().map(|&(_, col, _)| col as u32).collect();
    let val = merged.iter().map(|&(_, _, v)| v).collect();
    Ok(CsrComplex {
        row_ptr,
        col_idx,
        val,
    })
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

    fn dense_matvec(n: usize, a: &[f64], x: &[f64]) -> Vec<f64> {
        let mut y = vec![0.0; n];
        for i in 0..n {
            let mut acc = 0.0;
            for j in 0..n {
                acc += a[i * n + j] * x[j];
            }
            y[i] = acc;
        }
        y
    }

    fn max_abs_diff(a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f64, f64::max)
    }

    #[test]
    fn csr_roundtrip_and_spmv() {
        let n = 5usize;
        let diag = [2.0, 3.0, 4.0, 5.0, 6.0];
        let off = [-0.5, 0.25, -0.125, 0.0625];
        let dense = dense_tridiagonal(n, &diag, &off);
        let matrix = CsrReal::from_dense(n, &dense).expect("csr");
        assert_eq!(matrix.nrows(), n);
        let roundtrip = matrix.to_dense(n);
        assert!(max_abs_diff(&dense, &roundtrip) < 1.0e-15);
        let mut x = vec![0.0; n];
        fill_pseudo_random(&mut x, 42);
        let mut y = vec![0.0; n];
        matrix.spmv(&x, &mut y).expect("spmv");
        let expected = dense_matvec(n, &dense, &x);
        assert!(max_abs_diff(&y, &expected) < 1.0e-14);
        let mut block_x = vec![0.0; n * 3];
        let mut block_y = vec![0.0; n * 3];
        for col in 0..3 {
            for row in 0..n {
                block_x[row * 3 + col] = x[row] * (col as f64 + 1.0);
            }
        }
        matrix.spmm_block(3, &block_x, &mut block_y).expect("spmm");
        for col in 0..3 {
            let mut expect_col = vec![0.0; n];
            let mut got_col = vec![0.0; n];
            for row in 0..n {
                expect_col[row] = expected[row] * (col as f64 + 1.0);
                got_col[row] = block_y[row * 3 + col];
            }
            assert!(max_abs_diff(&got_col, &expect_col) < 1.0e-14);
        }
        let mut re_out = vec![0.0; n];
        let mut im_out = vec![0.0; n];
        let im_in = vec![0.0; n];
        matrix
            .spmv_on_complex_soa(&x, &im_in, &mut re_out, &mut im_out)
            .expect("soa");
        assert!(max_abs_diff(&re_out, &expected) < 1.0e-14);
        assert!(max_abs_diff(&im_out, &vec![0.0; n]) < 1.0e-15);
    }

    #[test]
    fn dec_scalar_assembly_matches_formula_and_mask() {
        let vol = [1.0, 2.0, 4.0, 8.0];
        let diag_sum = [0.5, 1.0, 1.5, 2.0];
        let potential = [0.1, 0.2, 0.3, 0.4];
        let edges = [(0usize, 1usize), (1, 2), (2, 3)];
        let star1 = [0.5, 0.25, 0.125];
        let matrix = CsrReal::from_dec_scalar(&vol, &diag_sum, &edges, &star1, &potential, None)
            .expect("dec scalar");
        let dense = matrix.to_dense(4);
        for i in 0..4 {
            let expected = diag_sum[i] / vol[i] + potential[i];
            assert!((dense[i * 4 + i] - expected).abs() < 1.0e-15);
        }
        for (edge, &(u, v)) in edges.iter().enumerate() {
            let expected = -star1[edge] / (vol[u] * vol[v]).sqrt();
            assert!((dense[u * 4 + v] - expected).abs() < 1.0e-15);
            assert!((dense[v * 4 + u] - expected).abs() < 1.0e-15);
        }
        let mask = [true, false, true, true];
        let reduced =
            CsrReal::from_dec_scalar(&vol, &diag_sum, &edges, &star1, &potential, Some(&mask))
                .expect("masked");
        assert_eq!(reduced.nrows(), 3);
        let reduced_dense = reduced.to_dense(3);
        assert!((reduced_dense[0] - (diag_sum[0] / vol[0] + potential[0])).abs() < 1.0e-15);
        assert!((reduced_dense[4] - (diag_sum[2] / vol[2] + potential[2])).abs() < 1.0e-15);
        assert!((reduced_dense[8] - (diag_sum[3] / vol[3] + potential[3])).abs() < 1.0e-15);
        assert!(reduced_dense[1].abs() < 1.0e-15);
        let expected_23 = -star1[2] / (vol[2] * vol[3]).sqrt();
        assert!((reduced_dense[5] - expected_23).abs() < 1.0e-15);
    }

    #[test]
    fn dec_u1_is_hermitian_and_matches_formula() {
        let vol = [1.0, 2.0, 4.0];
        let diag_sum = [0.5, 1.0, 1.5];
        let potential = [0.1, 0.2, 0.3];
        let edges = [(0usize, 1usize), (1, 2)];
        let star1 = [0.5, 0.25];
        let phases = [0.3, -1.2];
        let matrix =
            CsrComplex::from_dec_u1(&vol, &diag_sum, &edges, &star1, &potential, &phases, None)
                .expect("dec u1");
        let dense = matrix.to_dense_complex(3);
        for i in 0..3 {
            for j in 0..3 {
                assert!((dense[i * 3 + j][0] - dense[j * 3 + i][0]).abs() < 1.0e-15);
                assert!((dense[i * 3 + j][1] + dense[j * 3 + i][1]).abs() < 1.0e-15);
            }
        }
        for (edge, &(u, v)) in edges.iter().enumerate() {
            let scale = -star1[edge] / (vol[u] * vol[v]).sqrt();
            let (sin, cos) = phases[edge].sin_cos();
            assert!((dense[u * 3 + v][0] - scale * cos).abs() < 1.0e-15);
            assert!((dense[u * 3 + v][1] - scale * sin).abs() < 1.0e-15);
            assert!((dense[v * 3 + u][0] - scale * cos).abs() < 1.0e-15);
            assert!((dense[v * 3 + u][1] + scale * sin).abs() < 1.0e-15);
        }
        let mut x = vec![[0.0, 0.0]; 3];
        fill_pseudo_random_complex(&mut x, 7);
        let mut y = vec![[0.0, 0.0]; 3];
        matrix.spmv_complex(&x, &mut y).expect("complex spmv");
        let mut expected = [[0.0, 0.0]; 3];
        for i in 0..3 {
            for j in 0..3 {
                let h = dense[i * 3 + j];
                let z = x[j];
                expected[i][0] += h[0] * z[0] - h[1] * z[1];
                expected[i][1] += h[0] * z[1] + h[1] * z[0];
            }
        }
        for i in 0..3 {
            assert!((y[i][0] - expected[i][0]).abs() < 1.0e-14);
            assert!((y[i][1] - expected[i][1]).abs() < 1.0e-14);
        }
    }

    #[test]
    fn sparse_validation_errors() {
        assert!(CsrReal::from_dense(2, &[1.0, 0.0, 0.0]).is_err());
        assert!(CsrReal::from_triplets(2, &[(2, 0, 1.0)]).is_err());
        assert!(CsrReal::from_triplets(2, &[(0, 0, f64::NAN)]).is_err());
        let broken = CsrReal {
            row_ptr: vec![0, 2, 1],
            col_idx: vec![0, 1, 1],
            val: vec![1.0, 2.0, 3.0],
        };
        let mut y = vec![0.0; 2];
        assert!(broken.spmv(&[1.0, 1.0], &mut y).is_err());
        assert!(crate::sparse::bessel_j_all(f64::NAN, 1.0e-12)[0].is_nan());
    }

    #[test]
    fn csr_duplicate_triplets_sum_and_zero_matrix() {
        let matrix =
            CsrReal::from_triplets(2, &[(0, 1, 1.0), (0, 1, 2.0), (1, 0, 4.0), (0, 0, 0.0)])
                .expect("triplets");
        assert_eq!(matrix.nnz(), 2);
        let dense = matrix.to_dense(2);
        assert!((dense[1] - 3.0).abs() < 1.0e-15);
        assert!((dense[2] - 4.0).abs() < 1.0e-15);
        let complex = CsrComplex::from_triplets(
            2,
            &[
                (0usize, 1usize, [1.0, 2.0]),
                (0, 1, [0.5, -0.5]),
                (1, 0, [1.0, -2.0]),
                (1, 0, [0.5, 0.5]),
            ],
        )
        .expect("complex triplets");
        assert_eq!(complex.nnz(), 2);
        let dense = complex.to_dense_complex(2);
        assert!((dense[1][0] - 1.5).abs() < 1.0e-15);
        assert!((dense[1][1] - 1.5).abs() < 1.0e-15);
        assert!((dense[2][0] - 1.5).abs() < 1.0e-15);
        assert!((dense[2][1] + 1.5).abs() < 1.0e-15);
    }
}
