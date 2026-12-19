//! v0.5.1 sparse benchmark: Zone A CSR / Lanczos / Chebyshev.
//!
//! Part A: C-3 HO4 scalar DEC Hamiltonian on D6 for R_int = 4.5, 9.0, 11.5, 13.5
//!         (r_cut = R_int + 3.0), Lanczos k = 15 block = 6, quadrupole d-split.
//! Part B: 4D real-time Gaussian wavepacket (V ~ 3k), Chebyshev dt = 0.01,
//!         Nt = 256 (128 forward + 128 backward), norm drift and time reversal,
//!         plus a large-step dt = 0.20, Nt = 64 (32 + 32) row that compares
//!         the Lanczos-interval Chebyshev order with the Gershgorin reference.
//!
//! Run:
//!   cargo run --release -p sim-search --example v05_sparse_benchmark --features accel-accelerate

use std::time::Instant;

use sim_fields::sparse::{bessel_j_all, lanczos_lowest_real, ChebyshevPlanReal, CsrReal};
use sim_geom::eigensolver::PureRustSymmetricEigensolver;
use sim_geom::lattice::DecComplex;
use sim_search::suites::common::{d6_geometry, vnorm, Potential};
use sim_search::ComputeBackend;

const MB: f64 = 1024.0 * 1024.0;

fn q1(p: [f64; 3]) -> f64 {
    p[0] * p[1]
}
fn q2(p: [f64; 3]) -> f64 {
    p[1] * p[2]
}
fn q3(p: [f64; 3]) -> f64 {
    p[2] * p[0]
}
fn q4(p: [f64; 3]) -> f64 {
    p[0] * p[0] - p[1] * p[1]
}
fn q5(p: [f64; 3]) -> f64 {
    3.0 * p[2] * p[2] - (p[0] * p[0] + p[1] * p[1])
}

/// Local l=2 quadrupole basis (same five functions as the C-3 analysis).
const QUAD_FUNCS: [fn([f64; 3]) -> f64; 5] = [q1, q2, q3, q4, q5];

/// Projection weights P_2(i) for the first k eigenvectors, using the same
/// Gram-Schmidt basis as sim_search::c3_dwave::projection_weights (scale = 1).
fn quadrupole_weights(dec: &DecComplex, vecs: &[f64], k: usize) -> Vec<f64> {
    let n = dec.vol.len();
    let mut basis: Vec<Vec<f64>> = Vec::with_capacity(QUAD_FUNCS.len());
    for f in QUAD_FUNCS {
        let mut q = vec![0.0f64; n];
        for u in 0..n {
            let p = dec.pos[u];
            let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            q[u] = f(p) * dec.vol[u].sqrt() * (-r2 / 8.0).exp();
        }
        for prev in &basis {
            let dot: f64 = q.iter().zip(prev.iter()).map(|(a, b)| a * b).sum();
            for (qi, pi) in q.iter_mut().zip(prev.iter()) {
                *qi -= dot * pi;
            }
        }
        let norm2: f64 = q.iter().map(|a| a * a).sum();
        if norm2 > 1.0e-24 {
            let inv = 1.0 / norm2.sqrt();
            for qi in &mut q {
                *qi *= inv;
            }
            basis.push(q);
        }
    }
    (0..k)
        .map(|i| {
            basis
                .iter()
                .map(|q| {
                    let mut acc = 0.0f64;
                    for u in 0..n {
                        acc += q[u] * vecs[i * n + u];
                    }
                    acc * acc
                })
                .sum::<f64>()
        })
        .collect()
}

fn ho4_potential(dec: &DecComplex) -> Vec<f64> {
    dec.pos
        .iter()
        .map(|p| Potential::Ho4.value(vnorm(*p)))
        .collect()
}

fn d_split_from_weights(evals: &[f64], weights: &[f64]) -> f64 {
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|&a, &b| weights[b].total_cmp(&weights[a]));
    let take = order.len().min(5);
    let mut energies: Vec<f64> = order[..take].iter().map(|&i| evals[i]).collect();
    energies.sort_by(f64::total_cmp);
    if energies.len() == 5 {
        energies[4] - energies[0]
    } else {
        f64::NAN
    }
}

fn l2(re: &[f64], im: &[f64]) -> f64 {
    re.iter()
        .zip(im.iter())
        .map(|(a, b)| a * a + b * b)
        .sum::<f64>()
        .sqrt()
}

fn l2_diff(re: &[f64], im: &[f64], want_re: &[f64], want_im: &[f64]) -> f64 {
    re.iter()
        .zip(im.iter())
        .zip(want_re.iter().zip(want_im.iter()))
        .map(|((a, b), (c, d))| {
            let dr = a - c;
            let di = b - d;
            dr * dr + di * di
        })
        .sum::<f64>()
        .sqrt()
}

struct WavepacketRow {
    nt: usize,
    dt: f64,
    t_plan: f64,
    t_prop: f64,
    cheb_order: usize,
    gersh_order: usize,
    norm_drift: f64,
    reversal: f64,
}

/// Propagate the normalised Gaussian wavepacket for steps forward and steps
/// backward with the given dt and report the time-reversal diagnostics.
fn run_wavepacket(dec: &DecComplex, csr: &CsrReal, dt: f64, steps: usize) -> WavepacketRow {
    let v = dec.vol.len();
    // Localised Gaussian wavepacket exp(-r^2 / (2 sigma^2)), normalised.
    let sigma = 2.0f64;
    let mut re: Vec<f64> = dec
        .pos
        .iter()
        .map(|p| {
            let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            (-r2 / (2.0 * sigma * sigma)).exp()
        })
        .collect();
    let mut im = vec![0.0f64; v];
    let norm0 = l2(&re, &im);
    for value in &mut re {
        *value /= norm0;
    }
    let initial_re = re.clone();
    let initial_im = im.clone();
    let norm_ref = l2(&initial_re, &initial_im);

    let plan_timer = Instant::now();
    let plan = ChebyshevPlanReal::new(csr, dt, None).expect("forward Chebyshev plan");
    let t_plan = plan_timer.elapsed().as_secs_f64();
    let mut workspace = plan.workspace();
    let reverse = ChebyshevPlanReal::new(csr, -dt, None).expect("reverse Chebyshev plan");

    let prop_timer = Instant::now();
    for _ in 0..steps {
        plan.step(&mut re, &mut im, &mut workspace)
            .expect("forward Chebyshev step");
    }
    for _ in 0..steps {
        reverse
            .step(&mut re, &mut im, &mut workspace)
            .expect("reverse Chebyshev step");
    }
    let t_prop = prop_timer.elapsed().as_secs_f64();

    let final_norm = l2(&re, &im);
    let norm_drift = (final_norm - norm_ref) / norm_ref;
    let reversal = l2_diff(&re, &im, &initial_re, &initial_im);
    let cheb_order = plan.order();
    let (gersh_lo, gersh_hi) = csr.gershgorin_bounds();
    let beta_ref = 0.5 * (gersh_hi - gersh_lo) * dt.abs();
    let gersh_order = bessel_j_all(beta_ref, 1.0e-15).len().saturating_sub(1);
    WavepacketRow {
        nt: 2 * steps,
        dt,
        t_plan,
        t_prop,
        cheb_order,
        gersh_order,
        norm_drift,
        reversal,
    }
}

fn main() {
    let backend = ComputeBackend::select();
    let accel = backend.symmetric();
    let accel_name = accel.descriptor().name;
    let pure = PureRustSymmetricEigensolver::new();
    println!(
        "backend: gemm={} solver={} solver_mode={}",
        backend.backend_meta().gemm,
        accel_name,
        backend.solver_mode().as_str()
    );

    // -------------------------------------------------------------------------
    // Part A: C-3 HO4 d-split across four volumes.
    // -------------------------------------------------------------------------
    println!();
    println!("=== TABLE A: C-3 HO4 D6 scalar DEC Hamiltonian (Lanczos k=15 block=6) ===");
    println!(
        "| R_int | r_cut | V | nnz | mem_MB | t_geom_s | t_solve_s | restarts | max_res | d_split |"
    );
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    let mut t_geom_total = 0.0f64;
    let mut t_solve_total = 0.0f64;
    for r_int in [4.5f64, 9.0, 11.5, 13.5] {
        let r_cut = r_int + 3.0;
        let geom_timer = Instant::now();
        let dec = d6_geometry(r_cut, [0.0; 3]);
        let t_geom = geom_timer.elapsed().as_secs_f64();
        t_geom_total += t_geom;
        let v = dec.vol.len();
        let potential = ho4_potential(&dec);
        let csr = CsrReal::from_dec_scalar(
            &dec.vol,
            &dec.diag_sum,
            &dec.edges,
            &dec.star1,
            &potential,
            None,
        )
        .expect("scalar DEC Hamiltonian");
        let nnz = *csr.row_ptr.last().expect("row_ptr") as usize;
        let mem_mb = (nnz as f64 * 4.0 * 2.0 + nnz as f64 * 8.0) / MB;

        let solve_timer = Instant::now();
        let attempt = lanczos_lowest_real(&csr, 15, 6, 72, 1.0e-9, 200, accel.as_ref(), None);
        let (evals, evecs, restarts, max_res, used_solver) = match attempt {
            Ok((evals, evecs, restarts, max_res)) => (evals, evecs, restarts, max_res, accel_name),
            Err(_) => {
                let fallback = lanczos_lowest_real(&csr, 15, 6, 72, 1.0e-9, 200, &pure, None)
                    .expect("pure-rust Lanczos fallback");
                (
                    fallback.0,
                    fallback.1,
                    fallback.2,
                    fallback.3,
                    "pure-rust-fallback",
                )
            }
        };
        let t_solve = solve_timer.elapsed().as_secs_f64();
        t_solve_total += t_solve;
        let weights = quadrupole_weights(&dec, &evecs, 15);
        let d_split = d_split_from_weights(&evals, &weights);
        println!(
            "| {r_int:.1} | {r_cut:.1} | {v} | {nnz} | {mem_mb:.3} | {t_geom:.3} | {t_solve:.3} | {restarts} | {max_res:.3e} | {d_split:.6e} |"
        );
        if used_solver != accel_name {
            println!("| note | pure-rust fallback used | | | | | | | | |");
        }
    }
    println!("totals: t_geom={t_geom_total:.3}s t_solve={t_solve_total:.3}s");

    // -------------------------------------------------------------------------
    // Part B: 4D real-time Gaussian wavepacket, Chebyshev propagation.
    // -------------------------------------------------------------------------
    let r_cut_wave = 11.9f64; // V = 2927 (~3k) interior vertices.
    let geom_timer = Instant::now();
    let dec = d6_geometry(r_cut_wave, [0.0; 3]);
    let t_geom_b = geom_timer.elapsed().as_secs_f64();
    let v = dec.vol.len();
    let potential = ho4_potential(&dec);
    let csr = CsrReal::from_dec_scalar(
        &dec.vol,
        &dec.diag_sum,
        &dec.edges,
        &dec.star1,
        &potential,
        None,
    )
    .expect("wavepacket Hamiltonian");
    let nnz = *csr.row_ptr.last().expect("row_ptr") as usize;

    println!();
    println!("=== TABLE B: 4D real-time wavepacket (D6, r_cut={r_cut_wave:.2}) ===");
    println!(
        "| V | nnz | t_geom_s | Nt | dt | t_plan_s | t_prop_s | cheb_order_M | gersh_order_ref | norm_drift | time_reversal_err |"
    );
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for (dt, steps) in [(0.01f64, 128usize), (0.20, 32)] {
        let row = run_wavepacket(&dec, &csr, dt, steps);
        println!(
            "| {v} | {nnz} | {t_geom_b:.3} | {} | {:.3} | {:.3} | {:.3} | {} | {} | {:.3e} | {:.3e} |",
            row.nt,
            row.dt,
            row.t_plan,
            row.t_prop,
            row.cheb_order,
            row.gersh_order,
            row.norm_drift,
            row.reversal
        );
    }
    let (gersh_lo, gersh_hi) = csr.gershgorin_bounds();
    let (bound_lo, bound_hi) = csr
        .estimate_spectral_bounds(sim_fields::sparse::SPECTRAL_LANCZOS_STEPS)
        .expect("spectral bounds");
    println!(
        "gershgorin bounds: [{gersh_lo:.6}, {gersh_hi:.6}] (width {:.6}); Lanczos bounds: [{bound_lo:.6}, {bound_hi:.6}] (width {:.6}); cheb_order_M uses the Lanczos interval, gersh_order_ref the Gershgorin interval, both truncated at tol 1e-15",
        gersh_hi - gersh_lo,
        bound_hi - bound_lo
    );
    println!(
        "note: both rows are 128 forward + 128 backward at dt = 0.01 and 32 + 32 at dt = 0.20"
    );
}
