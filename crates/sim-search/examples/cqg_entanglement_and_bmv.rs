//! QG-1A/QG-1B/QG-2A：辛熵面積律、MOTS、BMV 引力相位。
//!
//! 執行：
//! cargo run --release -p sim-search --features accel-accelerate --example cqg_entanglement_and_bmv
//!
//! 輸出：
//! - results/cqg_quantum_gravity/tables.txt
//! - results/vtu/qg2a_bmv_setup.vtu

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use sim_core::io::MeshView;
use sim_search::cg3_self_gravity::Geo;
use sim_search::cqg_quantum_gravity::{
    bmv_isotropy, bmv_time_table, entanglement_area_law, mass_curvature_scan, mots_scan, AreaFit,
    QG1_R_CUT, QG2_R_CUT,
};
use sim_search::vtu::write_mesh_vtu;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();
    let geo = Geo::d6(QG1_R_CUT);
    let mut out = String::new();

    writeln!(out, "# QG-1A/QG-1B/QG-2A")?;
    writeln!(out, "# backend: {}", backend.backend_meta().solver)?;
    writeln!(out, "# QG-1 geometry D6 R_int=6 V={}", geo.n())?;

    // ---------------------------------------------------------------------
    // Table 1
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 1: symplectic area law, 8 phason shifts (D6 R_int=6, flat massless K) ==="
    )?;
    writeln!(
        out,
        "| R_A | mean_n_A | area_euclid | mean_A_vor | min_nu_raw | mean_S_EE | S/area_euclid | S/A_vor |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    let radii = [1.5_f64, 2.0, 2.5, 3.0, 3.5, 4.0];
    let scan = entanglement_area_law(solver.as_ref(), &radii)?;
    for row in &scan.rows {
        writeln!(
            out,
            "| {:.1} | {:.2} | {:.6} | {:.6} | {:.9} | {:.9e} | {:.9e} | {:.9e} |",
            row.r_a,
            row.mean_n_a,
            row.area_euclid,
            row.mean_a_vor,
            row.min_nu_raw,
            row.mean_s_ee,
            row.mean_s_ee / row.area_euclid,
            row.mean_s_ee / row.mean_a_vor
        )?;
    }
    writeln!(
        out,
        "\n| fit | basis | alpha_EE | beta | gamma | alpha/SSOT | G_N_ind=1/(4 alpha) |"
    )?;
    writeln!(out, "| :--- | :--- | ---: | ---: | ---: | ---: | ---: |")?;
    let fits = [
        ("3-param", "area_euclid", scan.fit_3_euclid),
        ("3-param", "A_vor", scan.fit_3_vor),
        (
            "2-param",
            "area_euclid",
            AreaFit {
                alpha: scan.fit_2_euclid.alpha,
                beta: 0.0,
                gamma: scan.fit_2_euclid.gamma,
            },
        ),
        (
            "2-param",
            "A_vor",
            AreaFit {
                alpha: scan.fit_2_vor.alpha,
                beta: 0.0,
                gamma: scan.fit_2_vor.gamma,
            },
        ),
    ];
    for (kind, basis, fit) in fits {
        writeln!(
            out,
            "| {} | {} | {:.9e} | {:.9e} | {:.9e} | {:.6} | {:.9e} |",
            kind,
            basis,
            fit.alpha,
            fit.beta,
            fit.gamma,
            fit.alpha / scan.alpha_ssot,
            1.0 / (4.0 * fit.alpha)
        )?;
    }
    writeln!(
        out,
        "| linear | area_euclid | {:.9e} | 0 | 0 | {:.6} | {:.9e} |",
        scan.alpha_linear_euclid,
        scan.alpha_linear_euclid / scan.alpha_ssot,
        1.0 / (4.0 * scan.alpha_linear_euclid)
    )?;
    writeln!(
        out,
        "| linear | A_vor | {:.9e} | 0 | 0 | {:.6} | {:.9e} |",
        scan.alpha_linear_vor,
        scan.alpha_linear_vor / scan.alpha_ssot,
        1.0 / (4.0 * scan.alpha_linear_vor)
    )?;
    writeln!(
        out,
        "SSOT alpha_E8_D6 = {:.9e}. A_vor is the Voronoi boundary area sum(star1*edge_length).",
        scan.alpha_ssot
    )?;

    // Table 1B
    writeln!(
        out,
        "\n=== TABLE 1B: mass/curvature offsets at R_A=3.0 (G-3 alpha_pn=0.08) ==="
    )?;
    writeln!(out, "| model | m_eff^2 | xi | S_EE | offset |")?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: |")?;
    let mass_rows = mass_curvature_scan(solver.as_ref(), &geo, 3.0)?;
    for row in &mass_rows {
        writeln!(
            out,
            "| {} | {:.4} | {:.8} | {:.9e} | {:+.9e} |",
            row.model, row.mass2, row.xi, row.s_ee, row.offset
        )?;
    }

    // ---------------------------------------------------------------------
    // QG-1B
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 2: QG-1B MOTS scan (D6 g=20 R_int=6, curved K[psi_c]) ==="
    )?;
    writeln!(
        out,
        "| alpha | has_mots | r_H | A_H | S_EE(2.5) | S_EE/A_phys(2.5) | S_EE(r_H) | S_EE(r_H)/A_H | max_psi_c |"
    )?;
    writeln!(
        out,
        "| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    let alphas = [0.0_f64, 0.05, 0.1, 0.2, 0.4, 0.8, 1.2, 1.6];
    let mots = mots_scan(solver.as_ref(), &geo, &alphas)?;
    for row in &mots {
        writeln!(
            out,
            "| {:.2} | {} | {:.6} | {:.6} | {:.9e} | {:.9e} | {:.9e} | {:.9e} | {:.6} |",
            row.alpha_pn,
            if row.has_mots { "yes" } else { "no" },
            row.r_h,
            row.a_h,
            row.s_ee_2p5,
            row.s_over_a_2p5,
            row.s_ee_rh,
            row.s_over_a_rh,
            row.max_psi_c
        )?;
    }
    writeln!(
        out,
        "areal R(r)=r * psi_bar(r)^2, psi_bar from Gaussian radial weights (sigma=0.45) on r=0.75..5.25; MOTS = interior local minimum."
    )?;

    // ---------------------------------------------------------------------
    // QG-2A
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 3: BMV phase (D6/Z3 R_int=9, r_cut=12) ==="
    )?;
    let d6 = Geo::d6(QG2_R_CUT);
    let z3 = Geo::z3(QG2_R_CUT);
    let d6_table = bmv_time_table(&d6)?;
    writeln!(
        out,
        "D6 V={} Omega={:.12e} tBell={:.12e} Omega_sc={:.3e} max_overlap={:.3e}",
        d6.n(),
        d6_table.omega,
        d6_table.t_bell,
        d6_table.setup.omega_sc,
        d6_table.setup.max_overlap
    )?;
    writeln!(out, "| t/tBell | C_QG | S12_QG | C_SC | S12_SC |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: |")?;
    for row in &d6_table.rows {
        writeln!(
            out,
            "| {:.2} | {:.15} | {:.15} | {:.3e} | {:.3e} |",
            row.ratio, row.c_qg, row.s12_qg, row.c_sc, row.s12_sc
        )?;
    }
    writeln!(
        out,
        "\n| grid | V | mean Omega | std/mean | ptp/mean | max_overlap |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: |")?;
    for iso in [bmv_isotropy("D6", &d6)?, bmv_isotropy("Z3", &z3)?] {
        writeln!(
            out,
            "| {} | {} | {:.9e} | {:.9e} | {:.9e} | {:.3e} |",
            iso.grid,
            if iso.grid == "D6" { d6.n() } else { z3.n() },
            iso.mean_omega,
            iso.std_over_mean,
            iso.ptp_over_mean,
            iso.max_overlap
        )?;
    }

    // VTU
    let vtu_path = Path::new("results/vtu/qg2a_bmv_setup.vtu");
    if let Some(parent) = vtu_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let setup = &d6_table.setup;
    let rho_superpos = (0..d6.n())
        .map(|i| {
            0.5 * (setup.densities[0][i]
                + setup.densities[1][i]
                + setup.densities[2][i]
                + setup.densities[3][i])
        })
        .collect::<Vec<_>>();
    let grav_potential_diff = (0..d6.n())
        .map(|i| {
            (setup.potentials[0][i] + setup.potentials[2][i])
                - (setup.potentials[1][i] + setup.potentials[3][i])
        })
        .collect::<Vec<_>>();
    let weights = vec![1.0_f64; d6.n()];
    let edge_u = d6.edges.iter().map(|(u, _)| *u as u32).collect::<Vec<_>>();
    let edge_v = d6.edges.iter().map(|(_, v)| *v as u32).collect::<Vec<_>>();
    let view = MeshView {
        coords_par: &d6.pos,
        coords_perp: &d6.pos,
        window_weight: &weights,
        star0: &d6.vol,
        edge_u: &edge_u,
        edge_v: &edge_v,
        star1: &d6.star1,
    };
    write_mesh_vtu(
        vtu_path,
        &view,
        &[
            ("rho_superpos", &rho_superpos),
            ("grav_potential_diff", &grav_potential_diff),
        ],
    )
    .map_err(|err| format!("write {}: {err:?}", vtu_path.display()))?;
    writeln!(
        out,
        "\nVTU: results/vtu/qg2a_bmv_setup.vtu = D6 x-axis BMV setup (rho_superpos, grav_potential_diff)."
    )?;

    let table_dir = Path::new("results/cqg_quantum_gravity");
    fs::create_dir_all(table_dir)?;
    fs::write(table_dir.join("tables.txt"), out.as_bytes())?;
    print!("{out}");
    Ok(())
}
