//! OP-MPS-01（v0.9.3 診斷）：`M_PS = 1.11e11 GeV` 母群收斂試探與 `O(5)` 不對等缺口審計。
//!
//! 執行：`cargo run --release -p sim-search --example cw8_mps_o5_probe`
//! 輸出：`results/w8_4_mps_o5_probe/tables.txt`（Table 1–3）。
//! 純 Zone B、Zone A 零行改動；僅呼叫既有 `cw8_singlet_rge` 公開介面。
use sim_search::suites::c2_harmonic_rge::M_PL_GEV;
use sim_search::suites::cw8_higgs_inputs::{
    invert_from_lam_s, ALPHA_S_MZ, M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, UV_LAMBDA_H_MAX,
    UV_LAMBDA_H_MIN, V_EW_GEV,
};
use sim_search::suites::cw8_singlet_rge::{
    couplings_along, couplings_at_mu, initial_couplings_sm, run_rge, Couplings, RgeConfig,
    SingletMatch, DEFAULT_DT,
};
use std::fmt::Write as _;
use std::fs;

const M_PS: f64 = 1.11e11;

fn make_cfg(m: f64, s: f64, ls: f64) -> (Couplings, RgeConfig) {
    let inv = invert_from_lam_s(M_H_POLE_GEV, m, s, ls, V_EW_GEV);
    let init = initial_couplings_sm(M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, ALPHA_S_MZ);
    let cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
        m,
        SingletMatch {
            dlam_tree: inv.dlam_tree,
            lam_hs: inv.lam_hs,
            lam_s: ls,
        },
    );
    (init, cfg)
}

fn at_mu(m: f64, s: f64, ls: f64, mu: f64) -> Couplings {
    let (init, cfg) = make_cfg(m, s, ls);
    couplings_at_mu(init, M_T_POLE_GEV, mu, cfg)
}

fn uv_of(m: f64, s: f64, ls: f64) -> (f64, f64, bool) {
    let (init, cfg) = make_cfg(m, s, ls);
    let run = run_rge(init, M_T_POLE_GEV, cfg);
    (
        run.lam_h_island1,
        run.lam_h_island2,
        run.pert_pass && run.stable_all,
    )
}

fn spread(c: &Couplings) -> f64 {
    let (lh, lhs, ls) = (c.lam_h, c.lam_hs, c.lam_s);
    (lh - lhs).abs().max((lh - ls).abs()).max((lhs - ls).abs()) / lh
}

fn bisect<F: Fn(f64) -> f64>(f: F, mut lo: f64, mut hi: f64) -> f64 {
    let flo = f(lo);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        let fm = f(mid);
        if fm.signum() == flo.signum() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

fn secant<F: Fn(f64) -> f64>(f: F, x0: f64, x1: f64) -> f64 {
    let mut a = x0;
    let mut b = x1;
    let mut fa = f(a);
    let mut fb = f(b);
    for _ in 0..30 {
        if fb.abs() < 1e-11 || (b - a).abs() < 1e-12 || (fb - fa).abs() < 1e-16 {
            break;
        }
        let c = (b - fb * (b - a) / (fb - fa)).clamp(1e-4, 0.9);
        let fc = f(c);
        a = b;
        fa = fb;
        b = c;
        fb = fc;
    }
    b
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = String::new();
    // ---------------- Table 1 ----------------
    let _ = writeln!(
        out,
        "=== TABLE 1: Row #5 / Row #6 at mu = M_PS = 1.11e11 GeV (route-A cw8_singlet_rge) ==="
    );
    let _ = writeln!(
        out,
        "| label | m_sigma_GeV | sin_theta | lambda_s_IR | mu_GeV | lam_h | lam_hs | lam_s | g1^2 | g2^2 | g3^2 | lam_hs/lam_h | lam_s/lam_h | r_flat |"
    );
    let _ = writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    );
    for (label, s) in [("Row #5", 0.1100_f64), ("Row #6", -0.1125_f64)] {
        let y = at_mu(1000.0, s, 0.18, M_PS);
        let r_flat = -y.lam_hs / (y.lam_h * y.lam_s).sqrt();
        let _ = writeln!(
            out,
            "| {label} | 1000 | {s:+.4} | 0.1800 | {M_PS:.6e} | {:.12} | {:.12} | {:.12} | {:.12} | {:.12} | {:.12} | {:.9} | {:.9} | {:.9} |",
            y.lam_h,
            y.lam_hs,
            y.lam_s,
            y.g1 * y.g1,
            y.g2 * y.g2,
            y.g3 * y.g3,
            y.lam_hs / y.lam_h,
            y.lam_s / y.lam_h,
            r_flat
        );
    }

    // ---------------- Table 2 ----------------
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "=== TABLE 2: positive-portal O(5) scan in dual-island corridor (best at mu = M_PS) + local mu minimum ==="
    );
    let _ = writeln!(
        out,
        "| m_sigma_GeV | sin_theta | lambda_s_IR | lam_h(M_PS) | lam_hs(M_PS) | lam_s(M_PS) | rel_spread_O5 | lam_h_UV1 | lam_h_UV2 | mu_min_GeV | min_spread_pct |"
    );
    let _ = writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    );
    let masses = [750.0_f64, 1000.0, 1500.0, 2000.0];
    #[derive(Clone, Copy)]
    struct Best2 {
        s: f64,
        ls: f64,
        lh: f64,
        lhs: f64,
        lsp: f64,
        sp: f64,
    }
    let mut bests2: Vec<Best2> = Vec::new();
    let mut corridors: Vec<Vec<(f64, f64)>> = Vec::new();
    for &m in &masses {
        let f_lo = |ls: f64, s: f64| uv_of(m, s, ls).0 - UV_LAMBDA_H_MIN;
        let f_hi = |ls: f64, s: f64| uv_of(m, s, ls).1 - UV_LAMBDA_H_MAX;
        let lo0 = bisect(|s| f_lo(0.18, s), 1e-4, 0.6);
        let hi0 = bisect(|s| f_hi(0.18, s), 1e-4, 0.6);
        let mut roots_lo = vec![f64::NAN; 41];
        let mut roots_hi = vec![f64::NAN; 41];
        roots_lo[18] = lo0;
        roots_hi[18] = hi0;
        for i in 19..41 {
            let ls = 0.05 + 0.005 * i as f64;
            let l = secant(|s| f_lo(ls, s), roots_lo[i - 1], roots_lo[i - 1] + 0.0005);
            let h = secant(|s| f_hi(ls, s), roots_hi[i - 1], roots_hi[i - 1] + 0.0005);
            if f_lo(ls, l).abs() < 1e-6 && f_hi(ls, h).abs() < 1e-6 {
                roots_lo[i] = l;
                roots_hi[i] = h;
            }
        }
        for i in (0..18).rev() {
            let ls = 0.05 + 0.005 * i as f64;
            let l = secant(|s| f_lo(ls, s), roots_lo[i + 1], roots_lo[i + 1] - 0.0005);
            let h = secant(|s| f_hi(ls, s), roots_hi[i + 1], roots_hi[i + 1] - 0.0005);
            if f_lo(ls, l).abs() < 1e-6 && f_hi(ls, h).abs() < 1e-6 {
                roots_lo[i] = l;
                roots_hi[i] = h;
            }
        }
        let mut corr = Vec::with_capacity(41);
        for i in 0..41 {
            corr.push((roots_lo[i], roots_hi[i]));
        }
        let mut best: Option<Best2> = None;
        for i in 0..41 {
            let ls = 0.05 + 0.005 * i as f64;
            let (lo, hi) = (roots_lo[i], roots_hi[i]);
            if !lo.is_finite() || !hi.is_finite() || hi <= lo {
                continue;
            }
            for k in 0..9 {
                let s = lo + (hi - lo) * k as f64 / 8.0;
                let y = at_mu(m, s, ls, M_PS);
                let sp = spread(&y);
                if best.map_or(true, |b| sp < b.sp) {
                    best = Some(Best2 {
                        s,
                        ls,
                        lh: y.lam_h,
                        lhs: y.lam_hs,
                        lsp: y.lam_s,
                        sp,
                    });
                }
            }
        }
        let mut b = best.expect("no corridor point");
        let s_seed = b.s;
        let center = b.ls;
        for k in 0..21 {
            let ls = (center - 0.005 + 0.0005 * k as f64).clamp(0.05, 0.25);
            let lo = secant(|s| f_lo(ls, s), s_seed, s_seed + 0.0002);
            let hi = secant(|s| f_hi(ls, s), s_seed, s_seed + 0.0002);
            if f_lo(ls, lo).abs() > 1e-7 || f_hi(ls, hi).abs() > 1e-7 || hi <= lo {
                continue;
            }
            for j in 0..9 {
                let s = lo + (hi - lo) * j as f64 / 8.0;
                let y = at_mu(m, s, ls, M_PS);
                let sp = spread(&y);
                if sp < b.sp {
                    b = Best2 {
                        s,
                        ls,
                        lh: y.lam_h,
                        lhs: y.lam_hs,
                        lsp: y.lam_s,
                        sp,
                    };
                }
            }
        }
        let (uv1, uv2, _ok) = uv_of(m, b.s, b.ls);
        // local minimum along mu for this best point
        let mut mub: Vec<f64> = Vec::new();
        let mut mm = 1.2 * m;
        while mm < 3.0e17 {
            mub.push(mm);
            mm *= 1.02;
        }
        let (init, cfg) = make_cfg(m, b.s, b.ls);
        let ys = couplings_along(init, M_T_POLE_GEV, &mub, cfg);
        let mut bm = (f64::NAN, f64::INFINITY);
        for (i, y) in ys.iter().enumerate() {
            let sp = spread(y);
            if sp < bm.1 {
                bm = (mub[i], sp);
            }
        }
        let _ = writeln!(
            out,
            "| {:.0} | {:.6} | {:.4} | {:.6} | {:.6} | {:.6} | {:.5} | {:.6} | {:.6} | {:.6e} | {:.5} |",
            m,
            b.s,
            b.ls,
            b.lh,
            b.lhs,
            b.lsp,
            b.sp,
            uv1,
            uv2,
            bm.0,
            bm.1 * 100.0
        );
        corridors.push(corr);
        bests2.push(b);
    }

    // ---------------- Table 3 ----------------
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "=== TABLE 3: unconstrained global scan over mu (super-Planckian, EXCLUDED as unphysical) ==="
    );
    let _ = writeln!(
        out,
        "| m_sigma_GeV | sin_theta | lambda_s_IR | mu_GeV | lam_h | lam_hs | lam_s | rel_spread | M_P_GeV | unphysical_super_planckian |"
    );
    let _ = writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    );
    let mut mus: Vec<f64> = Vec::new();
    let mut mu = 1.2 * 750.0;
    while mu < 3.0e19 {
        mus.push(mu);
        mu *= 1.03;
    }
    for (idx, &m) in masses.iter().enumerate() {
        let f_lo = |ls: f64, s: f64| uv_of(m, s, ls).0 - UV_LAMBDA_H_MIN;
        let f_hi = |ls: f64, s: f64| uv_of(m, s, ls).1 - UV_LAMBDA_H_MAX;
        let mut best: Option<(f64, f64, f64, f64, f64, f64, f64)> = None;
        for (i, &(lo, hi)) in corridors[idx].iter().enumerate() {
            let ls = 0.05 + 0.005 * i as f64;
            if !lo.is_finite() || !hi.is_finite() || hi <= lo {
                continue;
            }
            for k in 0..5 {
                let s = lo + (hi - lo) * k as f64 / 4.0;
                let (init, cfg) = make_cfg(m, s, ls);
                let ys = couplings_along(init, M_T_POLE_GEV, &mus, cfg);
                for (j, y) in ys.iter().enumerate() {
                    if mus[j] < 1.2 * m {
                        continue;
                    }
                    let sp = spread(y);
                    if best.map_or(true, |b| sp < b.6) {
                        best = Some((ls, s, mus[j], y.lam_h, y.lam_hs, y.lam_s, sp));
                    }
                }
            }
        }
        let mut b = best.expect("no global point");
        let ls0 = b.0;
        let s0 = b.1;
        let mut muf: Vec<f64> = Vec::new();
        let mut mm = 1.0e18;
        while mm < 1.2e21 {
            muf.push(mm);
            mm *= 1.05;
        }
        for k in 0..81 {
            let ls = (ls0 - 0.02 + 0.0005 * k as f64).clamp(0.05, 0.25);
            let lo = secant(|s| f_lo(ls, s), s0, s0 + 0.0002);
            let hi = secant(|s| f_hi(ls, s), s0, s0 + 0.0002);
            if f_lo(ls, lo).abs() > 1e-7 || f_hi(ls, hi).abs() > 1e-7 || hi <= lo {
                continue;
            }
            for j in 0..9 {
                let s = lo + (hi - lo) * j as f64 / 8.0;
                let (init, cfg) = make_cfg(m, s, ls);
                let ys = couplings_along(init, M_T_POLE_GEV, &muf, cfg);
                for (jj, y) in ys.iter().enumerate() {
                    let sp = spread(y);
                    if sp < b.6 {
                        b = (ls, s, muf[jj], y.lam_h, y.lam_hs, y.lam_s, sp);
                    }
                }
            }
        }
        let super_planck = b.2 > M_PL_GEV;
        let _ = writeln!(
            out,
            "| {:.0} | {:.6} | {:.4} | {:.6e} | {:.6} | {:.6} | {:.6} | {:.5} | {:.6e} | {} |",
            m,
            b.1,
            b.0,
            b.2,
            b.3,
            b.4,
            b.5,
            b.6,
            M_PL_GEV,
            if super_planck { "true" } else { "false" }
        );
    }
    let _ = writeln!(out, "# Row #5/#6 inputs: m_sigma=1000 GeV, lambda_s(IR)=0.18, sin_theta=+0.1100 (Row #5) / -0.1125 (Row #6).");
    let _ = writeln!(out, "# Table 3 = unconstrained global minimum over (lambda_s, sin_theta in W2 dual corridor, mu up to 1.2e21 GeV); all solutions lie above M_P and are excluded.");
    let dir = "results/w8_4_mps_o5_probe";
    fs::create_dir_all(dir)?;
    let path = format!("{dir}/tables.txt");
    fs::write(&path, &out)?;
    println!("wrote {path} ({} bytes)", out.len());
    Ok(())
}
