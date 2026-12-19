use sim_search::suites::cw3_collapse_phase::{box_scan, collapse_line, rescue_boundary};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let b = ComputeBackend::select();
    let mut out = String::new();
    let boxs = box_scan(&b)?;
    writeln!(out, "=== TABLE 3A: big-box virial ===")?;
    writeln!(out,"| lambda | R_int | V | t_geom | t_solve | iters | Etot | r_rms | R/r_rms | virial | 1-virial |")?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &boxs {
        writeln!(out,"| {:.2} | {:.0} | {} | {:.3e} | {:.3e} | {} | {:.6e} | {:.6} | {:.6} | {:.6} | {:.3e} |",r.lambda,r.r_int,r.v,r.t_geom,r.t_solve,r.iters,r.etot,r.r_rms,r.ratio,r.virial,r.one_minus)?;
    }
    let gs = collapse_line(&b)?;
    writeln!(out, "\n=== TABLE 3B: relativistic collapse line ===")?;
    writeln!(out,"| g | alpha_lo | alpha_hi | alpha_c | r_rms_lo | max_psi_lo | r_rms_hi | max_psi_hi | g*alpha_c |")?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &gs {
        writeln!(
            out,
            "| {:.0} | {:.4} | {:.4} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.g, r.alpha_lo, r.alpha_hi, r.alpha_c, r.r_lo, r.psi_lo, r.r_hi, r.psi_hi, r.galpha
        )?;
    }
    let ars = rescue_boundary(&b)?;
    writeln!(out, "\n=== TABLE 3C: Higgs rescue boundary ===")?;
    writeln!(out,"| alpha_pn | lam_lo | lam_hi | lam_c | max_psi_col | psi6_col | r_rms_res | max_psi_res | lam_c/psi6 |")?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &ars {
        writeln!(
            out,
            "| {:.2} | {:.3} | {:.3} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.alpha,
            r.lam_lo,
            r.lam_hi,
            r.lam_c,
            r.psi_col,
            r.psi6_col,
            r.r_res,
            r.psi_res,
            r.lam_over_psi6
        )?;
    }
    fs::create_dir_all("results/w3b_collapse_phase")?;
    fs::write("results/w3b_collapse_phase/tables.txt", out)?;
    Ok(())
}
