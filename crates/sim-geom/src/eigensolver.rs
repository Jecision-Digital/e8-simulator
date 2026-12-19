//! 純 Rust 實對稱特徵值求解器（Zone A CpuReference 黃金參考核）。
//!
//! 演算法：Householder 三對角化 + 隱式位移 QL。
//! - symmetric_eigen：phase4_7/e8_phase7_2_common_lightcone.rs:870 之逐行搬遷
//!   （TRED1 + TQL1，僅回傳升序特徵值）。
//! - symmetric_eigen_full：同一 Householder-QL 演算法（TRED2 + TQL2），額外累積
//!   正交特徵向量以滿足 sim-core SymmetricEigensolver 合約；特徵值更新序列與
//!   symmetric_eigen 相同（僅多出特徵向量旋轉，不影響 d/e 遞推）。

use sim_core::traits::{BackendKind, SolverDescriptor, SymmetricEigensolver};

/// 求解器名稱（供差分審計溯源）。
pub const SOLVER_NAME: &str = "pure-rust-householder-ql";
/// Zone A CpuReference 最大允許特徵值差分誤差上界。
pub const MAX_AUDIT_ABS_ERROR: f64 = 1.0e-13;

/// 純 Rust 實對稱特徵值求解器。
#[derive(Debug, Clone, Copy, Default)]
pub struct PureRustSymmetricEigensolver;

impl PureRustSymmetricEigensolver {
    /// 建構求解器（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

impl SymmetricEigensolver for PureRustSymmetricEigensolver {
    fn descriptor(&self) -> SolverDescriptor {
        SolverDescriptor {
            name: SOLVER_NAME,
            backend: BackendKind::CpuReference,
            max_audit_abs_error: MAX_AUDIT_ABS_ERROR,
        }
    }

    fn solve_real_symmetric(
        &self,
        n: usize,
        matrix: &[f64],
    ) -> Result<(Vec<f64>, Vec<f64>), &'static str> {
        if matrix.len() != n * n {
            return Err("matrix length must equal n * n");
        }
        if matrix.iter().any(|v| !v.is_finite()) {
            return Err("matrix contains a non-finite entry");
        }
        Ok(symmetric_eigen_full(matrix, n))
    }
}

/// 來源：phase4_7/e8_phase7_2_common_lightcone.rs:870（symmetric_eigen）。
///
/// 回傳嚴格升序（數值非遞減）實數特徵值；輸入為 row-major 展平 n x n 對稱矩陣。
pub fn symmetric_eigen(a_in: &[f64], n: usize) -> Vec<f64> {
    if n == 0 {
        return vec![];
    }
    if n == 1 {
        return vec![a_in[0]];
    }
    let mut z = a_in.to_vec();
    let mut d = vec![0.0; n];
    let mut e = vec![0.0; n];

    for i in (1..n).rev() {
        let l = i - 1;
        let mut h = 0.0;
        let mut scale = 0.0;
        if l > 0 {
            for k in 0..=l {
                scale += z[i * n + k].abs();
            }
            if scale == 0.0 {
                e[i] = z[i * n + l];
            } else {
                for k in 0..=l {
                    z[i * n + k] /= scale;
                    h += z[i * n + k] * z[i * n + k];
                }
                let f = z[i * n + l];
                let g = if f >= 0.0 { -h.sqrt() } else { h.sqrt() };
                e[i] = scale * g;
                h -= f * g;
                z[i * n + l] = f - g;
                let mut f_acc = 0.0;
                for j in 0..=l {
                    z[j * n + i] = z[i * n + j] / h;
                    let mut g_acc = 0.0;
                    for k in 0..=j {
                        g_acc += z[j * n + k] * z[i * n + k];
                    }
                    for k in (j + 1)..=l {
                        g_acc += z[k * n + j] * z[i * n + k];
                    }
                    e[j] = g_acc / h;
                    f_acc += e[j] * z[i * n + j];
                }
                let hh = f_acc / (h + h);
                for j in 0..=l {
                    let f_val = z[i * n + j];
                    let g_val = e[j] - hh * f_val;
                    e[j] = g_val;
                    for k in 0..=j {
                        z[j * n + k] -= f_val * e[k] + g_val * z[i * n + k];
                    }
                }
            }
        } else {
            e[i] = z[i * n + l];
        }
        d[i] = h;
    }
    d[0] = 0.0;
    e[0] = 0.0;

    for i in 0..n {
        d[i] = z[i * n + i];
    }
    for i in 1..n {
        e[i - 1] = e[i];
    }
    e[n - 1] = 0.0;

    // 僅求特徵值之 TQL1（O(n^2)）。
    for l in 0..n {
        let mut iter = 0;
        loop {
            let mut m = l;
            while m < n - 1 {
                let dd = d[m].abs() + d[m + 1].abs();
                if e[m].abs() + dd == dd {
                    break;
                }
                m += 1;
            }
            if m == l {
                break;
            }
            iter += 1;
            if iter > 80 {
                break;
            }
            let mut g = (d[l + 1] - d[l]) / (2.0 * e[l]);
            let mut r = g.hypot(1.0);
            g = d[m] - d[l] + e[l] / (g + if g >= 0.0 { r } else { -r });
            let mut s = 1.0;
            let mut c = 1.0;
            let mut p = 0.0;
            let mut deflated = false;
            for i in (l..m).rev() {
                let f = s * e[i];
                let b = c * e[i];
                r = f.hypot(g);
                e[i + 1] = r;
                if r == 0.0 {
                    d[i + 1] -= p;
                    e[m] = 0.0;
                    deflated = true;
                    break;
                }
                s = f / r;
                c = g / r;
                g = d[i + 1] - p;
                r = (d[i] - g) * s + 2.0 * c * b;
                p = s * r;
                d[i + 1] = g + p;
                g = c * r - b;
            }
            if !deflated {
                d[l] -= p;
                e[l] = g;
                e[m] = 0.0;
            }
        }
    }
    d.sort_by(|a, b| a.partial_cmp(b).unwrap());
    d
}

/// Householder 三對角化（TRED2，累積正交 Q）＋隱式 QL（TQL2，累積特徵向量）。
///
/// 回傳 (升序特徵值, 欄連續特徵向量)：第 k 支特徵向量之第 row 分量為
/// vecs[k * n + row]（對齊 sim-core SymmetricEigensolver 索引契約）。
pub fn symmetric_eigen_full(a_in: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    if n == 0 {
        return (vec![], vec![]);
    }
    if n == 1 {
        return (vec![a_in[0]], vec![1.0]);
    }
    let mut z = a_in.to_vec();
    let mut d = vec![0.0; n];
    let mut e = vec![0.0; n];

    // 1) TRED2：Householder 化為對稱三對角，同時把 Q 累積進 z。
    for i in (1..n).rev() {
        let l = i - 1;
        let mut h = 0.0;
        let mut scale = 0.0;
        if l > 0 {
            for k in 0..=l {
                scale += z[i * n + k].abs();
            }
            if scale == 0.0 {
                e[i] = z[i * n + l];
            } else {
                for k in 0..=l {
                    z[i * n + k] /= scale;
                    h += z[i * n + k] * z[i * n + k];
                }
                let f = z[i * n + l];
                let g = if f >= 0.0 { -h.sqrt() } else { h.sqrt() };
                e[i] = scale * g;
                h -= f * g;
                z[i * n + l] = f - g;
                let mut f_acc = 0.0;
                for j in 0..=l {
                    z[j * n + i] = z[i * n + j] / h;
                    let mut g_acc = 0.0;
                    for k in 0..=j {
                        g_acc += z[j * n + k] * z[i * n + k];
                    }
                    for k in (j + 1)..=l {
                        g_acc += z[k * n + j] * z[i * n + k];
                    }
                    e[j] = g_acc / h;
                    f_acc += e[j] * z[i * n + j];
                }
                let hh = f_acc / (h + h);
                for j in 0..=l {
                    let f_val = z[i * n + j];
                    let g_val = e[j] - hh * f_val;
                    e[j] = g_val;
                    for k in 0..=j {
                        z[j * n + k] -= f_val * e[k] + g_val * z[i * n + k];
                    }
                }
            }
        } else {
            e[i] = z[i * n + l];
        }
        d[i] = h;
    }
    d[0] = 0.0;
    e[0] = 0.0;

    for i in 0..n {
        if d[i] != 0.0 {
            for j in 0..i {
                let mut g = 0.0;
                for k in 0..i {
                    g += z[i * n + k] * z[k * n + j];
                }
                for k in 0..i {
                    z[k * n + j] -= g * z[k * n + i];
                }
            }
        }
        d[i] = z[i * n + i];
        z[i * n + i] = 1.0;
        for j in 0..i {
            z[j * n + i] = 0.0;
            z[i * n + j] = 0.0;
        }
    }

    for i in 1..n {
        e[i - 1] = e[i];
    }
    e[n - 1] = 0.0;

    // 2) TQL2：隱式位移 QL 疊代求全部特徵值與正交特徵向量。
    for l in 0..n {
        let mut iter = 0;
        loop {
            let mut m = l;
            while m < n - 1 {
                let dd = d[m].abs() + d[m + 1].abs();
                if e[m].abs() + dd == dd {
                    break;
                }
                m += 1;
            }
            if m == l {
                break;
            }
            iter += 1;
            if iter > 80 {
                break;
            }
            let mut g = (d[l + 1] - d[l]) / (2.0 * e[l]);
            let mut r = g.hypot(1.0);
            g = d[m] - d[l] + e[l] / (g + if g >= 0.0 { r } else { -r });
            let mut s = 1.0;
            let mut c = 1.0;
            let mut p = 0.0;
            let mut deflated = false;
            for i in (l..m).rev() {
                let f = s * e[i];
                let b = c * e[i];
                r = f.hypot(g);
                e[i + 1] = r;
                if r == 0.0 {
                    d[i + 1] -= p;
                    e[m] = 0.0;
                    deflated = true;
                    break;
                }
                s = f / r;
                c = g / r;
                g = d[i + 1] - p;
                r = (d[i] - g) * s + 2.0 * c * b;
                p = s * r;
                d[i + 1] = g + p;
                g = c * r - b;
                for k in 0..n {
                    let fk = z[k * n + i + 1];
                    z[k * n + i + 1] = s * z[k * n + i] + c * fk;
                    z[k * n + i] = c * z[k * n + i] - s * fk;
                }
            }
            if !deflated {
                d[l] -= p;
                e[l] = g;
                e[m] = 0.0;
            }
        }
    }

    // 依特徵值升序排序，同步重排特徵向量欄，最後轉為欄連續 vecs[k * n + row]。
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| d[a].partial_cmp(&d[b]).unwrap());
    let d_sorted: Vec<f64> = order.iter().map(|&i| d[i]).collect();
    let mut vecs = vec![0.0; n * n];
    for (k, &old_col) in order.iter().enumerate() {
        for row in 0..n {
            vecs[k * n + row] = z[row * n + old_col];
        }
    }
    (d_sorted, vecs)
}

#[cfg(test)]
mod tests {
    use super::{symmetric_eigen, symmetric_eigen_full};
    use sim_core::traits::{BackendKind, SymmetricEigensolver};

    fn sample_matrix(n: usize) -> Vec<f64> {
        let mut a = vec![0.0; n * n];
        for r in 0..n {
            for c in 0..n {
                let v = 1.0 / (1.0 + (r + c) as f64) + if r == c { 2.0 } else { 0.0 };
                a[r * n + c] = v;
                a[c * n + r] = v;
            }
        }
        a
    }

    #[test]
    fn eigenvalue_and_full_paths_agree() {
        for n in [2usize, 3, 5, 8] {
            let a = sample_matrix(n);
            let vals = symmetric_eigen(&a, n);
            let (vals_full, _) = symmetric_eigen_full(&a, n);
            assert_eq!(vals.len(), n);
            for k in 0..n {
                assert!(
                    (vals[k] - vals_full[k]).abs() < 1.0e-12,
                    "n={n} k={k} mismatch: {} vs {}",
                    vals[k],
                    vals_full[k]
                );
            }
        }
    }

    #[test]
    fn solver_residuals_and_descriptor() {
        let n = 6usize;
        let a = sample_matrix(n);
        let solver = super::PureRustSymmetricEigensolver;
        let descriptor = solver.descriptor();
        assert_eq!(descriptor.backend, BackendKind::CpuReference);
        assert_eq!(descriptor.max_audit_abs_error, 1.0e-13);
        let (vals, vecs) = solver.solve_real_symmetric(n, &a).unwrap();
        for k in 0..n {
            if k + 1 < n {
                assert!(vals[k] <= vals[k + 1]);
            }
            let mut resid = 0.0;
            for row in 0..n {
                let mut ax = 0.0;
                for col in 0..n {
                    ax += a[row * n + col] * vecs[k * n + col];
                }
                let d = ax - vals[k] * vecs[k * n + row];
                resid += d * d;
            }
            assert!(resid.sqrt() < 1.0e-13, "residual too large");
        }
    }

    #[test]
    fn degenerate_sizes_are_supported() {
        assert!(symmetric_eigen(&[], 0).is_empty());
        assert!(symmetric_eigen_full(&[], 0).1.is_empty());
        assert_eq!(symmetric_eigen(&[2.5], 1), vec![2.5]);
        assert_eq!(symmetric_eigen_full(&[2.5], 1).1, vec![1.0]);
    }
}
