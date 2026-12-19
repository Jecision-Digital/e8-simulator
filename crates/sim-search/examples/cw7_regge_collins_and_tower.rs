//! v0.7-W4：動態雙牆頻率塔 RGE（牆 3）＋ 動態 Regge 單圈 Collins 2004 實測（牆 4）四張實測表。
//!
//! 執行：`cargo run --release -p sim-search --features accel-accelerate --example cw7_regge_collins_and_tower`
//! 輸出：`results/w7_4_regge_collins_and_tower/tables.txt`

use sim_search::suites::cw7_dynamic_tower_rge::{table1, table2};
use sim_search::suites::cw7_regge_collins_oneloop::{table3, table4};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = ComputeBackend::select();
    let mut out = String::new();

    // ---- Table 1：牆 3（動態雙牆頻率塔 → C-2 自洽固定點，模式 A/B） ----
    let rows1 = table1(&backend)?;
    writeln!(out, "=== TABLE 1: dynamic double-wall frequency tower -> C-2 fixed point (mode A/B; SSOT rho in {{1.0, 6.356}}; b_KK in {{-7.333, 0, 1, 4}}) ===")?;
    writeln!(out, "| mode | rho | dV | phi_AB | b_KK | kappa_R | zeta_Z | Lambda_GeV | M_KK_GeV | R_wall_lP | alpha_inv_MPl | landau_free | psi_ill_pass | fp_res |")?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | :--- | ---: |")?;
    for r in &rows1 {
        writeln!(
            out,
            "| {} | {:.3} | {:+.2} | {:.4} | {:+.3} | {:.6} | {:.6} | {:.6e} | {:.6e} | {:.6} | {:.6e} | {} | {} | {:.2e} |",
            r.mode, r.rho, r.dv, r.phi_ab, r.b_kk, r.kappa_r, r.zeta_z, r.lambda_gev, r.m_kk_gev,
            r.r_wall_lp, r.alpha_inv_mpl, r.landau_free, r.psi_ill_pass, r.fp_res
        )?;
    }

    // ---- Table 2：牆 3 跨通道聯合指紋摘要 ----
    let rows2 = table2(&backend)?;
    writeln!(
        out,
        "\n=== TABLE 2: Wall 3 cross-channel joint fingerprint summary ==="
    )?;
    writeln!(
        out,
        "| channel | R_wall_lP | M_KK_GeV | alpha_inv_MPl | omega_log | PSI/ILL margin |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: |")?;
    for r in &rows2 {
        writeln!(
            out,
            "| {} | {:.6} | {:.6e} | {:.6e} | {:.6} | {:+.6} |",
            r.label, r.r_wall_lp, r.m_kk_gev, r.alpha_inv_mpl, r.omega_log, r.psi_ill_margin
        )?;
    }

    // ---- Table 3：牆 4（D6 vs Z3 vs Poisson 動態 Regge 單圈 Collins 實測） ----
    let rows3 = table3(&backend)?;
    writeln!(out, "\n=== TABLE 3: dynamic Regge ensemble one-loop Collins measurement (D6 vs Z3 vs Poisson, r_cut=6.0) ===")?;
    writeln!(out, "| mesh | gamma | rms_phys | eps_rms | c2_sc_mean | c2_sc_aniso | c2_em_mean | c2_em_aniso | delta_c2_collins | delta_c2_spin_unnorm | aniso_ratio_vs_static |")?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &rows3 {
        writeln!(
            out,
            "| {} | {:.3} | {:.4e} | {:.4e} | {:.6} | {:.6} | {:.6} | {:.6} | {:+.6e} | {:+.6e} | {:.6} |",
            r.mesh, r.gamma, r.rms_phys, r.eps_rms, r.c2_sc_mean, r.c2_sc_aniso, r.c2_em_mean,
            r.c2_em_aniso, r.delta_c2_collins, r.delta_c2_spin_unnorm, r.aniso_ratio_vs_static
        )?;
    }

    // ---- Table 4：離散 de Rham 檢核與 g_loop 二次方標度 ----
    let rows4 = table4(&backend)?;
    writeln!(
        out,
        "\n=== TABLE 4: discrete de Rham checks and g_loop quadratic scaling ==="
    )?;
    writeln!(out, "| item | value |")?;
    writeln!(out, "| :--- | ---: |")?;
    for r in &rows4 {
        writeln!(out, "| {} | {:.6e} |", r.item, r.value)?;
    }

    fs::create_dir_all("results/w7_4_regge_collins_and_tower")?;
    fs::write("results/w7_4_regge_collins_and_tower/tables.txt", &out)?;
    print!("{out}");
    Ok(())
}
