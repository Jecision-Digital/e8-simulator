//! C-2：內空間諧振頻率塔（Z_harm = 43.36）與冪次 KK 塔 RGE（朗道極點生死考）。
//!
//! 純 Zone B：常數取自 `sim_core::constants` SSOT；低能基準以 `sim_oracle::rge` 檢核
//! （不啟用 `blind-eval`）。

use sim_core::constants::{phase14_targets, ssot_papers};

use super::common::{SuiteError, SuiteResult};
use sim_geom::lattice::DecComplex;

/// Planck 質量（GeV）；SSOT 常數模組未收錄，於此以文獻值固定。
pub const M_PL_GEV: f64 = 1.22089e19;
/// M_GUT（GeV）。
pub fn m_gut() -> f64 {
    ssot_papers::M_GUT.0
}
/// alpha_GUT^{-1}。
pub fn alpha_gut_inv() -> f64 {
    ssot_papers::ALPHA_GUT_INV.0
}
/// M_lat,UV（GeV）。
pub fn m_lat_uv() -> f64 {
    ssot_papers::M_LAT_UV.0
}
/// PSI/ILL 下界（ell_P）。
pub fn psi_ill_lower() -> f64 {
    ssot_papers::PSI_ILL_SMOOTH_WALL_LOWER.0
}
/// Z_harm 目標。
pub fn z_harm_target() -> f64 {
    phase14_targets::Z_HARM_TARGET.0
}
/// R_perp 諧振目標（ell_P）。
pub fn r_perp_target() -> f64 {
    phase14_targets::R_PERP_HARMONIC_TARGET.0
}

/// 3D QHO 指數配分和：`(1-e^{-x})^{-3}`。
pub fn z1(x: f64) -> f64 {
    let a = (-x).exp();
    1.0 / ((1.0 - a) * (1.0 - a) * (1.0 - a))
}

/// 3D QHO 指數配分和的級數（驗證用）。
pub fn z1_series(x: f64, n_max: usize) -> f64 {
    let mut sum = 0.0_f64;
    for n in 0..=n_max {
        let g = ((n + 1) * (n + 2)) as f64 / 2.0;
        sum += g * (-x * n as f64).exp();
    }
    sum
}

/// 3D QHO 高斯譜配分和：`sum g_n e^{-x^2 n^2}`。
pub fn z2(x: f64) -> f64 {
    let mut sum = 0.0_f64;
    let x2 = x * x;
    for n in 0..4000_usize {
        let g = ((n + 1) * (n + 2)) as f64 / 2.0;
        let term = g * (-x2 * (n * n) as f64).exp();
        sum += term;
        if term < 1.0e-18 && n > 4 {
            break;
        }
    }
    sum
}

/// 3D QHO 玻色熱核（含零點能）：`sum g_n e^{-x^2 (n+3/2)^2}`。
pub fn z3(x: f64) -> f64 {
    let mut sum = 0.0_f64;
    let x2 = x * x;
    for n in 0..4000_usize {
        let g = ((n + 1) * (n + 2)) as f64 / 2.0;
        let q = n as f64 + 1.5;
        let term = g * (-x2 * q * q).exp();
        sum += term;
        if term < 1.0e-18 && n > 4 {
            break;
        }
    }
    sum
}

/// 二分法反解 `f(x) = target`（f 在 \[lo,hi] 單調遞減）。
pub fn solve_decreasing(f: impl Fn(f64) -> f64, target: f64) -> Option<f64> {
    let mut lo = 1.0e-4_f64;
    let mut hi = 8.0_f64;
    if f(lo) < target || f(hi) > target {
        return None;
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}

/// 諧振塔口徑結果。
#[derive(Debug, Clone, Copy)]
pub struct TowerCalibration {
    /// 口徑名稱。
    pub name: &'static str,
    /// 命中的無量綱參數 x* = omega_perp / M_lat,UV。
    pub x_star: f64,
    /// M_KK* = x* M_lat,UV（GeV）。
    pub m_kk_gev: f64,
    /// R_perp* = M_PL / M_KK*（ell_P）。
    pub r_perp: f64,
}

/// 表 1 前三種解析口徑。
// Lean4-Anchor: E8Simulator.HarmonicTower.sum_degeneracy_closed
pub fn analytic_towers() -> SuiteResult<Vec<TowerCalibration>> {
    let target = z_harm_target();
    let mut out = Vec::new();
    let x1 = solve_decreasing(z1, target)
        .ok_or_else(|| SuiteError::Numeric("QHO-exp tower has no solution".to_string()))?;
    out.push(calibration("QHO-exp", x1));
    let x2 = solve_decreasing(z2, target)
        .ok_or_else(|| SuiteError::Numeric("QHO-gauss tower has no solution".to_string()))?;
    out.push(calibration("QHO-gauss", x2));
    let x3 = solve_decreasing(z3, target)
        .ok_or_else(|| SuiteError::Numeric("QHO-therm tower has no solution".to_string()))?;
    out.push(calibration("QHO-therm", x3));
    Ok(out)
}

fn calibration(name: &'static str, x: f64) -> TowerCalibration {
    TowerCalibration {
        name,
        x_star: x,
        m_kk_gev: x * m_lat_uv(),
        r_perp: M_PL_GEV / (x * m_lat_uv()),
    }
}

/// 離散 D6 DEC 諧振配分和（能量以第一激發間隙正規化）。
pub fn discrete_partition(
    dec: &DecComplex,
    x: f64,
    solver: &dyn sim_core::traits::SymmetricEigensolver,
) -> SuiteResult<(f64, f64)> {
    let n = dec.vol.len();
    let mut h = vec![0.0_f64; n * n];
    let omega = 1.0_f64;
    for u in 0..n {
        let r2 = dec.pos[u][0] * dec.pos[u][0]
            + dec.pos[u][1] * dec.pos[u][1]
            + dec.pos[u][2] * dec.pos[u][2];
        h[u * n + u] = dec.diag_sum[u] / dec.vol[u] + 0.25 * omega * omega * r2;
    }
    for (eid, &(u, v)) in dec.edges.iter().enumerate() {
        let off = -dec.star1[eid] / (dec.vol[u] * dec.vol[v]).sqrt();
        h[u * n + v] = off;
        h[v * n + u] = off;
    }
    let (evals, _) = solver
        .solve_real_symmetric(n, &h)
        .map_err(|reason| SuiteError::Eigensolver(reason.to_string()))?;
    let e0 = evals[0];
    let gap = (evals[1] - evals[0]).max(1.0e-12);
    let mut sum = 0.0_f64;
    for &e in &evals {
        let level = (e - e0) / gap;
        let term = (-x * level).exp();
        sum += term;
        if term < 1.0e-18 && level > 4.0 {
            break;
        }
    }
    Ok((sum, gap))
}

/// KK 塔階梯。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ladder {
    /// M_n = n M_KK（線性 3D QHO）。
    Linear,
    /// M_n = sqrt(n) M_KK（平方根階梯）。
    Sqrt,
}

/// 3D 諧振簡併度 g_n = (n+1)(n+2)/2。
pub fn degeneracy(n: usize) -> f64 {
    ((n + 1) * (n + 2)) as f64 / 2.0
}

/// 表 2 一列。
#[derive(Debug, Clone)]
pub struct RgeRow {
    /// 階梯。
    pub ladder: Ladder,
    /// R_perp（ell_P）。
    pub r_perp: f64,
    /// M_KK（GeV）。
    pub m_kk_gev: f64,
    /// 塔的層數 n_max（M_n < M_lat,UV）。
    pub n_max: usize,
    /// 3D 簡併度加權的態總數 N_KK = sum g_n。
    pub n_kk: f64,
    /// 以 b0=0 計算的 alpha_uv^{-1}（b_kk = -7.333, +1, +4, +10）。
    pub alpha_inv: [f64; 4],
    /// 對應的朗道極點能標（None = UV 端仍微擾）。
    pub lp: [Option<f64>; 4],
}

fn kk_count(ladder: Ladder, r_perp: f64) -> (f64, usize) {
    let m_kk = M_PL_GEV / r_perp;
    let ratio = m_lat_uv() / m_kk;
    let n_max = match ladder {
        Ladder::Linear => ratio.floor() as usize,
        Ladder::Sqrt => (ratio * ratio).floor() as usize,
    };
    (m_kk, n_max.max(1))
}

fn level_mass(ladder: Ladder, m_kk: f64, n: usize) -> f64 {
    match ladder {
        Ladder::Linear => n as f64 * m_kk,
        Ladder::Sqrt => (n as f64).sqrt() * m_kk,
    }
}

/// `sum_{n=1..=n_max} g_n ln(mu/M_n)`（3D 簡併度加權）。
pub fn kk_tower_log(ladder: Ladder, m_kk: f64, n_max: usize) -> f64 {
    let mu = m_lat_uv();
    let mut sum = 0.0_f64;
    for n in 1..=n_max {
        let m_n = level_mass(ladder, m_kk, n);
        if m_n >= mu {
            break;
        }
        sum += degeneracy(n) * (mu / m_n).ln();
    }
    sum
}

/// 3D 簡併度加權的塔態總數 `N_KK = sum_{n=1..=n_max} g_n`。
// Lean4-Anchor: E8Simulator.HarmonicTower.n_kk_linear_83_eq_815
pub fn n_kk_total(ladder: Ladder, m_kk: f64, n_max: usize) -> f64 {
    let mu = m_lat_uv();
    let mut total = 0.0_f64;
    for n in 1..=n_max {
        if level_mass(ladder, m_kk, n) >= mu {
            break;
        }
        total += degeneracy(n);
    }
    total
}

/// `alpha^{-1}(mu)`（b0 + 3D 簡併 KK 塔）。
pub fn alpha_inv_at(ladder: Ladder, m_kk: f64, mu: f64, b0: f64, b_kk: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut sum = 0.0_f64;
    let mut n = 1_usize;
    loop {
        let m_n = level_mass(ladder, m_kk, n);
        if m_n >= mu {
            break;
        }
        sum += degeneracy(n) * (mu / m_n).ln();
        n += 1;
        if n > 10_000_000 {
            break;
        }
    }
    alpha_gut_inv() - (b0 / two_pi) * (mu / m_gut()).ln() - (b_kk / two_pi) * sum
}

/// 朗道極點能標（`alpha^{-1}(mu)=0`，`M_KK < mu < M_UV`）；UV 端仍正則回 None。
pub fn landau_pole_scale(ladder: Ladder, r_perp: f64, b0: f64, b_kk: f64) -> Option<f64> {
    let (m_kk, _) = kk_count(ladder, r_perp);
    let mu_uv = m_lat_uv();
    if alpha_inv_at(ladder, m_kk, mu_uv, b0, b_kk) > 0.0 {
        return None;
    }
    let mut lo = m_kk;
    let mut hi = mu_uv;
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if alpha_inv_at(ladder, m_kk, mid, b0, b_kk) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}

/// 表 2：`alpha^{-1}(M_lat,UV)`（b0=0；KK 塔單層 beta 四種）。
pub fn rge_rows(ladder: Ladder, r_perps: &[f64]) -> Vec<RgeRow> {
    let betas = [-7.333_f64, 1.0, 4.0, 10.0];
    let mu = m_lat_uv();
    let mut out = Vec::new();
    for &r in r_perps {
        let (m_kk, n_max) = kk_count(ladder, r);
        let n_kk = n_kk_total(ladder, m_kk, n_max);
        let mut vals = [0.0_f64; 4];
        let mut lp = [None; 4];
        for (i, &b) in betas.iter().enumerate() {
            vals[i] = alpha_inv_at(ladder, m_kk, mu, 0.0, b);
            lp[i] = landau_pole_scale(ladder, r, 0.0, b);
        }
        out.push(RgeRow {
            ladder,
            r_perp: r,
            m_kk_gev: m_kk,
            n_max,
            n_kk,
            alpha_inv: vals,
            lp,
        });
    }
    out
}

/// 朗道極點窗口：對 b_kk>0 反解 alpha^{-1}(M_UV)=level（level=1 微擾邊界、0 極點）的最大 R。
pub fn max_r_for_level(ladder: Ladder, b_kk: f64, level: f64) -> Option<f64> {
    let f = |r: f64| -> f64 {
        let (m_kk, _) = kk_count(ladder, r);
        alpha_inv_at(ladder, m_kk, m_lat_uv(), 0.0, b_kk) - level
    };
    let mut lo = 1.0_f64;
    let mut hi = 1.0e6_f64;
    if f(lo) < 0.0 || f(hi) > 0.0 {
        return None;
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}

/// 低能 PS-3 基準檢核（`sim_oracle::rge`，不啟用 blind-eval）。
// Lean4-Anchor: E8Simulator.HarmonicTower.degeneracy_two_dvd
pub fn ps3_baseline_check() -> Option<(f64, f64, f64)> {
    sim_oracle::rge::run_ps3_baseline().map(|b| (b.m_gut_gev, b.alpha_gut_inv, b.mismatch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn z1_closed_form_matches_series() {
        for x in [0.1_f64, 0.3, 0.6] {
            let closed = z1(x);
            let series = z1_series(x, 4000);
            assert!((closed - series).abs() / closed < 1.0e-12);
        }
    }

    #[test]
    fn n_kk_linear83_is_815() {
        let (m_kk, n_max) = kk_count(Ladder::Linear, 83.0);
        assert!((n_kk_total(Ladder::Linear, m_kk, n_max) - 815.0).abs() < 1.0e-9);
    }

    #[test]
    fn landau_pole_below_uv() {
        let lp = landau_pole_scale(Ladder::Sqrt, 83.0, 0.0, 10.0).expect("LP exists");
        assert!(lp < m_lat_uv() && lp > 0.0);
    }

    #[test]
    fn r83_gives_mkk_above_15_mgut() {
        let m_kk = M_PL_GEV / 83.0;
        assert!(m_kk > 15.0 * m_gut(), "M_KK(83) = {m_kk:e}");
    }
}
