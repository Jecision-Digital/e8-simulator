//! C-3 實驗：3d d-波在 D6 (I_h) 與 Z3 (O_h) 的劈裂對照。

use sim_search::c3_dwave::{analyze, analyze_scaled, d6_geometry, z3_geometry, Potential};

fn main() {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();

    println!("=== TABLE 1: I_h (D6) vs O_h (Z3), c_perp = 0 ===");
    println!("| pot | R_int | grid | V | div_err | Ed | min_P2 | d_split | d_rel_split | d_pattern | f_pattern |");
    println!("| :--- | ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: |");
    for pot in [Potential::Ho4, Potential::WoodsSaxon, Potential::Coulomb] {
        for r_cut in [7.5_f64, 8.2, 9.0] {
            let r_int = r_cut - 3.0;
            let d6 = analyze(&d6_geometry(r_cut, [0.0; 3]), pot, None, solver.as_ref())
                .expect("analyze");
            let z3 = analyze(&z3_geometry(r_cut), pot, None, solver.as_ref()).expect("analyze");
            for (grid, a) in [("D6", &d6), ("Z3", &z3)] {
                let rel = a.d_split() / (a.ed - a.ep).abs().max(1.0e-12);
                println!(
                    "| {} | {:.1} | {} | {} | {:.2e} | {:.6} | {:.4} | {:.3e} | {:.3e} | {} | {} |",
                    pot.name(),
                    r_int,
                    grid,
                    a.v,
                    a.div_err,
                    a.ed,
                    a.min_p2,
                    a.d_split(),
                    rel,
                    a.d_pattern(),
                    a.f_pattern()
                );
            }
        }
    }

    println!();
    println!("=== TABLE 2: phason shifts (R_int = 5.2), 16 Halton shifts ===");
    println!("| pot | center | mean d_split | median d_split | max d_split | mean d_rel | max d_rel | Z3 d_split |");
    println!("| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |");
    let shifts = sim_search::dsi::phason_shifts(16, 1.2);
    for pot in [Potential::Ho4, Potential::WoodsSaxon] {
        let z3 = analyze(&z3_geometry(8.2), pot, None, solver.as_ref()).expect("analyze");
        for aligned in [false, true] {
            let mut splits = Vec::new();
            let mut rels = Vec::new();
            for &c in &shifts {
                let dec = d6_geometry(8.2, c);
                let center = if aligned {
                    let mut best = dec.pos[0];
                    let mut best_r = f64::INFINITY;
                    for p in &dec.pos {
                        let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
                        if r < best_r {
                            best_r = r;
                            best = *p;
                        }
                    }
                    Some(best)
                } else {
                    None
                };
                let a = analyze(&dec, pot, center, solver.as_ref()).expect("analyze");
                splits.push(a.d_split());
                rels.push(a.d_split() / (a.ed - a.ep).abs().max(1.0e-12));
            }
            let mean = splits.iter().sum::<f64>() / splits.len() as f64;
            let mut sorted = splits.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let median = sorted[sorted.len() / 2];
            let max = sorted[sorted.len() - 1];
            let mean_rel = rels.iter().sum::<f64>() / rels.len() as f64;
            let max_rel = rels.iter().fold(0.0_f64, |m, v| m.max(*v));
            println!(
                "| {} | {} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} |",
                pot.name(),
                if aligned { "aligned" } else { "fixed" },
                mean,
                median,
                max,
                mean_rel,
                max_rel,
                z3.d_split()
            );
        }
    }

    println!();
    println!("=== TABLE 3: resolution scaling (HO4, continuum-scaled) ===");
    println!("| L | R_int | V_D6 | min_P2(D6) | Z3 d_rel | D6-fixed mean | median | max | std | n_ph | D6-aligned mean |");
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    let mut scale_rows: Vec<(f64, f64, f64)> = Vec::new();
    for l in [1.0_f64, 1.333, 1.667, 2.0] {
        let r_int = 4.5 * l;
        let r_cut = r_int + 3.0;
        let pot = Potential::Ho4Scaled(l);
        let z3 =
            analyze_scaled(&z3_geometry(r_cut), pot, None, l, solver.as_ref()).expect("analyze");
        let z3_rel = z3.d_split() / (z3.ed - z3.ep).abs().max(1.0e-12);
        let nph = 16usize;
        let shifts = sim_search::dsi::phason_shifts(nph, 1.2);
        let mut d6_rel = Vec::new();
        let mut d6_aligned = Vec::new();
        let mut p2 = Vec::new();
        let mut v_d6 = 0usize;
        for c in &shifts {
            let dec = d6_geometry(r_cut, *c);
            v_d6 = dec.vol.len();
            let a = analyze_scaled(&dec, pot, None, l, solver.as_ref()).expect("analyze");
            d6_rel.push(a.d_split() / (a.ed - a.ep).abs().max(1.0e-12));
            p2.push(a.min_p2);
            let mut best = dec.pos[0];
            let mut best_r = f64::INFINITY;
            for q in &dec.pos {
                let r = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
                if r < best_r {
                    best_r = r;
                    best = *q;
                }
            }
            let aa = analyze_scaled(&dec, pot, Some(best), l, solver.as_ref()).expect("analyze");
            d6_aligned.push(aa.d_split() / (aa.ed - aa.ep).abs().max(1.0e-12));
        }
        let mean = d6_rel.iter().sum::<f64>() / d6_rel.len() as f64;
        let mut sorted = d6_rel.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = sorted[sorted.len() / 2];
        let max = sorted[sorted.len() - 1];
        let mean_aligned = d6_aligned.iter().sum::<f64>() / d6_aligned.len() as f64;
        let mean_p2 = p2.iter().sum::<f64>() / p2.len() as f64;
        let var = d6_rel.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / d6_rel.len() as f64;
        let std = var.sqrt();
        println!(
            "| {:.3} | {:.2} | {} | {:.3} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {:.3e} | {} | {:.3e} |",
            l, r_int, v_d6, mean_p2, z3_rel, mean, median, max, std, nph, mean_aligned
        );
        scale_rows.push((l, z3_rel, mean));
    }
    println!();
    println!("log slopes: gamma = -ln(r(L2)/r(L1))/ln(L2/L1)");
    for i in 1..scale_rows.len() {
        let (l1, z1, d1) = scale_rows[i - 1];
        let (l2, z2, d2) = scale_rows[i];
        let denom = (l2 / l1).ln();
        println!(
            "| {:.3} -> {:.3} | gamma_Z3 = {:.3} | gamma_D6(fixed mean) = {:.3} |",
            l1,
            l2,
            -(z2 / z1).ln() / denom,
            -(d2 / d1).ln() / denom
        );
    }

    println!();
    println!("=== TABLE 4: f-wave 7 levels (c_perp=0, R_int=5.2) ===");
    println!("| pot | grid | min_P3 | E_k - E_f (7 levels) |");
    println!("| :--- | :--- | ---: | :--- |");
    for pot in [Potential::Ho4, Potential::WoodsSaxon] {
        let d6 = analyze(&d6_geometry(8.2, [0.0; 3]), pot, None, solver.as_ref()).expect("analyze");
        let z3 = analyze(&z3_geometry(8.2), pot, None, solver.as_ref()).expect("analyze");
        for (grid, a) in [("D6", &d6), ("Z3", &z3)] {
            let ef = a.f_energies.iter().sum::<f64>() / 7.0;
            let rels = a
                .f_energies
                .iter()
                .map(|e| format!("{:.3e}", e - ef))
                .collect::<Vec<_>>()
                .join(" ");
            println!("| {} | {} | {:.4} | {} |", pot.name(), grid, a.min_p3, rels);
        }
    }

    println!();
    println!("=== TABLE 5: Poisson disordered mesh scaling (HO4Scaled, n_seed = 16) ===");
    println!("| L | R_int | V | mean | median | max | std |");
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    let mut poisson_rows: Vec<(f64, f64)> = Vec::new();
    for l in [1.0_f64, 1.333, 1.667, 2.0] {
        let r_int = 4.5 * l;
        let r_cut = r_int + 3.0;
        let pot = Potential::Ho4Scaled(l);
        let mut values = Vec::new();
        let mut v_poisson = 0usize;
        for k in 0..16u64 {
            let seed = 0xC3B0_0001_u64.wrapping_add(k.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let dec = sim_search::suites::common::poisson_geometry(r_cut, seed);
            v_poisson = dec.vol.len();
            let a = analyze_scaled(&dec, pot, None, l, solver.as_ref()).expect("poisson analyze");
            values.push(a.d_split() / (a.ed - a.ep).abs().max(1.0e-12));
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let mut sorted = values.clone();
        sorted.sort_by(f64::total_cmp);
        let median = sorted[sorted.len() / 2];
        let max = sorted[sorted.len() - 1];
        let var = values.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / values.len() as f64;
        let std = var.sqrt();
        println!("| {l:.3} | {r_int:.2} | {v_poisson} | {mean:.3e} | {median:.3e} | {max:.3e} | {std:.3e} |");
        poisson_rows.push((l, mean));
    }
    println!();
    println!("log slopes: gamma_Poisson");
    for i in 1..poisson_rows.len() {
        let (l1, m1) = poisson_rows[i - 1];
        let (l2, m2) = poisson_rows[i];
        let gamma = -(m2 / m1).ln() / (l2 / l1).ln();
        println!("| {l1:.3} -> {l2:.3} | gamma_Poisson = {gamma:.3} |");
    }
}
