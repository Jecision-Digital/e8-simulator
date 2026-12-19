//! v0.9.2：4D 洛倫茲雙線量子重力（QG-4A 正則 WDW 耦合和弦 × QG-4B Picard–Lefschetz 複數頂針）。
//!
//! 執行：`cargo run --release -p sim-search --example cw10_lorentzian_4d_qg`
//! 輸出：`results/w10_1_lorentzian_4d_qg/tables.txt`（Table 1–4）。
use sim_search::suites::cw10_lefschetz_thimble::{table3_rows, table4_rows};
use sim_search::suites::cw10_lorentzian_wdw_chord::{table1_rows, table2_rows};
use std::fmt::Write as _;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = "results/w10_1_lorentzian_4d_qg";
    fs::create_dir_all(dir)?;
    let mut out = String::new();
    let _ = writeln!(out, "# v0.9.2: 4D Lorentzian double-route quantum gravity (QG-4A WDW chord x QG-4B Picard-Lefschetz thimble)");
    let _ = writeln!(out, "# Symmetry-reduced Midi-Superspace (4D Bianchi IX / Ih); no unrestricted 4D Lorentzian path-integral claim.");
    let _ = writeln!(out);

    let t1 = table1_rows()?;
    let _ = writeln!(out, "=== TABLE 1: QG-4A 2D Mixmaster chord spectrum convergence (M=1,2,4,8) + symplectic DeWitt current ===");
    let _ = writeln!(out, "| kind | label | M | N_alpha | E0 | E1 | E2 | E2-E1 | lambda_min(Hbeta) | probe_lmin | full_lmin | probe_rel | spectrum_res | Q_DW_mean | Q_DW_drift |");
    let _ = writeln!(out, "| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for r in &t1 {
        let _ = writeln!(out, "| {} | {} | {} | {} | {:.9e} | {:.9e} | {:.9e} | {:.6e} | {:.9e} | {:.9e} | {:.9e} | {:.3e} | {:.3e} | {:.9e} | {:.3e} |", r.kind, r.label, r.m_chords, r.n_alpha, r.e0, r.e1, r.e2, r.degeneracy_split, r.lambda_min_hbeta, r.lambda_min_probe, r.lambda_min_probe_full, r.probe_rel_change, r.spectrum_residual, r.dewitt_q_mean, r.dewitt_q_drift);
    }
    let _ = writeln!(out);

    let t2 = table2_rows()?;
    let _ = writeln!(out, "=== TABLE 2: QG-4A Page-Wootters D2-clock 4D quantum bounce + hybrid Q3 + five-scale pluck ===");
    let _ = writeln!(out, "| kind | label | kappa_Q3 | Lambda_eff | E_GeV | (E/M_Pl)^4 | rel_shift | N_alpha | M | a_bounce | min_alpha | alpha_0 | P_alpha_0 | pos_frac | m0_frac | Hbeta_0 | Hbeta_post_max | Hbeta_post_mean | norm_drift | time_rev_err | pos_modes | theta_min+ | dln_a/dln_Lambda | DeltaPhi_chord | chi_max | phi_chord |");
    let _ = writeln!(out, "| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for r in &t2 {
        let _ = writeln!(out, "| {} | {} | {:.3} | {:.9e} | {:.6e} | {:.6e} | {:.6e} | {} | {} | {:.9e} | {:.9e} | {:.9e} | {:.9e} | {:.6e} | {:.6e} | {:.9e} | {:.9e} | {:.9e} | {:.3e} | {:.3e} | {} | {:.9e} | {:.6e} | {:.6e} | {:.6e} | {:.6e} |", r.kind, r.label, r.kappa_q3, r.lambda_eff, r.energy_gev, r.energy_over_mpl4, r.lambda_rel_shift, r.n_alpha, r.m_chords, r.a_bounce, r.min_alpha, r.alpha_initial, r.p_alpha_initial, r.positive_fraction, r.m0_initial_fraction, r.hbeta_initial, r.hbeta_post_bounce_max, r.hbeta_post_bounce_mean, r.norm_drift, r.time_reversal_error, r.positive_modes, r.theta_min_positive, r.dln_abounce_dln_lambda, r.delta_phi_chord, r.chi_max, r.phi_chord);
    }
    let _ = writeln!(out);

    let t3 = table3_rows()?;
    let _ = writeln!(out, "=== TABLE 3: QG-4B Lorentzian Picard-Lefschetz thimble G_L and exact 4D WDW cross-check ===");
    let _ = writeln!(out, "| q0 | q1 | Re G_L | Im G_L | abs G_L | phase_residual | res_WDW | monotone_decay | saddles | region |");
    let _ = writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | ---: | :--- |"
    );
    for r in &t3 {
        let _ = writeln!(
            out,
            "| {:.4} | {:.4} | {:.9e} | {:.9e} | {:.9e} | {:.3e} | {:.3e} | {} | {} | {} |",
            r.q0,
            r.q1,
            r.gl_re,
            r.gl_im,
            r.gl_abs,
            r.phase_residual,
            r.res_wdw,
            r.monotone_decay,
            r.saddle_count,
            r.region
        );
    }
    let _ = writeln!(out);

    let t4 = table4_rows()?;
    let _ = writeln!(out, "=== TABLE 4: QG-4B FLT (2017) perturbative damping w_damp(q0, ell) across the D6 Planck-core vs neck ===");
    let _ = writeln!(
        out,
        "| q0 | q1 | ell | Re N_s | Im N_s | Re S_beta | Im S_beta | w_damp | tunneling |"
    );
    let _ = writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    );
    for r in &t4 {
        let _ = writeln!(
            out,
            "| {:.4} | {:.4} | {} | {:.9e} | {:.9e} | {:.9e} | {:.9e} | {:.6e} | {} |",
            r.q0, r.q1, r.ell, r.ns_re, r.ns_im, r.s_beta_re, r.s_beta_im, r.w_damp, r.tunneling
        );
    }
    let path = format!("{dir}/tables.txt");
    fs::write(&path, &out)?;
    println!("wrote {path} ({} bytes)", out.len());
    Ok(())
}
