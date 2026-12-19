#![allow(clippy::needless_range_loop)]
//! 盲審 M2 診斷（Zone B）：3D 氣泡壁 μ_Q／跨軌道 CV／偏移相子 CV；1D 徑向自由雙場 O(3) 鬆弛。
//! 執行：`cargo run --release -p sim-search --example cw8_d6_fopt_diag`
use sim_search::suites::cw8_d6_fopt::bubble_wall_diagnostics;
use sim_search::suites::cw8_fopt_potential::{
    bounce_profile, optimal_bounce_at, potential_grad_dimless, potential_ht_dimless, z2_model,
    BounceProfile, ModelParams,
};
use std::fmt::Write as _;
use std::fs;

const M_REF: f64 = 122.0;
const LAM_HS: f64 = 0.296;
const LAM_S: f64 = 0.05;
const T_REF: f64 = 40.0;

fn profile_interp(profile: &BounceProfile, rho: f64) -> (f64, f64) {
    let last = profile.rho.len() - 1;
    if rho <= profile.rho[0] {
        return (profile.h_dim[0], profile.s_dim[0]);
    }
    if rho >= profile.rho[last] {
        return (profile.h_dim[last], profile.s_dim[last]);
    }
    let i = profile.rho.partition_point(|&r| r < rho);
    let (r0, r1) = (profile.rho[i - 1], profile.rho[i]);
    let w = ((rho - r0) / (r1 - r0).max(1.0e-30)).clamp(0.0, 1.0);
    (
        profile.h_dim[i - 1] + w * (profile.h_dim[i] - profile.h_dim[i - 1]),
        profile.s_dim[i - 1] + w * (profile.s_dim[i] - profile.s_dim[i - 1]),
    )
}

fn rad_action(
    x: &[f64],
    y: &[f64],
    vol: &[f64],
    h: f64,
    p: &ModelParams,
    u_f: f64,
    w_false: f64,
) -> f64 {
    let n = x.len();
    let pi = std::f64::consts::PI;
    let mut s = 0.0_f64;
    for i in 0..n {
        s += vol[i] * (potential_ht_dimless(x[i], y[i], T_REF, p) - u_f);
    }
    for i in 0..n {
        let (xn, yn) = if i + 1 < n {
            (x[i + 1], y[i + 1])
        } else {
            (0.0, w_false)
        };
        let rf = (i as f64 + 0.5) * h;
        s += 4.0 * pi * rf * rf / h * 0.5 * ((x[i] - xn).powi(2) + (y[i] - yn).powi(2));
    }
    s
}

fn rad_grad(
    x: &[f64],
    y: &[f64],
    vol: &[f64],
    h: f64,
    p: &ModelParams,
    w_false: f64,
) -> (Vec<f64>, Vec<f64>) {
    let n = x.len();
    let pi = std::f64::consts::PI;
    let mut gx = vec![0.0_f64; n];
    let mut gy = vec![0.0_f64; n];
    for i in 0..n {
        let (ux, uy) = potential_grad_dimless(x[i], y[i], T_REF, p);
        gx[i] = vol[i] * ux;
        gy[i] = vol[i] * uy;
    }
    for i in 0..n {
        let (xn, yn) = if i + 1 < n {
            (x[i + 1], y[i + 1])
        } else {
            (0.0, w_false)
        };
        let rf = (i as f64 + 0.5) * h;
        let kf = 4.0 * pi * rf * rf / h;
        gx[i] += kf * (x[i] - xn);
        gy[i] += kf * (y[i] - yn);
        if i > 0 {
            let rf0 = (i as f64 - 0.5) * h;
            let kf0 = 4.0 * pi * rf0 * rf0 / h;
            gx[i] += kf0 * (x[i] - x[i - 1]);
            gy[i] += kf0 * (y[i] - y[i - 1]);
        }
    }
    (gx, gy)
}

struct RadialResult {
    s3: f64,
    q: f64,
    mu_q: f64,
    grad_res: f64,
    x0: f64,
    y0: f64,
    iters: usize,
    samples: Vec<(f64, f64, f64)>,
}

fn radial_relax(
    profile: &BounceProfile,
    p: &ModelParams,
    w_false: f64,
    n: usize,
    r_max: f64,
    q_target: Option<f64>,
) -> RadialResult {
    let h = r_max / n as f64;
    let pi = std::f64::consts::PI;
    let u_f = potential_ht_dimless(0.0, w_false, T_REF, p);
    let mut vol = vec![0.0_f64; n];
    for i in 0..n {
        let r = i as f64 * h;
        let lo = (r - 0.5 * h).max(0.0);
        let hi = r + 0.5 * h;
        vol[i] = 4.0 * pi / 3.0 * (hi.powi(3) - lo.powi(3));
    }
    let mut x = vec![0.0_f64; n];
    let mut y = vec![0.0_f64; n];
    for i in 0..n {
        let (hv, sv) = profile_interp(profile, i as f64 * h);
        x[i] = hv;
        y[i] = sv;
    }
    let q0: f64 = (0..n).map(|i| vol[i] * x[i] * x[i]).sum();
    let q_fix = q_target.unwrap_or(q0);
    let sc0 = (q_fix / q0.max(1.0e-30)).sqrt();
    for v in x.iter_mut() {
        *v *= sc0;
    }
    let mut s = rad_action(&x, &y, &vol, h, p, u_f, w_false);
    let mut alpha = 1.0_f64;
    let mut prev_x = x.clone();
    let mut prev_y = y.clone();
    let mut prev_gx = vec![0.0_f64; n];
    let mut prev_gy = vec![0.0_f64; n];
    let mut last_mu = 0.0_f64;
    let mut last_res = f64::INFINITY;
    let mut iters = 0usize;
    for iter in 0..100000 {
        iters = iter;
        let (mut gx, gy) = rad_grad(&x, &y, &vol, h, p, w_false);
        let mut dot = 0.0_f64;
        let mut nn = 0.0_f64;
        for i in 0..n {
            let nu = 2.0 * vol[i] * x[i];
            dot += gx[i] * nu;
            nn += nu * nu;
        }
        let lam = if nn > 0.0 { dot / nn } else { 0.0 };
        last_mu = lam;
        for i in 0..n {
            gx[i] -= lam * 2.0 * vol[i] * x[i];
        }
        let mut res = 0.0_f64;
        for i in 0..n {
            res = res.max(gx[i].abs()).max(gy[i].abs());
        }
        last_res = res;
        if res < 1.0e-7 {
            break;
        }
        if iter > 0 {
            let mut ss = 0.0_f64;
            let mut sy = 0.0_f64;
            for i in 0..n {
                let dx = x[i] - prev_x[i];
                let dy = y[i] - prev_y[i];
                ss += dx * dx + dy * dy;
                sy += dx * (gx[i] - prev_gx[i]) + dy * (gy[i] - prev_gy[i]);
            }
            if sy > 1.0e-20 && ss > 0.0 {
                alpha = (ss / sy).clamp(1.0e-8, 1.0e-1);
            } else {
                alpha = 1.0e-2;
            }
        }
        let sum_g2: f64 =
            gx.iter().map(|v| v * v).sum::<f64>() + gy.iter().map(|v| v * v).sum::<f64>();
        if sum_g2 <= 0.0 {
            break;
        }
        let mut step = alpha;
        let mut accepted = false;
        let mut xn = vec![0.0_f64; n];
        let mut yn = vec![0.0_f64; n];
        let mut an = s;
        for _ in 0..50 {
            for i in 0..n {
                xn[i] = x[i] - step * gx[i];
                yn[i] = y[i] - step * gy[i];
            }
            let qn: f64 = (0..n).map(|i| vol[i] * xn[i] * xn[i]).sum();
            let scale = if qn > 0.0 { (q_fix / qn).sqrt() } else { 1.0 };
            for v in xn.iter_mut() {
                *v *= scale;
            }
            an = rad_action(&xn, &yn, &vol, h, p, u_f, w_false);
            if an <= s - 1.0e-4 * step * sum_g2
                || (step < 1.0e-4 && an <= s + 1.0e-11 * (1.0 + s.abs()))
            {
                accepted = true;
                break;
            }
            step *= 0.5;
        }
        if !accepted {
            break;
        }
        prev_x.copy_from_slice(&x);
        prev_y.copy_from_slice(&y);
        prev_gx.copy_from_slice(&gx);
        prev_gy.copy_from_slice(&gy);
        x.copy_from_slice(&xn);
        y.copy_from_slice(&yn);
        s = an;
    }
    RadialResult {
        s3: s,
        q: q_fix,
        mu_q: last_mu,
        grad_res: last_res,
        x0: x[0],
        y0: y[0],
        iters,
        samples: (0..5)
            .map(|k| {
                let idx = (k * n / 5).min(n - 1);
                (idx as f64 * h, x[idx], y[idx])
            })
            .collect(),
    }
}

struct ShootOut {
    x_end: f64,
    y_end: f64,
    s3: f64,
    ok: bool,
}
fn integrate_1d(x0: f64, y0: f64, p: &ModelParams, w_false: f64, r_max: f64, dr: f64) -> ShootOut {
    let (gx0, gy0) = potential_grad_dimless(x0, y0, T_REF, p);
    let mut x = x0 + gx0 * dr * dr / 6.0;
    let mut y = y0 + gy0 * dr * dr / 6.0;
    let mut vx = gx0 * dr / 3.0;
    let mut vy = gy0 * dr / 3.0;
    let mut r = dr;
    let u_false = potential_ht_dimless(0.0, w_false, T_REF, p);
    let mut s3 = 0.0_f64;
    let accel = |xx: f64, yy: f64, vxx: f64, vyy: f64, rr: f64| {
        let (ax, ay) = potential_grad_dimless(xx, yy, T_REF, p);
        (ax - 2.0 * vxx / rr, ay - 2.0 * vyy / rr)
    };
    while r < r_max {
        let u_old = potential_ht_dimless(x, y, T_REF, p) - u_false;
        let (a1x, a1y) = accel(x, y, vx, vy, r);
        let x2 = x + 0.5 * dr * vx;
        let y2 = y + 0.5 * dr * vy;
        let vx2 = vx + 0.5 * dr * a1x;
        let vy2 = vy + 0.5 * dr * a1y;
        let (a2x, a2y) = accel(x2, y2, vx2, vy2, r + 0.5 * dr);
        let x3 = x + 0.5 * dr * vx2;
        let y3 = y + 0.5 * dr * vy2;
        let vx3 = vx + 0.5 * dr * a2x;
        let vy3 = vy + 0.5 * dr * a2y;
        let (a3x, a3y) = accel(x3, y3, vx3, vy3, r + 0.5 * dr);
        let x4 = x + dr * vx3;
        let y4 = y + dr * vy3;
        let vx4 = vx + dr * a3x;
        let vy4 = vy + dr * a3y;
        let (a4x, a4y) = accel(x4, y4, vx4, vy4, r + dr);
        let xn = x + dr / 6.0 * (vx + 2.0 * vx2 + 2.0 * vx3 + vx4);
        let yn = y + dr / 6.0 * (vy + 2.0 * vy2 + 2.0 * vy3 + vy4);
        let vxn = vx + dr / 6.0 * (a1x + 2.0 * a2x + 2.0 * a3x + a4x);
        let vyn = vy + dr / 6.0 * (a1y + 2.0 * a2y + 2.0 * a3y + a4y);
        if !(xn.is_finite() && yn.is_finite() && vxn.is_finite() && vyn.is_finite()) {
            return ShootOut {
                x_end: f64::NAN,
                y_end: f64::NAN,
                s3: f64::NAN,
                ok: false,
            };
        }
        if xn.abs() > 1.0e2 || yn.abs() > 1.0e2 {
            return ShootOut {
                x_end: 1.0e2,
                y_end: 1.0e2,
                s3: 1.0e2,
                ok: false,
            };
        }
        let u_new = potential_ht_dimless(xn, yn, T_REF, p) - u_false;
        let r2 = r + dr;
        s3 += 0.5
            * dr
            * (r * r * (0.5 * (vx * vx + vy * vy) + u_old)
                + r2 * r2 * (0.5 * (vxn * vxn + vyn * vyn) + u_new));
        x = xn;
        y = yn;
        vx = vxn;
        vy = vyn;
        r = r2;
    }
    ShootOut {
        x_end: x,
        y_end: y,
        s3: 4.0 * std::f64::consts::PI * s3,
        ok: true,
    }
}
fn solve_free_bounce(
    x0g: f64,
    y0g: f64,
    p: &ModelParams,
    w_false: f64,
    r_max: f64,
    dr: f64,
) -> Option<(f64, f64, f64, f64)> {
    let mut x0 = x0g;
    let mut y0 = y0g;
    for _ in 0..80 {
        let base = integrate_1d(x0, y0, p, w_false, r_max, dr);
        if !base.ok {
            return None;
        }
        let fx = base.x_end;
        let fy = base.y_end - w_false;
        let nrm = (fx * fx + fy * fy).sqrt();
        if nrm < 1.0e-7 {
            return Some((x0, y0, base.s3, nrm));
        }
        let ex = 1.0e-7_f64.max(1.0e-6 * x0.abs());
        let ey = 1.0e-7_f64.max(1.0e-6 * y0.abs());
        let bx = integrate_1d(x0 + ex, y0, p, w_false, r_max, dr);
        let by = integrate_1d(x0, y0 + ey, p, w_false, r_max, dr);
        if !bx.ok || !by.ok {
            return None;
        }
        let j11 = (bx.x_end - fx) / ex;
        let j21 = (bx.y_end - base.y_end) / ex;
        let j12 = (by.x_end - fx) / ey;
        let j22 = (by.y_end - base.y_end) / ey;
        let det = j11 * j22 - j12 * j21;
        if det.abs() < 1.0e-30 {
            return None;
        }
        let mut dx = -(j22 * fx - j12 * fy) / det;
        let mut dy = -(-j21 * fx + j11 * fy) / det;
        let big = dx.abs().max(dy.abs());
        if big > 0.05 {
            dx *= 0.05 / big;
            dy *= 0.05 / big;
        }
        let mut lam = 1.0;
        let mut accepted = false;
        for _ in 0..40 {
            let nx = x0 + lam * dx;
            let ny = y0 + lam * dy;
            if nx > 2.0 && ny >= 0.0 && ny < w_false {
                let t1 = integrate_1d(nx, ny, p, w_false, r_max, dr);
                if t1.ok {
                    let n1 = (t1.x_end * t1.x_end + (t1.y_end - w_false).powi(2)).sqrt();
                    if n1 < nrm {
                        x0 = nx;
                        y0 = ny;
                        accepted = true;
                        break;
                    }
                }
            }
            lam *= 0.5;
        }
        if !accepted {
            return None;
        }
    }
    None
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = String::new();
    let rows = bubble_wall_diagnostics()?;
    let _ = writeln!(out, "=== DIAG TABLE: 3D bubble wall volume-constrained relaxation (m_sigma=122, T_ref=40, R_lat=3.2) ===");
    let _ = writeln!(out, "| mesh | V | S3_DEC/T | rel_to_1d | grad_res | mu_Q | Q_init | Q_final | R_eff | cv_5fold | cv_3fold | cv_2fold | cv_all | mean_5fold | mean_3fold | mean_2fold |");
    let _ = writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for r in &rows {
        let _ = writeln!(
            out,
            "| {} | {} | {:.4} | {:.4} | {:.3e} | {:.4e} | {:.6e} | {:.6e} | {:.4} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.4} | {:.4} | {:.4} |",
            r.mesh, r.v, r.s3_dec_over_t, r.rel_to_1d, r.grad_res, r.mu_q, r.q_init, r.q_final, r.r_eff,
            r.cv_5fold, r.cv_3fold, r.cv_2fold, r.cv_all, r.mean_5fold, r.mean_3fold, r.mean_2fold
        );
    }
    let p = z2_model(M_REF, LAM_HS, LAM_S);
    let opt = optimal_bounce_at(M_REF, LAM_HS, LAM_S, T_REF)?;
    let profile = bounce_profile(M_REF, LAM_HS, LAM_S, T_REF, opt.alpha_b)?;
    let w_false = profile.w_dim;
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "=== DIAG 1D: path-restricted vs free two-field O(3) (T_ref=40) ==="
    );
    let _ = writeln!(out, "| item | value |");
    let _ = writeln!(out, "| :--- | ---: |");
    let _ = writeln!(out, "| path_restricted_s3_over_t | {:.6} |", opt.s3_over_t);
    let _ = writeln!(out, "| profile_radius | {:.6} |", profile.radius);
    let _ = writeln!(out, "| w_false | {:.6} |", w_false);
    let _ = writeln!(out, "| profile_h0 | {:.6} |", profile.h_dim[0]);
    let _ = writeln!(out, "| profile_s0 | {:.6} |", profile.s_dim[0]);
    // path bounce 2-field ODE residual
    let dr = 0.04_f64;
    let mut max_rx = 0.0_f64;
    let mut max_ry = 0.0_f64;
    for i in 12..100 {
        let rho = profile.rho[i];
        let hp = (profile.h_dim[i + 1] - profile.h_dim[i - 1]) / (2.0 * dr);
        let sp = (profile.s_dim[i + 1] - profile.s_dim[i - 1]) / (2.0 * dr);
        let hpp =
            (profile.h_dim[i + 1] - 2.0 * profile.h_dim[i] + profile.h_dim[i - 1]) / (dr * dr);
        let spp =
            (profile.s_dim[i + 1] - 2.0 * profile.s_dim[i] + profile.s_dim[i - 1]) / (dr * dr);
        let (ux, uy) = potential_grad_dimless(profile.h_dim[i], profile.s_dim[i], T_REF, &p);
        max_rx = max_rx.max((hpp + 2.0 * hp / rho - ux).abs());
        max_ry = max_ry.max((spp + 2.0 * sp / rho - uy).abs());
    }
    let _ = writeln!(
        out,
        "| path_bounce_2field_ode_resid | max_rx={max_rx:.6e} max_ry={max_ry:.6e} |"
    );
    // radial constrained relaxation
    let n = 400usize;
    let r_max = 20.0_f64;
    let rel0 = radial_relax(&profile, &p, w_false, n, r_max, None);
    let _ = writeln!(
        out,
        "| radial_relax(Q=Q_init) | S3/T={:.4} Q={:.6e} mu_Q={:.4e} grad_res={:.2e} x0={:.4} y0={:.4} iters={} |",
        rel0.s3, rel0.q, rel0.mu_q, rel0.grad_res, rel0.x0, rel0.y0, rel0.iters
    );
    let mut lo = 0.4_f64;
    let mut hi = 0.8_f64;
    for k in 0..12 {
        let mid = 0.5 * (lo + hi);
        let rel = radial_relax(&profile, &p, w_false, n, r_max, Some(rel0.q * mid));
        let _ = writeln!(
            out,
            "| radial_bisect {k} Q={mid:.5}*Q0 | S3/T={:.4} mu_Q={:.4e} grad_res={:.2e} x0={:.4} y0={:.4} iters={} |",
            rel.s3, rel.mu_q, rel.grad_res, rel.x0, rel.y0, rel.iters
        );
        if rel.mu_q > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let qstar = 0.5 * (lo + hi);
    let rels = radial_relax(&profile, &p, w_false, n, r_max, Some(rel0.q * qstar));
    let _ = writeln!(
        out,
        "| radial_free_bounce Q*={qstar:.6}*Q0 | S3/T={:.4} mu_Q={:.4e} grad_res={:.2e} x0={:.4} y0={:.4} |",
        rels.s3, rels.mu_q, rels.grad_res, rels.x0, rels.y0
    );
    for (r, xv, yv) in &rels.samples {
        let _ = writeln!(out, "| radial_profile r={r:.2} | x={xv:.5} y={yv:.5} |");
    }
    let rel800 = radial_relax(&profile, &p, w_false, 800, r_max, Some(rels.q));
    let _ = writeln!(
        out,
        "| radial_free_bounce_n800 Q*={qstar:.6}*Q0 | S3/T={:.4} mu_Q={:.4e} grad_res={:.2e} x0={:.4} y0={:.4} |",
        rel800.s3, rel800.mu_q, rel800.grad_res, rel800.x0, rel800.y0
    );
    // 用徑向解中心值當初猜做 2-field 打靶驗證
    for &rmax in &[12.0_f64, 20.0, 30.0] {
        if let Some(sol) = solve_free_bounce(rels.x0, rels.y0, &p, w_false, rmax, 1.0e-3) {
            let _ = writeln!(
                out,
                "| shooting_from_radial(R_max={rmax}) | h0={:.6} s0={:.6} S3/T={:.4} resid={:.2e} |",
                sol.0, sol.1, sol.2, sol.3
            );
        } else {
            let t = integrate_1d(rels.x0, rels.y0, &p, w_false, rmax, 1.0e-3);
            let _ = writeln!(
                out,
                "| shooting_from_radial(R_max={rmax}) failed | x_end={:e} y_end={:e} ok={} |",
                t.x_end, t.y_end, t.ok
            );
        }
    }
    let dir = "results/w8_3_d6_fopt";
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(format!("{dir}/diagnostics.txt"), &out);
    print!("{out}");
    Ok(())
}
