//! v0.8-W2 Zone B：零依賴 4D Gray-code Sobol 低差異序列與閉式 1-loop 實單態 EWPO。
//!
//! - Sobol 使用 Joe--Kuo 32-bit 方向數（d=1 Van der Corput；d=2 `x+1`；
//!   d=3 `x^2+x+1`；d=4 `x^3+x+1`），零外部依賴、完全確定性，輸出 `(0,1)^d` 樣本點。
//! - EWPO 為規約 I 實純量單態與希格斯混合角 `sin(theta)` 的閉式 1-loop 斜交參數
//!   `Delta S, Delta T, Delta U, Delta m_W`，採 16 點 Gauss--Legendre 積分與
//!   PDG 2024--2026 `(S,T)` 橢圓（`rho = 0.93`）。
//!
//! 本模組只含純函式，不開啟 `sim-oracle/blind-eval`。

use crate::suites::cw8_higgs_inputs::{IrOracleResult, M_W_POLE_GEV, M_Z_POLE_GEV};
use std::f64::consts::PI;

/// `alpha(m_Z)^{-1}`。
pub const ALPHA_MZ_INV: f64 = 127.951;
/// PDG 斜交參數 `S` 觀測值。
pub const ST_S_OBS: f64 = -0.04;
/// PDG 斜交參數 `S` 誤差。
pub const ST_S_ERR: f64 = 0.10;
/// PDG 斜交參數 `T` 觀測值。
pub const ST_T_OBS: f64 = 0.01;
/// PDG 斜交參數 `T` 誤差。
pub const ST_T_ERR: f64 = 0.12;
/// `(S,T)` 相關係數。
pub const ST_RHO: f64 = 0.93;
/// 2 自由度 95% CL `chi^2` 門檻。
pub const ST_CHI2_95: f64 = 5.991;

/// 16 點 Gauss--Legendre 正節點（`[-1,1]` 之 8 個正節點）。
pub(crate) const GL16_NODES: [f64; 8] = [
    0.095_012_509_837_637_44,
    0.281_603_550_779_258_9,
    0.458_016_777_657_227_4,
    0.617_876_244_402_643_8,
    0.755_404_408_355_003,
    0.865_631_202_387_831_8,
    0.944_575_023_073_232_6,
    0.989_400_934_991_649_9,
];
/// 16 點 Gauss--Legendre 對應權重。
pub(crate) const GL16_WEIGHTS: [f64; 8] = [
    0.189_450_610_455_068_5,
    0.182_603_415_044_923_6,
    0.169_156_519_395_002_54,
    0.149_595_988_816_576_73,
    0.124_628_971_255_533_87,
    0.095_158_511_682_492_78,
    0.062_253_523_938_647_89,
    0.027_152_459_411_754_095,
];

/// 回傳 4 維 Joe--Kuo 32-bit 方向數表（`[dim][bit]`）。
fn sobol_directions() -> [[u32; 32]; 4] {
    let mut v = [[0_u32; 32]; 4];
    for (i, slot) in v[0].iter_mut().enumerate() {
        *slot = 1_u32 << (31 - i);
    }
    let specs: [(usize, u32, &[u32]); 3] = [(1, 0, &[1]), (2, 1, &[1, 3]), (3, 1, &[1, 3, 1])];
    for (dim, &(s, a, m_init)) in specs.iter().enumerate() {
        let mut m = [0_u64; 32];
        for (k, &mk) in m_init.iter().enumerate() {
            m[k] = u64::from(mk);
        }
        for i in s..32 {
            let mut val = (m[i - s] << s) ^ m[i - s];
            for k in 1..s {
                let bit = (a >> (s - 1 - k)) & 1;
                if bit != 0 {
                    val ^= m[i - k] << k;
                }
            }
            m[i] = val;
        }
        for i in 0..32 {
            v[dim + 1][i] = (m[i] << (31 - i)) as u32;
        }
    }
    v
}

/// 產生 `n` 個 4D Gray-code Sobol 樣本點（座標嚴格位於 `(0,1)`）。
///
/// `dim` 須為 `1..=4`；小於 4 時其餘座標仍為合法的 Sobol 座標。
pub fn sobol_points(n: usize, dim: usize) -> Vec<[f64; 4]> {
    if n == 0 || dim == 0 || dim > 4 {
        return Vec::new();
    }
    let v = sobol_directions();
    let mut x = [0_u32; 4];
    let mut out = Vec::with_capacity(n);
    let inv = 1.0 / 4_294_967_296.0_f64;
    for i in 1..=n {
        let c = i.trailing_zeros() as usize;
        let idx = c.min(31);
        for d in 0..4 {
            x[d] ^= v[d][idx];
        }
        let mut p = [0.0_f64; 4];
        for (d, slot) in p.iter_mut().enumerate() {
            *slot = f64::from(x[d]) * inv;
        }
        out.push(p);
    }
    out
}

/// 平滑泰勒保護的 `x ln x / (1 - x)`（`x -> 1` 時使用 `-1 - d/2 + d^2/6 - d^3/12`）。
fn xlnx_over_one_minus_x(x: f64) -> f64 {
    let d = x - 1.0;
    if d.abs() < 1.0e-4 {
        -1.0 - 0.5 * d + d * d / 6.0 - d * d * d / 12.0
    } else {
        x * x.ln() / (1.0 - x)
    }
}

/// 無支切 1-loop `F_S(x)`（16 點 Gauss--Legendre 於 `z in [0,1]`）。
pub fn f_s(x: f64) -> f64 {
    let mut sum = 0.0;
    for (node, weight) in GL16_NODES.iter().zip(GL16_WEIGHTS.iter()) {
        let z_lo = 0.5 * (1.0 - node);
        let z_hi = 0.5 * (1.0 + node);
        sum += weight * (fs_integrand(z_lo, x) + fs_integrand(z_hi, x));
    }
    sum / (2.0 * PI)
}

/// `F_S` 被積函數：`ln(D1/D0) + 0.5 (D0 ln D0 - D1 ln D1)`。
fn fs_integrand(z: f64, x: f64) -> f64 {
    let d0 = (1.0 - z) * x + z;
    let d1 = (1.0 - z) * x + z * z;
    (d1 / d0).ln() + 0.5 * (d0 * d0.ln() - d1 * d1.ln())
}

/// 精確解析 `T_H(m)`。
pub fn t_h(m: f64, sw2: f64, cw2: f64) -> f64 {
    let xz = m * m / (M_Z_POLE_GEV * M_Z_POLE_GEV);
    let xw = m * m / (M_W_POLE_GEV * M_W_POLE_GEV);
    3.0 / (16.0 * PI * sw2) * ((1.0 / cw2) * xlnx_over_one_minus_x(xz) - xlnx_over_one_minus_x(xw))
}

/// 閉式 1-loop 實單態斜交參數與 W 玻色子質量偏移。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ewpo {
    /// 輸入希格斯質量（GeV）。
    pub m_h: f64,
    /// 輸入單態質量（GeV）。
    pub m_sigma: f64,
    /// 輸入混合角正弦。
    pub sin_theta: f64,
    /// `Delta S`。
    pub d_s: f64,
    /// `Delta T`。
    pub d_t: f64,
    /// `Delta U`。
    pub d_u: f64,
    /// `Delta m_W`（MeV）。
    pub dm_w_mev: f64,
    /// PDG `(S,T)` 橢圓 `chi^2`。
    pub chi2_st: f64,
    /// 95% CL 是否通過（`chi^2_ST <= 5.991`）。
    pub ewpo_pass: bool,
}

/// 評估實單態混合的 1-loop EWPO。
pub fn evaluate_singlet_ewpo(m_h: f64, m_sigma: f64, sin_theta: f64) -> Ewpo {
    let cw2 = M_W_POLE_GEV * M_W_POLE_GEV / (M_Z_POLE_GEV * M_Z_POLE_GEV);
    let sw2 = 1.0 - cw2;
    let s2 = sin_theta * sin_theta;
    let mz2 = M_Z_POLE_GEV * M_Z_POLE_GEV;
    let mw2 = M_W_POLE_GEV * M_W_POLE_GEV;
    let ms2 = m_sigma * m_sigma;
    let mh2 = m_h * m_h;
    let d_t = s2 * (t_h(m_sigma, sw2, cw2) - t_h(m_h, sw2, cw2));
    let fs_z = f_s(ms2 / mz2);
    let fs_z0 = f_s(mh2 / mz2);
    let fs_w = f_s(ms2 / mw2);
    let fs_w0 = f_s(mh2 / mw2);
    let d_s = s2 * (fs_z - fs_z0);
    let d_u = s2 * ((fs_w - fs_z) - (fs_w0 - fs_z0));
    let dm_w_gev = (1.0 / ALPHA_MZ_INV) * M_W_POLE_GEV / (2.0 * (cw2 - sw2))
        * (-0.5 * d_s + cw2 * d_t + (cw2 - sw2) / (4.0 * sw2) * d_u);
    let dm_w_mev = dm_w_gev * 1000.0;
    let ds = (d_s - ST_S_OBS) / ST_S_ERR;
    let dt = (d_t - ST_T_OBS) / ST_T_ERR;
    let chi2_st = (ds * ds + dt * dt - 2.0 * ST_RHO * ds * dt) / (1.0 - ST_RHO * ST_RHO);
    Ewpo {
        m_h,
        m_sigma,
        sin_theta,
        d_s,
        d_t,
        d_u,
        dm_w_mev,
        chi2_st,
        ewpo_pass: chi2_st.is_finite() && chi2_st <= ST_CHI2_95,
    }
}

/// 聯合 `chi^2_IR + chi^2_EWPO`（`chi^2_IR` 來自 `cw8_higgs_inputs::evaluate_ir_oracle`）。
pub fn joint_chi2_ir_ewpo(ir: &IrOracleResult, ewpo: &Ewpo) -> f64 {
    ir.chi2_ir + ewpo.chi2_st
}

/// LHC 直接共振表（10 點，GeV）。
pub(crate) const LHC_MASS_GEV: [f64; 10] = [
    150.0, 200.0, 300.0, 400.0, 500.0, 750.0, 1000.0, 1500.0, 2000.0, 3000.0,
];
/// CERN YR4 類標準模型 ggF 產生截面（fb）。
///
/// 2026-12-15 勘誤：500／750／1000 GeV 三列已按 CERN YR4（13 TeV）精校為
/// `4540 / 650 / 160` fb；其餘 7 個質量節點沿用舊估計（尚未逐列校準，於此明確標記）。
pub(crate) const LHC_SIGMA_GG_F_SM_FB: [f64; 10] = [
    22_000.0, 11_000.0, 4500.0, 2400.0, 4540.0, 650.0, 160.0, 60.0, 25.0, 6.0,
];
/// 標準模型重希格斯總寬度（GeV；2026-12-15 勘誤為 CERN YR4 之 `Gamma_H`）。
///
/// 150/200/300/400/500/750/1000 GeV 為 YR4 表值（`0.0171/1.43/8.4/29.2/68.0/247/647`）；
/// 1500/2000/3000 GeV 由 1000 GeV 之 `647 GeV` 作 `(m/1000)^3` 延伸（已標記之近似）。
pub(crate) const LHC_GAMMA_SM_GEV: [f64; 10] = [
    0.0171, 1.43, 8.4, 29.2, 68.0, 247.0, 647.0, 2184.0, 5176.0, 17468.0,
];
/// 標準模型重希格斯 BR(ZZ)。
pub(crate) const LHC_BR_ZZ_SM: [f64; 10] =
    [0.008, 0.07, 0.27, 0.30, 0.30, 0.32, 0.33, 0.34, 0.34, 0.35];
/// ATLAS/CMS Run-2/Run-3 95% CL 上限 sigma(pp -> X -> hh)（fb）。
pub(crate) const LHC_LIMIT_HH_FB: [f64; 10] =
    [100.0, 80.0, 55.0, 38.0, 25.0, 12.0, 7.0, 3.5, 2.0, 0.7];
/// ATLAS/CMS Run-2/Run-3 95% CL 上限 sigma(pp -> X -> ZZ)（fb）。
pub(crate) const LHC_LIMIT_ZZ_FB: [f64; 10] =
    [120.0, 100.0, 75.0, 60.0, 50.0, 15.0, 10.0, 4.0, 2.5, 0.9];
/// LZ 自旋無關（SI）90% CL 參考線的質量節點（GeV）。
const LZ_MASS_GEV: [f64; 10] = [
    10.0, 20.0, 30.0, 40.0, 60.0, 100.0, 200.0, 500.0, 1000.0, 3000.0,
];
/// LZ 2024--2026 全暗物質口徑 90% CL SI 參考線上界（cm^2）。
const LZ_LIMIT_CM2: [f64; 10] = [
    5.0e-45, 2.0e-47, 3.5e-48, 2.2e-48, 3.0e-48, 1.0e-47, 3.0e-47, 2.0e-46, 1.2e-45, 2.0e-44,
];
/// 核子 SI 耦合係數。
pub const DM_F_N: f64 = 0.30;
/// 核子質量（GeV）。
pub const DM_M_N_GEV: f64 = 0.939;
/// (hbar c)^2（cm^2 GeV^2）。
pub const HBAR_C_SQ_CM2_GEV2: f64 = 0.389_379e-27;

/// 對數--對數單調內插；超出表格端點時夾在端點值。
pub(crate) fn log_log_interp(x: f64, xs: &[f64], ys: &[f64]) -> f64 {
    if xs.is_empty() || ys.len() != xs.len() || !x.is_finite() || x <= 0.0 {
        return f64::NAN;
    }
    if x <= xs[0] {
        return ys[0];
    }
    let last = xs.len() - 1;
    if x >= xs[last] {
        return ys[last];
    }
    let mut i = 0usize;
    while i + 1 < xs.len() && x > xs[i + 1] {
        i += 1;
    }
    if i + 1 >= xs.len() {
        return ys[last];
    }
    let x0 = xs[i];
    let x1 = xs[i + 1];
    let y0 = ys[i];
    let y1 = ys[i + 1];
    if x1 <= x0 || y0 <= 0.0 || y1 <= 0.0 {
        return f64::NAN;
    }
    let t = (x / x0).ln() / (x1 / x0).ln();
    (y0.ln() + t * (y1.ln() - y0.ln())).exp()
}

/// LHC 直接共振搜尋裁判結果（pp -> sigma -> hh / ZZ）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectLhcResult {
    /// sigma(pp -> sigma -> hh)（fb）。
    pub sigma_hh_fb: f64,
    /// sigma(pp -> sigma -> ZZ)（fb）。
    pub sigma_zz_fb: f64,
    /// sigma_hh 的 95% CL 觀測上限（fb）。
    pub limit_hh_fb: f64,
    /// sigma_zz 的 95% CL 觀測上限（fb）。
    pub limit_zz_fb: f64,
    /// 窄寬度比 Gamma_tot / m_sigma。
    pub width_ratio: f64,
    /// 同時通過 hh 與 ZZ 直接搜尋上限。
    pub direct_lhc_pass: bool,
}

/// 精確規約 I 雙希格斯部分寬度與 LHC 直接共振裁判。
///
/// g_{sigma hh} = (m_sigma^2 + 2 m_h^2)/v * s c (c + (v/v_sigma) s)、
/// Gamma(sigma -> hh) = g^2/(32 pi m_sigma) sqrt(1 - 4 m_h^2/m_sigma^2)。
pub fn evaluate_direct_lhc(
    m_h: f64,
    m_sigma: f64,
    sin_theta: f64,
    v_sigma: f64,
) -> DirectLhcResult {
    let s = sin_theta;
    let c = (1.0 - s * s).max(0.0).sqrt();
    let gg_f = log_log_interp(m_sigma, &LHC_MASS_GEV, &LHC_SIGMA_GG_F_SM_FB);
    let gamma_sm = log_log_interp(m_sigma, &LHC_MASS_GEV, &LHC_GAMMA_SM_GEV);
    let br_zz = log_log_interp(m_sigma, &LHC_MASS_GEV, &LHC_BR_ZZ_SM);
    let limit_hh = log_log_interp(m_sigma, &LHC_MASS_GEV, &LHC_LIMIT_HH_FB);
    let limit_zz = log_log_interp(m_sigma, &LHC_MASS_GEV, &LHC_LIMIT_ZZ_FB);
    let v_ew = crate::suites::cw8_higgs_inputs::V_EW_GEV;
    let mut gamma_hh = 0.0_f64;
    if s != 0.0 && v_sigma > 0.0 && m_sigma > 2.0 * m_h {
        let mix = c + (v_ew / v_sigma) * s;
        let g_sigma_hh = (m_sigma * m_sigma + 2.0 * m_h * m_h) / v_ew * s * c * mix;
        let beta = (1.0 - 4.0 * m_h * m_h / (m_sigma * m_sigma))
            .max(0.0)
            .sqrt();
        gamma_hh = g_sigma_hh * g_sigma_hh / (32.0 * PI * m_sigma) * beta;
    }
    let s2 = s * s;
    let gamma_tot = s2 * gamma_sm + gamma_hh;
    let (sigma_hh, sigma_zz, width_ratio) = if gamma_tot > 0.0 && gamma_tot.is_finite() {
        let sigma_hh = s2 * gg_f * gamma_hh / gamma_tot;
        let sigma_zz = s2 * gg_f * (s2 * gamma_sm * br_zz) / gamma_tot;
        (sigma_hh, sigma_zz, gamma_tot / m_sigma)
    } else {
        (0.0, 0.0, 0.0)
    };
    let direct_lhc_pass = sigma_hh.is_finite()
        && sigma_zz.is_finite()
        && sigma_hh <= limit_hh
        && sigma_zz <= limit_zz;
    DirectLhcResult {
        sigma_hh_fb: sigma_hh,
        sigma_zz_fb: sigma_zz,
        limit_hh_fb: limit_hh,
        limit_zz_fb: limit_zz,
        width_ratio,
        direct_lhc_pass,
    }
}

/// Z2 守恆相 T=0 全局電弱真空穩定條件。
///
/// mu_sigma^2 = lambda_hs v^2 - m_sigma^2；要求 mu^2 <= 0 或
/// mu^4/(4 lambda_s) < lambda_h v^4/4（lambda_h = m_h^2/(2 v^2)）。
pub fn global_ew_vacuum_ok_z2(m_h: f64, m_sigma: f64, lam_hs: f64, lam_s: f64, v_ew: f64) -> bool {
    if !(m_h.is_finite()
        && m_sigma.is_finite()
        && lam_hs.is_finite()
        && lam_s.is_finite()
        && v_ew.is_finite()
        && v_ew > 0.0)
    {
        return false;
    }
    let lam_h = m_h * m_h / (2.0 * v_ew * v_ew);
    let mu2 = lam_hs * v_ew * v_ew - m_sigma * m_sigma;
    if mu2 <= 0.0 {
        return true;
    }
    if lam_s <= 0.0 || lam_h <= 0.0 {
        return false;
    }
    let singlet_barrier = mu2 * mu2 / (4.0 * lam_s);
    let ew_depth = lam_h * v_ew * v_ew * v_ew * v_ew / 4.0;
    singlet_barrier < ew_depth
}

/// LZ 暗物質直接探測診斷結果（Z2 守恆純量單態）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectDmResult {
    /// 自旋無關核子散射截面 sigma_SI（cm^2）。
    pub sigma_si_cm2: f64,
    /// LZ 90% CL SI 參考線上界（cm^2；全暗物質口徑）。
    pub lz_limit_cm2: f64,
    /// sigma_SI <= lz_limit。
    pub lz_pass: bool,
}

/// 精確 Z2 守恆純量單態 SI 截面與 LZ 參考線比較（全暗物質口徑）。
///
/// sigma_SI = lambda_hs^2 f_N^2/pi * mu_N^2 m_N^2/(m_h^4 m_sigma^2) * (hbar c)^2；
/// mu_N 為暗物質–核子約化質量 `DM_M_N_GEV * m_sigma / (DM_M_N_GEV + m_sigma)`
///（2026-12-15 勘誤：先前誤用 m_h）。
pub fn evaluate_z2_dm_lz(m_h: f64, m_sigma: f64, lam_hs: f64) -> DirectDmResult {
    let mu_n = DM_M_N_GEV * m_sigma / (DM_M_N_GEV + m_sigma);
    let sigma = lam_hs * lam_hs * DM_F_N * DM_F_N / PI * mu_n * mu_n * DM_M_N_GEV * DM_M_N_GEV
        / (m_h.powi(4) * m_sigma * m_sigma)
        * HBAR_C_SQ_CM2_GEV2;
    let limit = log_log_interp(m_sigma, &LZ_MASS_GEV, &LZ_LIMIT_CM2);
    DirectDmResult {
        sigma_si_cm2: sigma,
        lz_limit_cm2: limit,
        lz_pass: sigma.is_finite() && limit.is_finite() && sigma <= limit,
    }
}
