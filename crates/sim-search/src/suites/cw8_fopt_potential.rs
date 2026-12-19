//! v0.8-W3 Zone B：D6 雙場強一級電弱相變 0D Daisy 有效勢與 1D O(3) 徑向 bounce。
//! 0D：V_HT+Daisy 退化溫度 T_c（兩極小 v_c/T_c）＋完整 1-loop CW/J_B/J_F/Daisy 交叉驗證。
//! 1D：路徑族弧長重參數化、60 步 overshoot/undershoot 打靶、黃金分割 alpha_b、Derrick 維里鎖、S3/T_n=140。
use crate::suites::common::{SuiteError, SuiteResult};
use crate::suites::cw8_ewpo_sobol::{GL16_NODES, GL16_WEIGHTS};
use crate::suites::cw8_higgs_inputs::{
    invert_from_lam_s, M_H_POLE_GEV, M_W_POLE_GEV, M_Z_POLE_GEV, V_EW_GEV,
};
use std::f64::consts::PI;
const G2: f64 = 0.64779;
const GY: f64 = 0.35830;
const YT: f64 = 0.93690;
/// 四次勢正則化尺度（GeV）。
pub const EPS_REG: f64 = 1.0e-3;
const RHO_MAX: f64 = 120.0;
const DR: f64 = 0.04;
/// 規約 I 雙場模型參數。
#[derive(Debug, Clone, Copy, PartialEq)]
#[rustfmt::skip]
pub struct ModelParams { pub lam_h: f64, pub lam_hs: f64, pub lam_s: f64, pub mu_h2: f64, pub mu_s2: f64, pub c_h: f64, pub c_s: f64 }
/// E_SM = (2 m_W^3 + m_Z^3)/(4 pi v^3)。
#[rustfmt::skip]
pub fn e_sm() -> f64 { (2.0 * M_W_POLE_GEV.powi(3) + M_Z_POLE_GEV.powi(3)) / (4.0 * PI * V_EW_GEV.powi(3)) }
#[rustfmt::skip]
fn thermal_coeffs(lh: f64, lhs: f64, ls: f64) -> (f64, f64) {
    ((3.0 * G2 * G2 + GY * GY) / 16.0 + YT * YT / 4.0 + lh / 2.0 + lhs / 12.0, ls / 4.0 + lhs / 3.0)
}
/// Z2 守恆相模型（sin(theta)=0）。
#[rustfmt::skip]
pub fn z2_model(m_sigma: f64, lam_hs: f64, lam_s: f64) -> ModelParams {
    let v = V_EW_GEV;
    let lam_h = M_H_POLE_GEV * M_H_POLE_GEV / (2.0 * v * v);
    let (c_h, c_s) = thermal_coeffs(lam_h, lam_hs, lam_s);
    ModelParams { lam_h, lam_hs, lam_s, mu_h2: lam_h * v * v, mu_s2: lam_hs * v * v - m_sigma * m_sigma, c_h, c_s }
}
/// Z2 破缺支模型（規約 I）。
#[rustfmt::skip]
pub fn broken_model(m_sigma: f64, sin_theta: f64, lam_s: f64) -> ModelParams {
    let v = V_EW_GEV;
    let inv = invert_from_lam_s(M_H_POLE_GEV, m_sigma, sin_theta, lam_s, v);
    let vs2 = inv.v_sigma_gev * inv.v_sigma_gev;
    let (c_h, c_s) = thermal_coeffs(inv.lam_h, inv.lam_hs, lam_s);
    ModelParams { lam_h: inv.lam_h, lam_hs: inv.lam_hs, lam_s, mu_h2: inv.lam_h * v * v + inv.lam_hs * vs2, mu_s2: lam_s * vs2 + inv.lam_hs * v * v, c_h, c_s }
}
/// 高溫＋Daisy 雙場有效勢 V_HT+Daisy(h,s;T)（GeV^4）。
#[rustfmt::skip]
pub fn potential_ht(h: f64, s: f64, t: f64, p: &ModelParams) -> f64 {
    let (h2, s2) = (h * h, s * s);
    let ah = -p.mu_h2 + p.c_h * t * t;
    let as_ = -p.mu_s2 + p.c_s * t * t;
    0.5 * ah * h2 + 0.5 * as_ * s2 + 0.25 * p.lam_h * h2 * h2 + 0.5 * p.lam_hs * h2 * s2 + 0.25 * p.lam_s * s2 * s2 - e_sm() * t * (h2 + EPS_REG * EPS_REG).powf(1.5)
}
/// 無因次位能 U(x,y;T)=V(Tx,Ty;T)/T^4。
#[rustfmt::skip]
pub fn potential_ht_dimless(x: f64, y: f64, t: f64, p: &ModelParams) -> f64 {
    let (x2, y2) = (x * x, y * y);
    let ah = (-p.mu_h2 + p.c_h * t * t) / (t * t);
    let as_ = (-p.mu_s2 + p.c_s * t * t) / (t * t);
    0.5 * ah * x2 + 0.5 * as_ * y2 + 0.25 * p.lam_h * x2 * x2 + 0.5 * p.lam_hs * x2 * y2 + 0.25 * p.lam_s * y2 * y2 - e_sm() * (x2 + (EPS_REG / t).powi(2)).powf(1.5)
}
/// 無因次位能梯度。
#[rustfmt::skip]
pub fn potential_grad_dimless(x: f64, y: f64, t: f64, p: &ModelParams) -> (f64, f64) {
    let ah = (-p.mu_h2 + p.c_h * t * t) / (t * t);
    let as_ = (-p.mu_s2 + p.c_s * t * t) / (t * t);
    let r = (x * x + (EPS_REG / t).powi(2)).sqrt();
    (ah * x + p.lam_h * x.powi(3) + p.lam_hs * x * y * y - 3.0 * e_sm() * x * r, as_ * y + p.lam_s * y.powi(3) + p.lam_hs * x * x * y)
}
#[rustfmt::skip]
fn h_axis_root(t: f64, p: &ModelParams) -> Option<f64> {
    let ah = -p.mu_h2 + p.c_h * t * t;
    if 3.0 * e_sm() * t * t <= ah * t { return None; }
    let mut h = ((3.0 * e_sm() * t * t * t - ah) / p.lam_h).max(0.0).sqrt();
    if h <= 0.0 { return None; }
    for _ in 0..60 {
        let r = (h * h + EPS_REG * EPS_REG).sqrt();
        let df = 2.0 * p.lam_h * h - 3.0 * e_sm() * t * h / r;
        if df.abs() < 1.0e-18 { break; }
        let next = h - (p.lam_h * h * h + ah - 3.0 * e_sm() * t * r) / df;
        if next <= 0.0 { break; }
        let done = (next - h).abs() < 1.0e-13;
        h = next;
        if done { break; }
    }
    (h > 0.0).then_some(h)
}
#[rustfmt::skip]
fn s_axis_value(t: f64, p: &ModelParams) -> Option<f64> {
    let as_ = -p.mu_s2 + p.c_s * t * t;
    (as_ < 0.0 && p.lam_s > 0.0).then(|| (-as_ / p.lam_s).sqrt())
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
enum MinKind { Origin, SAxis, HAxis, Mixed }
#[derive(Debug, Clone, Copy)]
#[rustfmt::skip]
struct Vacuum { kind: MinKind, h: f64, s: f64, v: f64 }
#[rustfmt::skip]
fn mixed_stationary(t: f64, p: &ModelParams) -> Option<(f64, f64)> {
    let ah = -p.mu_h2 + p.c_h * t * t;
    let as_ = -p.mu_s2 + p.c_s * t * t;
    let det = p.lam_h * p.lam_s - p.lam_hs * p.lam_hs;
    if det.abs() < 1.0e-14 { return None; }
    let h2 = (p.lam_s * (3.0 * e_sm() * t * t * t - ah) + p.lam_hs * as_) / det;
    if h2 <= 0.0 { return None; }
    let s2 = (-as_ - p.lam_hs * h2) / p.lam_s;
    if s2 <= 0.0 { return None; }
    let (mut h, mut s) = (h2.sqrt(), s2.sqrt());
    for _ in 0..80 {
        let r = (h * h + EPS_REG * EPS_REG).sqrt();
        let e3 = 3.0 * e_sm() * t;
        let gh = ah * h + p.lam_h * h.powi(3) + p.lam_hs * h * s * s - e3 * h * r;
        let gs = as_ * s + p.lam_s * s.powi(3) + p.lam_hs * h * h * s;
        let hh = ah + 3.0 * p.lam_h * h * h + p.lam_hs * s * s - e3 * r - e3 * h * h / r;
        let ss = as_ + 3.0 * p.lam_s * s * s + p.lam_hs * h * h;
        let hs = 2.0 * p.lam_hs * h * s;
        let d = hh * ss - hs * hs;
        if d.abs() < 1.0e-18 { return None; }
        let (dh, ds) = ((ss * gh - hs * gs) / d, (-hs * gh + hh * gs) / d);
        h -= dh; s -= ds;
        if h <= 0.0 || s <= 0.0 { return None; }
        if dh.abs() + ds.abs() < 1.0e-11 { break; }
    }
    Some((h, s))
}
#[rustfmt::skip]
fn minima_at(t: f64, p: &ModelParams) -> Vec<Vacuum> {
    let ah = -p.mu_h2 + p.c_h * t * t;
    let as_ = -p.mu_s2 + p.c_s * t * t;
    let (tiny, e3) = (3.0 * e_sm() * t * EPS_REG, 3.0 * e_sm() * t);
    let mut out = Vec::new();
    if ah - tiny > 0.0 && as_ > 0.0 { out.push(Vacuum { kind: MinKind::Origin, h: 0.0, s: 0.0, v: potential_ht(0.0, 0.0, t, p) }); }
    if let Some(ws) = s_axis_value(t, p) {
        if ah + p.lam_hs * ws * ws - tiny > 0.0 { out.push(Vacuum { kind: MinKind::SAxis, h: 0.0, s: ws, v: potential_ht(0.0, ws, t, p) }); }
    }
    if let Some(h) = h_axis_root(t, p) {
        let r = (h * h + EPS_REG * EPS_REG).sqrt();
        if ah + 3.0 * p.lam_h * h * h - e3 * r - e3 * h * h / r > 0.0 && as_ + p.lam_hs * h * h > 0.0 {
            out.push(Vacuum { kind: MinKind::HAxis, h, s: 0.0, v: potential_ht(h, 0.0, t, p) });
        }
    }
    if let Some((h, s)) = mixed_stationary(t, p) {
        let r = (h * h + EPS_REG * EPS_REG).sqrt();
        let hh = ah + 3.0 * p.lam_h * h * h + p.lam_hs * s * s - e3 * r - e3 * h * h / r;
        let ss = as_ + 3.0 * p.lam_s * s * s + p.lam_hs * h * h;
        let hs = 2.0 * p.lam_hs * h * s;
        if hh > 0.0 && ss > 0.0 && hh * ss - hs * hs > 0.0 { out.push(Vacuum { kind: MinKind::Mixed, h, s, v: potential_ht(h, s, t, p) }); }
    }
    out
}
#[rustfmt::skip]
fn ew_and_false(t: f64, p: &ModelParams) -> Option<(Vacuum, Vacuum)> {
    let mins = minima_at(t, p);
    let ew = mins.iter().filter(|m| m.h > 1.0e-9 && matches!(m.kind, MinKind::HAxis | MinKind::Mixed)).max_by(|a, b| a.h.total_cmp(&b.h)).copied()?;
    let fake = mins.iter().filter(|m| matches!(m.kind, MinKind::SAxis | MinKind::Origin)).max_by(|a, b| a.v.total_cmp(&b.v)).copied()?;
    Some((ew, fake))
}
#[rustfmt::skip]
fn find_bracket<F: Fn(f64) -> Option<f64>>(f: &F, lo: f64, hi: f64, n: usize) -> Option<(f64, f64)> {
    let (ln_lo, span) = (lo.ln(), (hi / lo).ln());
    let mut prev: Option<(f64, f64)> = None;
    for i in 0..n {
        let t = (ln_lo + span * i as f64 / (n - 1) as f64).exp();
        if let Some(d) = f(t) {
            if let Some((tp, dp)) = prev { if dp < 0.0 && d >= 0.0 { return Some((tp, t)); } }
            prev = Some((t, d));
        } else { prev = None; }
    }
    None
}
#[rustfmt::skip]
fn bisect_zero<F: Fn(f64) -> f64>(f: &F, mut lo: f64, mut hi: f64, iters: usize) -> f64 {
    for _ in 0..iters {
        let mid = 0.5 * (lo + hi);
        if f(mid) < 0.0 { lo = mid; } else { hi = mid; }
    }
    0.5 * (lo + hi)
}
/// 0D 退化溫度結果。
#[derive(Debug, Clone, Copy, PartialEq)]
#[rustfmt::skip]
pub struct DegeneratePoint { pub t_c: f64, pub v_c: f64, pub w_s: f64, pub vc_over_tc: f64, pub strong_fopt: bool }
/// 兩極小退化溫度 T_c 精確二分。
#[rustfmt::skip]
pub fn degenerate_tc(p: &ModelParams) -> Option<DegeneratePoint> {
    let f = |t: f64| ew_and_false(t, p).map(|(ew, fake)| ew.v - fake.v);
    let (lo, hi) = find_bracket(&f, 0.5, 2500.0, 4000)?;
    let t_c = bisect_zero(&|t| f(t).unwrap_or(f64::INFINITY), lo, hi, 90);
    let (ew, fake) = ew_and_false(t_c, p)?;
    let vc_over_tc = ew.h.abs() / t_c;
    Some(DegeneratePoint { t_c, v_c: ew.h.abs(), w_s: fake.s, vc_over_tc, strong_fopt: vc_over_tc > 1.0 })
}
#[rustfmt::skip]
fn thermal_j(y: f64, boson: bool) -> f64 {
    let mut sum = 0.0;
    for i in 0..8 {
        for sign in [-1.0_f64, 1.0] {
            let z = 8.0 * (1.0 + sign * GL16_NODES[i]);
            let r = (z * z + y).sqrt();
            let arg = if boson { let one = 1.0 - (-r).exp(); if one <= 0.0 { -50.0 } else { one.ln() } } else { (1.0 + (-r).exp()).ln() };
            sum += GL16_WEIGHTS[i] * z * z * arg;
        }
    }
    8.0 * sum
}
/// 完整 1-loop MS-bar CW ＋ 熱函數 J_B/J_F ＋ Arnold--Espinosa Daisy 環圖。
#[rustfmt::skip]
pub fn one_loop_daisy_potential(h: f64, s: f64, t: f64, p: &ModelParams) -> f64 {
    let (mu, t2) = (V_EW_GEV, t * t);
    let mut v = -0.5 * p.mu_h2 * h * h - 0.5 * p.mu_s2 * s * s + 0.25 * p.lam_h * h.powi(4) + 0.5 * p.lam_hs * h * h * s * s + 0.25 * p.lam_s * s.powi(4);
    let (pi_h, pi_s) = (p.c_h * t2, p.c_s * t2);
    let gs = G2 * G2 + GY * GY;
    let species: [(f64, f64, bool, f64); 6] = [
        (G2 * G2 * h * h / 4.0, 6.0, false, 11.0 / 6.0 * G2 * G2 * t2),
        (gs * h * h / 4.0, 3.0, false, 11.0 / 6.0 * gs * t2),
        (YT * YT * h * h / 2.0, 12.0, true, 0.0),
        (-p.mu_h2 + 3.0 * p.lam_h * h * h + p.lam_hs * s * s, 1.0, false, pi_h),
        (-p.mu_h2 + p.lam_h * h * h + p.lam_hs * s * s, 3.0, false, pi_h),
        (-p.mu_s2 + 3.0 * p.lam_s * s * s + p.lam_hs * h * h, 1.0, false, pi_s),
    ];
    for &(m2, n, fermion, pi) in &species {
        let ma = m2.abs().max(1.0e-8);
        let m4 = ma * ma;
        let cw = n * m4 / (64.0 * PI * PI) * ((ma / (mu * mu)).ln() - 1.5);
        let th = n * t2 * t2 / (2.0 * PI * PI) * thermal_j(ma / t2, !fermion);
        v += if fermion { -(cw + th) } else { cw + th };
        if !fermion && pi > 0.0 { v -= t / (12.0 * PI) * n * ((m2 + pi).max(0.0).powf(1.5) - m2.max(0.0).powf(1.5)); }
    }
    v
}
#[rustfmt::skip]
fn minimize_1d<F: Fn(f64) -> f64>(f: &F, lo: f64, hi: f64, coarse: usize, iters: usize) -> (f64, f64) {
    let (mut best_x, mut best_v) = (lo, f(lo));
    for i in 1..=coarse {
        let x = lo + (hi - lo) * i as f64 / coarse as f64;
        let v = f(x);
        if v < best_v { best_v = v; best_x = x; }
    }
    let step = (hi - lo) / coarse as f64;
    let (mut a, mut b) = ((best_x - step).max(lo), (best_x + step).min(hi));
    let gr = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - gr * (b - a), a + gr * (b - a));
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..iters {
        if (b - a).abs() < 1.0e-4 { break; }
        if fc < fd { b = d; d = c; fd = fc; c = b - gr * (b - a); fc = f(c); }
        else { a = c; c = d; fc = fd; d = a + gr * (b - a); fd = f(d); }
    }
    let x = 0.5 * (a + b);
    (x, f(x))
}
#[rustfmt::skip]
fn one_loop_vc_over_tc(p: &ModelParams, hint: f64) -> Option<f64> {
    let eval = |t: f64| -> (f64, f64) {
        let (h, ve) = minimize_1d(&|x| one_loop_daisy_potential(x, 0.0, t, p), 0.5, 360.0, 14, 32);
        let (_, vf) = minimize_1d(&|x| one_loop_daisy_potential(0.0, x, t, p), 0.0, 520.0, 14, 32);
        (h, ve - vf)
    };
    let f = |t: f64| { let (h, diff) = eval(t); Some(if h > 1.0 { diff } else { 1.0 }) };
    let (lo, hi) = find_bracket(&f, 0.1 * hint, 4.0 * hint, 44)?;
    let t_c = bisect_zero(&|t| f(t).unwrap_or(1.0), lo, hi, 30);
    let (h, _) = minimize_1d(&|x| one_loop_daisy_potential(x, 0.0, t_c, p), 0.5, 360.0, 14, 36);
    Some(h / t_c)
}
/// 0D FOPT 相變表列。
#[derive(Debug, Clone, PartialEq)]
#[rustfmt::skip]
pub struct FoptPhaseRow { pub label: String, pub m_sigma: f64, pub lam_s: f64, pub lam_hs: f64, pub t_c: f64, pub v_c: f64, pub vc_over_tc: f64, pub strong_fopt: bool, pub vc_over_tc_daisy1l: f64 }
#[rustfmt::skip]
fn phase_row(label: String, m_sigma: f64, lam_s: f64, lam_hs: f64, p: &ModelParams) -> FoptPhaseRow {
    match degenerate_tc(p) {
        Some(d) => FoptPhaseRow { label, m_sigma, lam_s, lam_hs, t_c: d.t_c, v_c: d.v_c, vc_over_tc: d.vc_over_tc, strong_fopt: d.strong_fopt, vc_over_tc_daisy1l: one_loop_vc_over_tc(p, d.t_c).unwrap_or(0.0) },
        None => FoptPhaseRow { label, m_sigma, lam_s, lam_hs, t_c: f64::NAN, v_c: 0.0, vc_over_tc: 0.0, strong_fopt: false, vc_over_tc_daisy1l: 0.0 },
    }
}
/// 0D 掃描：破缺支 750/1000 GeV（NO_STRONG_FOPT）＋黃金窗 116/118/120/122/125/130 GeV。
#[rustfmt::skip]
pub fn zero_d_scan() -> SuiteResult<Vec<FoptPhaseRow>> {
    let mut rows = Vec::new();
    for &(m_sigma, sin_theta, lam_s) in &[(750.0_f64, 0.1475_f64, 0.18_f64), (1000.0, 0.11, 0.18)] {
        let p = broken_model(m_sigma, sin_theta, lam_s);
        rows.push(phase_row(format!("broken {m_sigma:.0} GeV"), m_sigma, lam_s, p.lam_hs, &p));
    }
    for m_sigma in [116.0_f64, 118.0, 120.0, 122.0, 125.0, 130.0] {
        let p = z2_model(m_sigma, 0.296, 0.05);
        rows.push(phase_row(format!("golden {m_sigma:.0} GeV"), m_sigma, 0.05, 0.296, &p));
    }
    Ok(rows)
}
#[derive(Clone, Debug)]
#[rustfmt::skip]
struct PathTable { l: f64, n: usize, dphi: f64, us: Vec<f64>, du: Vec<f64>, x: Vec<f64>, y: Vec<f64> }
#[rustfmt::skip]
fn build_path(t: f64, p: &ModelParams, alpha: f64) -> SuiteResult<PathTable> {
    let h_true = h_axis_root(t, p).ok_or_else(|| SuiteError::Numeric("no EW minimum".into()))?;
    let w_false = s_axis_value(t, p).ok_or_else(|| SuiteError::Numeric("no s-axis minimum".into()))?;
    let (v_t, w_t) = (h_true / t, w_false / t);
    let (m, n) = (500usize, 700usize);
    let dth = PI / 2.0 / m as f64;
    let (mut xs, mut ys, mut ss) = (Vec::new(), Vec::new(), Vec::new());
    let (mut s_len, mut px, mut py) = (0.0_f64, 0.0_f64, 0.0_f64);
    for i in 0..=m {
        let th = dth * i as f64;
        let f = 1.0 + alpha * (2.0 * th).sin().powi(2);
        let (x, y) = (v_t * th.cos() * f, w_t * th.sin() * f);
        if i > 0 { s_len += ((x - px).powi(2) + (y - py).powi(2)).sqrt(); }
        xs.push(x); ys.push(y); ss.push(s_len);
        px = x; py = y;
    }
    let (l, dphi) = (s_len, s_len / n as f64);
    let (mut xg, mut yg) = (Vec::new(), Vec::new());
    let mut j = 0usize;
    for k in 0..=n {
        let ph = dphi * k as f64;
        while j + 1 < m && ss[j + 1] < ph { j += 1; }
        let w = if ss[j + 1] > ss[j] { ((ph - ss[j]) / (ss[j + 1] - ss[j])).clamp(0.0, 1.0) } else { 0.0 };
        xg.push(xs[j] + w * (xs[j + 1] - xs[j]));
        yg.push(ys[j] + w * (ys[j + 1] - ys[j]));
    }
    let uf = potential_ht_dimless(xg[n], yg[n], t, p);
    let us: Vec<f64> = (0..=n).map(|k| potential_ht_dimless(xg[k], yg[k], t, p) - uf).collect();
    let mut du = vec![0.0_f64; n + 1];
    for k in 1..n { du[k] = (us[k + 1] - us[k - 1]) / (2.0 * dphi); }
    Ok(PathTable { l, n, dphi, us, du, x: xg, y: yg })
}
#[rustfmt::skip]
fn interp(vals: &[f64], l: f64, dphi: f64, n: usize, ph: f64) -> f64 {
    if ph <= 0.0 { return vals[0]; }
    if ph >= l { return vals[n]; }
    let s = ph / dphi;
    let k = (s as usize).min(n - 1);
    let w = s - k as f64;
    vals[k] * (1.0 - w) + vals[k + 1] * w
}
#[rustfmt::skip]
fn du_at(tab: &PathTable, ph: f64) -> f64 { interp(&tab.du, tab.l, tab.dphi, tab.n, ph) }
#[rustfmt::skip]
fn us_at(tab: &PathTable, ph: f64) -> f64 { interp(&tab.us, tab.l, tab.dphi, tab.n, ph) }
#[rustfmt::skip]
fn integrate(tab: &PathTable, phi0: f64, record: bool) -> (i8, f64, f64, Vec<f64>) {
    let d0 = du_at(tab, phi0);
    let (mut rho, mut phi, mut p) = (0.0_f64, phi0, 0.0_f64);
    let (mut kin, mut pot, mut status) = (0.0_f64, 0.0_f64, 0i8);
    let mut traj = Vec::new();
    let acc = |r: f64, ph: f64, vel: f64| du_at(tab, ph) - 2.0 * vel / r.max(1.0e-14);
    for step in 0..(RHO_MAX / DR) as usize {
        if rho == 0.0 {
            phi = phi0 + d0 * DR * DR / 6.0;
            p = d0 * DR / 3.0;
            kin += 0.25 * DR * DR * DR * p * p;
            pot += 0.5 * DR * DR * DR * us_at(tab, phi);
            rho = DR;
            if record { traj.push(phi); }
            continue;
        }
        let r2 = rho + 0.5 * DR;
        let (k1p, k1v) = (p, acc(rho, phi, p));
        let (p2, phi2) = (p + 0.5 * DR * k1v, phi + 0.5 * DR * k1p);
        let (k2p, k2v) = (p2, acc(r2, phi2, p2));
        let (p3, phi3) = (p + 0.5 * DR * k2v, phi + 0.5 * DR * k2p);
        let (k3p, k3v) = (p3, acc(r2, phi3, p3));
        let (p4, phi4) = (p + DR * k3v, phi + DR * k3p);
        let r4 = rho + DR;
        let (k4p, k4v) = (p4, acc(r4, phi4, p4));
        let phin = phi + DR / 6.0 * (k1p + 2.0 * k2p + 2.0 * k3p + k4p);
        let pn = p + DR / 6.0 * (k1v + 2.0 * k2v + 2.0 * k3v + k4v);
        kin += 0.5 * DR * (rho * rho * 0.5 * p * p + r4 * r4 * 0.5 * pn * pn);
        pot += 0.5 * DR * (rho * rho * us_at(tab, phi) + r4 * r4 * us_at(tab, phin));
        rho = r4; phi = phin; p = pn;
        if record { traj.push(phi); }
        if phi > tab.l + 0.02 { status = 1; break; }
        if p < 0.0 && step > 3 { status = -1; break; }
    }
    if status == 0 {
        if phi > tab.l - 1.0e-4 { status = 1; } else if p < 0.0 { status = -1; }
    }
    (status, kin, pot, traj)
}
#[rustfmt::skip]
fn shoot(tab: &PathTable, phi0: f64) -> (i8, f64, f64, f64) {
    let (st, kin, pot, _) = integrate(tab, phi0, false);
    (st, 4.0 * PI * (kin + pot), 4.0 * PI * kin, 4.0 * PI * pot)
}
#[rustfmt::skip]
fn bounce_for_path(tab: &PathTable) -> Option<(f64, f64, f64, f64)> {
    let mut kmax = 1usize;
    for k in 1..tab.n { if tab.us[k] > tab.us[kmax] { kmax = k; } }
    if tab.us[kmax] <= 0.0 { return None; }
    let phi_bar = kmax as f64 * tab.dphi;
    let (mut last_over, mut bracket) = (None::<f64>, None::<(f64, f64)>);
    let probe = |ph: f64, last_over: &mut Option<f64>, bracket: &mut Option<(f64, f64)>| {
        let st = shoot(tab, ph).0;
        if st == 1 { *last_over = Some(ph); }
        else if st == -1 { if let Some(lo) = *last_over { *bracket = Some((lo, ph)); } }
    };
    for i in 0..=80 {
        let ph = tab.l * 10.0_f64.powf(-12.0 + 12.0 * i as f64 / 80.0);
        if ph >= 0.5 * phi_bar { break; }
        probe(ph, &mut last_over, &mut bracket);
        if bracket.is_some() { break; }
    }
    if bracket.is_none() {
        for i in 0..=120 {
            let ph = 0.5 * phi_bar + 0.4999 * phi_bar * i as f64 / 120.0;
            probe(ph, &mut last_over, &mut bracket);
            if bracket.is_some() { break; }
        }
    }
    let (mut lo, mut hi) = bracket?;
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if shoot(tab, mid).0 == 1 { lo = mid; } else { hi = mid; }
    }
    let phi0 = 0.5 * (lo + hi);
    let (_, s, skin, spot) = shoot(tab, phi0);
    Some((s, skin, spot, phi0))
}
/// 1D O(3) 徑向 bounce 結果。
#[derive(Debug, Clone, Copy, PartialEq)]
#[rustfmt::skip]
pub struct BounceSolution { pub temperature: f64, pub alpha_b: f64, pub s3_over_t: f64, pub s3_kin_over_t: f64, pub s3_pot_over_t: f64, pub derrick_ratio: f64, pub phi0: f64, pub v_over_t: f64, pub w_over_t: f64 }
#[rustfmt::skip]
fn bounce_with_alpha(p: &ModelParams, t: f64, alpha_b: f64) -> SuiteResult<BounceSolution> {
    if !(t.is_finite() && t > 0.0 && alpha_b.is_finite()) { return Err(SuiteError::InvalidInput("invalid bounce input".into())); }
    let tab = build_path(t, p, alpha_b)?;
    let (s, skin, spot, phi0) = bounce_for_path(&tab).ok_or_else(|| SuiteError::Numeric("no bounce bracket".into()))?;
    Ok(BounceSolution {
        temperature: t, alpha_b, s3_over_t: s, s3_kin_over_t: skin, s3_pot_over_t: spot,
        derrick_ratio: if spot < 0.0 { skin / (-3.0 * spot) } else { f64::NAN },
        phi0, v_over_t: h_axis_root(t, p).unwrap_or(0.0) / t, w_over_t: s_axis_value(t, p).unwrap_or(0.0) / t,
    })
}
/// 指定溫度與 alpha_b 的 bounce。
#[rustfmt::skip]
pub fn bounce_at(m_sigma: f64, lam_hs: f64, lam_s: f64, temperature: f64, alpha_b: f64) -> SuiteResult<BounceSolution> {
    bounce_with_alpha(&z2_model(m_sigma, lam_hs, lam_s), temperature, alpha_b)
}
/// 對 alpha_b in [-0.35, 0.20] 黃金分割極小化 S3/T。
#[rustfmt::skip]
pub fn optimal_bounce_at(m_sigma: f64, lam_hs: f64, lam_s: f64, temperature: f64) -> SuiteResult<BounceSolution> {
    let p = z2_model(m_sigma, lam_hs, lam_s);
    let act = |al: f64| bounce_with_alpha(&p, temperature, al).map(|s| s.s3_over_t).unwrap_or(f64::INFINITY);
    let (mut a, mut b) = (-0.35_f64, 0.20_f64);
    let gr = (5.0_f64.sqrt() - 1.0) / 2.0;
    let (mut c, mut d) = (b - gr * (b - a), a + gr * (b - a));
    let (mut fc, mut fd) = (act(c), act(d));
    for _ in 0..8 {
        if fc < fd { b = d; d = c; fd = fc; c = b - gr * (b - a); fc = act(c); }
        else { a = c; c = d; fc = fd; d = a + gr * (b - a); fd = act(d); }
    }
    let mut best: Option<BounceSolution> = None;
    for al in [-0.35_f64, 0.20, a, b, c, d] {
        if let Ok(sol) = bounce_with_alpha(&p, temperature, al) {
            if best.map_or(true, |b| sol.s3_over_t < b.s3_over_t) { best = Some(sol); }
        }
    }
    best.ok_or_else(|| SuiteError::Numeric("no optimal bounce".into()))
}
/// 1D bounce 徑向輪廓。
#[derive(Debug, Clone, PartialEq)]
#[rustfmt::skip]
pub struct BounceProfile { pub temperature: f64, pub alpha_b: f64, pub rho: Vec<f64>, pub h_dim: Vec<f64>, pub s_dim: Vec<f64>, pub radius: f64, pub v_dim: f64, pub w_dim: f64 }
/// 1D bounce 徑向輪廓（供 3D DEC 初始化）。
#[rustfmt::skip]
pub fn bounce_profile(m_sigma: f64, lam_hs: f64, lam_s: f64, temperature: f64, alpha_b: f64) -> SuiteResult<BounceProfile> {
    let p = z2_model(m_sigma, lam_hs, lam_s);
    let tab = build_path(temperature, &p, alpha_b)?;
    let (_, _, _, phi0) = bounce_for_path(&tab).ok_or_else(|| SuiteError::Numeric("no bounce".into()))?;
    let (_, _, _, traj) = integrate(&tab, phi0, true);
    let mut rho = vec![0.0_f64];
    let mut h_dim = vec![interp(&tab.x, tab.l, tab.dphi, tab.n, phi0)];
    let mut s_dim = vec![interp(&tab.y, tab.l, tab.dphi, tab.n, phi0)];
    for (i, &ph) in traj.iter().enumerate() {
        rho.push((i + 1) as f64 * DR);
        h_dim.push(interp(&tab.x, tab.l, tab.dphi, tab.n, ph));
        s_dim.push(interp(&tab.y, tab.l, tab.dphi, tab.n, ph));
    }
    let v_dim = h_axis_root(temperature, &p).unwrap_or(0.0) / temperature;
    let w_dim = s_axis_value(temperature, &p).unwrap_or(0.0) / temperature;
    let half = 0.5 * v_dim;
    let mut radius = rho[rho.len() - 1];
    for i in 1..h_dim.len() {
        if h_dim[i] <= half && h_dim[i - 1] > half {
            let w = (h_dim[i - 1] - half) / (h_dim[i - 1] - h_dim[i]).max(1.0e-30);
            radius = rho[i - 1] + w * (rho[i] - rho[i - 1]);
            break;
        }
    }
    Ok(BounceProfile { temperature, alpha_b, rho, h_dim, s_dim, radius, v_dim, w_dim })
}
/// 成核溫度與 LISA 診斷。
#[derive(Debug, Clone, Copy, PartialEq)]
#[rustfmt::skip]
pub struct NucleationResult { pub t_n: f64, pub s3_over_t: f64, pub v_n_over_t_n: f64, pub alpha_b: f64, pub derrick_ratio: f64, pub alpha_gw: f64, pub beta_over_h: f64 }
#[rustfmt::skip]
fn vacuum_energy_diff(p: &ModelParams, t: f64) -> Option<f64> {
    let (ew, fake) = ew_and_false(t, p)?;
    Some(fake.v - ew.v)
}
/// 二分求解 S3(T_n)/T_n = 140.0。
#[rustfmt::skip]
pub fn nucleation(m_sigma: f64, lam_hs: f64, lam_s: f64) -> SuiteResult<Option<NucleationResult>> {
    let p = z2_model(m_sigma, lam_hs, lam_s);
    let Some(deg) = degenerate_tc(&p) else { return Ok(None); };
    let t_c = deg.t_c;
    let eval_fixed = |t: f64| bounce_with_alpha(&p, t, -0.35).ok().map(|s| s.s3_over_t);
    let (n, t_hi, t_lo) = (36usize, 0.999 * t_c, 0.45 * t_c);
    let (mut prev, mut bracket) = (None::<(f64, f64)>, None::<(f64, f64)>);
    for i in 0..n {
        let t = t_hi - (t_hi - t_lo) * i as f64 / (n - 1) as f64;
        let s = eval_fixed(t).unwrap_or(f64::INFINITY);
        if let Some((tp, sp)) = prev { if sp > 140.0 && s <= 140.0 { bracket = Some((t, tp)); break; } }
        prev = Some((t, s));
    }
    let Some((mut lo, mut hi)) = bracket else { return Ok(None); };
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if eval_fixed(mid).unwrap_or(f64::INFINITY) <= 140.0 { lo = mid; } else { hi = mid; }
    }
    let t_n = 0.5 * (lo + hi);
    let sol = optimal_bounce_at(m_sigma, lam_hs, lam_s, t_n)?;
    let dv = vacuum_energy_diff(&p, t_n).unwrap_or(0.0);
    let dt = 0.01 * t_n;
    let ddv_dt = (vacuum_energy_diff(&p, t_n + dt).unwrap_or(dv) - vacuum_energy_diff(&p, t_n - dt).unwrap_or(dv)) / (2.0 * dt);
    let rho_rad = PI * PI / 30.0 * 107.75 * t_n.powi(4);
    let alpha_gw = if rho_rad > 0.0 { (dv - t_n * ddv_dt) / rho_rad } else { 0.0 };
    let ds_dt = match (
        bounce_with_alpha(&p, t_n + dt, sol.alpha_b).ok().map(|s| s.s3_over_t),
        bounce_with_alpha(&p, t_n - dt, sol.alpha_b).ok().map(|s| s.s3_over_t),
    ) {
        (Some(a), Some(b)) => (a - b) / (2.0 * dt),
        _ => 0.0,
    };
    Ok(Some(NucleationResult {
        t_n, s3_over_t: sol.s3_over_t, v_n_over_t_n: sol.v_over_t, alpha_b: sol.alpha_b,
        derrick_ratio: sol.derrick_ratio, alpha_gw, beta_over_h: t_n * ds_dt,
    }))
}
