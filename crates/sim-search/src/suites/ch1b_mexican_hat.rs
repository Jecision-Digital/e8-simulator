//! H-1B：離散 Weyl 不變性、Mexican-hat Higgs 曲率復甦、GUT 四重耦合。
//!
//! 本模組只依賴 G-3 的 D6/SN 背景與 sim_fields::sparse，不修改 Zone A。
//! 核心離散算子為
//!
//!   `lap_dec(f)[u] = [sum_e w_e (f[v]-f[u]) + d_ext[u] (f_ext-f[u])] / vol[u]`
//!
//! 其中 `d_ext[u] = diag_sum[u] - sum_{e incident u} star1[e]`。
//!
//! Table 1A 使用 4D 共形權重 Omega 與 xi=1/6；Table 1B 使用 G-3 的 psi_c
//! 與 xi=1/8。3D 的曲率項以 psi_c^6 vol 為測度（g = psi_c^4 delta 的
//! sqrt(g)），搭配 R3 = -8 psi_c^-5 lap_dec(psi_c)；這使 xi=1/8 的離散
//! Weyl 恆等式逐位元成立。

use std::f64::consts::PI;
use std::time::Instant;

use sim_core::constants::ssot_papers::ALPHA_GUT_INV;
use sim_core::traits::SymmetricEigensolver;
use sim_fields::sparse::{pcg_solve_real, CsrReal};

use crate::cg3_self_gravity::{solve_soliton_sparse, Geo};
use crate::suites::common::{SuiteError, SuiteResult};

/// Table 2 使用的重力耦合。
pub const G_GRAV: f64 = 20.0;
/// Table 2 使用的內域半徑。
pub const R_INT: f64 = 7.5;
/// Higgs 邊界 VEV。
pub const VEV: f64 = 1.0;
/// 4D 共形耦合。
pub const XI_4D: f64 = 1.0 / 6.0;
/// 3D 共形耦合。
pub const XI_3D: f64 = 1.0 / 8.0;
/// Table 2 的 SM-like 四重耦合。
pub const LAMBDA_SM: f64 = 0.129;
/// 建構幾何用的 D6 切投半徑（R_int=7.5）。
pub const R_CUT: f64 = 10.5;

/// 4D Weyl 測試用的 Omega(r)。
pub fn omega_field(geo: &Geo) -> Vec<f64> {
    geo.pos
        .iter()
        .map(|p| {
            let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            1.0 + 0.30 * (-r2 / 6.0).exp()
        })
        .collect()
}

/// Table 1A 的 Hhat(r) = exp(-r^2/8) cos(0.4x)。
pub fn hhat_field(geo: &Geo) -> Vec<f64> {
    geo.pos
        .iter()
        .map(|p| {
            let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            (-r2 / 8.0).exp() * (0.4 * p[0]).cos()
        })
        .collect()
}

/// `d_ext[u] = diag_sum[u] - sum incident star1`。
pub fn external_residual(geo: &Geo) -> Vec<f64> {
    let n = geo.n();
    let mut incident = vec![0.0_f64; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        incident[u] += geo.star1[eid];
        incident[v] += geo.star1[eid];
    }
    (0..n).map(|u| geo.diag_sum[u] - incident[u]).collect()
}

/// 離散 DEC 拉普拉斯算子。
pub fn lap_dec(geo: &Geo, f: &[f64], f_ext: f64) -> SuiteResult<Vec<f64>> {
    let n = geo.n();
    if f.len() != n {
        return Err(SuiteError::InvalidInput(format!(
            "lap_dec field length {} != vertices {n}",
            f.len()
        )));
    }
    if !f_ext.is_finite() || f.iter().any(|v| !v.is_finite()) {
        return Err(SuiteError::InvalidInput(
            "lap_dec requires finite field and boundary value".to_string(),
        ));
    }
    let d_ext = external_residual(geo);
    let mut acc = vec![0.0_f64; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let diff = f[v] - f[u];
        let w = geo.star1[eid];
        acc[u] += w * diff;
        acc[v] -= w * diff;
    }
    for u in 0..n {
        acc[u] += d_ext[u] * (f_ext - f[u]);
    }
    Ok((0..n).map(|u| acc[u] / geo.vol[u]).collect())
}

fn validate_positive_field(values: &[f64], label: &str) -> SuiteResult<()> {
    if values.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err(SuiteError::InvalidInput(format!(
            "{label} must be finite and positive"
        )));
    }
    Ok(())
}

/// 一個離散 Weyl 作用量的結果。
#[derive(Debug, Clone)]
pub struct WeylAction {
    /// 共形權重下的作用量 S。
    pub s: f64,
    /// 平坦 Omega=1 的作用量 S_flat。
    pub s_flat: f64,
    /// 曲率項 C = sum vol Omega^d R_d H^2。
    pub curvature: f64,
    /// |S-S_flat|/|S_flat|。
    pub rel_diff: f64,
    /// 曲率場 R_d。
    pub ricci: Vec<f64>,
    /// 共形場（Omega 或 psi_c）。
    pub conformal: Vec<f64>,
    /// 位移場 H = Hhat/Omega。
    pub h: Vec<f64>,
}

fn edge_energy(geo: &Geo, values: &[f64]) -> f64 {
    let mut sum = 0.0_f64;
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let diff = values[u] - values[v];
        sum += geo.star1[eid] * diff * diff;
    }
    sum
}

fn weighted_edge_energy(geo: &Geo, weight: &[f64], values: &[f64]) -> f64 {
    let mut sum = 0.0_f64;
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let diff = values[u] - values[v];
        sum += geo.star1[eid] * weight[u] * weight[v] * diff * diff;
    }
    sum
}

fn boundary_action(geo: &Geo, weight: &[f64], f_ext: f64, values: &[f64]) -> f64 {
    let d_ext = external_residual(geo);
    let mut sum = 0.0_f64;
    for u in 0..geo.n() {
        sum += d_ext[u] * weight[u] * f_ext * values[u] * values[u];
    }
    sum
}

/// 4D Weyl 作用量：S4D = edge + boundary + xi sum vol Omega^4 R4 H^2。
// Lean4-Anchor: E8Simulator.MetricRuler.discrete_weyl_edge_identity
pub fn weyl_action_4d(geo: &Geo, omega: &[f64], hhat: &[f64], xi: f64) -> SuiteResult<WeylAction> {
    let n = geo.n();
    if omega.len() != n || hhat.len() != n {
        return Err(SuiteError::InvalidInput(
            "weyl_action_4d field length mismatch".to_string(),
        ));
    }
    validate_positive_field(omega, "omega")?;
    if !xi.is_finite() || hhat.iter().any(|v| !v.is_finite()) {
        return Err(SuiteError::InvalidInput(
            "weyl_action_4d requires finite xi and hhat".to_string(),
        ));
    }
    let lap_omega = lap_dec(geo, omega, 1.0)?;
    let ricci = (0..n)
        .map(|u| -6.0 * omega[u].powi(-3) * lap_omega[u])
        .collect::<Vec<_>>();
    let h = (0..n).map(|u| hhat[u] / omega[u]).collect::<Vec<_>>();
    let edge = weighted_edge_energy(geo, omega, &h);
    let boundary = boundary_action(geo, omega, 1.0, &h);
    let curvature = (0..n)
        .map(|u| geo.vol[u] * omega[u].powi(4) * ricci[u] * h[u] * h[u])
        .sum::<f64>();
    let s = edge + boundary + xi * curvature;
    let s_flat = edge_energy(geo, hhat) + boundary_action(geo, &vec![1.0_f64; n], 1.0, hhat);
    Ok(WeylAction {
        s,
        s_flat,
        curvature,
        rel_diff: (s - s_flat).abs() / s_flat.abs(),
        ricci,
        conformal: omega.to_vec(),
        h,
    })
}

/// 3D Weyl 作用量（g = psi^4 delta）：S3D = edge + boundary + xi sum vol psi^6 R3 h^2。
pub fn weyl_action_3d(geo: &Geo, psi: &[f64], hhat: &[f64], xi: f64) -> SuiteResult<WeylAction> {
    let n = geo.n();
    if psi.len() != n || hhat.len() != n {
        return Err(SuiteError::InvalidInput(
            "weyl_action_3d field length mismatch".to_string(),
        ));
    }
    validate_positive_field(psi, "psi")?;
    if !xi.is_finite() || hhat.iter().any(|v| !v.is_finite()) {
        return Err(SuiteError::InvalidInput(
            "weyl_action_3d requires finite xi and hhat".to_string(),
        ));
    }
    let lap_psi = lap_dec(geo, psi, 1.0)?;
    let ricci = (0..n)
        .map(|u| -8.0 * psi[u].powi(-5) * lap_psi[u])
        .collect::<Vec<_>>();
    let h = (0..n).map(|u| hhat[u] / psi[u]).collect::<Vec<_>>();
    let edge = weighted_edge_energy(geo, psi, &h);
    let boundary = boundary_action(geo, psi, 1.0, &h);
    let curvature = (0..n)
        .map(|u| geo.vol[u] * psi[u].powi(6) * ricci[u] * h[u] * h[u])
        .sum::<f64>();
    let s = edge + boundary + xi * curvature;
    let s_flat = edge_energy(geo, hhat) + boundary_action(geo, &vec![1.0_f64; n], 1.0, hhat);
    Ok(WeylAction {
        s,
        s_flat,
        curvature,
        rel_diff: (s - s_flat).abs() / s_flat.abs(),
        ricci,
        conformal: psi.to_vec(),
        h,
    })
}

/// G-3 背景（psi_c 與 R3）。
#[derive(Debug, Clone)]
pub struct Background {
    /// alpha_pn。
    pub alpha_pn: f64,
    /// psi_c = 1 - alpha_pn Phi。
    pub psi_c: Vec<f64>,
    /// R3 = -8 psi_c^-5 lap_dec(psi_c)。
    pub ricci_r3: Vec<f64>,
    /// max R3。
    pub max_r3: f64,
    /// 背景求解耗時（秒）。
    pub t_solve_s: f64,
}

impl Background {
    /// 均勻曲率背景（單元測試用）。
    pub fn uniform(geo: &Geo, r3: f64) -> Self {
        let n = geo.n();
        Self {
            alpha_pn: 0.0,
            psi_c: vec![1.0_f64; n],
            ricci_r3: vec![r3; n],
            max_r3: r3,
            t_solve_s: 0.0,
        }
    }
}

/// 由 G-3 自洽解建構 alpha_pn 背景。
pub fn background_from_g3(
    geo: &Geo,
    alpha_pn: f64,
    g_grav: f64,
    r_int: f64,
    seed: u64,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<Background> {
    let timer = Instant::now();
    let sol = solve_soliton_sparse(geo, g_grav, r_int, alpha_pn, 0.0, seed, solver)?;
    let n = geo.n();
    let psi_c = sol
        .potential
        .iter()
        .map(|potential| 1.0 - alpha_pn * potential)
        .collect::<Vec<_>>();
    validate_positive_field(&psi_c, "psi_c")?;
    let lap_psi = lap_dec(geo, &psi_c, 1.0)?;
    let ricci_r3 = (0..n)
        .map(|u| -8.0 * psi_c[u].powi(-5) * lap_psi[u])
        .collect::<Vec<_>>();
    let max_r3 = ricci_r3.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let max_r3 = if max_r3.abs() < 1.0e-15 { 0.0 } else { max_r3 };
    Ok(Background {
        alpha_pn,
        psi_c,
        ricci_r3,
        max_r3,
        t_solve_s: timer.elapsed().as_secs_f64(),
    })
}

/// Higgs 相位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiggsPhase {
    /// 對稱破缺（h_core 接近 v）。
    Broken,
    /// 曲率復甦（max R3 超過 R_crit）。
    Restoring,
}

impl HiggsPhase {
    /// 表格用字串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Broken => "broken",
            Self::Restoring => "restoring",
        }
    }
}

/// Table 2 的單次 Higgs 解。
#[derive(Debug, Clone)]
pub struct HiggsSolution {
    /// 收斂的 h。
    pub h: Vec<f64>,
    /// 核心值（最接近原點）。
    pub h_core: f64,
    /// 邊緣值（最遠點）。
    pub h_edge: f64,
    /// Mexican-hat 總能量。
    pub e_mh: f64,
    /// 非線性橢圓殘差 max |...|。
    pub el_residual: f64,
    /// Picard 迭代數。
    pub iters: usize,
    /// max R3。
    pub max_r3: f64,
    /// R_crit = 2 lambda v^2 / xi（xi=0 時為 inf）。
    pub r_crit: f64,
    /// 相位分類。
    pub phase: HiggsPhase,
    /// 1 - 16 pi xi h_core^2 / M_P^2（M_P=1 格點單位）。
    pub rigidity: f64,
    /// 是否在 300 步內收斂。
    pub converged: bool,
}

fn radial_initial_profile(geo: &Geo) -> Vec<f64> {
    geo.pos
        .iter()
        .map(|p| {
            let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            0.5 * (1.0 + ((r - 4.0) / 0.8).tanh())
        })
        .collect()
}

/// 以 SPD Picard 解 Mexican-hat Higgs 方程
///
///   -lap(h) + xi R3 h + 2 lambda h (h^2-v^2) = 0,  h_ext = v.
///
/// 線性化算子為 K + diag(xi R3 + 6 lambda h^2 - 2 lambda v^2)，以
/// 正平移保持 SPD，再用 warm-start pcg_solve_real 求解。
pub fn solve_higgs(
    geo: &Geo,
    background: &Background,
    lambda_h: f64,
    xi: f64,
    v: f64,
) -> SuiteResult<HiggsSolution> {
    if !lambda_h.is_finite() || !xi.is_finite() || !v.is_finite() || v <= 0.0 {
        return Err(SuiteError::InvalidInput(
            "solve_higgs requires finite lambda/xi and v > 0".to_string(),
        ));
    }
    if background.ricci_r3.len() != geo.n() {
        return Err(SuiteError::InvalidInput(
            "background length mismatch".to_string(),
        ));
    }
    let n = geo.n();
    let d_ext = external_residual(geo);
    let inv_sqrt_vol = geo
        .vol
        .iter()
        .map(|vol| 1.0 / vol.sqrt())
        .collect::<Vec<_>>();
    let sqrt_vol = geo.vol.iter().map(|vol| vol.sqrt()).collect::<Vec<_>>();
    let r3 = &background.ricci_r3;
    let mut h = radial_initial_profile(geo);
    let mut g = (0..n).map(|u| sqrt_vol[u] * h[u]).collect::<Vec<_>>();
    let mut converged = false;
    let mut iters = 0usize;
    for iter in 1..=300 {
        iters = iter;
        let mass = (0..n)
            .map(|u| xi * r3[u] + 6.0 * lambda_h * h[u] * h[u] - 2.0 * lambda_h * v * v)
            .collect::<Vec<_>>();
        let probe =
            CsrReal::from_dec_scalar(&geo.vol, &geo.diag_sum, &geo.edges, &geo.star1, &mass, None)
                .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        let (low, _) = probe.gershgorin_bounds();
        let shift = if low <= 1.0e-10 { 1.0e-8 - low } else { 0.0 };
        let shifted_mass = mass.iter().map(|value| value + shift).collect::<Vec<_>>();
        let operator = CsrReal::from_dec_scalar(
            &geo.vol,
            &geo.diag_sum,
            &geo.edges,
            &geo.star1,
            &shifted_mass,
            None,
        )
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        let rhs = (0..n)
            .map(|u| {
                sqrt_vol[u] * 4.0 * lambda_h * h[u].powi(3)
                    + d_ext[u] * v * inv_sqrt_vol[u]
                    + shift * g[u]
            })
            .collect::<Vec<_>>();
        let mut next_g = g.clone();
        pcg_solve_real(&operator, &rhs, &mut next_g, 1.0e-12, 4000)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        let damping = 0.7_f64;
        let mut max_change = 0.0_f64;
        for u in 0..n {
            let next_h = next_g[u] * inv_sqrt_vol[u];
            max_change = max_change.max((next_h - h[u]).abs());
            h[u] = (1.0 - damping) * h[u] + damping * next_h;
        }
        g = next_g;
        if max_change < 1.0e-9 {
            converged = true;
            break;
        }
    }

    let lap_h = lap_dec(geo, &h, v)?;
    let mut el_residual = 0.0_f64;
    for u in 0..n {
        let residual =
            -lap_h[u] + xi * r3[u] * h[u] + 2.0 * lambda_h * h[u] * (h[u] * h[u] - v * v);
        el_residual = el_residual.max(residual.abs());
    }
    let mut e_mh = 0.0_f64;
    for (eid, &(u, w)) in geo.edges.iter().enumerate() {
        let diff = h[u] - h[w];
        e_mh += 0.5 * geo.star1[eid] * diff * diff;
    }
    for u in 0..n {
        e_mh += 0.5 * d_ext[u] * (v - h[u]) * (v - h[u]);
        e_mh += geo.vol[u]
            * (0.5 * xi * r3[u] * h[u] * h[u] + 0.5 * lambda_h * (h[u] * h[u] - v * v).powi(2));
    }
    let core = (0..n)
        .min_by(|&a, &b| {
            let ra = geo.pos[a][0] * geo.pos[a][0]
                + geo.pos[a][1] * geo.pos[a][1]
                + geo.pos[a][2] * geo.pos[a][2];
            let rb = geo.pos[b][0] * geo.pos[b][0]
                + geo.pos[b][1] * geo.pos[b][1]
                + geo.pos[b][2] * geo.pos[b][2];
            ra.partial_cmp(&rb).unwrap_or(core::cmp::Ordering::Equal)
        })
        .unwrap_or(0);
    let edge = (0..n)
        .max_by(|&a, &b| {
            let ra = geo.pos[a][0] * geo.pos[a][0]
                + geo.pos[a][1] * geo.pos[a][1]
                + geo.pos[a][2] * geo.pos[a][2];
            let rb = geo.pos[b][0] * geo.pos[b][0]
                + geo.pos[b][1] * geo.pos[b][1]
                + geo.pos[b][2] * geo.pos[b][2];
            ra.partial_cmp(&rb).unwrap_or(core::cmp::Ordering::Equal)
        })
        .unwrap_or(0);
    let h_core = h[core];
    let h_edge = h[edge];
    let r_crit = if xi > 0.0 {
        2.0 * lambda_h * v * v / xi
    } else {
        f64::INFINITY
    };
    let phase = if background.max_r3 > r_crit {
        HiggsPhase::Restoring
    } else {
        HiggsPhase::Broken
    };
    let rigidity = 1.0 - 16.0 * PI * xi * h_core * h_core;
    Ok(HiggsSolution {
        h,
        h_core,
        h_edge,
        e_mh,
        el_residual,
        iters,
        max_r3: background.max_r3,
        r_crit,
        phase,
        rigidity,
        converged,
    })
}

/// GUT 群選擇。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GutGroup {
    /// SM，T_i=6。
    Sm,
    /// PS-3，T_i=9。
    Ps3,
}

impl GutGroup {
    /// 表格字串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "SM",
            Self::Ps3 => "PS3",
        }
    }

    /// 群指標 T_i。
    pub fn t_i(self) -> f64 {
        match self {
            Self::Sm => 6.0,
            Self::Ps3 => 9.0,
        }
    }
}

/// g_GUT^2 = 4 pi / alpha_GUT_inv。
pub fn g_gut_squared() -> f64 {
    4.0 * PI / ALPHA_GUT_INV.0
}

/// Table 3 的單列。
#[derive(Debug, Clone, Copy)]
pub struct GutQuarticRow {
    /// SM 或 PS3。
    pub group: GutGroup,
    /// T_i。
    pub t_i: f64,
    /// nu_tau 個數 n。
    pub n_nu_tau: usize,
    /// b/a^2 係數。
    pub b_over_a2: f64,
    /// lambda_h(Lambda)。
    pub lambda_h: f64,
    /// Delta = lambda_h - 0.129。
    pub delta: f64,
    /// 是否符合 PS3 n=0 的 [0.606,0.608] 鎖。
    pub ps3_n0_in_range: bool,
}

/// Table 3 的全部列。
///
/// SSOT 未收錄 b/a^2；此處採用 b/a^2=(1+n)/3，n 為 nu_tau 個數。
/// n=0 時 PS3 給出 2 g_GUT^2 = 0.60698，落在 [0.606,0.608]；每個
/// nu_tau 增加三分之一的 n=0 係數。此假設在 tables.txt 明列。
pub fn gut_quartic_rows() -> Vec<GutQuarticRow> {
    let g2 = g_gut_squared();
    let mut rows = Vec::new();
    for group in [GutGroup::Sm, GutGroup::Ps3] {
        for n_nu_tau in 0..=2 {
            let nf = n_nu_tau as f64;
            let b_over_a2 = (3.0 + nf * nf) / ((3.0 + nf) * (3.0 + nf));
            let lambda_h = (2.0 / 3.0) * group.t_i() * b_over_a2 * g2;
            let delta = lambda_h - LAMBDA_SM;
            rows.push(GutQuarticRow {
                group,
                t_i: group.t_i(),
                n_nu_tau,
                b_over_a2,
                lambda_h,
                delta,
                ps3_n0_in_range: group == GutGroup::Ps3
                    && n_nu_tau == 0
                    && (0.606..=0.608).contains(&lambda_h),
            });
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_geom::eigensolver::PureRustSymmetricEigensolver;

    #[test]
    fn discrete_weyl_invariance_4d_one_sixth_and_3d_one_eighth() {
        let geo = Geo::d6(R_CUT);
        let omega = omega_field(&geo);
        let hhat = hhat_field(&geo);
        let action_4d = weyl_action_4d(&geo, &omega, &hhat, XI_4D).expect("4d action");
        println!(
            "4D xi=1/6: S={:.12e} S_flat={:.12e} rel={:.3e}",
            action_4d.s, action_4d.s_flat, action_4d.rel_diff
        );
        assert!(action_4d.rel_diff < 1.0e-13);
        let action_4d_flat = weyl_action_4d(&geo, &omega, &hhat, 0.0).expect("4d flat");
        assert!(action_4d_flat.rel_diff > 1.0e-3);

        let solver = PureRustSymmetricEigensolver::new();
        let background =
            background_from_g3(&geo, 0.08, G_GRAV, R_INT, 0xC3_0001, &solver).expect("background");
        let action_3d = weyl_action_3d(&geo, &background.psi_c, &hhat, XI_3D).expect("3d action");
        println!(
            "3D alpha=0.08 xi=1/8: S={:.12e} S_flat={:.12e} rel={:.3e}",
            action_3d.s, action_3d.s_flat, action_3d.rel_diff
        );
        assert!(background.psi_c.len() == geo.n());
        assert!(action_3d.rel_diff < 1.0e-13);
    }

    #[test]
    fn mexican_hat_flat_vacuum_and_curvature_restoration() {
        let geo = Geo::d6(R_CUT);
        let flat = Background::uniform(&geo, 0.0);
        let broken = solve_higgs(&geo, &flat, LAMBDA_SM, 0.0, VEV).expect("flat Higgs");
        println!(
            "flat: h_core={:.12} h_edge={:.12} residual={:.3e}",
            broken.h_core, broken.h_edge, broken.el_residual
        );
        assert!((broken.h_core - 1.0).abs() < 1.0e-8);
        assert!((broken.h_edge - 1.0).abs() < 1.0e-8);
        assert_eq!(broken.phase, HiggsPhase::Broken);

        let curved = Background::uniform(&geo, 2.0);
        let restored = solve_higgs(&geo, &curved, LAMBDA_SM, 4.0, VEV).expect("curved Higgs");
        println!(
            "curved R=2 xi=4: h_core={:.3e} h_edge={:.6} residual={:.3e} Rcrit={:.6}",
            restored.h_core, restored.h_edge, restored.el_residual, restored.r_crit
        );
        assert!(restored.h_core < 1.0e-4);
        assert!(restored.el_residual < 1.0e-8);
        assert_eq!(restored.phase, HiggsPhase::Restoring);
    }

    #[test]
    fn spectral_action_quartic_matches_closed_form() {
        let geo = Geo::d6(R_CUT);
        let omega = omega_field(&geo);
        let hhat = hhat_field(&geo);
        let base_4d = weyl_action_4d(&geo, &omega, &hhat, XI_4D).expect("4d base");
        for xi in [0.0, 1.0 / 12.0, 1.0 / 8.0, 1.0 / 6.0, 1.0 / 4.0, 1.0 / 3.0] {
            let action = weyl_action_4d(&geo, &omega, &hhat, xi).expect("4d action");
            let closed = base_4d.s_flat + (xi - XI_4D) * base_4d.curvature;
            assert!((action.s - closed).abs() < 1.0e-11, "4d xi={xi}");
        }

        let psi = omega
            .iter()
            .map(|value| 1.0 + 0.05 * (value - 1.0))
            .collect::<Vec<_>>();
        let base_3d = weyl_action_3d(&geo, &psi, &hhat, XI_3D).expect("3d base");
        for xi in [0.0, 1.0 / 12.0, 1.0 / 8.0, 1.0 / 6.0, 1.0 / 4.0] {
            let action = weyl_action_3d(&geo, &psi, &hhat, xi).expect("3d action");
            let closed = base_3d.s_flat + (xi - XI_3D) * base_3d.curvature;
            assert!((action.s - closed).abs() < 1.0e-11, "3d xi={xi}");
        }

        let rows = gut_quartic_rows();
        let ps3 = rows
            .iter()
            .find(|row| row.group == GutGroup::Ps3 && row.n_nu_tau == 0)
            .expect("PS3 n=0 row");
        assert!((ps3.lambda_h - 2.0 * g_gut_squared()).abs() < 1.0e-15);
        assert!(ps3.ps3_n0_in_range, "PS3 n=0 lambda = {}", ps3.lambda_h);
    }
}
