//! v0.8-W2 Zone B：四軌物理掃描引擎（1D 精確求根走廊、3D Sobol 存活漏斗、重單態走廊、
//! `PS3_bridge` 絕對穩定臨界線與 W3 FOPT 基準點）。
//!
//! 全部存活判據強制要求 `stable_all && pert_pass && unitarity_pass`；
//! 另依用途要求 `ir_pass`、`ewpo_pass` 與雙 UV 島 `uv_hit`（`lambda_h` 同時落入
//! `[UV_LAMBDA_H_MIN, UV_LAMBDA_H_MAX]`）。

use crate::suites::cw8_ewpo_sobol::{
    evaluate_singlet_ewpo, joint_chi2_ir_ewpo, sobol_points, Ewpo,
};
use crate::suites::cw8_higgs_inputs::{
    evaluate_ir_oracle, invert_from_lam_s, invert_from_lam_s_lam_hs, IrOracleResult, ALPHA_S_MZ,
    M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, PS3_M_PS_GEV, UV_LAMBDA_H_MAX, UV_LAMBDA_H_MIN,
    V_EW_GEV,
};
use crate::suites::cw8_singlet_rge::{
    initial_couplings_sm, run_rge, RgeConfig, RgeRun, SingletMatch, DEFAULT_DT,
};
use rayon::prelude::*;

/// 二分求根容差（優於規格要求的 `1e-5`）。
pub const ROOT_TOL: f64 = 1.0e-6;
/// TeV 混合角掃描上界 `|sin(theta)|`。
pub const SIN_THETA_SEARCH_MAX: f64 = 0.999;
/// `Z_2` 守恆／重單態掃描的 `lambda_hs` 下界。
pub const LAM_HS_SEARCH_MIN: f64 = 0.05;
/// `Z_2` 守恆／重單態掃描的 `lambda_hs` 上界。
pub const LAM_HS_SEARCH_MAX: f64 = 0.50;

/// 單一參數點的完整評估結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointResult {
    /// 單態質量（GeV）。
    pub m_sigma: f64,
    /// 混合角正弦。
    pub sin_theta: f64,
    /// 單態 VEV（GeV）。
    pub v_sigma: f64,
    /// 樹階希格斯四點耦合。
    pub lam_h: f64,
    /// 希格斯－單態混合四點耦合。
    pub lam_hs: f64,
    /// 單態四點耦合。
    pub lam_s: f64,
    /// 三希格斯耦合修正。
    pub kappa_lam: f64,
    /// 完整 RGE 執行結果。
    pub run: RgeRun,
    /// 2026-12 IR 裁判。
    pub ir: IrOracleResult,
    /// 閉式 1-loop EWPO。
    pub ewpo: Ewpo,
    /// `chi^2_IR + chi^2_ST`。
    pub chi2_tot: f64,
    /// IR 三道硬門檻全通過。
    pub ir_pass: bool,
    /// EWPO 95% CL 通過。
    pub ewpo_pass: bool,
    /// 全程絕對真空穩定。
    pub stable_all: bool,
    /// 全程微擾。
    pub pert_pass: bool,
    /// 全程精確 `s`-波么正。
    pub unitarity_pass: bool,
    /// `stable_all && pert_pass && unitarity_pass`。
    pub legal: bool,
    /// 島 1 窗命中。
    pub hit_island1: bool,
    /// 島 2 窗命中。
    pub hit_island2: bool,
    /// 雙島窗命中。
    pub uv_hit: bool,
    /// `ir_pass && ewpo_pass && legal && uv_hit`。
    pub all_green: bool,
}

/// 1D 參數走廊結果；區間以掃描參數表示（TeV 為 `|sin(theta)|`，其餘為 `lambda_hs`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corridor {
    /// 命中島 1 窗且合法的區間。
    pub island1: Option<[f64; 2]>,
    /// 命中島 2 窗且合法的區間。
    pub island2: Option<[f64; 2]>,
    /// 雙島窗同時命中且合法的區間。
    pub dual: Option<[f64; 2]>,
}

/// 逐層累積存活漏斗計數。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FunnelCounts {
    /// 總樣本數。
    pub total: usize,
    /// `ir_pass`。
    pub ir_pass: usize,
    /// `ir_pass && ewpo_pass`。
    pub ewpo_pass: usize,
    /// 再加上 `stable_all`。
    pub stable_all: usize,
    /// 再加上 `pert_pass`。
    pub pert_pass: usize,
    /// 再加上 `unitarity_pass`。
    pub unitarity_pass: usize,
    /// 再加上島 1 窗命中。
    pub hit_island1: usize,
    /// 再加上島 2 窗命中。
    pub hit_island2: usize,
    /// 再加上雙島同時命中。
    pub dual_uv_hit: usize,
}

/// 供 `v0.8-W3` `D_6` 雙場 FOPT 直接使用的基準點。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoptBenchmark {
    /// 單態質量（GeV）。
    pub m_sigma: f64,
    /// 混合角正弦。
    pub sin_theta: f64,
    /// 單態 VEV（GeV）。
    pub v_sigma: f64,
    /// 樹階希格斯四點耦合。
    pub lam_h: f64,
    /// 混合四點耦合。
    pub lam_hs: f64,
    /// 單態四點耦合。
    pub lam_s: f64,
    /// 三希格斯耦合修正。
    pub kappa_lam: f64,
    /// `Delta S`。
    pub d_s: f64,
    /// `Delta T`。
    pub d_t: f64,
    /// `Delta m_W`（MeV）。
    pub dm_w_mev: f64,
    /// `lambda_h(Lambda_UV,island1)`。
    pub lam_h_uv1: f64,
    /// `lambda_h(Lambda_UV,island2)`。
    pub lam_h_uv2: f64,
    /// `chi^2_IR + chi^2_EWPO`。
    pub chi2_tot: f64,
}

/// 是否落在雙 UV 島窗口。
pub fn in_uv_window(lam_h: f64) -> bool {
    lam_h.is_finite() && (UV_LAMBDA_H_MIN..=UV_LAMBDA_H_MAX).contains(&lam_h)
}

fn legal_of(run: &RgeRun) -> bool {
    run.stable_all && run.pert_pass && run.unitarity_pass
}

fn broken_run_with(m_sigma: f64, sin_theta: f64, lam_s: f64, m_t: f64, alpha_s: f64) -> RgeRun {
    let inv = invert_from_lam_s(M_H_POLE_GEV, m_sigma, sin_theta, lam_s, V_EW_GEV);
    let init = initial_couplings_sm(M_H_POLE_GEV, m_t, M_W_POLE_GEV, alpha_s);
    let cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
        m_sigma,
        SingletMatch {
            dlam_tree: inv.dlam_tree,
            lam_hs: inv.lam_hs,
            lam_s,
        },
    );
    run_rge(init, m_t, cfg)
}

fn z2_run_with(lam_hs: f64, lam_s: f64, m_t: f64, alpha_s: f64) -> RgeRun {
    let mut init = initial_couplings_sm(M_H_POLE_GEV, m_t, M_W_POLE_GEV, alpha_s);
    init.lam_hs = lam_hs;
    init.lam_s = lam_s;
    run_rge(init, m_t, RgeConfig::eft(DEFAULT_DT))
}

fn heavy_run_with(m_sigma: f64, ynu: f64, lam_hs: f64, lam_s: f64) -> Option<RgeRun> {
    let inv = invert_from_lam_s_lam_hs(M_H_POLE_GEV, m_sigma, lam_s, lam_hs, V_EW_GEV)?;
    let init = initial_couplings_sm(M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, ALPHA_S_MZ);
    let mut cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
        m_sigma,
        SingletMatch {
            dlam_tree: inv.dlam_tree,
            lam_hs,
            lam_s,
        },
    );
    if ynu > 0.0 {
        cfg = cfg.with_seesaw_threshold(m_sigma, ynu);
    }
    Some(run_rge(init, M_T_POLE_GEV, cfg))
}

/// 評估 TeV `Z_2` 破缺混合點（中央 `m_t` 與 `alpha_s`）。
pub fn evaluate_broken_point(m_sigma: f64, sin_theta: f64, lam_s: f64) -> PointResult {
    evaluate_broken_point_with(m_sigma, sin_theta, lam_s, M_T_POLE_GEV, ALPHA_S_MZ)
}

/// 以指定 `m_t`、`alpha_s` 評估 TeV `Z_2` 破缺混合點。
pub fn evaluate_broken_point_with(
    m_sigma: f64,
    sin_theta: f64,
    lam_s: f64,
    m_t: f64,
    alpha_s: f64,
) -> PointResult {
    let inv = invert_from_lam_s(M_H_POLE_GEV, m_sigma, sin_theta, lam_s, V_EW_GEV);
    let init = initial_couplings_sm(M_H_POLE_GEV, m_t, M_W_POLE_GEV, alpha_s);
    let cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
        m_sigma,
        SingletMatch {
            dlam_tree: inv.dlam_tree,
            lam_hs: inv.lam_hs,
            lam_s,
        },
    );
    let run = run_rge(init, m_t, cfg);
    let ir = evaluate_ir_oracle(
        M_H_POLE_GEV,
        m_sigma,
        sin_theta,
        inv.v_sigma_gev,
        inv.lam_hs,
    );
    let ewpo = evaluate_singlet_ewpo(M_H_POLE_GEV, m_sigma, sin_theta);
    finalize(
        m_sigma,
        sin_theta,
        inv.v_sigma_gev,
        inv.lam_h,
        inv.lam_hs,
        lam_s,
        inv.kappa_lam,
        run,
        ir,
        ewpo,
    )
}

#[allow(clippy::too_many_arguments)]
fn finalize(
    m_sigma: f64,
    sin_theta: f64,
    v_sigma: f64,
    lam_h: f64,
    lam_hs: f64,
    lam_s: f64,
    kappa_lam: f64,
    run: RgeRun,
    ir: IrOracleResult,
    ewpo: Ewpo,
) -> PointResult {
    let legal = legal_of(&run);
    let hit_island1 = in_uv_window(run.lam_h_island1);
    let hit_island2 = in_uv_window(run.lam_h_island2);
    let uv_hit = hit_island1 && hit_island2;
    PointResult {
        m_sigma,
        sin_theta,
        v_sigma,
        lam_h,
        lam_hs,
        lam_s,
        kappa_lam,
        run,
        ir,
        ewpo,
        chi2_tot: joint_chi2_ir_ewpo(&ir, &ewpo),
        ir_pass: ir.ir_pass,
        ewpo_pass: ewpo.ewpo_pass,
        stable_all: run.stable_all,
        pert_pass: run.pert_pass,
        unitarity_pass: run.unitarity_pass,
        legal,
        hit_island1,
        hit_island2,
        uv_hit,
        all_green: ir.ir_pass && ewpo.ewpo_pass && legal && uv_hit,
    }
}

/// 評估 `Z_2` 守恆不混態點（`sin(theta) = 0`，`lambda_hs`、`lambda_s` 全程參與）。
pub fn evaluate_z2_point(m_sigma: f64, lam_hs: f64, lam_s: f64) -> PointResult {
    evaluate_z2_point_with(m_sigma, lam_hs, lam_s, M_T_POLE_GEV, ALPHA_S_MZ)
}

/// 以指定 `m_t`、`alpha_s` 評估 `Z_2` 守恆不混態點。
pub fn evaluate_z2_point_with(
    m_sigma: f64,
    lam_hs: f64,
    lam_s: f64,
    m_t: f64,
    alpha_s: f64,
) -> PointResult {
    let v_sigma = if lam_s > 0.0 {
        (m_sigma * m_sigma / (2.0 * lam_s)).sqrt()
    } else {
        0.0
    };
    let lam_h = M_H_POLE_GEV * M_H_POLE_GEV / (2.0 * V_EW_GEV * V_EW_GEV);
    let run = z2_run_with(lam_hs, lam_s, m_t, alpha_s);
    let ir = evaluate_ir_oracle(M_H_POLE_GEV, m_sigma, 0.0, v_sigma, lam_hs);
    let ewpo = evaluate_singlet_ewpo(M_H_POLE_GEV, m_sigma, 0.0);
    let kappa_lam = ir.kappa_lam;
    finalize(
        m_sigma, 0.0, v_sigma, lam_h, lam_hs, lam_s, kappa_lam, run, ir, ewpo,
    )
}

/// 評估重單態 `M_sigma`、`y_nu` 點（固定 `lambda_s` 與輸入 `lambda_hs`）。
pub fn evaluate_heavy_point(
    m_sigma: f64,
    ynu: f64,
    lam_hs: f64,
    lam_s: f64,
) -> Option<PointResult> {
    let inv = invert_from_lam_s_lam_hs(M_H_POLE_GEV, m_sigma, lam_s, lam_hs, V_EW_GEV)?;
    let run = heavy_run_with(m_sigma, ynu, lam_hs, lam_s)?;
    let ir = evaluate_ir_oracle(
        M_H_POLE_GEV,
        m_sigma,
        inv.sin_theta,
        inv.v_sigma_gev,
        lam_hs,
    );
    let ewpo = evaluate_singlet_ewpo(M_H_POLE_GEV, m_sigma, inv.sin_theta);
    Some(finalize(
        m_sigma,
        inv.sin_theta,
        inv.v_sigma_gev,
        inv.lam_h,
        lam_hs,
        lam_s,
        inv.kappa_lam,
        run,
        ir,
        ewpo,
    ))
}

fn bisect_false_true<F: Fn(f64) -> bool>(mut a: f64, mut b: f64, pred: &F) -> f64 {
    while b - a > ROOT_TOL {
        let mid = 0.5 * (a + b);
        if pred(mid) {
            b = mid;
        } else {
            a = mid;
        }
    }
    0.5 * (a + b)
}

fn find_target_root<F>(p_min: f64, p_max: f64, target: f64, island: usize, eval: &F) -> Option<f64>
where
    F: Fn(f64) -> (f64, f64, bool),
{
    let lam_at = |p: f64| {
        let (l1, l2, _) = eval(p);
        if island == 1 {
            l1
        } else {
            l2
        }
    };
    let above = |p: f64| {
        let lam = lam_at(p);
        lam.is_nan() || lam >= target
    };
    if above(p_min) {
        return None;
    }
    let mut lo = p_min;
    let mut hi = p_min;
    let mut bracketed = false;
    while hi < p_max {
        let next = (hi * 1.6).min(p_max);
        if next <= hi {
            break;
        }
        if above(next) {
            hi = next;
            bracketed = true;
            break;
        }
        lo = next;
        hi = next;
        if next >= p_max {
            break;
        }
    }
    if !bracketed {
        return None;
    }
    let root = bisect_false_true(lo, hi, &above);
    let lam = lam_at(root);
    if !lam.is_finite() || (lam - target).abs() > 0.02 * target.max(1.0) {
        return None;
    }
    Some(root)
}

fn clip_legal<F: Fn(f64) -> bool>(lo: f64, hi: f64, legal: &F) -> Option<[f64; 2]> {
    if hi <= lo || !hi.is_finite() || !lo.is_finite() {
        return None;
    }
    if legal(lo) && legal(hi) {
        return Some([lo, hi]);
    }
    const N: usize = 16;
    let mut xs = Vec::with_capacity(N + 1);
    let mut flags = Vec::with_capacity(N + 1);
    for k in 0..=N {
        let x = lo + (hi - lo) * k as f64 / N as f64;
        xs.push(x);
        flags.push(legal(x));
    }
    let mut best: Option<(usize, usize)> = None;
    let mut k = 0usize;
    while k <= N {
        if flags[k] {
            let start = k;
            while k < N && flags[k + 1] {
                k += 1;
            }
            let end = k;
            let wider = match best {
                Some((bs, be)) => (xs[end] - xs[start]) > (xs[be] - xs[bs]),
                None => true,
            };
            if wider {
                best = Some((start, end));
            }
        }
        k += 1;
    }
    let (start, end) = best?;
    let lower = if start == 0 {
        lo
    } else {
        bisect_false_true(xs[start - 1], xs[start], legal)
    };
    let upper = if end == N {
        hi
    } else {
        bisect_false_true(xs[end], xs[end + 1], &|x| !legal(x))
    };
    if upper > lower {
        Some([lower, upper])
    } else {
        None
    }
}

fn corridor_from_eval<F>(p_min: f64, p_max: f64, eval: F) -> Corridor
where
    F: Fn(f64) -> (f64, f64, bool),
{
    let r11 = find_target_root(p_min, p_max, UV_LAMBDA_H_MIN, 1, &eval);
    let r12 = find_target_root(p_min, p_max, UV_LAMBDA_H_MAX, 1, &eval);
    let r21 = find_target_root(p_min, p_max, UV_LAMBDA_H_MIN, 2, &eval);
    let r22 = find_target_root(p_min, p_max, UV_LAMBDA_H_MAX, 2, &eval);
    let legal = |p: f64| eval(p).2;
    let island1 = match (r11, r12) {
        (Some(a), Some(b)) if b > a => clip_legal(a, b, &legal),
        _ => None,
    };
    let island2 = match (r21, r22) {
        (Some(a), Some(b)) if b > a => clip_legal(a, b, &legal),
        _ => None,
    };
    let dual = match (island1, island2) {
        (Some(a), Some(b)) => {
            let lo = a[0].max(b[0]);
            let hi = a[1].min(b[1]);
            if hi > lo {
                Some([lo, hi])
            } else {
                None
            }
        }
        _ => None,
    };
    Corridor {
        island1,
        island2,
        dual,
    }
}

/// 精確二分求 `Z_2` 破缺 TeV 走廊（中央 `m_t`、`alpha_s`）。
pub fn find_broken_corridor(m_sigma: f64, lam_s: f64, sign: f64) -> Corridor {
    find_broken_corridor_with(m_sigma, lam_s, sign, M_T_POLE_GEV, ALPHA_S_MZ)
}

/// 精確二分求 `Z_2` 破缺 TeV 走廊（指定 `m_t`、`alpha_s`）。
pub fn find_broken_corridor_with(
    m_sigma: f64,
    lam_s: f64,
    sign: f64,
    m_t: f64,
    alpha_s: f64,
) -> Corridor {
    corridor_from_eval(1.0e-4, SIN_THETA_SEARCH_MAX, |t| {
        let run = broken_run_with(m_sigma, sign * t, lam_s, m_t, alpha_s);
        (run.lam_h_island1, run.lam_h_island2, legal_of(&run))
    })
}

/// 精確二分求 `Z_2` 守恆走廊（掃描 `lambda_hs in [0.05, 0.50]`）。
pub fn find_z2_corridor(lam_s: f64) -> Corridor {
    corridor_from_eval(LAM_HS_SEARCH_MIN, LAM_HS_SEARCH_MAX, |lam_hs| {
        let run = z2_run_with(lam_hs, lam_s, M_T_POLE_GEV, ALPHA_S_MZ);
        (run.lam_h_island1, run.lam_h_island2, legal_of(&run))
    })
}

/// 精確二分求重單態走廊（掃描 `lambda_hs in [0.05, 0.50]`）。
pub fn find_heavy_corridor(m_sigma: f64, ynu: f64, lam_s: f64) -> Corridor {
    corridor_from_eval(
        LAM_HS_SEARCH_MIN,
        LAM_HS_SEARCH_MAX,
        |lam_hs| match heavy_run_with(m_sigma, ynu, lam_hs, lam_s) {
            Some(run) => (run.lam_h_island1, run.lam_h_island2, legal_of(&run)),
            None => (f64::NAN, f64::NAN, false),
        },
    )
}

/// `PS3_bridge` 下純 SM 是否在 `M_PS` 前維持穩定（`mu_inst > M_PS`）。
pub fn ps3_bridge_stable_to_mps(m_t: f64, alpha_s: f64) -> bool {
    let init = initial_couplings_sm(M_H_POLE_GEV, m_t, M_W_POLE_GEV, alpha_s);
    let run = run_rge(init, m_t, RgeConfig::ps3_bridge(DEFAULT_DT));
    match run.mu_inst_gev {
        Some(mu) => mu > PS3_M_PS_GEV,
        None => run.completed && run.pert_pass,
    }
}

/// 對 `alpha_s` 二分定位 `m_t^max(alpha_s)`（`m_t in [171.7, 173.0]`）。
pub fn ps3_bridge_mt_critical(alpha_s: f64) -> Option<f64> {
    let mut lo = 171.7_f64;
    let mut hi = 173.0_f64;
    if !ps3_bridge_stable_to_mps(lo, alpha_s) || ps3_bridge_stable_to_mps(hi, alpha_s) {
        return None;
    }
    while hi - lo > 1.0e-5 {
        let mid = 0.5 * (lo + hi);
        if ps3_bridge_stable_to_mps(mid, alpha_s) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}

#[derive(Clone, Copy)]
struct FunnelFlags {
    ir: bool,
    ewpo: bool,
    stable: bool,
    pert: bool,
    unit: bool,
    hit1: bool,
    hit2: bool,
    dual: bool,
}

fn accumulate_funnel(flags: &[FunnelFlags]) -> FunnelCounts {
    let mut c = FunnelCounts {
        total: flags.len(),
        ..FunnelCounts::default()
    };
    for f in flags {
        if !f.ir {
            continue;
        }
        c.ir_pass += 1;
        if !f.ewpo {
            continue;
        }
        c.ewpo_pass += 1;
        if !f.stable {
            continue;
        }
        c.stable_all += 1;
        if !f.pert {
            continue;
        }
        c.pert_pass += 1;
        if !f.unit {
            continue;
        }
        c.unitarity_pass += 1;
        if f.hit1 {
            c.hit_island1 += 1;
        }
        if f.hit2 {
            c.hit_island2 += 1;
        }
        if f.dual {
            c.dual_uv_hit += 1;
        }
    }
    c
}

/// Table 1B：3D Sobol 掃描 `(m_sigma in [130,3000] log, sin_theta in [-0.30,0.30],
/// lambda_s in [0.02,0.28])`，同時回傳前 `n` 點與前 `2n` 點的漏斗。
pub fn broken_sobol_funnel_pair(n: usize) -> (FunnelCounts, FunnelCounts) {
    if n == 0 {
        let empty = FunnelCounts::default();
        return (empty, empty);
    }
    let total = 2 * n;
    let pts = sobol_points(total, 3);
    let ln_lo = 130.0_f64.ln();
    let span = 3000.0_f64.ln() - ln_lo;
    let flags: Vec<FunnelFlags> = pts
        .par_iter()
        .map(|u| {
            let m_sigma = (ln_lo + u[0] * span).exp();
            let sin_theta = -0.30 + 0.60 * u[1];
            let lam_s = 0.02 + 0.26 * u[2];
            let p = evaluate_broken_point(m_sigma, sin_theta, lam_s);
            FunnelFlags {
                ir: p.ir_pass,
                ewpo: p.ewpo_pass,
                stable: p.stable_all,
                pert: p.pert_pass,
                unit: p.unitarity_pass,
                hit1: p.hit_island1,
                hit2: p.hit_island2,
                dual: p.uv_hit,
            }
        })
        .collect();
    (
        accumulate_funnel(&flags[..n]),
        accumulate_funnel(&flags[..total]),
    )
}

fn benchmark_from_point(p: &PointResult) -> FoptBenchmark {
    FoptBenchmark {
        m_sigma: p.m_sigma,
        sin_theta: p.sin_theta,
        v_sigma: p.v_sigma,
        lam_h: p.lam_h,
        lam_hs: p.lam_hs,
        lam_s: p.lam_s,
        kappa_lam: p.kappa_lam,
        d_s: p.ewpo.d_s,
        d_t: p.ewpo.d_t,
        dm_w_mev: p.ewpo.dm_w_mev,
        lam_h_uv1: p.run.lam_h_island1,
        lam_h_uv2: p.run.lam_h_island2,
        chi2_tot: p.chi2_tot,
    }
}

/// 匯出 `v0.8-W3` Top-10 全綠 FOPT 基準點（低/中/高質量、正負 `sin_theta`、
/// 以及 `Z_2` 守恆存活點）。
pub fn w3_fopt_benchmarks() -> Vec<FoptBenchmark> {
    let broken = [
        (500.0_f64, 0.22_f64, 0.18_f64),
        (500.0, -0.225, 0.18),
        (500.0, 0.2275, 0.10),
        (750.0, 0.1475, 0.18),
        (1000.0, 0.11, 0.18),
        (1000.0, -0.1125, 0.18),
        (1500.0, 0.075, 0.18),
    ];
    let z2 = [
        (200.0_f64, 0.296_f64, 0.05_f64),
        (300.0, 0.296, 0.05),
        (350.0, 0.296, 0.05),
    ];
    let mut out = Vec::with_capacity(broken.len() + z2.len());
    for &(m_sigma, sin_theta, lam_s) in &broken {
        let p = evaluate_broken_point(m_sigma, sin_theta, lam_s);
        out.push(benchmark_from_point(&p));
    }
    for &(m_sigma, lam_hs, lam_s) in &z2 {
        let p = evaluate_z2_point(m_sigma, lam_hs, lam_s);
        let mut b = benchmark_from_point(&p);
        b.v_sigma = 0.0;
        out.push(b);
    }
    out
}

/// v0.8-W3 黃金 FOPT 窗基準點（m_sigma = 116/118/120/122/125/130 GeV，
/// lambda_s = 0.05，lambda_hs = 0.296；Z_2 守恆 sin(theta) = 0，v_sigma = 0）。
pub fn w3_fopt_golden_window() -> Vec<FoptBenchmark> {
    const MASSES: [f64; 6] = [116.0, 118.0, 120.0, 122.0, 125.0, 130.0];
    const LAM_HS: f64 = 0.296;
    const LAM_S: f64 = 0.05;
    MASSES
        .iter()
        .map(|&m_sigma| {
            let p = evaluate_z2_point(m_sigma, LAM_HS, LAM_S);
            let mut b = benchmark_from_point(&p);
            b.v_sigma = 0.0;
            b
        })
        .collect()
}
