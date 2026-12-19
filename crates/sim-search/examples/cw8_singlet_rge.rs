//! v0.8-W1：兩圈 `SM + 實純量單態 sigma + 右手中微子 N_R` RGE 與 2026-12 LHC IR 裁判四張實測表。
//!
//! 執行：`cargo run --release -p sim-search --example cw8_singlet_rge`
//! 輸出：`results/w8_1_singlet_rge/tables.txt`

use sim_search::suites::cw8_higgs_inputs::*;
use sim_search::suites::cw8_singlet_rge::*;
use std::fmt::Write as _;
use std::fs;

const TABLE3_LAM_S: f64 = 0.18;
const TABLE4_LAM_HS: f64 = 0.20;
const TABLE4_LAM_S: f64 = 0.18;

fn uv_hit(lam_h: f64) -> bool {
    lam_h.is_finite() && (UV_LAMBDA_H_MIN..=UV_LAMBDA_H_MAX).contains(&lam_h)
}

fn fmt_mu_inst(mu: Option<f64>) -> String {
    match mu {
        Some(v) => format!("{v:.6e}"),
        None => "none".to_string(),
    }
}

fn build_table1(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let rows = [
        (M_T_POLE_GEV, ALPHA_S_MZ),
        (M_T_POLE_GEV - M_T_POLE_ERR, ALPHA_S_MZ),
        (M_T_POLE_GEV + M_T_POLE_ERR, ALPHA_S_MZ),
        (M_T_POLE_GEV, ALPHA_S_MZ + ALPHA_S_MZ_ERR),
        (M_T_POLE_GEV, ALPHA_S_MZ - ALPHA_S_MZ_ERR),
        (BUTTAZZO_M_T_REF_GEV, BUTTAZZO_ALPHA_S_REF),
    ];
    writeln!(
        out,
        "=== TABLE 1: pure SM two-loop benchmark + m_t / alpha_s error band + gauge non-unification ==="
    )?;
    writeln!(
        out,
        "| m_t | alpha_s | lam_mt | yt_mt | mu_inst_GeV | lam_min | lam_Island1 | lam_Island2 | a1_inv_GUT | a2_inv_GUT | a3_inv_GUT | gap_to_UV_min |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for &(m_t, alpha_s) in &rows {
        let init = initial_couplings_sm(M_H_POLE_GEV, m_t, M_W_POLE_GEV, alpha_s);
        let run = run_pure_sm(M_H_POLE_GEV, m_t, M_W_POLE_GEV, alpha_s, DEFAULT_DT);
        let gap = run.lam_h_island1.min(run.lam_h_island2) - UV_LAMBDA_H_MIN;
        writeln!(
            out,
            "| {:.2} | {:.4} | {:.6} | {:.6} | {} | {:.6} | {:.6} | {:.6} | {:.4} | {:.4} | {:.4} | {:+.6} |",
            m_t,
            alpha_s,
            init.lam_h,
            init.yt,
            fmt_mu_inst(run.mu_inst_gev),
            run.lam_h_min,
            run.lam_h_island1,
            run.lam_h_island2,
            run.alpha_inv_gut[0],
            run.alpha_inv_gut[1],
            run.alpha_inv_gut[2],
            gap
        )?;
    }
    Ok(())
}

fn build_table2(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(
        out,
        "\n=== TABLE 2a: Convention-I O(5) two-loop exact reduction residuals (gauge/Yukawa off) ==="
    )?;
    writeln!(
        out,
        "| lambda | b1_lam_h_res | b1_lam_hs_res | b1_lam_s_res | b2_lam_h_res | b2_lam_hs_res | b2_lam_s_res | b2_SM_lam_h_res | b2_singlet_lam_s_res | gamma_H2_res |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for &lam in &[0.1_f64, 0.2, 0.5] {
        let c = Couplings {
            lam_h: lam,
            lam_hs: lam,
            lam_s: lam,
            ..Default::default()
        };
        let b1 = beta_sm_one_loop(&c).add_scaled(&delta_beta_singlet_one_loop(&c), 1.0);
        let b2 = beta_sm_two_loop(&c).add_scaled(&delta_beta_singlet_two_loop(&c), 1.0);
        let target1 = 26.0 * lam * lam;
        let target2 = -348.0 * lam * lam * lam;
        let c_sm = Couplings {
            lam_h: lam,
            ..Default::default()
        };
        let c_sing = Couplings {
            lam_s: lam,
            ..Default::default()
        };
        let sm_b2 = beta_sm_two_loop(&c_sm).lam_h - (-312.0 * lam.powi(3));
        let sing_b2 = delta_beta_singlet_two_loop(&c_sing).lam_s - (-204.0 * lam.powi(3));
        let gamma_res = gamma_h_two_loop_singlet(lam) - lam * lam;
        writeln!(
            out,
            "| {:.1} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} |",
            lam,
            b1.lam_h - target1,
            b1.lam_hs - target1,
            b1.lam_s - target1,
            b2.lam_h - target2,
            b2.lam_hs - target2,
            b2.lam_s - target2,
            sm_b2,
            sing_b2,
            gamma_res
        )?;
    }

    writeln!(
        out,
        "\n=== TABLE 2b: RK4 step-size O(h^4) convergence (Buttazzo reference m_t=173.34, alpha_s=0.1184) ==="
    )?;
    writeln!(
        out,
        "| dt | log10_mu_inst_GeV | lam_h_Island1 | lam_h_Island2 | d_log10_mu_inst_vs_0.005 | d_lam_h_Island1_vs_0.005 | d_lam_h_Island2_vs_0.005 |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    let dts = [0.04_f64, 0.02, 0.01, 0.005];
    let runs: Vec<RgeRun> = dts
        .iter()
        .map(|&dt| {
            run_pure_sm(
                M_H_POLE_GEV,
                BUTTAZZO_M_T_REF_GEV,
                M_W_POLE_GEV,
                BUTTAZZO_ALPHA_S_REF,
                dt,
            )
        })
        .collect();
    let reference = runs[3];
    let ref_log = reference.mu_inst_gev.unwrap_or(f64::NAN).log10();
    for (i, &dt) in dts.iter().enumerate() {
        let r = runs[i];
        let log_inst = r.mu_inst_gev.unwrap_or(f64::NAN).log10();
        writeln!(
            out,
            "| {:.3} | {:.12} | {:.12} | {:.12} | {:+.3e} | {:+.3e} | {:+.3e} |",
            dt,
            log_inst,
            r.lam_h_island1,
            r.lam_h_island2,
            log_inst - ref_log,
            r.lam_h_island1 - reference.lam_h_island1,
            r.lam_h_island2 - reference.lam_h_island2
        )?;
    }
    Ok(())
}

fn emit_table3_row(
    out: &mut String,
    inv: &ConventionI,
    oracle: &IrOracleResult,
    run: &RgeRun,
    lam_hs_display: f64,
) -> Result<(), Box<dyn std::error::Error>> {
    for island in 1..=2 {
        let (lam_h_uv, lam_s_uv) = if island == 1 {
            (run.lam_h_island1, run.lam_s_island1)
        } else {
            (run.lam_h_island2, run.lam_s_island2)
        };
        writeln!(
            out,
            "| Island{} | {:.1} | {:+.3} | {:+.6} | {:+.6} | {:.4} | {:.5} | {:.4} | {} | {} | {} | {:.6} | {:.6} | {} |",
            island,
            inv.m_sigma_gev,
            inv.sin_theta,
            inv.dlam_tree,
            lam_hs_display,
            inv.v_sigma_gev,
            inv.kappa_lam,
            oracle.chi2_ir,
            oracle.ir_pass,
            run.stable_all,
            run.pert_pass,
            lam_h_uv,
            lam_s_uv,
            uv_hit(lam_h_uv)
        )?;
    }
    Ok(())
}

fn build_table3(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(
        out,
        "\n=== TABLE 3: hunt region A (TeV singlet +/- sin_theta, 95 GeV negative-shift rows, Z2 dark-matter rows; lambda_s(m_sigma)=0.18) ==="
    )?;
    writeln!(
        out,
        "| island | m_sigma | sin_theta | dlam_tree | lam_hs | v_sigma | kappa_lam | chi2_ir | ir_pass | stable_all | pert_pass | lam_h_UV | lam_s_UV | uv_hit |"
    )?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | :--- | :--- | ---: | ---: | :--- |"
    )?;
    let init = initial_couplings_sm(M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, ALPHA_S_MZ);
    let heavy_masses = [250.0_f64, 500.0, 1000.0, 2000.0];
    let heavy_sins = [0.12_f64, -0.12, 0.20, -0.20];
    for &ms in &heavy_masses {
        for &s in &heavy_sins {
            let inv = invert_from_lam_s(M_H_POLE_GEV, ms, s, TABLE3_LAM_S, V_EW_GEV);
            let oracle = evaluate_ir_oracle(M_H_POLE_GEV, ms, s, inv.v_sigma_gev, inv.lam_hs);
            let cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
                ms,
                SingletMatch {
                    dlam_tree: inv.dlam_tree,
                    lam_hs: inv.lam_hs,
                    lam_s: TABLE3_LAM_S,
                },
            );
            let run = run_rge(init, M_T_POLE_GEV, cfg);
            emit_table3_row(out, &inv, &oracle, &run, inv.lam_hs)?;
        }
    }
    let light_sins = [0.0_f64, 0.15, -0.15];
    for &s in &light_sins {
        let ms = 95.0;
        let inv = invert_from_lam_s(M_H_POLE_GEV, ms, s, TABLE3_LAM_S, V_EW_GEV);
        let oracle = evaluate_ir_oracle(M_H_POLE_GEV, ms, s, inv.v_sigma_gev, inv.lam_hs);
        let cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
            ms,
            SingletMatch {
                dlam_tree: inv.dlam_tree,
                lam_hs: inv.lam_hs,
                lam_s: TABLE3_LAM_S,
            },
        );
        let run = run_rge(init, M_T_POLE_GEV, cfg);
        emit_table3_row(out, &inv, &oracle, &run, inv.lam_hs)?;
    }
    let dm_lam_hs = [0.20_f64, 0.35, 0.50];
    for &lam_hs in &dm_lam_hs {
        let ms = 500.0;
        let inv_v = invert_from_lam_s(M_H_POLE_GEV, ms, 0.0, TABLE3_LAM_S, V_EW_GEV);
        let oracle = evaluate_ir_oracle(M_H_POLE_GEV, ms, 0.0, inv_v.v_sigma_gev, lam_hs);
        let mut dm_init = init;
        dm_init.lam_hs = lam_hs;
        dm_init.lam_s = TABLE3_LAM_S;
        let run = run_rge(dm_init, M_T_POLE_GEV, RgeConfig::eft(DEFAULT_DT));
        emit_table3_row(out, &inv_v, &oracle, &run, lam_hs)?;
    }
    Ok(())
}

fn emit_table4_row(
    out: &mut String,
    scheme: &str,
    inv: &ConventionI,
    ynu: f64,
    run: &RgeRun,
) -> Result<(), Box<dyn std::error::Error>> {
    for island in 1..=2 {
        let (lam_h_uv, lam_s_uv) = if island == 1 {
            (run.lam_h_island1, run.lam_s_island1)
        } else {
            (run.lam_h_island2, run.lam_s_island2)
        };
        writeln!(
            out,
            "| {} | Island{} | {:.3e} | {:.1} | {:+.6} | {} | {} | {:.6} | {:.6} | {} |",
            scheme,
            island,
            inv.m_sigma_gev,
            ynu,
            inv.dlam_tree,
            run.stable_all,
            run.pert_pass,
            lam_h_uv,
            lam_s_uv,
            uv_hit(lam_h_uv)
        )?;
    }
    Ok(())
}

fn build_table4(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(
        out,
        "\n=== TABLE 4: hunt region B heavy singlet (M_sigma, y_nu; benchmark lambda_hs(M_sigma)=0.20, lambda_s(M_sigma)=0.18, exact small-mixing inversion; M_R=M_sigma) + PS-3 bridge ==="
    )?;
    writeln!(
        out,
        "| scheme | island | M_sigma | y_nu | dlam_tree | stable_all | pert_pass | lam_h_UV | lam_s_UV | uv_hit |"
    )?;
    writeln!(
        out,
        "| :--- | :--- | ---: | ---: | ---: | :--- | :--- | ---: | ---: | :--- |"
    )?;
    let init = initial_couplings_sm(M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, ALPHA_S_MZ);
    let masses = [1.0e9_f64, 1.0e10, PS3_M_PS_GEV, 1.0e12];
    let ynus = [0.0_f64, 0.3, 0.5, 0.7];
    for &ms in &masses {
        let Some(inv) =
            invert_from_lam_s_lam_hs(M_H_POLE_GEV, ms, TABLE4_LAM_S, TABLE4_LAM_HS, V_EW_GEV)
        else {
            continue;
        };
        for &ynu in &ynus {
            let mut cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
                ms,
                SingletMatch {
                    dlam_tree: inv.dlam_tree,
                    lam_hs: TABLE4_LAM_HS,
                    lam_s: TABLE4_LAM_S,
                },
            );
            if ynu > 0.0 {
                cfg = cfg.with_seesaw_threshold(ms, ynu);
            }
            let run = run_rge(init, M_T_POLE_GEV, cfg);
            emit_table4_row(out, "EFT", &inv, ynu, &run)?;
        }
    }
    let Some(inv_ps) = invert_from_lam_s_lam_hs(
        M_H_POLE_GEV,
        PS3_M_PS_GEV,
        TABLE4_LAM_S,
        TABLE4_LAM_HS,
        V_EW_GEV,
    ) else {
        return Ok(());
    };
    let mut ps3_alpha_note: Option<[f64; 3]> = None;
    for &ynu in &ynus {
        let mut cfg = RgeConfig::ps3_bridge(DEFAULT_DT).with_singlet_threshold(
            PS3_M_PS_GEV,
            SingletMatch {
                dlam_tree: inv_ps.dlam_tree,
                lam_hs: TABLE4_LAM_HS,
                lam_s: TABLE4_LAM_S,
            },
        );
        if ynu > 0.0 {
            cfg = cfg.with_seesaw_threshold(PS3_M_PS_GEV, ynu);
        }
        let run = run_rge(init, M_T_POLE_GEV, cfg);
        emit_table4_row(out, "PS3_bridge", &inv_ps, ynu, &run)?;
        if ps3_alpha_note.is_none() {
            ps3_alpha_note = Some(run.alpha_inv_gut);
        }
    }
    if let Some(a) = ps3_alpha_note {
        writeln!(
            out,
            "\n# PS3_bridge note: alpha_inv_GUT = ({:.4}, {:.4}, {:.4}) (same across y_nu; sim-oracle PS-3 two-loop gauge running from M_PS=1.11e11 GeV).",
            a[0], a[1], a[2]
        )?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = String::new();
    writeln!(
        out,
        "# v0.8-W1: SM + real scalar singlet sigma + right-handed neutrino N_R two-loop RGE and 2026-12 LHC IR oracle"
    )?;
    writeln!(
        out,
        "# Units: masses/energy scales in GeV; lambda_hs = lambda_(h sigma); Convention I potential V4 = lam_h |H|^4 + lam_hs |H|^2 sigma^2 + (1/4) lam_s sigma^4."
    )?;
    writeln!(
        out,
        "# Start scale mu0 = m_t^pole with Buttazzo et al. arXiv:1307.3536 Eq. (20)-(25) MS-bar matching; RK4 default dt=0.01."
    )?;
    build_table1(&mut out)?;
    build_table2(&mut out)?;
    build_table3(&mut out)?;
    build_table4(&mut out)?;

    fs::create_dir_all("results/w8_1_singlet_rge")?;
    fs::write("results/w8_1_singlet_rge/tables.txt", &out)?;
    print!("{out}");
    Ok(())
}
