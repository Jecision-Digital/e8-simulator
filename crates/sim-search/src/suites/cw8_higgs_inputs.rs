//! v0.8-W1 Zone B：2026-12 LHC 希格斯紅外輸入 SSOT、Buttazzo 兩圈 MS-bar 閾值匹配、
//! 規約 I（Convention I）精確閉合反演與 3 自由度可否證 IR 裁判。
//!
//! # SSOT 來源與日期
//! - 電弱極點質量與強耦合（PDG 2024–2026 / LHC Run-3）：
//!   `M_H = 125.11 ± 0.11 GeV`、`m_t = 172.57 ± 0.29 GeV`、
//!   `M_Z = 91.1876 GeV`、`M_W = 80.3692 GeV`、`v_EW = 246.22 GeV`、
//!   `alpha_s(M_Z) = 0.1180 ± 0.0009`。
//! - Buttazzo et al., arXiv:1307.3536, JHEP 12 (2013) 089, Eq. (20)–(25)：
//!   兩圈 MS-bar 閾值匹配（`mu_0 = m_t^pole`）與附錄 A 的兩圈 SM RGE。
//! - 2026-12 LHC Run-3 IR 裁判數據：
//!   * 全球訊號強度（La Thuile 2026 ATLAS+CMS 合併）：`mu_H = 1.019 ± 0.039`；
//!   * `H -> mu+ mu-`（ATLAS Run-2+Run-3 307 fb^-1, arXiv:2612.11444,
//!     2026-12-08, 4.3 sigma）：`mu_mumu = 1.45 +0.37/-0.35`；
//!   * 雙希格斯三線耦合（ATLAS+CMS 聯合 arXiv:2602.23991v3, 2026-12-11）：
//!     `kappa_lambda = 1.8`，95% CL `[-0.71, +6.1]`，`kappa_2V in [0.73, 1.30]`；
//!   * 不可見衰變 95% CL 上界：`BR_inv < 0.107`。
//! - `sim-v0.7.0` 兩座 UV 島與 Paper 4 `PS-3` 基準常數（來源
//!   `results/w7_4_regge_collins_and_tower/tables.txt` 與 `sim-core` SSOT）。
//!
//! 本模組只含公開已發表數據與純函式，不開啟／不觸碰 `sim-oracle/blind-eval`。

use std::f64::consts::PI;

/// 希格斯極點質量（GeV；PDG 2024–2026）。
pub const M_H_POLE_GEV: f64 = 125.11;
/// 希格斯極點質量誤差（GeV）。
pub const M_H_POLE_ERR: f64 = 0.11;
/// 頂夸克極點質量（GeV；PDG 2024–2026 / Run-3 基準）。
pub const M_T_POLE_GEV: f64 = 172.57;
/// 頂夸克極點質量誤差（GeV）。
pub const M_T_POLE_ERR: f64 = 0.29;
/// Buttazzo 參考點頂夸克質量（GeV）。
pub const BUTTAZZO_M_T_REF_GEV: f64 = 173.34;
/// Buttazzo 參考點強耦合。
pub const BUTTAZZO_ALPHA_S_REF: f64 = 0.1184;
/// Z 玻色子極點質量（GeV）。
pub const M_Z_POLE_GEV: f64 = 91.1876;
/// W 玻色子極點質量（GeV）。
pub const M_W_POLE_GEV: f64 = 80.3692;
/// 電弱真空期望值（GeV）。
pub const V_EW_GEV: f64 = 246.22;
/// `alpha_s(M_Z)` 中心值。
pub const ALPHA_S_MZ: f64 = 0.1180;
/// `alpha_s(M_Z)` 誤差。
pub const ALPHA_S_MZ_ERR: f64 = 0.0009;

/// 全球希格斯訊號強度中心值（2026-12 ATLAS+CMS 合併）。
pub const MU_H_OBS: f64 = 1.019;
/// 全球希格斯訊號強度誤差。
pub const MU_H_ERR: f64 = 0.039;
/// `H -> mu+ mu-` 訊號強度中心值（arXiv:2612.11444, 2026-12-08）。
pub const MU_MUMU_OBS: f64 = 1.45;
/// `H -> mu+ mu-` 訊號強度上誤差。
pub const MU_MUMU_ERR_UP: f64 = 0.37;
/// `H -> mu+ mu-` 訊號強度下誤差。
pub const MU_MUMU_ERR_DN: f64 = 0.35;
/// 雙希格斯三線耦合最佳擬合值（arXiv:2602.23991v3, 2026-12-11）。
pub const KAPPA_LAM_BEST: f64 = 1.8;
/// `kappa_lambda` 95% CL 下界。
pub const KAPPA_LAM_95_LO: f64 = -0.71;
/// `kappa_lambda` 95% CL 上界。
pub const KAPPA_LAM_95_HI: f64 = 6.1;
/// `kappa_lambda` 低於中心值之 1 sigma 寬度。
pub const KAPPA_LAM_SIGMA_DN: f64 = 1.281;
/// `kappa_lambda` 高於中心值之 1 sigma 寬度。
pub const KAPPA_LAM_SIGMA_UP: f64 = 2.194;
/// `kappa_2V` 95% CL 下界。
pub const KAPPA_2V_95_LO: f64 = 0.73;
/// `kappa_2V` 95% CL 上界。
pub const KAPPA_2V_95_HI: f64 = 1.30;
/// 不可見衰變 95% CL 上界。
pub const BR_INV_95_MAX: f64 = 0.107;
/// 標準模型希格斯總寬度（MeV）。
pub const GAMMA_H_SM_MEV: f64 = 4.07;
/// 標準模型希格斯總寬度（GeV）。
pub const GAMMA_H_SM_GEV: f64 = GAMMA_H_SM_MEV * 1.0e-3;
/// 常態分佈雙尾 95% CL 分位數（1.96 sigma）。
pub const NORMAL_95_CL_SIGMA: f64 = 1.959_963_984_540_054;

/// `sim-v0.7.0` UV 島 1 能標（GeV；rho=1.0, b_KK=0）。
pub const ISLAND1_LAMBDA_UV_GEV: f64 = 8.944_141e17;
/// `sim-v0.7.0` UV 島 2 能標（GeV；rho=6.356, dV=-0.8, phi=pi Mode B）。
pub const ISLAND2_LAMBDA_UV_GEV: f64 = 1.668_823e18;
/// Paper 4 `PS-3` Pati–Salam 破缺能標（GeV）。
pub const PS3_M_PS_GEV: f64 = 1.11e11;
/// Paper 4 `PS-3` 大統一能標（GeV）。
pub const PS3_M_GUT_GEV: f64 = 1.0e16;
/// Paper 4 `PS-3` 大統一耦合倒數。
pub const PS3_ALPHA_GUT_INV: f64 = 41.406;
/// UV 島 `lambda_h` 窗下界（n_nu=1）。
pub const UV_LAMBDA_H_MIN: f64 = 0.455_237;
/// UV 島 `lambda_h` 窗中間值（n_nu=2）。
pub const UV_LAMBDA_H_N2: f64 = 0.509_866;
/// UV 島 `lambda_h` 窗上界（n_nu=0）。
pub const UV_LAMBDA_H_MAX: f64 = 0.606_983;

/// Buttazzo 兩圈 MS-bar 閾值匹配結果（`mu_0 = m_t^pole`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MsBarAtMt {
    /// GUT 歸一化超荷耦合 `g_1 = sqrt(5/3) g_Y`。
    pub g1: f64,
    /// `SU(2)_L` 耦合。
    pub g2: f64,
    /// `SU(3)_C` 耦合。
    pub g3: f64,
    /// 頂夸克湯川耦合。
    pub yt: f64,
    /// 底夸克湯川耦合。
    pub yb: f64,
    /// tau 湯川耦合。
    pub ytau: f64,
    /// 右手中微子 Dirac 湯川耦合（初始為 0）。
    pub ynu: f64,
    /// 希格斯四點耦合。
    pub lam_h: f64,
    /// 希格斯－單態混合四點耦合（初始為 0）。
    pub lam_hs: f64,
    /// 單態四點耦合（初始為 0）。
    pub lam_s: f64,
}

/// Buttazzo et al. arXiv:1307.3536 Eq. (20)–(25) 的兩圈 MS-bar 閾值匹配。
///
/// 嚴格以極點質量 `m_t` 為起跑尺度，禁止使用樹階 `y_t = sqrt(2) m_t / v`。
/// `m_h`、`m_t`、`m_w` 單位為 GeV，`alpha_s` 在 `M_Z` 定義。
pub fn buttazzo_msbar_at_mt(m_h: f64, m_t: f64, m_w: f64, alpha_s: f64) -> MsBarAtMt {
    let dmt = m_t - BUTTAZZO_M_T_REF_GEV;
    let dmw = (m_w - 80.384) / 0.014;
    let das = (alpha_s - BUTTAZZO_ALPHA_S_REF) / 0.0007;
    let lam_h = 0.12604 + 0.00206 * (m_h - 125.15) - 0.00004 * dmt;
    let yt = 0.93690 + 0.00556 * dmt - 0.00042 * das;
    let g3 = 1.1666 + 0.00314 * das - 0.00046 * dmt;
    let g2 = 0.64779 + 0.00004 * dmt + 0.00011 * dmw;
    let g_y = 0.35830 + 0.00011 * dmt - 0.00020 * dmw;
    MsBarAtMt {
        g1: (5.0_f64 / 3.0_f64).sqrt() * g_y,
        g2,
        g3,
        yt,
        yb: 0.0155,
        ytau: 0.0100,
        ynu: 0.0,
        lam_h,
        lam_hs: 0.0,
        lam_s: 0.0,
    }
}

/// 規約 I 樹階參數：
/// `V_4 = lambda_h |H|^4 + lambda_hs |H|^2 sigma^2 + (1/4) lambda_s sigma^4`，
/// 質量平方矩陣 `M^2 = 2 [[lambda_h v^2, lambda_hs v v_sigma],
/// [lambda_hs v v_sigma, lambda_s v_sigma^2]]`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConventionI {
    /// 希格斯物理質量（GeV）。
    pub m_h_gev: f64,
    /// 單態物理質量（GeV）。
    pub m_sigma_gev: f64,
    /// 混合角正弦 `sin(theta)`（可正可負）。
    pub sin_theta: f64,
    /// 混合角餘弦 `cos(theta) >= 0`。
    pub cos_theta: f64,
    /// 電弱 VEV（GeV）。
    pub v_ew_gev: f64,
    /// 單態 VEV（GeV）。
    pub v_sigma_gev: f64,
    /// 希格斯四點耦合。
    pub lam_h: f64,
    /// 希格斯－單態混合四點耦合（與 `sin(theta)` 同號）。
    pub lam_hs: f64,
    /// 單態四點耦合。
    pub lam_s: f64,
    /// 樹階位移 `lambda_h - m_h^2/(2 v^2)`。
    pub dlam_tree: f64,
    /// 三希格斯耦合修正 `kappa_lambda = c^3 - (v/v_sigma) s^3`。
    pub kappa_lam: f64,
}

impl ConventionI {
    /// 由已反演參數重組 `2 x 2` 質量平方矩陣（GeV^2）。
    pub fn mass_matrix_gev2(&self) -> [[f64; 2]; 2] {
        let v = self.v_ew_gev;
        let vs = self.v_sigma_gev;
        let m11 = 2.0 * self.lam_h * v * v;
        let m12 = 2.0 * self.lam_hs * v * vs;
        let m22 = 2.0 * self.lam_s * vs * vs;
        [[m11, m12], [m12, m22]]
    }

    /// 質量平方矩陣的兩個特徵值（GeV^2），排序為低到高。
    pub fn mass_squared_eigenvalues(&self) -> [f64; 2] {
        let m = self.mass_matrix_gev2();
        let tr = m[0][0] + m[1][1];
        let det = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        let disc = (tr * tr - 4.0 * det).max(0.0).sqrt();
        [0.5 * (tr - disc), 0.5 * (tr + disc)]
    }
}

fn tree_parameters(
    m_h: f64,
    m_sigma: f64,
    sin_theta: f64,
    v_sigma: f64,
    lam_s: f64,
    v_ew: f64,
) -> ConventionI {
    let s = sin_theta;
    let c = (1.0 - s * s).max(0.0).sqrt();
    let mh2 = m_h * m_h;
    let ms2 = m_sigma * m_sigma;
    let v2 = v_ew * v_ew;
    // Lean4-Anchor: E8Simulator.HiggsSinglet.convention_i_mass_matrix_identities
    let lam_h = (mh2 * c * c + ms2 * s * s) / (2.0 * v2);
    let lam_hs = if v_sigma > 0.0 {
        (ms2 - mh2) * s * c / (2.0 * v_ew * v_sigma)
    } else {
        0.0
    };
    // Lean4-Anchor: E8Simulator.HiggsSinglet.convention_i_tree_shift_and_cauchy_sign
    let dlam_tree = (ms2 - mh2) * s * s / (2.0 * v2);
    let kappa_lam = if v_sigma > 0.0 {
        c * c * c - (v_ew / v_sigma) * s * s * s
    } else {
        c * c * c
    };
    ConventionI {
        m_h_gev: m_h,
        m_sigma_gev: m_sigma,
        sin_theta: s,
        cos_theta: c,
        v_ew_gev: v_ew,
        v_sigma_gev: v_sigma,
        lam_h,
        lam_hs,
        lam_s,
        dlam_tree,
        kappa_lam,
    }
}

/// 以 `(m_h, m_sigma, sin_theta, lambda_s)` 反演規約 I 全部參數。
///
/// 支援正負 `sin_theta`；`v_sigma = sqrt((m_h^2 s^2 + m_sigma^2 c^2)/(2 lambda_s))`、
/// `lambda_hs = (m_sigma^2 - m_h^2) s c / (2 v v_sigma)`、
/// `lambda_h = (m_h^2 c^2 + m_sigma^2 s^2)/(2 v^2)`。
pub fn invert_from_lam_s(
    m_h: f64,
    m_sigma: f64,
    sin_theta: f64,
    lam_s: f64,
    v_ew: f64,
) -> ConventionI {
    let s = sin_theta;
    let c = (1.0 - s * s).max(0.0).sqrt();
    let vs2 = (m_h * m_h * s * s + m_sigma * m_sigma * c * c) / (2.0 * lam_s);
    let v_sigma = vs2.max(0.0).sqrt();
    tree_parameters(m_h, m_sigma, s, v_sigma, lam_s, v_ew)
}

/// 以 `(m_h, m_sigma, sin_theta, v_sigma)` 反演規約 I 全部參數。
pub fn invert_from_v_sigma(
    m_h: f64,
    m_sigma: f64,
    sin_theta: f64,
    v_sigma: f64,
    v_ew: f64,
) -> ConventionI {
    let s = sin_theta;
    let c = (1.0 - s * s).max(0.0).sqrt();
    let lam_s = (m_h * m_h * s * s + m_sigma * m_sigma * c * c) / (2.0 * v_sigma * v_sigma);
    tree_parameters(m_h, m_sigma, s, v_sigma, lam_s, v_ew)
}

/// 以 `(m_h, m_sigma, lambda_s, lambda_hs)` 反演規約 I（取小混合角物理解）。
///
/// 重單態極限下 `sin_theta ~ 2 v v_sigma lambda_hs / m_sigma^2`、
/// `dlambda_tree ~ lambda_hs^2 / lambda_s`；無實數解時回傳 `None`。
pub fn invert_from_lam_s_lam_hs(
    m_h: f64,
    m_sigma: f64,
    lam_s: f64,
    lam_hs: f64,
    v_ew: f64,
) -> Option<ConventionI> {
    let mh2 = m_h * m_h;
    let ms2 = m_sigma * m_sigma;
    let d = ms2 - mh2;
    let k = 2.0 * v_ew * v_ew * lam_hs * lam_hs;
    let a = lam_s * d * d;
    let b = a + k * d;
    let c = k * ms2;
    let disc = b * b - 4.0 * a * c;
    if !(disc.is_finite() && disc >= 0.0 && a > 0.0 && b > 0.0) {
        return None;
    }
    let x = 2.0 * c / (b + disc.sqrt());
    if !(x.is_finite() && (0.0..1.0).contains(&x)) {
        return None;
    }
    let s_abs = x.sqrt();
    let s = if lam_hs < 0.0 { -s_abs } else { s_abs };
    let c_theta = (1.0 - x).max(0.0).sqrt();
    let vs2 = (mh2 * x + ms2 * (1.0 - x)) / (2.0 * lam_s);
    let v_sigma = vs2.max(0.0).sqrt();
    let lam_h = (mh2 * c_theta * c_theta + ms2 * x) / (2.0 * v_ew * v_ew);
    let lam_hs_out = (ms2 - mh2) * s * c_theta / (2.0 * v_ew * v_sigma);
    let dlam_tree = (ms2 - mh2) * x / (2.0 * v_ew * v_ew);
    let kappa_lam = c_theta * c_theta * c_theta - (v_ew / v_sigma) * s * s * s;
    Some(ConventionI {
        m_h_gev: m_h,
        m_sigma_gev: m_sigma,
        sin_theta: s,
        cos_theta: c_theta,
        v_ew_gev: v_ew,
        v_sigma_gev: v_sigma,
        lam_h,
        lam_hs: lam_hs_out,
        lam_s,
        dlam_tree,
        kappa_lam,
    })
}

/// 由 `mu_H = cos^2(theta)` 與 2026-12 觀測值得到 95% CL 允許的 `|sin(theta)|` 上界。
pub fn sin_theta_max_from_mu_h() -> f64 {
    let c2_min = MU_H_OBS - NORMAL_95_CL_SIGMA * MU_H_ERR;
    if c2_min >= 1.0 {
        0.0
    } else {
        (1.0 - c2_min.max(0.0)).sqrt()
    }
}

/// 3 通道 IR 裁判結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IrOracleResult {
    /// `mu_H = cos^2(theta)`。
    pub mu_h: f64,
    /// `mu_mumu = cos^2(theta)`（樹階小混合極限）。
    pub mu_mumu: f64,
    /// `kappa_lambda = c^3 - (v/v_sigma) s^3`。
    pub kappa_lam: f64,
    /// `BR(h -> sigma sigma)`（`m_sigma < m_h/2` 時以樹階寬度計算，否則 0）。
    pub br_inv: f64,
    /// `chi^2_{mu_H}`。
    pub chi2_mu_h: f64,
    /// `chi^2_{mu_mumu}`。
    pub chi2_mu_mumu: f64,
    /// `chi^2_{kappa_lambda}`。
    pub chi2_kappa_lam: f64,
    /// 3 自由度總 `chi^2_IR`。
    pub chi2_ir: f64,
    /// `mu_H` 95% CL 硬門檻是否通過。
    pub mu_h_pass: bool,
    /// `kappa_lambda in [-0.71, +6.1]` 硬門檻是否通過。
    pub kappa_lam_pass: bool,
    /// `BR_inv < 0.107` 硬門檻是否通過。
    pub br_inv_pass: bool,
    /// 三道硬門檻全通過。
    pub ir_pass: bool,
}

/// 3 自由度 `chi^2_IR` 與 95% CL 硬門檻裁判。
///
/// 輸入：`m_h`、`m_sigma`、`sin_theta`、`v_sigma`（GeV）與 `lambda_hs`。
/// `h -> sigma sigma` 寬度採 `Gamma = lambda_hs^2 v^2 / (8 pi m_h) *
/// sqrt(1 - 4 m_sigma^2/m_h^2)`（規約 I 的 `-1/2 (2 lambda_hs v) h sigma^2`
/// 頂點；小混合極限），總寬度以 `Gamma_SM = 4.07 MeV` 估算，
/// `BR = Gamma / (Gamma_SM + Gamma)`。
pub fn evaluate_ir_oracle(
    m_h: f64,
    m_sigma: f64,
    sin_theta: f64,
    v_sigma: f64,
    lam_hs: f64,
) -> IrOracleResult {
    let s = sin_theta;
    let c2 = (1.0 - s * s).max(0.0);
    let mu_h = c2;
    let mu_mumu = c2;
    let kappa_lam = if v_sigma > 0.0 {
        c2.max(0.0).sqrt().powi(3) - (V_EW_GEV / v_sigma) * s * s * s
    } else {
        c2.max(0.0).sqrt().powi(3)
    };
    let br_inv = if m_sigma < 0.5 * m_h {
        let beta = (1.0 - 4.0 * m_sigma * m_sigma / (m_h * m_h))
            .max(0.0)
            .sqrt();
        let gamma = lam_hs * lam_hs * V_EW_GEV * V_EW_GEV / (8.0 * PI * m_h) * beta;
        gamma / (GAMMA_H_SM_GEV + gamma)
    } else {
        0.0
    };
    let chi2_mu_h = ((mu_h - MU_H_OBS) / MU_H_ERR).powi(2);
    let sigma_mumu = if mu_mumu < MU_MUMU_OBS {
        MU_MUMU_ERR_DN
    } else {
        MU_MUMU_ERR_UP
    };
    let chi2_mu_mumu = ((mu_mumu - MU_MUMU_OBS) / sigma_mumu).powi(2);
    let sigma_kappa = if kappa_lam < KAPPA_LAM_BEST {
        KAPPA_LAM_SIGMA_DN
    } else {
        KAPPA_LAM_SIGMA_UP
    };
    let chi2_kappa_lam = ((kappa_lam - KAPPA_LAM_BEST) / sigma_kappa).powi(2);
    let mu_h_pass = (mu_h - MU_H_OBS).abs() <= NORMAL_95_CL_SIGMA * MU_H_ERR;
    let kappa_lam_pass = (KAPPA_LAM_95_LO..=KAPPA_LAM_95_HI).contains(&kappa_lam);
    let br_inv_pass = br_inv < BR_INV_95_MAX;
    IrOracleResult {
        mu_h,
        mu_mumu,
        kappa_lam,
        br_inv,
        chi2_mu_h,
        chi2_mu_mumu,
        chi2_kappa_lam,
        chi2_ir: chi2_mu_h + chi2_mu_mumu + chi2_kappa_lam,
        mu_h_pass,
        kappa_lam_pass,
        br_inv_pass,
        ir_pass: mu_h_pass && kappa_lam_pass && br_inv_pass,
    }
}
