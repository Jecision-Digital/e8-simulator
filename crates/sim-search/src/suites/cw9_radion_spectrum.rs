//! v0.9-W1 Zone B：高維重力影子（Radion）跡反常光譜刀 × 2026 LHC 四通道裁判。
//!
//! * GRW 精確混合；精確二次方程 (Z²+(6ξγ)²)x² - Z²(m_h²+m_φ²)x + Z² m_h² m_φ² = 0
//!   （規格印出之末項 Z⁴ 與 det/trace 不相容；ξ=0,1/6 時 Z²=1 兩式重合；ξ=1/12 時
//!   規格式相對 trace 偏差 ~6e-4）。m_φ0² 由 det 條件反推；本徵值重建 <1e-15；lambda_phi 為輸入 Λ_φ（GeV）。
//! * 精確複數 1-loop f, F_{1/2}, F_1；b_3=+7、b_EM=-11/3；ξ=0 低能極限 c_gg/γ→23/3、c_γγ/γ→80/9。
//! * v0.9.1 精校：Γ_gg=α_s²m³|c_gg|²/(32π³v²)、Γ_γγ=α_em(0)²m³|c_γγ|²/(256π³v²)（課本歸一化；
//!   125.11 GeV 純 SM 極限 Γ_LO(h→gg)=0.195 MeV、Γ(h→γγ)=9.15 keV）；Γ_SM,tree=(κ_V^φ)²Γ_SM；
//!   Γ(φ→hh) 以完整一般 ξ 精確三線耦合 g_φhh 計算（ξ=0 為 −(m_φ²+2m_h²)/Λ_φ，ξ=1/6 呈 (m_h/m_φ)^4 壓制）。
//!   v0.9.3（盲審 M1）：g_φhh 改用線性 GRW 在殼完整式（含 2e_h d_h d_φ m_φ² 與 2d_h² m_h² 項；
//!   γ=v/Λ_φ ≳ 0.2 時有 O(γ²) 非線性度規高階項之 EFT 不確定度）。
//! * H125：κ_g=1.00±0.05、κ_γ=1.01±0.05、κ_V=1.01±0.03，χ²≤7.815。
//! * Pure Singlet (v0.8) 基準列：m_σ=1000 GeV、sinθ=0.11、λ_s=0.18（v_σ 由規約 I 反演），κ_anom≡0。
//! * LHC 95% CL 上限：γγ 500/1000/2000 = 2.0/0.35/0.08 fb；jj 1000/2000/3000 = 1.5e4/1.2e3/150 fb；
//!   ZZ/hh 與 YR4 σ_ggF/Γ_SM/BR(ZZ) 複用 cw8_ewpo_sobol。
//! * d_perp 對照：整體 1/Λ_φ 耦合乘上 |α(d)|/|α(1)|（λ_eff = λ_φ / scale；混合角與跡反常同步縮放，λ_φ^min 隨之等比例放大），|α(d)|=sqrt(d/(2(d+2)))。
//! * find_min_lambda_phi 於 Λ_φ∈[100 GeV,1e8 GeV] 對數二分；direct_gg 為 pp→φ→γγ 通道。
use crate::suites::common::{SuiteError, SuiteResult};
use crate::suites::cw8_ewpo_sobol::{
    log_log_interp, LHC_BR_ZZ_SM, LHC_GAMMA_SM_GEV, LHC_LIMIT_HH_FB, LHC_LIMIT_ZZ_FB, LHC_MASS_GEV,
    LHC_SIGMA_GG_F_SM_FB,
};
use crate::suites::cw8_higgs_inputs::{
    invert_from_lam_s, ALPHA_S_MZ, M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, M_Z_POLE_GEV, V_EW_GEV,
};
use std::f64::consts::PI;
pub const B3_QCD: f64 = 7.0;
pub const B_EM: f64 = -11.0 / 3.0;
/// on-shell 精細結構常數倒數（雙光子衰變用 α(0)，非 α(M_Z)；v0.9.1 精校）。
pub const ALPHA_EM_0_INV: f64 = 137.035_999;
pub const KAPPA_G_OBS: f64 = 1.00;
pub const KAPPA_G_ERR: f64 = 0.05;
pub const KAPPA_GAMMA_OBS: f64 = 1.01;
pub const KAPPA_GAMMA_ERR: f64 = 0.05;
pub const KAPPA_V_OBS: f64 = 1.01;
pub const KAPPA_V_ERR: f64 = 0.03;
pub const H125_CHI2_95: f64 = 7.815;
pub const DEFAULT_M_PHI_GEV: f64 = 1000.0;
pub const DEFAULT_LAMBDA_PHI_GEV: f64 = 5000.0;
pub const PURE_SINGLET_SIN_THETA: f64 = 0.11;
pub const PURE_SINGLET_LAM_S: f64 = 0.18;
pub const TABLE2_MASSES_GEV: [f64; 7] = [250.0, 500.0, 750.0, 1000.0, 1500.0, 2000.0, 3000.0];
pub const TABLE2_XIS: [f64; 2] = [0.0, 1.0 / 6.0];
pub const D_PERP_VALUES: [f64; 4] = [1.0, 3.0, 6.0, 7.0];
pub const LAMBDA_SEARCH_MIN_GEV: f64 = 100.0;
pub const LAMBDA_SEARCH_MAX_GEV: f64 = 1.0e8;
pub const LHC_LIMIT_GAMMAGAMMA_FB: [f64; 10] =
    [30.0, 18.0, 8.0, 4.0, 2.0, 0.8, 0.35, 0.16, 0.08, 0.04];
pub const LHC_LIMIT_JJ_FB: [f64; 10] = [
    1.0e6, 4.0e5, 1.5e5, 7.0e4, 4.0e4, 2.3e4, 1.5e4, 4.0e3, 1.2e3, 150.0,
];
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}
impl Complex {
    pub fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    pub fn plus(self, other: Self) -> Self {
        Self::new(self.re + other.re, self.im + other.im)
    }
    pub fn scale(self, k: f64) -> Self {
        Self::new(self.re * k, self.im * k)
    }
    pub fn abs2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
    pub fn abs(self) -> f64 {
        self.abs2().sqrt()
    }
}
pub fn loop_f(tau: f64) -> Complex {
    if !tau.is_finite() || tau <= 0.0 {
        return Complex::new(f64::NAN, f64::NAN);
    }
    if tau >= 1.0 {
        let s = (1.0 / tau).sqrt().asin();
        Complex::new(s * s, 0.0)
    } else {
        let root = (1.0 - tau).sqrt();
        let log = ((1.0 + root) / (1.0 - root)).ln();
        let z = Complex::new(log, -PI);
        let sq = Complex::new(z.re * z.re - z.im * z.im, 2.0 * z.re * z.im);
        sq.scale(-0.25)
    }
}
pub fn f_half(tau: f64) -> Complex {
    let f = loop_f(tau);
    let bracket = Complex::new(1.0, 0.0).plus(f.scale(1.0 - tau));
    bracket.scale(-2.0 * tau)
}
pub fn f_one(tau: f64) -> Complex {
    let f = loop_f(tau);
    Complex::new(2.0 + 3.0 * tau, 0.0).plus(f.scale(3.0 * tau * (2.0 - tau)))
}
pub fn tau_top(m: f64) -> f64 {
    4.0 * M_T_POLE_GEV * M_T_POLE_GEV / (m * m)
}
pub fn tau_w(m: f64) -> f64 {
    4.0 * M_W_POLE_GEV * M_W_POLE_GEV / (m * m)
}
pub fn a_g_sm(m: f64) -> Complex {
    f_half(tau_top(m)).scale(-0.5)
}
pub fn a_gamma_sm(m: f64) -> Complex {
    f_one(tau_w(m)).plus(f_half(tau_top(m)).scale(4.0 / 3.0))
}
// Lean4-Anchor: E8Simulator.RadionConformal.trace_anomaly_low_energy_beta_matching
pub fn c_gg(m: f64, kappa_f: f64, kappa_anom: f64) -> Complex {
    a_g_sm(m)
        .scale(kappa_f)
        .plus(Complex::new(B3_QCD * kappa_anom, 0.0))
}
pub fn c_gammagamma(m: f64, kappa_v: f64, kappa_f: f64, kappa_anom: f64) -> Complex {
    let series = f_one(tau_w(m))
        .scale(kappa_v)
        .plus(f_half(tau_top(m)).scale(4.0 / 3.0 * kappa_f));
    series.plus(Complex::new(-B_EM * kappa_anom, 0.0))
}
pub fn kappa_g_amp(m: f64, kappa_f: f64, kappa_anom: f64) -> f64 {
    let denom = a_g_sm(m).abs();
    if denom > 0.0 && denom.is_finite() {
        c_gg(m, kappa_f, kappa_anom).abs() / denom
    } else {
        f64::NAN
    }
}
pub fn kappa_gamma_amp(m: f64, kappa_v: f64, kappa_f: f64, kappa_anom: f64) -> f64 {
    let denom = a_gamma_sm(m).abs();
    if denom > 0.0 && denom.is_finite() {
        c_gammagamma(m, kappa_v, kappa_f, kappa_anom).abs() / denom
    } else {
        f64::NAN
    }
}
pub fn alpha_s_running(mu: f64) -> f64 {
    if !mu.is_finite() || mu <= 0.0 {
        return f64::NAN;
    }
    let inv = 1.0 / ALPHA_S_MZ + (7.0 / (2.0 * PI)) * (mu / M_Z_POLE_GEV).ln();
    if inv > 0.0 {
        1.0 / inv
    } else {
        f64::NAN
    }
}
pub fn alpha_dperp(d_perp: f64) -> f64 {
    if d_perp <= 0.0 || !d_perp.is_finite() {
        return f64::NAN;
    }
    (d_perp / (2.0 * (d_perp + 2.0))).sqrt()
}
pub fn coupling_scale_dperp(d_perp: f64) -> f64 {
    let a1 = alpha_dperp(1.0);
    let ad = alpha_dperp(d_perp);
    if a1 > 0.0 && ad.is_finite() {
        ad / a1
    } else {
        f64::NAN
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadionMixing {
    pub m_h_gev: f64,
    pub m_phi_gev: f64,
    pub xi: f64,
    pub lambda_phi_gev: f64,
    pub gamma: f64,
    pub a: f64,
    pub z2: f64,
    pub z: f64,
    pub discriminant: f64,
    pub m_h0_sq: f64,
    pub m_phi0_sq: f64,
    pub theta: f64,
    pub sin_theta: f64,
    pub cos_theta: f64,
    pub kappa_v_h: f64,
    pub kappa_f_h: f64,
    pub kappa_anom_h: f64,
    pub kappa_v_phi: f64,
    pub kappa_f_phi: f64,
    pub kappa_anom_phi: f64,
    /// 完整一般 ξ 之正規化係數（v0.9.1）：d_h、d_φ、e_h、e_φ。
    pub d_h: f64,
    pub d_phi: f64,
    pub e_h: f64,
    pub e_phi: f64,
    /// 精確三線耦合 g_{φhh}（GeV）與 Γ(φ→hh)（GeV）。
    pub g_phi_hh_gev: f64,
    pub gamma_phi_hh_gev: f64,
    pub eig_light_sq: f64,
    pub eig_heavy_sq: f64,
    pub eig_residual: f64,
}
pub fn solve_radion_mixing(m_h: f64, m_phi: f64, xi: f64, lambda_phi: f64) -> Option<RadionMixing> {
    if !m_h.is_finite()
        || !m_phi.is_finite()
        || !xi.is_finite()
        || !lambda_phi.is_finite()
        || m_h <= 0.0
        || m_phi <= 0.0
        || lambda_phi <= 0.0
    {
        return None;
    }
    let gamma = V_EW_GEV / lambda_phi;
    let six_xi = 6.0 * xi;
    let a = (1.0 - six_xi) * gamma;
    let z2 = 1.0 + six_xi * (1.0 - six_xi) * gamma * gamma;
    // Lean4-Anchor: E8Simulator.RadionConformal.conformal_xi_six_eliminates_ghost_factor
    if !z2.is_finite() || z2 <= 0.0 {
        return None;
    }
    let z = z2.sqrt();
    let mh2 = m_h * m_h;
    let mp2 = m_phi * m_phi;
    let c6g = six_xi * gamma;
    // 精確二次方程（由 tr/det of M²_can 推導；末項為 Z² 而非規格印出的 Z⁴）。
    let aq = z2 + c6g * c6g;
    let bq = -z2 * (mh2 + mp2);
    let cq = z2 * mh2 * mp2;
    let discriminant = bq * bq - 4.0 * aq * cq;
    if !discriminant.is_finite() || discriminant < 0.0 {
        return None;
    }
    let sqrt_disc = discriminant.sqrt();
    let m_h0_sq = (-bq - sqrt_disc) / (2.0 * aq);
    if !m_h0_sq.is_finite() || m_h0_sq <= 0.0 {
        return None;
    }
    let m_phi0_sq = z2 * mh2 * mp2 / m_h0_sq;
    if !m_phi0_sq.is_finite() || m_phi0_sq <= 0.0 {
        return None;
    }
    let m11 = m_h0_sq;
    let m12 = -c6g * m_h0_sq / z;
    let m22 = (m_phi0_sq + c6g * c6g * m_h0_sq) / z2;
    // Lean4-Anchor: E8Simulator.RadionConformal.conformal_radion_mass_matrix_det
    let theta = 0.5 * (2.0 * m12).atan2(m22 - m11);
    let sin_theta = theta.sin();
    let cos_theta = theta.cos();
    let kappa_v_h = cos_theta - (a / z) * sin_theta;
    let kappa_f_h = kappa_v_h;
    let kappa_anom_h = -gamma * sin_theta / z;
    let kappa_v_phi = sin_theta + (a / z) * cos_theta;
    let kappa_f_phi = kappa_v_phi;
    let kappa_anom_phi = gamma * cos_theta / z;
    let d_h = cos_theta + (c6g / z) * sin_theta;
    let d_phi = sin_theta - (c6g / z) * cos_theta;
    let e_h = -sin_theta / z;
    let e_phi = cos_theta / z;
    // v0.9.3（盲審 M1 精修）：線性 GRW 在殼 φ h h 三點耦合之完整式；原式漏掉
    // 2 e_h d_h d_phi (+m_phi^2) 一項，並誤把 (2 m_h^2 - 4 m_h0^2) 簡化。
    // EFT 誠實邊界：γ = v/Λ_phi ≳ 0.2 時，O(γ^2) 非線性度規立方項為截斷不確定度。
    let g_phi_hh_gev = if m_phi > 2.0 * m_h {
        let one_minus = 1.0 - six_xi;
        let term_phi = -one_minus * mp2 + 2.0 * mh2 - 4.0 * m_h0_sq;
        let term_mix = mp2 + six_xi * mh2 - 4.0 * m_h0_sq;
        let grw = e_phi * d_h * d_h * term_phi + 2.0 * e_h * d_h * d_phi * term_mix;
        grw / lambda_phi - 3.0 * m_h0_sq / V_EW_GEV * d_phi * d_h * d_h
    } else {
        0.0
    };
    let gamma_phi_hh_gev = if m_phi > 2.0 * m_h {
        let beta = (1.0 - 4.0 * mh2 / mp2).max(0.0).sqrt();
        g_phi_hh_gev * g_phi_hh_gev / (32.0 * PI * m_phi) * beta
    } else {
        0.0
    };
    let tr = m11 + m22;
    let det = m11 * m22 - m12 * m12;
    let disc_eig = (tr * tr - 4.0 * det).max(0.0).sqrt();
    let eig_light_sq = 0.5 * (tr - disc_eig);
    let eig_heavy_sq = 0.5 * (tr + disc_eig);
    let eig_residual = ((eig_light_sq / mh2 - 1.0).abs()).max((eig_heavy_sq / mp2 - 1.0).abs());
    Some(RadionMixing {
        m_h_gev: m_h,
        m_phi_gev: m_phi,
        xi,
        lambda_phi_gev: lambda_phi,
        gamma,
        a,
        z2,
        z,
        discriminant,
        m_h0_sq,
        m_phi0_sq,
        theta,
        sin_theta,
        cos_theta,
        kappa_v_h,
        kappa_f_h,
        kappa_anom_h,
        kappa_v_phi,
        kappa_f_phi,
        kappa_anom_phi,
        d_h,
        d_phi,
        e_h,
        e_phi,
        g_phi_hh_gev,
        gamma_phi_hh_gev,
        eig_light_sq,
        eig_heavy_sq,
        eig_residual,
    })
}
#[derive(Debug, Clone)]
pub struct RadionRow {
    pub model: String,
    pub xi: f64,
    pub m_phi_gev: f64,
    pub lambda_phi_gev: f64,
    pub gamma: f64,
    pub z2: f64,
    pub sin_theta: f64,
    pub cos_theta: f64,
    pub kappa_v_h: f64,
    pub kappa_f_h: f64,
    pub kappa_g_h: f64,
    pub kappa_gamma_h: f64,
    pub kappa_anom_h: f64,
    pub kappa_v_phi: f64,
    pub kappa_f_phi: f64,
    pub kappa_g_phi: f64,
    pub kappa_gamma_phi: f64,
    pub kappa_anom_phi: f64,
    pub chi2_h125: f64,
    pub h125_pass: bool,
    pub sigma_gg_phi_fb: f64,
    pub br_jj: f64,
    pub br_gamma_gamma: f64,
    pub br_zz: f64,
    pub br_hh: f64,
    pub width_ratio: f64,
    pub direct_jj_pass: bool,
    pub direct_gg_pass: bool,
    pub direct_zz_pass: bool,
    pub direct_hh_pass: bool,
    pub all_green: bool,
    pub dominant_channel: String,
}
struct RowInputs {
    model: String,
    xi: f64,
    m_phi_gev: f64,
    lambda_phi_gev: f64,
    gamma: f64,
    z2: f64,
    sin_theta: f64,
    cos_theta: f64,
    kappa_v_h: f64,
    kappa_f_h: f64,
    kappa_anom_h: f64,
    kappa_v_phi: f64,
    kappa_f_phi: f64,
    kappa_anom_phi: f64,
    anom_scale: f64,
    gamma_hh_gev: f64,
}
fn ratio_or_zero(sigma: f64, limit: f64) -> f64 {
    if sigma.is_finite() && limit.is_finite() && limit > 0.0 {
        sigma / limit
    } else {
        0.0
    }
}
fn build_row(inp: RowInputs) -> RadionRow {
    let kan_h = inp.kappa_anom_h * inp.anom_scale;
    let kan_phi = inp.kappa_anom_phi * inp.anom_scale;
    let kg_h = kappa_g_amp(M_H_POLE_GEV, inp.kappa_f_h, kan_h);
    let kgam_h = kappa_gamma_amp(M_H_POLE_GEV, inp.kappa_v_h, inp.kappa_f_h, kan_h);
    let chi2 = ((kg_h - KAPPA_G_OBS) / KAPPA_G_ERR).powi(2)
        + ((kgam_h - KAPPA_GAMMA_OBS) / KAPPA_GAMMA_ERR).powi(2)
        + ((inp.kappa_v_h - KAPPA_V_OBS) / KAPPA_V_ERR).powi(2);
    let h125_pass = chi2.is_finite() && chi2 <= H125_CHI2_95;
    let kg_phi = kappa_g_amp(inp.m_phi_gev, inp.kappa_f_phi, kan_phi);
    let kgam_phi = kappa_gamma_amp(inp.m_phi_gev, inp.kappa_v_phi, inp.kappa_f_phi, kan_phi);
    let cgg = c_gg(inp.m_phi_gev, inp.kappa_f_phi, kan_phi);
    let cgam = c_gammagamma(inp.m_phi_gev, inp.kappa_v_phi, inp.kappa_f_phi, kan_phi);
    let m_phi = inp.m_phi_gev;
    let v2 = V_EW_GEV * V_EW_GEV;
    let alpha_s = alpha_s_running(m_phi);
    let alpha_em = 1.0 / ALPHA_EM_0_INV;
    let m3 = m_phi * m_phi * m_phi;
    let gamma_gg = alpha_s * alpha_s * m3 * cgg.abs2() / (32.0 * PI * PI * PI * v2);
    let gamma_ggam = alpha_em * alpha_em * m3 * cgam.abs2() / (256.0 * PI * PI * PI * v2);
    let gamma_sm_all = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_GAMMA_SM_GEV);
    let gamma_sm_tree = inp.kappa_v_phi * inp.kappa_v_phi * gamma_sm_all;
    let gamma_hh = inp.gamma_hh_gev;
    let gamma_tot = gamma_gg + gamma_ggam + gamma_sm_tree + gamma_hh;
    let width_ok = gamma_tot.is_finite() && gamma_tot > 0.0;
    let sigma_ggf = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_SIGMA_GG_F_SM_FB);
    let sigma_gg = kg_phi * kg_phi * sigma_ggf;
    let (br_jj, br_ggam, br_zz, br_hh) = if width_ok {
        let br_zz_sm = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_BR_ZZ_SM);
        (
            gamma_gg / gamma_tot,
            gamma_ggam / gamma_tot,
            gamma_sm_tree * br_zz_sm / gamma_tot,
            gamma_hh / gamma_tot,
        )
    } else {
        (0.0, 0.0, 0.0, 0.0)
    };
    let lim_jj = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_LIMIT_JJ_FB);
    let lim_ggam = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_LIMIT_GAMMAGAMMA_FB);
    let lim_zz = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_LIMIT_ZZ_FB);
    let lim_hh = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_LIMIT_HH_FB);
    let sig_jj = sigma_gg * br_jj;
    let sig_ggam = sigma_gg * br_ggam;
    let sig_zz = sigma_gg * br_zz;
    let sig_hh = sigma_gg * br_hh;
    let finite_ok = sigma_gg.is_finite() && width_ok;
    let direct_jj_pass = finite_ok && sig_jj <= lim_jj;
    let direct_gg_pass = finite_ok && sig_ggam <= lim_ggam;
    let direct_zz_pass = finite_ok && sig_zz <= lim_zz;
    let direct_hh_pass = finite_ok && sig_hh <= lim_hh;
    let all_direct = direct_jj_pass && direct_gg_pass && direct_zz_pass && direct_hh_pass;
    let all_green = h125_pass && all_direct;
    let ratios = [
        ("jj", ratio_or_zero(sig_jj, lim_jj)),
        ("gamma gamma", ratio_or_zero(sig_ggam, lim_ggam)),
        ("ZZ", ratio_or_zero(sig_zz, lim_zz)),
        ("hh", ratio_or_zero(sig_hh, lim_hh)),
    ];
    let dominant_channel = if all_direct {
        if h125_pass {
            "none".to_string()
        } else {
            "h125".to_string()
        }
    } else {
        let mut best_name = "none";
        let mut best = -1.0_f64;
        for (name, value) in ratios {
            if value > best {
                best = value;
                best_name = name;
            }
        }
        best_name.to_string()
    };
    RadionRow {
        model: inp.model,
        xi: inp.xi,
        m_phi_gev: inp.m_phi_gev,
        lambda_phi_gev: inp.lambda_phi_gev,
        gamma: inp.gamma,
        z2: inp.z2,
        sin_theta: inp.sin_theta,
        cos_theta: inp.cos_theta,
        kappa_v_h: inp.kappa_v_h,
        kappa_f_h: inp.kappa_f_h,
        kappa_g_h: kg_h,
        kappa_gamma_h: kgam_h,
        kappa_anom_h: kan_h,
        kappa_v_phi: inp.kappa_v_phi,
        kappa_f_phi: inp.kappa_f_phi,
        kappa_g_phi: kg_phi,
        kappa_gamma_phi: kgam_phi,
        kappa_anom_phi: kan_phi,
        chi2_h125: chi2,
        h125_pass,
        sigma_gg_phi_fb: sigma_gg,
        br_jj,
        br_gamma_gamma: br_ggam,
        br_zz,
        br_hh,
        width_ratio: if m_phi > 0.0 {
            gamma_tot / m_phi
        } else {
            f64::NAN
        },
        direct_jj_pass,
        direct_gg_pass,
        direct_zz_pass,
        direct_hh_pass,
        all_green,
        dominant_channel,
    }
}
fn radion_model_name(xi: f64) -> String {
    if xi == 0.0 {
        "Minimal Radion (xi=0)".to_string()
    } else if (xi - 1.0 / 6.0).abs() < 1.0e-12 {
        "Conformal Radion (xi=1/6)".to_string()
    } else {
        format!("Radion (xi={xi})")
    }
}
/// 純 SM 極限（κ_f=κ_V=1、κ_anom=0）下之 LO 寬度 `(Γ_gg, Γ_γγ)`（GeV）。
///
/// v0.9.1 精校之課本歸一化自檢用：125.11 GeV 應還原 `Γ_LO(h→gg) ≈ 0.195 MeV`、
/// `Γ(h→γγ) ≈ 9.15 keV`（使用 on-shell `ALPHA_EM_0_INV`）。
pub fn sm_higgs_widths_gev(m_h: f64) -> (f64, f64) {
    let v2 = V_EW_GEV * V_EW_GEV;
    let m3 = m_h * m_h * m_h;
    let alpha_s = alpha_s_running(m_h);
    let alpha_em = 1.0 / ALPHA_EM_0_INV;
    let cgg = c_gg(m_h, 1.0, 0.0);
    let cgam = c_gammagamma(m_h, 1.0, 1.0, 0.0);
    (
        alpha_s * alpha_s * m3 * cgg.abs2() / (32.0 * PI * PI * PI * v2),
        alpha_em * alpha_em * m3 * cgam.abs2() / (256.0 * PI * PI * PI * v2),
    )
}
pub fn evaluate_radion(m_h: f64, m_phi: f64, xi: f64, lambda_phi: f64) -> Option<RadionRow> {
    evaluate_radion_scaled(m_h, m_phi, xi, lambda_phi, 1.0)
}
pub fn evaluate_radion_scaled(
    m_h: f64,
    m_phi: f64,
    xi: f64,
    lambda_phi: f64,
    coupling_scale: f64,
) -> Option<RadionRow> {
    if !coupling_scale.is_finite() || coupling_scale <= 0.0 {
        return None;
    }
    let lambda_eff = lambda_phi / coupling_scale;
    let mix = solve_radion_mixing(m_h, m_phi, xi, lambda_eff)?;
    let gamma_hh = mix.gamma_phi_hh_gev;
    let inp = RowInputs {
        model: radion_model_name(xi),
        xi,
        m_phi_gev: m_phi,
        lambda_phi_gev: lambda_phi,
        gamma: mix.gamma,
        z2: mix.z2,
        sin_theta: mix.sin_theta,
        cos_theta: mix.cos_theta,
        kappa_v_h: mix.kappa_v_h,
        kappa_f_h: mix.kappa_f_h,
        kappa_anom_h: mix.kappa_anom_h,
        kappa_v_phi: mix.kappa_v_phi,
        kappa_f_phi: mix.kappa_f_phi,
        kappa_anom_phi: mix.kappa_anom_phi,
        anom_scale: 1.0,
        gamma_hh_gev: gamma_hh,
    };
    Some(build_row(inp))
}
pub fn evaluate_pure_singlet(m_phi: f64, sin_theta: f64, v_sigma: f64) -> Option<RadionRow> {
    if !m_phi.is_finite()
        || !sin_theta.is_finite()
        || !v_sigma.is_finite()
        || m_phi <= 0.0
        || v_sigma <= 0.0
        || sin_theta.abs() >= 1.0
    {
        return None;
    }
    let c = (1.0 - sin_theta * sin_theta).max(0.0).sqrt();
    let m_h = M_H_POLE_GEV;
    let gamma_hh = if m_phi > 2.0 * m_h {
        let g = (m_phi * m_phi + 2.0 * m_h * m_h) / V_EW_GEV
            * sin_theta
            * c
            * (c + (V_EW_GEV / v_sigma) * sin_theta);
        let beta = (1.0 - 4.0 * m_h * m_h / (m_phi * m_phi)).max(0.0).sqrt();
        g * g / (32.0 * PI * m_phi) * beta
    } else {
        0.0
    };
    let inp = RowInputs {
        model: "Pure Singlet (v0.8)".to_string(),
        xi: f64::NAN,
        m_phi_gev: m_phi,
        lambda_phi_gev: f64::NAN,
        gamma: f64::NAN,
        z2: f64::NAN,
        sin_theta,
        cos_theta: c,
        kappa_v_h: c,
        kappa_f_h: c,
        kappa_anom_h: 0.0,
        kappa_v_phi: sin_theta,
        kappa_f_phi: sin_theta,
        kappa_anom_phi: 0.0,
        anom_scale: 1.0,
        gamma_hh_gev: gamma_hh,
    };
    Some(build_row(inp))
}
pub fn pure_singlet_benchmark_row(m_phi: f64) -> Option<RadionRow> {
    let inv = invert_from_lam_s(
        M_H_POLE_GEV,
        m_phi,
        PURE_SINGLET_SIN_THETA,
        PURE_SINGLET_LAM_S,
        V_EW_GEV,
    );
    evaluate_pure_singlet(m_phi, PURE_SINGLET_SIN_THETA, inv.v_sigma_gev)
}
pub fn radion_playground_rows() -> SuiteResult<Vec<RadionRow>> {
    let singlet = pure_singlet_benchmark_row(DEFAULT_M_PHI_GEV)
        .ok_or_else(|| SuiteError::Numeric("pure singlet row unavailable".to_string()))?;
    let minimal = evaluate_radion(M_H_POLE_GEV, DEFAULT_M_PHI_GEV, 0.0, DEFAULT_LAMBDA_PHI_GEV)
        .ok_or_else(|| SuiteError::Numeric("minimal radion row unavailable".to_string()))?;
    let conformal = evaluate_radion(
        M_H_POLE_GEV,
        DEFAULT_M_PHI_GEV,
        1.0 / 6.0,
        DEFAULT_LAMBDA_PHI_GEV,
    )
    .ok_or_else(|| SuiteError::Numeric("conformal radion row unavailable".to_string()))?;
    Ok(vec![singlet, minimal, conformal])
}
#[derive(Debug, Clone)]
pub struct LambdaMinResult {
    pub m_phi_gev: f64,
    pub xi: f64,
    pub lambda_phi_min_gev: f64,
    pub lambda_phi_min_tev: f64,
    pub dominant_channel: String,
    pub row: RadionRow,
}
fn binding_channel(row: &RadionRow) -> String {
    let m_phi = row.m_phi_gev;
    let lim_jj = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_LIMIT_JJ_FB);
    let lim_ggam = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_LIMIT_GAMMAGAMMA_FB);
    let lim_zz = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_LIMIT_ZZ_FB);
    let lim_hh = log_log_interp(m_phi, &LHC_MASS_GEV, &LHC_LIMIT_HH_FB);
    let sig_gg = row.sigma_gg_phi_fb;
    let ratios = [
        ("jj", ratio_or_zero(sig_gg * row.br_jj, lim_jj)),
        (
            "gamma gamma",
            ratio_or_zero(sig_gg * row.br_gamma_gamma, lim_ggam),
        ),
        ("ZZ", ratio_or_zero(sig_gg * row.br_zz, lim_zz)),
        ("hh", ratio_or_zero(sig_gg * row.br_hh, lim_hh)),
    ];
    let mut best_name = "none";
    let mut best = -1.0_f64;
    for (name, value) in ratios {
        if value > best {
            best = value;
            best_name = name;
        }
    }
    if best <= 0.0 {
        "none".to_string()
    } else {
        best_name.to_string()
    }
}
pub fn find_min_lambda_phi(m_phi: f64, xi: f64) -> Option<LambdaMinResult> {
    find_min_lambda_phi_scaled(m_phi, xi, 1.0)
}
pub fn find_min_lambda_phi_scaled(
    m_phi: f64,
    xi: f64,
    coupling_scale: f64,
) -> Option<LambdaMinResult> {
    if !m_phi.is_finite()
        || !xi.is_finite()
        || !coupling_scale.is_finite()
        || m_phi <= 0.0
        || coupling_scale <= 0.0
    {
        return None;
    }
    let eval =
        |lambda: f64| evaluate_radion_scaled(M_H_POLE_GEV, m_phi, xi, lambda, coupling_scale);
    let passes = |lambda: f64| -> bool {
        match eval(lambda) {
            Some(row) => row.all_green,
            None => false,
        }
    };
    let mut hi = LAMBDA_SEARCH_MAX_GEV;
    if !passes(hi) {
        return None;
    }
    let mut lo = LAMBDA_SEARCH_MIN_GEV;
    if passes(lo) {
        let mut found_fail = false;
        for _ in 0..60 {
            let cand = lo * 0.5;
            if cand <= 1.0e-6 {
                break;
            }
            if !passes(cand) {
                lo = cand;
                found_fail = true;
                break;
            }
            lo = cand;
        }
        if !found_fail {
            let row = eval(lo)?;
            let dominant = binding_channel(&row);
            return Some(LambdaMinResult {
                m_phi_gev: m_phi,
                xi,
                lambda_phi_min_gev: lo,
                lambda_phi_min_tev: lo / 1000.0,
                dominant_channel: dominant,
                row,
            });
        }
    }
    for _ in 0..200 {
        let mid = (lo * hi).sqrt();
        if mid <= lo || mid >= hi {
            break;
        }
        if passes(mid) {
            hi = mid;
        } else {
            lo = mid;
        }
        if (hi - lo) / mid < 1.0e-12 {
            break;
        }
    }
    let row = eval(hi)?;
    let dominant = binding_channel(&row);
    Some(LambdaMinResult {
        m_phi_gev: m_phi,
        xi,
        lambda_phi_min_gev: hi,
        lambda_phi_min_tev: hi / 1000.0,
        dominant_channel: dominant,
        row,
    })
}
#[derive(Debug, Clone)]
pub struct DperpRow {
    pub d_perp: f64,
    pub alpha_abs: f64,
    pub coupling_scale: f64,
    pub m_phi_gev: f64,
    pub xi: f64,
    pub lambda_phi_min_gev: f64,
    pub dominant_channel: String,
    pub br_jj: f64,
    pub br_gamma_gamma: f64,
    pub br_zz: f64,
    pub br_hh: f64,
    pub width_ratio: f64,
}
pub fn radion_table2_rows() -> SuiteResult<Vec<LambdaMinResult>> {
    let mut out = Vec::with_capacity(TABLE2_MASSES_GEV.len() * TABLE2_XIS.len());
    for &xi in &TABLE2_XIS {
        for &m_phi in &TABLE2_MASSES_GEV {
            let res = find_min_lambda_phi(m_phi, xi).ok_or_else(|| {
                SuiteError::Numeric(format!("no Lambda_phi^min for m_phi={m_phi}, xi={xi}"))
            })?;
            out.push(res);
        }
    }
    Ok(out)
}
pub fn radion_dperp_rows() -> SuiteResult<Vec<DperpRow>> {
    let mut out = Vec::new();
    for &d_perp in &D_PERP_VALUES {
        let alpha_abs = alpha_dperp(d_perp);
        let coupling_scale = coupling_scale_dperp(d_perp);
        for &xi in &TABLE2_XIS {
            for &m_phi in &TABLE2_MASSES_GEV {
                let res =
                    find_min_lambda_phi_scaled(m_phi, xi, coupling_scale).ok_or_else(|| {
                        SuiteError::Numeric("dperp Lambda min unavailable".to_string())
                    })?;
                out.push(DperpRow {
                    d_perp,
                    alpha_abs,
                    coupling_scale,
                    m_phi_gev: m_phi,
                    xi,
                    lambda_phi_min_gev: res.lambda_phi_min_gev,
                    dominant_channel: res.dominant_channel,
                    br_jj: res.row.br_jj,
                    br_gamma_gamma: res.row.br_gamma_gamma,
                    br_zz: res.row.br_zz,
                    br_hh: res.row.br_hh,
                    width_ratio: res.row.width_ratio,
                });
            }
        }
    }
    Ok(out)
}
