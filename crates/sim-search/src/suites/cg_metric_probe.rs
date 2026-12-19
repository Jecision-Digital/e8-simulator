//! G-2：度規刻度下的弱潮汐重力波探針（d 態劈裂對四極應變）。
//!
//! 純 Zone B：複用 sim-geom 的物理座標 Voronoi 與 c3_dwave 的 HO4 位能／多極投影。

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground, WindowKind};
use sim_core::traits::{GeometryEngine, SymmetricEigensolver};
use sim_geom::lattice::WindowSpec;
use sim_geom::lattice::{
    build_full_dec_complex_weighted, generate_cubic_points, generate_e8_h3_lattice,
};
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};

use crate::suites::common::{vnorm as norm, SuiteError, SuiteResult};

/// HO4 位能：`0.0625 r^2 + 0.025 r^4`。
pub fn ho4(r: f64) -> f64 {
    0.0625 * r * r + 0.025 * r * r * r * r
}

/// 四極潮汐應變 `eps` 對應的長度伸縮。
pub fn stretches_for_eps(eps: f64) -> [f64; 3] {
    [(1.0 + eps).sqrt(), (1.0 - eps).sqrt(), 1.0]
}

fn inv_stretch(stretches: [f64; 3], y: [f64; 3]) -> [f64; 3] {
    [
        y[0] / stretches[0],
        y[1] / stretches[1],
        y[2] / stretches[2],
    ]
}

/// 由 DEC 幾何（內域順序）組實對稱純量 H，並回傳升序譜與特徵向量。
#[allow(clippy::too_many_arguments)]
pub fn spectrum_from_dec(
    coords: &[[f64; 3]],
    star0: &[f64],
    diag_sum: &[f64],
    edges: &[(usize, usize)],
    star1: &[f64],
    stretches: [f64; 3],
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<(Vec<f64>, Vec<f64>)> {
    let n = coords.len();
    let mut h = vec![0.0_f64; n * n];
    for u in 0..n {
        let x = inv_stretch(stretches, coords[u]);
        h[u * n + u] = diag_sum[u] / star0[u] + ho4(norm(x));
    }
    for (eid, &(u, v)) in edges.iter().enumerate() {
        let off = -star1[eid] / (star0[u] * star0[v]).sqrt();
        h[u * n + v] = off;
        h[v * n + u] = off;
    }
    solver
        .solve_real_symmetric(n, &h)
        .map_err(|reason| SuiteError::Eigensolver(reason.to_string()))
}

fn quadrupole_basis() -> Vec<fn([f64; 3]) -> f64> {
    vec![
        |p| p[0] * p[1],
        |p| p[1] * p[2],
        |p| p[2] * p[0],
        |p| p[0] * p[0] - p[1] * p[1],
        |p| 3.0 * p[2] * p[2] - (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]),
    ]
}

/// d 態劈裂：以座標空間 x=S^{-1}y 的四極投影挑 5 條，回傳 `(E_max-E_min, min_P2, E_mean)`。
pub fn d_split(
    coords: &[[f64; 3]],
    star0: &[f64],
    stretches: [f64; 3],
    evals: &[f64],
    vecs: &[f64],
) -> (f64, f64, f64) {
    let n = coords.len();
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for f in quadrupole_basis() {
        let mut q = vec![0.0_f64; n];
        for u in 0..n {
            let x = inv_stretch(stretches, coords[u]);
            let r2 = norm(x) * norm(x);
            q[u] = f(x) * star0[u].sqrt() * (-r2 / 8.0).exp();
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
    let weights: Vec<f64> = (0..n)
        .map(|k| {
            basis
                .iter()
                .map(|q| {
                    let mut acc = 0.0_f64;
                    for u in 0..n {
                        acc += q[u] * vecs[k * n + u];
                    }
                    acc * acc
                })
                .sum::<f64>()
        })
        .collect();
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| weights[b].total_cmp(&weights[a]));
    let chosen = &idx[..5.min(n)];
    let e_min = chosen
        .iter()
        .map(|&k| evals[k])
        .fold(f64::INFINITY, f64::min);
    let e_max = chosen
        .iter()
        .map(|&k| evals[k])
        .fold(f64::NEG_INFINITY, f64::max);
    let e_mean = chosen.iter().map(|&k| evals[k]).sum::<f64>() / chosen.len() as f64;
    let min_p2 = chosen
        .iter()
        .map(|&k| weights[k])
        .fold(f64::INFINITY, f64::min);
    (e_max - e_min, min_p2, e_mean)
}

/// 固定 Flat 點雲（映射 y=Sx）重建物理 Voronoi 後求 d 劈裂。
pub fn fixed_d6(
    r_cut: f64,
    stretches: [f64; 3],
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<(f64, usize, f64)> {
    let knobs = GeomKnobVector::canonical_hard(r_cut);
    let w_cut = knobs
        .effective_perp_cutoff()
        .map_err(|error| SuiteError::InvalidInput(format!("{error:?}")))?;
    let r_int = r_cut - 3.0;
    let sites = generate_e8_h3_lattice(r_cut, w_cut, [0.0; 3]);
    let mut y_pts = Vec::with_capacity(sites.len());
    let mut r_perp = Vec::with_capacity(sites.len());
    for site in &sites {
        let x = site.par;
        y_pts.push([
            x[0] * stretches[0],
            x[1] * stretches[1],
            x[2] * stretches[2],
        ]);
        r_perp.push(norm(x));
    }
    let window = WindowSpec {
        kind: WindowKind::HardStep,
        w0: 1.0,
        sigma_w: 0.0,
    };
    let full = build_full_dec_complex_weighted(y_pts, r_perp, r_int, window);
    let coords = full
        .int_v
        .iter()
        .map(|&g| full.points[g])
        .collect::<Vec<_>>();
    let mut v_to_int = vec![usize::MAX; full.points.len()];
    for (local, &g) in full.int_v.iter().enumerate() {
        v_to_int[g] = local;
    }
    let edges = full
        .edges
        .iter()
        .filter(|&&(u, v)| v_to_int[u] != usize::MAX && v_to_int[v] != usize::MAX)
        .map(|&(u, v)| (v_to_int[u], v_to_int[v]))
        .collect::<Vec<_>>();
    let star1 = full
        .edges
        .iter()
        .zip(full.star1.iter())
        .filter(|((u, v), _)| v_to_int[*u] != usize::MAX && v_to_int[*v] != usize::MAX)
        .map(|(_, s)| *s)
        .collect::<Vec<_>>();
    let (evals, vecs) = spectrum_from_dec(
        &coords,
        &full.star0,
        &full.diag_sum,
        &edges,
        &star1,
        stretches,
        solver,
    )?;
    let (split, _, _) = d_split(&coords, &full.star0, stretches, &evals, &vecs);
    Ok((split, coords.len(), evals[0]))
}

/// 拉伸座標 `y_par` 上的 d 態總密度與第一條 d 態有號波函數（供 VTU）。
pub struct StretchedWavefunctions {
    /// 物理拉伸座標。
    pub coords: Vec<[f64; 3]>,
    /// Voronoi 體積。
    pub star0: Vec<f64>,
    /// DEC 邊。
    pub edges: Vec<(usize, usize)>,
    /// star1。
    pub star1: Vec<f64>,
    /// 5 條 d 態總密度。
    pub density: Vec<f64>,
    /// 第一條 d 態有號波函數。
    pub mode0: Vec<f64>,
}

/// 重建 `fixed_d6` 的拉伸網格，並回傳 d 態逐點場。
pub fn stretched_d_wavefunctions(
    r_cut: f64,
    stretches: [f64; 3],
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<StretchedWavefunctions> {
    let knobs = GeomKnobVector::canonical_hard(r_cut);
    let w_cut = knobs
        .effective_perp_cutoff()
        .map_err(|error| SuiteError::InvalidInput(format!("{error:?}")))?;
    let r_int = r_cut - 3.0;
    let sites = generate_e8_h3_lattice(r_cut, w_cut, [0.0; 3]);
    let mut y_pts = Vec::with_capacity(sites.len());
    let mut r_perp = Vec::with_capacity(sites.len());
    for site in &sites {
        let x = site.par;
        y_pts.push([
            x[0] * stretches[0],
            x[1] * stretches[1],
            x[2] * stretches[2],
        ]);
        r_perp.push(norm(x));
    }
    let window = WindowSpec {
        kind: WindowKind::HardStep,
        w0: 1.0,
        sigma_w: 0.0,
    };
    let full = build_full_dec_complex_weighted(y_pts, r_perp, r_int, window);
    let coords = full
        .int_v
        .iter()
        .map(|&g| full.points[g])
        .collect::<Vec<_>>();
    let star0 = full
        .int_v
        .iter()
        .map(|&g| full.star0[g])
        .collect::<Vec<_>>();
    let diag_sum = full
        .int_v
        .iter()
        .map(|&g| full.diag_sum[g])
        .collect::<Vec<_>>();
    let mut v_to_int = vec![usize::MAX; full.points.len()];
    for (local, &g) in full.int_v.iter().enumerate() {
        v_to_int[g] = local;
    }
    let edges = full
        .edges
        .iter()
        .filter(|&&(u, v)| v_to_int[u] != usize::MAX && v_to_int[v] != usize::MAX)
        .map(|&(u, v)| (v_to_int[u], v_to_int[v]))
        .collect::<Vec<_>>();
    let star1 = full
        .edges
        .iter()
        .zip(full.star1.iter())
        .filter(|((u, v), _)| v_to_int[*u] != usize::MAX && v_to_int[*v] != usize::MAX)
        .map(|(_, s)| *s)
        .collect::<Vec<_>>();
    let (_evals, vecs) = spectrum_from_dec(
        &coords, &star0, &diag_sum, &edges, &star1, stretches, solver,
    )?;
    let n = coords.len();
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for f in quadrupole_basis() {
        let mut q = vec![0.0_f64; n];
        for u in 0..n {
            let x = inv_stretch(stretches, coords[u]);
            let r2 = norm(x) * norm(x);
            q[u] = f(x) * star0[u].sqrt() * (-r2 / 8.0).exp();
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
    let weights: Vec<f64> = (0..n)
        .map(|k| {
            basis
                .iter()
                .map(|q| {
                    let mut acc = 0.0_f64;
                    for u in 0..n {
                        acc += q[u] * vecs[k * n + u];
                    }
                    acc * acc
                })
                .sum::<f64>()
        })
        .collect();
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| weights[b].total_cmp(&weights[a]));
    let chosen = &idx[..5.min(n)];
    let mut density = vec![0.0_f64; n];
    for &k in chosen {
        for u in 0..n {
            let value = vecs[k * n + u];
            density[u] += value * value / star0[u];
        }
    }
    let k0 = chosen[0];
    let mode0 = (0..n).map(|u| vecs[k0 * n + u] / star0[u].sqrt()).collect();
    Ok(StretchedWavefunctions {
        coords,
        star0,
        edges,
        star1,
        density,
        mode0,
    })
}

/// Z3 立方點雲（映射 y=Sx）重建物理 DEC 後求 d 劈裂。
pub fn z3_d6(
    r_cut: f64,
    stretches: [f64; 3],
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<(f64, usize)> {
    let r_int = r_cut - 3.0;
    let pts = generate_cubic_points(r_cut);
    let mut y_pts = Vec::with_capacity(pts.len());
    let mut r_perp = Vec::with_capacity(pts.len());
    for &x in &pts {
        y_pts.push([
            x[0] * stretches[0],
            x[1] * stretches[1],
            x[2] * stretches[2],
        ]);
        r_perp.push(norm(x));
    }
    let window = WindowSpec {
        kind: WindowKind::HardStep,
        w0: 1.0,
        sigma_w: 0.0,
    };
    let full = build_full_dec_complex_weighted(y_pts, r_perp, r_int, window);
    let coords = full
        .int_v
        .iter()
        .map(|&g| full.points[g])
        .collect::<Vec<_>>();
    let mut v_to_int = vec![usize::MAX; full.points.len()];
    for (local, &g) in full.int_v.iter().enumerate() {
        v_to_int[g] = local;
    }
    let edges = full
        .edges
        .iter()
        .filter(|&&(u, v)| v_to_int[u] != usize::MAX && v_to_int[v] != usize::MAX)
        .map(|&(u, v)| (v_to_int[u], v_to_int[v]))
        .collect::<Vec<_>>();
    let star1 = full
        .edges
        .iter()
        .zip(full.star1.iter())
        .filter(|((u, v), _)| v_to_int[*u] != usize::MAX && v_to_int[*v] != usize::MAX)
        .map(|(_, s)| *s)
        .collect::<Vec<_>>();
    let (evals, vecs) = spectrum_from_dec(
        &coords,
        &full.star0,
        &full.diag_sum,
        &edges,
        &star1,
        stretches,
        solver,
    )?;
    let (split, _, _) = d_split(&coords, &full.star0, stretches, &evals, &vecs);
    Ok((split, coords.len()))
}

/// adaptive：`D6LatticeEngine` 的反變橢球路徑。
pub fn adaptive_d6(
    r_cut: f64,
    stretches: [f64; 3],
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<(f64, usize)> {
    let knobs = GeomKnobVector::canonical_hard(r_cut);
    let ctx = EvalContext {
        c_perp: [0.0; 3],
        background: MetricBackground::Diagonal { stretches },
    };
    let snap: DecMeshSnapshot = D6LatticeEngine::new()
        .build_geometry(&knobs, &ctx)
        .map_err(|error| SuiteError::Geometry(format!("{error:?}")))?;
    let n = snap.vertex_count();
    let mut edges = Vec::with_capacity(snap.star1.len());
    for eid in 0..snap.star1.len() {
        edges.push((snap.edge_u[eid] as usize, snap.edge_v[eid] as usize));
    }
    let (evals, vecs) = spectrum_from_dec(
        &snap.coords_par,
        &snap.star0,
        &snap.diag_sum,
        &edges,
        &snap.star1,
        stretches,
        solver,
    )?;
    let (split, _, _) = d_split(&snap.coords_par, &snap.star0, stretches, &evals, &vecs);
    let _ = n;
    Ok((split, snap.vertex_count()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_geom::eigensolver::PureRustSymmetricEigensolver;

    #[test]
    fn fixed_d6_linear_response_vs_cubic_fake_split() {
        let solver = PureRustSymmetricEigensolver::new();
        let e1 = 1.0e-5_f64;
        let e2 = 1.0e-4_f64;
        let (s1, _, _) = fixed_d6(7.0, stretches_for_eps(e1), &solver).expect("fixed d6");
        let (s2, _, _) = fixed_d6(7.0, stretches_for_eps(e2), &solver).expect("fixed d6");
        let slope1 = s1 / e1;
        let slope2 = s2 / e2;
        let rel = (slope1 - slope2).abs() / slope2.abs().max(1.0e-12);
        assert!(
            rel < 0.01,
            "slope1 {slope1:e} slope2 {slope2:e} rel {rel:e}"
        );
        let (z3, _) = z3_d6(7.0, stretches_for_eps(e1), &solver).expect("z3 d6");
        assert!(z3 > 0.05, "Z3 d_split {z3:e}");
    }
}
