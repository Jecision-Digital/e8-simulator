//! Wave 5B：`v0.6` Waves 1–4 套件＋`v0.7` Waves 1–4 套件＋`v0.8` Waves 1–3 套件＋`v0.9` Waves 1–2 套件＋`v0.9.2` 單一波次（`QG-4A`／`QG-4B`）套件的 Playground 薄接線。
//!
//! 每個 `kind` 只呼叫既有 `sim_search::suites::*` 公開函式並把回傳值排成表格，
//! 不重複任何物理程式碼；`tables.txt`／`spec.snapshot.toml`／`run_manifest.json`
//! 由 `suites_run::run_suite_file` 統一落地。

use std::fmt::Write as _;
use std::path::Path;

use sim_core::io::MeshView;
use sim_search::backend::ComputeBackend;
use sim_search::vtu::write_mesh_vtu;

/// 依 `kind` 執行對應套件；回傳要寫入 `tables.txt` 的 Markdown 表格。
pub fn run(
    suite: &str,
    out_dir: &Path,
    export_vtu: bool,
    backend: &ComputeBackend,
) -> Result<String, String> {
    let mut table = format!("=== v0.9.2 Playground: {suite} ===\n");
    match suite {
        "w1_zeeman" => w1_zeeman(&mut table, backend)?,
        "w2_gauge_higgs" => w2_gauge_higgs(&mut table, backend)?,
        "w2_su2_monopole" => w2_su2_monopole(&mut table)?,
        "w2_jackiw_rebbi" => w2_jackiw_rebbi(&mut table, backend)?,
        "w3_double_wall" => w3_double_wall(&mut table, backend)?,
        "w3_self_consistent_qg" => w3_self_consistent_qg(&mut table, backend)?,
        "w3_collapse_phase" => w3_collapse_phase(&mut table, backend)?,
        "w3_c1_window_probe" => w3_c1_window_probe(&mut table, backend)?,
        "w4_spin2_graviton" => w4_spin2_graviton(&mut table, out_dir, export_vtu, backend)?,
        "w4_quantum_bounce" => w4_quantum_bounce(&mut table, backend)?,
        "w4_adaptive_horizon" => w4_adaptive_horizon(&mut table, backend)?,
        "w7_regge_hmc" => w7_regge_hmc(&mut table)?,
        "w7_double_wall_regge" => w7_double_wall_regge(&mut table)?,
        "w7_chiral_quench" => w7_chiral_quench(&mut table)?,
        "w7_collins_and_tower" => w7_collins_and_tower(&mut table, backend)?,
        "w8_singlet_rge" => w8_singlet_rge(&mut table)?,
        "w8_sm_bsm_scan" => w8_sm_bsm_scan(&mut table)?,
        "w8_d6_fopt" => w8_d6_fopt(&mut table)?,
        "w9_radion_spectrum" => w9_radion_spectrum(&mut table)?,
        "w9_acoustic_universe" => w9_acoustic_universe(&mut table)?,
        "w10_lorentzian_wdw_chord" => w10_lorentzian_wdw_chord(&mut table)?,
        "w10_lefschetz_thimble" => w10_lefschetz_thimble(&mut table)?,
        other => return Err(format!("playground: unknown suite kind '{other}'")),
    }
    if export_vtu && suite != "w4_spin2_graviton" {
        eprintln!("sim-cli run: note: suite '{suite}' has no 3D export; --export-vtu ignored");
    }
    Ok(table)
}

fn rows(table: &mut String, title: &str, header: &str) {
    let _ = writeln!(table, "\n=== {title} ===");
    let _ = writeln!(table, "{header}");
}

fn w1_zeeman(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let zeeman = sim_search::suites::cw1_zeeman_wavepacket::zeeman_scan(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "A-6 Zeeman equidistance",
        "| grid | B | total_span | span/4B | max_spacing_err | equidist_rel |\n| :--- | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &zeeman {
        let _ = writeln!(
            table,
            "| {} | {:e} | {:.6} | {:.6} | {:.3e} | {:.3e} |",
            r.grid, r.b, r.total_span, r.span_over_4b, r.max_spacing_err, r.equidist_rel
        );
    }
    let scatter = sim_search::suites::cw1_zeeman_wavepacket::monopole_scatter(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "A-8 Monopole wavepacket reversal",
        "| n_D | norm_drift | reversal_l2 |\n| ---: | ---: | ---: |",
    );
    for r in &scatter {
        let _ = writeln!(
            table,
            "| {} | {:.3e} | {:.3e} |",
            r.n_d, r.norm_drift, r.reversal_l2
        );
    }
    let flow = sim_search::suites::cw1_zeeman_wavepacket::conjugate_flow(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "B-7 Conjugate flow",
        "| max_phi_diff | j_plus | j_minus | j_sum | mean_radius_diff |\n| ---: | ---: | ---: | ---: | ---: |",
    );
    let _ = writeln!(
        table,
        "| {:.3e} | {:.6} | {:.6} | {:.3e} | {:.3e} |",
        flow.max_phi_diff, flow.j_plus, flow.j_minus, flow.j_sum, flow.mean_radius_diff
    );
    let solver = backend.symmetric();
    let c3b = sim_search::suites::cw1_zeeman_wavepacket::c3b_scan(solver.as_ref())
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "B-1 inner-space C-3b (L = 2.5 / 3.0)",
        "| L | r_int | V_D6 | V_Z3 | d6_fixed_mean | z3_delta_d | gamma_D6 | gamma_Z3 |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &c3b {
        let _ = writeln!(
            table,
            "| {:.1} | {:.2} | {} | {} | {:.6e} | {:.6e} | {:.6} | {:.6} |",
            r.l, r.r_int, r.v_d6, r.v_z3, r.d6_fixed_mean, r.z3_delta_d, r.gamma_d6, r.gamma_z3
        );
    }
    Ok(())
}

fn w2_gauge_higgs(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let higgs = sim_search::suites::cw2_gauge_higgs::higgs_scan().map_err(|e| e.to_string())?;
    rows(
        table,
        "A-1 U(1) Meissner",
        "| v | model | e_total | grad_norm | b_core/b0 | ma_inferred | gauge_abs |\n| ---: | :--- | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &higgs {
        let _ = writeln!(
            table,
            "| {:.2} | {} | {:.6e} | {:.3e} | {:.6} | {:.6} | {:.3e} |",
            r.v, r.model, r.e_total, r.grad_norm, r.b_core_over_b0, r.ma_inferred, r.gauge_abs
        );
    }
    let solver = backend.symmetric();
    let dual = sim_search::suites::cw2_gauge_higgs::dual_scan(solver.as_ref())
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "A-7 Single-point portal",
        "| gamma | norm_drift | s_full | s_left | min_nu | string_rotation_diff | control_diff |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &dual {
        let _ = writeln!(
            table,
            "| {:e} | {:.3e} | {:.6e} | {:.6e} | {:.6} | {:.3e} | {:.3e} |",
            r.gamma,
            r.norm_drift,
            r.s_full,
            r.s_left,
            r.min_nu,
            r.string_rotation_diff,
            r.control_diff
        );
    }
    Ok(())
}

fn w2_su2_monopole(table: &mut String) -> Result<(), String> {
    let rows_out = sim_search::suites::cw2_su2_monopole::su2_scan().map_err(|e| e.to_string())?;
    rows(
        table,
        "A-4 SU(2) soliton gauge invariance",
        "| grid | lambda | e_total | phi_origin_norm | gauge_abs | max_grad |\n| :--- | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &rows_out {
        let _ = writeln!(
            table,
            "| {} | {:.3} | {:.6e} | {:.6} | {:.3e} | {:.3e} |",
            r.grid, r.lambda, r.e_total, r.phi_origin_norm, r.gauge_abs, r.max_grad
        );
    }
    Ok(())
}

fn w2_jackiw_rebbi(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let scan = sim_search::suites::cw2_jackiw_rebbi::jr_scan(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "A-5 8V Wilson-Callias zero modes",
        "| config | r_w | gap_ratio | zero_mode_r_rms | singlet_overlap | chirality_sector |\n| :--- | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &scan {
        let _ = writeln!(
            table,
            "| {} | {:.2} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.config, r.r_w, r.gap_ratio, r.zero_mode_r_rms, r.singlet_overlap, r.chirality_sector
        );
    }
    let levels = sim_search::suites::cw2_jackiw_rebbi::hedge_spectrum(backend, 0.05)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "A-5 hedge spectrum (r_W = 0.05)",
        "| level | E | |E| | chirality | r_rms | singlet | residual |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for (i, l) in levels.iter().enumerate() {
        let _ = writeln!(
            table,
            "| {} | {:.6e} | {:.6e} | {:.6} | {:.6} | {:.6} | {:.3e} |",
            i, l.e, l.abs_e, l.chirality, l.r_rms, l.singlet, l.residual
        );
    }
    Ok(())
}

fn w3_double_wall(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let cavity =
        sim_search::suites::cw3_double_wall::cavity_scan(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "B-5 double-wall cavity spectrum",
        "| grid | Lz | n | E0 | E1 | L_eff | z_cav |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &cavity {
        let _ = writeln!(
            table,
            "| {} | {:.2} | {} | {:.6e} | {:.6e} | {:.6} | {:.6} |",
            r.grid, r.lz, r.n, r.e0, r.e1, r.l_eff, r.z_cav
        );
    }
    let wall =
        sim_search::suites::cw3_double_wall::wall_scan(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "B-5 wall tunneling split",
        "| gamma | E_sym | E_anti | split | pert | rel | z |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &wall {
        let _ = writeln!(
            table,
            "| {:e} | {:.6e} | {:.6e} | {:.3e} | {:.3e} | {:.3e} | {:.6} |",
            r.gamma, r.e_sym, r.e_anti, r.split, r.pert, r.rel, r.z
        );
    }
    let theta =
        sim_search::suites::cw3_double_wall::theta_diff(backend).map_err(|e| e.to_string())?;
    let _ = writeln!(table, "\nAB ring theta difference: {theta:.6e}");
    rows(
        table,
        "B-5 SSOT fixed points",
        "| rho | b | R_wall* | alpha_inv | lambda | residual | found |\n| ---: | ---: | ---: | ---: | ---: | ---: | :--- |",
    );
    for (rho, b) in [(1.0, 0.0), (6.356, 0.0)] {
        let r = sim_search::suites::cw3_double_wall::fixed_point(rho, b);
        let _ = writeln!(
            table,
            "| {} | {} | {:.6} | {:.6} | {:.6e} | {:.3e} | {} |",
            r.rho, r.b, r.r_wall, r.alpha_inv, r.lambda, r.residual, r.found
        );
    }
    Ok(())
}

fn w3_self_consistent_qg(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let scan = sim_search::suites::cw3_self_consistent_qg::self_scan(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "B-3 bidirectional self-consistent gravity/Higgs",
        "| eta | phase | max_psi_c | r_rms | h_core | e_tot | residual |\n| ---: | :--- | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &scan {
        let _ = writeln!(
            table,
            "| {:.2} | {} | {:.6} | {:.6} | {:.6} | {:.6} | {:.3e} |",
            r.eta, r.phase, r.max_psi_c, r.r_rms, r.h_core, r.e_tot, r.residual
        );
    }
    let gauss = sim_search::suites::cw3_self_consistent_qg::gaussian_scan(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "B-3 Gaussian modular first law",
        "| pert | R_A | n_A | S0 | dS | dK | rel |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &gauss {
        let _ = writeln!(
            table,
            "| {} | {:.1} | {} | {:.6e} | {:.3e} | {:.3e} | {:.3e} |",
            r.pert, r.r_a, r.n_a, r.s0, r.ds, r.dk, r.rel
        );
    }
    let recon = sim_search::suites::cw3_self_consistent_qg::modular_reconstruction(backend, 2.5)
        .map_err(|e| e.to_string())?;
    let _ = writeln!(
        table,
        "\nModular reconstruction error at R_A = 2.5: {recon:.3e}"
    );
    Ok(())
}

fn w3_collapse_phase(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let boxes = sim_search::suites::cw3_collapse_phase::box_scan_light(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "B-2 large-box virial (light set)",
        "| lambda | R_int | V | virial | 1 - virial | E_tot | r_rms | ratio |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &boxes {
        let _ = writeln!(
            table,
            "| {:.2} | {:.1} | {} | {:.6} | {:.3e} | {:.6e} | {:.6} | {:.6} |",
            r.lambda, r.r_int, r.v, r.virial, r.one_minus, r.etot, r.r_rms, r.ratio
        );
    }
    let g = sim_search::suites::cw3_collapse_phase::collapse_line_light(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "B-2 collapse line (light set)",
        "| g | alpha_c | r_lo | psi_lo | r_hi | psi_hi |\n| ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &g {
        let _ = writeln!(
            table,
            "| {:.1} | {:.6} | {:.3} | {:.3} | {:.3} | {:.3} |",
            r.g, r.alpha_c, r.r_lo, r.psi_lo, r.r_hi, r.psi_hi
        );
    }
    let rescue = sim_search::suites::cw3_collapse_phase::rescue_boundary_light(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "B-2 Higgs rescue boundary (light set)",
        "| alpha | lambda_c | psi_col | psi6_col | r_res |\n| ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &rescue {
        let _ = writeln!(
            table,
            "| {:.2} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.alpha, r.lam_c, r.psi_col, r.psi6_col, r.r_res
        );
    }
    Ok(())
}

fn w3_c1_window_probe(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let windows =
        sim_search::suites::cw3_c1_window_probe::table4a(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "B-6 C-1 window probe",
        "| config | c2(.90) | c2(1.10) | c2(1.2591) | c2(1.45) | a_tau* | c2(a*) | m_gamma | status |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |",
    );
    for r in &windows {
        let _ = writeln!(
            table,
            "| {} | {:.9} | {:.9} | {:.9} | {:.9} | {:.6} | {:.9} | {:.3e} | {} |",
            r.config, r.c2[0], r.c2[1], r.c2[2], r.c2[3], r.a_star, r.c2_star, r.m_gamma, r.status
        );
    }
    let stochastic =
        sim_search::suites::cw3_c1_window_probe::table4b(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "B-6 stochastic C-1",
        "| delta | win | wout | mean_v_cell | mean_rho | max_div | a1_geom_ens | a1_geom_single | a1_spec_ens | c_em_mean |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &stochastic {
        let _ = writeln!(
            table,
            "| {:.2} | {:.6} | {:.6} | {:.6} | {:.6} | {:.3e} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.delta,
            r.win,
            r.wout,
            r.mean_v_cell,
            r.mean_rho,
            r.max_div,
            r.a1_geom,
            r.a1_geom_single,
            r.a1_spec,
            r.c_em_mean
        );
    }
    let _ = writeln!(
        table,
        "\nA note: a1_geom_single (and the delta = 0 row) is the raw q_geom = sum(diag_sum)/sum(star0) at s = 1, seed 0, an absolute level ~6.0; a1_geom_ens for delta > 0 is the 16-seed x 8-Pisot-phase ptp/mean (dimensionless phase variation). The ~100x gap is level-vs-amplitude, not a leftover x100 factor."
    );
    Ok(())
}

fn w4_spin2_graviton(
    table: &mut String,
    out_dir: &Path,
    export_vtu: bool,
    backend: &ComputeBackend,
) -> Result<(), String> {
    let disp =
        sim_search::suites::cw4_spin2_graviton::table1a(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "A-2 spin-2 dispersion",
        "| grid | k | pol | c_sq | c_theory_sq | eta | fit_rms |\n| :--- | ---: | :--- | ---: | ---: | ---: | ---: |",
    );
    for r in &disp {
        let _ = writeln!(
            table,
            "| {} | {:.3} | {} | {:.6} | {:.6} | {:.6} | {:.3e} |",
            r.grid, r.k, r.pol, r.c_sq, r.cth_sq, r.eta, r.rms
        );
    }
    let matched =
        sim_search::suites::cw4_spin2_graviton::table1b(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "A-2 same-grid Maxwell matching",
        "| grid | nV | nE | nF | d1d0 | c_GW^2 | c_EM^2 | |diff| |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &matched {
        let _ = writeln!(
            table,
            "| {} | {} | {} | {} | {:.3e} | {:.6} | {:.6} | {:.6} |",
            r.grid, r.n_v, r.n_e, r.n_f, r.d1d0, r.cg_sq, r.ce_sq, r.abs_diff
        );
    }
    let iso = sim_search::suites::cw4_spin2_graviton::table1c().map_err(|e| e.to_string())?;
    rows(
        table,
        "A-2 12-direction isotropy",
        "| grid | mean_c | std_c | ptp_c | mean_eta | std_eta | ptp_eta |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &iso {
        let _ = writeln!(
            table,
            "| {} | {:.6} | {:.3e} | {:.3e} | {:.6} | {:.3e} | {:.3e} |",
            r.grid, r.mean_c, r.std_c, r.ptp_c, r.mean_eta, r.std_eta, r.ptp_eta
        );
    }
    let wave = sim_search::suites::cw4_spin2_graviton::table1d().map_err(|e| e.to_string())?;
    rows(
        table,
        "A-2 Verlet GW packet",
        "| t | E | rel_drift | z_mean | v_group | rho_div_TT |\n| ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &wave.rows {
        let _ = writeln!(
            table,
            "| {:.3} | {:.6e} | {:.3e} | {:.6} | {:.6} | {:.3e} |",
            r.t, r.energy, r.rel_drift, r.z_mean, r.v_group, r.div_ratio
        );
    }
    let _ = writeln!(
        table,
        "\nCFL = {:.6}, lam_max = {:.6}, reversal = {:.3e}, lscal_div0 = {:.3e}",
        wave.cfl, wave.lam_max, wave.reversal_err, wave.lscal_div
    );
    if export_vtu {
        let edge_u: Vec<u32> = wave.edges.iter().map(|&(u, _)| u as u32).collect();
        let edge_v: Vec<u32> = wave.edges.iter().map(|&(_, v)| v as u32).collect();
        let weights = vec![1.0_f64; wave.pos.len()];
        let view = MeshView {
            coords_par: &wave.pos,
            coords_perp: &wave.pos,
            window_weight: &weights,
            star0: &wave.vol,
            edge_u: &edge_u,
            edge_v: &edge_v,
            star1: &wave.star1,
        };
        write_mesh_vtu(
            &out_dir.join("gw_wavepacket.vtu"),
            &view,
            &[
                ("h_plus", &wave.h_plus),
                ("h_cross", &wave.h_cross),
                ("gw_energy_density", &wave.gw_energy),
                ("div_h_norm", &wave.div_norm),
            ],
        )
        .map_err(|e| format!("{e:?}"))?;
    }
    Ok(())
}

fn w4_quantum_bounce(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let (uniform, local) =
        sim_search::suites::cw4_quantum_bounce::table2a(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "A-3 fixed-coordinate zero-point energy",
        "| psi | ratio | E_ZP |\n| ---: | ---: | ---: |",
    );
    for r in &uniform {
        let _ = writeln!(table, "| {:.2} | {:.6} | {:.6e} |", r.psi, r.ratio, r.e_zp);
    }
    rows(
        table,
        "A-3 local zero-point energy",
        "| q | E_ZP | r_phys | E_IR |\n| ---: | ---: | ---: | ---: |",
    );
    for r in &local {
        let _ = writeln!(
            table,
            "| {:.2} | {:.6e} | {:.6} | {:.6e} |",
            r.q, r.e_zp, r.r_phys, r.e_ir
        );
    }
    let barriers = sim_search::suites::cw4_quantum_bounce::table2b().map_err(|e| e.to_string())?;
    rows(
        table,
        "A-3 Gaussian barrier",
        "| gamma | alpha_c | alpha_analytic | R_star | V_barrier | barrier_90 |\n| ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &barriers {
        let _ = writeln!(
            table,
            "| {:.2} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.gamma, r.alpha_c, r.alpha_analytic, r.r_star, r.v_barrier, r.barrier_90
        );
    }
    let quantum = sim_search::suites::cw4_quantum_bounce::table2c().map_err(|e| e.to_string())?;
    rows(
        table,
        "A-3 quantum bounce tower",
        "| hbar | E0 | r_mean | r_std | P_core | psi(r=1)^2 |\n| ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &quantum {
        let _ = writeln!(
            table,
            "| {:.2} | {:.6e} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.hbar, r.e0, r.r_mean, r.r_std, r.p_core, r.psi_r1_sq
        );
    }
    let wave = sim_search::suites::cw4_quantum_bounce::wave2c().map_err(|e| e.to_string())?;
    let _ = writeln!(
        table,
        "\nWDW: t_bounce = {:.6}, R_bounce = {:.6}, R_rebound = {:.6}, t_sing = {:.6}, norm_drift = {:.3e}, energy_drift = {:.3e}, reversal = {:.3e}",
        wave.t_bounce, wave.r_bounce, wave.r_rebound, wave.t_sing, wave.norm_drift, wave.energy_drift, wave.reversal_err
    );
    Ok(())
}

fn w4_adaptive_horizon(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let area =
        sim_search::suites::cw4_adaptive_horizon::table3a(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "B-4 Table 3A adaptive horizon entropy",
        "| s | meanV | rho | nA | A_eucl | A_vor | S_fix | S_adapt | S/A_vor | min_nu |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &area.rows {
        let _ = writeln!(
            table,
            "| {:.3} | {:.1} | {:.6} | {:.0} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.s,
            r.mean_v,
            r.rho,
            r.n_a,
            r.a_eucl,
            r.a_vor,
            r.s_fix,
            r.s_adapt,
            r.s_per_avor,
            r.min_nu
        );
    }
    let _ = writeln!(
        table,
        "\nS~A_eucl: slope = {:.6}, R2 = {:.6}, GN = {:.6}; S~A_vor: slope = {:.6}, R2 = {:.6}; pisot = {:.6}; fixed_ratio = {:.6}",
        area.slope_eucl, area.r2_eucl, area.gn_eucl, area.slope_vor, area.r2_vor, area.pisot, area.fixed_ratio
    );
    let mots =
        sim_search::suites::cw4_adaptive_horizon::table3b(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "B-4 Table 3B MOTS area law (4-phason average)",
        "| M | rH | rH_phys | psiH | nA | meanV | A_H | A_vor | S | S/A_vor | min_nu |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &mots.rows {
        let _ = writeln!(
            table,
            "| {:.2} | {:.6} | {:.6} | {:.6} | {:.0} | {:.0} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.m, r.r_h, r.r_h_phys, r.psi_h, r.n_a, r.mean_v, r.a_h, r.a_vor, r.s, r.s_per_avor, r.min_nu
        );
    }
    let _ = writeln!(
        table,
        "\narea law (proportional, no intercept): S~A_H slope = {:.6}, R2 = {:.6}, GN = {:.6}; S~A_vor slope = {:.6}, R2 = {:.6}; diagnostic OLS R2 = {:.6} / {:.6}",
        mots.slope_ah, mots.r2_ah, mots.gn_ah, mots.slope_vor, mots.r2_vor, mots.r2_ah_ols, mots.r2_vor_ols
    );
    Ok(())
}
fn w7_regge_hmc(table: &mut String) -> Result<(), String> {
    let rows_out = sim_search::suites::cw5_regge_ensemble::table1a().map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.7-W2 5-cell S^3 Regge HMC (GHP vs R^2 stabilization)",
        "| set | gamma | lambda | beta | eps | acc | sim_rej | mean_abs_dH | jarzynski | sd_eq | mean_sigma | rms_dsigma | beta*var | mean_eps_rms | mean_V |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &rows_out {
        let _ = writeln!(
            table,
            "| {} | {:.2} | {:.2} | {:.2} | {:.4e} | {:.3} | {} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4e} | {:.4e} | {:.4e} | {:.6} |",
            r.label,
            r.gamma,
            r.lambda,
            r.beta,
            r.eps,
            r.acc,
            r.simplex_rejects,
            r.mean_abs_dh,
            r.jarzynski,
            r.sd_eq,
            r.mean_sigma,
            r.rms_dsigma,
            r.beta_times_var,
            r.mean_eps_rms,
            r.mean_volume
        );
    }
    Ok(())
}

fn w7_double_wall_regge(table: &mut String) -> Result<(), String> {
    let rows_out =
        sim_search::suites::cw6_double_wall_regge::table1().map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.7-W3 5-cell double-wall Regge (Csaki asymmetry)",
        "| mode | dV | R_w* | lambda_eff | p_L | mean_sigma | V_tot | R_bar | eta_resp | grad_norm |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &rows_out {
        let _ = writeln!(
            table,
            "| {} | {:+.2} | {:.6} | {:.6} | {:.6} | {:.4e} | {:.6} | {:.6} | {:.6} | {:.3e} |",
            r.mode,
            r.dv,
            r.r_w_star,
            r.lambda_eff,
            r.p_l,
            r.mean_sigma,
            r.v_tot,
            r.r_bar_l,
            r.eta_resp,
            r.grad_norm
        );
    }
    Ok(())
}

fn w7_chiral_quench(table: &mut String) -> Result<(), String> {
    let rows_out = sim_search::suites::cw6_chiral_quench::table3a().map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.7-W3 16V chiral zero-mode quench",
        "| theta_cp | norm_drift | chi_tot | chi_L | chi_R | P_L | bulk_leakage | pred_2lvl | post_quench_drift |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &rows_out {
        let _ = writeln!(
            table,
            "| {:.4} | {:.3e} | {:+.6} | {:+.6} | {:+.6} | {:.6} | {:.6} | {:+.6} | {:.3e} |",
            r.theta_cp,
            r.norm_drift,
            r.chi_tot_final,
            r.chi_l_final,
            r.chi_r_final,
            r.p_l_final,
            r.bulk_leakage,
            r.pred_2lvl,
            r.post_quench_drift
        );
    }
    Ok(())
}

fn w7_collins_and_tower(table: &mut String, backend: &ComputeBackend) -> Result<(), String> {
    let tower =
        sim_search::suites::cw7_dynamic_tower_rge::table2(backend).map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.7-W4 Wall 3 dynamic double-wall tower fingerprint",
        "| channel | R_wall_lP | M_KK_GeV | alpha_inv_MPl | omega_log | PSI/ILL margin |\n| :--- | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &tower {
        let _ = writeln!(
            table,
            "| {} | {:.6} | {:.6e} | {:.6e} | {:.6} | {:+.6} |",
            r.label, r.r_wall_lp, r.m_kk_gev, r.alpha_inv_mpl, r.omega_log, r.psi_ill_margin
        );
    }
    let collins = sim_search::suites::cw7_regge_collins_oneloop::table4(backend)
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.7-W4 Wall 4 discrete de Rham and g_loop scaling",
        "| item | value |\n| :--- | ---: |",
    );
    for r in &collins {
        let _ = writeln!(table, "| {} | {:.6e} |", r.item, r.value);
    }
    Ok(())
}

fn fmt_opt_mu(mu: Option<f64>) -> String {
    match mu {
        Some(v) => format!("{v:.6e}"),
        None => "none".to_string(),
    }
}

fn w8_singlet_rge(table: &mut String) -> Result<(), String> {
    use sim_search::suites::cw8_higgs_inputs::{
        ALPHA_S_MZ, BUTTAZZO_ALPHA_S_REF, BUTTAZZO_M_T_REF_GEV, M_H_POLE_GEV, M_T_POLE_GEV,
        M_W_POLE_GEV, UV_LAMBDA_H_MIN,
    };
    use sim_search::suites::cw8_singlet_rge::{initial_couplings_sm, run_pure_sm, DEFAULT_DT};
    rows(
        table,
        "v0.8-W1 pure SM two-loop RGE benchmark (Buttazzo MS-bar matching)",
        "| m_t | alpha_s | lam_mt | yt_mt | mu_inst_GeV | lam_min | lam_Island1 | lam_Island2 | gap_to_UV_min | stable_all | unitarity_pass |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | :--- |",
    );
    for (m_t, alpha_s) in [
        (M_T_POLE_GEV, ALPHA_S_MZ),
        (BUTTAZZO_M_T_REF_GEV, BUTTAZZO_ALPHA_S_REF),
    ] {
        let init = initial_couplings_sm(M_H_POLE_GEV, m_t, M_W_POLE_GEV, alpha_s);
        let run = run_pure_sm(M_H_POLE_GEV, m_t, M_W_POLE_GEV, alpha_s, DEFAULT_DT);
        let gap = run.lam_h_island1.min(run.lam_h_island2) - UV_LAMBDA_H_MIN;
        let _ = writeln!(
            table,
            "| {:.2} | {:.4} | {:.6} | {:.6} | {} | {:.6} | {:.6} | {:.6} | {:+.6} | {} | {} |",
            m_t,
            alpha_s,
            init.lam_h,
            init.yt,
            fmt_opt_mu(run.mu_inst_gev),
            run.lam_h_min,
            run.lam_h_island1,
            run.lam_h_island2,
            gap,
            run.stable_all,
            run.unitarity_pass
        );
    }
    Ok(())
}

fn w8_sm_bsm_scan(table: &mut String) -> Result<(), String> {
    let bench = sim_search::suites::cw8_sm_bsm_scan::w3_fopt_benchmarks();
    rows(
        table,
        "v0.8-W2 FOPT benchmark points (direct LHC + EWPO + dual UV window)",
        "| # | m_sigma | sin_theta | v_sigma | lam_h | lam_hs | lam_s | kappa_lam | dS | dT | dmW_MeV | lam_h_UV1 | lam_h_UV2 | chi2_tot |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for (i, r) in bench.iter().enumerate() {
        let _ = writeln!(
            table,
            "| {} | {:.4} | {:+.6} | {:.4} | {:.6} | {:.6} | {:.4} | {:.6} | {:+.6e} | {:+.6e} | {:+.4} | {:.6} | {:.6} | {:.6} |",
            i + 1,
            r.m_sigma,
            r.sin_theta,
            r.v_sigma,
            r.lam_h,
            r.lam_hs,
            r.lam_s,
            r.kappa_lam,
            r.d_s,
            r.d_t,
            r.dm_w_mev,
            r.lam_h_uv1,
            r.lam_h_uv2,
            r.chi2_tot
        );
    }
    Ok(())
}

fn w8_d6_fopt(table: &mut String) -> Result<(), String> {
    let scan = sim_search::suites::cw8_fopt_potential::zero_d_scan().map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.8-W3 0D FOPT scan (HT+Daisy)",
        "| label | m_sigma | lam_s | lam_hs | T_c | v_c | v_c/T_c | strong_fopt | v_c/T_c (1L Daisy) |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :--- | ---: |",
    );
    for r in &scan {
        let _ = writeln!(
            table,
            "| {} | {:.4} | {:.4} | {:.4} | {:.6} | {:.6} | {:.6} | {} | {:.6} |",
            r.label,
            r.m_sigma,
            r.lam_s,
            r.lam_hs,
            r.t_c,
            r.v_c,
            r.vc_over_tc,
            r.strong_fopt,
            r.vc_over_tc_daisy1l
        );
    }
    Ok(())
}

fn w9_radion_spectrum(table: &mut String) -> Result<(), String> {
    let scan = sim_search::suites::cw9_radion_spectrum::radion_playground_rows()
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.9 Radion trace-anomaly spectrum (125 GeV kappas + heavy phi LHC 4-channel verdict, m_phi=1000 GeV, Lambda_phi=5 TeV)",
        "| model | xi | m_phi_GeV | Lambda_phi_GeV | gamma | Z^2 | sin_theta | cos_theta |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &scan {
        let _ = writeln!(
            table,
            "| {} | {:.4} | {:.6e} | {:.6e} | {:.6e} | {:.6} | {:+.6} | {:.6} |",
            r.model, r.xi, r.m_phi_gev, r.lambda_phi_gev, r.gamma, r.z2, r.sin_theta, r.cos_theta
        );
    }
    rows(
        table,
        "v0.9 Radion dimensionless couplings (125 GeV Higgs + heavy phi)",
        "| model | kappa_V^h | kappa_f^h | kappa_g^h | kappa_gamma^h | kappa_anom^h | kappa_V^phi | kappa_f^phi | kappa_g^phi | kappa_gamma^phi | kappa_anom^phi |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &scan {
        let _ = writeln!(
            table,
            "| {} | {:+.6} | {:+.6} | {:+.6} | {:+.6} | {:+.6} | {:+.6} | {:+.6} | {:+.6} | {:+.6} | {:+.6} |",
            r.model,
            r.kappa_v_h,
            r.kappa_f_h,
            r.kappa_g_h,
            r.kappa_gamma_h,
            r.kappa_anom_h,
            r.kappa_v_phi,
            r.kappa_f_phi,
            r.kappa_g_phi,
            r.kappa_gamma_phi,
            r.kappa_anom_phi
        );
    }
    rows(
        table,
        "v0.9 Radion 125 GeV precision and heavy-resonance LHC verdict",
        "| model | chi2_H125 | h125_pass | sigma_gg_phi_fb | BR(jj) | BR(gammagamma) | BR(ZZ) | BR(hh) | width_ratio | direct_jj | direct_gg | direct_zz | direct_hh | all_green | dominant_channel |\n| :--- | ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: | :--- | :--- | :--- | :--- | :--- | :--- |",
    );
    for r in &scan {
        let _ = writeln!(
            table,
            "| {} | {:.6} | {} | {:.6e} | {:.6} | {:.6} | {:.6e} | {:.6e} | {:.6e} | {} | {} | {} | {} | {} | {} |",
            r.model,
            r.chi2_h125,
            r.h125_pass,
            r.sigma_gg_phi_fb,
            r.br_jj,
            r.br_gamma_gamma,
            r.br_zz,
            r.br_hh,
            r.width_ratio,
            r.direct_jj_pass,
            r.direct_gg_pass,
            r.direct_zz_pass,
            r.direct_hh_pass,
            r.all_green,
            r.dominant_channel
        );
    }
    Ok(())
}

fn w9_acoustic_universe(table: &mut String) -> Result<(), String> {
    let scan = sim_search::suites::cw9_acoustic_universe::acoustic_playground_rows()
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.9 Acoustic universe spectral dimension flow d_s(Lambda) (islands 1 & 2)",
        "| Lambda_GeV | d_4D | d_kk_island1 | d_s_island1 | d_kk_island2 | d_s_island2 |\n| ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in &scan {
        let _ = writeln!(
            table,
            "| {:.6e} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.lambda_gev, r.d_4d, r.d_kk_island1, r.d_s_island1, r.d_kk_island2, r.d_s_island2
        );
    }
    Ok(())
}

fn w10_lorentzian_wdw_chord(table: &mut String) -> Result<(), String> {
    let scan = sim_search::suites::cw10_lorentzian_wdw_chord::playground_rows()
        .map_err(|e| e.to_string())?;
    rows(
        table,
        "QG-4A Mixmaster chord spectrum (M=1,2,4,8)",
        "| label | m_chords | e0 | e1 | e2 | degeneracy_split | lambda_min_hbeta | lambda_min_probe | probe_rel_change | spectrum_residual |\n| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    );
    for r in scan.iter().filter(|r| r.kind == "spectrum") {
        let _ = writeln!(
            table,
            "| {} | {} | {:.6e} | {:.6e} | {:.6e} | {:.3e} | {:.6e} | {:.6e} | {:.3e} | {:.3e} |",
            r.label,
            r.m_chords,
            r.e0,
            r.e1,
            r.e2,
            r.degeneracy_split,
            r.lambda_min_hbeta,
            r.lambda_min_probe,
            r.probe_rel_change,
            r.spectrum_residual
        );
    }
    rows(
        table,
        "QG-4A symplectic DeWitt current",
        "| label | m_chords | n_alpha | dewitt_q_mean | dewitt_q_drift |\n| :--- | ---: | ---: | ---: | ---: |",
    );
    for r in scan.iter().filter(|r| r.kind == "symplectic") {
        let _ = writeln!(
            table,
            "| {} | {} | {} | {:.6e} | {:.3e} |",
            r.label, r.m_chords, r.n_alpha, r.dewitt_q_mean, r.dewitt_q_drift
        );
    }
    Ok(())
}

fn w10_lefschetz_thimble(table: &mut String) -> Result<(), String> {
    let scan =
        sim_search::suites::cw10_lefschetz_thimble::playground_rows().map_err(|e| e.to_string())?;
    rows(
        table,
        "v0.9.2 Lorentzian Picard-Lefschetz thimble G_L and 4D WDW cross-check",
        "| q0 | q1 | gl_re | gl_im | gl_abs | phase_residual | res_wdw | monotone_decay | saddle_count | region |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | ---: | :--- |",
    );
    for r in &scan {
        let _ = writeln!(
            table,
            "| {:.3} | {:.3} | {:.6e} | {:.6e} | {:.6e} | {:.3e} | {:.3e} | {} | {} | {} |",
            r.q0,
            r.q1,
            r.gl_re,
            r.gl_im,
            r.gl_abs,
            r.phase_residual,
            r.res_wdw,
            r.monotone_decay,
            r.saddle_count,
            r.region
        );
    }
    Ok(())
}
