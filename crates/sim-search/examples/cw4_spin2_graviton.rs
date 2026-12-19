use sim_core::io::MeshView;
use sim_search::suites::cw4_spin2_graviton::{table1a, table1b, table1c, table1d, theta_tt};
use sim_search::vtu::write_mesh_vtu;
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let b = ComputeBackend::select();
    let mut out = String::new();
    let a = table1a(&b)?;
    writeln!(out, "=== TABLE 1A: spin-2 dispersion ===")?;
    writeln!(out, "| grid | pol | c_sq | c_theory_sq | eta2 | fit_rms |")?;
    writeln!(out, "| :--- | :--- | ---: | ---: | ---: | ---: |")?;
    for r in &a {
        writeln!(
            out,
            "| {} | {} | {:.6} | {:.4} | {:.6} | {:.3e} |",
            r.grid, r.pol, r.c_sq, r.cth_sq, r.eta, r.rms
        )?;
    }
    writeln!(out, "\nD6 theta TT c_sq: | theta | plus | cross |")?;
    writeln!(out, "| ---: | ---: | ---: |")?;
    for (th, p, x) in theta_tt()? {
        writeln!(out, "| {:.6} | {:.6} | {:.6} |", th, p, x)?;
    }
    let bb = table1b(&b)?;
    writeln!(out, "\n=== TABLE 1B: apple-to-apple ===")?;
    writeln!(
        out,
        "| grid | n_v | n_e | n_f | d1d0 | c_GW_sq | c_EM_sq | abs_diff | eta_GW | eta_EM |"
    )?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &bb {
        writeln!(
            out,
            "| {} | {} | {} | {} | {:.2e} | {:.6} | {:.6} | {:.3e} | {:.3e} | {:.3e} |",
            r.grid, r.n_v, r.n_e, r.n_f, r.d1d0, r.cg_sq, r.ce_sq, r.abs_diff, r.eta_g, r.eta_e
        )?;
    }
    let iso = table1c()?;
    writeln!(out, "\n=== TABLE 1C: 12-dir TT isotropy ===")?;
    writeln!(
        out,
        "| grid | mean_c_sq | std_c_sq | ptp_c_sq | mean_eta2 | std_eta2 | ptp_eta2 |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for r in &iso {
        writeln!(
            out,
            "| {} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.grid, r.mean_c, r.std_c, r.ptp_c, r.mean_eta, r.std_eta, r.ptp_eta
        )?;
    }
    let wave = table1d()?;
    writeln!(out, "\n=== TABLE 1D: Verlet GW packet ===")?;
    writeln!(
        out,
        "| t | E | rel_drift | z_mean | v_group_cum | rho_div_TT |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for r in &wave.rows {
        writeln!(
            out,
            "| {:.3} | {:.6e} | {:.3e} | {:.6} | {:.6} | {:.3e} |",
            r.t, r.energy, r.rel_drift, r.z_mean, r.v_group, r.div_ratio
        )?;
    }
    writeln!(
        out,
        "\nCFL={:.6} lam_max={:.6} reversal={:.3e} lscal_div0={:.3e}",
        wave.cfl, wave.lam_max, wave.reversal_err, wave.lscal_div
    )?;
    let eu: Vec<u32> = wave.edges.iter().map(|&(u, _)| u as u32).collect();
    let ev: Vec<u32> = wave.edges.iter().map(|&(_, v)| v as u32).collect();
    let weights = vec![1.0_f64; wave.pos.len()];
    let view = MeshView {
        coords_par: &wave.pos,
        coords_perp: &wave.pos,
        window_weight: &weights,
        star0: &wave.vol,
        edge_u: &eu,
        edge_v: &ev,
        star1: &wave.star1,
    };
    fs::create_dir_all("results/vtu")?;
    write_mesh_vtu(
        Path::new("results/vtu/qg2b_gw_wavepacket.vtu"),
        &view,
        &[
            ("h_plus", &wave.h_plus),
            ("h_cross", &wave.h_cross),
            ("gw_energy_density", &wave.gw_energy),
            ("div_h_norm", &wave.div_norm),
        ],
    )
    .map_err(|e| format!("{e:?}"))?;
    fs::create_dir_all("results/w4a_spin2_graviton")?;
    fs::write("results/w4a_spin2_graviton/tables.txt", out)?;
    Ok(())
}
