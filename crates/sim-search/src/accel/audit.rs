//! 差分審計度量（E8SIM-7B）：純 Rust、零 unsafe、零外部依賴。
//!
//! 供 tests/differential_audit.rs 比較加速核與純 Rust 黃金核：
//! - 特徵值最大絕對差 max |dlambda|；
//! - 殘差 max_k ||H v_k - lambda_k v_k||_2；
//! - 正交歸一 ||V†V - I||_F（實對稱版本為 ||VᵀV - I||_F）。

/// 複數矩陣 Frobenius 範數 ||M||_F（欄優先／列優先皆同：逐元素平方和開根號）。
pub fn complex_frobenius_norm(matrix: &[[f64; 2]]) -> f64 {
    matrix
        .iter()
        .map(|entry| entry[0] * entry[0] + entry[1] * entry[1])
        .sum::<f64>()
        .sqrt()
}

/// 相對 Frobenius 誤差 `||lhs - rhs||_F / ||rhs||_F`（兩者長度必須相同）。
///
/// `rhs` 為零矩陣時退化為絕對誤差 `||lhs - rhs||_F`（不除以零）。
/// 這是 E8SIM-12 的 zgemm 差分審計判準（D1：< 1e-14）。
pub fn relative_frobenius_error(lhs: &[[f64; 2]], rhs: &[[f64; 2]]) -> f64 {
    assert_eq!(
        lhs.len(),
        rhs.len(),
        "Frobenius comparison requires equal-length matrices"
    );
    let mut difference_sq = 0.0_f64;
    for (left, right) in lhs.iter().zip(rhs) {
        let re = left[0] - right[0];
        let im = left[1] - right[1];
        difference_sq += re * re + im * im;
    }
    let difference = difference_sq.sqrt();
    let denominator = complex_frobenius_norm(rhs);
    if denominator == 0.0 {
        difference
    } else {
        difference / denominator
    }
}

/// 特徵值最大絕對差（兩組長度必須相同）。
pub fn max_abs_eigenvalue_delta(lhs: &[f64], rhs: &[f64]) -> f64 {
    assert_eq!(
        lhs.len(),
        rhs.len(),
        "eigenvalue vectors must have equal length"
    );
    lhs.iter()
        .zip(rhs)
        .map(|(lhs, rhs)| (lhs - rhs).abs())
        .fold(0.0_f64, f64::max)
}

/// 複數厄米殘差最大值：max_k ||H v_k - lambda_k v_k||_2。
///
/// matrix 為列優先 n x n（matrix[row * n + col]），vecs 為欄連續
/// （vecs[k * n + row]），與 sim_core HermitianEigensolver 契約一致。
pub fn max_hermitian_residual(
    n: usize,
    matrix: &[[f64; 2]],
    evals: &[f64],
    vecs: &[[f64; 2]],
) -> f64 {
    assert_eq!(matrix.len(), n * n, "matrix length must equal n * n");
    assert_eq!(evals.len(), n, "eigenvalue length must equal n");
    assert_eq!(vecs.len(), n * n, "eigenvector length must equal n * n");
    let mut worst = 0.0_f64;
    for k in 0..n {
        let mut residual_sq = 0.0_f64;
        for row in 0..n {
            let mut sum_re = 0.0_f64;
            let mut sum_im = 0.0_f64;
            for col in 0..n {
                let h = matrix[row * n + col];
                let v = vecs[k * n + col];
                sum_re += h[0] * v[0] - h[1] * v[1];
                sum_im += h[0] * v[1] + h[1] * v[0];
            }
            let v = vecs[k * n + row];
            let diff_re = sum_re - evals[k] * v[0];
            let diff_im = sum_im - evals[k] * v[1];
            residual_sq += diff_re * diff_re + diff_im * diff_im;
        }
        worst = worst.max(residual_sq.sqrt());
    }
    worst
}

/// 複數特徵向量正交歸一誤差 ||V†V - I||_F。
pub fn hermitian_orthonormality_error(n: usize, vecs: &[[f64; 2]]) -> f64 {
    assert_eq!(vecs.len(), n * n, "eigenvector length must equal n * n");
    let mut error_sq = 0.0_f64;
    for k in 0..n {
        for l in 0..n {
            let mut gram_re = 0.0_f64;
            let mut gram_im = 0.0_f64;
            for row in 0..n {
                let lhs = vecs[k * n + row];
                let rhs = vecs[l * n + row];
                // conj(lhs) * rhs：re = a_re b_re + a_im b_im；im = a_re b_im - a_im b_re
                gram_re += lhs[0] * rhs[0] + lhs[1] * rhs[1];
                gram_im += lhs[0] * rhs[1] - lhs[1] * rhs[0];
            }
            let target = if k == l { 1.0 } else { 0.0 };
            let diff_re = gram_re - target;
            error_sq += diff_re * diff_re + gram_im * gram_im;
        }
    }
    error_sq.sqrt()
}

/// 實對稱殘差最大值：max_k ||H v_k - lambda_k v_k||_2。
pub fn max_symmetric_residual(n: usize, matrix: &[f64], evals: &[f64], vecs: &[f64]) -> f64 {
    assert_eq!(matrix.len(), n * n, "matrix length must equal n * n");
    assert_eq!(evals.len(), n, "eigenvalue length must equal n");
    assert_eq!(vecs.len(), n * n, "eigenvector length must equal n * n");
    let mut worst = 0.0_f64;
    for k in 0..n {
        let mut residual_sq = 0.0_f64;
        for row in 0..n {
            let mut sum = 0.0_f64;
            for col in 0..n {
                sum += matrix[row * n + col] * vecs[k * n + col];
            }
            let diff = sum - evals[k] * vecs[k * n + row];
            residual_sq += diff * diff;
        }
        worst = worst.max(residual_sq.sqrt());
    }
    worst
}

/// 實對稱特徵向量正交歸一誤差 ||VᵀV - I||_F。
pub fn symmetric_orthonormality_error(n: usize, vecs: &[f64]) -> f64 {
    assert_eq!(vecs.len(), n * n, "eigenvector length must equal n * n");
    let mut error_sq = 0.0_f64;
    for k in 0..n {
        for l in 0..n {
            let mut gram = 0.0_f64;
            for row in 0..n {
                gram += vecs[k * n + row] * vecs[l * n + row];
            }
            let target = if k == l { 1.0 } else { 0.0 };
            let diff = gram - target;
            error_sq += diff * diff;
        }
    }
    error_sq.sqrt()
}

#[cfg(test)]
mod tests {
    use super::{
        hermitian_orthonormality_error, max_abs_eigenvalue_delta, max_hermitian_residual,
        max_symmetric_residual, symmetric_orthonormality_error,
    };

    #[test]
    fn frobenius_metrics_detect_and_scale_error() {
        let rhs = [[3.0_f64, 4.0], [0.0, 0.0]]; // ||rhs||_F = 5
        assert_eq!(super::complex_frobenius_norm(&rhs), 5.0);
        assert_eq!(super::relative_frobenius_error(&rhs, &rhs), 0.0);
        let changed = [[3.0_f64, 4.0], [0.0, 1.0e-14]];
        let relative = super::relative_frobenius_error(&changed, &rhs);
        assert!(
            (relative - 2.0e-15).abs() < 1.0e-30,
            "relative = {relative:e}"
        );
        // 零矩陣：退化為絕對誤差，不除以零。
        let zero = [[0.0_f64, 0.0], [0.0, 0.0]];
        assert_eq!(super::relative_frobenius_error(&zero, &zero), 0.0);
        let absolute = super::relative_frobenius_error(&changed, &zero);
        assert!((absolute - 5.0).abs() < 1.0e-15, "absolute = {absolute:e}");
    }

    #[test]
    fn metrics_are_zero_for_exact_diagonal_problem() {
        let n = 2;
        // 列優先 diag(1, 3)，特徵向量為 standard basis（vecs[k * n + row]）。
        let matrix = [[1.0, 0.0], [0.0, 0.0], [0.0, 0.0], [3.0, 0.0]];
        let evals = [1.0, 3.0];
        let vecs = [[1.0, 0.0], [0.0, 0.0], [0.0, 0.0], [1.0, 0.0]];
        assert_eq!(max_abs_eigenvalue_delta(&evals, &evals), 0.0);
        assert_eq!(max_hermitian_residual(n, &matrix, &evals, &vecs), 0.0);
        assert_eq!(hermitian_orthonormality_error(n, &vecs), 0.0);
    }

    #[test]
    fn metrics_detect_residual_and_non_orthonormal_vectors() {
        let n = 2;
        let matrix = [[1.0, 0.0], [0.0, 0.0], [0.0, 0.0], [3.0, 0.0]];
        let evals = [1.0, 3.0];
        // 第二支向量為 (1, 1)：既非歸一也非特徵向量，殘差與正交誤差都必須為正。
        let vecs = [[1.0, 0.0], [0.0, 0.0], [1.0, 0.0], [1.0, 0.0]];
        assert!(max_hermitian_residual(n, &matrix, &evals, &vecs) > 0.0);
        assert!(hermitian_orthonormality_error(n, &vecs) > 0.0);
        assert!(max_abs_eigenvalue_delta(&evals, &[1.0, 2.0]) > 0.0);
    }

    #[test]
    fn symmetric_metrics_match_diagonal_example() {
        let matrix = [1.0, 0.0, 0.0, 3.0];
        let evals = [1.0, 3.0];
        let vecs = [1.0, 0.0, 0.0, 1.0];
        assert_eq!(max_symmetric_residual(2, &matrix, &evals, &vecs), 0.0);
        assert_eq!(symmetric_orthonormality_error(2, &vecs), 0.0);
    }
}
