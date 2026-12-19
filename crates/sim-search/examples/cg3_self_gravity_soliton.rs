//! G-3：薛丁格–牛頓自重力星體＋ADM 共形尺規反作用（三張表）。

use std::collections::HashMap;

use sim_search::c3_dwave::{d6_geometry, projection_weights, z3_geometry};
use sim_search::cg3_self_gravity::{solve_soliton_sparse, Geo};

fn geo_for(name: &str, r_cut: f64) -> Geo {
    if name == "D6" {
        Geo::d6(r_cut)
    } else {
        Geo::z3(r_cut)
    }
}

fn main() {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();

    let mut cache: HashMap<(String, u64), Geo> = HashMap::new();
    let get = |cache: &mut HashMap<(String, u64), Geo>, name: &str, r_int: f64| -> Geo {
        let key = (name.to_string(), (r_int * 1000.0) as u64);
        if let Some(v) = cache.get(&key) {
            return v.clone();
        }
        let geo = geo_for(name, r_int + 3.0);
        cache.insert(key, geo.clone());
        geo
    };

    println!("=== TABLE 1: smooth SN soliton + lattice collapse transition (alpha_pn = 0) ===");
    println!("| grid | g | R_int | iters | eps/lam^2 | Etot/lam^2 | r_rms*lam | virial |");
    println!("| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    let mut rows: Vec<(&str, f64, f64)> = Vec::new();
    for grid in ["D6", "Z3"] {
        for g in [18.0_f64, 20.0] {
            for r_int in [7.5_f64, 9.0] {
                rows.push((grid, g, r_int));
            }
        }
    }
    for g in [22.0_f64, 25.0, 30.0] {
        rows.push(("D6", g, 7.5));
    }
    for (grid, g, r_int) in rows {
        let geo = get(&mut cache, grid, r_int);
        let sol = solve_soliton_sparse(&geo, g, r_int, 0.0, 0.0, 0xC3_0001, solver.as_ref())
            .expect("soliton");
        let lam = g / (8.0 * std::f64::consts::PI);
        println!(
            "| {grid} | {g:.0} | {r_int:.1} | {} | {:.4} | {:.4} | {:.3} | {:.4} |",
            sol.iters,
            sol.e0 / (lam * lam),
            sol.etot / (lam * lam),
            sol.r_rms * lam,
            sol.virial
        );
    }

    println!();
    println!("=== TABLE 2: orbital 1d splitting in dense self-gravity core (g=80) ===");
    println!("| grid | R_int | Ed | min_P2 | d_split | d_pattern |");
    println!("| :--- | ---: | ---: | ---: | ---: | :--- |");
    for grid in ["D6", "Z3"] {
        for r_int in [5.2_f64, 6.0] {
            let geo = get(&mut cache, grid, r_int);
            let sol = solve_soliton_sparse(&geo, 80.0, r_int, 0.0, 0.0, 0xC3_0002, solver.as_ref())
                .expect("soliton");
            let n = geo.n();
            let (evals, vecs) = solver
                .solve_real_symmetric(n, &sol.h)
                .expect("final spectrum");
            let r_cut = r_int + 3.0;
            let dec = if grid == "D6" {
                d6_geometry(r_cut, [0.0; 3])
            } else {
                z3_geometry(r_cut)
            };
            let w = projection_weights(&dec, &vecs, n, 2, 1.0);
            let mut idx: Vec<usize> = (0..n).collect();
            idx.sort_by(|&a, &b| {
                w[b].partial_cmp(&w[a])
                    .unwrap_or(core::cmp::Ordering::Equal)
            });
            let mut chosen: Vec<usize> = idx[..5.min(n)].to_vec();
            chosen.sort_by(|&a, &b| {
                evals[a]
                    .partial_cmp(&evals[b])
                    .unwrap_or(core::cmp::Ordering::Equal)
            });
            let energies = chosen.iter().map(|&k| evals[k]).collect::<Vec<_>>();
            let ed = energies.iter().sum::<f64>() / energies.len() as f64;
            let split = energies.last().unwrap() - energies[0];
            let min_p = chosen.iter().map(|&k| w[k]).fold(f64::INFINITY, f64::min);
            let gaps = (1..energies.len())
                .map(|i| energies[i] - energies[i - 1])
                .collect::<Vec<_>>();
            let mut max_i = 0;
            for i in 1..gaps.len() {
                if gaps[i] > gaps[max_i] {
                    max_i = i;
                }
            }
            let pattern = if split < 1.0e-10 {
                "5".to_string()
            } else if max_i == 1 {
                "2+3".to_string()
            } else {
                "other".to_string()
            };
            println!("| {grid} | {r_int:.1} | {ed:.6} | {min_p:.4} | {split:.3e} | {pattern} |");
        }
    }

    println!();
    println!("=== TABLE 3: ADM conformal backreaction (smooth D6, g=20, R_int=9.0) ===");
    println!("| alpha_pn | max_psi_c | r_rms | T_adm | W | Etot | e0 | res | iters |");
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    let geo = get(&mut cache, "D6", 9.0);
    for alpha in [0.0_f64, 0.05, 0.10, 0.20, 0.40] {
        let sol = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, 0.0, 0xC3_0003, solver.as_ref())
            .expect("soliton");
        println!(
            "| {alpha:.2} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:e} | {} |",
            sol.max_psi_c, sol.r_rms, sol.t, sol.w, sol.etot, sol.e0, sol.eps, sol.iters
        );
    }
}
