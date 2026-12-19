//! M-1：Dirac 磁單極子（弦隱身、2I 六重簡併、半整數塔）。

use sim_search::c3_dwave::{d6_geometry, z3_geometry};
use sim_search::cm1_monopole::{groups, max_spectrum_shift, spectrum};

const N1: [f64; 3] = [0.17, 0.29, 0.94];
const N2: [f64; 3] = [-0.61, 0.53, -0.59];

fn main() {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.hermitian();

    let d6_small = d6_geometry(7.5, [0.0; 3]);
    println!("=== TABLE 1: Dirac string invisibility (D6, R_int=4.5) ===");
    println!("| n_D | n_kept | max |dE| (n1 vs n2) | verdict |");
    println!("| ---: | ---: | ---: | :--- |");
    for n_d in [1.0_f64, 2.0, 5.0, 0.5] {
        let (a, n) = spectrum(&d6_small, N1, n_d, solver).expect("spectrum");
        let (b, _) = spectrum(&d6_small, N2, n_d, solver).expect("spectrum");
        let shift = max_spectrum_shift(&a, &b);
        let verdict = if shift < 1.0e-13 {
            "invisible"
        } else {
            "STRING VISIBLE"
        };
        println!("| {n_d:.1} | {n} | {shift:.3e} | {verdict} |");
    }

    println!();
    println!("=== TABLE 2: n_D=5 lowest 6 levels (2I vs 2O) ===");
    println!("| grid | R_int | n_kept | E0 | E1 | E2 | E3 | E4 | E5 | E5-E0 | pattern |");
    println!("| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |");
    for &r_cut in &[7.5_f64, 8.2] {
        for (grid, dec) in [
            ("D6", d6_geometry(r_cut, [0.0; 3])),
            ("Z3", z3_geometry(r_cut)),
        ] {
            let (e, n) = spectrum(&dec, N1, 5.0, solver).expect("spectrum");
            let split = e[5] - e[0];
            let tol = 1.0e-6;
            let pattern = if split < 1.0e-10 {
                "6".to_string()
            } else {
                let mut counts = Vec::new();
                for (_, len) in groups(&e[..6], tol) {
                    counts.push(len.to_string());
                }
                counts.join("+")
            };
            println!(
                "| {} | {:.1} | {} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} | {:.3e} | {} |",
                grid,
                r_cut - 3.0,
                n,
                e[0],
                e[1],
                e[2],
                e[3],
                e[4],
                e[5],
                split,
                pattern
            );
            let mean = e[..6].iter().sum::<f64>() / 6.0;
            let rels = e[..6]
                .iter()
                .map(|x| format!("{:+.3e}", x - mean))
                .collect::<Vec<_>>()
                .join(" ");
            println!("|   ↳ rel to mean | | | {rels} | | | |");
        }
    }

    println!();
    println!("=== TABLE 3: half-integer tower (n_D=1) & double charge (n_D=2), R_int=5.2 ===");
    println!("| grid | n_D | first 16 eigenvalues | groups (size) | widths |");
    println!("| :--- | ---: | :--- | :--- | :--- |");
    let k = 16usize;
    for grid_name in ["D6", "Z3"] {
        let dec = if grid_name == "D6" {
            d6_geometry(8.2, [0.0; 3])
        } else {
            z3_geometry(8.2)
        };
        for n_d in [1.0_f64, 2.0] {
            let (e, n) = spectrum(&dec, N1, n_d, solver).expect("spectrum");
            let _ = n;
            let head = e[..k]
                .iter()
                .map(|x| format!("{x:.5}"))
                .collect::<Vec<_>>()
                .join(", ");
            let gs = groups(&e[..k], 1.0e-6);
            let sizes = gs
                .iter()
                .map(|(_, len)| len.to_string())
                .collect::<Vec<_>>()
                .join("+");
            let widths = gs
                .iter()
                .map(|(start, len)| {
                    let hi = e[start + len - 1];
                    let lo = e[*start];
                    format!("{:.1e}", hi - lo)
                })
                .collect::<Vec<_>>()
                .join(", ");
            println!("| {grid_name} | {n_d:.0} | [{head}] | {sizes} | {widths} |");
        }
    }
}
