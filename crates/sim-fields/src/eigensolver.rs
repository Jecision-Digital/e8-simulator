//! 純 Rust 複數厄米特徵值求解器（Zone A CpuReference 黃金參考核）。
//!
//! 逐行搬遷自母倉 Paper 5 唯一權威引擎（PO 裁決）：
//! `phase11/e8_stage0a_spectral_action_smoke.rs`
//! - `hermitian_eigen`：s0a:2174-2299（Paper 5 權威實作；L2 已驗證）
//! - `tqli`：s0a:646-707（複數隱式 QL，累積特徵向量）
//! - `eigen_residual / orthonormality_error`：s0a:2301-2326
//!
//! 演算法：Householder 么正相似化為複三對角（含對角相位旋轉）＋隱式位移 QL。
//! 契約（`sim_core::traits::HermitianEigensolver`）：
//! - 輸入矩陣 `matrix_re_im[row * n + col] = [re, im]`（row-major）
//! - 回傳升序特徵值 `Vec<f64>` 與**欄連續**特徵向量
//!   `vecs[k * n + row]`（第 k 支向量的第 row 分量）
//! - `BackendKind::CpuReference`、`max_audit_abs_error = 1e-13`
//!
//! 本模組零外部 crate；Householder／QL 的運算順序與母倉相同，不得重排。

use sim_core::traits::{BackendKind, HermitianEigensolver, SolverDescriptor};

use crate::dirac::{cabs, cadd, cconj, cmul, cnorm2, cpx, cscale, csub, Complex};

/// 求解器名稱（供差分審計溯源）。
pub const SOLVER_NAME: &str = "pure-rust-complex-householder-ql";

/// Zone A CpuReference 最大允許特徵值差分誤差上界（FP64 嚴格鎖定 1e-13）。
pub const MAX_AUDIT_ABS_ERROR: f64 = 1.0e-13;

/// 純 Rust 複數厄米特徵值求解器。
#[derive(Debug, Clone, Copy, Default)]
pub struct PureRustHermitianEigensolver;

impl PureRustHermitianEigensolver {
    /// 建構求解器（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

impl HermitianEigensolver for PureRustHermitianEigensolver {
    fn descriptor(&self) -> SolverDescriptor {
        SolverDescriptor {
            name: SOLVER_NAME,
            backend: BackendKind::CpuReference,
            max_audit_abs_error: MAX_AUDIT_ABS_ERROR,
        }
    }

    fn solve_complex_hermitian(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<(Vec<f64>, Vec<[f64; 2]>), &'static str> {
        if matrix_re_im.len() != n * n {
            return Err("matrix length must equal n * n");
        }
        if matrix_re_im
            .iter()
            .any(|entry| !entry[0].is_finite() || !entry[1].is_finite())
        {
            return Err("matrix contains a non-finite entry");
        }
        let (evals, evecs_row_major) = hermitian_eigen(matrix_re_im, n);
        // 轉為欄連續：vecs[k * n + row] = 第 k 支向量第 row 分量
        let mut vecs = vec![cpx(0.0, 0.0); n * n];
        for k in 0..n {
            for row in 0..n {
                vecs[k * n + row] = evecs_row_major[row * n + k];
            }
        }
        Ok((evals, vecs))
    }
}

/// 複數隱式位移 QL 疊代，旋轉累積進 `z`（row-major n x n）。
///
/// 母倉 s0a:646-707 逐行搬遷；`e[0]` 入口前準備、`e[n-1]=0` 結尾相同。
/// `zn = 0` 時只求特徵值（本 crate 只用 `zn = n`）。
fn tqli(d: &mut [f64], e: &mut [f64], n: usize, z: &mut [Complex], zn: usize) {
    if n == 0 {
        return;
    }
    for i in 1..n {
        e[i - 1] = e[i];
    }
    e[n - 1] = 0.0;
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
            if iter > 120 {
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
                if zn > 0 {
                    for k in 0..zn {
                        let a = z[i * n + k];
                        let bv = z[(i + 1) * n + k];
                        z[i * n + k] = csub(cscale(a, c), cscale(bv, s));
                        z[(i + 1) * n + k] = cadd(cscale(a, s), cscale(bv, c));
                    }
                }
            }
            if !deflated {
                d[l] -= p;
                e[l] = g;
                e[m] = 0.0;
            }
        }
    }
}

/// 完整特徵分解（母倉 s0a:2174-2299 逐行搬遷）。
///
/// 回傳 `(升序特徵值, 特徵向量)`；特徵向量為 row-major n x n：
/// 第 j 支向量第 i 分量 = `evecs[i * n + j]`（母倉原始佈局）。
/// 對外請用 `PureRustHermitianEigensolver` 取得欄連續佈局。
pub fn hermitian_eigen(a: &[Complex], n: usize) -> (Vec<f64>, Vec<Complex>) {
    if n == 0 {
        return (vec![], vec![]);
    }
    if n == 1 {
        return (vec![a[0][0]], vec![cpx(1.0, 0.0)]);
    }
    assert_eq!(a.len(), n * n, "hermitian_eigen: matrix length mismatch");
    let mut m = a.to_vec();
    let mut q = vec![cpx(0.0, 0.0); n * n];
    for i in 0..n {
        q[i * n + i] = cpx(1.0, 0.0);
    }

    // ---- Householder 化為複三對角 ----
    for k in 0..(n - 2) {
        let mlen = n - k - 1;
        let mut nrm2 = 0.0_f64;
        for i in 0..mlen {
            nrm2 += cnorm2(m[(k + 1 + i) * n + k]);
        }
        let nrm = nrm2.sqrt();
        if nrm < 1e-300 {
            continue;
        }
        let x0 = m[(k + 1) * n + k];
        let phase = if cabs(x0) > 0.0 {
            cscale(x0, 1.0 / cabs(x0))
        } else {
            cpx(-1.0, 0.0)
        };
        let alpha = cscale(phase, -nrm);
        let mut v = vec![cpx(0.0, 0.0); mlen];
        for i in 0..mlen {
            v[i] = m[(k + 1 + i) * n + k];
        }
        v[0] = csub(v[0], alpha);
        let mut vv = 0.0_f64;
        for item in &v {
            vv += cnorm2(*item);
        }
        if vv < 1e-300 {
            continue;
        }
        let tau = 2.0 / vv;

        // trailing block B <- H B H, H = 1 - tau v v^dag
        let mut tmp = vec![cpx(0.0, 0.0); mlen];
        for i in 0..mlen {
            let mut s = cpx(0.0, 0.0);
            for j in 0..mlen {
                s = cadd(s, cmul(m[(k + 1 + i) * n + (k + 1 + j)], v[j]));
            }
            tmp[i] = s;
        }
        let mut s = cpx(0.0, 0.0);
        for i in 0..mlen {
            s = cadd(s, cmul(cconj(v[i]), tmp[i]));
        }
        let tau2s = cscale(s, tau * tau);
        for i in 0..mlen {
            for j in 0..mlen {
                let idx = (k + 1 + i) * n + (k + 1 + j);
                let vt = cmul(v[i], cconj(tmp[j]));
                let tv = cmul(tmp[i], cconj(v[j]));
                let vvij = cmul(cmul(v[i], cconj(v[j])), tau2s);
                m[idx] = cadd(csub(m[idx], cscale(cadd(vt, tv), tau)), vvij);
            }
        }
        // 對 roundoff 強制 trailing block 精確厄米
        for i in 0..mlen {
            let di = m[(k + 1 + i) * n + (k + 1 + i)];
            m[(k + 1 + i) * n + (k + 1 + i)] = cpx(di[0], 0.0);
            for j in (i + 1)..mlen {
                let aij = m[(k + 1 + i) * n + (k + 1 + j)];
                let aji = m[(k + 1 + j) * n + (k + 1 + i)];
                let sym = cpx(0.5 * (aij[0] + aji[0]), 0.5 * (aij[1] - aji[1]));
                m[(k + 1 + i) * n + (k + 1 + j)] = sym;
                m[(k + 1 + j) * n + (k + 1 + i)] = cconj(sym);
            }
        }
        // transformed column and row
        m[(k + 1) * n + k] = alpha;
        m[k * n + (k + 1)] = cconj(alpha);
        for i in 1..mlen {
            m[(k + 1 + i) * n + k] = cpx(0.0, 0.0);
            m[k * n + (k + 1 + i)] = cpx(0.0, 0.0);
        }
        // 累積 Q <- Q H
        for i in 0..n {
            let mut dot = cpx(0.0, 0.0);
            for j in 0..mlen {
                dot = cadd(dot, cmul(q[i * n + k + 1 + j], v[j]));
            }
            let dot_tau = cscale(dot, tau);
            for j in 0..mlen {
                q[i * n + k + 1 + j] = csub(q[i * n + k + 1 + j], cmul(dot_tau, cconj(v[j])));
            }
        }
    }

    // ---- 取出實對稱三對角與相位旋轉 ----
    let mut d = vec![0.0_f64; n];
    let mut e = vec![0.0_f64; n]; // tqli 慣例：e[i] 為 (i-1, i) 次對角
    let mut psi = vec![0.0_f64; n];
    for i in 0..n {
        d[i] = m[i * n + i][0];
    }
    for i in 0..(n - 1) {
        let ec = m[(i + 1) * n + i];
        e[i + 1] = cabs(ec);
        psi[i + 1] = psi[i] - ec[1].atan2(ec[0]);
    }

    // ---- 隱式 QL（複數特徵向量累積）----
    let mut z = vec![cpx(0.0, 0.0); n * n];
    for i in 0..n {
        z[i * n + i] = cpx(1.0, 0.0);
    }
    tqli(&mut d, &mut e, n, &mut z, n);

    // ---- 還原對角相位：W' 第 k 欄乘 exp(-i psi[k]) ----
    for j in 0..n {
        for k in 0..n {
            let x = z[j * n + k];
            let ph = -psi[k];
            let (cs, sn) = (ph.cos(), ph.sin());
            z[j * n + k] = cpx(x[0] * cs - x[1] * sn, x[0] * sn + x[1] * cs);
        }
    }
    // V = Q W'：v[i][j] = Σ_k q[i][k] * z[j][k]
    let mut v = vec![cpx(0.0, 0.0); n * n];
    for j in 0..n {
        for i in 0..n {
            let mut acc = cpx(0.0, 0.0);
            for k in 0..n {
                acc = cadd(acc, cmul(q[i * n + k], z[j * n + k]));
            }
            v[i * n + j] = acc;
        }
    }

    // ---- 特徵值升序並同步重排欄 ----
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a_i, &b_i| d[a_i].partial_cmp(&d[b_i]).unwrap());
    let mut evals = vec![0.0_f64; n];
    let mut evecs = vec![cpx(0.0, 0.0); n * n];
    for (new_j, &old_j) in idx.iter().enumerate() {
        evals[new_j] = d[old_j];
        for i in 0..n {
            evecs[i * n + new_j] = v[i * n + old_j];
        }
    }
    (evals, evecs)
}

/// `|| H V - V diag(λ) ||_F / || H ||_F`（母倉 s0a:2301-2311；`vecs` 欄連續）。
pub fn eigen_residual(h: &[Complex], vals: &[f64], vecs: &[Complex], n: usize) -> f64 {
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for row in 0..n {
        for col in 0..n {
            den += cnorm2(h[row * n + col]);
        }
    }
    for k in 0..n {
        for row in 0..n {
            let mut ax = cpx(0.0, 0.0);
            for col in 0..n {
                ax = cadd(ax, cmul(h[row * n + col], vecs[k * n + col]));
            }
            let diff = csub(ax, cscale(vecs[k * n + row], vals[k]));
            num += cnorm2(diff);
        }
    }
    num.sqrt() / den.sqrt().max(1e-300)
}

/// `|| V† V - 1 ||_max`（母倉 s0a:2313-2326；`vecs` 欄連續）。
pub fn orthonormality_error(vecs: &[Complex], n: usize) -> f64 {
    let mut maxerr = 0.0_f64;
    for i in 0..n {
        for j in i..n {
            let mut s = cpx(0.0, 0.0);
            for k in 0..n {
                s = cadd(s, cmul(cconj(vecs[i * n + k]), vecs[j * n + k]));
            }
            let target = if i == j { 1.0 } else { 0.0 };
            let err = (s[0] - target).abs().max(s[1].abs());
            if err > maxerr {
                maxerr = err;
            }
        }
    }
    maxerr
}
