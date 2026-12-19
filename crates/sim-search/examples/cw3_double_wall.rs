use sim_search::suites::cw3_double_wall::{
    ab_ring, cavity_scan, fixed_point, theta_diff, wall_scan,
};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = ComputeBackend::select();
    let mut out = String::new();
    let cav = cavity_scan(&backend)?;
    writeln!(out, "=== TABLE 1A: B-5 cavity ===")?;
    writeln!(out, "| grid | Lz | n | E0 | E1 | L_eff | Z_cav(2) | full |")?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    )?;
    for r in &cav {
        writeln!(
            out,
            "| {} | {:.2} | {} | {:.6e} | {:.6e} | {:.6e} | {:.6e} | {} |",
            r.grid, r.lz, r.n, r.e0, r.e1, r.l_eff, r.z_cav, r.full
        )?;
    }
    let wall = wall_scan(&backend)?;
    writeln!(out, "\n=== TABLE 1B(i): single tunneling ===")?;
    writeln!(
        out,
        "| gamma | E0_sym | E0_anti | split | pert_pred | rel_err | Z_dw(1.5) |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for r in &wall {
        writeln!(
            out,
            "| {:.1e} | {:.9e} | {:.9e} | {:.6e} | {:.6e} | {:.3e} | {:.6e} |",
            r.gamma, r.e_sym, r.e_anti, r.split, r.pert, r.rel, r.z
        )?;
    }
    writeln!(out, "theta max diff = {:.3e}", theta_diff(&backend)?)?;
    writeln!(out, "\n=== TABLE 1B(ii): AB ring gamma=.20 ===")?;
    writeln!(out, "| phi | E0_sym | E0_anti | split | Z_dw | delta_Z |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for (phi, e0, e1, split, z, dz) in ab_ring(&backend, 0.20)? {
        writeln!(
            out,
            "| {:.6} | {:.6e} | {:.6e} | {:.6e} | {:.6e} | {:.3e} |",
            phi, e0, e1, split, z, dz
        )?;
    }
    writeln!(out, "\n=== TABLE 1C: fixed point ===")?;
    writeln!(
        out,
        "| rho | b | alpha_inv* | Lambda* | x* | M_KK* | R_wall* | nmax | N_KK | residual |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for rho in [1.0_f64, 2.0, 4.0, 6.356] {
        for b in [-7.333_f64, 0.0, 1.0, 4.0] {
            let r = fixed_point(rho, b);
            writeln!(out,"| {:.3} | {:.3} | {:.6} | {:.6e} | {:.6e} | {:.6e} | {:.6} | {} | {:.0} | {:.3e} |",r.rho,r.b,r.alpha_inv,r.lambda,r.x,r.mkk,r.r_wall,r.nmax,r.nkk,r.residual)?;
        }
    }
    fs::create_dir_all("results/w3a_double_wall")?;
    fs::write("results/w3a_double_wall/tables.txt", out)?;
    Ok(())
}
