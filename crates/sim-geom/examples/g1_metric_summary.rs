//! G-1 度規刻度摘要：Flat / Diagonal / General 的 DEC 幾何不變量。

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground};
use sim_core::traits::GeometryEngine;
use sim_geom::D6LatticeEngine;

fn main() {
    let knobs = GeomKnobVector::canonical_hard(7.5);
    let cases = [
        ("Flat", MetricBackground::Flat),
        (
            "Conformal(1.15)",
            MetricBackground::Conformal { scale_s: 1.15 },
        ),
        (
            "Diagonal([1,1,1])",
            MetricBackground::Diagonal {
                stretches: [1.0; 3],
            },
        ),
        (
            "Diagonal([1.15;3])",
            MetricBackground::Diagonal {
                stretches: [1.15; 3],
            },
        ),
        (
            "Diagonal([2.0,0.5,1.0])",
            MetricBackground::Diagonal {
                stretches: [2.0, 0.5, 1.0],
            },
        ),
        (
            "General(shear)",
            MetricBackground::General([[1.2, 0.35, -0.15], [0.35, 0.9, 0.2], [-0.15, 0.2, 1.1]]),
        ),
    ];
    println!("| case | V | E | min_star0 | min_star1 | div_err | phys_density |");
    println!("| :--- | ---: | ---: | ---: | ---: | ---: | ---: |");
    for (name, bg) in cases {
        let ctx = EvalContext {
            c_perp: [0.0; 3],
            background: bg,
        };
        match D6LatticeEngine::new().build_geometry(&knobs, &ctx) {
            Ok(snap) => {
                let v = snap.coords_par.len();
                let e = snap.star1.len();
                let min0 = snap.star0.iter().cloned().fold(f64::INFINITY, f64::min);
                let min1 = snap.star1.iter().cloned().fold(f64::INFINITY, f64::min);
                let sum0: f64 = snap.star0.iter().sum();
                println!(
                    "| {name} | {v} | {e} | {min0:.4e} | {min1:.4e} | {:.3e} | {:.6} |",
                    snap.voronoi_divergence_error(),
                    v as f64 / sum0
                );
            }
            Err(err) => println!("| {name} | ERR {err:?} | | | | | |"),
        }
    }
}
