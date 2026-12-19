use sim_search::suites::cw4_quantum_bounce::{
    calibrate_a_p, gaussian_calibration, table2a, table2b, table2c, wave2c,
};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let b = ComputeBackend::select();
    let mut out = String::new();
    let ap = calibrate_a_p()?;
    writeln!(out, "# a_p={:.9}", ap)?;
    let (z, l) = table2a(&b)?;
    writeln!(out, "=== TABLE 2A: ADM zero-point ===")?;
    writeln!(out, "| psi | ratio | E_zp |")?;
    writeln!(out, "| ---: | ---: | ---: |")?;
    for r in &z {
        writeln!(out, "| {:.2} | {:.9} | {:.6} |", r.psi, r.ratio, r.e_zp)?;
    }
    writeln!(out, "| q | E_zp | R_phys | E_IR |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: |")?;
    for r in &l {
        writeln!(
            out,
            "| {:.2} | {:.6} | {:.6} | {:.6} |",
            r.q, r.e_zp, r.r_phys, r.e_ir
        )?;
    }
    let cal = gaussian_calibration(ap)?;
    writeln!(out, "\n=== TABLE 2B(i): Gaussian T/W calibration ===")?;
    writeln!(out, "| R | T/W_dec | T/W_analytic |")?;
    writeln!(out, "| ---: | ---: | ---: |")?;
    for r in &cal {
        writeln!(out, "| {:.2} | {:.6} | {:.6} |", r.r, r.tw_dec, r.tw_ana)?;
    }
    let bb = table2b()?;
    writeln!(out, "\n=== TABLE 2B: Gaussian barrier ===")?;
    writeln!(
        out,
        "| gamma | alpha_c | alpha_analytic | R_star | barrier_90 |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: |")?;
    for r in &bb {
        writeln!(
            out,
            "| {:.3} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.gamma, r.alpha_c, r.alpha_analytic, r.r_star, r.barrier_90
        )?;
    }
    let cc = table2c()?;
    writeln!(out, "\n=== TABLE 2C: static spectrum ===")?;
    writeln!(out, "| hbar | E0 | R_mean | R_std | P_core | psi(R1)^2 |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for r in &cc {
        writeln!(
            out,
            "| {:.2} | {:.6e} | {:.6} | {:.6} | {:.3e} | {:.6} |",
            r.hbar, r.e0, r.r_mean, r.r_std, r.p_core, r.psi_r1_sq
        )?;
    }
    let ww = wave2c()?;
    writeln!(out, "\n=== TABLE 2C(ii): wavepacket ===")?;
    writeln!(out, "| t | R_mean | R_std | P_core |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: |")?;
    let bi = ((ww.t_bounce / 0.05).round() as usize).min(ww.t.len().saturating_sub(1));
    for i in [0usize, 20, 40, bi, 100, 130, 160] {
        if i < ww.t.len() {
            writeln!(
                out,
                "| {:.3} | {:.6} | {:.6} | {:.3e} |",
                ww.t[i], ww.r_mean[i], ww.r_std[i], ww.p_core[i]
            )?;
        }
    }
    writeln!(out, "\nR_bounce={:.6} t_bounce={:.3} R_rebound={:.6} norm={:.3e} energy={:.3e} reversal={:.3e} t_sing={:.6}", ww.r_bounce, ww.t_bounce, ww.r_rebound, ww.norm_drift, ww.energy_drift, ww.reversal_err, ww.t_sing)?;
    fs::create_dir_all("results/w4b_quantum_bounce")?;
    fs::write("results/w4b_quantum_bounce/tables.txt", out)?;
    Ok(())
}
