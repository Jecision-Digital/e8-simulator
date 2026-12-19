//! G-1 度規刻度：SPD 分解（Lock 1/2 數學）＋ engine 物理 Voronoi 四道鎖。

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground};
use sim_core::traits::{GeomError, GeometryEngine, SymmetricEigensolver};
use sim_geom::eigensolver::PureRustSymmetricEigensolver;
use sim_geom::engine::{metric_sqrt_diagonal, metric_sqrt_general, MetricSqrt};
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};

fn matmul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

fn max_abs_mat(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> f64 {
    let mut m = 0.0_f64;
    for i in 0..3 {
        for j in 0..3 {
            m = m.max((a[i][j] - b[i][j]).abs());
        }
    }
    m
}

fn max_sq_err(m: &MetricSqrt, g: &[[f64; 3]; 3]) -> f64 {
    max_abs_mat(&matmul(&m.s, &m.s), g)
}

#[test]
fn lock1_spd_sqrt_math() {
    for s in [1.15_f64, 1.618_033_988_749_895] {
        let diag = metric_sqrt_diagonal([s; 3]).expect("diag ok");
        let g = [[s * s, 0.0, 0.0], [0.0, s * s, 0.0], [0.0, 0.0, s * s]];
        let gen = metric_sqrt_general(g).expect("general ok");
        assert!((diag.det - s * s * s).abs() < 1.0e-13);
        assert!((gen.det - s * s * s).abs() < 1.0e-13);
        assert!(max_abs_mat(&diag.s, &gen.s) < 1.0e-13);
        assert!(max_abs_mat(&diag.s_inv, &gen.s_inv) < 1.0e-13);
        assert!(max_sq_err(&gen, &g) < 1.0e-13);
    }
}

#[test]
fn lock2_spd_sqrt_shear() {
    let g = [[1.2, 0.35, -0.15], [0.35, 0.9, 0.2], [-0.15, 0.2, 1.1]];
    let m = metric_sqrt_general(g).expect("shear ok");
    assert!(max_sq_err(&m, &g) < 1.0e-12);
    let inv = matmul(&m.s, &m.s_inv);
    let ident = [[1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    assert!(max_abs_mat(&inv, &ident) < 1.0e-12);
    let stretch = metric_sqrt_diagonal([2.0, 0.5, 1.0]).expect("stretch ok");
    let gg = [[4.0_f64, 0.0, 0.0], [0.0, 0.25, 0.0], [0.0, 0.0, 1.0]];
    assert!(max_sq_err(&stretch, &gg) < 1.0e-13);
}

#[test]
fn lock4_invalid_metrics_rejected() {
    let bad_matrices = [
        [[1.0_f64, 0.1, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
        [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]],
        [[f64::NAN, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ];
    for g in bad_matrices {
        assert_eq!(
            metric_sqrt_general(g).unwrap_err(),
            GeomError::InvalidScaleFactor
        );
    }
    for s in [
        [1.0_f64, 0.0, 1.0],
        [-1.0, 1.0, 1.0],
        [f64::INFINITY, 1.0, 1.0],
    ] {
        assert_eq!(
            metric_sqrt_diagonal(s).unwrap_err(),
            GeomError::InvalidScaleFactor
        );
    }
    // engine 層：非法度規一律 InvalidScaleFactor。
    let engine = D6LatticeEngine::new();
    let knobs = GeomKnobVector::canonical_hard(7.5);
    let bad = [
        MetricBackground::Diagonal {
            stretches: [0.0, 1.0, 1.0],
        },
        MetricBackground::Diagonal {
            stretches: [f64::NAN, 1.0, 1.0],
        },
        MetricBackground::General([[1.0, 0.2, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        MetricBackground::General([[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        MetricBackground::General([[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]]),
    ];
    for bg in bad {
        let ctx = EvalContext {
            c_perp: [0.0; 3],
            background: bg,
        };
        assert_eq!(
            engine.build_geometry(&knobs, &ctx).unwrap_err(),
            GeomError::InvalidScaleFactor
        );
    }
}

fn snapshot(bg: MetricBackground, r_cut: f64) -> DecMeshSnapshot {
    let knobs = GeomKnobVector::canonical_hard(r_cut);
    let ctx = EvalContext {
        c_perp: [0.0; 3],
        background: bg,
    };
    D6LatticeEngine::new()
        .build_geometry(&knobs, &ctx)
        .expect("geometry")
}

fn sort_f64(v: &[f64]) -> Vec<f64> {
    let mut x = v.to_vec();
    x.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    x
}

fn max_diff(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y).abs())
        .fold(0.0_f64, f64::max)
}

fn max_coord_diff(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut m = 0.0_f64;
    for (p, q) in a.iter().zip(b.iter()) {
        for k in 0..3 {
            m = m.max((p[k] - q[k]).abs());
        }
    }
    m
}

fn sorted_coords(v: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let mut x = v.to_vec();
    x.sort_by(|a, b| {
        a[0].partial_cmp(&b[0])
            .unwrap_or(core::cmp::Ordering::Equal)
            .then(
                a[1].partial_cmp(&b[1])
                    .unwrap_or(core::cmp::Ordering::Equal),
            )
            .then(
                a[2].partial_cmp(&b[2])
                    .unwrap_or(core::cmp::Ordering::Equal),
            )
    });
    x
}

#[test]
fn lock1_engine_isotropic_consistency() {
    let flat = snapshot(MetricBackground::Flat, 7.5);
    let unit = snapshot(
        MetricBackground::Diagonal {
            stretches: [1.0; 3],
        },
        7.5,
    );
    assert_eq!(flat.vertex_count(), unit.vertex_count());
    assert!(
        max_coord_diff(
            &sorted_coords(&flat.coords_par),
            &sorted_coords(&unit.coords_par)
        ) < 1.0e-13
    );
    assert!(max_diff(&sort_f64(&flat.star0), &sort_f64(&unit.star0)) < 1.0e-13);
    assert!(max_diff(&sort_f64(&flat.star1), &sort_f64(&unit.star1)) < 1.0e-13);
    assert!(max_diff(&sort_f64(&flat.diag_sum), &sort_f64(&unit.diag_sum)) < 1.0e-13);

    for s in [1.15_f64, 1.618_033_988_749_895] {
        let diag = snapshot(MetricBackground::Diagonal { stretches: [s; 3] }, 7.5);
        let g = [[s * s, 0.0, 0.0], [0.0, s * s, 0.0], [0.0, 0.0, s * s]];
        let gen = snapshot(MetricBackground::General(g), 7.5);
        assert_eq!(diag.vertex_count(), gen.vertex_count());
        assert!(
            max_coord_diff(
                &sorted_coords(&diag.coords_par),
                &sorted_coords(&gen.coords_par)
            ) < 1.0e-13
        );
        assert!(max_diff(&sort_f64(&diag.star0), &sort_f64(&gen.star0)) < 1.0e-13);
        assert!(max_diff(&sort_f64(&diag.star1), &sort_f64(&gen.star1)) < 1.0e-13);
        assert!(max_diff(&sort_f64(&diag.star2), &sort_f64(&gen.star2)) < 1.0e-13);
        assert!(max_diff(&sort_f64(&diag.diag_sum), &sort_f64(&gen.diag_sum)) < 1.0e-13);

        let conf = snapshot(MetricBackground::Conformal { scale_s: s }, 7.5);
        assert_eq!(diag.vertex_count(), conf.vertex_count());
        // Diagonal 為 proper 單位：coords = conf.coords/s、star0 = conf/s^3、star1 = conf/s、star2 = conf*s。
        let conf_coords = conf
            .coords_par
            .iter()
            .map(|p| [p[0] / s, p[1] / s, p[2] / s])
            .collect::<Vec<_>>();
        assert!(
            max_coord_diff(
                &sorted_coords(&diag.coords_par),
                &sorted_coords(&conf_coords)
            ) < 1.0e-13
        );
        let conf0 = conf
            .star0
            .iter()
            .map(|v| v / (s * s * s))
            .collect::<Vec<_>>();
        assert!(max_diff(&sort_f64(&diag.star0), &sort_f64(&conf0)) < 1.0e-13);
        let conf1 = conf.star1.iter().map(|v| v / s).collect::<Vec<_>>();
        assert!(max_diff(&sort_f64(&diag.star1), &sort_f64(&conf1)) < 1.0e-13);
        let conf2 = conf.star2.iter().map(|v| v * s).collect::<Vec<_>>();
        assert!(max_diff(&sort_f64(&diag.star2), &sort_f64(&conf2)) < 1.0e-13);
        let confd = conf.diag_sum.iter().map(|v| v / s).collect::<Vec<_>>();
        assert!(max_diff(&sort_f64(&diag.diag_sum), &sort_f64(&confd)) < 1.0e-13);
        assert!(
            max_diff(
                &sort_f64(&diag.window_weight),
                &sort_f64(&conf.window_weight)
            ) < 1.0e-13
        );

        if s > 1.5 {
            // Pisot 單位：Diagonal(phi) 與 Flat 逐項相等（proper 單位）。
            let conf_diag = snapshot(MetricBackground::Diagonal { stretches: [s; 3] }, 7.5);
            assert_eq!(flat.vertex_count(), conf_diag.vertex_count());
            assert!(
                max_coord_diff(
                    &sorted_coords(&flat.coords_par),
                    &sorted_coords(&conf_diag.coords_par)
                ) < 1.0e-13
            );
            assert!(max_diff(&sort_f64(&flat.diag_sum), &sort_f64(&conf_diag.diag_sum)) < 1.0e-13);
            assert!(max_diff(&sort_f64(&flat.star0), &sort_f64(&conf_diag.star0)) < 1.0e-13);
            assert!(max_diff(&sort_f64(&flat.star1), &sort_f64(&conf_diag.star1)) < 1.0e-13);
            assert!(max_diff(&sort_f64(&flat.star2), &sort_f64(&conf_diag.star2)) < 1.0e-13);
        }
    }
}

#[test]
fn lock2_engine_anisotropic_valid() {
    for bg in [
        MetricBackground::Diagonal {
            stretches: [2.0, 0.5, 1.0],
        },
        MetricBackground::General([[1.2, 0.35, -0.15], [0.35, 0.9, 0.2], [-0.15, 0.2, 1.1]]),
    ] {
        let snap = snapshot(bg, 7.5);
        let v = snap.vertex_count();
        assert!((340..=420).contains(&v), "V = {v}");
        assert!(snap.star0.iter().all(|x| *x > 0.4));
        assert!(snap.star1.iter().all(|x| *x > 0.0));
        assert!(snap.star2.iter().all(|x| *x > 0.0));
        assert!(snap.voronoi_divergence_error() < 1.0e-14);
        let sum0: f64 = snap.star0.iter().sum();
        let density = v as f64 / sum0;
        assert!((0.95..=1.05).contains(&density), "density = {density}");
    }
}

fn cyclic_rot(g: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    // R = [[0,1,0],[0,0,1],[1,0,0]]；g' = R g R^T。
    let r = [[0.0_f64, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];
    matmul(
        &matmul(&r, g),
        &[
            [r[0][0], r[1][0], r[2][0]],
            [r[0][1], r[1][1], r[2][1]],
            [r[0][2], r[1][2], r[2][2]],
        ],
    )
}

fn laplacian_spectrum(snap: &DecMeshSnapshot) -> Vec<f64> {
    let n = snap.vertex_count();
    let mut l = vec![0.0_f64; n * n];
    for eid in 0..snap.star1.len() {
        let u = snap.edge_u[eid] as usize;
        let v = snap.edge_v[eid] as usize;
        let w = snap.star1[eid] / (snap.star0[u] * snap.star0[v]).sqrt();
        l[u * n + u] += snap.star1[eid] / snap.star0[u];
        l[v * n + v] += snap.star1[eid] / snap.star0[v];
        l[u * n + v] -= w;
        l[v * n + u] -= w;
    }
    let solver = PureRustSymmetricEigensolver::new();
    solver
        .solve_real_symmetric(n, &l)
        .expect("laplacian spectrum")
        .0
}

#[test]
fn lock3_engine_rotation_covariance() {
    let g = [[1.0_f64, 0.2, -0.1], [0.2, 0.9, 0.15], [-0.1, 0.15, 1.1]];
    let a = snapshot(MetricBackground::General(g), 7.5);
    let b = snapshot(MetricBackground::General(cyclic_rot(&g)), 7.5);
    let vol_a: f64 = a.star0.iter().sum();
    let vol_b: f64 = b.star0.iter().sum();
    assert!(
        (vol_a - vol_b).abs() / vol_a < 1.0e-13,
        "volume {vol_a} vs {vol_b}"
    );
    let spec_a = laplacian_spectrum(&a);
    let spec_b = laplacian_spectrum(&b);
    assert!(max_diff(&sort_f64(&spec_a), &sort_f64(&spec_b)) < 1.0e-13);
}
