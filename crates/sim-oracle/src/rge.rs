//! Two-loop gauge RGE (Machacek-Vaughn 1/2-loop beta generator), the SM 2-loop
//! top-Yukawa/Higgs system, and the Pati-Salam PS-3 2-loop trajectory/crossing
//! solver used by the Paper-4 proton-decay baseline.
//!
//! Extracted from phase13 \`e8_paper4_t2_referee_audits.rs\`:
//! - beta generator and SM content: lines 471-554
//! - SM 2-loop RK4 + M_Z boundary: lines 556-662, 720-739
//! - PS-3 model and trajectory/crossing: lines 664-916
//! - baseline call and regression anchors: lines 1658-1691
//! - n_f/n_b anchor: \`e8_paper4_t5_dual_referee_audits.rs:1351\`
//! - boundary conditions: \`t2:47-58\`
//!
//! SSOT constants are not redefined here: \`M_PS\`, \`M_GUT\` and
//! \`ALPHA_GUT_INV\` are re-exported from \`sim_core::constants::ssot_papers\`.
//! No I/O and no external dependency.

use core::f64::consts::PI;

pub use sim_core::constants::ssot_papers::{ALPHA_GUT_INV, M_GUT, M_PS};

/// M_Z boundary condition (t2:53).
pub const M_Z_GEV: f64 = 91.1876;
/// Top-quark threshold used for the Yukawa boundary (t2:54).
pub const M_T_GEV: f64 = 172.76;
/// sin^2 theta_W at M_Z (t2:56).
pub const SIN2_W: f64 = 0.23122;
/// alpha_em^-1 at M_Z (t2:57).
pub const ALPHA_EM_INV: f64 = 127.951;
/// alpha_s(M_Z) (t2:58).
pub const ALPHA_S_MZ: f64 = 0.1180;
/// Upper PS-3 running limit in t = ln(mu/M_t) (t2:783).
pub const PS_TMAX: f64 = 36.0;
/// Narrow bracket centre used for the baseline root (t2:1659).
pub const PS3_BASELINE_NARROW: f64 = 20.3;
/// SM RK4 steps for the baseline (t2:1659).
pub const PS3_SM_STEPS: usize = 200;
/// PS-3 RK4 steps for the baseline (t2:1659).
pub const PS3_PS_STEPS: usize = 800;

/// Exact 1-loop + 2-loop gauge coefficients and matter degrees of freedom of a
/// field content.
#[derive(Debug, Clone, Copy)]
pub struct GaugeBeta {
    pub b1: [f64; 3],
    pub b2: [[f64; 3]; 3],
    pub n_f: f64,
    pub n_s: f64,
}

#[derive(Debug, Clone, Copy)]
struct FieldRep3 {
    is_weyl: bool,
    mult: f64,
    dim: [f64; 3],
    t_idx: [f64; 3],
    c2: [f64; 3],
}

/// Machacek-Vaughn generator (t2:484-521). \`c2_g\` are the quadratic Casimirs
/// of the gauge factors; \`reps\` are the matter representations.
fn compute_1loop_2loop_gauge(c2_g: [f64; 3], reps: &[FieldRep3]) -> GaugeBeta {
    let mut b1 = [0.0_f64; 3];
    let mut b2 = [[0.0_f64; 3]; 3];
    for a in 0..3 {
        b1[a] = -(11.0 / 3.0) * c2_g[a];
        b2[a][a] = -(34.0 / 3.0) * c2_g[a] * c2_g[a];
    }
    let mut n_f = 0.0;
    let mut n_s = 0.0;
    for r in reps {
        let d_tot = r.dim[0] * r.dim[1] * r.dim[2];
        if r.is_weyl {
            n_f += 2.0 * r.mult * d_tot;
        } else {
            n_s += 2.0 * r.mult * d_tot;
        }
        let (f1, f2_c, f2_g) = if r.is_weyl {
            (2.0 / 3.0, 2.0, 10.0 / 3.0)
        } else {
            (1.0 / 3.0, 4.0, 2.0 / 3.0)
        };
        for a in 0..3 {
            let d_other = d_tot / r.dim[a];
            let weight = r.mult * r.t_idx[a] * d_other;
            b1[a] += f1 * weight;
            b2[a][a] += (f2_c * r.c2[a] + f2_g * c2_g[a]) * weight;
            for b in 0..3 {
                if a != b {
                    b2[a][b] += f2_c * r.c2[b] * weight;
                }
            }
        }
    }
    GaugeBeta { b1, b2, n_f, n_s }
}

/// SM gauge beta coefficients with \`n_gen\` generations (t2:523-534).
pub fn sm_gauge_beta(n_gen: usize) -> GaugeBeta {
    let ng = n_gen as f64;
    let reps = [
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [1.0, 2.0, 3.0],
            t_idx: [0.6 / 36.0, 0.5, 0.5],
            c2: [0.6 / 36.0, 0.75, 4.0 / 3.0],
        },
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [1.0, 1.0, 3.0],
            t_idx: [0.6 * 4.0 / 9.0, 0.0, 0.5],
            c2: [0.6 * 4.0 / 9.0, 0.0, 4.0 / 3.0],
        },
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [1.0, 1.0, 3.0],
            t_idx: [0.6 / 9.0, 0.0, 0.5],
            c2: [0.6 / 9.0, 0.0, 4.0 / 3.0],
        },
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [1.0, 2.0, 1.0],
            t_idx: [0.6 * 0.25, 0.5, 0.0],
            c2: [0.6 * 0.25, 0.75, 0.0],
        },
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [1.0, 1.0, 1.0],
            t_idx: [0.6, 0.0, 0.0],
            c2: [0.6, 0.0, 0.0],
        },
        FieldRep3 {
            is_weyl: false,
            mult: 1.0,
            dim: [1.0, 2.0, 1.0],
            t_idx: [0.6 * 0.25, 0.5, 0.0],
            c2: [0.6 * 0.25, 0.75, 0.0],
        },
    ];
    compute_1loop_2loop_gauge([0.0, 2.0, 3.0], &reps)
}

/// PS-3 matter content (t2:694-705).
fn ps3_reps(n_gen: usize) -> Vec<FieldRep3> {
    let ng = n_gen as f64;
    vec![
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [4.0, 2.0, 1.0],
            t_idx: [0.5, 0.5, 0.0],
            c2: [15.0 / 4.0, 0.75, 0.0],
        },
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [4.0, 1.0, 2.0],
            t_idx: [0.5, 0.0, 0.5],
            c2: [15.0 / 4.0, 0.0, 0.75],
        },
        FieldRep3 {
            is_weyl: false,
            mult: 1.0,
            dim: [1.0, 2.0, 2.0],
            t_idx: [0.0, 0.5, 0.5],
            c2: [0.0, 0.75, 0.75],
        },
        FieldRep3 {
            is_weyl: false,
            mult: 1.0,
            dim: [10.0, 1.0, 3.0],
            t_idx: [3.0, 0.0, 2.0],
            c2: [9.0 / 2.0, 0.0, 2.0],
        },
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [6.0, 1.0, 1.0],
            t_idx: [1.0, 0.0, 0.0],
            c2: [2.5, 0.0, 0.0],
        },
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [1.0, 2.0, 2.0],
            t_idx: [0.0, 0.5, 0.5],
            c2: [0.0, 0.75, 0.75],
        },
        FieldRep3 {
            is_weyl: true,
            mult: ng,
            dim: [1.0, 1.0, 1.0],
            t_idx: [0.0, 0.0, 0.0],
            c2: [0.0, 0.0, 0.0],
        },
    ]
}

/// PS-3 gauge beta coefficients (t2:707-718).
pub fn ps3_gauge_beta(n_gen: usize) -> GaugeBeta {
    let model = build_ps3_model(n_gen);
    GaugeBeta {
        b1: model.b1_ps,
        b2: model.b2_ps,
        n_f: model.n_f,
        n_s: model.n_b - 42.0,
    }
}

/// PS-3 model: SM and PS-3 gauge coefficients plus matter degrees of freedom.
#[derive(Debug, Clone, Copy)]
pub struct Ps3Model {
    pub n_f: f64,
    pub n_b: f64,
    pub b1_sm: [f64; 3],
    pub b2_sm: [[f64; 3]; 3],
    pub b1_ps: [f64; 3],
    pub b2_ps: [[f64; 3]; 3],
}

/// Build the PS-3 model for \`n_gen\` generations (t2:707-718).
pub fn build_ps3_model(n_gen: usize) -> Ps3Model {
    let sm = sm_gauge_beta(n_gen);
    let ps = compute_1loop_2loop_gauge([4.0, 2.0, 2.0], &ps3_reps(n_gen));
    Ps3Model {
        n_f: ps.n_f,
        n_b: 42.0 + ps.n_s,
        b1_sm: sm.b1,
        b2_sm: sm.b2,
        b1_ps: ps.b1,
        b2_ps: ps.b2,
    }
}

/// 1/alpha from a gauge coupling (t2:664-667).
#[inline]
pub fn alpha_inv(g: f64) -> f64 {
    4.0 * PI / (g * g)
}

/// SM 2-loop derivative for \`[g1,g2,g3,y_t,lambda]\` (t2:560-627).
fn sm_2loop_deriv_ng(y: [f64; 5], b1: [f64; 3], b2: [[f64; 3]; 3]) -> [f64; 5] {
    let (g1, g2, g3, yt, lam) = (y[0], y[1], y[2], y[3], y[4]);
    let g2v = [g1 * g1, g2 * g2, g3 * g3];
    let (g1_2, g2_2, g3_2, yt2, lam2) = (g2v[0], g2v[1], g2v[2], yt * yt, lam * lam);
    let (g1_4, g2_4, g3_4, yt4) = (g1_2 * g1_2, g2_2 * g2_2, g3_2 * g3_2, yt2 * yt2);
    let k1 = 1.0 / (16.0 * PI * PI);
    let k2 = k1 * k1;
    let yt_c = [-17.0 / 10.0, -1.5, -2.0];

    let mut dg = [0.0; 3];
    for i in 0..3 {
        let mut s2 = yt_c[i] * yt2;
        for j in 0..3 {
            s2 += b2[i][j] * g2v[j];
        }
        dg[i] = y[i] * g2v[i] * (k1 * b1[i] + k2 * s2);
    }

    let dyt = if yt > 0.0 {
        let b1_yt = 4.5 * yt2 - (17.0 / 20.0) * g1_2 - 2.25 * g2_2 - 8.0 * g3_2;
        let b2_yt = -12.0 * yt4 + 6.0 * lam2 - 12.0 * lam * yt2
            + (393.0 / 80.0) * g1_2 * yt2
            + (225.0 / 16.0) * g2_2 * yt2
            + 36.0 * g3_2 * yt2
            + (1187.0 / 600.0) * g1_4
            - (9.0 / 20.0) * g1_2 * g2_2
            + (19.0 / 15.0) * g1_2 * g3_2
            - (23.0 / 4.0) * g2_4
            + 9.0 * g2_2 * g3_2
            - 108.0 * g3_4;
        yt * (k1 * b1_yt + k2 * b2_yt)
    } else {
        0.0
    };

    let dlam = if yt > 0.0 {
        let b1_l = 24.0 * lam2 + 12.0 * lam * yt2
            - 6.0 * yt4
            - (9.0 / 5.0) * g1_2 * lam
            - 9.0 * g2_2 * lam
            + (27.0 / 200.0) * g1_4
            + (9.0 / 20.0) * g1_2 * g2_2
            + (9.0 / 8.0) * g2_4;
        let b2_l = -312.0 * lam * lam2 - 144.0 * lam2 * yt2 - 3.0 * lam * yt4
            + 30.0 * yt4 * yt2
            + (108.0 / 5.0) * g1_2 * lam2
            + 108.0 * g2_2 * lam2
            + 80.0 * g3_2 * lam * yt2
            + 22.5 * g2_2 * lam * yt2
            + 8.5 * g1_2 * lam * yt2
            - 32.0 * g3_2 * yt4
            - (8.0 / 5.0) * g1_2 * yt4
            - 2.25 * g2_4 * yt2
            + (63.0 / 10.0) * g1_2 * g2_2 * yt2
            - (171.0 / 50.0) * g1_4 * yt2
            + (1887.0 / 200.0) * g1_4 * lam
            + (117.0 / 20.0) * g1_2 * g2_2 * lam
            - (73.0 / 8.0) * g2_4 * lam
            - (3411.0 / 2000.0) * g1_4 * g1_2
            - (1677.0 / 400.0) * g1_4 * g2_2
            - (289.0 / 80.0) * g1_2 * g2_4
            + (305.0 / 16.0) * g2_4 * g2_2;
        k1 * b1_l + k2 * b2_l
    } else {
        0.0
    };

    [dg[0], dg[1], dg[2], dyt, dlam]
}

/// Fixed-step RK4 for the SM system (t2:629-662).
fn rk4_sm_safe(
    mut y: [f64; 5],
    b1: [f64; 3],
    b2: [[f64; 3]; 3],
    dt_tot: f64,
    n_steps: usize,
) -> Option<[f64; 5]> {
    let h = dt_tot / (n_steps as f64);
    for _ in 0..n_steps {
        let k1 = sm_2loop_deriv_ng(y, b1, b2);
        let mut y2 = [0.0; 5];
        for i in 0..5 {
            y2[i] = y[i] + 0.5 * h * k1[i];
        }
        let k2 = sm_2loop_deriv_ng(y2, b1, b2);
        let mut y3 = [0.0; 5];
        for i in 0..5 {
            y3[i] = y[i] + 0.5 * h * k2[i];
        }
        let k3 = sm_2loop_deriv_ng(y3, b1, b2);
        let mut y4 = [0.0; 5];
        for i in 0..5 {
            y4[i] = y[i] + h * k3[i];
        }
        let k4 = sm_2loop_deriv_ng(y4, b1, b2);
        for i in 0..5 {
            y[i] += (h / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        }
        if !y.iter().all(|v| v.is_finite())
            || y[0].abs() > 8.0
            || y[1].abs() > 8.0
            || y[2].abs() > 8.0
        {
            return None;
        }
    }
    Some(y)
}

/// M_Z -> M_t gauge running followed by the (y_t, lambda) boundary values
/// (t2:720-739).
fn build_y_mt(n_gen: usize, alpha_s: f64, sin2w: f64, alpha_em_inv: f64) -> [f64; 5] {
    let a2_inv = alpha_em_inv * sin2w;
    let a1_inv = 0.6 * alpha_em_inv * (1.0 - sin2w);
    let a3_inv = 1.0 / alpha_s;
    let g_mz = [
        (4.0 * PI / a1_inv).sqrt(),
        (4.0 * PI / a2_inv).sqrt(),
        (4.0 * PI / a3_inv).sqrt(),
    ];
    let sm = sm_gauge_beta(n_gen);
    let y = rk4_sm_safe(
        [g_mz[0], g_mz[1], g_mz[2], 0.0, 0.0],
        sm.b1,
        sm.b2,
        (M_T_GEV / M_Z_GEV).ln(),
        80,
    )
    .expect("SM running M_Z -> M_t must remain perturbative");
    [y[0], y[1], y[2], 0.9345, 0.12604]
}

/// One RK4 step of the 3-coupling system (t2:741-781).
fn rk4_gauge3_step(g: [f64; 3], b1: [f64; 3], b2: [[f64; 3]; 3], h: f64) -> Option<[f64; 3]> {
    let k1 = 1.0 / (16.0 * PI * PI);
    let k2 = k1 * k1;
    let deriv = |x: [f64; 3]| -> [f64; 3] {
        let mut d = [0.0; 3];
        let x2 = [x[0] * x[0], x[1] * x[1], x[2] * x[2]];
        for i in 0..3 {
            let mut s2 = 0.0;
            for j in 0..3 {
                s2 += b2[i][j] * x2[j];
            }
            d[i] = x[i] * x2[i] * (k1 * b1[i] + k2 * s2);
        }
        d
    };
    let d1 = deriv(g);
    let d2 = deriv([
        g[0] + 0.5 * h * d1[0],
        g[1] + 0.5 * h * d1[1],
        g[2] + 0.5 * h * d1[2],
    ]);
    let d3 = deriv([
        g[0] + 0.5 * h * d2[0],
        g[1] + 0.5 * h * d2[1],
        g[2] + 0.5 * h * d2[2],
    ]);
    let d4 = deriv([g[0] + h * d3[0], g[1] + h * d3[1], g[2] + h * d3[2]]);
    let out = [
        g[0] + (h / 6.0) * (d1[0] + 2.0 * d2[0] + 2.0 * d3[0] + d4[0]),
        g[1] + (h / 6.0) * (d1[1] + 2.0 * d2[1] + 2.0 * d3[1] + d4[1]),
        g[2] + (h / 6.0) * (d1[2] + 2.0 * d2[2] + 2.0 * d3[2] + d4[2]),
    ];
    if !out.iter().all(|v| v.is_finite() && v.abs() < 8.0) {
        return None;
    }
    Some(out)
}

/// One PS-3 trajectory evaluation at \`t_ps = ln(M_PS/M_t)\`, returning
/// \`(t_gut - t_ps, alpha_GUT^-1, closure residual, alpha_2L^-1)\`
/// (t2:783-843).
#[allow(clippy::too_many_arguments)]
fn ps_eval(
    t_ps: f64,
    y_mt: [f64; 5],
    m: &Ps3Model,
    dps: [f64; 3],
    dgut: [f64; 3],
    sm_steps: usize,
    ps_steps: usize,
) -> Option<(f64, f64, f64, f64)> {
    let y = rk4_sm_safe(y_mt, m.b1_sm, m.b2_sm, t_ps, sm_steps)?;
    let a1 = alpha_inv(y[0]);
    let a2 = alpha_inv(y[1]);
    let a3 = alpha_inv(y[2]);
    let a2r0 = (5.0 / 3.0) * a1 - (2.0 / 3.0) * a3;
    let a4 = a3 + dps[0];
    let a2l = a2 + dps[1];
    let a2r = a2r0 + dps[2];
    if a4 <= 0.25 || a2l <= 0.25 || a2r <= 0.25 {
        return None;
    }
    let g0 = [
        (4.0 * PI / a4).sqrt(),
        (4.0 * PI / a2l).sqrt(),
        (4.0 * PI / a2r).sqrt(),
    ];
    let c_cross = dgut[0] - dgut[1];
    let h = PS_TMAX / (ps_steps as f64);
    let mut g = g0;
    let mut prev_d = alpha_inv(g[1]) - alpha_inv(g[0]) - c_cross;
    let mut prev_t = 0.0;
    for _ in 0..ps_steps {
        let g_new = rk4_gauge3_step(g, m.b1_ps, m.b2_ps, h)?;
        let d = alpha_inv(g_new[1]) - alpha_inv(g_new[0]) - c_cross;
        if prev_d * d <= 0.0 {
            let denom = prev_d - d;
            let f = if denom.abs() > 1e-300 {
                (prev_d / denom).clamp(0.0, 1.0)
            } else {
                0.5
            };
            let gx = [
                g[0] + f * (g_new[0] - g[0]),
                g[1] + f * (g_new[1] - g[1]),
                g[2] + f * (g_new[2] - g[2]),
            ];
            let a4g = alpha_inv(gx[0]) + dgut[0];
            let a2lg = alpha_inv(gx[1]) + dgut[1];
            let a2rg = alpha_inv(gx[2]) + dgut[2];
            let agut = (a4g + a2lg + a2rg) / 3.0;
            let residual = a2rg - a2lg;
            let tg = prev_t + f * h;
            return Some((tg, agut, residual, a2lg));
        }
        prev_d = d;
        prev_t += h;
        g = g_new;
    }
    None
}

/// PS-3 crossing solution (t2:845-916).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PsPoint {
    m_ps: f64,
    m_gut: f64,
    alpha_gut_inv: f64,
    mismatch: f64,
}

fn ps3_solve(
    m: &Ps3Model,
    y_mt: [f64; 5],
    dps: [f64; 3],
    dgut: [f64; 3],
    narrow: Option<f64>,
    sm_steps: usize,
    ps_steps: usize,
) -> Option<PsPoint> {
    let mut bracket: Option<(f64, f64)> = None;

    let scan = |lo: f64, hi: f64, n: usize, bracket: &mut Option<(f64, f64)>| -> bool {
        let mut prev: Option<(f64, f64)> = None;
        for i in 0..=n {
            let t = lo + (hi - lo) * (i as f64) / (n as f64);
            if let Some((_, _, res, _)) = ps_eval(t, y_mt, m, dps, dgut, sm_steps, ps_steps) {
                if let Some((tp, rp)) = prev {
                    if rp * res <= 0.0 {
                        *bracket = Some((tp, t));
                        return true;
                    }
                }
                prev = Some((t, res));
            }
        }
        false
    };

    if let Some(tc) = narrow {
        scan(tc - 4.0, tc + 4.0, 16, &mut bracket);
    }
    if bracket.is_none() && !scan(6.0, 36.0, 30, &mut bracket) {
        return None;
    }
    let (mut lo, mut hi) = bracket?;
    let (_, _, mut rl, _) = ps_eval(lo, y_mt, m, dps, dgut, sm_steps, ps_steps)?;
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        let (_, _, rm, _) = ps_eval(mid, y_mt, m, dps, dgut, sm_steps, ps_steps)?;
        if rl * rm > 0.0 {
            lo = mid;
            rl = rm;
        } else {
            hi = mid;
        }
    }
    let t_ps = 0.5 * (lo + hi);
    let (tg, agut, residual, _) = ps_eval(t_ps, y_mt, m, dps, dgut, sm_steps, ps_steps)?;
    if tg <= 0.0 || agut <= 0.0 {
        return None;
    }
    let m_ps = M_T_GEV * t_ps.exp();
    let m_gut = m_ps * tg.exp();
    Some(PsPoint {
        m_ps,
        m_gut,
        alpha_gut_inv: agut,
        mismatch: residual.abs(),
    })
}

/// Result of the PS-3 two-loop baseline crossing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ps3Baseline {
    pub m_ps_gev: f64,
    pub m_gut_gev: f64,
    pub alpha_gut_inv: f64,
    pub mismatch: f64,
    pub n_f: f64,
    pub n_b: f64,
}

/// Run the exact PS-3 baseline of \`t2:1658-1661\`: no thresholds, narrow
/// bracket at t = 20.3, 200 SM steps and 800 PS-3 steps.
pub fn run_ps3_baseline() -> Option<Ps3Baseline> {
    let model = build_ps3_model(3);
    let y_mt = build_y_mt(3, ALPHA_S_MZ, SIN2_W, ALPHA_EM_INV);
    let base = ps3_solve(
        &model,
        y_mt,
        [0.0; 3],
        [0.0; 3],
        Some(PS3_BASELINE_NARROW),
        PS3_SM_STEPS,
        PS3_PS_STEPS,
    )?;
    Some(Ps3Baseline {
        m_ps_gev: base.m_ps,
        m_gut_gev: base.m_gut,
        alpha_gut_inv: base.alpha_gut_inv,
        mismatch: base.mismatch,
        n_f: model.n_f,
        n_b: model.n_b,
    })
}
