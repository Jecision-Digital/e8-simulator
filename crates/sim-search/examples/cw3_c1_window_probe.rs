use sim_search::suites::cw3_c1_window_probe::{table4a, table4b};
use sim_search::ComputeBackend;
use std::fmt::Write as _;
use std::fs;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let b = ComputeBackend::select();
    let part = std::env::args().nth(2).unwrap_or_else(|| "all".to_string());
    fs::create_dir_all("results/w3b_c1_window_probe")?;
    let mut merged = String::new();
    if part != "4b" {
        let rows = table4a(&b)?;
        let mut out = String::new();
        writeln!(out, "=== TABLE 4A: C-1 window probe ===")?;
        writeln!(out,"| config | c2(.90) | c2(1.10) | c2(1.2591) | c2(1.45) | a_tau* | c2(a*) | m_gamma | status |")?;
        writeln!(
            out,
            "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
        )?;
        for r in &rows {
            writeln!(
                out,
                "| {} | {:.9} | {:.9} | {:.9} | {:.9} | {:.6} | {:.9} | {:.3e} | {} |",
                r.config,
                r.c2[0],
                r.c2[1],
                r.c2[2],
                r.c2[3],
                r.a_star,
                r.c2_star,
                r.m_gamma,
                r.status
            )?;
        }
        fs::write("results/w3b_c1_window_probe/table4a.txt", out.clone())?;
        merged.push_str(&out);
    }
    if part != "4a" {
        let rows = table4b(&b)?;
        let mut out = String::new();
        writeln!(out,"\n=== TABLE 4B: stochastic C-1 ===\n| delta | win | wout | mean_v_cell | mean_rho | max_div | a1_geom_ens | a1_geom_single | a1_spec_ens | a1_spec_single | c_em_mean | c_em_std | max_m_gamma |\n| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")?;
        for r in &rows {
            writeln!(out,"| {:.2} | {:.6} | {:.6} | {:.6} | {:.6} | {:.3e} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.3e} | {:.3e} |",r.delta,r.win,r.wout,r.mean_v_cell,r.mean_rho,r.max_div,r.a1_geom,r.a1_geom_single,r.a1_spec,r.a1_spec_single,r.c_em_mean,r.c_em_std,r.max_m_gamma)?;
        }
        writeln!(
            out,
            "\nA note: a1_geom_single is the raw q_geom = sum(diag_sum)/sum(star0) at s=1, seed 0 (an absolute level ~6.0; delta=0 has no phase scan, so both columns share it); a1_geom_ens is ptp/mean over the 16-seed x 8-Pisot-phase ensemble (~0.02-0.05, dimensionless phase variation). The ~100x gap is level-vs-amplitude, not a leftover x100 factor."
        )?;
        fs::write("results/w3b_c1_window_probe/table4b.txt", out.clone())?;
        merged.push_str(&out);
    }
    let mut merged_all = String::new();
    if let Ok(a) = fs::read_to_string("results/w3b_c1_window_probe/table4a.txt") {
        merged_all.push_str(&a);
    }
    if let Ok(bb) = fs::read_to_string("results/w3b_c1_window_probe/table4b.txt") {
        merged_all.push_str(&bb);
    }
    fs::write("results/w3b_c1_window_probe/tables.txt", merged_all)?;
    Ok(())
}
