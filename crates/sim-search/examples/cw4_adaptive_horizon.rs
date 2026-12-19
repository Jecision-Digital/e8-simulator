//! Wave4C B-4：Table 3A（4 相子熵）與 Table 3B（MOTS 面積律）正式表。
use sim_search::suites::cw4_adaptive_horizon::{table3a, table3b};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let b = ComputeBackend::select();
    let mut out = String::new();
    let res = table3a(&b)?;
    writeln!(out, "=== TABLE 3A: adaptive horizon entropy ===")?;
    writeln!(
        out,
        "| s | meanV | rho | nA | Aeucl | Avor | Sfix | Sadapt | S/Avor | S/Aeucl | minnu |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &res.rows {
        writeln!(
            out,
            "| {:.3} | {:.4} | {:.4} | {:.0} | {:.4} | {:.4} | {:.6} | {:.6} | {:.6} | {:.6} | {:.4} |",
            r.s,
            r.mean_v,
            r.rho,
            r.n_a,
            r.a_eucl,
            r.a_vor,
            r.s_fix,
            r.s_adapt,
            r.s_per_avor,
            r.s_per_aeucl,
            r.min_nu
        )?;
    }
    writeln!(
        out,
        "regression S~Aeucl: slope={:.6} R2={:.6} GN={:.6}",
        res.slope_eucl, res.r2_eucl, res.gn_eucl
    )?;
    writeln!(
        out,
        "regression S~Avor:  slope={:.6} R2={:.6} GN={:.6}",
        res.slope_vor, res.r2_vor, res.gn_vor
    )?;
    writeln!(
        out,
        "pisot={:.6} fixed_ratio={:.6}",
        res.pisot, res.fixed_ratio
    )?;

    let tb = table3b(&b)?;
    writeln!(out, "\n=== TABLE 3B: MOTS area law（4 相子平均）===")?;
    writeln!(
        out,
        "| M | rH | rH_phys | psiH | nA | meanV | AH | Avor | S | S/Avor | S/AH | minnu |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &tb.rows {
        writeln!(
            out,
            "| {:.2} | {:.6} | {:.6} | {:.6} | {:.0} | {:.0} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.4} |",
            r.m,
            r.r_h,
            r.r_h_phys,
            r.psi_h,
            r.n_a,
            r.mean_v,
            r.a_h,
            r.a_vor,
            r.s,
            r.s_per_avor,
            r.s_per_ah,
            r.min_nu
        )?;
    }
    writeln!(
        out,
        "regression S~AH (proportional, no intercept): slope={:.6} R2={:.6} GN={:.6}",
        tb.slope_ah, tb.r2_ah, tb.gn_ah
    )?;
    writeln!(
        out,
        "regression S~Avor (proportional, no intercept): slope={:.6} R2={:.6} GN={:.6}",
        tb.slope_vor, tb.r2_vor, tb.gn_vor
    )?;
    writeln!(
        out,
        "diagnostic OLS (with intercept): R2_AH={:.6} R2_Avor={:.6}",
        tb.r2_ah_ols, tb.r2_vor_ols
    )?;

    fs::create_dir_all("results/w4c_adaptive_horizon")?;
    fs::write("results/w4c_adaptive_horizon/tables.txt", out)?;
    Ok(())
}
