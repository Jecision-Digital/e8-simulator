//! v0.8-W1 Zone B：兩圈 `SM + 實純量單態 sigma + 右手中微子 N_R` 10 耦合 RGE 引擎。
//!
//! 狀態向量 `Couplings = (g1, g2, g3, yt, yb, ytau, ynu, lam_h, lam_hs, lam_s)`，
//! `g1 = sqrt(5/3) g_Y`，`t = ln(mu/GeV)`。純 SM 兩圈 `beta_SM` 與單態＋`N_R`
//! 擴充 `Delta beta_{sigma+N_R}` 分離於 `cw8_singlet_beta`。
//!
//! # 積分與口徑
//! - 預設 RK4 步長 `Delta t = 0.01`；於 `m_sigma`、`M_R`、`m_t` 與 `M_PS`
//!   （口徑 B）以及所有檢查點精確踩點。
//! - 口徑 A `GaugeScheme::Eft`：全程使用純 SM 兩圈規範 `beta`，誠實保留
//!   `alpha_1^{-1}, alpha_2^{-1}, alpha_3^{-1}` 在 `M_GUT` 的非統一。
//! - 口徑 B `GaugeScheme::Ps3Bridge`：在 `mu = M_PS = 1.11e11 GeV` 以
//!   `alpha_4^{-1}=alpha_3^{-1}`、`alpha_{2L}^{-1}=alpha_2^{-1}`、
//!   `alpha_{2R}^{-1}=(5/3) alpha_1^{-1} - (2/3) alpha_3^{-1}` 對接
//!   `sim-oracle` 的 `ps3_gauge_beta(3)` 兩圈跑動；標量／湯川部門以等效
//!   `g_1^{eff} = sqrt(4 pi / ((3/5) alpha_{2R}^{-1} + (2/5) alpha_4^{-1}))`、
//!   `g_2^{eff} = g_{2L}`、`g_3^{eff} = g_4` 餵入同一套 `beta` 函數。
//!   （這是對接 `PS-3` 規範統一的等效橋接；完整 `PS-3` 標量兩圈 RGE 未在
//!   本波實作，已於報告列為近似。）
//! - `Z_2` 破缺相：在 `m_sigma` 以樹階匹配參數 `(dlam_tree, lam_hs, lam_s)`
//!   切換至完整標量耦合（`lambda_h += dlam_tree`、`lambda_hs`／`lambda_s` 設定）；
//!   若 `m_sigma <= m_t` 則在起跑點 `m_t` 套用同一匹配。
//! - `Z_2` 守恆相：無跳躍，`lambda_hs`／`lambda_s` 自起跑點即為非零並全程參與。
//! - 判據：絕對穩定（活躍標量下 `lambda_h>0, lambda_s>0,
//!   lambda_hs > -sqrt(lambda_h lambda_s)`；^`Z_2` 破缺相門檻以下僅需
//!   `lambda_h>0`）、微擾 `max(|lambda_h|,|lambda_hs|,|lambda_s|) < 4 pi`、
//!   以及 `lambda_h` 自正轉負的精確不穩定能標定位。

use crate::suites::cw8_higgs_inputs::{
    buttazzo_msbar_at_mt, MsBarAtMt, ISLAND1_LAMBDA_UV_GEV, ISLAND2_LAMBDA_UV_GEV, PS3_M_GUT_GEV,
    PS3_M_PS_GEV,
};
use sim_oracle::rge::{ps3_gauge_beta, GaugeBeta};
use std::f64::consts::PI;

#[path = "cw8_singlet_beta.rs"]
mod cw8_singlet_beta;

pub use self::cw8_singlet_beta::{
    beta_sm, beta_sm_one_loop, beta_sm_two_loop, beta_total, delta_beta_singlet,
    delta_beta_singlet_one_loop, delta_beta_singlet_two_loop, gamma_h_two_loop_singlet,
};

/// 預設 RK4 步長。
pub const DEFAULT_DT: f64 = 0.01;
/// 微擾性上界 `4 pi`。
pub const PERTURBATIVITY_LIMIT: f64 = 4.0 * PI;

/// 10 耦合狀態向量。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Couplings {
    /// GUT 歸一化超荷耦合。
    pub g1: f64,
    /// `SU(2)_L` 耦合。
    pub g2: f64,
    /// `SU(3)_C` 耦合。
    pub g3: f64,
    /// 頂夸克湯川。
    pub yt: f64,
    /// 底夸克湯川。
    pub yb: f64,
    /// tau 湯川。
    pub ytau: f64,
    /// 右手中微子 Dirac 湯川。
    pub ynu: f64,
    /// 希格斯四點耦合。
    pub lam_h: f64,
    /// 希格斯－單態混合四點耦合。
    pub lam_hs: f64,
    /// 單態四點耦合。
    pub lam_s: f64,
}

impl Couplings {
    /// 由 Buttazzo MS-bar 匹配值建立初始耦合（`lambda_hs=lambda_s=y_nu=0`）。
    pub fn from_msbar(m: &MsBarAtMt) -> Self {
        Self {
            g1: m.g1,
            g2: m.g2,
            g3: m.g3,
            yt: m.yt,
            yb: m.yb,
            ytau: m.ytau,
            ynu: m.ynu,
            lam_h: m.lam_h,
            lam_hs: m.lam_hs,
            lam_s: m.lam_s,
        }
    }

    /// `self + scale * other`。
    pub fn add_scaled(&self, other: &Self, scale: f64) -> Self {
        Self {
            g1: self.g1 + scale * other.g1,
            g2: self.g2 + scale * other.g2,
            g3: self.g3 + scale * other.g3,
            yt: self.yt + scale * other.yt,
            yb: self.yb + scale * other.yb,
            ytau: self.ytau + scale * other.ytau,
            ynu: self.ynu + scale * other.ynu,
            lam_h: self.lam_h + scale * other.lam_h,
            lam_hs: self.lam_hs + scale * other.lam_hs,
            lam_s: self.lam_s + scale * other.lam_s,
        }
    }

    /// 全部 10 個分量是否有限。
    pub fn all_finite(&self) -> bool {
        self.g1.is_finite()
            && self.g2.is_finite()
            && self.g3.is_finite()
            && self.yt.is_finite()
            && self.yb.is_finite()
            && self.ytau.is_finite()
            && self.ynu.is_finite()
            && self.lam_h.is_finite()
            && self.lam_hs.is_finite()
            && self.lam_s.is_finite()
    }

    /// 三條標量耦合絕對值最大值。
    pub fn max_scalar_abs(&self) -> f64 {
        self.lam_h
            .abs()
            .max(self.lam_hs.abs())
            .max(self.lam_s.abs())
    }
}

/// 規約 I 樹階精確 `2 x 2` `s`-波散射矩陣最大本徵值 `a_0^{max}`。
///
/// `a_0^{max} = (6|lam_h| + 3|lam_s| + sqrt((6|lam_h| - 3|lam_s|)^2 + 16 lam_hs^2)) / (32 pi)`。
/// 不活躍單態極限退回 Lee--Quigg--Thacker 上界 `lam_h <= 4 pi / 3`；
/// `O(5)` 極限 `lam_h = lam_hs = lam_s = lam` 退回 `7 lam / (16 pi)`。
pub fn unitarity_max_a0(y: &Couplings) -> f64 {
    let a = 6.0 * y.lam_h.abs();
    let b = 3.0 * y.lam_s.abs();
    let hs = 4.0 * y.lam_hs;
    (a + b + ((a - b) * (a - b) + hs * hs).sqrt()) / (32.0 * PI)
}

/// 由 Buttazzo 匹配建立純 SM 初始耦合，起跑尺度 `mu_0 = m_t`。
pub fn initial_couplings_sm(m_h: f64, m_t: f64, m_w: f64, alpha_s: f64) -> Couplings {
    Couplings::from_msbar(&buttazzo_msbar_at_mt(m_h, m_t, m_w, alpha_s))
}

/// 規範跑動口徑。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaugeScheme {
    /// 純 SM + `sigma` + `N_R` EFT（誠實非統一）。
    Eft,
    /// 在 `M_PS` 對接 `sim-oracle` 的 `PS-3` 兩圈規範跑動。
    Ps3Bridge,
}

/// `Z_2` 破缺相在 `m_sigma` 的樹階匹配內容。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SingletMatch {
    /// 加入 `lambda_h` 的樹階位移。
    pub dlam_tree: f64,
    /// 切換後的 `lambda_hs`。
    pub lam_hs: f64,
    /// 切換後的 `lambda_s`。
    pub lam_s: f64,
}

/// RGE 執行設定。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RgeConfig {
    /// RK4 步長。
    pub dt: f64,
    /// 規範口徑。
    pub scheme: GaugeScheme,
    /// 單態門檻 `m_sigma`（GeV）。
    pub m_sigma_gev: Option<f64>,
    /// `Z_2` 破缺相匹配；與 `m_sigma_gev` 同時為 `Some` 時觸發門檻切換。
    pub singlet_match: Option<SingletMatch>,
    /// 右手中微子質量門檻 `M_R`（GeV）。
    pub m_r_gev: Option<f64>,
    /// `mu >= M_R` 開啟的 `y_nu` 邊界值。
    pub ynu_at_mr: f64,
    /// 口徑 B 的 `M_PS`（GeV）。
    pub m_ps_gev: f64,
}

impl RgeConfig {
    /// 口徑 A 預設設定。
    pub fn eft(dt: f64) -> Self {
        Self {
            dt,
            scheme: GaugeScheme::Eft,
            m_sigma_gev: None,
            singlet_match: None,
            m_r_gev: None,
            ynu_at_mr: 0.0,
            m_ps_gev: PS3_M_PS_GEV,
        }
    }

    /// 口徑 B（`PS-3` 統一橋）預設設定。
    pub fn ps3_bridge(dt: f64) -> Self {
        let mut cfg = Self::eft(dt);
        cfg.scheme = GaugeScheme::Ps3Bridge;
        cfg
    }

    /// 設定 `Z_2` 破缺相單態門檻。
    pub fn with_singlet_threshold(mut self, m_sigma_gev: f64, matching: SingletMatch) -> Self {
        self.m_sigma_gev = Some(m_sigma_gev);
        self.singlet_match = Some(matching);
        self
    }

    /// 設定 `N_R` 門檻與 `y_nu` 邊界值。
    pub fn with_seesaw_threshold(mut self, m_r_gev: f64, ynu: f64) -> Self {
        self.m_r_gev = Some(m_r_gev);
        self.ynu_at_mr = ynu;
        self
    }
}

/// RGE 執行結果與全程診斷。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RgeRun {
    /// 積分至 `Lambda_UV,island2` 的終態耦合（若中途朗道極點則為最後有限態）。
    pub end_couplings: Couplings,
    /// 島 1 能標的 `lambda_h`。
    pub lam_h_island1: f64,
    /// 島 1 能標的 `lambda_s`。
    pub lam_s_island1: f64,
    /// 島 2 能標的 `lambda_h`。
    pub lam_h_island2: f64,
    /// 島 2 能標的 `lambda_s`。
    pub lam_s_island2: f64,
    /// `M_GUT` 能標的 `lambda_h`。
    pub lam_h_gut: f64,
    /// `M_GUT` 能標的 `lambda_s`。
    pub lam_s_gut: f64,
    /// 首次 `lambda_h <= 0` 的不穩定能標（GeV）。
    pub mu_inst_gev: Option<f64>,
    /// 全程 `lambda_h` 最小值。
    pub lam_h_min: f64,
    /// 全程絕對真空穩定。
    pub stable_all: bool,
    /// 全程微擾（純量耦合 < 4 pi 且有限）。
    pub pert_pass: bool,
    /// 全程 `a_0^{max}` 最大值（非有限值記為 `+inf`）。
    pub max_a0_seen: f64,
    /// 全程精確 `s`-波微擾么正性（有限、`a_0^{max} <= 1/2` 且 `|lam_hs| <= 4 pi`）。
    pub unitarity_pass: bool,
    /// 是否觸發純量朗道極點。
    pub landau_pole: bool,
    /// 是否完成至島 2。
    pub completed: bool,
    /// `M_GUT` 處有效 `alpha_1^{-1}, alpha_2^{-1}, alpha_3^{-1}`。
    pub alpha_inv_gut: [f64; 3],
}

struct Tracker {
    lam_h_min: f64,
    mu_inst_t: Option<f64>,
    stable_all: bool,
    pert_pass: bool,
    max_a0_seen: f64,
    unitarity_pass: bool,
    landau_pole: bool,
}

fn stability_ok(y: &Couplings, scalar_active: bool) -> bool {
    if !y.lam_h.is_finite() || y.lam_h <= 0.0 {
        return false;
    }
    if scalar_active {
        if !y.lam_s.is_finite() || y.lam_s <= 0.0 || !y.lam_hs.is_finite() {
            return false;
        }
        if y.lam_hs <= -(y.lam_h * y.lam_s).sqrt() {
            return false;
        }
    }
    true
}

fn perturbative_ok(y: &Couplings) -> bool {
    y.all_finite() && y.max_scalar_abs() < PERTURBATIVITY_LIMIT
}

fn unitarity_observe(y: &Couplings) -> (f64, bool) {
    let a0 = unitarity_max_a0(y);
    let seen = if a0.is_finite() { a0 } else { f64::INFINITY };
    let ok =
        y.all_finite() && a0.is_finite() && a0 <= 0.5 && y.lam_hs.abs() <= PERTURBATIVITY_LIMIT;
    (seen, ok)
}

impl Tracker {
    fn new(y: &Couplings, scalar_active: bool, t_start: f64) -> Self {
        let pert_ok = perturbative_ok(y);
        let (a0_seen, unitarity_ok) = unitarity_observe(y);
        Self {
            lam_h_min: if y.lam_h.is_finite() {
                y.lam_h
            } else {
                f64::INFINITY
            },
            mu_inst_t: if y.lam_h <= 0.0 { Some(t_start) } else { None },
            stable_all: stability_ok(y, scalar_active),
            pert_pass: pert_ok,
            max_a0_seen: a0_seen,
            unitarity_pass: unitarity_ok,
            landau_pole: !pert_ok,
        }
    }

    fn observe(&mut self, y: &Couplings, scalar_active: bool) {
        if y.lam_h.is_finite() && y.lam_h < self.lam_h_min {
            self.lam_h_min = y.lam_h;
        }
        if !stability_ok(y, scalar_active) {
            self.stable_all = false;
        }
        if !perturbative_ok(y) {
            self.pert_pass = false;
            self.landau_pole = true;
        }
        let (a0_seen, unitarity_ok) = unitarity_observe(y);
        if a0_seen > self.max_a0_seen {
            self.max_a0_seen = a0_seen;
        }
        if !unitarity_ok {
            self.unitarity_pass = false;
        }
    }
}

// Lean4-Anchor: E8Simulator.HiggsSinglet.convention_i_kappa_lambda_exact_cancellation
fn apply_singlet_match(y: &mut Couplings, m: SingletMatch) {
    y.lam_h += m.dlam_tree;
    y.lam_hs = m.lam_hs;
    y.lam_s = m.lam_s;
}

/// 在口徑 B 將 SM 規範槽 `(g1, g2, g3)` 轉為 `PS-3` 槽 `(g4, g2L, g2R)`。
fn to_ps3_basis(c: &Couplings) -> Option<Couplings> {
    let a1 = 4.0 * PI / (c.g1 * c.g1);
    let a2 = 4.0 * PI / (c.g2 * c.g2);
    let a3 = 4.0 * PI / (c.g3 * c.g3);
    let a2r = 5.0 / 3.0 * a1 - 2.0 / 3.0 * a3;
    if !(a2r.is_finite() && a2r > 0.0 && a2.is_finite() && a3.is_finite()) {
        return None;
    }
    let mut out = *c;
    out.g1 = (4.0 * PI / a3).sqrt();
    out.g2 = (4.0 * PI / a2).sqrt();
    out.g3 = (4.0 * PI / a2r).sqrt();
    Some(out)
}

/// 由目前槽位取得餵給 SM/標量 `beta` 的等效 `(g1, g2, g3)`。
fn effective_sm_gauge(c: &Couplings, ps3_active: bool) -> [f64; 3] {
    if !ps3_active {
        return [c.g1, c.g2, c.g3];
    }
    let a4 = 4.0 * PI / (c.g1 * c.g1);
    let a2r = 4.0 * PI / (c.g3 * c.g3);
    let a1 = 0.6 * a2r + 0.4 * a4;
    let g1 = (4.0 * PI / a1).sqrt();
    [g1, c.g2, c.g1]
}

fn alpha_inv_effective(c: &Couplings, ps3_active: bool) -> [f64; 3] {
    let g = effective_sm_gauge(c, ps3_active);
    [
        4.0 * PI / (g[0] * g[0]),
        4.0 * PI / (g[1] * g[1]),
        4.0 * PI / (g[2] * g[2]),
    ]
}

fn derivative(c: &Couplings, ps3: Option<&GaugeBeta>) -> Couplings {
    match ps3 {
        None => beta_total(c),
        Some(beta) => {
            let g = effective_sm_gauge(c, true);
            let mut sm = *c;
            sm.g1 = g[0];
            sm.g2 = g[1];
            sm.g3 = g[2];
            let matter = beta_total(&sm);
            let k1 = 1.0 / (16.0 * PI * PI);
            let k2 = k1 * k1;
            let gs = [c.g1, c.g2, c.g3];
            let sq = [gs[0] * gs[0], gs[1] * gs[1], gs[2] * gs[2]];
            let mut dg = [0.0_f64; 3];
            for i in 0..3 {
                let mut sum2 = 0.0;
                for j in 0..3 {
                    sum2 += beta.b2[i][j] * sq[j];
                }
                dg[i] = gs[i] * sq[i] * (k1 * beta.b1[i] + k2 * sum2);
            }
            Couplings {
                g1: dg[0],
                g2: dg[1],
                g3: dg[2],
                yt: matter.yt,
                yb: matter.yb,
                ytau: matter.ytau,
                ynu: matter.ynu,
                lam_h: matter.lam_h,
                lam_hs: matter.lam_hs,
                lam_s: matter.lam_s,
            }
        }
    }
}

fn rk4_step(y: &Couplings, h: f64, ps3: Option<&GaugeBeta>) -> Couplings {
    let k1 = derivative(y, ps3);
    let y2 = y.add_scaled(&k1, 0.5 * h);
    let k2 = derivative(&y2, ps3);
    let y3 = y.add_scaled(&k2, 0.5 * h);
    let k3 = derivative(&y3, ps3);
    let y4 = y.add_scaled(&k3, h);
    let k4 = derivative(&y4, ps3);
    y.add_scaled(&k1, h / 6.0)
        .add_scaled(&k2, h / 3.0)
        .add_scaled(&k3, h / 3.0)
        .add_scaled(&k4, h / 6.0)
}

fn locate_zero(y0: &Couplings, h: f64, ps3: Option<&GaugeBeta>) -> f64 {
    let mut lo = 0.0_f64;
    let mut hi = h;
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        let ym = rk4_step(y0, mid, ps3);
        if ym.lam_h > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn integrate_segment(
    mut y: Couplings,
    mut t: f64,
    t_end: f64,
    dt: f64,
    ps3: Option<&GaugeBeta>,
    scalar_active: bool,
    tracker: &mut Tracker,
) -> Couplings {
    while t < t_end - 1.0e-14 {
        let mut h = dt;
        if t + h > t_end {
            h = t_end - t;
        }
        if h <= 0.0 {
            break;
        }
        let y_next = rk4_step(&y, h, ps3);
        if !y_next.all_finite() || y_next.max_scalar_abs() >= PERTURBATIVITY_LIMIT {
            tracker.observe(&y_next, scalar_active);
            return y;
        }
        if tracker.mu_inst_t.is_none() && y.lam_h > 0.0 && y_next.lam_h <= 0.0 {
            let frac = locate_zero(&y, h, ps3);
            tracker.mu_inst_t = Some(t + frac);
        }
        tracker.observe(&y_next, scalar_active);
        t += h;
        y = y_next;
        if tracker.landau_pole {
            return y;
        }
    }
    y
}

/// 執行分段 RK4 RGE，起跑於 `m_t`，終點為島 2 的 `Lambda_UV`。
pub fn run_rge(initial: Couplings, m_t_gev: f64, config: RgeConfig) -> RgeRun {
    let t_start = m_t_gev.ln();
    let t_end = ISLAND2_LAMBDA_UV_GEV.ln();
    let t_island1 = ISLAND1_LAMBDA_UV_GEV.ln();
    let t_gut = PS3_M_GUT_GEV.ln();
    let tol = 1.0e-12;

    let mut y = initial;
    let mut scalar_active = y.lam_s != 0.0 || y.lam_hs != 0.0;

    if let (Some(m_sigma), Some(matching)) = (config.m_sigma_gev, config.singlet_match) {
        if m_sigma.ln() <= t_start + tol {
            apply_singlet_match(&mut y, matching);
            scalar_active = true;
        }
    }
    let mut ps3_active = false;
    let ps3_beta = if config.scheme == GaugeScheme::Ps3Bridge {
        Some(ps3_gauge_beta(3))
    } else {
        None
    };
    if config.scheme == GaugeScheme::Ps3Bridge && config.m_ps_gev.ln() <= t_start + tol {
        if let Some(converted) = to_ps3_basis(&y) {
            y = converted;
            ps3_active = true;
        } else {
            let a0 = unitarity_max_a0(&y);
            return RgeRun {
                end_couplings: y,
                lam_h_island1: f64::NAN,
                lam_s_island1: f64::NAN,
                lam_h_island2: f64::NAN,
                lam_s_island2: f64::NAN,
                lam_h_gut: f64::NAN,
                lam_s_gut: f64::NAN,
                mu_inst_gev: None,
                lam_h_min: f64::NAN,
                stable_all: false,
                pert_pass: false,
                max_a0_seen: if a0.is_finite() { a0 } else { f64::INFINITY },
                unitarity_pass: false,
                landau_pole: true,
                completed: false,
                alpha_inv_gut: [f64::NAN; 3],
            };
        }
    }
    if let Some(m_r) = config.m_r_gev {
        if m_r.ln() <= t_start + tol && config.ynu_at_mr > 0.0 {
            y.ynu = config.ynu_at_mr;
        }
    }

    let mut tracker = Tracker::new(&y, scalar_active, t_start);

    let mut times = vec![t_start, t_gut, t_island1, t_end];
    let mut t_sigma = None;
    if let (Some(m_sigma), Some(_)) = (config.m_sigma_gev, config.singlet_match) {
        let ts = m_sigma.ln();
        if ts > t_start + tol && ts < t_end - tol {
            t_sigma = Some(ts);
            times.push(ts);
        }
    }
    let mut t_mr = None;
    if let Some(m_r) = config.m_r_gev {
        let tr = m_r.ln();
        if config.ynu_at_mr > 0.0 && tr > t_start + tol && tr < t_end - tol {
            t_mr = Some(tr);
            times.push(tr);
        }
    }
    let mut t_ps = None;
    if config.scheme == GaugeScheme::Ps3Bridge {
        let tp = config.m_ps_gev.ln();
        if tp > t_start + tol && tp < t_end - tol {
            t_ps = Some(tp);
            times.push(tp);
        }
    }
    times.sort_by(|a, b| a.total_cmp(b));
    let mut unique_times: Vec<f64> = Vec::with_capacity(times.len());
    for &t in &times {
        let duplicate = unique_times
            .last()
            .is_some_and(|last| (t - *last).abs() <= 1.0e-13);
        if !duplicate {
            unique_times.push(t);
        }
    }

    let mut lam_h_island1 = f64::NAN;
    let mut lam_s_island1 = f64::NAN;
    let mut lam_h_island2 = f64::NAN;
    let mut lam_s_island2 = f64::NAN;
    let mut lam_h_gut = f64::NAN;
    let mut lam_s_gut = f64::NAN;
    let mut alpha_inv_gut = [f64::NAN; 3];
    let mut cur_t = t_start;
    let mut completed = true;

    for &tb in &unique_times {
        if tb > cur_t + 1.0e-15 {
            let ps3_ref = if ps3_active { ps3_beta.as_ref() } else { None };
            y = integrate_segment(
                y,
                cur_t,
                tb,
                config.dt,
                ps3_ref,
                scalar_active,
                &mut tracker,
            );
            cur_t = tb;
        }
        if tracker.landau_pole {
            completed = false;
            break;
        }
        let mut event_applied = false;
        if let Some(ts) = t_sigma {
            if (tb - ts).abs() <= tol {
                if let Some(matching) = config.singlet_match {
                    apply_singlet_match(&mut y, matching);
                    scalar_active = true;
                    event_applied = true;
                }
            }
        }
        if let Some(tr) = t_mr {
            if (tb - tr).abs() <= tol && config.ynu_at_mr > 0.0 {
                y.ynu = config.ynu_at_mr;
                event_applied = true;
            }
        }
        if let Some(tp) = t_ps {
            if (tb - tp).abs() <= tol {
                if let Some(converted) = to_ps3_basis(&y) {
                    y = converted;
                    ps3_active = true;
                    event_applied = true;
                } else {
                    tracker.pert_pass = false;
                    tracker.landau_pole = true;
                    completed = false;
                    break;
                }
            }
        }
        if event_applied {
            tracker.observe(&y, scalar_active);
            if tracker.landau_pole {
                completed = false;
                break;
            }
        }
        if (tb - t_gut).abs() <= tol {
            lam_h_gut = y.lam_h;
            lam_s_gut = y.lam_s;
            alpha_inv_gut = alpha_inv_effective(&y, ps3_active);
        }
        if (tb - t_island1).abs() <= tol {
            lam_h_island1 = y.lam_h;
            lam_s_island1 = y.lam_s;
        }
        if (tb - t_end).abs() <= tol {
            lam_h_island2 = y.lam_h;
            lam_s_island2 = y.lam_s;
        }
    }

    let mu_inst_gev = tracker.mu_inst_t.map(f64::exp);
    let unitarity_pass = tracker.unitarity_pass
        && tracker.max_a0_seen <= 0.5
        && y.all_finite()
        && y.lam_hs.abs() <= PERTURBATIVITY_LIMIT;
    RgeRun {
        end_couplings: y,
        lam_h_island1,
        lam_s_island1,
        lam_h_island2,
        lam_s_island2,
        lam_h_gut,
        lam_s_gut,
        mu_inst_gev,
        lam_h_min: tracker.lam_h_min,
        stable_all: tracker.stable_all,
        pert_pass: tracker.pert_pass,
        max_a0_seen: tracker.max_a0_seen,
        unitarity_pass,
        landau_pole: tracker.landau_pole,
        completed,
        alpha_inv_gut,
    }
}

/// 純 SM 基準執行：由 Buttazzo 匹配起跑並跑至島 2 `Lambda_UV`。
pub fn run_pure_sm(m_h: f64, m_t: f64, m_w: f64, alpha_s: f64, dt: f64) -> RgeRun {
    run_rge(
        initial_couplings_sm(m_h, m_t, m_w, alpha_s),
        m_t,
        RgeConfig::eft(dt),
    )
}

/// 由 `m_t` 積分到一組升冪能標 `mus` 並取回沿途耦合值（診斷用，僅支援 EFT 口徑與單態門檻）。
pub fn couplings_along(init: Couplings, m_t: f64, mus: &[f64], cfg: RgeConfig) -> Vec<Couplings> {
    let t0 = m_t.ln();
    let tol = 1.0e-12;
    let mut y = init;
    let mut scalar_active = y.lam_s != 0.0 || y.lam_hs != 0.0;
    if let (Some(ms), Some(m)) = (cfg.m_sigma_gev, cfg.singlet_match) {
        if ms.ln() <= t0 + tol {
            apply_singlet_match(&mut y, m);
            scalar_active = true;
        }
    }
    let t_sigma = match (cfg.m_sigma_gev, cfg.singlet_match) {
        (Some(ms), Some(_)) if ms.ln() > t0 + tol => Some(ms.ln()),
        _ => None,
    };
    let mut tracker = Tracker::new(&y, scalar_active, t0);
    let mut cur_t = t0;
    let mut out = Vec::with_capacity(mus.len());
    for &mu in mus {
        let t_target = mu.ln();
        if let Some(ts) = t_sigma {
            if ts > cur_t + 1.0e-15 && ts < t_target - 1.0e-15 {
                y = integrate_segment(y, cur_t, ts, cfg.dt, None, scalar_active, &mut tracker);
                cur_t = ts;
                if let Some(m) = cfg.singlet_match {
                    apply_singlet_match(&mut y, m);
                    scalar_active = true;
                    tracker.observe(&y, scalar_active);
                }
            }
        }
        if !tracker.landau_pole && t_target > cur_t + 1.0e-15 {
            y = integrate_segment(
                y,
                cur_t,
                t_target,
                cfg.dt,
                None,
                scalar_active,
                &mut tracker,
            );
            cur_t = t_target;
        }
        out.push(y);
    }
    out
}

/// 單點版：積分到 `mu`。
pub fn couplings_at_mu(y: Couplings, m_t: f64, mu: f64, cfg: RgeConfig) -> Couplings {
    couplings_along(y, m_t, &[mu], cfg)[0]
}
