use sim_search::suites::cw3_self_consistent_qg::{gaussian_scan, self_scan};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let b = ComputeBackend::select();
    let mut out = String::new();
    let s = self_scan(&b)?;
    writeln!(out, "=== TABLE 2A: B-3 self-consistent ===")?;
    writeln!(
        out,
        "| eta | phase | min_mu | max_psi_c | r_rms | h_core | E_tot | iters | residual |"
    )?;
    writeln!(
        out,
        "| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &s {
        writeln!(
            out,
            "| {:.2} | {} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6e} | {} | {:.3e} |",
            r.eta, r.phase, r.min_mu, r.max_psi_c, r.r_rms, r.h_core, r.e_tot, r.iters, r.residual
        )?;
    }
    let g = gaussian_scan(&b)?;
    writeln!(out, "\n=== TABLE 2B: Gaussian modular first law ===")?;
    writeln!(out, "| pert | R_A | n_A | S0 | dS_num | dK_mod | rel_err |")?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for r in &g {
        writeln!(
            out,
            "| {} | {:.2} | {} | {:.6e} | {:.6e} | {:.6e} | {:.3e} |",
            r.pert, r.r_a, r.n_a, r.s0, r.ds, r.dk, r.rel
        )?;
    }
    writeln!(out,"\nA note: eta_c in (.15,.20); psi_c*=5/4 Lichnerowicz maximum explains the h_core rebound in the collapsed phase.")?;
    fs::create_dir_all("results/w3a_self_consistent_qg")?;
    fs::write("results/w3a_self_consistent_qg/tables.txt", out)?;
    Ok(())
}
