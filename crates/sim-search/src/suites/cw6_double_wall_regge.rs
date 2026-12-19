//! v0.7-W3 Wall 1：動態耦合雙牆自調 × Regge 反作用與離散 Csáki 診斷（純 Zone B）。
//!
//! Model 1A（5-cell 閉流形 S^3 × 兩能階雙牆）：`S_coupled(σ,R)=S_Regge[σ;λ_eff]+½k_w(R-R0)²+c_cas/R²`，
//! `λ_eff=λ0+Δε_-(ΔV,R,φ)`，`Δε_=ΔV/2-sqrt((ΔV/2)²+4t²cos²(φ/2))+2t cos(φ/2)`，`t=t0 e^{-R/ξ_w}`。
//! 全 10 邊自由，L-BFGS（m=8、two-loop recursion、Armijo 回溯）對 `x=[σ_0..σ_9,R]` 鬆弛至 max|grad|<1e-10。
//! `bare`：`λ_eff=λ0+ΔV`、`Δε=ΔV`、`dΔε/dR=0`、`p_L=1.0`（文件化約定）、`grad_R=k_w(R-R0)-2c/R³`。
//! `φ=π` 的 `cos(φ/2)` 以 `<1e-14` 門檻精確歸零；`ΔV=0,φ=π` 的 `p_L` 為 0/0，報 0.5（文件化約定）。
//!
//! Model 1B（真實 3D D6 雙牆腔 × 內稟 D6 Regge）：腔體以 `generate_e8_h3_lattice(r_box,0.80)` 經
//! `build_full_dec_complex` 建 K；2n×2n 雙牆 H 由 `backend.hermitian().solve_complex_hermitian` 精確解，
//! 一次得 ε_-、`p_L_gs`、`Z_harm`、精確 Hellmann–Feynman `∂ε_-/∂R`（符號已對中央 FD 驗證）。
//! **半徑偏離文件化**：規格 `r_box=5.5,r_int=3.5` 實測 `V_w=193`（2n=386）而非 ~135；`table2()` 預設採
//! `r_box=5.5,r_int=2.9`（`V_w=133`,2n=266，最接近規格 2n≈280/V_w≈135）；鎖可用更小腔體。
//!
//! `Z_harm`（`Λ_w=2.25`）：`dw` 列為雙牆 2n 譜 `Σ_{k=0}^{2n-1} exp(-(ω_k-ω_0)/Λ_w)`；`bare` 列為單牆 K 譜
//! `Σ_{k=0}^{n-1} exp(-(κ_k-κ_0)/Λ_w)`（ΔV 等量平移全譜故與 ΔV 無關）。
//! `Z_shift_pct`：`dw` 列=`100(Z_harm-Z_dw_ref)/Z_dw_ref`，`Z_dw_ref` 為同一雙牆算符（同 n、同 2n 譜）於
//! `(R=R0=2.0,ΔV=0,φ=0)` 之 `Z_harm`；`bare` 列=0.0。
//! `eta_resp`：`(R̄_L(ΔV)-R̄_L(0))/(R̄_L^bare(ΔV)-R̄_L(0))`，`R̄_L(0)` 取 `dw,ΔV=0,φ=0`；`bare` 列=1.0；
//! `ΔV=0` 的 dw 列分母為 0，報極限值 `p_L`/`p_L_gs`（文件化約定）。
//! 1B 聯合鬆弛：外層對 R 用割線法解 `grad_R=V_tot(σ*)dΔε/dR+k_w(R-R0)-2c/R³=0`，內層對 σ_deep 用全記憶
//! BFGS（等效 L-BFGS m=n，暖啟動逆 Hessian；深層 Hessian 條件數 ~6e5，m=8 L-BFGS 過慢）；包絡定理
//! 使最終 `grad_R` 精確。`bare` 模式 `λ_eff=λ0+ΔV`、`p_l_gs=1`、`Z_shift_pct=0`。

use crate::suites::common::{SuiteError, SuiteResult};
use sim_geom::regge::{
    evaluate_action, evaluate_action_and_gradient, ReggeActionParams, ReggeError, SimplicialComplex,
};
use std::f64::consts::PI;

/// 參數常數（1A/1B 共用 κ=1、γ_R²=1、μ_B=0.05；1A λ0=10、1B λ0=2；radion 與穿隧參數）。
pub const KAPPA: f64 = 1.0;
pub const GAMMA_R2: f64 = 1.0;
pub const MU_B: f64 = 0.05;
pub const LAMBDA0_5CELL: f64 = 10.0;
pub const LAMBDA0_D6: f64 = 2.0;
pub const R0: f64 = 2.0;
pub const K_W: f64 = 2.0;
pub const C_CAS: f64 = 1.0;
pub const T0: f64 = 2.0;
pub const XI_W: f64 = 1.5;
/// 諧振配分和能隙標度 Λ_w。
pub const LAMBDA_W: f64 = 2.25;
/// 1B 預設腔體半徑（V_w=133,2n=266）。
pub const R_BOX_D6: f64 = 5.5;
pub const R_INT_D6: f64 = 2.9;

pub(crate) fn to_suite(error: ReggeError) -> SuiteError {
    SuiteError::Numeric(format!("regge: {error}"))
}
pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Table 1 單列（Model 1A；`bare`/`dw_phi0`/`dw_phi_pi` × ΔV）。
#[derive(Debug, Clone)]
pub struct Table1Row {
    pub mode: &'static str,
    pub dv: f64,
    pub r_w_star: f64,
    pub lambda_eff: f64,
    pub p_l: f64,
    pub mean_sigma: f64,
    pub v_tot: f64,
    pub r_bar_l: f64,
    pub eta_resp: f64,
    pub grad_norm: f64,
}

/// Table 2 單列（Model 1B；`bare` 對照 ＋ `dw` × φ_AB）。
#[derive(Debug, Clone)]
pub struct Table2Row {
    pub mode: &'static str,
    pub dv: f64,
    pub phi_ab: f64,
    pub r_w_star: f64,
    pub p_l_gs: f64,
    pub z_harm: f64,
    pub z_shift_pct: f64,
    pub v_ratio: f64,
    pub r_bar_l: f64,
    pub eps_rms: f64,
    pub eta_resp: f64,
    pub grad_norm: f64,
}

// ---------------- Model 1A ----------------

/// 兩能階模型：回傳 `(Δε_-, p_L, dΔε_-/dR)`。
// Lean4-Anchor: E8Simulator.ReggeGeometry.two_wall_characteristic_identities
fn two_level(dv: f64, r: f64, phi: f64) -> (f64, f64, f64) {
    let t = T0 * (-r / XI_W).exp();
    let c0 = (0.5 * phi).cos().abs();
    let c = if c0 < 1.0e-14 { 0.0 } else { c0 };
    let (tc, half) = (t * c, 0.5 * dv);
    let rad = (half * half + 4.0 * tc * tc).sqrt();
    let dele = half - rad + 2.0 * tc;
    let p_l = if rad > 0.0 {
        0.5 * (1.0 - half / rad)
    } else {
        0.5
    };
    let ddr = if rad > 0.0 {
        4.0 * tc * tc / (XI_W * rad) - 2.0 * tc / XI_W
    } else {
        0.0
    };
    (dele, p_l, ddr)
}

fn five_cell_lambda(dv: f64, r: f64, phi: f64, bare: bool) -> (f64, f64, f64) {
    if bare {
        return (LAMBDA0_5CELL + dv, 1.0, 0.0);
    }
    let (dele, p_l, ddr) = two_level(dv, r, phi);
    (LAMBDA0_5CELL + dele, p_l, ddr)
}
pub(crate) fn regge_params(lambda_vol: f64) -> ReggeActionParams {
    ReggeActionParams {
        kappa_eh: KAPPA,
        gamma_r2: GAMMA_R2,
        lambda_vol,
        mu_barrier: MU_B,
    }
}
pub(crate) fn radion_grad(r: f64) -> f64 {
    K_W * (r - R0) - 2.0 * C_CAS / (r * r * r)
}
pub(crate) fn radion_root() -> f64 {
    let mut r = 2.1_f64;
    for _ in 0..60 {
        let step = radion_grad(r) / (K_W + 6.0 * C_CAS / (r * r * r * r));
        r -= step;
        if step.abs() < 1.0e-15 {
            break;
        }
    }
    r
}

/// `S_coupled(σ,R)` 與解析梯度 `[∂S/∂σ_0..∂S/∂σ_{E-1}, ∂S/∂R]`（Model 1A）。
pub fn five_cell_action_and_gradient(
    complex: &SimplicialComplex,
    sigma: &[f64],
    r: f64,
    dv: f64,
    phi: f64,
    bare: bool,
) -> SuiteResult<(f64, Vec<f64>)> {
    let (lambda_eff, _p_l, ddr) = five_cell_lambda(dv, r, phi, bare);
    let (evaluation, mut gradient) =
        evaluate_action_and_gradient(complex, sigma, &regge_params(lambda_eff))
            .map_err(to_suite)?;
    gradient.push(evaluation.total_volume * ddr + radion_grad(r));
    let total = evaluation.total + 0.5 * K_W * (r - R0) * (r - R0) + C_CAS / (r * r);
    Ok((total, gradient))
}

/// L-BFGS（m=8、two-loop recursion）＋ Armijo 回溯；回傳 `(x*, max|grad|)`。
fn lbfgs_minimize<F>(
    x0: Vec<f64>,
    eval: &mut F,
    max_iter: usize,
    gtol: f64,
) -> SuiteResult<(Vec<f64>, f64)>
where
    F: FnMut(&[f64]) -> SuiteResult<(f64, Vec<f64>)>,
{
    let mut x = x0;
    let (mut fv, mut g) = eval(&x)?;
    let (mut sh, mut yh, mut rh) = (
        Vec::<Vec<f64>>::new(),
        Vec::<Vec<f64>>::new(),
        Vec::<f64>::new(),
    );
    let m = 8usize;
    let mut it = 0usize;
    let mut gmax = g.iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
    while it < max_iter && gmax > gtol {
        let k = sh.len();
        let mut q = g.clone();
        let mut alpha = vec![0.0_f64; k];
        for i in (0..k).rev() {
            let a = rh[i] * dot(&sh[i], &q);
            alpha[i] = a;
            for (qj, yj) in q.iter_mut().zip(&yh[i]) {
                *qj -= a * yj;
            }
        }
        let mut r = if k > 0 {
            let (sy, yy) = (dot(&sh[k - 1], &yh[k - 1]), dot(&yh[k - 1], &yh[k - 1]));
            let gamma = if yy > 0.0 { sy / yy } else { 1.0 };
            q.iter().map(|v| gamma * v).collect::<Vec<f64>>()
        } else {
            q.clone()
        };
        for i in 0..k {
            let coeff = alpha[i] - rh[i] * dot(&yh[i], &r);
            for (rj, sj) in r.iter_mut().zip(&sh[i]) {
                *rj += coeff * sj;
            }
        }
        let mut d: Vec<f64> = r.iter().map(|v| -v).collect();
        let mut dg = dot(&d, &g);
        if dg >= 0.0 || !dg.is_finite() {
            sh.clear();
            yh.clear();
            rh.clear();
            d = g.iter().map(|v| -v).collect();
            dg = dot(&d, &g);
        }
        let mut step = 1.0_f64;
        let mut accepted = false;
        for _ in 0..60 {
            let xt: Vec<f64> = x.iter().zip(&d).map(|(a, b)| a + step * b).collect();
            if xt.iter().any(|v| !v.is_finite() || v.abs() > 20.0) {
                step *= 0.5;
                continue;
            }
            let Ok((ft, gt)) = eval(&xt) else {
                step *= 0.5;
                continue;
            };
            if ft <= fv + 1.0e-4 * step * dg + 1.0e-13 * (1.0 + fv.abs()) {
                let s: Vec<f64> = xt.iter().zip(&x).map(|(a, b)| a - b).collect();
                let y: Vec<f64> = gt.iter().zip(&g).map(|(a, b)| a - b).collect();
                let sy = dot(&s, &y);
                if sy > 1.0e-30 {
                    if sh.len() == m {
                        sh.remove(0);
                        yh.remove(0);
                        rh.remove(0);
                    }
                    sh.push(s);
                    yh.push(y);
                    rh.push(1.0 / sy);
                }
                x = xt;
                fv = ft;
                g = gt;
                accepted = true;
                break;
            }
            step *= 0.5;
        }
        if !accepted {
            if sh.is_empty() {
                break;
            }
            sh.clear();
            yh.clear();
            rh.clear();
            continue;
        }
        it += 1;
        gmax = g.iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
    }
    Ok((x, gmax))
}

struct FiveCellState {
    r_w_star: f64,
    lambda_eff: f64,
    p_l: f64,
    mean_sigma: f64,
    v_tot: f64,
    r_bar_l: f64,
    grad_norm: f64,
}

fn solve_five_cell(
    complex: &SimplicialComplex,
    dv: f64,
    phi: f64,
    bare: bool,
) -> SuiteResult<FiveCellState> {
    let n_edges = complex.num_edges();
    if n_edges == 0 {
        return Err(SuiteError::InvalidInput("empty complex".to_string()));
    }
    let mut x0 = complex.flat_sigma();
    x0.push(R0);
    let mut eval = |x: &[f64]| {
        five_cell_action_and_gradient(complex, &x[..n_edges], x[n_edges], dv, phi, bare)
    };
    let (x, grad_norm) = lbfgs_minimize(x0, &mut eval, 600, 1.0e-10)?;
    let (sigma, r_w_star) = (&x[..n_edges], x[n_edges]);
    let (lambda_eff, p_l, _ddr) = five_cell_lambda(dv, r_w_star, phi, bare);
    let evaluation =
        evaluate_action(complex, sigma, &regge_params(lambda_eff)).map_err(to_suite)?;
    let mean_sigma = sigma.iter().sum::<f64>() / n_edges as f64;
    let mut weighted = 0.0_f64;
    for (edge, &interior) in complex.is_interior_edge.iter().enumerate() {
        if interior {
            weighted += sigma[edge].exp() * evaluation.deficits[edge];
        }
    }
    let v_tot = evaluation.total_volume;
    let r_bar_l = if v_tot > 0.0 { weighted / v_tot } else { 0.0 };
    Ok(FiveCellState {
        r_w_star,
        lambda_eff,
        p_l,
        mean_sigma,
        v_tot,
        r_bar_l,
        grad_norm,
    })
}

/// Table 1：`mode ∈ {bare,dw_phi0,dw_phi_pi}` × 規格 7 個 ΔV（21 列）。
pub fn table1() -> SuiteResult<Vec<Table1Row>> {
    table1_for_dvs(&[-3.0, -1.5, -0.5, 0.0, 0.5, 1.5, 3.0])
}

/// Table 1 任意 ΔV 清單版本（鎖用 `&[-2.0,0.0,2.0]` 檢查 Csáki 不對稱）；η 參考取 ΔV=0 dw_phi0。
pub fn table1_for_dvs(dvs: &[f64]) -> SuiteResult<Vec<Table1Row>> {
    if dvs.iter().any(|v| !v.is_finite()) {
        return Err(SuiteError::InvalidInput("non-finite dv".to_string()));
    }
    let complex =
        SimplicialComplex::five_cell_s3(1.0).map_err(|e| SuiteError::Geometry(e.to_string()))?;
    let modes: [(&'static str, f64, bool); 3] = [
        ("bare", 0.0, true),
        ("dw_phi0", 0.0, false),
        ("dw_phi_pi", PI, false),
    ];
    let mut rows = Vec::new();
    for (mode, phi, bare) in modes {
        for &dv in dvs {
            let s = solve_five_cell(&complex, dv, phi, bare)?;
            rows.push(Table1Row {
                mode,
                dv,
                r_w_star: s.r_w_star,
                lambda_eff: s.lambda_eff,
                p_l: s.p_l,
                mean_sigma: s.mean_sigma,
                v_tot: s.v_tot,
                r_bar_l: s.r_bar_l,
                eta_resp: 0.0,
                grad_norm: s.grad_norm,
            });
        }
    }
    let ref_rbar = match rows
        .iter()
        .find(|r| r.mode == "dw_phi0" && r.dv.abs() < 1.0e-12)
    {
        Some(row) => row.r_bar_l,
        None => solve_five_cell(&complex, 0.0, 0.0, false)?.r_bar_l,
    };
    let bare_rbars: Vec<(f64, f64)> = rows
        .iter()
        .filter(|r| r.mode == "bare")
        .map(|r| (r.dv, r.r_bar_l))
        .collect();
    for row in rows.iter_mut() {
        if row.mode == "bare" {
            row.eta_resp = 1.0;
            continue;
        }
        let bare = bare_rbars
            .iter()
            .find(|(dv, _)| (dv - row.dv).abs() < 1.0e-12)
            .map(|(_, v)| *v)
            .unwrap_or(ref_rbar);
        let denom = bare - ref_rbar;
        row.eta_resp = if denom.abs() < 1.0e-12 {
            row.p_l
        } else {
            (row.r_bar_l - ref_rbar) / denom
        };
    }
    Ok(rows)
}

// ---------------- Model 1B ----------------

pub use super::cw6_double_wall_cavity::{
    build_d6_double_wall_cavity, d6_cavity_state, table2, table2_with_radii, D6Cavity,
    D6CavityState,
};
