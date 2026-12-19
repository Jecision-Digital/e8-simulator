//! H-1A：希格斯–重力玻色星（三張表＋VTU）。
//!
//! 執行：
//! cargo run --release -p sim-search --features accel-accelerate --example ch1_higgs_boson_star
//!
//! 輸出：
//! - results/h1a_higgs_gravity/tables.txt
//! - results/vtu/h1a_star.vtu（Table 2 的 alpha=0.20、lambda=20 救回星體）

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use sim_core::io::MeshView;
use sim_search::cg3_self_gravity::Geo;
use sim_search::ch1_higgs_gravity::{classify_phase, run_breathing, run_star, BreathingConfig};
use sim_search::vtu::write_mesh_vtu;

const SEED_TABLE1: u64 = 0xC1_0001;
const SEED_TABLE2: u64 = 0xC1_0002;
const SEED_TABLE3: u64 = 0xC1_0003;

struct VtuStar {
    geo: Geo,
    prob_density: Vec<f64>,
    potential: Vec<f64>,
    adm_psi_c: Vec<f64>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();
    let mut out = String::new();

    writeln!(out, "# H-1A Higgs-gravity boson star")?;
    writeln!(out, "# backend: {}\n", backend.backend_meta().solver)?;

    // ---------------------------------------------------------------------
    // Table 1: static D6 star, alpha_pn = 0, g = 20, lambda_h = 0 / 1.
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "=== TABLE 1: static SN + Higgs star (D6, alpha_pn=0, g=20) ==="
    )?;
    let r_values = [7.5_f64, 9.0, 12.0, 15.0];
    for lambda in [0.0_f64, 1.0] {
        writeln!(out, "\nlambda_h = {lambda:.1}")?;
        writeln!(
            out,
            "| R_int | V | t_geom_s | t_solve_s | iters | Etot | r_rms | virial_higgs |"
        )?;
        writeln!(
            out,
            "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
        )?;
        for r_int in r_values {
            eprintln!("[table1] lambda={lambda:.1} R_int={r_int:.1} ...");
            let run = run_star(r_int, 20.0, 0.0, lambda, SEED_TABLE1, solver.as_ref())?;
            writeln!(
                out,
                "| {r_int:.1} | {} | {:.4} | {:.4} | {} | {:.6} | {:.6} | {:.6} |",
                run.vertices(),
                run.t_geom_s,
                run.t_solve_s,
                run.sol.iters,
                run.sol.etot,
                run.sol.r_rms,
                run.sol.virial_higgs
            )?;
        }
    }

    writeln!(
        out,
        "\nnote: virial_higgs is the finite-box DEC value; it approaches 1 from below as R_int grows. "
    )?;
    writeln!(
        out,
        "The values above are the actual finite-box measurements, not a continuum extrapolation."
    )?;

    // ---------------------------------------------------------------------
    // Table 2: alpha_pn x lambda_h rescue scan at g=20, R_int=9.
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 2: relativistic collapse / Higgs rescue (D6, g=20, R_int=9) ==="
    )?;
    writeln!(
        out,
        "| alpha | lambda | max_psi_c | r_rms | T_adm | W | E_int | Etot | iters | phase |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    )?;
    let alpha_values = [0.20_f64, 0.30];
    let lambda_values = [0.0_f64, 0.05, 0.2, 1.0, 5.0, 20.0];
    let mut vtu_data: Option<VtuStar> = None;
    for alpha in alpha_values {
        for lambda in lambda_values {
            eprintln!("[table2] alpha={alpha:.2} lambda={lambda} ...");
            let run = run_star(9.0, 20.0, alpha, lambda, SEED_TABLE2, solver.as_ref())?;
            let phase = classify_phase(run.sol.r_rms);
            writeln!(
                out,
                "| {alpha:.2} | {lambda:.2} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {} | {} |",
                run.sol.max_psi_c,
                run.sol.r_rms,
                run.sol.t,
                run.sol.w,
                run.sol.e_int,
                run.sol.etot,
                run.sol.iters,
                phase.as_str()
            )?;
            if (alpha - 0.20).abs() < 1.0e-12 && (lambda - 20.0).abs() < 1.0e-12 {
                let prob_density = run
                    .sol
                    .phi
                    .iter()
                    .zip(run.geo.vol.iter())
                    .map(|(value, vol)| value * value / vol)
                    .collect::<Vec<_>>();
                let adm_psi_c = run
                    .sol
                    .potential
                    .iter()
                    .map(|potential| 1.0 - alpha * potential)
                    .collect::<Vec<_>>();
                vtu_data = Some(VtuStar {
                    geo: run.geo.clone(),
                    prob_density,
                    potential: run.sol.potential.clone(),
                    adm_psi_c,
                });
            }
        }
    }
    writeln!(
        out,
        "\nphase: collapsed if r_rms < {:.1}; rescued if r_rms > {:.1}; otherwise stable.",
        0.2, 1.5
    )?;

    // ---------------------------------------------------------------------
    // Table 3: 2% radial squeeze + Strang breathing mode.
    // ---------------------------------------------------------------------
    writeln!(
        out,
        "\n=== TABLE 3: 2% radial squeeze / Strang breathing (D6, g=20, R_int=9, alpha=0) ==="
    )?;
    writeln!(
        out,
        "| lambda_h | cheb_order_M | gersh_order_ref | t_plan_s | t_solve_s | t_prop_s | r_rms_min | r_rms_max | norm_drift | energy_drift_rel | omega_breath |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    let mut breathing_runs = Vec::new();
    for lambda in [0.0_f64, 2.0] {
        eprintln!("[table3] lambda={lambda} 256 Strang steps ...");
        let geo = Geo::d6(12.0);
        let config = BreathingConfig {
            lambda_h: lambda,
            seed: SEED_TABLE3,
            ..BreathingConfig::default()
        };
        let run = run_breathing(&geo, &config, solver.as_ref())?;
        writeln!(
            out,
            "| {lambda:.1} | {} | {} | {:.4} | {:.4} | {:.4} | {:.6} | {:.6} | {:.3e} | {:.3e} | {:.6} |",
            run.cheb_order_m,
            run.gersh_order_ref,
            run.t_plan_s,
            run.t_solve_s,
            run.t_prop_s,
            run.r_rms_min,
            run.r_rms_max,
            run.norm_drift,
            run.energy_drift_rel,
            run.omega_breath
        )?;
        breathing_runs.push((lambda, run));
    }
    writeln!(
        out,
        "\nsqueeze: initial state is the static star multiplied by exp(-kappa r^2), normalised,"
    )?;
    writeln!(
        out,
        "with kappa bisected so that r_rms(0) = 0.98 r_rms(static) (2% radial squeeze)."
    )?;
    writeln!(
        out,
        "omega_breath: mean-subtracted, 16x zero-padded DFT peak of r_rms(t), dt=0.10 (no window;",
    )?;
    writeln!(
        out,
        "the 25.6 time-unit record covers only ~1.1 breathing cycles, so this is a coarse peak)."
    )?;
    writeln!(out, "\n| t | r_rms(lambda=0.0) | r_rms(lambda=2.0) |")?;
    writeln!(out, "| ---: | ---: | ---: |")?;
    if let (Some((_, run0)), Some((_, run2))) = (breathing_runs.first(), breathing_runs.get(1)) {
        for (index, time) in run0.times.iter().enumerate() {
            let r0 = run0.r_rms.get(index).copied().unwrap_or(f64::NAN);
            let r2 = run2.r_rms.get(index).copied().unwrap_or(f64::NAN);
            writeln!(out, "| {time:.1} | {r0:.8} | {r2:.8} |")?;
        }
    }

    // ---------------------------------------------------------------------
    // VTU export: representative rescued star from Table 2.
    // ---------------------------------------------------------------------
    if let Some(VtuStar {
        geo,
        prob_density,
        potential,
        adm_psi_c,
    }) = vtu_data
    {
        let vtu_path = Path::new("results/vtu/h1a_star.vtu");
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
                ("prob_density", &prob_density),
                ("grav_potential", &potential),
                ("adm_psi_c", &adm_psi_c),
            ],
        )
        .map_err(|err| format!("write {}: {err:?}", vtu_path.display()))?;
        writeln!(
            out,
            "\nVTU: results/vtu/h1a_star.vtu = alpha=0.20, lambda=20 rescued star (V={}).",
            geo.n()
        )?;
    }

    let table_dir = Path::new("results/h1a_higgs_gravity");
    fs::create_dir_all(table_dir)?;
    fs::write(table_dir.join("tables.txt"), out.as_bytes())?;
    print!("{out}");
    Ok(())
}
