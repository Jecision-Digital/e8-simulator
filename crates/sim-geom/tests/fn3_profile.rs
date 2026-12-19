//! FN-3 分段剖析（只量測，不改行為）。
use std::hint::black_box;
use std::time::Instant;

use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_geom::lattice::{
    build_stage1_dec_core_with_scratch, generate_e8_h3_lattice, VoronoiScratch,
};
use sim_geom::D6LatticeEngine;

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

#[test]
#[ignore = "FN-3 profiling: run with --ignored --nocapture"]
fn fn3_profile_breakdown() {
    let knobs = GeomKnobVector {
        window_kind: WindowKind::HardStep,
        ..GeomKnobVector::canonical_hard(7.50)
    };
    let ctx = EvalContext::canonical();
    let engine = D6LatticeEngine::new();
    let reps = 7;
    let w_cut = knobs.effective_perp_cutoff().expect("valid cutoff");
    let r_int = knobs.r_par_cut - 3.0;

    let mut full = Vec::new();
    for _ in 0..reps {
        let mut scratch = VoronoiScratch::new();
        let t = Instant::now();
        black_box(
            engine
                .build_geometry_weights_ready_with_scratch(&knobs, &ctx, &mut scratch)
                .expect("geometry"),
        );
        full.push(t.elapsed().as_secs_f64() * 1e3);
    }

    let mut gen_ms = Vec::new();
    for _ in 0..reps {
        let t = Instant::now();
        black_box(generate_e8_h3_lattice(knobs.r_par_cut, w_cut, ctx.c_perp));
        gen_ms.push(t.elapsed().as_secs_f64() * 1e3);
    }

    let sites = generate_e8_h3_lattice(knobs.r_par_cut, w_cut, ctx.c_perp);
    let points: Vec<[f64; 3]> = sites.iter().map(|s| s.par).collect();
    let r_perp: Vec<f64> = sites
        .iter()
        .map(|s| {
            let d = [
                s.perp[0] - ctx.c_perp[0],
                s.perp[1] - ctx.c_perp[1],
                s.perp[2] - ctx.c_perp[2],
            ];
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        })
        .collect();
    let n_pts = points.len();
    let mut core_ms = Vec::new();
    for _ in 0..reps {
        let mut scratch = VoronoiScratch::new();
        let p = points.clone();
        let rp = r_perp.clone();
        let t = Instant::now();
        black_box(build_stage1_dec_core_with_scratch(
            p,
            rp,
            r_int,
            &mut scratch,
        ));
        core_ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    // 逐段複刻 full 路徑（本配置為 Flat：window_scale=1、internal_norm=|d|）。
    let mut gen2 = Vec::new();
    let mut prep = Vec::new();
    let mut post = Vec::new();
    for _ in 0..reps {
        let t = Instant::now();
        let sites2 = generate_e8_h3_lattice(knobs.r_par_cut, w_cut, ctx.c_perp);
        gen2.push(t.elapsed().as_secs_f64() * 1e3);
        let t = Instant::now();
        let mut pts: Vec<[f64; 3]> = Vec::with_capacity(sites2.len());
        let mut rpv: Vec<f64> = Vec::with_capacity(sites2.len());
        for s in &sites2 {
            pts.push(s.par);
            let d = [
                s.perp[0] - ctx.c_perp[0],
                s.perp[1] - ctx.c_perp[1],
                s.perp[2] - ctx.c_perp[2],
            ];
            rpv.push((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt());
        }
        prep.push(t.elapsed().as_secs_f64() * 1e3);
        let mut scratch = VoronoiScratch::new();
        let t = Instant::now();
        let core = build_stage1_dec_core_with_scratch(pts, rpv, r_int, &mut scratch);
        core_ms.push(t.elapsed().as_secs_f64() * 1e3);
        let t = Instant::now();
        let n_v = core.int_v().len();
        let mut star0 = Vec::with_capacity(n_v);
        let mut diag = Vec::with_capacity(n_v);
        let mut rperp = Vec::with_capacity(n_v);
        for (local, &global) in core.int_v().iter().enumerate() {
            star0.push(core.star0_all()[global]);
            diag.push(core.diag_sum_int()[local]);
            rperp.push(core.r_perp_all()[global]);
        }
        black_box((star0.len(), diag.len(), rperp.len()));
        post.push(t.elapsed().as_secs_f64() * 1e3);
    }
    println!(
        "FN3 sections: generate={:.3} ms | prep(points+r_perp)={:.3} ms | core={:.3} ms | post(star0/diag/rperp)={:.3} ms",
        median(&mut gen2),
        median(&mut prep),
        median(&mut core_ms),
        median(&mut post),
    );

    // 追加：暖機後量 full（新 scratch）與 full（重用 scratch），15 reps，順序對調以排除暖機偏差。
    let mut warm = VoronoiScratch::new();
    let _ = engine.build_geometry_weights_ready_with_scratch(&knobs, &ctx, &mut warm);
    let mut full_new = Vec::new();
    for _ in 0..15 {
        let mut scratch = VoronoiScratch::new();
        let t = Instant::now();
        black_box(
            engine
                .build_geometry_weights_ready_with_scratch(&knobs, &ctx, &mut scratch)
                .expect("g"),
        );
        full_new.push(t.elapsed().as_secs_f64() * 1e3);
    }
    let mut full_reuse = Vec::new();
    let mut scratch = VoronoiScratch::new();
    for _ in 0..15 {
        let t = Instant::now();
        black_box(
            engine
                .build_geometry_weights_ready_with_scratch(&knobs, &ctx, &mut scratch)
                .expect("g"),
        );
        full_reuse.push(t.elapsed().as_secs_f64() * 1e3);
    }

    // q_geom_fast 成本：以 w_cut=0.90 的 8 個視窗（同組）估計每幾何的加權歸約成本。
    {
        use sim_geom::lattice::WindowSpec;
        let s = 1.0_f64;
        let ctx0 = EvalContext::canonical();
        let mut scratch = VoronoiScratch::new();
        let geom = engine
            .build_geometry_weights_ready_with_scratch(&knobs, &ctx0, &mut scratch)
            .expect("geom");
        let wins = [
            WindowSpec {
                kind: WindowKind::HardStep,
                w0: 0.90,
                sigma_w: 0.0,
            },
            WindowSpec {
                kind: WindowKind::SmoothCos2,
                w0: 0.90,
                sigma_w: 0.0,
            },
            WindowSpec {
                kind: WindowKind::SmoothCos4,
                w0: 0.90,
                sigma_w: 0.0,
            },
            WindowSpec {
                kind: WindowKind::SmoothGaussian,
                w0: 0.90,
                sigma_w: 0.20,
            },
            WindowSpec {
                kind: WindowKind::SmoothGaussian,
                w0: 0.90,
                sigma_w: 0.24,
            },
            WindowSpec {
                kind: WindowKind::SmoothGaussian,
                w0: 0.90,
                sigma_w: 0.18,
            },
            WindowSpec {
                kind: WindowKind::SmoothGaussian,
                w0: 0.90,
                sigma_w: 0.16,
            },
            WindowSpec {
                kind: WindowKind::SmoothGaussian,
                w0: 0.90,
                sigma_w: 0.22,
            },
        ];
        let mut v = Vec::new();
        for _ in 0..5 {
            let t = Instant::now();
            for w in &wins {
                black_box(geom.q_geom_fast(*w, s));
            }
            v.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let m = median(&mut v);
        println!(
            "FN3 q_geom: 8 windows on one geometry = {:.3} ms -> x43264 = {:.1} CPU-s",
            m,
            m * 43264.0 / 1000.0
        );
    }
    // 逐尺度（Conformal，正式 Stage 1 路徑）量 full_call，找出主導尺度。
    let n_s = 12usize;
    println!("FN3 per-scale (Conformal, c0=0):");
    let mut acc = 0.0_f64;
    let phi = 1.618_033_988_749_895_f64;
    let ln_phi = phi.ln();
    for j in 0..=n_s {
        let s = (j as f64 * ln_phi / n_s as f64).exp();
        let ctx_s = EvalContext {
            c_perp: [0.0, 0.0, 0.0],
            background: sim_core::params::MetricBackground::Conformal { scale_s: s },
        };
        let mut v = Vec::new();
        for _ in 0..3 {
            let mut scratch = VoronoiScratch::new();
            let t = Instant::now();
            black_box(
                engine
                    .build_geometry_weights_ready_with_scratch(&knobs, &ctx_s, &mut scratch)
                    .expect("geometry"),
            );
            v.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let m = median(&mut v);
        let calls = 104.0 * 32.0;
        acc += m * calls / 1000.0;
        println!(
            "  s[{}]={:.6} full_day={:.3} ms -> {:.1} CPU-s (x{})",
            j,
            s,
            m,
            m * calls / 1000.0,
            calls
        );
    }
    println!(
        "FN3 predicted_total_CPU_s={:.1} (vs measured user 218-240 s)",
        acc
    );
    println!(
        "FN3 full variants: fresh_scratch={:.3} ms | reused_scratch={:.3} ms",
        median(&mut full_new),
        median(&mut full_reuse),
    );
    let full_m = median(&mut full);
    let gen_m = median(&mut gen_ms);
    let core_m = median(&mut core_ms);
    println!(
        "FN3 breakdown: n_pts={} n_calls=43264 | full_call={:.3} ms (x43264 => {:.1} CPU-s) | generate={:.3} ms (=> {:.1} CPU-s) | core={:.3} ms (=> {:.1} CPU-s) | rest={:.3} ms (=> {:.1} CPU-s)",
        n_pts,
        full_m,
        full_m * 43264.0 / 1000.0,
        gen_m,
        gen_m * 43264.0 / 1000.0,
        core_m,
        core_m * 43264.0 / 1000.0,
        (full_m - gen_m - core_m).max(0.0),
        ((full_m - gen_m - core_m).max(0.0)) * 43264.0 / 1000.0,
    );
}
