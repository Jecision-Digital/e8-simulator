//! H-1B：離散 Weyl 不變性、Mexican-hat Higgs 曲率復甦、GUT 四重耦合。
//!
//! 執行：
//! cargo run --release -p sim-search --features accel-accelerate --example ch1b_mexican_hat_weyl
//!
//! 輸出：
//! - results/h1b_mexican_hat/tables.txt
//! - results/vtu/h1b_higgs_core.vtu

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use sim_core::io::MeshView;
use sim_search::cg3_self_gravity::Geo;
use sim_search::ch1b_mexican_hat::{
    background_from_g3, g_gut_squared, gut_quartic_rows, hhat_field, omega_field, solve_higgs,
    weyl_action_3d, weyl_action_4d, Background, GutGroup, LAMBDA_SM, R_CUT, R_INT, VEV,
};
use sim_search::vtu::write_mesh_vtu;

const SEED: u64 = 0xC1B_0001;

fn inf_or(value: f64) -> String {
    if value.is_finite() {
        format!("{value:.6}")
    } else {
        "inf".to_string()
    }
}

struct VtuCore {
    background: Background,
    higgs: Vec<f64>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();
    let geo = Geo::d6(R_CUT);
    let mut out = String::new();

    writeln!(out, "# H-1B discrete Weyl / Mexican-hat / GUT quartic")?;
    writeln!(out, "# backend: {}", backend.backend_meta().solver)?;
    writeln!(out, "# D6 R_int={R_INT} V={}", geo.n())?;

    // ---------------------------------------------------------------------
    // Table 1A: 4D Weyl action, xi = 1/6.
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 1A: 4D discrete Weyl action (Omega=1+0.30 exp(-r^2/6), H=Hhat/Omega) ==="
    )?;
    let omega = omega_field(&geo);
    let hhat = hhat_field(&geo);
    writeln!(out, "| xi | S4D | S_flat | rel_diff | curvature |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: |")?;
    for xi in [
        0.0_f64,
        1.0 / 12.0,
        1.0 / 8.0,
        1.0 / 6.0,
        1.0 / 4.0,
        1.0 / 3.0,
    ] {
        let action = weyl_action_4d(&geo, &omega, &hhat, xi)?;
        writeln!(
            out,
            "| {xi:.8} | {:.12e} | {:.12e} | {:.3e} | {:.12e} |",
            action.s, action.s_flat, action.rel_diff, action.curvature
        )?;
    }
    writeln!(
        out,
        "assert: xi=1/6 rel_diff < 1e-13; xi=0 rel_diff > 1e-3 (see unit test)."
    )?;

    // ---------------------------------------------------------------------
    // Table 1B: 3D Weyl action on G-3 background alpha_pn=0.08, xi=1/8.
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 1B: 3D discrete Weyl action (G-3 alpha_pn=0.08, g=20, R_int=7.5) ==="
    )?;
    let background_3d = background_from_g3(&geo, 0.08, 20.0, R_INT, SEED, solver.as_ref())?;
    writeln!(out, "| xi | S3D | S_flat | rel_diff | curvature |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: |")?;
    for xi in [
        0.0_f64,
        1.0 / 12.0,
        1.0 / 8.0,
        1.0 / 6.0,
        1.0 / 4.0,
        1.0 / 3.0,
    ] {
        let action = weyl_action_3d(&geo, &background_3d.psi_c, &hhat, xi)?;
        writeln!(
            out,
            "| {xi:.8} | {:.12e} | {:.12e} | {:.3e} | {:.12e} |",
            action.s, action.s_flat, action.rel_diff, action.curvature
        )?;
    }
    writeln!(
        out,
        "assert: xi=1/8 rel_diff < 1e-13; R3=-8 psi_c^-5 lap_dec(psi_c), vol psi_c^6 measure."
    )?;

    // ---------------------------------------------------------------------
    // Table 2: Mexican-hat Higgs on G-3 backgrounds.
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 2: Mexican-hat Higgs (D6 R_int=7.5, h_ext=v=1) ==="
    )?;
    writeln!(
        out,
        "| alpha | lambda | xi | max_R3 | R_crit | h_core | h_edge | E_MH | el_residual | phase | rigidity |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | ---: |"
    )?;
    let alpha_values = [0.0_f64, 0.05, 0.1, 0.2];
    let lambda_values = [2.0 * g_gut_squared(), LAMBDA_SM];
    let xi_values = [0.0_f64, 1.0 / 8.0, 1.0 / 6.0, 1.0, 4.0];
    let mut vtu_core: Option<VtuCore> = None;
    for alpha in alpha_values {
        eprintln!("[table2] alpha={alpha:.2} ...");
        let background = background_from_g3(&geo, alpha, 20.0, R_INT, SEED, solver.as_ref())?;
        for lambda in lambda_values {
            for xi in xi_values {
                let solution = solve_higgs(&geo, &background, lambda, xi, VEV)?;
                writeln!(
                    out,
                    "| {alpha:.2} | {lambda:.6} | {xi:.6} | {:.6} | {} | {:.6} | {:.6} | {:.6} | {:.3e} | {} | {:.6} |",
                    solution.max_r3,
                    inf_or(solution.r_crit),
                    solution.h_core,
                    solution.h_edge,
                    solution.e_mh,
                    solution.el_residual,
                    solution.phase.as_str(),
                    solution.rigidity
                )?;
                if (alpha - 0.20).abs() < 1.0e-15
                    && (lambda - LAMBDA_SM).abs() < 1.0e-15
                    && (xi - 4.0).abs() < 1.0e-15
                {
                    vtu_core = Some(VtuCore {
                        background: background.clone(),
                        higgs: solution.h.clone(),
                    });
                }
            }
        }
    }
    writeln!(
        out,
        "\nphase: restoring if max_R3 > R_crit = 2 lambda v^2/xi; otherwise broken."
    )?;
    writeln!(
        out,
        "E_MH = 1/2 sum w (h_u-h_v)^2 + 1/2 sum d_ext (v-h)^2 + sum vol [xi/2 R3 h^2 + lambda/2 (h^2-v^2)^2]."
    )?;
    writeln!(
        out,
        "rigidity uses M_P=1 in lattice units: 1 - 16 pi xi h_core^2. With physical M_PL_GEV"
    )?;
    writeln!(
        out,
        "and v=246.22 GeV this is 1 - O(1e-32), i.e. essentially unity; the lattice-unit"
    )?;
    writeln!(
        out,
        "column is the dimensionless diagnostic requested above. h_core is partially reduced"
    )?;
    writeln!(
        out,
        "in the finite G3 background (the external h_ext=1 pins the wall); the full"
    )?;
    writeln!(
        out,
        "restoration check uses a uniform R>R_crit background in the unit test. h_edge is the"
    )?;
    writeln!(
        out,
        "outermost interior vertex; h_ext=1 is imposed weakly through the d_ext flux term."
    )?;

    // ---------------------------------------------------------------------
    // Table 3: GUT-scale quartic.
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 3: GUT quartic lambda_h(Lambda) = (2/3) T_i (b/a^2) g_GUT^2 ==="
    )?;
    writeln!(
        out,
        "# alpha_GUT_inv={:.6}, g_GUT^2={:.9}, 2 g_GUT^2={:.9}",
        sim_core::constants::ssot_papers::ALPHA_GUT_INV.0,
        g_gut_squared(),
        2.0 * g_gut_squared()
    )?;
    writeln!(
        out,
        "# b/a^2 = (1+n)/3 (SSOT has no b/a^2 coefficient; this choice gives PS3 n=0 = 2g^2)."
    )?;
    writeln!(
        out,
        "| group | T_i | n_nu_tau | b/a^2 | lambda_h | Delta=lambda-0.129 | in_range |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: | :--- |")?;
    for row in gut_quartic_rows() {
        writeln!(
            out,
            "| {} | {:.0} | {} | {:.6} | {:.9} | {:.9} | {} |",
            row.group.as_str(),
            row.t_i,
            row.n_nu_tau,
            row.b_over_a2,
            row.lambda_h,
            row.delta,
            if row.ps3_n0_in_range { "yes" } else { "no" }
        )?;
    }
    let ps3_n0 = gut_quartic_rows()
        .into_iter()
        .find(|row| row.group == GutGroup::Ps3 && row.n_nu_tau == 0)
        .expect("PS3 n=0 row");
    writeln!(
        out,
        "\nPS3 n=0 check: lambda={:.9}, bracket [0.606,0.608] -> {}",
        ps3_n0.lambda_h,
        if ps3_n0.ps3_n0_in_range {
            "PASS"
        } else {
            "FAIL"
        }
    )?;

    // ---------------------------------------------------------------------
    // VTU export: representative curvature-restored core.
    // ---------------------------------------------------------------------
    if let Some(core) = vtu_core {
        let vtu_path = Path::new("results/vtu/h1b_higgs_core.vtu");
        if let Some(parent) = vtu_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let weights = vec![1.0_f64; geo.n()];
        let edge_u = geo.edges.iter().map(|(u, _)| *u as u32).collect::<Vec<_>>();
        let edge_v = geo.edges.iter().map(|(_, v)| *v as u32).collect::<Vec<_>>();
        let view = MeshView {
            coords_par: &geo.pos,
            coords_perp: &geo.pos,
            window_weight: &weights,
            star0: &geo.vol,
            edge_u: &edge_u,
            edge_v: &edge_v,
            star1: &geo.star1,
        };
        write_mesh_vtu(
            vtu_path,
            &view,
            &[
                ("higgs_vev", &core.higgs),
                ("ricci_r3", &core.background.ricci_r3),
                ("adm_psi_c", &core.background.psi_c),
            ],
        )
        .map_err(|err| format!("write {}: {err:?}", vtu_path.display()))?;
        writeln!(
            out,
            "\nVTU: results/vtu/h1b_higgs_core.vtu = alpha=0.20, lambda=0.129, xi=4 restoring core."
        )?;
    }

    let table_dir = Path::new("results/h1b_mexican_hat");
    fs::create_dir_all(table_dir)?;
    fs::write(table_dir.join("tables.txt"), out.as_bytes())?;
    print!("{out}");
    Ok(())
}
