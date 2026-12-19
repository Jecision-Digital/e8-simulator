//! v0.7-W1：`sim_geom::regge` 六道黃金回歸鎖。
//!
//! 1. 正／直角／極扁四面體解析值與退化拒絕；
//! 2. 隨機非同對稱四面體 Schläfli 恆等式與 `d_theta_ds` 有限差分；
//! 3. 5-cell `S^3` 精確虧角與純 EH 梯度；
//! 4. 平直 `D6`／`Z^3` 流形、歐拉特徵數、對偶體積守恆、深層 Schläfli 與共形縮放；
//! 5. 四項全開解析梯度 vs 有限差分（逐分量與方向導數）；
//! 6. `R^2` 通道治癒 GHP 共形無界性。

use sim_geom::regge::{
    evaluate_action, evaluate_action_and_gradient, simplex_geom, simplex_geom_and_derivs,
    ReggeActionParams, ReggeError, SimplicialComplex,
};
use std::f64::consts::PI;

fn lcg(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    ((*state >> 11) as f64) / ((1u64 << 53) as f64)
}

fn perturbed(base: &[f64], seed: u64, amp: f64) -> Vec<f64> {
    let mut state = seed;
    base.iter()
        .map(|&x| x + amp * (2.0 * lcg(&mut state) - 1.0))
        .collect()
}

fn kahan_sum(values: &[f64]) -> f64 {
    let mut sum = 0.0;
    let mut comp = 0.0;
    for &value in values {
        let y = value - comp;
        let t = sum + y;
        comp = (t - sum) - y;
        sum = t;
    }
    sum
}

fn eh_only(kappa: f64) -> ReggeActionParams {
    ReggeActionParams {
        kappa_eh: kappa,
        gamma_r2: 0.0,
        lambda_vol: 0.0,
        mu_barrier: 0.0,
    }
}

fn r2_only(gamma: f64) -> ReggeActionParams {
    ReggeActionParams {
        kappa_eh: 0.0,
        gamma_r2: gamma,
        lambda_vol: 0.0,
        mu_barrier: 0.0,
    }
}

fn full(kappa: f64, gamma: f64, lambda: f64, mu: f64) -> ReggeActionParams {
    ReggeActionParams {
        kappa_eh: kappa,
        gamma_r2: gamma,
        lambda_vol: lambda,
        mu_barrier: mu,
    }
}

#[test]
fn lock1_regular_tetrahedron_and_right_tetrahedron_exact() {
    let l = 1.3_f64;
    let s = [l * l; 6];
    let (geom, _) = simplex_geom_and_derivs(s).expect("regular tetrahedron");
    let volume_exact = 2.0_f64.sqrt() / 12.0 * l.powi(3);
    assert!((geom.volume - volume_exact).abs() < 1e-14);
    let area_exact = 3.0_f64.sqrt() / 4.0 * l * l;
    for area in geom.face_areas {
        assert!((area - area_exact).abs() < 1e-14);
    }
    let theta = (1.0_f64 / 3.0).acos();
    for d in geom.dihedrals {
        assert!((d - theta).abs() < 1e-14);
    }

    // 直角四面體（原點與三條單位軸）：V = 1/6，三軸邊 pi/2、三斜邊 arccos(1/sqrt3)。
    let right = [1.0, 1.0, 1.0, 2.0, 2.0, 2.0];
    let rg = simplex_geom(right).expect("right tetrahedron");
    assert!((rg.volume - 1.0 / 6.0).abs() < 1e-14);
    assert!((rg.face_areas[0] - 3.0_f64.sqrt() / 2.0).abs() < 1e-14);
    for area in &rg.face_areas[1..] {
        assert!((area - 0.5).abs() < 1e-14);
    }
    for d in &rg.dihedrals[0..3] {
        assert!((d - PI / 2.0).abs() < 1e-14);
    }
    let skew = (1.0_f64 / 3.0).sqrt().acos();
    for d in &rg.dihedrals[3..6] {
        assert!((d - skew).abs() < 1e-14);
    }

    // 極扁但合法（底邊平方 2.97 < 3 之臨界值，G 仍嚴格正定）＋極尖：驗證 sin^2 + cos^2 = 1。
    for flat_s in [
        [1.0, 1.0, 1.0, 2.97, 2.97, 2.97],
        [0.01, 1.0, 1.0, 1.0, 1.0, 1.0],
    ] {
        let fg = simplex_geom(flat_s).expect("near-degenerate but valid");
        for k in 0..6 {
            let (i, j) = match k {
                0 => (2, 3),
                1 => (1, 3),
                2 => (1, 2),
                3 => (0, 3),
                4 => (0, 2),
                _ => (0, 1),
            };
            let m = &fg.face_gram_m;
            let cos_t = -m[i][j] / (m[i][i] * m[j][j]).sqrt();
            let sin_t = (flat_s[k] / (fg.det_g * m[i][i] * m[j][j])).sqrt();
            assert!((sin_t * sin_t + cos_t * cos_t - 1.0).abs() < 1e-14);
            let theta = sin_t.atan2(cos_t);
            assert!((fg.dihedrals[k] - theta).abs() < 1e-14);
        }
    }

    // 壓扁退化：|e3| = 2 使 G11 主導子式歸零。
    let squashed = [1.0, 1.0, 1.0, 4.0, 4.0, 4.0];
    let err = simplex_geom(squashed).expect_err("squashed must be rejected");
    assert!(matches!(err, ReggeError::DegenerateSimplex { .. }));
}

#[test]
fn lock2_schlafli_identity_random_perturbed_tetrahedra() {
    // 以正四面體（s = 1）為基準做 ±15% 非對稱邊長擾動：保證良態（det ~ O(0.1) 以上、
    // 內角遠離 0/pi），使 Schläfli 的相消誤差維持在數個 ulp 等級。
    let mut state = 0x5EED_F00D_u64;
    for _ in 0..20 {
        let mut s = [1.0_f64; 6];
        for v in &mut s {
            *v = 1.0 + 0.15 * (2.0 * lcg(&mut state) - 1.0);
        }
        let (_, derivs) = simplex_geom_and_derivs(s).expect("random simplex");
        let mut schlafli = [0.0_f64; 6];
        for (len, row) in s.iter().zip(derivs.d_theta_ds.iter()) {
            let len = len.sqrt();
            for (slot, &deriv) in schlafli.iter_mut().zip(row.iter()) {
                *slot += len * deriv;
            }
        }
        for (m, value) in schlafli.iter().enumerate() {
            assert!(value.abs() < 1e-13, "schlafli m={m}: {value:e}");
        }
        // 五點差分（截斷 O(h^4)，避免中心差分的 h^2 截斷逼近 1e-8 門檻）。
        let h = 1e-6;
        for m in 0..6 {
            let shifted = |t: f64| {
                let mut point = s;
                point[m] += t;
                simplex_geom(point).expect("shifted simplex")
            };
            let p2 = shifted(2.0 * h);
            let p1 = shifted(h);
            let m1 = shifted(-h);
            let m2 = shifted(-2.0 * h);
            for k in 0..6 {
                let fd = (-p2.dihedrals[k] + 8.0 * p1.dihedrals[k] - 8.0 * m1.dihedrals[k]
                    + m2.dihedrals[k])
                    / (12.0 * h);
                assert!(
                    (fd - derivs.d_theta_ds[k][m]).abs() < 1e-8,
                    "dtheta FD k={k} m={m}: {:e}",
                    (fd - derivs.d_theta_ds[k][m]).abs()
                );
            }
        }
    }
}

#[test]
fn lock3_five_cell_s3_exact_curvature() {
    let five = SimplicialComplex::five_cell_s3(1.0).expect("5-cell");
    assert_eq!(five.num_vertices, 5);
    assert_eq!(five.num_edges(), 10);
    assert_eq!(five.num_triangles, 10);
    assert_eq!(five.num_tets(), 5);
    assert_eq!(five.euler_characteristic(), 0);
    assert!(five.is_interior_edge.iter().all(|&b| b));
    assert!(five.is_deep_interior_edge.iter().all(|&b| b));
    let params = eh_only(1.0);
    let sigma = five.flat_sigma();
    let (ev, grad) = evaluate_action_and_gradient(&five, &sigma, &params).expect("5-cell action");
    let eps = 2.0 * PI - 3.0 * (1.0_f64 / 3.0).acos();
    for d in &ev.deficits {
        assert!((d - eps).abs() < 1e-14, "deficit {:e}", (d - eps).abs());
    }
    for e in 0..10 {
        let target = -five.flat_lengths[e] * eps;
        assert!(
            (grad[e] - target).abs() < 1e-13,
            "EH grad e={e}: {:e}",
            (grad[e] - target).abs()
        );
    }
}

#[test]
fn lock4_d6_and_z3_flat_manifold_and_conformal_scaling() {
    let params_eh = eh_only(1.0);
    let params_r2 = r2_only(1.0);
    for (label, complex) in [
        ("D6", SimplicialComplex::from_d6(6.5, [0.0, 0.0, 0.0])),
        ("Z3", SimplicialComplex::from_cubic_z3(6.0)),
    ] {
        let c = complex.unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(c.euler_characteristic(), 1, "{label} chi");
        let interior = c.is_interior_edge.iter().filter(|&&b| b).count();
        let deep = c.is_deep_interior_edge.iter().filter(|&&b| b).count();
        assert!(interior > 0, "{label} interior");
        assert!(deep > 0, "{label} deep");
        for tet in &c.tets {
            let mut s = [0.0_f64; 6];
            let pairs = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
            for (m, (a, b)) in pairs.iter().enumerate() {
                let i = tet[*a];
                let j = tet[*b];
                s[m] = c.flat_lengths[edge_index(&c, i, j)].powi(2);
            }
            let geom = simplex_geom(s).unwrap_or_else(|e| panic!("{label} tet: {e}"));
            assert!(geom.det_g > 0.0);
        }
        let sigma = c.flat_sigma();
        let ev = evaluate_action(&c, &sigma, &params_eh).expect("flat action");
        assert!(ev.max_abs_interior_deficit < 1e-12, "{label} max|eps|");
        assert!(
            (kahan_sum(&ev.dual_volumes) - ev.total_volume).abs() < 1e-12,
            "{label} dual conservation"
        );
        // 共形縮放：平直格虧角不變、體積 ∝ e^{3c}。
        let c_scale = 0.7;
        let mut scaled = sigma.clone();
        for x in &mut scaled {
            *x += c_scale;
        }
        let ev_scaled = evaluate_action(&c, &scaled, &params_eh).expect("scaled action");
        assert!(ev_scaled.max_abs_interior_deficit < 1e-12);
        assert!(
            (ev_scaled.total_volume / ev.total_volume - (3.0 * c_scale).exp()).abs() < 1e-13,
            "{label} volume scaling"
        );
    }

    // 非平直 D6：深層內域邊純 EH 梯度精確等於 -kappa l eps。
    let d6 = SimplicialComplex::from_d6(6.5, [0.0, 0.0, 0.0]).expect("D6");
    let base = d6.flat_sigma();
    let sigma = perturbed(&base, 0x9E37_79B9_7F4A_7C15, 0.03);
    let (ev, grad) = evaluate_action_and_gradient(&d6, &sigma, &params_eh).expect("perturbed EH");
    let mut checked = 0usize;
    for e in 0..d6.num_edges() {
        if !d6.is_deep_interior_edge[e] {
            continue;
        }
        checked += 1;
        let target = -sigma[e].exp() * ev.deficits[e];
        assert!(
            (grad[e] - target).abs() < 1e-13,
            "deep EH grad e={e}: {:e}",
            (grad[e] - target).abs()
        );
    }
    assert!(checked > 0);

    // 共形縮放：非平直 D6 上 S_EH ∝ e^{+c}、S_R2 ∝ e^{-c}。
    let ev_eh = evaluate_action(&d6, &sigma, &params_eh).expect("EH").s_eh;
    let ev_r2 = evaluate_action(&d6, &sigma, &params_r2).expect("R2").s_r2;
    assert!(ev_eh.abs() > 1e-3, "non-flat EH must be non-zero");
    assert!(ev_r2.abs() > 1e-6, "non-flat R2 must be non-zero");
    for c_scale in [-0.4_f64, 0.7] {
        let mut scaled = sigma.clone();
        for x in &mut scaled {
            *x += c_scale;
        }
        let eh = evaluate_action(&d6, &scaled, &params_eh)
            .expect("EH scaled")
            .s_eh;
        let r2 = evaluate_action(&d6, &scaled, &params_r2)
            .expect("R2 scaled")
            .s_r2;
        assert!((eh / ev_eh - c_scale.exp()).abs() < 1e-13);
        assert!((r2 / ev_r2 - (-c_scale).exp()).abs() < 1e-13);
    }
}

fn edge_index(c: &SimplicialComplex, u: usize, v: usize) -> usize {
    let (a, b) = if u < v { (u, v) } else { (v, u) };
    c.edges
        .iter()
        .position(|e| e[0] == a && e[1] == b)
        .expect("edge must exist")
}

#[test]
fn lock5_regge_r2_analytic_gradient_matches_fd() {
    let params = full(1.0, 0.5, 0.2, 0.05);
    let five = SimplicialComplex::five_cell_s3(1.0).expect("5-cell");
    let d6 = SimplicialComplex::from_d6(6.5, [0.0, 0.0, 0.0]).expect("D6");
    for (label, c, seed) in [("5cell", &five, 7u64), ("D6", &d6, 11u64)] {
        let base = c.flat_sigma();
        let sigma = perturbed(&base, seed, 0.03);
        let (_, grad) = evaluate_action_and_gradient(c, &sigma, &params).expect("grad");
        // 逐分量用五點差分（h = 1e-4）：二點差分在 h = 1e-6 時捨入誤差約 1e-8，
        // 太貼近 1e-7 門檻；五點差分的截斷為 O(h^4) 且可用較大 h 壓低捨入。
        let h = 1e-4;
        let shifted = |i: usize, t: f64| -> f64 {
            let mut point = sigma.clone();
            point[i] += t;
            evaluate_action(c, &point, &params).expect("shifted").total
        };
        for (i, &analytic) in grad.iter().enumerate() {
            let fd = (-shifted(i, 2.0 * h) + 8.0 * shifted(i, h) - 8.0 * shifted(i, -h)
                + shifted(i, -2.0 * h))
                / (12.0 * h);
            let scale = fd.abs().max(analytic.abs()).max(1.0);
            assert!(
                (fd - analytic).abs() / scale < 1e-7,
                "{label} comp {i}: an={analytic:e} fd={fd:e}"
            );
        }
        // 方向導數：五點差分（截斷誤差 O(h^4)）。
        let mut state = 0xC0FF_EE00_u64;
        let mut dir: Vec<f64> = sigma.iter().map(|_| 2.0 * lcg(&mut state) - 1.0).collect();
        let norm = dir.iter().map(|x| x * x).sum::<f64>().sqrt();
        for x in &mut dir {
            *x /= norm;
        }
        let analytic: f64 = grad.iter().zip(&dir).map(|(a, b)| a * b).sum();
        let shifted = |t: f64| -> f64 {
            let point: Vec<f64> = sigma.iter().zip(&dir).map(|(a, b)| a + t * b).collect();
            evaluate_action(c, &point, &params).expect("dir").total
        };
        let fd_dir = (-shifted(2.0 * h) + 8.0 * shifted(h) - 8.0 * shifted(-h) + shifted(-2.0 * h))
            / (12.0 * h);
        assert!(
            (fd_dir - analytic).abs() / analytic.abs().max(1.0) < 1e-8,
            "{label} directional: an={analytic:e} fd={fd_dir:e}"
        );
    }
}

#[test]
fn lock6_r2_channel_cures_ghp_conformal_unboundedness() {
    let five = SimplicialComplex::five_cell_s3(1.0).expect("5-cell");
    let params_eh = eh_only(1.0);
    let params_cure = full(1.0, 1.0, 10.0, 0.0);
    let sigma0 = five.flat_sigma();
    // 純 EH：沿共形模單調下降且趨往 -inf。
    let mut previous = f64::INFINITY;
    let mut first = 0.0;
    let mut last = 0.0;
    for i in 0..40 {
        let c = -1.0 + 2.5 * (i as f64) / 39.0;
        let mut sigma = sigma0.clone();
        for x in &mut sigma {
            *x += c;
        }
        let value = evaluate_action(&five, &sigma, &params_eh)
            .expect("EH scan")
            .total;
        if i == 0 {
            first = value;
        }
        last = value;
        assert!(value <= previous, "pure EH must decrease monotonically");
        previous = value;
    }
    assert!(last < first - 100.0, "pure EH must dive to -inf");

    // 開啟 R^2 與體積項：梯度在 [-1, 1.5] 內變號，二分求零點。
    let gradient_at = |c: f64| -> f64 {
        let mut sigma = sigma0.clone();
        for x in &mut sigma {
            *x += c;
        }
        evaluate_action_and_gradient(&five, &sigma, &params_cure)
            .expect("cured")
            .1[0]
    };
    let (mut lo, mut hi) = (-1.0_f64, 1.5_f64);
    let g_lo = gradient_at(lo);
    let g_hi = gradient_at(hi);
    assert!(g_lo < 0.0 && g_hi > 0.0, "gradient must change sign");
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if gradient_at(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let c_star = 0.5 * (lo + hi);
    assert!(c_star > -1.0 && c_star < 1.5, "minimum must be interior");
    assert!(gradient_at(c_star).abs() < 1e-8);

    let mut sigma = sigma0.clone();
    for x in &mut sigma {
        *x += c_star;
    }
    let value = evaluate_action(&five, &sigma, &params_cure)
        .expect("min")
        .total;
    assert!(value.is_finite());

    // 解析共形模公式 S(l) = 120 sqrt2 gamma eps^2 / l - 10 kappa eps l + (5 sqrt2 / 12) lambda l^3。
    let eps = 2.0 * PI - 3.0 * (1.0_f64 / 3.0).acos();
    let ell = c_star.exp();
    let formula = 120.0 * 2.0_f64.sqrt() * eps * eps / ell - 10.0 * eps * ell
        + 5.0 * 2.0_f64.sqrt() / 12.0 * 10.0 * ell.powi(3);
    assert!(
        (formula - value).abs() < 1e-11,
        "formula {formula:e} vs {value:e}"
    );

    // 二階導數 > 0（有限差分梯度）。
    let h = 1e-4;
    let d2 = (gradient_at(c_star + h) - gradient_at(c_star - h)) / (2.0 * h);
    assert!(d2 > 0.0, "second derivative must be positive: {d2:e}");
}
