//! E8SIM-3 黃金回歸鎖：六個獨立 #[test]。
//!
//! 1. D6 -> H3 正交分解不變量（Paper 2 D6Projection.ortho_decomp）
//! 2. Paper 5 G1：Voronoi 散度閉合與對偶體積/面積正值
//! 3. Paper 6 G0-1：phi 縮放（Pisot 單位）等變
//! 4. 同機兩次建構逐位元可重現
//! 5. 平滑視窗零膨脹與高斯護欄
//! 6. 雙路徑 DEC 一致性（star0/star1 < 1e-14）＋純 Rust 特徵值殘差

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground, WindowKind};
use sim_core::traits::{BackendKind, GeomError, GeometryEngine, SymmetricEigensolver};
use sim_geom::eigensolver::{PureRustSymmetricEigensolver, SOLVER_NAME};
use sim_geom::lattice::{
    build_d6_bfs_steps, build_dec_complex, build_full_dec_complex, d6_seed_for_cperp,
    d6_to_par_perp, generate_e8_h3_lattice, generate_e8_h3_points, D6Site, SQRT5,
};
use sim_geom::D6LatticeEngine;

/// 正典 Paper 2/5/6 幾何旋鈕：R_box = 7.0, w0 = 0.80, HardStep。
fn canonical_knobs() -> GeomKnobVector {
    GeomKnobVector::canonical_hard(7.0)
}

fn canonical_engine() -> D6LatticeEngine {
    D6LatticeEngine::new()
}

/// 逐位元指紋（所有 SoA 欄位 + 面 CSR）。
fn bit_fingerprint(snap: &sim_geom::DecMeshSnapshot) -> Vec<u64> {
    let mut out = Vec::new();
    for p in &snap.coords_par {
        out.extend(p.iter().map(|v| v.to_bits()));
    }
    for p in &snap.coords_perp {
        out.extend(p.iter().map(|v| v.to_bits()));
    }
    out.extend(snap.window_weight.iter().map(|v| v.to_bits()));
    out.extend(snap.star0.iter().map(|v| v.to_bits()));
    out.extend(snap.star0_weighted.iter().map(|v| v.to_bits()));
    out.extend(snap.edge_u.iter().map(|&v| v as u64));
    out.extend(snap.edge_v.iter().map(|&v| v as u64));
    out.extend(snap.star1.iter().map(|v| v.to_bits()));
    out.extend(snap.star1_weighted.iter().map(|v| v.to_bits()));
    out.extend(snap.diag_sum.iter().map(|v| v.to_bits()));
    out.extend(snap.diag_sum_weighted.iter().map(|v| v.to_bits()));
    out.extend(snap.face_ptr.iter().map(|&v| v as u64));
    out.extend(snap.face_edges.iter().map(|&v| v as u64));
    out.extend(snap.star2.iter().map(|v| v.to_bits()));
    out.push(snap.voronoi_divergence_error().to_bits());
    out
}

#[test]
fn test_d6_ortho_decomposition_invariant() {
    let steps = build_d6_bfs_steps();
    assert_eq!(steps.len(), 90, "D6 BFS 步向量數不符來源");

    // 探針：所有 BFS 步 + 兩兩相加的短向量（皆為偶宇稱 D6 向量）。
    let mut probes: Vec<[i32; 6]> = steps.clone();
    for a in 0..steps.len() {
        for b in (a + 1)..steps.len() {
            let mut s = [0i32; 6];
            for k in 0..6 {
                s[k] = steps[a][k] + steps[b][k];
            }
            probes.push(s);
        }
    }

    let sqrt5 = sim_geom::lattice::SQRT5;
    let mut max_split_err = 0.0_f64;
    let mut max_galois_err = 0.0_f64;
    for n in probes {
        let (par, perp) = d6_to_par_perp(n);
        // 整數閉式：z = (a + b*phi)/2, zbar = (a + b*phibar)/2
        // 正交分解不變量：|par|^2 + |perp|^2 = sum_i (z_i^2 + zbar_i^2)
        //   = sum_i (0.5*a_i^2 + 0.5*a_i*b_i + 0.75*b_i^2)
        let ab = [
            [(n[0] - n[1]) as f64, (n[4] + n[5]) as f64],
            [(n[2] - n[3]) as f64, (n[0] + n[1]) as f64],
            [(n[4] - n[5]) as f64, (n[2] + n[3]) as f64],
        ];
        let mut split = 0.0_f64;
        let mut closed = 0.0_f64;
        for i in 0..3 {
            let (a, b) = (ab[i][0], ab[i][1]);
            split += par[i] * par[i] + perp[i] * perp[i];
            closed += 0.5 * a * a + 0.5 * a * b + 0.75 * b * b;

            // Galois 共軛鎖：par + perp = a + b/2、2(par - perp)/sqrt5 = b（整數）。
            let sum_err = (par[i] + perp[i]) - (a + 0.5 * b);
            let diff_err = 2.0 * (par[i] - perp[i]) / sqrt5 - b;
            max_galois_err = max_galois_err.max(sum_err.abs()).max(diff_err.abs());
        }
        max_split_err = max_split_err.max((split - closed).abs());
    }
    println!(
        "[test1] ortho split residual = {:.3e}, Galois residual = {:.3e}",
        max_split_err, max_galois_err
    );
    assert!(max_split_err < 1.0e-14, "正交分解不變量超標");
    assert!(max_galois_err < 1.0e-14, "Galois 共軛不變量超標");

    // 引擎用的寬外殼列舉在 c_perp = 0 時必須與原樣版本逐位元一致。
    let reference = generate_e8_h3_points(7.0, 0.80);
    let extended = generate_e8_h3_lattice(7.0, 0.80, [0.0; 3]);
    assert_eq!(reference.len(), extended.len());
    for (i, (r, e)) in reference.iter().zip(extended.iter()).enumerate() {
        assert_eq!(r.map(f64::to_bits), e.par.map(f64::to_bits), "point {i}");
    }
}

#[test]
fn test_paper5_g1_voronoi_divergence_and_positivity() {
    let engine = canonical_engine();
    let snap = engine
        .build_geometry(&canonical_knobs(), &EvalContext::canonical())
        .expect("canonical geometry must build");

    assert!(snap.vertex_count() > 0);
    assert_eq!(snap.edge_u.len(), snap.star1.len());
    assert_eq!(snap.face_ptr.len(), snap.face_count() + 1);

    for (i, &v) in snap.star0.iter().enumerate() {
        assert!(v > 0.0, "star0[{i}] = {v} <= 0");
        assert!(v.is_finite());
    }
    for (i, &v) in snap.star1.iter().enumerate() {
        assert!(v > 0.0, "star1[{i}] = {v} <= 0");
        assert!(v.is_finite());
    }
    for (i, &v) in snap.star2.iter().enumerate() {
        assert!(v > 0.0, "star2[{i}] = {v} <= 0");
    }
    for i in 0..snap.edge_count() {
        assert!(snap.edge_u[i] < snap.edge_v[i], "edge {i} violates u < v");
    }
    // DEC 同步加權契約：W in (0, 1] => star_weighted <= star。
    for i in 0..snap.vertex_count() {
        assert!(snap.star0_weighted[i] <= snap.star0[i]);
        assert!(snap.star0_weighted[i] > 0.0);
    }
    for i in 0..snap.edge_count() {
        assert!(snap.star1_weighted[i] <= snap.star1[i]);
        assert!(snap.star1_weighted[i] > 0.0);
    }

    let div = snap.voronoi_divergence_error();
    println!(
        "[test2] Paper5 G1: V = {}, E = {}, F = {}, div_err = {:.3e}",
        snap.vertex_count(),
        snap.edge_count(),
        snap.face_count(),
        div
    );
    assert!(div < 1.0e-14, "Paper 5 G1 Voronoi divergence = {div:.3e}");
}

/// 排序後的數值多重集相對誤差（用於「原始點集不必相同」的 Pisot 等變比較）。
fn sorted_multiset_rel_err(mut lhs: Vec<f64>, mut rhs: Vec<f64>) -> f64 {
    assert_eq!(lhs.len(), rhs.len(), "multiset length mismatch");
    lhs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    rhs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut max_rel = 0.0_f64;
    for (a, b) in lhs.iter().zip(rhs.iter()) {
        let scale = a.abs().max(b.abs()).max(1.0e-300);
        max_rel = max_rel.max((a - b).abs() / scale);
    }
    max_rel
}

/// 在容差內尋找 a 在 b 中的最近點（回傳索引與距離）。
fn nearest_index(a: [f64; 3], b: &[[f64; 3]]) -> (usize, f64) {
    let mut best = (0usize, f64::INFINITY);
    for (i, p) in b.iter().enumerate() {
        let d2 = (0..3).map(|k| (a[k] - p[k]) * (a[k] - p[k])).sum::<f64>();
        if d2 < best.1 {
            best = (i, d2);
        }
    }
    (best.0, best.1.sqrt())
}

/// Paper 6 G0-1：Pisot 單位 s = PHI 的等變（Paper 6 Theorem 1）。
///
/// 修正前是「假縮放」：點雲完全不變，只把座標乘 s、星算子乘 s^k，然後斷言
/// coords_perp / window_weight 逐位元相等 —— 那對任何點雲都成立，與 Pisot 無關。
///
/// 修正後接受視窗是**反變**的：||x_perp - c_perp|| <= s * w_cut，故 s = PHI 的
/// **原始** D6 格點集合與 Flat 不同（此處不再斷言 coords_perp / window_weight 相等）。
/// Pisot 等變的正確語意是：把星算子依 (s^3, s^1, s^{-1}) 轉回 proper 值後，
/// 與 Flat 的 proper 星算子一致；proper 點雲亦與 Flat 同構（排序索引可因
/// 浮點近簡併而置換，故以點集/多重集比較，符合「原始點集不必相同」）。
#[test]
fn test_paper6_g0_1_pisot_equivariance() {
    let engine = canonical_engine();
    let knobs = canonical_knobs();
    let canonical = engine
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("canonical");
    let phi = sim_core::constants::ssot_papers::PHI;
    let scaled = engine
        .build_geometry(&knobs, &EvalContext::conformal(phi, [0.0; 3]))
        .expect("conformal phi");

    // 拓撲勢（V/E/F）等變：反變視窗在 Pisot 單位下與 Flat 同構。
    assert_eq!(canonical.vertex_count(), scaled.vertex_count());
    assert_eq!(canonical.edge_count(), scaled.edge_count());
    assert_eq!(canonical.face_count(), scaled.face_count());

    // proper 平行座標集合：coords_par / s 必須落在 Flat 點集上（1e-12）。
    let scaled_proper: Vec<[f64; 3]> = scaled
        .coords_par
        .iter()
        .map(|p| [p[0] / phi, p[1] / phi, p[2] / phi])
        .collect();
    let mut used = vec![false; canonical.vertex_count()];
    let mut max_coord_err = 0.0_f64;
    let mut scaled_to_canonical = vec![usize::MAX; scaled_proper.len()];
    for (si, p) in scaled_proper.iter().enumerate() {
        let (idx, dist) = nearest_index(*p, &canonical.coords_par);
        assert!(
            dist < 1.0e-12,
            "conformal proper vertex has no Flat counterpart (dist = {dist:.3e})"
        );
        assert!(!used[idx], "proper vertex matched twice: not a bijection");
        used[idx] = true;
        scaled_to_canonical[si] = idx;
        max_coord_err = max_coord_err.max(dist);
    }

    // 星算子縮放律（PO 仲裁）：star0 = s^3 star0, star1 = s star1, star2 = s^{-1} star2。
    // 逐索引因近簡併排序而不可靠 => 以排序後多重集比較（點集不必相同）。
    let star0_rel = sorted_multiset_rel_err(
        scaled.star0.clone(),
        canonical
            .star0
            .iter()
            .map(|v| phi * phi * phi * v)
            .collect(),
    );
    let star1_rel = sorted_multiset_rel_err(
        scaled.star1.clone(),
        canonical.star1.iter().map(|v| phi * v).collect(),
    );
    let star2_rel = sorted_multiset_rel_err(
        scaled.star2.clone(),
        canonical.star2.iter().map(|v| v / phi).collect(),
    );

    // 「轉回 proper」交叉驗證：star0/s^3、star1/s、star2*s 與 Flat 一致。
    let proper0_rel = sorted_multiset_rel_err(
        scaled.star0.iter().map(|v| v / (phi * phi * phi)).collect(),
        canonical.star0.clone(),
    );
    let proper1_rel = sorted_multiset_rel_err(
        scaled.star1.iter().map(|v| v / phi).collect(),
        canonical.star1.clone(),
    );
    let proper2_rel = sorted_multiset_rel_err(
        scaled.star2.iter().map(|v| v * phi).collect(),
        canonical.star2.clone(),
    );

    // E8SIM-8A：diag_sum 與 star1 同量綱（length^1），主動縮放表示下
    // scaled = s^1 × proper。把 scaled 頂點對回 proper 點集後，
    // diag_sum_scaled / s 必須逐點回到 canonical diag_sum（殘差 < 1e-14）。
    let mut diag_rel = 0.0_f64;
    let mut max_diag_abs = 0.0_f64;
    for (si, &ci) in scaled_to_canonical.iter().enumerate() {
        let proper_diag = scaled.diag_sum[si] / phi;
        let canonical_diag = canonical.diag_sum[ci];
        let scale = proper_diag.abs().max(canonical_diag.abs()).max(1.0e-300);
        let rel = (proper_diag - canonical_diag).abs() / scale;
        diag_rel = diag_rel.max(rel);
        max_diag_abs = max_diag_abs.max((proper_diag - canonical_diag).abs());
    }

    println!(
        "[test3] Paper6 G0-1 Pisot: proper coord set residual = {max_coord_err:.3e}, \
         proper star residuals = ({proper0_rel:.3e}, {proper1_rel:.3e}, {proper2_rel:.3e}), \
         diag_sum/s^1 proper residual = {diag_rel:.3e} (max abs = {max_diag_abs:.3e})"
    );
    assert!(
        max_coord_err < 1.0e-12,
        "G0-1 proper coordinate set residual = {max_coord_err:.3e}"
    );
    assert!(
        star0_rel < 1.0e-14 && star1_rel < 1.0e-14 && star2_rel < 1.0e-14,
        "G0-1 star scaling residual = ({star0_rel:.3e}, {star1_rel:.3e}, {star2_rel:.3e})"
    );
    assert!(
        proper0_rel < 1.0e-14 && proper1_rel < 1.0e-14 && proper2_rel < 1.0e-14,
        "G0-1 proper star residual = ({proper0_rel:.3e}, {proper1_rel:.3e}, {proper2_rel:.3e})"
    );
    // E8SIM-8A 共形對角鎖：diag_sum 的 s^{+1} 縮放律（C-1 掃 s ∈ [1, phi] 的關鍵）。
    assert!(
        diag_rel < 1.0e-14,
        "G0-1 diag_sum conformal s^+1 residual = {diag_rel:.3e} (max abs = {max_diag_abs:.3e})"
    );
}

#[test]
fn test_deterministic_bitwise_reproducibility() {
    let engine = canonical_engine();
    let knobs = canonical_knobs();
    let first = engine
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("first build");
    let second = engine
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("second build");
    let a = bit_fingerprint(&first);
    let b = bit_fingerprint(&second);
    println!(
        "[test4] fingerprint values = {}, vertices = {}",
        a.len(),
        first.vertex_count()
    );
    assert_eq!(a.len(), b.len());
    assert_eq!(a, b, "two constructions differ in at least one bit");
}

#[test]
fn test_smooth_window_zero_bloat_and_guardrail() {
    let engine = canonical_engine();
    let ctx = EvalContext::canonical();
    let base = canonical_knobs();

    let hard = engine.build_geometry(&base, &ctx).expect("hard step");
    let cos4_knobs = GeomKnobVector {
        window_kind: WindowKind::SmoothCos4,
        ..base
    };
    let cos4 = engine.build_geometry(&cos4_knobs, &ctx).expect("cos4");

    assert_eq!(
        hard.vertex_count(),
        cos4.vertex_count(),
        "SmoothCos4 must not bloat the vertex count"
    );
    assert_eq!(hard.edge_u, cos4.edge_u);
    assert_eq!(hard.face_ptr, cos4.face_ptr);
    for (i, &w) in cos4.window_weight.iter().enumerate() {
        assert!(w > 0.0 && w <= 1.0, "window_weight[{i}] = {w}");
        assert!(w.is_finite());
    }
    println!(
        "[test5] SmoothCos4 V = {} (HardStep V = {}), weight range = ({:.6e}, {:.6})",
        cos4.vertex_count(),
        hard.vertex_count(),
        cos4.window_weight
            .iter()
            .cloned()
            .fold(f64::INFINITY, f64::min),
        cos4.window_weight.iter().cloned().fold(0.0_f64, f64::max),
    );

    let gaussian_knobs = GeomKnobVector {
        window_kind: WindowKind::SmoothGaussian,
        sigma_w: 0.50,
        ..base
    };
    let err = engine
        .build_geometry(&gaussian_knobs, &ctx)
        .expect_err("SmoothGaussian sigma_w = 0.50 must be rejected");
    println!("[test5] SmoothGaussian(sigma_w=0.50) -> {err:?}");
    assert_eq!(err, GeomError::WindowCutoffExceeded);

    // 有效度規護欄（Tester 負向清單同步鎖定）。
    let bad_scale = EvalContext {
        c_perp: [0.0; 3],
        background: MetricBackground::Conformal { scale_s: -1.0 },
    };
    let bad_scale_err = engine
        .build_geometry(&base, &bad_scale)
        .expect_err("negative conformal scale must be rejected");
    assert_eq!(bad_scale_err, GeomError::InvalidScaleFactor);
    let nan_scale = EvalContext {
        c_perp: [0.0; 3],
        background: MetricBackground::Conformal { scale_s: f64::NAN },
    };
    let nan_scale_err = engine
        .build_geometry(&base, &nan_scale)
        .expect_err("NaN conformal scale must be rejected");
    assert_eq!(nan_scale_err, GeomError::InvalidScaleFactor);
}

#[test]
fn test_dual_path_mesh_consistency_and_eigensolver() {
    // 同一正典點雲：wave3 路徑與 phase4_7 路徑必須給出同樣的 star0/star1。
    let points = generate_e8_h3_points(7.0, 0.80);
    let dec = build_dec_complex(points.clone(), 4.0, "dual-path");
    let full = build_full_dec_complex(points, 4.0);

    assert_eq!(dec.vol.len(), full.int_v.len());
    for (i, &g) in full.int_v.iter().enumerate() {
        assert_eq!(g, i, "interior vertices must be a canonical prefix");
    }
    assert_eq!(dec.edges, full.edges);

    let mut max_star0_err = 0.0_f64;
    for i in 0..dec.vol.len() {
        max_star0_err = max_star0_err.max((dec.vol[i] - full.star0[i]).abs());
    }
    let mut max_star1_err = 0.0_f64;
    for i in 0..dec.star1.len() {
        max_star1_err = max_star1_err.max((dec.star1[i] - full.star1[i]).abs());
    }
    println!(
        "[test6] dual-path V = {}, E = {}, max|d star0| = {:.3e}, max|d star1| = {:.3e}, div = {:.3e}",
        dec.vol.len(),
        dec.edges.len(),
        max_star0_err,
        max_star1_err,
        dec.div_err
    );
    assert!(
        max_star0_err < 1.0e-14,
        "dual-path star0 mismatch = {max_star0_err:.3e}"
    );
    assert!(
        max_star1_err < 1.0e-14,
        "dual-path star1 mismatch = {max_star1_err:.3e}"
    );

    // 純 Rust 對稱特徵值求解器：殘差 < 1e-13 且特徵值嚴格升序。
    let n = 8usize;
    let mut matrix = vec![0.0_f64; n * n];
    for r in 0..n {
        for c in 0..n {
            let v = 0.5
                * if r == c {
                    3.0
                } else {
                    1.0 / (1.0 + (r + c) as f64)
                };
            matrix[r * n + c] = v;
            matrix[c * n + r] = v;
        }
    }
    let solver = PureRustSymmetricEigensolver::new();
    let descriptor = solver.descriptor();
    assert_eq!(descriptor.backend, BackendKind::CpuReference);
    assert_eq!(descriptor.name, SOLVER_NAME);
    assert_eq!(descriptor.max_audit_abs_error, 1.0e-13);

    let (vals, vecs) = solver
        .solve_real_symmetric(n, &matrix)
        .expect("eigendecomposition must succeed");
    assert_eq!(vals.len(), n);
    assert_eq!(vecs.len(), n * n);
    for k in 0..(n - 1) {
        assert!(vals[k] < vals[k + 1], "eigenvalues not strictly ascending");
    }
    let mut max_residual = 0.0_f64;
    for k in 0..n {
        let mut resid2 = 0.0_f64;
        for row in 0..n {
            let mut ax = 0.0_f64;
            for col in 0..n {
                ax += matrix[row * n + col] * vecs[k * n + col];
            }
            let d = ax - vals[k] * vecs[k * n + row];
            resid2 += d * d;
        }
        max_residual = max_residual.max(resid2.sqrt());
    }
    println!(
        "[test6] eigensolver n = {n}, max ||A v - lambda v|| = {max_residual:.3e}, lambda[0] = {:.6}, lambda[n-1] = {:.6}",
        vals[0],
        vals[n - 1]
    );
    assert!(
        max_residual < 1.0e-13,
        "eigensolver residual = {max_residual:.3e}"
    );
}

/// PO 仲裁 (i)：非 Pisot 縮放 s = 1.15 必須真的切出不同組 D6 格點。
///
/// 反變內空間視窗 ||x_perp - c_perp|| <= s * w_cut 在 s = 1.15 時把接受半徑由
/// 0.80 放大到 0.92；若只是「假縮放」（固定點雲事後乘 s），點數與內空間座標
/// 分佈都會與 Flat 完全相同。此測試直接鎖定兩者不同。
#[test]
fn test_conformal_contravariant_window_changes_lattice() {
    let engine = canonical_engine();
    let knobs = canonical_knobs();
    let flat = engine
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("flat");
    let s = 1.15_f64;
    let conf = engine
        .build_geometry(&knobs, &EvalContext::conformal(s, [0.0; 3]))
        .expect("conformal 1.15");

    // 內空間圖卡位移上界 = s * w_cut（Flat = w_cut）。
    let max_perp_flat = flat
        .coords_perp
        .iter()
        .map(|p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt())
        .fold(0.0_f64, f64::max);
    let max_perp_conf = conf
        .coords_perp
        .iter()
        .map(|p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt())
        .fold(0.0_f64, f64::max);
    let w0 = knobs.w0;
    assert!(
        max_perp_conf <= s * w0 + 1.0e-12,
        "contravariant window must cap |x_perp| at s*w0 = {:.6}, got {max_perp_conf:.6}",
        s * w0
    );
    assert!(
        max_perp_conf > max_perp_flat + 0.05,
        "s = {s} must widen the internal window: flat max = {max_perp_flat:.6}, \
         conformal max = {max_perp_conf:.6}"
    );

    // 幾何特徵不同：頂點數不同，且 proper 點集不是 Flat 點集。
    assert_ne!(
        conf.vertex_count(),
        flat.vertex_count(),
        "contravariant window at s = {s} must change the D6 lattice, not just rescale it"
    );
    let mut unmatched = 0usize;
    for p in &conf.coords_par {
        let proper = [p[0] / s, p[1] / s, p[2] / s];
        let (_, dist) = nearest_index(proper, &flat.coords_par);
        if dist > 1.0e-12 {
            unmatched += 1;
        }
    }
    println!(
        "[test7] contravariant window s = {s}: V_flat = {}, V_conf = {}, \
         max|x_perp| = {max_perp_flat:.6} -> {max_perp_conf:.6}, unmatched proper vertices = {unmatched}",
        flat.vertex_count(),
        conf.vertex_count()
    );
    assert!(
        unmatched > 0,
        "conformal proper point set must differ from Flat at non-Pisot s = {s}"
    );
}

/// Paper 5 Table 1 絕對錨點：r_par_cut = 7.50 => r_int = 4.50 => V = 303, E = 1290,
/// 4V = 1212；r_par_cut = 7.00 => r_int = 4.00 => V = 223, E = 930。
///
/// 注意：D6 -> H3 點雲本身已在生成時做單位密度歸一化，此處**不得**再乘
/// 任何 canonical_a0；r_par_cut 直接就是 proper 外殼半徑。
#[test]
fn test_paper5_absolute_v_e_anchors() {
    let engine = canonical_engine();
    let ctx = EvalContext::canonical();

    let cavity_70 = engine
        .build_geometry(&GeomKnobVector::canonical_hard(7.00), &ctx)
        .expect("R_box = 7.00");
    assert_eq!(
        (cavity_70.vertex_count(), cavity_70.edge_count()),
        (223, 930),
        "Paper 5/6 R_int = 4.00 anchor"
    );

    let cavity_75 = engine
        .build_geometry(&GeomKnobVector::canonical_hard(7.50), &ctx)
        .expect("R_box = 7.50");
    assert_eq!(
        (cavity_75.vertex_count(), cavity_75.edge_count()),
        (303, 1290),
        "Paper 5 canonical R_int = 4.50 anchor"
    );
    assert_eq!(4 * cavity_75.vertex_count(), 1212, "4V anchor");

    println!(
        "[test8] absolute anchors: R_box 7.00 -> V = {}, E = {}; 7.50 -> V = {}, E = {}, 4V = {}",
        cavity_70.vertex_count(),
        cavity_70.edge_count(),
        cavity_75.vertex_count(),
        cavity_75.edge_count(),
        4 * cavity_75.vertex_count()
    );
}

/// PO 仲裁 (b)：各向異性度規不得靜默回傳錯誤物理（Zone A 真值基準）。
///
/// Diagonal / General 需要物理座標 y_par = L x_par 的 Voronoi 重建才能維持
/// e ⟂ f_dual；本票不實作，故必須明確回傳 Err(InvalidScaleFactor)。
#[test]
fn test_anisotropic_metrics_are_unlocked() {
    let engine = canonical_engine();
    let knobs = canonical_knobs();

    // G-1：Diagonal 走物理座標 Voronoi（正定星算子、無散度誤差）。
    let diag = engine
        .build_geometry(
            &knobs,
            &EvalContext::diagonal([sim_core::constants::ssot_papers::PHI, 1.0, 1.0], [0.0; 3]),
        )
        .expect("Diagonal must build physical DEC");
    assert!(diag.star0.iter().all(|v| *v > 0.0));
    assert!(diag.star1.iter().all(|v| *v > 0.0));
    assert!(diag.star2.iter().all(|v| *v > 0.0));
    assert!(diag.voronoi_divergence_error() < 1.0e-14);

    let anisotropic_g = [
        [1.30_f64, 0.10, 0.00],
        [0.10, 0.95, 0.05],
        [0.00, 0.05, 0.80],
    ];
    let general = engine
        .build_geometry(
            &knobs,
            &EvalContext {
                c_perp: [0.0; 3],
                background: MetricBackground::General(anisotropic_g),
            },
        )
        .expect("General must build physical DEC");
    assert!(general.star0.iter().all(|v| *v > 0.0));
    assert!(general.star1.iter().all(|v| *v > 0.0));
    assert!(general.star2.iter().all(|v| *v > 0.0));
    assert!(general.voronoi_divergence_error() < 1.0e-14);

    println!(
        "[test9] anisotropic metrics unlocked: Diagonal V={} General V={}",
        diag.vertex_count(),
        general.vertex_count()
    );
}

/// PO 仲裁 (c)：r_par_cut <= CANONICAL_INTERIOR_BUFFER（含 NaN / inf）必須乾淨回 Err，
/// 不得 panic、也不得偷偷用負半徑生成點雲。
#[test]
fn test_cutoff_guardrail_returns_err_not_panic() {
    let engine = canonical_engine();
    let ctx = EvalContext::canonical();
    for r_par_cut in [
        3.0_f64,
        2.999_999,
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        let err = engine
            .build_geometry(&GeomKnobVector::canonical_hard(r_par_cut), &ctx)
            .expect_err("r_par_cut must be rejected");
        assert_eq!(
            err,
            GeomError::EmptyPointCloud,
            "r_par_cut = {r_par_cut} must return Err(EmptyPointCloud), got {err:?}"
        );
    }
    println!("[test10] r_par_cut guardrail: <= 3.0 / NaN / +/-inf all return Err (no panic)");
}

/// PO 仲裁 (c)：face_edges 的 raw u32 是打包碼，必須經具名 helper 解碼。
#[test]
fn test_decode_face_edge_helper_for_packed_references() {
    let snap = canonical_engine()
        .build_geometry(&canonical_knobs(), &EvalContext::canonical())
        .expect("canonical");
    let mut max_edge_id = 0usize;
    let mut reversed_count = 0usize;
    let mut raw_not_an_index = false;
    for face in 0..snap.face_count() {
        for &raw in snap.face_edges_slice(face).expect("face slice") {
            let (edge_id, reversed) = sim_geom::DecMeshSnapshot::decode_face_edge(raw);
            assert!(edge_id < snap.edge_count(), "decoded edge_id out of range");
            assert_eq!(raw >> 1, edge_id as u32, "edge_id must be the high bits");
            assert_eq!(raw & 1 == 1, reversed, "reversed bit must be the low bit");
            max_edge_id = max_edge_id.max(edge_id);
            if reversed {
                reversed_count += 1;
            }
            if raw as usize != edge_id {
                raw_not_an_index = true;
            }
        }
    }
    // 反向位元確實出現在真實網格中（否則編碼退化為 edge_id）。
    assert!(
        reversed_count > 0,
        "face edge encoding must carry reversed bits"
    );
    // raw u32 直接當索引會指錯邊（甚至越界）：證明 helper 是必要合約。
    assert!(
        raw_not_an_index,
        "raw face edge code must not equal the edge index"
    );
    println!(
        "[test11] decode_face_edge: max edge id = {max_edge_id}, reversed refs = {reversed_count}, \
         raw code != edge index"
    );
}

/// E8SIM-3A：DecMeshSnapshot.diag_sum 必須是**含邊界**的 Voronoi 對角項。
///
/// 合約：長度等於頂點數；所有項嚴格為正且有限；diag_sum[v] 不得小於
/// 「v 的 incident 內域邊 star1 之和」（star1 只涵蓋內域-內域邊，故該和是
/// 內域下界）；canonical 幾何必須有至少一個頂點的 diag_sum 嚴格大於下界，
/// 證明邊界 Voronoi 面確實被納入（A6 缺口）。
#[test]
fn test_diag_sum_includes_boundary_voronoi_contribution() {
    let snap = canonical_engine()
        .build_geometry(
            &GeomKnobVector::canonical_hard(7.50),
            &EvalContext::canonical(),
        )
        .expect("canonical 7.50 geometry must build");

    let n_v = snap.vertex_count();
    assert_eq!(
        (n_v, snap.edge_count()),
        (303, 1290),
        "Paper 5 canonical R_int = 4.50 anchor must not move"
    );
    assert_eq!(4 * n_v, 1212, "4V anchor");
    assert_eq!(
        snap.diag_sum.len(),
        n_v,
        "diag_sum length must equal vertex count"
    );

    // 內域下界：每點 incident 內域邊的 star1 之和（不含邊界鄰居）。
    let mut interior_lower = vec![0.0_f64; n_v];
    for (e, &s1) in snap.star1.iter().enumerate() {
        interior_lower[snap.edge_u[e] as usize] += s1;
        interior_lower[snap.edge_v[e] as usize] += s1;
    }

    let mut min_diag = f64::INFINITY;
    let mut max_diag = f64::NEG_INFINITY;
    let mut sum_diag = 0.0_f64;
    let mut max_lower_violation = 0.0_f64;
    let mut boundary_vertices = 0usize;
    let mut max_boundary_increment = 0.0_f64;
    let mut sum_boundary_increment = 0.0_f64;
    for (v, &d) in snap.diag_sum.iter().enumerate() {
        assert!(
            d.is_finite() && d > 0.0,
            "diag_sum[{v}] = {d} must be finite and > 0"
        );
        min_diag = min_diag.min(d);
        max_diag = max_diag.max(d);
        sum_diag += d;

        let lower = interior_lower[v];
        let tol = 1.0e-12 * d.max(lower);
        assert!(
            d + tol >= lower,
            "diag_sum[{v}] = {d:.17e} below interior lower bound {lower:.17e}"
        );
        max_lower_violation = max_lower_violation.max(lower - d);

        let increment = d - lower;
        if increment > 1.0e-12 * d {
            boundary_vertices += 1;
            max_boundary_increment = max_boundary_increment.max(increment);
            sum_boundary_increment += increment;
        }
    }
    assert!(
        boundary_vertices > 0,
        "no vertex carries a boundary Voronoi contribution: diag_sum is interior-only"
    );

    println!(
        "[test12] E8SIM-3A diag_sum (canonical 7.50): V = {n_v}, sum = {sum_diag:.12e}, min = {min_diag:.12e}, max = {max_diag:.12e}; boundary vertices = {boundary_vertices}/{n_v}, max boundary increment = {max_boundary_increment:.12e}, sum boundary increment = {sum_boundary_increment:.12e}, max lower violation = {max_lower_violation:.3e}"
    );
}

/// E8SIM-3A：diag_sum 的索引順序與 coords_par 一致，且與 wave3 路徑
/// build_dec_complex 的 DecComplex.diag_sum 逐位元相同（同一含邊界累加）。
#[test]
fn test_diag_sum_matches_dec_complex_by_vertex_index() {
    let snap = canonical_engine()
        .build_geometry(
            &GeomKnobVector::canonical_hard(7.50),
            &EvalContext::canonical(),
        )
        .expect("canonical 7.50 geometry must build");
    let dec = build_dec_complex(generate_e8_h3_points(7.50, 0.80), 4.50, "e8sim-3a");

    assert_eq!(dec.pos.len(), snap.vertex_count());
    assert_eq!(dec.diag_sum.len(), snap.vertex_count());
    assert_eq!(dec.edges.len(), snap.edge_count());

    let mut max_coord_err = 0.0_f64;
    let mut max_diag_err = 0.0_f64;
    for i in 0..snap.vertex_count() {
        // Flat 下 coords_par 即 proper 座標：逐位元相同才保證索引對齊。
        assert_eq!(
            snap.coords_par[i].map(f64::to_bits),
            dec.pos[i].map(f64::to_bits),
            "coords_par/DecComplex.pos ordering drift at vertex {i}"
        );
        assert_eq!(
            snap.diag_sum[i].to_bits(),
            dec.diag_sum[i].to_bits(),
            "diag_sum must equal DecComplex.diag_sum at vertex {i}"
        );
        let coord_err = (0..3)
            .map(|k| (snap.coords_par[i][k] - dec.pos[i][k]).abs())
            .fold(0.0_f64, f64::max);
        max_coord_err = max_coord_err.max(coord_err);
        max_diag_err = max_diag_err.max((snap.diag_sum[i] - dec.diag_sum[i]).abs());
    }
    println!(
        "[test13] E8SIM-3A dual-path diag_sum: V = {}, E = {}, max |coords_par - DecComplex.pos| = {max_coord_err:.3e}, max |diag_sum - DecComplex.diag_sum| = {max_diag_err:.3e}",
        snap.vertex_count(),
        snap.edge_count()
    );
}

/// E8SIM-8A：`diag_sum_weighted` 必須是**含邊界（外殼）鄰居**的視窗加權 Voronoi 對角項。
///
/// 合約：長度等於頂點數；所有項嚴格為正且有限；`diag_sum_weighted[v]` 不得小於
/// 「v 的 incident 內域邊 sqrt(W_u W_v) star1[e] 之和」（star1 只涵蓋內域-內域邊，
/// 故該和是內域下界，不循環）；canonical HardStep 幾何必須有至少一個頂點的加權
/// 對角嚴格大於下界（邊界增量 > 0，嚴防 E8SIM-4 A6 缺口重演）。
/// HardStep 下 W ≡ 1，故加權對角必須與未加權 `diag_sum` 逐位元相等。
#[test]
fn test_diag_sum_weighted_includes_boundary_neighbors() {
    let snap = canonical_engine()
        .build_geometry(
            &GeomKnobVector::canonical_hard(7.50),
            &EvalContext::canonical(),
        )
        .expect("canonical 7.50 geometry must build");

    let n_v = snap.vertex_count();
    assert_eq!(
        (n_v, snap.edge_count()),
        (303, 1290),
        "Paper 5 canonical R_int = 4.50 anchor must not move"
    );
    assert_eq!(4 * n_v, 1212, "4V anchor");
    assert_eq!(
        snap.diag_sum_weighted.len(),
        n_v,
        "diag_sum_weighted length must equal vertex count"
    );

    // 內域下界：每點 incident 內域邊的 sqrt(W_u W_v) * star1[e] 之和。
    let mut interior_lower = vec![0.0_f64; n_v];
    for (e, &s1) in snap.star1.iter().enumerate() {
        let u = snap.edge_u[e] as usize;
        let v = snap.edge_v[e] as usize;
        let w_uv = (snap.window_weight[u] * snap.window_weight[v]).sqrt();
        interior_lower[u] += w_uv * s1;
        interior_lower[v] += w_uv * s1;
    }

    let mut min_w = f64::INFINITY;
    let mut max_w = f64::NEG_INFINITY;
    let mut sum_w = 0.0_f64;
    let mut max_lower_violation = 0.0_f64;
    let mut boundary_vertices = 0usize;
    let mut max_boundary_increment = 0.0_f64;
    let mut sum_boundary_increment = 0.0_f64;
    for (v, &d) in snap.diag_sum_weighted.iter().enumerate() {
        assert!(
            d.is_finite() && d > 0.0,
            "diag_sum_weighted[{v}] = {d} must be finite and > 0"
        );
        min_w = min_w.min(d);
        max_w = max_w.max(d);
        sum_w += d;

        let lower = interior_lower[v];
        let tol = 1.0e-12 * d.max(lower);
        assert!(
            d + tol >= lower,
            "diag_sum_weighted[{v}] = {d:.17e} below interior lower bound {lower:.17e}"
        );
        max_lower_violation = max_lower_violation.max(lower - d);

        let increment = d - lower;
        if increment > 1.0e-12 * d {
            boundary_vertices += 1;
            max_boundary_increment = max_boundary_increment.max(increment);
            sum_boundary_increment += increment;
        }
    }
    assert!(
        boundary_vertices > 0,
        "no vertex carries a weighted boundary-neighbor contribution:          diag_sum_weighted is interior-only"
    );

    // HardStep：W ≡ 1 => 加權對角與未加權 diag_sum 逐位元相等。
    for (v, (&weighted, &plain)) in snap
        .diag_sum_weighted
        .iter()
        .zip(snap.diag_sum.iter())
        .enumerate()
    {
        assert_eq!(
            weighted.to_bits(),
            plain.to_bits(),
            "HardStep diag_sum_weighted must equal diag_sum at vertex {v}"
        );
    }

    println!(
        "[test14] E8SIM-8A diag_sum_weighted (canonical 7.50, HardStep): V = {n_v}, sum = {sum_w:.12e}, min = {min_w:.12e}, max = {max_w:.12e}; boundary vertices = {boundary_vertices}/{n_v}, max boundary increment = {max_boundary_increment:.12e}, sum boundary increment = {sum_boundary_increment:.12e}, max lower violation = {max_lower_violation:.3e}"
    );
}

/// E8SIM-8A：`SmoothCos4` 視窗必須讓 `diag_sum_weighted` 真的加權生效。
///
/// 與 HardStep 同一點雲（w_cut = w0 不膨脹），但 W in (0, 1) 使加權對角下降；
/// 全體項仍嚴格為正且有限，且不得超過未加權 `diag_sum`（同一幾何的 W ≤ 1）。
#[test]
fn test_diag_sum_weighted_smooth_cos4_weights_active() {
    let engine = canonical_engine();
    let ctx = EvalContext::canonical();
    let base = GeomKnobVector::canonical_hard(7.50);
    let hard = engine
        .build_geometry(&base, &ctx)
        .expect("canonical HardStep geometry must build");
    let cos4_knobs = GeomKnobVector {
        window_kind: WindowKind::SmoothCos4,
        ..base
    };
    let cos4 = engine
        .build_geometry(&cos4_knobs, &ctx)
        .expect("canonical SmoothCos4 geometry must build");

    assert_eq!((hard.vertex_count(), hard.edge_count()), (303, 1290));
    assert_eq!(4 * hard.vertex_count(), 1212, "4V anchor");
    assert_eq!(
        hard.vertex_count(),
        cos4.vertex_count(),
        "SmoothCos4 must not bloat the vertex count"
    );
    assert_eq!(hard.edge_u, cos4.edge_u);
    assert_eq!(cos4.diag_sum_weighted.len(), cos4.vertex_count());

    let mut min_w = f64::INFINITY;
    let mut max_w = f64::NEG_INFINITY;
    let mut sum_w = 0.0_f64;
    let mut changed = 0usize;
    let mut max_rel_change = 0.0_f64;
    for v in 0..cos4.vertex_count() {
        let d = cos4.diag_sum_weighted[v];
        assert!(
            d.is_finite() && d > 0.0,
            "SmoothCos4 diag_sum_weighted[{v}] = {d} must be finite and > 0"
        );
        min_w = min_w.min(d);
        max_w = max_w.max(d);
        sum_w += d;

        // W ≤ 1（且同一幾何）=> 加權對角不得超過未加權 diag_sum。
        assert!(
            d <= cos4.diag_sum[v] * (1.0 + 1.0e-12),
            "SmoothCos4 diag_sum_weighted[{v}] = {d:.17e} must not exceed diag_sum {:.17e}",
            cos4.diag_sum[v]
        );

        let hard_d = hard.diag_sum_weighted[v];
        let rel = (hard_d - d).abs() / hard_d;
        if rel > 1.0e-12 {
            changed += 1;
        }
        max_rel_change = max_rel_change.max(rel);
    }
    assert!(
        changed > 0,
        "SmoothCos4 must change diag_sum_weighted vs HardStep (weighting is inactive)"
    );
    assert!(
        max_rel_change > 1.0e-6,
        "SmoothCos4 diag_sum_weighted must differ materially from HardStep, max rel = {max_rel_change:.3e}"
    );

    println!(
        "[test15] E8SIM-8A diag_sum_weighted (canonical 7.50, SmoothCos4): V = {}, sum = {sum_w:.12e}, min = {min_w:.12e}, max = {max_w:.12e}; vertices changed vs HardStep = {changed}/{}, max rel change = {max_rel_change:.6e}",
        cos4.vertex_count(),
        cos4.vertex_count()
    );
}

// ---------------------------------------------------------------------------
// E8SIM-10P：點生成直接列舉 vs 舊 6D BFS 的逐位元等價鎖
// ---------------------------------------------------------------------------

/// 舊版 `generate_e8_h3_lattice` 的參考實作（BFS + 外殼 +2 + 站點判準），
/// 只存在於測試，作為 E8SIM-10P「零近似」等價鎖的獨立真值來源。
fn reference_bfs_sites(r_box_eff: f64, w_perp: f64, c_perp: [f64; 3]) -> Vec<D6Site> {
    use std::collections::{HashSet, VecDeque};

    #[inline]
    fn vsub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }
    #[inline]
    fn vnorm2(a: [f64; 3]) -> f64 {
        a[0] * a[0] + a[1] * a[1] + a[2] * a[2]
    }
    #[inline]
    fn vscale(a: [f64; 3], s: f64) -> [f64; 3] {
        [a[0] * s, a[1] * s, a[2] * s]
    }
    #[inline]
    fn point_cmp(a: &[f64; 3], b: &[f64; 3]) -> std::cmp::Ordering {
        vnorm2(*a)
            .partial_cmp(&vnorm2(*b))
            .unwrap()
            .then_with(|| a[0].partial_cmp(&b[0]).unwrap())
            .then_with(|| a[1].partial_cmp(&b[1]).unwrap())
            .then_with(|| a[2].partial_cmp(&b[2]).unwrap())
    }

    let rho_raw = (16.0 * std::f64::consts::PI / (15.0 * SQRT5)) * w_perp.powi(3);
    let a_raw = rho_raw.powf(-1.0 / 3.0);
    let r_raw = r_box_eff * a_raw;
    let r_raw2 = r_raw * r_raw;
    let w2 = w_perp * w_perp + 1e-12;
    let steps = build_d6_bfs_steps();
    let seed = d6_seed_for_cperp(c_perp);
    let r_bfs2 = (r_raw + 2.0).powi(2);
    let w_bfs2 = (w_perp + 2.0).powi(2);

    let mut visited: HashSet<[i32; 6]> = HashSet::new();
    let mut queue: VecDeque<[i32; 6]> = VecDeque::new();
    visited.insert(seed);
    queue.push_back(seed);
    let mut sites: Vec<D6Site> = Vec::new();
    while let Some(cur) = queue.pop_front() {
        let (par, perp) = d6_to_par_perp(cur);
        if vnorm2(vsub(perp, c_perp)) <= w2 && vnorm2(par) <= r_raw2 {
            sites.push(D6Site {
                par: vscale(par, 1.0 / a_raw),
                perp,
                lattice: cur,
            });
        }
        for st in &steps {
            let mut nxt = [0i32; 6];
            for k in 0..6 {
                nxt[k] = cur[k] + st[k];
            }
            if visited.contains(&nxt) {
                continue;
            }
            let (npar, nperp) = d6_to_par_perp(nxt);
            if vnorm2(npar) <= r_bfs2 && vnorm2(vsub(nperp, c_perp)) <= w_bfs2 {
                visited.insert(nxt);
                queue.push_back(nxt);
            }
        }
    }
    sites.sort_by(|a, b| point_cmp(&a.par, &b.par));
    sites
}

/// 新舊點生成逐位元等價：順序、par/perp、整數座標全部比對。
///
/// 涵蓋 r ∈ {4.0, 5.0, 6.3, 7.5}、w ∈ {0.65, 0.80, 0.95}、相子偏移 (0 / 一般 / 大)，
/// 共 12 組；每一組都比對 `Vec<D6Site>` 的逐位元內容（含長度與排序）。
#[test]
fn test_point_generation_matches_reference_bfs_bitwise() {
    let configs: [(f64, f64, [f64; 3]); 12] = [
        (7.50, 0.80, [0.0, 0.0, 0.0]),
        (7.50, 0.80, [0.25, -0.10, 0.05]),
        (7.50, 0.95, [0.6, 0.6, -0.3]),
        (6.30, 0.80, [0.0, 0.0, 0.0]),
        (6.30, 0.65, [0.25, -0.10, 0.05]),
        (5.00, 0.80, [0.0, 0.0, 0.0]),
        (5.00, 0.65, [0.6, 0.6, -0.3]),
        (5.00, 0.95, [1.1, -0.7, 0.4]),
        (4.00, 0.80, [0.0, 0.0, 0.0]),
        (4.00, 0.65, [0.25, -0.10, 0.05]),
        (4.00, 0.95, [0.6, 0.6, -0.3]),
        (4.00, 0.80, [1.1, -0.7, 0.4]),
    ];
    for &(r, w, c) in &configs {
        let reference = reference_bfs_sites(r, w, c);
        let optimized = generate_e8_h3_lattice(r, w, c);
        assert_eq!(
            reference.len(),
            optimized.len(),
            "site count drift at r={r} w={w} c={c:?}"
        );
        for (index, (old, new)) in reference.iter().zip(&optimized).enumerate() {
            assert_eq!(
                old.lattice, new.lattice,
                "lattice drift at r={r} w={w} c={c:?} index={index}"
            );
            assert_eq!(
                old.par.map(f64::to_bits),
                new.par.map(f64::to_bits),
                "par bits drift at r={r} w={w} c={c:?} index={index}"
            );
            assert_eq!(
                old.perp.map(f64::to_bits),
                new.perp.map(f64::to_bits),
                "perp bits drift at r={r} w={w} c={c:?} index={index}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// E8SIM-10P：Stage-1 weights-ready 幾何 vs 完整快照的逐位元等價鎖
// ---------------------------------------------------------------------------

/// `build_geometry_weights_ready` 的 star0 / diag_sum / diag_sum_weighted /
/// window_weight / Voronoi 散度必須與 `build_geometry` 快照逐位元一致；
/// 涵蓋 HardStep / Cos2 / Cos4 / Gaussian（含 w_cut 由 sigma 決定的情形）。
#[test]
fn test_stage1_weights_ready_matches_full_snapshot_bitwise() {
    use sim_geom::lattice::WindowSpec;

    let engine = canonical_engine();
    let configs: [(f64, WindowKind, f64, f64, f64, [f64; 3]); 8] = [
        (7.50, WindowKind::HardStep, 0.80, 0.0, 1.0, [0.0, 0.0, 0.0]),
        (
            7.50,
            WindowKind::SmoothCos2,
            0.80,
            0.0,
            1.0,
            [0.25, -0.10, 0.05],
        ),
        (
            7.50,
            WindowKind::SmoothCos4,
            0.95,
            0.0,
            1.0,
            [0.6, 0.6, -0.3],
        ),
        (
            7.50,
            WindowKind::SmoothGaussian,
            0.80,
            0.30,
            1.0,
            [0.25, -0.10, 0.05],
        ),
        (5.00, WindowKind::HardStep, 0.65, 0.0, 1.0, [0.0, 0.0, 0.0]),
        (
            5.00,
            WindowKind::SmoothCos4,
            0.80,
            0.0,
            1.15,
            [0.25, -0.10, 0.05],
        ),
        (
            5.00,
            WindowKind::SmoothGaussian,
            0.80,
            0.20,
            1.0,
            [0.6, 0.6, -0.3],
        ),
        (
            7.50,
            WindowKind::SmoothGaussian,
            1.00,
            0.25,
            1.618033988749895,
            [0.0, 0.0, 0.0],
        ),
    ];
    for &(r, kind, w0, sigma, s, c) in &configs {
        let knobs = GeomKnobVector {
            window_kind: kind,
            w0,
            sigma_w: sigma,
            r_par_cut: r,
            ..GeomKnobVector::canonical_hard(r)
        };
        let ctx = EvalContext {
            c_perp: c,
            background: MetricBackground::Conformal { scale_s: s },
        };
        let snapshot = engine.build_geometry(&knobs, &ctx).expect("full snapshot");
        let ready = engine
            .build_geometry_weights_ready(&knobs, &ctx)
            .expect("weights-ready geometry");
        let window = WindowSpec {
            kind,
            w0,
            sigma_w: sigma,
        };

        assert_eq!(ready.vertex_count(), snapshot.vertex_count());
        assert_eq!(
            ready
                .star0()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            snapshot
                .star0
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            "star0 drift at r={r} kind={kind:?} w0={w0} s={s}"
        );
        assert_eq!(
            ready
                .diag_sum()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            snapshot
                .diag_sum
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            "diag_sum drift at r={r} kind={kind:?} w0={w0} s={s}"
        );
        assert_eq!(
            ready
                .window_weight_v(window)
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            snapshot
                .window_weight
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            "window_weight drift at r={r} kind={kind:?} w0={w0} s={s}"
        );
        assert_eq!(
            ready
                .diag_sum_weighted(window)
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            snapshot
                .diag_sum_weighted
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            "diag_sum_weighted drift at r={r} kind={kind:?} w0={w0} s={s}"
        );
        assert_eq!(
            ready.voronoi_divergence_error().to_bits(),
            snapshot.voronoi_divergence_error().to_bits(),
            "voronoi div drift at r={r} kind={kind:?} w0={w0} s={s}"
        );
    }
}
