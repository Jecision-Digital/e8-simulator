//! S-1：8-cycle 呼吸譜、窄頻共振驅動、光錐各向異性/時間反演。
//!
//! 執行：
//! cargo run --release -p sim-search --features accel-accelerate --example cs1_resonance_and_lightcone
//!
//! 輸出：
//! - results/s1_resonance_lightcone/tables.txt
//! - results/vtu/s1_lightcone_t32.vtu（內容為 D6 step 64，檔名依規格）

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use sim_core::io::MeshView;
use sim_search::cg3_self_gravity::Geo;
use sim_search::cs1_resonance_lightcone::{
    breathing_spectrum, drive_scan, lightcone_run, DRIVE_AMPLITUDE, DT, DT_LIGHTCONE, NT_BREATH,
    NT_DRIVE, NT_LIGHTCONE, PROBE_RADIUS,
};
use sim_search::vtu::write_mesh_vtu;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();
    let geo = Geo::d6(12.0);
    let mut out = String::new();

    writeln!(
        out,
        "# S-1 Chebyshev breathing spectrum / narrowband drive / light cone"
    )?;
    writeln!(out, "# backend: {}", backend.backend_meta().solver)?;
    writeln!(out, "# D6 R_int=9 V={}", geo.n())?;

    // ---------------------------------------------------------------------
    // Table 1
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 1: 2% squeeze, Strang+Chebyshev dt=0.10, Nt=1920 (D6 g=20 R_int=9) ==="
    )?;
    writeln!(
        out,
        "| lambda | t_prop_s | norm_drift | energy_drift_rel | omega_fft | omega_valley | shift_pct_vs_0 |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    let spectrum = breathing_spectrum(
        &geo,
        &[0.0_f64, 1.0, 2.0, 5.0],
        NT_BREATH,
        DT,
        solver.as_ref(),
    )?;
    for row in &spectrum {
        writeln!(
            out,
            "| {:.0} | {:.4} | {:.3e} | {:.3e} | {:.9} | {:.9} | {:+.6} |",
            row.lambda_h,
            row.t_prop_s,
            row.norm_drift,
            row.energy_drift_rel,
            row.omega_fft,
            row.omega_valley,
            row.shift_pct_vs_0
        )?;
    }
    writeln!(
        out,
        "omega_fft: Hann + 16x zero-pad DFT + parabolic interpolation; omega_valley: adjacent valley period."
    )?;

    // ---------------------------------------------------------------------
    // Table 2
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 2: drive dV=1e-4 r^2 sin(omega_d t), Nt=1600, dt=0.10 (D6 g=20 R_int=9) ==="
    )?;
    writeln!(
        out,
        "| lambda | omega_d | max_dr_rms | rms_dr_rms | delta_E_max | gain_vs_offres |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: |")?;
    let omegas = [
        0.20_f64, 0.22, 0.24, 0.255, 0.265, 0.270, 0.275, 0.285, 0.30, 0.32, 0.34,
    ];
    let scan = drive_scan(
        &geo,
        &[0.0_f64, 2.0],
        &omegas,
        NT_DRIVE,
        DT,
        DRIVE_AMPLITUDE,
        solver.as_ref(),
    )?;
    for row in &scan.rows {
        writeln!(
            out,
            "| {:.0} | {:.3} | {:.6e} | {:.6e} | {:.6e} | {:.6} |",
            row.lambda_h,
            row.omega_d,
            row.max_dr_rms,
            row.rms_dr_rms,
            row.delta_e_max,
            row.gain_vs_offres
        )?;
    }
    writeln!(
        out,
        "\ngain_vs_offres = max_dr_rms(omega_d)/max_dr_rms(omega_d=0.20)."
    )?;
    writeln!(
        out,
        "\n| lambda | omega_peak | FWHM | Q_eff | blue_shift_vs_0 |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: |")?;
    for row in &scan.summary {
        writeln!(
            out,
            "| {:.0} | {:.6} | {:.6} | {:.6} | {:+.6} |",
            row.lambda_h, row.omega_peak, row.fwhm, row.q_eff, row.blue_shift_vs_0
        )?;
    }
    writeln!(
        out,
        "Q_eff = omega_peak/FWHM from the 11-point max_dr_rms curve; blue shift is vs lambda=0 peak."
    )?;

    // ---------------------------------------------------------------------
    // Table 3
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 3: flat DEC light cone, Chebyshev dt=0.05, 128 forward + 128 reverse ==="
    )?;
    writeln!(
        out,
        "psi0 ~ sqrt(vol) exp(-r^2/2) cos(1.2r), normalized; D6 R=12, Z3 R=12."
    )?;
    writeln!(
        out,
        "| grid | V | t_prop_s | norm_drift | time_reversal_l2_err | vg | aniso_axis_vs_diag | aniso_cv | omega_carrier |"
    )?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    let d6_geo = Geo::d6(15.0);
    let z3_geo = Geo::z3(15.0);
    let d6 = lightcone_run("D6", &d6_geo, NT_LIGHTCONE, DT_LIGHTCONE, PROBE_RADIUS)?;
    let z3 = lightcone_run("Z3", &z3_geo, NT_LIGHTCONE, DT_LIGHTCONE, PROBE_RADIUS)?;
    for row in [&d6, &z3] {
        writeln!(
            out,
            "| {} | {} | {:.4} | {:.3e} | {:.3e} | {:.6} | {:.6} | {:.6} | {:.6} |",
            row.grid,
            row.vertices,
            row.t_prop_s,
            row.norm_drift,
            row.time_reversal_l2_err,
            row.vg,
            row.aniso_axis_vs_diag,
            row.aniso_cv,
            row.omega_carrier
        )?;
    }
    writeln!(
        out,
        "\nt_peak(r=3,5,7,9): D6 = [{:.3}, {:.3}, {:.3}, {:.3}], Z3 = [{:.3}, {:.3}, {:.3}, {:.3}]",
        d6.t_peaks[0],
        d6.t_peaks[1],
        d6.t_peaks[2],
        d6.t_peaks[3],
        z3.t_peaks[0],
        z3.t_peaks[1],
        z3.t_peaks[2],
        z3.t_peaks[3]
    )?;
    writeln!(
        out,
        "vg: least-squares slope of r_peak vs t_peak. aniso: cos(theta)>0.92 axis (6) vs diagonal (8) bins at t_peak(7)."
    )?;

    // ---------------------------------------------------------------------
    // VTU
    // ---------------------------------------------------------------------
    let vtu_path = Path::new("results/vtu/s1_lightcone_t32.vtu");
    if let Some(parent) = vtu_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let weights = vec![1.0_f64; d6_geo.n()];
    let edge_u = d6_geo
        .edges
        .iter()
        .map(|(u, _)| *u as u32)
        .collect::<Vec<_>>();
    let edge_v = d6_geo
        .edges
        .iter()
        .map(|(_, v)| *v as u32)
        .collect::<Vec<_>>();
    let view = MeshView {
        coords_par: &d6_geo.pos,
        coords_perp: &d6_geo.pos,
        window_weight: &weights,
        star0: &d6_geo.vol,
        edge_u: &edge_u,
        edge_v: &edge_v,
        star1: &d6_geo.star1,
    };
    write_mesh_vtu(
        vtu_path,
        &view,
        &[
            ("prob_density", &d6.step64_prob),
            ("psi_real", &d6.step64_real),
        ],
    )
    .map_err(|err| format!("write {}: {err:?}", vtu_path.display()))?;
    writeln!(
        out,
        "\nVTU: results/vtu/s1_lightcone_t32.vtu = D6 step 64 state (prob_density=|psi|^2/vol, psi_real)."
    )?;

    let table_dir = Path::new("results/s1_resonance_lightcone");
    fs::create_dir_all(table_dir)?;
    fs::write(table_dir.join("tables.txt"), out.as_bytes())?;
    print!("{out}");
    Ok(())
}
