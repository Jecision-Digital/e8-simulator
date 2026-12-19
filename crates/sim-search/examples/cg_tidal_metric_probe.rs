//! G-1/G-2：度規刻度摘要＋弱潮汐重力波探針。

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground};
use sim_core::traits::GeometryEngine;
use sim_geom::D6LatticeEngine;
use sim_search::cg_metric_probe::{adaptive_d6, fixed_d6, stretches_for_eps, z3_d6};

const R_CUT: f64 = 8.2;

fn main() {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();

    println!("=== TABLE 1: G-1 metric ruler summary (R_int=4.5) ===");
    println!("| case | V | E | min_star0 | min_star1 | div_err | phys_density |");
    println!("| :--- | ---: | ---: | ---: | ---: | ---: | ---: |");
    let cases = [
        ("Flat", MetricBackground::Flat),
        (
            "Conformal(1.15)",
            MetricBackground::Conformal { scale_s: 1.15 },
        ),
        (
            "Diagonal([1.15;3])",
            MetricBackground::Diagonal {
                stretches: [1.15; 3],
            },
        ),
        (
            "Diagonal([2,0.5,1])",
            MetricBackground::Diagonal {
                stretches: [2.0, 0.5, 1.0],
            },
        ),
        (
            "General(shear)",
            MetricBackground::General([[1.2, 0.35, -0.15], [0.35, 0.9, 0.2], [-0.15, 0.2, 1.1]]),
        ),
    ];
    let knobs = GeomKnobVector::canonical_hard(7.5);
    for (name, bg) in cases {
        let ctx = EvalContext {
            c_perp: [0.0; 3],
            background: bg,
        };
        let snap = D6LatticeEngine::new()
            .build_geometry(&knobs, &ctx)
            .expect("geometry");
        let v = snap.vertex_count();
        let e = snap.star1.len();
        let min0 = snap.star0.iter().cloned().fold(f64::INFINITY, f64::min);
        let min1 = snap.star1.iter().cloned().fold(f64::INFINITY, f64::min);
        let sum0: f64 = snap.star0.iter().sum();
        println!(
            "| {name} | {v} | {e} | {min0:.4e} | {min1:.4e} | {:.2e} | {:.4} |",
            snap.voronoi_divergence_error(),
            v as f64 / sum0
        );
    }

    println!();
    println!("=== TABLE 2: G-2 tidal d-wave splitting (R_int=5.2, D6 vs Z3) ===");
    println!("| eps | D6-fixed d_split | D6-fixed / eps | D6-adaptive V | D6-adaptive d_split | Z3 d_split | Z3 / eps |");
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for &eps in &[0.0_f64, 1.0e-6, 1.0e-5, 1.0e-4, 1.0e-3, 1.0e-2] {
        let st = stretches_for_eps(eps);
        let (fixed, _, _) = fixed_d6(R_CUT, st, solver.as_ref()).expect("fixed d6");
        let (adaptive, v_adaptive) = adaptive_d6(R_CUT, st, solver.as_ref()).expect("adaptive d6");
        let (z3, _) = z3_d6(R_CUT, st, solver.as_ref()).expect("z3 d6");
        let denom = eps.max(1.0e-300);
        println!(
            "| {eps:.0e} | {fixed:.6e} | {:.6e} | {v_adaptive} | {adaptive:.6e} | {z3:.6e} | {:.6e} |",
            fixed / denom,
            z3 / denom
        );
    }
}
