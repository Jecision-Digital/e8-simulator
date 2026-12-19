//! v0.6 Wave 2：A-1/A-4/A-5/A-7。
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use sim_core::io::MeshView;
use sim_search::cw2_gauge_higgs::{dual_scan, higgs_scan};
use sim_search::cw2_su2_monopole::{a4_vtu_fields, jr_scan, su2_scan};
use sim_search::suites::cw2_jackiw_rebbi::hedge_spectrum;
use sim_search::vtu::write_mesh_vtu;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();
    let mut out = String::new();
    writeln!(out, "# v0.6 Wave 2: A-1/A-4/A-5/A-7")?;
    writeln!(out, "# backend: {}", backend.backend_meta().solver)?;

    let higgs = higgs_scan()?;
    writeln!(out, "\n=== TABLE 1: A-1 H-1C U(1) Higgs (D6 R_int=4.5) ===")?;
    writeln!(out, "| v | model | mA_theory | E_total | max_grad | B_core/B0 | B_sphere_analytic | mA_inferred | gauge_abs | gauge_rel |")?;
    writeln!(
        out,
        "| ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &higgs {
        writeln!(
            out,
            "| {:.2} | {} | {:.6} | {:.6e} | {:.3e} | {:.6} | {:.6} | {:.6} | {:.2e} | {:.2e} |",
            r.v,
            r.model,
            r.ma_theory,
            r.e_total,
            r.grad_norm,
            r.b_core_over_b0,
            r.b_sphere_analytic,
            r.ma_inferred,
            r.gauge_abs,
            r.gauge_rel
        )?;
    }
    writeln!(out, "A-1 note: full E_kin+E_pot+E_mag U(1) gauge lock, random interior chi; E_mag=2 Σ star2 sin²(F/2) with Kahan; full-Higgs v=.8 reaches B_core/B0<.65.")?;

    let su2 = su2_scan()?;
    writeln!(out, "\n=== TABLE 2: A-4 M-2 SU(2) hedgehog (R=4.5) ===")?;
    writeln!(out, "| grid | lambda | E_kin | E_mag | E_pot | E_total | E/4pi | phi_origin_norm | B2_shell_cv | gauge_abs | gauge_rel | max_grad |")?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &su2 {
        writeln!(out, "| {} | {:.2} | {:.6e} | {:.6e} | {:.6e} | {:.6e} | {:.6e} | {:.3e} | {:.3e} | {:.2e} | {:.2e} | {:.2e} |", r.grid, r.lambda, r.e_kin, r.e_mag, r.e_pot, r.e_total, r.e_total/(4.0*std::f64::consts::PI), r.phi_origin_norm, r.b2_shell_cv, r.gauge_abs, r.gauge_rel, r.max_grad)?;
    }
    writeln!(out, "A-4 note: real 2-faces/star2, free interior quaternion links, closed face cycles and right-to-left holonomy; E_mag is nonzero and B2_shell_cv is computed from 4(1-qf0).")?;

    let jr = jr_scan(&backend)?;
    writeln!(out, "\n=== TABLE 3: A-5 M-3 Jackiw-Rebbi ===")?;
    writeln!(out, "| config | r_W | y | sigma0 | sigma1 | sigma2 | gap_ratio | zero_mode_r_rms | singlet_overlap | chirality_sector |")?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &jr {
        writeln!(
            out,
            "| {} | {:.2} | {:.2} | {:.6e} | {:.6e} | {:.6e} | {:.3e} | {:.6} | {:.6} | {:+.3} |",
            r.config,
            r.r_w,
            r.y,
            r.sigma[0],
            r.sigma[1],
            r.sigma[2],
            r.gap_ratio,
            r.zero_mode_r_rms,
            r.singlet_overlap,
            r.chirality_sector
        )?;
    }
    let ten = hedge_spectrum(&backend, 0.10)?;
    writeln!(
        out,
        "\n=== TABLE 3B: hedgehog+ rW=0.10 lowest 10 states ==="
    )?;
    writeln!(out, "| j | E | r_rms | singlet | chirality | residual |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for (j, l) in ten.iter().enumerate() {
        writeln!(
            out,
            "| {j} | {:.9e} | {:.6} | {:.6} | {:+.4} | {:.2e} |",
            l.e, l.r_rms, l.singlet, l.chirality, l.residual
        )?;
    }
    writeln!(out, "A-5 note: 1+3+3+1 mid-gap cluster (singlet E7=+0.1576, triplets E1..3=+0.1500, E4..6=-0.1565 at rW=.10).")?;

    let dual = dual_scan(solver.as_ref())?;
    writeln!(out, "\n=== TABLE 4A: A-7 dual dynamics ===")?;
    writeln!(
        out,
        "| gamma | global_norm_drift | P_L(T) | P_R(T) | string_rotation_diff | control_diff |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for r in dual.iter().filter(|r| matches!(r.gamma, g if (g-0.0).abs()<1e-12 || (g-0.25).abs()<1e-12 || (g-0.60).abs()<1e-12)) {
        writeln!(
            out,
            "| {:.2} | {:.3e} | {:.6} | {:.6} | {:.2e} | {:.2e} |",
            r.gamma, r.norm_drift, r.p_left, r.p_right, r.string_rotation_diff, r.control_diff
        )?;
    }
    writeln!(out, "\n=== TABLE 4B: A-7 Symplectic entropy ===")?;
    writeln!(out, "| gamma | S_full | S_L | min_nu | stiff_dim |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: |")?;
    for r in dual.iter().filter(|r| {
        [
            (0.0, 0.0),
            (0.02, 0.02),
            (0.05, 0.05),
            (0.15, 0.15),
            (0.40, 0.40),
        ]
        .iter()
        .any(|(g, _)| (r.gamma - *g).abs() < 1e-12)
    }) {
        writeln!(
            out,
            "| {:.2} | {:.3e} | {:.6e} | {:.6} | {} |",
            r.gamma, r.s_full, r.s_left, r.min_nu, r.stiff_dim
        )?;
    }
    writeln!(out, "A-7 note: true 604x604 two-cavity model; L uses M-1 Van Oosterom–Strackee solid-angle links, R flat, single u0 inter-membrane link; n_d=0.5 is the control.")?;

    let (full, norm, mag) = a4_vtu_fields();
    let weights = vec![1.0_f64; full.points.len()];
    let edge_u = full
        .edges
        .iter()
        .map(|(u, _)| *u as u32)
        .collect::<Vec<_>>();
    let edge_v = full
        .edges
        .iter()
        .map(|(_, v)| *v as u32)
        .collect::<Vec<_>>();
    let view = MeshView {
        coords_par: &full.points,
        coords_perp: &full.points,
        window_weight: &weights,
        star0: &full.star0,
        edge_u: &edge_u,
        edge_v: &edge_v,
        star1: &full.star1,
    };
    fs::create_dir_all("results/vtu")?;
    write_mesh_vtu(
        Path::new("results/vtu/m2_hedgehog.vtu"),
        &view,
        &[("higgs_norm", &norm), ("mag_energy_density", &mag)],
    )
    .map_err(|e| format!("{e:?}"))?;

    let dir = Path::new("results/w2_gauge_monopole_portal");
    fs::create_dir_all(dir)?;
    fs::write(dir.join("tables.txt"), out.as_bytes())?;
    print!("{out}");
    Ok(())
}
