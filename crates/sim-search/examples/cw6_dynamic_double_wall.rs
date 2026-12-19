//! v0.7-W3：動態耦合雙牆自調（牆 1）＋ 真 16V 手性零模非平衡 CP 淬火（牆 2）四張實測表。
//!
//! 執行：`cargo run --release -p sim-search --features accel-accelerate --example cw6_dynamic_double_wall`
//! 輸出：`results/w7_3_dynamic_double_wall/tables.txt`

use sim_search::suites::cw6_chiral_quench::{table3a, table3b, table4};
use sim_search::suites::cw6_double_wall_regge::{table1, table2};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = ComputeBackend::select();
    let mut out = String::new();

    // ---- Table 1：牆 1A（5-cell 閉流形 × 動態雙牆） ----
    let rows1 = table1()?;
    writeln!(out, "=== TABLE 1: 5-cell S^3 x dynamic double wall (Model 1A; kappa=1, gamma=1, lambda0=10, muB=0.05) ===")?;
    writeln!(out, "| mode | dV | R_w_star | lambda_eff | p_L | mean_sigma | V_tot | R_bar_L | eta_resp | grad_norm |")?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &rows1 {
        writeln!(
            out,
            "| {} | {:+.2} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6e} | {:.6} | {:.3e} |",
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
        )?;
    }

    // ---- Table 2：牆 1B（3D D6 雙牆腔 × 內稟 D6 Regge） ----
    let rows2 = table2(&backend)?;
    writeln!(out, "\n=== TABLE 2: 3D D6 double-wall cavity x D6 Regge (Model 1B; kappa=1, gamma=1, lambda0=2, muB=0.05) ===")?;
    writeln!(out, "| mode | dV | phi_AB | R_w_star | p_L_gs | Z_harm | Z_shift_pct | V_ratio | R_bar_L | eps_rms | eta_resp | grad_norm |")?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &rows2 {
        writeln!(
            out,
            "| {} | {:+.2} | {:.4} | {:.6} | {:.6} | {:.6e} | {:+.3} | {:.6} | {:.6} | {:.6e} | {:.6} | {:.3e} |",
            r.mode, r.dv, r.phi_ab, r.r_w_star, r.p_l_gs, r.z_harm, r.z_shift_pct, r.v_ratio,
            r.r_bar_l, r.eps_rms, r.eta_resp, r.grad_norm
        )?;
    }

    // ---- Table 3A：牆 2A（16V D6 雙牆 8V Callias 零模 CP 淬火） ----
    writeln!(out, "\n=== TABLE 3A: 16V D6 double-wall 8V Callias zero-mode CP quench (gamma0=0.8, tau_q=2.0, t_q=6.0, T=16.0, dt=0.1, theta_CP scan) ===")?;
    writeln!(out, "| theta_CP | norm_drift | chi_tot_final | chi_L_final | chi_R_final | P_L_final | bulk_leakage | pred_2lvl | post_quench_drift |")?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in table3a()? {
        writeln!(
            out,
            "| {:.6} | {:.3e} | {:+.6e} | {:+.6e} | {:+.6e} | {:.6} | {:.6e} | {:+.6e} | {:.3e} |",
            r.theta_cp,
            r.norm_drift,
            r.chi_tot_final,
            r.chi_l_final,
            r.chi_r_final,
            r.p_l_final,
            r.bulk_leakage,
            r.pred_2lvl,
            r.post_quench_drift
        )?;
    }

    // ---- Table 3B：淬火速率、強門戶與反湯川對照 ----
    writeln!(out, "\n=== TABLE 3B: quench rate, strong portal and anti-Yukawa comparison (theta_CP = pi/2) ===")?;
    writeln!(
        out,
        "| label | tau_q | gamma0 | chi_tot_final | bulk_leakage |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: |")?;
    for r in table3b()? {
        writeln!(
            out,
            "| {} | {:.2} | {:.2} | {:+.6e} | {:.6e} |",
            r.label, r.tau_q, r.gamma0, r.chi_tot_final, r.bulk_leakage
        )?;
    }

    // ---- Table 4：時間反演鎖、淬火後空間分布與 C-2 雙牆指紋位移 ----
    let t4 = table4()?;
    writeln!(out, "\n=== TABLE 4: time-reversal lock, post-quench spatial profile and C-2 double-wall fingerprint shift ===")?;
    writeln!(out, "| quantity | value |")?;
    writeln!(out, "| :--- | ---: |")?;
    writeln!(out, "| reversal_l2_error | {:.3e} |", t4.reversal_l2)?;
    writeln!(
        out,
        "| final_core_probability_r<=1.5 | {:.6} |",
        t4.core_probability
    )?;
    writeln!(
        out,
        "| final_shell_probability_r>1.5 | {:.6} |",
        t4.shell_probability
    )?;
    // C-2 指紋位移：M_KK ~ 1/R_w（雙牆指紋的 Kaluza-Klein 標度），相對位移 = -Delta R_w / R_w。
    let reference1 = rows1
        .iter()
        .find(|r| r.mode == "dw_phi0" && r.dv == 0.0)
        .map(|r| r.r_w_star)
        .unwrap_or(0.0);
    for target in [3.0_f64, -3.0] {
        if let Some(row) = rows1
            .iter()
            .find(|r| r.mode == "dw_phi0" && (r.dv - target).abs() < 1.0e-9)
        {
            if reference1 > 0.0 {
                let delta = (row.r_w_star - reference1) / reference1;
                writeln!(
                    out,
                    "| C-2 M_KK shift at dV={:+.1} (dw_phi0): Delta R_w/R_w | {:+.6e} |",
                    target, delta
                )?;
                writeln!(
                    out,
                    "| C-2 M_KK shift at dV={:+.1}: Delta M_KK/M_KK = -Delta R_w/R_w | {:+.6e} |",
                    target, -delta
                )?;
            }
        }
    }

    fs::create_dir_all("results/w7_3_dynamic_double_wall")?;
    fs::write("results/w7_3_dynamic_double_wall/tables.txt", &out)?;
    print!("{out}");
    Ok(())
}
