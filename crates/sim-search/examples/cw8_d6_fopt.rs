//! v0.8-W3 Zone B：直接 LHC／全局真空／LZ 覆核、0D Daisy FOPT、1D O(3) bounce 與 3D D6 vs Z3 氣泡壁四張表。
//!
//! 執行：`cargo run --release -p sim-search --example cw8_d6_fopt`
//! 輸出：`results/w8_3_d6_fopt/tables.txt` 與 `results/vtu/w8_fopt_bubble_d6.vtu`
use sim_search::suites::cw8_d6_fopt::{bubble_wall_scan, export_d6_bubble_vtu};
use sim_search::suites::cw8_ewpo_sobol::{
    evaluate_direct_lhc, evaluate_z2_dm_lz, global_ew_vacuum_ok_z2,
};
use sim_search::suites::cw8_fopt_potential::{
    nucleation, optimal_bounce_at, zero_d_scan, NucleationResult,
};
use sim_search::suites::cw8_higgs_inputs::{invert_from_lam_s, M_H_POLE_GEV, V_EW_GEV};
use sim_search::suites::cw8_sm_bsm_scan::{
    evaluate_broken_point, evaluate_z2_point, w3_fopt_benchmarks, w3_fopt_golden_window,
};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

fn fmt_opt(v: f64, prec: usize) -> String {
    if v.is_finite() {
        format!("{v:.prec$}")
    } else {
        "n/a".to_string()
    }
}

fn build_table_1(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(
        out,
        "\n=== TABLE 1: Direct LHC hh/ZZ, T=0 global EW vacuum and LZ dark-matter overlay (W2 benchmarks + W3 golden window + 95/65 GeV witnesses) ==="
    )?;
    writeln!(
        out,
        "| # | set | m_sigma | sin_theta | v_sigma | lam_hs | lam_s | direct_lhc_pass | sigma_hh_fb | limit_hh_fb | sigma_zz_fb | limit_zz_fb | global_ew_vac_ok | sigma_SI_cm2 | LZ_limit_cm2 | lz_pass | w2_all_green |"
    )?;
    writeln!(
        out,
        "| ---: | :--- | ---: | ---: | ---: | ---: | ---: | :--- | ---: | ---: | ---: | ---: | :--- | ---: | ---: | :--- | :--- |"
    )?;
    struct Row1 {
        set: &'static str,
        m: f64,
        sin: f64,
        vs: f64,
        lhs: f64,
        ls: f64,
    }
    let mut rows: Vec<Row1> = Vec::new();
    for b in w3_fopt_benchmarks() {
        rows.push(Row1 {
            set: "W2",
            m: b.m_sigma,
            sin: b.sin_theta,
            vs: b.v_sigma,
            lhs: b.lam_hs,
            ls: b.lam_s,
        });
    }
    for b in w3_fopt_golden_window() {
        rows.push(Row1 {
            set: "golden",
            m: b.m_sigma,
            sin: b.sin_theta,
            vs: b.v_sigma,
            lhs: b.lam_hs,
            ls: b.lam_s,
        });
    }
    let inv95 = invert_from_lam_s(M_H_POLE_GEV, 95.0, 0.22, 0.18, V_EW_GEV);
    rows.push(Row1 {
        set: "95-broken",
        m: 95.0,
        sin: 0.22,
        vs: inv95.v_sigma_gev,
        lhs: inv95.lam_hs,
        ls: 0.18,
    });
    rows.push(Row1 {
        set: "95-Z2",
        m: 95.0,
        sin: 0.0,
        vs: 0.0,
        lhs: 0.296,
        ls: 0.05,
    });
    rows.push(Row1 {
        set: "65-Z2",
        m: 65.0,
        sin: 0.0,
        vs: 0.0,
        lhs: 0.296,
        ls: 0.05,
    });
    for (i, r) in rows.iter().enumerate() {
        let lhc = evaluate_direct_lhc(M_H_POLE_GEV, r.m, r.sin, r.vs);
        let vac = global_ew_vacuum_ok_z2(M_H_POLE_GEV, r.m, r.lhs, r.ls, V_EW_GEV);
        let dm = evaluate_z2_dm_lz(M_H_POLE_GEV, r.m, r.lhs);
        let green = if r.sin.abs() < 1.0e-12 {
            evaluate_z2_point(r.m, r.lhs, r.ls).all_green
        } else {
            evaluate_broken_point(r.m, r.sin, r.ls).all_green
        };
        writeln!(
            out,
            "| {} | {} | {:.4} | {:+.6} | {:.4} | {:.6} | {:.4} | {} | {:.4e} | {:.2} | {:.4e} | {:.2} | {} | {:.4e} | {:.4e} | {} | {} |",
            i + 1, r.set, r.m, r.sin, r.vs, r.lhs, r.ls, lhc.direct_lhc_pass, lhc.sigma_hh_fb,
            lhc.limit_hh_fb, lhc.sigma_zz_fb, lhc.limit_zz_fb, vac, dm.sigma_si_cm2,
            dm.lz_limit_cm2, dm.lz_pass, green
        )?;
    }
    writeln!(
        out,
        "# 500 GeV mixed points are excluded by the direct hh resonance; 750-1500 GeV mixed points pass direct LHC."
    )?;
    writeln!(
        out,
        "# 95 GeV Z2-conserving has w2_all_green=true in W2, but is excluded by the exact T=0 global EW vacuum condition (requires m_sigma > 114.34 GeV); 95 GeV broken is already excluded by W2 EWPO/IR."
    )?;
    writeln!(
        out,
        "# LZ sigma_SI uses the Z2-conserving full-DM reference formula with the listed lambda_hs; mixed rows are diagnostics only."
    )?;
    Ok(())
}

fn build_table_2(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let rows = zero_d_scan()?;
    writeln!(
        out,
        "\n=== TABLE 2: 0D high-T+Daisy phase transition scan vs full 1-loop Arnold-Espinosa Daisy ==="
    )?;
    writeln!(
        out,
        "| label | m_sigma | lam_s | lam_hs | T_c [GeV] | v_c [GeV] | v_c/T_c (HT+Daisy) | strong_fopt | v_c/T_c (1L-Daisy) | status |"
    )?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :--- | ---: | :--- |"
    )?;
    for r in &rows {
        let status = if r.strong_fopt {
            "STRONG_FOPT"
        } else {
            "NO_STRONG_FOPT"
        };
        writeln!(
            out,
            "| {} | {:.0} | {:.2} | {:.3} | {} | {} | {} | {} | {} | {} |",
            r.label,
            r.m_sigma,
            r.lam_s,
            r.lam_hs,
            fmt_opt(r.t_c, 3),
            fmt_opt(r.v_c, 3),
            fmt_opt(r.vc_over_tc, 4),
            r.strong_fopt,
            fmt_opt(r.vc_over_tc_daisy1l, 4),
            status
        )?;
    }
    writeln!(
        out,
        "# Broken-branch 750/1000 GeV have lambda_hs^2 < lambda_h lambda_s (no tree-level two-minimum degenerate T_c): NO_STRONG_FOPT."
    )?;
    writeln!(
        out,
        "# m_sigma=130 GeV is above the s-axis local-minimum existence window near T_h (no two-step degeneracy): NO_STRONG_FOPT. m_sigma=125 GeV has a weak two-step transition with v_c/T_c<1."
    )?;
    writeln!(
        out,
        "# m_sigma=116 GeV 1L-Daisy scan finds the 1-loop s-vacuum lower than the EW vacuum (no 1-loop EW transition root): reported as 0.0 (HT+Daisy gives v_c/T_c=3.53)."
    )?;
    Ok(())
}

fn build_table_3(
    out: &mut String,
    rows0d: &[sim_search::suites::cw8_fopt_potential::FoptPhaseRow],
) -> Result<(), Box<dyn std::error::Error>> {
    writeln!(
        out,
        "\n=== TABLE 3: 1D two-field O(3) radial bounce, Derrick virial, nucleation T_n and LISA diagnostics ==="
    )?;
    writeln!(
        out,
        "| m_sigma | T_n [GeV] | v_n/T_n | S3(T_n)/T_n | Derrick T_kin/(-3U_pot) | alpha_b | alpha_GW | beta/H_n | note |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    )?;
    for m in [116.0_f64, 118.0, 120.0, 122.0, 125.0, 130.0] {
        let nuc: Option<NucleationResult> = nucleation(m, 0.296, 0.05)?;
        match nuc {
            Some(n) => {
                writeln!(
                    out,
                    "| {:.0} | {:.4} | {:.4} | {:.4} | {:.5} | {:.4} | {:.6} | {:.2} | thermal nucleation root S3/T=140 |",
                    m, n.t_n, n.v_n_over_t_n, n.s3_over_t, n.derrick_ratio, n.alpha_b, n.alpha_gw, n.beta_over_h
                )?;
            }
            None => {
                let tc = rows0d
                    .iter()
                    .find(|r| (r.m_sigma - m).abs() < 1e-9)
                    .map(|r| r.t_c)
                    .unwrap_or(f64::NAN);
                if tc.is_finite() {
                    let t_ref = 0.7 * tc;
                    match optimal_bounce_at(m, 0.296, 0.05, t_ref) {
                        Ok(b) => writeln!(
                            out,
                            "| {:.0} | n/a | n/a | {:.4} (T_ref={:.2}) | {:.5} | {:.4} | n/a | n/a | no S3/T=140 root; bounce reference shown |",
                            m, b.s3_over_t, t_ref, b.derrick_ratio, b.alpha_b
                        )?,
                        Err(_) => writeln!(
                            out,
                            "| {:.0} | n/a | n/a | n/a | n/a | n/a | n/a | n/a | no S3/T=140 root |",
                            m
                        )?,
                    }
                } else {
                    writeln!(
                        out,
                        "| {:.0} | n/a | n/a | n/a | n/a | n/a | n/a | n/a | no two-step degenerate T_c / no bounce |",
                        m
                    )?;
                }
            }
        }
    }
    writeln!(
        out,
        "# m_sigma=125 GeV is the only golden-window point whose bounce action crosses S3(T_n)/T_n=140.0 on the high-T branch; the other strong points have S3/T_min > 140 (strong supercooling)."
    )?;
    writeln!(
        out,
        "# alpha_GW uses g_*=107.75 and alpha_GW = (DeltaV - T dDeltaV/dT)/(pi^2 g_* T^4/30); beta/H_n = T_n d(S3/T)/dT evaluated at T_n."
    )?;
    Ok(())
}

fn build_table_4(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let vtu_path = "results/vtu/w8_fopt_bubble_d6.vtu";
    export_d6_bubble_vtu(Path::new(vtu_path))?;
    let rows = bubble_wall_scan()?;
    writeln!(
        out,
        "\n=== TABLE 4: 3D volume-constrained DEC critical bubble wall audit (m_sigma=122 GeV, T_ref=40 GeV, R_lat=3.2) ==="
    )?;
    writeln!(
        out,
        "| mesh | V | S3_DEC/T_n | rel_to_1d | tangential grad_res | mu_Q | Q_init | R_eff | cv_5fold | cv_3fold | cv_2fold | cv_all | mean_5fold | mean_3fold | mean_2fold | vtu |"
    )?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    )?;
    for r in &rows {
        writeln!(
            out,
            "| {} | {} | {:.4} | {:+.4} | {:.3e} | {:.4e} | {:.6e} | {:.4} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.4} | {:.4} | {:.4} | {} |",
            r.mesh,
            r.v,
            r.s3_dec_over_tn,
            r.rel_to_1d,
            r.grad_res,
            r.mu_q,
            r.q_init,
            r.r_eff,
            r.cv_5fold,
            r.cv_3fold,
            r.cv_2fold,
            r.cv_all,
            r.mean_5fold,
            r.mean_3fold,
            r.mean_2fold,
            if r.mesh == "D6" { vtu_path } else { "n/a" }
        )?;
    }
    writeln!(
        out,
        "# Reference point m_sigma=122 GeV has no S3/T=140 thermal nucleation root (S3/T_min~720); T_ref=40 GeV is chosen for lattice wall resolution delta_lat~2.0 at R_lat=3.2."
    )?;
    writeln!(
        out,
        "# rel_to_1d compares 3D DEC action to the path-restricted 1D bounce S3_1D/T=1088.9; the free two-field 1D O(3) continuum bounce (fixed-Q relaxation, mu_Q=0; Q*=0.608057 Q0) gives S3/T=770.33 (n=400; n=800: 770.65), see results/w8_3_d6_fopt/diagnostics.txt."
    )?;
    writeln!(
        out,
        "# Volume constraint is active: mu_Q<0 for all three meshes; Q_init differs only 2.3% between D6 and Z3, so the 47.7% D6-vs-Z3 spread comes from constraint bias plus coarse-mesh discretization, not from Q_init."
    )?;
    writeln!(
        out,
        "# cv_5fold on D6 (c_perp=0) is a single-orbit I_h symmetry self-check (2.528e-16); true cross-orbit CV over 62 directions gives D6 cv_all=7.760e-2 vs Z3 cv_all=7.935e-2 (comparable); D6_shift (c_perp=[0.17,-0.23,0.31]) gives cv_all=1.292e-1."
    )?;
    writeln!(
        out,
        "# h_field and s_field in the .vtu are dimensionless h/T and s/T; wall_energy_density is the local DEC gradient energy density."
    )?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = String::new();
    writeln!(
        out,
        "# v0.8-W3: direct LHC hh/ZZ + T=0 global EW vacuum + LZ overlay; 0D HT+Daisy vs 1L-Daisy; 1D O(3) bounce; 3D D6 vs Z3 DEC bubble walls"
    )?;
    writeln!(
        out,
        "# Units: masses/energies in GeV; cross sections in fb; sigma_SI in cm^2; S3/T and v/T dimensionless. No baryon asymmetry eta_B is claimed (wall velocity/transport left to v0.9+)."
    )?;
    build_table_1(&mut out)?;
    let rows0d = zero_d_scan()?;
    build_table_2(&mut out)?;
    build_table_3(&mut out, &rows0d)?;
    build_table_4(&mut out)?;
    fs::create_dir_all("results/w8_3_d6_fopt")?;
    fs::write("results/w8_3_d6_fopt/tables.txt", &out)?;
    print!("{out}");
    Ok(())
}
