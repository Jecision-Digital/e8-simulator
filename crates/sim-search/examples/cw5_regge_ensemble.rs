//! v0.7-W2：`QG-3A` 四張實測表（5-cell GHP vs R²、平直解析 Hessian、D6 動態系綜、三網格抗皺縮）。
//!
//! 執行：`cargo run --release -p sim-search --features accel-accelerate --example cw5_regge_ensemble`
//! 輸出：`results/w7_2_regge_ensemble/tables.txt`

use sim_search::suites::cw5_regge_ensemble::{
    five_cell_curvature_evidence, table1a, table1b, table2, table3a, table3b, table4,
};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = ComputeBackend::select();
    let mut out = String::new();

    writeln!(
        out,
        "=== TABLE 1A: 5-cell S^3 — GHP conformal escape vs R^2 stabilization (alpha=-1) ==="
    )?;
    writeln!(out, "note: spec point (gamma=0.5, lambda=0.2) is a SADDLE (see curvature evidence at the end); the R2_stable rows use the measured-stable (gamma=1, lambda=10).")?;
    writeln!(out, "| set | gamma | lambda | beta | eps | acc | sim_rej | mean_abs_dH | jarzynski | sd_eq | mean_sigma | rms_dsigma | beta*var | mean_eps_rms | mean_V |")?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for row in table1a()? {
        writeln!(
            out,
            "| {} | {:.2} | {:.2} | {:.2} | {:.4e} | {:.3} | {} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4e} | {:.4e} | {:.4e} | {:.6} |",
            row.label, row.gamma, row.lambda, row.beta, row.eps, row.acc, row.simplex_rejects,
            row.mean_abs_dh, row.jarzynski, row.sd_eq, row.mean_sigma, row.rms_dsigma,
            row.beta_times_var, row.mean_eps_rms, row.mean_volume
        )?;
    }

    writeln!(out, "\n=== TABLE 1B: measure alpha and barrier mu_B sensitivity (beta=1, gamma=1, lambda=10) ===")?;
    writeln!(
        out,
        "| alpha | mu_B | acc | sd_eq | mean_sigma | rms_dsigma | mean_eps_rms | mean_V |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for row in table1b()? {
        writeln!(
            out,
            "| {:.0} | {:.3} | {:.3} | {:.4} | {:.4} | {:.4e} | {:.4e} | {:.6} |",
            row.alpha,
            row.mu_b,
            row.acc,
            row.sd_eq,
            row.mean_sigma,
            row.rms_dsigma,
            row.mean_eps_rms,
            row.mean_volume
        )?;
    }

    writeln!(out, "\n=== TABLE 2: flat analytic Hessian, diffeo zero modes and exact gamma_crit (r_cut=6.0) ===")?;
    writeln!(out, "| mesh | V | V_deep | E_deep | n_zero_r2 | n_zero_eh | n_phys | eh_sym_err | n_neg_eh | lam_min_r2_phys | gamma_crit | min_q_reg_flat | mean_q_reg_flat | chi | max|eps_flat| |")?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for row in table2(&backend)? {
        writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {:.2e} | {} | {:.4e} | {:.6e} | {:.6} | {:.6} | {} | {:.2e} |",
            row.mesh, row.v, row.v_deep, row.e_deep, row.n_zero_r2, row.n_zero_eh, row.n_phys,
            row.eh_sym_err, row.n_neg_eh, row.lam_min_r2_phys, row.gamma_crit,
            row.min_q_reg_flat, row.mean_q_reg_flat, row.chi, row.max_abs_eps_flat
        )?;
    }

    writeln!(out, "\n=== TABLE 3A: D6 dynamic ensemble — gamma/mu_B separation (r_cut=6.0, deep edges only) ===")?;
    writeln!(out, "| gamma | mu_B | acc | sim_rej | mean_abs_dH | sd_eq | rms_dsigma_tot | rms_dsigma_phys | rms_dsigma_diffeo | eps_rms | V_ratio | rho1_eps |")?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for row in table3a()?.0 {
        writeln!(
            out,
            "| {:.2} | {:.2} | {:.3} | {} | {:.4} | {:.4} | {:.4e} | {:.4e} | {:.4e} | {:.4e} | {:.6} | {:.3} |",
            row.gamma, row.mu_b, row.stats.acc, row.stats.simplex_rejects, row.stats.mean_abs_dh,
            row.stats.sd_eq, row.stats.rms_total, row.stats.rms_phys, row.stats.rms_diffeo,
            row.stats.eps_rms, row.stats.volume_ratio, row.stats.rho1_eps
        )?;
    }

    writeln!(out, "\n=== TABLE 3B: curvature two-point correlation C_eps(d)/C_eps(0) (gamma=1, mu_B=0.05) ===")?;
    writeln!(out, "| d | C(d)/C(0) | pairs |")?;
    writeln!(out, "| ---: | ---: | ---: |")?;
    for row in table3b()? {
        writeln!(
            out,
            "| {} | {:.6} | {} |",
            row.distance, row.correlation, row.pairs
        )?;
    }

    writeln!(
        out,
        "\n=== TABLE 4: D6 vs Z^3 vs Poisson anti-crumpling scan (r_cut=6.0) ==="
    )?;
    writeln!(out, "| mesh | gamma | acc | sim_rej | mean_q_reg | q_reg_drop_pct | min_det_ratio | eps_rms | mean_R_density | V_ratio | rms_dsigma_phys |")?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for row in table4()? {
        writeln!(
            out,
            "| {} | {:.2} | {:.3} | {} | {:.6} | {:+.3} | {:.4e} | {:.4e} | {:.4e} | {:.6} | {:.4e} |",
            row.mesh, row.gamma, row.stats.acc, row.stats.simplex_rejects, row.stats.mean_q_reg,
            row.q_reg_drop_pct, row.stats.min_det_ratio, row.stats.eps_rms,
            row.stats.mean_r_density, row.stats.volume_ratio, row.stats.rms_phys
        )?;
    }

    let (spec, stable) = five_cell_curvature_evidence(&backend)?;
    writeln!(
        out,
        "\n=== CURVATURE EVIDENCE: 5-cell stationary-point spectra (FD Hessian, 10 free edges) ==="
    )?;
    writeln!(
        out,
        "| set | lambda_min | lambda_max | negative directions |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: |")?;
    for (label, spectrum) in [
        ("spec (gamma=0.5, lambda=0.2)", &spec),
        ("stable (gamma=1, lambda=10)", &stable),
    ] {
        let low = spectrum.first().copied().unwrap_or(0.0);
        let high = spectrum.last().copied().unwrap_or(0.0);
        let negative = spectrum.iter().filter(|&&value| value < -1.0e-6).count();
        writeln!(
            out,
            "| {} | {:+.6e} | {:+.6e} | {} |",
            label, low, high, negative
        )?;
    }

    fs::create_dir_all("results/w7_2_regge_ensemble")?;
    fs::write("results/w7_2_regge_ensemble/tables.txt", &out)?;
    print!("{out}");
    Ok(())
}
