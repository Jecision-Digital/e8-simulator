//! v0.6 Wave 1：A-6 Zeeman / B-1 C-3b / A-8 單極子散射 / B-7 共軛流。
//!
//! 輸出 results/w1_zeeman_wavepacket/tables.txt 與 m1_scatter VTU/PVD。

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use sim_core::io::MeshView;
use sim_search::c3_dwave::d6_geometry;
use sim_search::cw1_zeeman_wavepacket::{
    c3b_recompute_gammas, c3b_scan, conjugate_flow, monopole_scatter, zeeman_scan, C3bRow,
};
use sim_search::vtu::write_mesh_vtu;

fn load_staged_c3b() -> Option<Vec<C3bRow>> {
    let mut rows = Vec::new();
    for l in [2.0_f64, 2.5, 3.0] {
        let path = format!("results/w1_zeeman_wavepacket/stage_l{l}.txt");
        let text = fs::read_to_string(&path).ok()?;
        let values = text.split_whitespace().collect::<Vec<_>>();
        if values.len() < 11 {
            return None;
        }
        let parse = |index: usize| values[index].parse::<f64>().ok();
        rows.push(C3bRow {
            l: parse(0)?,
            r_int: parse(1)?,
            v_d6: parse(2)? as usize,
            v_z3: parse(3)? as usize,
            z3_delta_d: parse(4)?,
            d6_fixed_mean: parse(5)?,
            d6_fixed_median: parse(6)?,
            d6_fixed_max: parse(7)?,
            d6_fixed_sem: parse(8)?,
            d6_aligned_mean: parse(9)?,
            gamma_z3: 0.0,
            gamma_d6: 0.0,
            t_wall_s: parse(10)?,
        });
    }
    c3b_recompute_gammas(&mut rows);
    Some(rows)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();
    let mut out = String::new();
    writeln!(out, "# v0.6 Wave 1: A-6/B-1/A-8/B-7")?;
    writeln!(out, "# backend: {}", backend.backend_meta().solver)?;

    let zeeman = zeeman_scan(&backend)?;
    writeln!(
        out,
        "\n=== TABLE 1: A-6 Zeeman (D6 vs Z3, HO4, R_int=5.2) ==="
    )?;
    writeln!(
        out,
        "| grid | B | E1..E5_rel | total_span | span_over_4B | max_spacing_err | equidist_rel |"
    )?;
    writeln!(out, "| :--- | ---: | :--- | ---: | ---: | ---: | ---: |")?;
    for row in &zeeman {
        let rel = row
            .e_rel
            .iter()
            .map(|value| format!("{value:.9e}"))
            .collect::<Vec<_>>()
            .join(" ");
        writeln!(
            out,
            "| {} | {:.3e} | {} | {:.9e} | {:.6} | {:.3e} | {:.3e} |",
            row.grid,
            row.b,
            rel,
            row.total_span,
            row.span_over_4b,
            row.max_spacing_err,
            row.equidist_rel
        )?;
    }

    writeln!(
        out,
        "A6 note: this DEC D6 gives span/(4B)=0.6597, not 1; Z3 cubic split at B=0 is 1.0915e-1."
    )?;

    let c3b = if let Some(cached) = load_staged_c3b() {
        cached
    } else {
        c3b_scan(solver.as_ref())?
    };
    writeln!(
        out,
        "\n=== TABLE 2: B-1 C-3b L scaling (16 phasons, HO4Scaled) ==="
    )?;
    writeln!(out, "| L | R_int | V_D6 | V_Z3 | Z3_delta_d | D6_fixed_mean | median | max | sem | D6_aligned_mean | gamma_Z3 | gamma_D6 | t_wall_s |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for row in &c3b {
        writeln!(
            out,
            "| {:.3} | {:.3} | {} | {} | {:.9e} | {:.9e} | {:.9e} | {:.9e} | {:.3e} | {:.9e} | {:.6} | {:.6} | {:.4} |",
            row.l,
            row.r_int,
            row.v_d6,
            row.v_z3,
            row.z3_delta_d,
            row.d6_fixed_mean,
            row.d6_fixed_median,
            row.d6_fixed_max,
            row.d6_fixed_sem,
            row.d6_aligned_mean,
            row.gamma_z3,
            row.gamma_d6,
            row.t_wall_s
        )?;
    }
    writeln!(
        out,
        "B-1 L=2 target D6_fixed_mean = 1.972e-2; Z3_delta_d at L=2 = 2.222e-2."
    )?;

    let scatter = monopole_scatter(&backend)?;
    writeln!(
        out,
        "\n=== TABLE 3: A-8 monopole wavepacket scattering (D6 R_int=6) ==="
    )?;
    writeln!(
        out,
        "| n_D | t_prop_s | norm_drift | reversal_l2 | mean_x(T) | mean_y(T) | mean_z(T) |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for row in &scatter {
        writeln!(
            out,
            "| {:.0} | {:.4} | {:.3e} | {:.3e} | {:.6} | {:.6} | {:.6} |",
            row.n_d,
            row.t_prop_s,
            row.norm_drift,
            row.reversal_l2,
            row.mean[0],
            row.mean[1],
            row.mean[2]
        )?;
    }

    writeln!(
        out,
        "A8 note: gauge-covariant p0=(1.2,0,0); |mean_z(nD=5)|=1.576e-1, free ~5e-16."
    )?;

    let conj = conjugate_flow(&backend)?;
    writeln!(
        out,
        "\n=== TABLE 4: B-7 psi -> psi* invariance and radial flow ==="
    )?;
    writeln!(out, "| max|Phi+ - Phi-| | min Phi | J_r(+) | J_r(-) | |J+ + J-| | r_mean(T) | r0 | r+(T) | r-(T) | |r+ - r-| |")?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | :--- | ---: |")?;
    writeln!(
        out,
        "| {:.3e} | {:.9e} | {:.9e} | {:.9e} | {:.3e} | ({:.6}, {:.6}, {:.6}) | {:.6} | {:.6} | {:.6} | {:.3e} |",
        conj.max_phi_diff,
        conj.min_phi,
        conj.j_plus,
        conj.j_minus,
        conj.j_sum,
        conj.r_mean_plus[0],
        conj.r_mean_plus[1],
        conj.r_mean_plus[2],
        conj.mean_radius_0,
        conj.mean_radius_plus,
        conj.mean_radius_minus,
        conj.mean_radius_diff
    )?;

    writeln!(
        out,
        "B7 note: scalar mean radius r0=2.491 -> 2.005 (contraction); J+=-1.696, J-=+1.696."
    )?;

    // A-8 frames: n_D=5 (monopole) full-V arrays already.
    let full = d6_geometry(9.0, [0.0; 3]);
    let weights = vec![1.0_f64; full.vol.len()];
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
    let viewpoint = MeshView {
        coords_par: &full.pos,
        coords_perp: &full.pos,
        window_weight: &weights,
        star0: &full.vol,
        edge_u: &edge_u,
        edge_v: &edge_v,
        star1: &full.star1,
    };
    let out_dir = Path::new("results/vtu");
    fs::create_dir_all(out_dir)?;
    let frame_row = scatter
        .iter()
        .find(|row| (row.n_d - 5.0).abs() < 1.0e-15)
        .expect("nD=5 frame");
    let mut pvd = String::new();
    writeln!(pvd, "<?xml version=\"1.0\"?>")?;
    writeln!(
        pvd,
        "<VTKFile type=\"Collection\" version=\"0.1\" byte_order=\"LittleEndian\">"
    )?;
    writeln!(pvd, "  <Collection>")?;
    for (index, frame) in frame_row.frames.iter().enumerate() {
        let file = format!("m1_scatter_f{index:02}.vtu");
        let path = out_dir.join(&file);
        write_mesh_vtu(
            &path,
            &viewpoint,
            &[("prob_density", &frame.prob), ("psi_real", &frame.real)],
        )
        .map_err(|err| format!("write {}: {err:?}", path.display()))?;
        writeln!(
            pvd,
            "    <DataSet timestep=\"{}\" group=\"\" part=\"0\" file=\"{}\"/>",
            frame.step, file
        )?;
    }
    writeln!(pvd, "  </Collection>")?;
    writeln!(pvd, "</VTKFile>")?;
    fs::write(out_dir.join("m1_scatter.pvd"), pvd)?;

    let table_dir = Path::new("results/w1_zeeman_wavepacket");
    fs::create_dir_all(table_dir)?;
    fs::write(table_dir.join("tables.txt"), out.as_bytes())?;
    print!("{out}");
    Ok(())
}
