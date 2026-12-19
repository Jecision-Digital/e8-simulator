//! E8SIM-14B G1：扁平零配置 Voronoi 裁切器（改動 B/C）逐位元等價鎖。
//!
//! 1. 對多組 (w0, 視窗形態, scale_s, c_perp) 比對
//!    «build_stage1_dec_core»（扁平裁切＋3D 網格兩段式查詢）與
//!    «build_full_dec_complex_weighted»（原版 ConvexPoly 路徑）的
//!    star0 / diag_sum / diag_sum_weighted / max_div_err：全部 to_bits() 相等。
//! 2. 刻意構造低密度大細胞（間距 2.0 與 3.0 的立方格點雲），強制兩段式查詢的
//!    第二段回退真的執行（fallback_count > 0）且結果逐位元一致。
//! 3. engine 的單次走訪 «q_and_mean_diag» / «q_geom_fast» 與既有慢路徑
//!    «q_geom» / «mean_diag_over_vol» 逐位元相同。

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground, WindowKind};
use sim_core::traits::GeometryEngine;
use sim_geom::engine::{Stage1Geometry, CANONICAL_INTERIOR_BUFFER};
use sim_geom::lattice::{
    build_full_dec_complex_weighted, generate_e8_h3_lattice, VoronoiScratch, WindowSpec,
};
use sim_geom::D6LatticeEngine;

const PHI: f64 = 1.618_033_988_749_895;

fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|v| v.to_bits()).collect()
}

fn norm(d: [f64; 3]) -> f64 {
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

fn knob(w0: f64, sigma_w: f64, kind: WindowKind) -> GeomKnobVector {
    GeomKnobVector {
        w0,
        sigma_w,
        kappa_perp: 0.0,
        window_kind: kind,
        a_tau: 1.2591,
        r_par_cut: 7.50,
    }
}

/// 與 engine 完全同式的點雲 + 每點（含外殼）物理內空間半徑（正典排序前）。
fn points_and_r_perp(knobs: &GeomKnobVector, ctx: &EvalContext) -> (Vec<[f64; 3]>, Vec<f64>) {
    let w_cut = knobs.effective_perp_cutoff().expect("valid cutoff");
    let scale = match ctx.background {
        MetricBackground::Conformal { scale_s } => scale_s,
        _ => 1.0,
    };
    let sites = generate_e8_h3_lattice(knobs.r_par_cut, w_cut * scale, ctx.c_perp);
    let mut points = Vec::with_capacity(sites.len());
    let mut r_perp = Vec::with_capacity(sites.len());
    for site in &sites {
        points.push(site.par);
        let d = [
            site.perp[0] - ctx.c_perp[0],
            site.perp[1] - ctx.c_perp[1],
            site.perp[2] - ctx.c_perp[2],
        ];
        r_perp.push(norm(d) / scale);
    }
    (points, r_perp)
}

fn window_of(knobs: &GeomKnobVector) -> WindowSpec {
    WindowSpec {
        kind: knobs.window_kind,
        w0: knobs.w0,
        sigma_w: knobs.sigma_w,
    }
}

/// 單一 (knobs, ctx) 的兩路徑逐位元比對；回傳 (內域點數, fallback_count)。
fn assert_core_matches_full(knobs: &GeomKnobVector, ctx: &EvalContext) -> (usize, usize) {
    let (points, r_perp) = points_and_r_perp(knobs, ctx);
    let r_int = knobs.r_par_cut - CANONICAL_INTERIOR_BUFFER;
    let window = window_of(knobs);
    let full = build_full_dec_complex_weighted(points.clone(), r_perp.clone(), r_int, window);
    let mut scratch = VoronoiScratch::new();
    let core =
        sim_geom::lattice::build_stage1_dec_core_with_scratch(points, r_perp, r_int, &mut scratch);
    assert_eq!(
        core.points(),
        full.points.as_slice(),
        "canonical point order must match"
    );
    assert_eq!(core.int_v(), full.int_v.as_slice(), "int_v must match");
    assert_eq!(
        bits(core.star0_all()),
        bits(&full.star0),
        "star0 must be bitwise equal (w0 = {})",
        knobs.w0
    );
    assert_eq!(
        bits(core.diag_sum_int()),
        bits(&full.diag_sum),
        "diag_sum must be bitwise equal (w0 = {})",
        knobs.w0
    );
    let weighted = core.diag_sum_weighted(window);
    assert_eq!(
        bits(&weighted),
        bits(full.diag_sum_weighted.as_deref().expect("weighted path")),
        "diag_sum_weighted must be bitwise equal (w0 = {})",
        knobs.w0
    );
    assert_eq!(
        core.max_div_err().to_bits(),
        full.max_div_err.to_bits(),
        "max_div_err must be bitwise equal"
    );
    (core.int_v().len(), core.fallback_count())
}

#[test]
fn flat_stage1_core_matches_full_complex_bitwise() {
    let cases: [(f64, f64, WindowKind, f64, [f64; 3]); 8] = [
        (0.80, 0.0, WindowKind::HardStep, 1.0, [0.0, 0.0, 0.0]),
        (0.866, 0.0, WindowKind::HardStep, PHI, [0.0, 0.0, 0.0]),
        (0.95, 0.0, WindowKind::HardStep, 1.0, [0.137, -0.211, 0.0]),
        (0.80, 0.0, WindowKind::SmoothCos2, 1.0, [0.0, 0.0, 0.0]),
        (0.866, 0.0, WindowKind::SmoothCos4, PHI, [0.3, -0.2, 0.1]),
        (0.95, 0.0, WindowKind::SmoothCos2, PHI, [-0.42, 0.11, 0.25]),
        (0.65, 0.20, WindowKind::SmoothGaussian, 1.0, [0.0, 0.0, 0.0]),
        (
            0.80,
            0.15,
            WindowKind::SmoothGaussian,
            PHI,
            [0.2, 0.3, -0.1],
        ),
    ];
    for (w0, sigma_w, kind, scale_s, c_perp) in cases {
        let knobs = knob(w0, sigma_w, kind);
        let ctx = EvalContext {
            c_perp,
            background: MetricBackground::Conformal { scale_s },
        };
        let (vertices, fallback) = assert_core_matches_full(&knobs, &ctx);
        assert!(vertices > 0, "case must have interior vertices");
        // 正典腔體的 3x3x3 第一段已足夠（fallback 可為 0）；回退分支由下方
        // 低密度大細胞測試強制覆蓋。此處只記錄觀測值供證據表使用。
        println!("canonical case w0={w0} kind={kind:?} scale={scale_s}: vertices={vertices}, fallback={fallback}");
    }
}

/// 低密度大細胞：立方格點雲（間距 2.0）→ 格子體對角半徑 sqrt(3) => 4 r2 = 12 >= R1_SQ。
#[test]
fn large_cell_two_stage_fallback_matches_bitwise() {
    for spacing in [2.0_f64, 3.0_f64] {
        let lim = 3i32;
        let mut points: Vec<[f64; 3]> = Vec::new();
        for ix in -lim..=lim {
            for iy in -lim..=lim {
                for iz in -lim..=lim {
                    points.push([
                        spacing * ix as f64,
                        spacing * iy as f64,
                        spacing * iz as f64,
                    ]);
                }
            }
        }
        let n = points.len();
        let r_perp = vec![0.0_f64; n];
        let r_int = if spacing < 2.5 { 4.1 } else { 4.5 };
        let window = WindowSpec {
            kind: WindowKind::SmoothCos4,
            w0: 0.80,
            sigma_w: 0.0,
        };
        let full = build_full_dec_complex_weighted(points.clone(), r_perp.clone(), r_int, window);
        let mut scratch = VoronoiScratch::new();
        let core = sim_geom::lattice::build_stage1_dec_core_with_scratch(
            points,
            r_perp,
            r_int,
            &mut scratch,
        );
        assert!(
            !core.int_v().is_empty(),
            "sparse lattice must have interior"
        );
        assert!(
            core.fallback_count() > 0,
            "large-cell case (spacing {spacing}) must trigger stage-2 fallback, got {}",
            core.fallback_count()
        );
        if spacing < 2.5 {
            assert!(
                core.fast_skip_count() > 0,
                "large-cell case (spacing {spacing}) must exercise the !any_outside early return"
            );
        }
        assert_eq!(
            bits(core.star0_all()),
            bits(&full.star0),
            "sparse star0 must be bitwise equal (spacing {spacing})"
        );
        assert_eq!(
            bits(core.diag_sum_int()),
            bits(&full.diag_sum),
            "sparse diag_sum must be bitwise equal (spacing {spacing})"
        );
        assert_eq!(
            bits(&core.diag_sum_weighted(window)),
            bits(full.diag_sum_weighted.as_deref().expect("weighted path")),
            "sparse diag_sum_weighted must be bitwise equal (spacing {spacing})"
        );
        assert_eq!(
            core.max_div_err().to_bits(),
            full.max_div_err.to_bits(),
            "sparse max_div_err must be bitwise equal (spacing {spacing})"
        );
    }
}

fn assert_fast_q_matches_slow(geometry: &Stage1Geometry, scale_s: f64) {
    let windows = [
        WindowSpec {
            kind: WindowKind::HardStep,
            w0: 0.80,
            sigma_w: 0.0,
        },
        WindowSpec {
            kind: WindowKind::SmoothCos2,
            w0: 0.866,
            sigma_w: 0.0,
        },
        WindowSpec {
            kind: WindowKind::SmoothCos4,
            w0: 0.95,
            sigma_w: 0.0,
        },
        WindowSpec {
            kind: WindowKind::SmoothGaussian,
            w0: 0.80,
            sigma_w: 0.15,
        },
    ];
    for window in windows {
        let slow_q = geometry.q_geom(window, scale_s).expect("slow q");
        let fast_q = geometry.q_geom_fast(window, scale_s).expect("fast q");
        assert_eq!(
            slow_q.to_bits(),
            fast_q.to_bits(),
            "q_geom_fast must be bitwise equal to q_geom"
        );
        let slow_ud = geometry
            .mean_diag_over_vol(window, scale_s)
            .expect("slow ud");
        let (fast_q2, fast_ud) = geometry
            .q_and_mean_diag(window, scale_s)
            .expect("combined q/ud");
        assert_eq!(fast_q2.to_bits(), slow_q.to_bits(), "combined q drift");
        assert_eq!(fast_ud.to_bits(), slow_ud.to_bits(), "combined ud drift");
    }
}

#[test]
fn engine_fast_q_matches_slow_paths_bitwise() {
    let engine = D6LatticeEngine::new();
    let cases = [
        (knob(0.80, 0.0, WindowKind::HardStep), 1.0, [0.0, 0.0, 0.0]),
        (
            knob(0.866, 0.0, WindowKind::SmoothCos4),
            PHI,
            [0.31, -0.17, 0.09],
        ),
        (
            knob(0.80, 0.15, WindowKind::SmoothGaussian),
            1.0,
            [0.0, 0.0, 0.0],
        ),
    ];
    for (knobs, scale_s, c_perp) in cases {
        let ctx = EvalContext {
            c_perp,
            background: MetricBackground::Conformal { scale_s },
        };
        let geometry = engine
            .build_geometry_weights_ready(&knobs, &ctx)
            .expect("weights-ready geometry");
        assert!(geometry.vertex_count() > 0);
        assert_fast_q_matches_slow(&geometry, scale_s);
        // 對照完整快照（原版 ConvexPoly 路徑）的 star0 / diag_sum / div_err。
        let snapshot = engine.build_geometry(&knobs, &ctx).expect("full snapshot");
        assert_eq!(
            bits(geometry.star0()),
            bits(&snapshot.star0),
            "star0 must match full snapshot"
        );
        assert_eq!(
            bits(geometry.diag_sum()),
            bits(&snapshot.diag_sum),
            "diag_sum must match full snapshot"
        );
        assert_eq!(
            geometry.voronoi_divergence_error().to_bits(),
            snapshot.voronoi_divergence_error().to_bits(),
            "voronoi div err must match full snapshot"
        );
        assert_eq!(
            bits(&geometry.diag_sum_weighted(window_of(&knobs))),
            bits(&snapshot.diag_sum_weighted),
            "diag_sum_weighted must match full snapshot"
        );
    }
}
