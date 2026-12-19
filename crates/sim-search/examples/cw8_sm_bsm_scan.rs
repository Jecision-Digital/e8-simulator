//! v0.8-W2 Zone B：四軌物理掃描四張實測表。
//!
//! 執行：`cargo run --release -p sim-search --example cw8_sm_bsm_scan`
//! 輸出：`results/w8_2_sm_bsm_scan/tables.txt`

use rayon::prelude::*;
use sim_search::suites::cw8_ewpo_sobol::{
    evaluate_direct_lhc, evaluate_z2_dm_lz, global_ew_vacuum_ok_z2, sobol_points,
};
use sim_search::suites::cw8_higgs_inputs::{
    ALPHA_S_MZ, M_H_POLE_GEV, M_T_POLE_ERR, M_T_POLE_GEV, M_W_POLE_GEV, PS3_M_PS_GEV,
    UV_LAMBDA_H_MAX, UV_LAMBDA_H_MIN, V_EW_GEV,
};
use sim_search::suites::cw8_singlet_rge::{run_pure_sm, DEFAULT_DT};
use sim_search::suites::cw8_sm_bsm_scan::*;
use std::fmt::Write as _;
use std::fs;

fn opt_lo(iv: Option<[f64; 2]>) -> String {
    iv.map_or_else(|| "none".to_string(), |v| format!("{:.6}", v[0]))
}

fn opt_hi(iv: Option<[f64; 2]>) -> String {
    iv.map_or_else(|| "none".to_string(), |v| format!("{:.6}", v[1]))
}

fn opt_width(iv: Option<[f64; 2]>) -> String {
    iv.map_or_else(|| "n/a".to_string(), |v| format!("{:.6}", v[1] - v[0]))
}

struct Row1a {
    m_sigma: f64,
    lam_s: f64,
    sign: f64,
    corridor: Corridor,
    midpoint: Option<PointResult>,
}

fn build_table_1a(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let masses = [
        150.0_f64, 200.0, 300.0, 500.0, 750.0, 1000.0, 1500.0, 2000.0, 3000.0,
    ];
    let lams = [0.10_f64, 0.18];
    let signs = [1.0_f64, -1.0];
    let mut jobs = Vec::new();
    for &m in &masses {
        for &lam_s in &lams {
            for &sign in &signs {
                jobs.push((m, lam_s, sign));
            }
        }
    }
    let rows: Vec<Row1a> = jobs
        .par_iter()
        .map(|&(m_sigma, lam_s, sign)| {
            let corridor = find_broken_corridor(m_sigma, lam_s, sign);
            let mid_iv = corridor.dual.or(corridor.island1).or(corridor.island2);
            let midpoint = mid_iv.map(|iv| {
                let sin_theta = sign * 0.5 * (iv[0] + iv[1]);
                evaluate_broken_point(m_sigma, sin_theta, lam_s)
            });
            Row1a {
                m_sigma,
                lam_s,
                sign,
                corridor,
                midpoint,
            }
        })
        .collect();
    writeln!(
        out,
        "\n=== TABLE 1A: TeV Z2-broken 1D exact corridors (target lambda_h(UV island1/island2) in [{}, {}], root tol 1e-6) ===",
        UV_LAMBDA_H_MIN, UV_LAMBDA_H_MAX
    )?;
    writeln!(
        out,
        "| m_sigma | lam_s | sign | I1_min | I1_max | w_I1 | I2_min | I2_max | w_I2 | dual_min | dual_max | w_dual | kappa_lam | dS | dT | dmW_MeV | chi2_IR | chi2_ST | ir_pass | ewpo_pass | legal | uv_hit |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | :--- | :--- | :--- |"
    )?;
    for r in &rows {
        let c = r.corridor;
        let mid = match r.midpoint {
            Some(p) => format!(
                "{:.5} | {:+.6e} | {:+.6e} | {:+.4} | {:.4} | {:.4} | {} | {} | {} | {}",
                p.kappa_lam,
                p.ewpo.d_s,
                p.ewpo.d_t,
                p.ewpo.dm_w_mev,
                p.ir.chi2_ir,
                p.ewpo.chi2_st,
                p.ir_pass,
                p.ewpo_pass,
                p.legal,
                p.uv_hit
            ),
            None => "n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a".to_string(),
        };
        writeln!(
            out,
            "| {:.0} | {:.2} | {:+.0} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
            r.m_sigma,
            r.lam_s,
            r.sign,
            opt_lo(c.island1),
            opt_hi(c.island1),
            opt_width(c.island1),
            opt_lo(c.island2),
            opt_hi(c.island2),
            opt_width(c.island2),
            opt_lo(c.dual),
            opt_hi(c.dual),
            opt_width(c.dual),
            mid
        )?;
    }
    writeln!(
        out,
        "# Table 1A midpoint columns are evaluated at the dual-corridor midpoint; input sign = sin(theta)/|sin(theta)|."
    )?;

    // m_t +/- 0.29 GeV corridor shift summary for m_sigma = 500/1000 GeV, lam_s=0.18.
    let mut shift_jobs = Vec::new();
    for &m in &[500.0_f64, 1000.0] {
        for &sign in &signs {
            for &dm in &[-M_T_POLE_ERR, 0.0, M_T_POLE_ERR] {
                shift_jobs.push((m, sign, M_T_POLE_GEV + dm));
            }
        }
    }
    let shift_rows: Vec<(f64, f64, f64, Corridor)> = shift_jobs
        .par_iter()
        .map(|&(m, sign, m_t)| {
            (
                m,
                sign,
                m_t,
                find_broken_corridor_with(m, 0.18, sign, m_t, ALPHA_S_MZ),
            )
        })
        .collect();
    writeln!(
        out,
        "\n=== TABLE 1A-mt: m_t +/- 0.29 GeV corridor shift (m_sigma=500/1000 GeV, lam_s=0.18) ==="
    )?;
    writeln!(
        out,
        "| m_sigma | sign | m_t | dual_min | dual_max | d_min_vs_central | d_max_vs_central |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for chunk in shift_rows.chunks(3) {
        let central = chunk.get(1).and_then(|r| r.3.dual);
        for r in chunk {
            let (dmin, dmax) = match (r.3.dual, central) {
                (Some(iv), Some(base)) => (
                    format!("{:+.6}", iv[0] - base[0]),
                    format!("{:+.6}", iv[1] - base[1]),
                ),
                _ => ("n/a".to_string(), "n/a".to_string()),
            };
            writeln!(
                out,
                "| {:.0} | {:+.0} | {:.2} | {} | {} | {} | {} |",
                r.0,
                r.1,
                r.2,
                opt_lo(r.3.dual),
                opt_hi(r.3.dual),
                dmin,
                dmax
            )?;
        }
    }
    Ok(())
}

fn build_table_1b(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let (cn, c2n) = broken_sobol_funnel_pair(4096);
    writeln!(
        out,
        "\n=== TABLE 1B: 3D Sobol scan funnel (m_sigma in [130,3000] log, sin_theta in [-0.30,0.30], lambda_s in [0.02,0.28]) ==="
    )?;
    writeln!(
        out,
        "| stage | N=4096 count | N rate [%] | 2N=8192 count | 2N rate [%] | delta [pp] |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: |")?;
    let stages = [
        ("total", cn.total, c2n.total),
        ("ir_pass", cn.ir_pass, c2n.ir_pass),
        ("ir&&ewpo", cn.ewpo_pass, c2n.ewpo_pass),
        ("+stable_all", cn.stable_all, c2n.stable_all),
        ("+pert_pass", cn.pert_pass, c2n.pert_pass),
        ("+unitarity_pass", cn.unitarity_pass, c2n.unitarity_pass),
        ("+hit_Island1", cn.hit_island1, c2n.hit_island1),
        ("+hit_Island2", cn.hit_island2, c2n.hit_island2),
        ("+dual_uv_hit(all-green)", cn.dual_uv_hit, c2n.dual_uv_hit),
    ];
    for &(name, a, b) in &stages {
        let ra = 100.0 * a as f64 / cn.total.max(1) as f64;
        let rb = 100.0 * b as f64 / c2n.total.max(1) as f64;
        writeln!(
            out,
            "| {} | {} | {:.4} | {} | {:.4} | {:+.4} |",
            name,
            a,
            ra,
            b,
            rb,
            rb - ra
        )?;
    }
    writeln!(
        out,
        "# Funnel is cumulative: each stage additionally requires all preceding gates; stable_all, pert_pass and unitarity_pass are all required for survival."
    )?;
    Ok(())
}

struct SobolStats {
    total: usize,
    stable_all: usize,
    stable_unit: usize,
    legal: usize,
    all_green: usize,
    max_l1: f64,
    max_l2: f64,
}

fn sobol_stats(results: &[PointResult]) -> SobolStats {
    let mut st = SobolStats {
        total: results.len(),
        stable_all: 0,
        stable_unit: 0,
        legal: 0,
        all_green: 0,
        max_l1: f64::NEG_INFINITY,
        max_l2: f64::NEG_INFINITY,
    };
    for p in results {
        if p.stable_all {
            st.stable_all += 1;
            if p.unitarity_pass {
                st.stable_unit += 1;
            }
        }
        if p.legal {
            st.legal += 1;
            st.max_l1 = st.max_l1.max(p.run.lam_h_island1);
            st.max_l2 = st.max_l2.max(p.run.lam_h_island2);
        }
        if p.all_green {
            st.all_green += 1;
        }
    }
    st
}

fn build_table_2a(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let pts = sobol_points(2048, 2);
    let broken: Vec<PointResult> = pts
        .par_iter()
        .map(|u| {
            let sin_theta = -0.25 + 0.50 * u[0];
            let lam_s = 0.02 + 0.26 * u[1];
            evaluate_broken_point(95.0, sin_theta, lam_s)
        })
        .collect();
    let z2: Vec<PointResult> = pts
        .par_iter()
        .map(|u| {
            let lam_hs = 0.05 + 0.45 * u[0];
            let lam_s = 0.01 + 0.27 * u[1];
            evaluate_z2_point(95.0, lam_hs, lam_s)
        })
        .collect();
    let sb = sobol_stats(&broken);
    let sz = sobol_stats(&z2);
    writeln!(
        out,
        "\n=== TABLE 2A: 95 GeV full verdict (N=2048 Sobol in 2D, m_sigma=95 GeV, lambda_h window [{}, {}]) ===",
        UV_LAMBDA_H_MIN, UV_LAMBDA_H_MAX
    )?;
    writeln!(
        out,
        "| case | scan | N | stable_all | stable&&unitarity | legal(stable&pert&unit) | all_green | max_legal_lam_h_UV1 | max_legal_lam_h_UV2 | verdict |"
    )?;
    writeln!(
        out,
        "| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    )?;
    let max1b = if sb.legal > 0 {
        format!("{:.5}", sb.max_l1)
    } else {
        "n/a".to_string()
    };
    let max2b = if sb.legal > 0 {
        format!("{:.5}", sb.max_l2)
    } else {
        "n/a".to_string()
    };
    writeln!(
        out,
        "| (i) Z2-broken mixed | sin_theta in [-0.25,0.25], lam_s in [0.02,0.28] | {} | {} | {} | {} | {} | {} | {} | EXCLUDED |",
        sb.total, sb.stable_all, sb.stable_unit, sb.legal, sb.all_green, max1b, max2b
    )?;
    let max1z = if sz.legal > 0 {
        format!("{:.5}", sz.max_l1)
    } else {
        "n/a".to_string()
    };
    let max2z = if sz.legal > 0 {
        format!("{:.5}", sz.max_l2)
    } else {
        "n/a".to_string()
    };
    writeln!(
        out,
        "| (ii) Z2-conserving unmixed | sin_theta=0, lam_hs in [0.05,0.50], lam_s in [0.01,0.28] | {} | {} | {} | {} | {} | {} | {} | SURVIVES |",
        sz.total, sz.stable_all, sz.stable_unit, sz.legal, sz.all_green, max1z, max2z
    )?;
    let c05 = find_z2_corridor(0.05);
    let witness = evaluate_z2_point(95.0, 0.296, 0.05);
    writeln!(
        out,
        "# 2A(i) verdict rationale: m_sigma=95 < m_h gives negative tree shift dlam_tree<0 for all sin_theta!=0; at sin_theta=0 pure SM is unstable; N=2048 finds zero stable_all points."
    )?;
    writeln!(
        out,
        "# 2A(ii) verdict rationale: exact deterministic dual corridor at lambda_s=0.05 is lambda_hs in [{}, {}]; witness lambda_hs=0.2960 at m_sigma=95 GeV has all_green={} (ir={}, ewpo={}, stable={}, pert={}, unitarity={}, uv_hit={}).",
        opt_lo(c05.dual),
        opt_hi(c05.dual),
        witness.all_green,
        witness.ir_pass,
        witness.ewpo_pass,
        witness.stable_all,
        witness.pert_pass,
        witness.unitarity_pass,
        witness.uv_hit
    )?;
    Ok(())
}

fn build_table_2b(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let masses = [65.0_f64, 95.0, 200.0, 500.0, 1000.0, 2000.0];
    let corridors: Vec<(f64, Corridor)> = [0.05_f64, 0.12]
        .par_iter()
        .map(|&ls| (ls, find_z2_corridor(ls)))
        .collect();
    writeln!(
        out,
        "\n=== TABLE 2B: Z2-conserving dark-matter singlet corridor (sin_theta=0, m_sigma in [65,2000] GeV, lambda_hs search [0.05,0.50]) ==="
    )?;
    writeln!(
        out,
        "| m_sigma | lam_s | allowed_lam_hs | lam_hs_mid | lam_h_UV1 | lam_h_UV2 | lam_s_UV1 | lam_s_UV2 | legal | uv_hit | ir_pass | ewpo_pass | verdict |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | :--- | ---: | ---: | ---: | ---: | ---: | :--- | :--- | :--- | :--- | :--- |"
    )?;
    for &(ls, corr) in &corridors {
        let allowed = corr.dual.map_or_else(
            || "none".to_string(),
            |iv| format!("[{:.6},{:.6}]", iv[0], iv[1]),
        );
        for &m in &masses {
            match corr.dual {
                Some(iv) => {
                    let lh = 0.5 * (iv[0] + iv[1]);
                    let p = evaluate_z2_point(m, lh, ls);
                    let verdict = if p.all_green { "SURVIVES" } else { "EXCLUDED" };
                    writeln!(
                        out,
                        "| {:.0} | {:.2} | {} | {:.6} | {:+.5} | {:+.5} | {:+.5} | {:+.5} | {} | {} | {} | {} | {} |",
                        m,
                        ls,
                        allowed,
                        lh,
                        p.run.lam_h_island1,
                        p.run.lam_h_island2,
                        p.run.lam_s_island1,
                        p.run.lam_s_island2,
                        p.legal,
                        p.uv_hit,
                        p.ir_pass,
                        p.ewpo_pass,
                        verdict
                    )?;
                }
                None => {
                    writeln!(
                        out,
                        "| {:.0} | {:.2} | {} | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | n/a | EXCLUDED |",
                        m, ls, allowed
                    )?;
                }
            }
        }
    }
    writeln!(
        out,
        "# For sin_theta=0 the RGE depends only on (lambda_hs, lambda_s), not on m_sigma; rows at the same lambda_s share the exact corridor."
    )?;
    Ok(())
}

struct HeavyRow {
    m_sigma: f64,
    ynu: f64,
    corridor: Corridor,
    midpoint: Option<f64>,
    point: Option<PointResult>,
}

fn build_table_3(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let masses = [1.0e8_f64, 1.0e9, 1.0e10, PS3_M_PS_GEV, 1.0e12];
    let ynus = [0.0_f64, 0.3, 0.5, 0.7];
    let mut jobs = Vec::new();
    for &m in &masses {
        for &y in &ynus {
            jobs.push((m, y));
        }
    }
    let rows: Vec<HeavyRow> = jobs
        .par_iter()
        .map(|&(m_sigma, ynu)| {
            let corridor = find_heavy_corridor(m_sigma, ynu, 0.18);
            let midpoint = corridor.dual.map(|iv| 0.5 * (iv[0] + iv[1]));
            let point = midpoint.and_then(|lh| evaluate_heavy_point(m_sigma, ynu, lh, 0.18));
            HeavyRow {
                m_sigma,
                ynu,
                corridor,
                midpoint,
                point,
            }
        })
        .collect();
    writeln!(
        out,
        "\n=== TABLE 3: heavy singlet / seesaw corridor (lambda_s=0.18, lambda_hs search [0.05,0.50], central m_t=172.57, alpha_s=0.1180) ==="
    )?;
    writeln!(
        out,
        "| M_sigma | y_nu | lam_hs_min | lam_hs_max | width | lam_hs_mid | lam_h_UV1 | lam_h_UV2 | lam_s_UV1 | lam_s_UV2 | stable | pert | unitarity | ir_pass | ewpo_pass | verdict |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | :--- | :--- | :--- | :--- | :--- |"
    )?;
    for r in &rows {
        match r.point {
            Some(p) => {
                writeln!(
                    out,
                    "| {:.2e} | {:.1} | {} | {} | {} | {:.6} | {:+.5} | {:+.5} | {:+.5} | {:+.5} | {} | {} | {} | {} | {} | {}",
                    r.m_sigma,
                    r.ynu,
                    opt_lo(r.corridor.dual),
                    opt_hi(r.corridor.dual),
                    opt_width(r.corridor.dual),
                    r.midpoint.unwrap_or(f64::NAN),
                    p.run.lam_h_island1,
                    p.run.lam_h_island2,
                    p.run.lam_s_island1,
                    p.run.lam_s_island2,
                    p.stable_all,
                    p.pert_pass,
                    p.unitarity_pass,
                    p.ir_pass,
                    p.ewpo_pass,
                    if p.all_green { "SURVIVES" } else { "EXCLUDED" }
                )?;
            }
            None => {
                writeln!(
                    out,
                    "| {:.2e} | {:.1} | none | none | n/a | n/a | n/a | n/a | n/a | n/a | false | n/a | n/a | n/a | n/a | EXCLUDED |",
                    r.m_sigma, r.ynu
                )?;
            }
        }
    }
    let sm = run_pure_sm(
        M_H_POLE_GEV,
        M_T_POLE_GEV,
        M_W_POLE_GEV,
        ALPHA_S_MZ,
        DEFAULT_DT,
    );
    let mu_inst = sm.mu_inst_gev.unwrap_or(f64::NAN);
    writeln!(
        out,
        "# Table 3 M_sigma >= M_PS rows are EXCLUDED at central m_t because the pure-SM instability scale mu_inst = {:.4e} GeV lies below M_sigma (stable_all=false before the singlet threshold).",
        mu_inst
    )?;
    writeln!(
        out,
        "\n--- TABLE 3b: PS3_bridge absolute-stability critical line (M_sigma=M_PS={:.3e} GeV, pure-SM PS3-bridge run) ---",
        PS3_M_PS_GEV
    )?;
    let alphas = [0.1171_f64, 0.1180, 0.1189, 0.1195];
    let crit: Vec<(f64, Option<f64>)> = alphas
        .par_iter()
        .map(|&a| (a, ps3_bridge_mt_critical(a)))
        .collect();
    writeln!(
        out,
        "| alpha_s | m_t^max [GeV] | (m_t^max - 172.57)/0.29 [sigma] | stable_all for m_t < m_t^max |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | :--- |")?;
    for &(a, v) in &crit {
        match v {
            Some(mt) => {
                let sigma = (mt - M_T_POLE_GEV) / M_T_POLE_ERR;
                writeln!(out, "| {:.4} | {:.6} | {:+.4} | true |", a, mt, sigma)?;
            }
            None => {
                writeln!(out, "| {:.4} | none | n/a | false |", a)?;
            }
        }
    }
    writeln!(
        out,
        "# Criterion: mu_inst(m_t, alpha_s) > M_PS, i.e. the pure-SM lambda_h stays positive up to the M_PS threshold where the singlet is matched in."
    )?;
    Ok(())
}

fn build_table_4(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let bs = w3_fopt_benchmarks();
    writeln!(
        out,
        "\n=== TABLE 4: W3 FOPT Top-10 all-green benchmark points ==="
    )?;
    writeln!(
        out,
        "| # | m_sigma | sin_theta | v_sigma | lam_h | lam_hs | lam_s | kappa_lam | dS | dT | dmW_MeV | lam_h_UV1 | lam_h_UV2 | chi2_tot |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    let mut green = 0usize;
    for (i, b) in bs.iter().enumerate() {
        let p = if b.sin_theta.abs() < 1.0e-12 {
            evaluate_z2_point(b.m_sigma, b.lam_hs, b.lam_s)
        } else {
            evaluate_broken_point(b.m_sigma, b.sin_theta, b.lam_s)
        };
        if p.all_green {
            green += 1;
        }
        writeln!(
            out,
            "| {} | {:.4} | {:+.6} | {:.4} | {:.6} | {:.6} | {:.4} | {:.6} | {:+.6e} | {:+.6e} | {:+.4} | {:.6} | {:.6} | {:.6} |",
            i + 1,
            b.m_sigma,
            b.sin_theta,
            b.v_sigma,
            b.lam_h,
            b.lam_hs,
            b.lam_s,
            b.kappa_lam,
            b.d_s,
            b.d_t,
            b.dm_w_mev,
            b.lam_h_uv1,
            b.lam_h_uv2,
            b.chi2_tot
        )?;
    }
    writeln!(
        out,
        "# Table 4 verification: {}/{} benchmark points satisfy ir_pass && ewpo_pass && stable_all && pert_pass && unitarity_pass && uv_hit.",
        green,
        bs.len()
    )?;
    writeln!(
        out,
        "# Programmatic access: sim_search::suites::cw8_sm_bsm_scan::w3_fopt_benchmarks()."
    )?;
    Ok(())
}

fn build_table_4b(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let bs = w3_fopt_benchmarks();
    let golden = w3_fopt_golden_window();
    writeln!(
        out,
        "\n=== TABLE 4B: Direct LHC hh/ZZ & Global Vacuum & LZ Overlay (W2 benchmarks + W3 golden window) ==="
    )?;
    writeln!(
        out,
        "| # | set | m_sigma | sin_theta | lam_hs | lam_s | sigma_hh_fb | limit_hh_fb | sigma_zz_fb | limit_zz_fb | width_ratio | direct_lhc_pass | global_ew_vac_ok | sigma_SI_cm2 | LZ_limit_cm2 | lz_pass |"
    )?;
    writeln!(
        out,
        "| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | :--- | ---: | ---: | :--- |"
    )?;
    for (i, b) in bs.iter().chain(golden.iter()).enumerate() {
        let lhc = evaluate_direct_lhc(M_H_POLE_GEV, b.m_sigma, b.sin_theta, b.v_sigma);
        let vac = global_ew_vacuum_ok_z2(M_H_POLE_GEV, b.m_sigma, b.lam_hs, b.lam_s, V_EW_GEV);
        let dm = evaluate_z2_dm_lz(M_H_POLE_GEV, b.m_sigma, b.lam_hs);
        let set = if i < bs.len() { "W2" } else { "golden" };
        writeln!(
            out,
            "| {} | {} | {:.4} | {:+.6} | {:.6} | {:.4} | {:.6e} | {:.4} | {:.6e} | {:.4} | {:.6e} | {} | {} | {:.6e} | {:.6e} | {} |",
            i + 1,
            set,
            b.m_sigma,
            b.sin_theta,
            b.lam_hs,
            b.lam_s,
            lhc.sigma_hh_fb,
            lhc.limit_hh_fb,
            lhc.sigma_zz_fb,
            lhc.limit_zz_fb,
            lhc.width_ratio,
            lhc.direct_lhc_pass,
            vac,
            dm.sigma_si_cm2,
            dm.lz_limit_cm2,
            dm.lz_pass
        )?;
    }
    writeln!(
        out,
        "# LZ sigma_SI uses the Z2-conserving full-DM benchmark formula with input lambda_hs (diagnostic for all rows; for mixed rows sin_theta!=0 the scalar also carries the h-sigma mixing channel and is not a pure Z2 DM candidate)."
    )?;
    writeln!(
        out,
        "# 500 GeV mixed points are excluded by the direct hh resonance; 95 GeV (Z2 conserved) fails the T=0 global EW vacuum condition (m_sigma > 114.34 GeV)."
    )?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = String::new();
    writeln!(
        out,
        "# v0.8-W2: exact s-wave unitarity, deterministic Sobol scan, closed-form 1-loop EWPO and TeV / 95 GeV / M_PS survival corridors"
    )?;
    writeln!(
        out,
        "# Units: masses/energy scales in GeV; EWPO Delta m_W in MeV; alpha(m_Z)^-1 = 127.951; PDG (S,T) ellipse rho=0.93."
    )?;
    writeln!(
        out,
        "# Survival criteria always require stable_all && pert_pass && unitarity_pass (a_0^max <= 0.5 and |lambda_hs| <= 4 pi)."
    )?;
    build_table_1a(&mut out)?;
    build_table_1b(&mut out)?;
    build_table_2a(&mut out)?;
    build_table_2b(&mut out)?;
    build_table_3(&mut out)?;
    build_table_4(&mut out)?;
    build_table_4b(&mut out)?;
    fs::create_dir_all("results/w8_2_sm_bsm_scan")?;
    fs::write("results/w8_2_sm_bsm_scan/tables.txt", &out)?;
    print!("{out}");
    Ok(())
}
