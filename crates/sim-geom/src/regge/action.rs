//! 對數邊長 `sigma_e = ln(ell_e)`、正交 `R^2` 作用量與 4-Pass Adjoint 精確梯度。
//!
//! 作用量（只對內域鉸鏈累計 EH 與 R²）：
//! `S = -kappa Σ_int l_h eps_h + gamma Σ_int l_h^2 eps_h^2 / V_h
//!      + lambda Σ_sigma V_sigma - mu Σ_sigma ln det G_sigma`。
//!
//! 梯度以四趟掃描取得（零漏項）：(1) 四面體累計二面角和與對偶體積；
//! (2) 內域邊算虧角、伴隨權重與對自身平方邊長的直接偏導；
//! (3) 四面體回填二面角／體積／行列式依賴；(4) 乘以 `2 s_e` 換回 `sigma` 座標。

use super::simplex::simplex_geom_and_derivs;
use super::{ReggeError, SimplicialComplex};
use std::f64::consts::PI;

/// 作用量參數（全部必須有限）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReggeActionParams {
    /// Einstein–Hilbert 係數 `kappa`。
    pub kappa_eh: f64,
    /// 正交 `R^2` 穩定通道係數 `gamma`。
    pub gamma_r2: f64,
    /// 體積項係數 `lambda`。
    pub lambda_vol: f64,
    /// 屏障項係數 `mu`（`-mu ln det G`）。
    pub mu_barrier: f64,
}

impl Default for ReggeActionParams {
    fn default() -> Self {
        Self {
            kappa_eh: 1.0,
            gamma_r2: 0.0,
            lambda_vol: 0.0,
            mu_barrier: 0.0,
        }
    }
}

impl ReggeActionParams {
    /// 參數是否全部有限。
    pub fn is_finite(&self) -> bool {
        self.kappa_eh.is_finite()
            && self.gamma_r2.is_finite()
            && self.lambda_vol.is_finite()
            && self.mu_barrier.is_finite()
    }
}

/// 一次作用量評估的完整輸出。
#[derive(Debug, Clone, PartialEq)]
pub struct ReggeEvaluation {
    /// Einstein–Hilbert 項。
    pub s_eh: f64,
    /// 正交 `R^2` 項。
    pub s_r2: f64,
    /// 體積項。
    pub s_vol: f64,
    /// 屏障項。
    pub s_barrier: f64,
    /// 總作用量。
    pub total: f64,
    /// 全部四面體體積和。
    pub total_volume: f64,
    /// 每條邊的虧角（邊界邊固定為 0）。
    pub deficits: Vec<f64>,
    /// 每條邊的對偶體積 `(1/6) Σ V_sigma`（含邊界邊）。
    pub dual_volumes: Vec<f64>,
    /// 內域鉸鏈虧角最大絕對值。
    pub max_abs_interior_deficit: f64,
    /// 全部四面體 `det G` 最小值。
    pub min_det_g: f64,
}

/// Kahan 補償求和（守恆量累加用；避免長迴圈的線性捨入漂移）。
#[derive(Clone, Copy, Default)]
struct Compensated {
    sum: f64,
    comp: f64,
}

impl Compensated {
    fn add(&mut self, value: f64) {
        let y = value - self.comp;
        let t = self.sum + y;
        self.comp = (t - self.sum) - y;
        self.sum = t;
    }

    fn value(&self) -> f64 {
        self.sum
    }
}

fn validate(
    complex: &SimplicialComplex,
    sigma: &[f64],
    params: &ReggeActionParams,
) -> Result<(), ReggeError> {
    if sigma.len() != complex.edges.len() {
        return Err(ReggeError::LengthCountMismatch {
            expected: complex.edges.len(),
            got: sigma.len(),
        });
    }
    for (edge, &value) in sigma.iter().enumerate() {
        if !value.is_finite() || value.abs() > 300.0 {
            return Err(ReggeError::NonFiniteLength { edge, sigma: value });
        }
    }
    if !params.is_finite() {
        return Err(ReggeError::InvalidParameter { what: "params" });
    }
    Ok(())
}

fn evaluate_impl(
    complex: &SimplicialComplex,
    sigma: &[f64],
    params: &ReggeActionParams,
    want_gradient: bool,
) -> Result<(ReggeEvaluation, Option<Vec<f64>>), ReggeError> {
    validate(complex, sigma, params)?;
    let num_edges = complex.edges.len();
    let s_edge: Vec<f64> = sigma.iter().map(|&x| (2.0 * x).exp()).collect();
    let len_edge: Vec<f64> = sigma.iter().map(|&x| x.exp()).collect();
    let mut theta = vec![0.0_f64; num_edges];
    let mut dual = vec![0.0_f64; num_edges];
    let mut s_vol_sum = Compensated::default();
    let mut s_barrier_sum = Compensated::default();
    let mut volume_sum = Compensated::default();
    let mut min_det_g = f64::INFINITY;
    let mut tet_geom = Vec::with_capacity(complex.tets.len());
    for (tid, te) in complex.tet_edges.iter().enumerate() {
        let mut s_tet = [0.0_f64; 6];
        for (k, &eid) in te.iter().enumerate() {
            s_tet[k] = s_edge[eid];
        }
        let (geom, derivs) = simplex_geom_and_derivs(s_tet).map_err(|err| match err {
            ReggeError::DegenerateSimplex { det_g, .. } => {
                ReggeError::DegenerateSimplex { tet: tid, det_g }
            }
            other => other,
        })?;
        let sixth = geom.volume / 6.0;
        for (k, &eid) in te.iter().enumerate() {
            theta[eid] += geom.dihedrals[k];
            dual[eid] += sixth;
        }
        s_vol_sum.add(params.lambda_vol * geom.volume);
        s_barrier_sum.add(-params.mu_barrier * geom.det_g.ln());
        volume_sum.add(geom.volume);
        if geom.det_g < min_det_g {
            min_det_g = geom.det_g;
        }
        tet_geom.push((geom, derivs));
    }
    let s_vol = s_vol_sum.value();
    let s_barrier = s_barrier_sum.value();
    let total_volume = volume_sum.value();
    let mut deficits = vec![0.0_f64; num_edges];
    let mut s_eh = 0.0;
    let mut s_r2 = 0.0;
    let mut max_abs_interior_deficit = 0.0;
    let mut w_eps = vec![0.0_f64; num_edges];
    let mut w_vol = vec![0.0_f64; num_edges];
    let mut grad_s = vec![0.0_f64; num_edges];
    for eid in 0..num_edges {
        if !complex.is_interior_edge[eid] {
            continue;
        }
        let deficit = 2.0 * PI - theta[eid];
        deficits[eid] = deficit;
        let l = len_edge[eid];
        let s = s_edge[eid];
        let v = dual[eid];
        if v <= 0.0 || !v.is_finite() {
            return Err(ReggeError::DegenerateSimplex { tet: 0, det_g: 0.0 });
        }
        s_eh -= params.kappa_eh * l * deficit;
        s_r2 += params.gamma_r2 * s * deficit * deficit / v;
        let abs_deficit = deficit.abs();
        if abs_deficit > max_abs_interior_deficit {
            max_abs_interior_deficit = abs_deficit;
        }
        if want_gradient {
            w_eps[eid] = -params.kappa_eh * l + params.gamma_r2 * 2.0 * s * deficit / v;
            w_vol[eid] = -params.gamma_r2 * s * deficit * deficit / (v * v);
            grad_s[eid] =
                -params.kappa_eh * deficit / (2.0 * l) + params.gamma_r2 * deficit * deficit / v;
        }
    }
    if want_gradient {
        for (tid, te) in complex.tet_edges.iter().enumerate() {
            let (_, derivs) = &tet_geom[tid];
            let mut wv_sum = 0.0;
            for &eid in te.iter() {
                wv_sum += w_vol[eid];
            }
            let tet_w_vol = params.lambda_vol + wv_sum / 6.0;
            for m in 0..6 {
                let mut acc =
                    tet_w_vol * derivs.d_vol_ds[m] - params.mu_barrier * derivs.d_ln_det_ds[m];
                for k in 0..6 {
                    acc -= w_eps[te[k]] * derivs.d_theta_ds[k][m];
                }
                grad_s[te[m]] += acc;
            }
        }
        for eid in 0..num_edges {
            grad_s[eid] *= 2.0 * s_edge[eid];
        }
    }
    let evaluation = ReggeEvaluation {
        s_eh,
        s_r2,
        s_vol,
        s_barrier,
        total: s_eh + s_r2 + s_vol + s_barrier,
        total_volume,
        deficits,
        dual_volumes: dual,
        max_abs_interior_deficit,
        min_det_g,
    };
    Ok((evaluation, if want_gradient { Some(grad_s) } else { None }))
}

/// 評估作用量（不含梯度）。
pub fn evaluate_action(
    complex: &SimplicialComplex,
    sigma: &[f64],
    params: &ReggeActionParams,
) -> Result<ReggeEvaluation, ReggeError> {
    Ok(evaluate_impl(complex, sigma, params, false)?.0)
}

/// 評估作用量與對 `sigma` 的精確解析梯度。
pub fn evaluate_action_and_gradient(
    complex: &SimplicialComplex,
    sigma: &[f64],
    params: &ReggeActionParams,
) -> Result<(ReggeEvaluation, Vec<f64>), ReggeError> {
    let (evaluation, grad) = evaluate_impl(complex, sigma, params, true)?;
    match grad {
        Some(gradient) => Ok((evaluation, gradient)),
        None => Err(ReggeError::InvalidParameter {
            what: "gradient path",
        }),
    }
}
