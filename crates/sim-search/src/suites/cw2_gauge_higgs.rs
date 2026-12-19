//! v0.6 Wave 2：A-1 H-1C U(1) Higgs、A-7 dual quasicrystal portal。
use sim_core::traits::SymmetricEigensolver;
use sim_fields::sparse::{ChebyshevPlanComplex, CsrComplex, CsrReal};
use sim_geom::lattice::{build_full_dec_complex, generate_e8_h3_lattice, DecComplex};

use crate::cm1_monopole::{kept_vertices, string_phase};
use crate::cqg_quantum_gravity::SymplecticState;
use crate::suites::common::{unit, SuiteError, SuiteResult};

pub const R_INT: f64 = 4.5;
pub const B0: f64 = 0.05;
pub const LAMBDA: f64 = 1.0;
pub const V_HIGGS: [f64; 5] = [0.0, 0.25, 0.5, 0.8, 1.2];

fn radius(p: [f64; 3]) -> f64 {
    (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()
}
fn cadd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn cmul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
fn cconj(a: [f64; 2]) -> [f64; 2] {
    [a[0], -a[1]]
}
fn cabs2(a: [f64; 2]) -> f64 {
    a[0] * a[0] + a[1] * a[1]
}
fn phase(theta: f64) -> [f64; 2] {
    [theta.cos(), theta.sin()]
}

fn full_d6() -> sim_geom::lattice::FullDecComplex {
    let pts = generate_e8_h3_lattice(7.5, 0.80, [0.0; 3])
        .into_iter()
        .map(|site| site.par)
        .collect::<Vec<_>>();
    build_full_dec_complex(pts, R_INT)
}

#[derive(Debug, Clone)]
struct Face {
    edges: Vec<(usize, f64)>,
    star2: f64,
    r: f64,
}

fn faces(full: &sim_geom::lattice::FullDecComplex, n: usize) -> Vec<Face> {
    let mut out = Vec::new();
    for (fid, ring) in full.face_int_edges.iter().enumerate() {
        if ring.is_empty() {
            continue;
        }
        let mut center = [0.0_f64; 3];
        let mut count = 0.0;
        let mut valid = true;
        for &(eid, _) in ring {
            let (u, v) = full.edges[eid];
            if u >= n || v >= n {
                valid = false;
                break;
            }
            for (k, ck) in center.iter_mut().enumerate() {
                *ck += 0.5 * (full.points[u][k] + full.points[v][k]);
            }
            count += 1.0;
        }
        if valid {
            let mut deg = std::collections::HashMap::<usize, usize>::new();
            for &(eid, _) in ring {
                let (u, v) = full.edges[eid];
                *deg.entry(u).or_insert(0) += 1;
                *deg.entry(v).or_insert(0) += 1;
            }
            if deg.values().any(|&d| d != 2) {
                valid = false;
            }
        }
        if valid && count > 0.0 {
            for ck in &mut center {
                *ck /= count;
            }
            out.push(Face {
                edges: ring.clone(),
                star2: full.star2[fid],
                r: radius(center),
            });
        }
    }
    out
}

fn edge_radius(full: &sim_geom::lattice::FullDecComplex, eid: usize) -> (f64, f64) {
    let (u, v) = full.edges[eid];
    (radius(full.points[u]), radius(full.points[v]))
}

fn outer_edge(full: &sim_geom::lattice::FullDecComplex, eid: usize) -> bool {
    let (ru, rv) = edge_radius(full, eid);
    ru > R_INT - 0.8 || rv > R_INT - 0.8
}

fn a_ext(full: &sim_geom::lattice::FullDecComplex, eid: usize) -> f64 {
    let (u, v) = full.edges[eid];
    0.5 * B0 * (full.points[u][0] * full.points[v][1] - full.points[u][1] * full.points[v][0])
}

fn energy_components(
    full: &sim_geom::lattice::FullDecComplex,
    h: &[[f64; 2]],
    a: &[f64],
    faces: &[Face],
    n: usize,
    v: f64,
) -> (f64, f64, f64) {
    let mut ek = 0.0;
    for (eid, &(u, vv)) in full.edges.iter().enumerate() {
        if u >= n || vv >= n {
            continue;
        }
        let z = cadd(
            h[vv],
            [-cmul(phase(a[eid]), h[u])[0], -cmul(phase(a[eid]), h[u])[1]],
        );
        ek += full.star1[eid] * cabs2(z);
    }
    let mut ep = 0.0;
    for u in 0..n {
        let m = cabs2(h[u]);
        ep += full.star0[u] * LAMBDA * (m - v * v) * (m - v * v);
    }
    let mut mag = 0.0;
    let mut comp = 0.0;
    for f in faces {
        let mut flux = 0.0;
        for &(eid, o) in &f.edges {
            flux += o * a[eid];
        }
        let term = 2.0 * f.star2 * (0.5 * flux).sin().powi(2);
        let y = term - comp;
        let t = mag + y;
        comp = (t - mag) - y;
        mag = t;
    }
    (ek, ep, mag)
}
fn energy(
    full: &sim_geom::lattice::FullDecComplex,
    h: &[[f64; 2]],
    a: &[f64],
    faces: &[Face],
    n: usize,
    v: f64,
) -> f64 {
    let (k, p, m) = energy_components(full, h, a, faces, n, v);
    k + p + m
}

#[cfg(test)]
fn gradients(
    full: &sim_geom::lattice::FullDecComplex,
    h: &[[f64; 2]],
    a: &[f64],
    faces: &[Face],
    n: usize,
    v: f64,
) -> (Vec<[f64; 2]>, Vec<f64>) {
    let mut gh = vec![[0.0_f64; 2]; n];
    let mut ga = vec![0.0_f64; full.edges.len()];
    for (eid, &(u, vv)) in full.edges.iter().enumerate() {
        if u >= n || vv >= n {
            continue;
        }
        let uh = cmul(phase(a[eid]), h[u]);
        let z = [h[vv][0] - uh[0], h[vv][1] - uh[1]];
        let conu = cconj(phase(a[eid]));
        gh[u] = cadd(
            gh[u],
            [
                -2.0 * full.star1[eid] * cmul(conu, z)[0],
                -2.0 * full.star1[eid] * cmul(conu, z)[1],
            ],
        );
        gh[vv] = cadd(
            gh[vv],
            [2.0 * full.star1[eid] * z[0], 2.0 * full.star1[eid] * z[1]],
        );
        let t = cmul([0.0, -1.0], uh);
        let da = 2.0 * (z[0] * t[0] + z[1] * t[1]);
        ga[eid] += full.star1[eid] * da;
    }
    for u in 0..n {
        let m = cabs2(h[u]);
        let g = 4.0 * full.star0[u] * LAMBDA * (m - v * v);
        gh[u] = cadd(gh[u], [g * h[u][0], g * h[u][1]]);
    }
    for f in faces {
        let mut flux = 0.0;
        for &(eid, o) in &f.edges {
            flux += o * a[eid];
        }
        let g = f.star2 * flux.sin();
        for &(eid, o) in &f.edges {
            ga[eid] += g * o;
        }
    }
    (gh, ga)
}

fn gauge_error(
    full: &sim_geom::lattice::FullDecComplex,
    h: &[[f64; 2]],
    a: &[f64],
    faces: &[Face],
    n: usize,
    v: f64,
) -> (f64, f64) {
    let mut h2 = h.to_vec();
    let mut a2 = a.to_vec();
    for u in 0..n {
        let chi = 0.37 * (u as f64 + 1.0).sin();
        h2[u] = cmul(h[u], phase(chi));
    }
    let chi = |idx: usize| {
        if idx < n {
            0.37 * (idx as f64 + 1.0).sin()
        } else {
            0.0
        }
    };
    for (eid, &(u, vv)) in full.edges.iter().enumerate() {
        a2[eid] += chi(vv) - chi(u);
    }
    let p0 = energy_components(full, h, a, faces, n, v);
    let p1 = energy_components(full, &h2, &a2, faces, n, v);
    let e0 = p0.0 + p0.1 + p0.2;
    let e1 = p1.0 + p1.1 + p1.2;
    ((e0 - e1).abs(), (e0 - e1).abs() / e0.abs().max(1.0e-30))
}

fn relax(
    full: &sim_geom::lattice::FullDecComplex,
    faces: &[Face],
    v: f64,
    london: bool,
    n: usize,
    iters: usize,
) -> (Vec<[f64; 2]>, Vec<f64>, f64, f64) {
    let e_count = full.edges.len();
    let zero = [0.0_f64; 2];
    let mut h = vec![[v, 0.0]; n];
    let mut a = (0..e_count).map(|eid| a_ext(full, eid)).collect::<Vec<_>>();
    let mut grad_h = vec![zero; n];
    let mut grad_a = vec![0.0_f64; e_count];
    for _ in 0..iters {
        grad_h.fill(zero);
        grad_a.fill(0.0);
        for (eid, &(u, vv)) in full.edges.iter().enumerate() {
            if u >= n || vv >= n {
                continue;
            }
            let uh = cmul(phase(a[eid]), h[u]);
            let z = [h[vv][0] - uh[0], h[vv][1] - uh[1]];
            let conu = cconj(phase(a[eid]));
            grad_h[u] = cadd(
                grad_h[u],
                [
                    -2.0 * full.star1[eid] * cmul(conu, z)[0],
                    -2.0 * full.star1[eid] * cmul(conu, z)[1],
                ],
            );
            grad_h[vv] = cadd(
                grad_h[vv],
                [2.0 * full.star1[eid] * z[0], 2.0 * full.star1[eid] * z[1]],
            );
            let t = cmul([0.0, -1.0], uh);
            let da = 2.0 * (z[0] * t[0] + z[1] * t[1]);
            grad_a[eid] += full.star1[eid] * da;
        }
        if v > 0.0 {
            for u in 0..n {
                let m = cabs2(h[u]);
                let g = 4.0 * full.star0[u] * LAMBDA * (m - v * v);
                grad_h[u] = cadd(grad_h[u], [g * h[u][0], g * h[u][1]]);
            }
        }
        for f in faces {
            let mut flux = 0.0;
            for &(eid, o) in &f.edges {
                flux += o * a[eid];
            }
            let g = f.star2 * flux.sin();
            for &(eid, o) in &f.edges {
                grad_a[eid] += g * o;
            }
        }
        let eta_h = 0.04;
        let eta_a = 0.02;
        if v > 0.0 {
            for (u, gu) in grad_h.iter().enumerate() {
                h[u][0] -= eta_h * gu[0];
                h[u][1] -= eta_h * gu[1];
                if london {
                    let m = cabs2(h[u]).sqrt().max(1.0e-30);
                    h[u][0] *= v / m;
                    h[u][1] *= v / m;
                }
            }
        }
        for (eid, &(u, vv)) in full.edges.iter().enumerate() {
            if u < n && vv < n && !outer_edge(full, eid) {
                a[eid] -= eta_a * grad_a[eid];
            }
        }
    }
    let e = energy(full, &h, &a, faces, n, v);
    let mut gnorm = 0.0;
    if !london {
        for gh in &grad_h {
            gnorm += cabs2(*gh);
        }
    }
    for (eid, &(u, vv)) in full.edges.iter().enumerate() {
        if u < n && vv < n && !outer_edge(full, eid) {
            gnorm += grad_a[eid] * grad_a[eid];
        }
    }
    (h, a, e, gnorm.sqrt())
}

/// A-1 單列。
#[derive(Debug, Clone)]
pub struct HiggsRow {
    pub v: f64,
    pub model: &'static str,
    pub ma_theory: f64,
    pub e_total: f64,
    pub grad_norm: f64,
    pub b_core_over_b0: f64,
    pub b_sphere_analytic: f64,
    pub ma_inferred: f64,
    pub gauge_abs: f64,
    pub gauge_rel: f64,
    pub max_grad: f64,
}

fn b_core(
    _full: &sim_geom::lattice::FullDecComplex,
    a: &[f64],
    a_v0: &[f64],
    faces: &[Face],
    cutoff: f64,
) -> f64 {
    let mut num = 0.0;
    let mut den = 0.0;
    for f in faces {
        if f.r >= cutoff {
            continue;
        }
        let mut fv = 0.0;
        let mut f0 = 0.0;
        for &(eid, o) in &f.edges {
            fv += o * a[eid];
            f0 += o * a_v0[eid];
        }
        num += f.star2 * fv * f0;
        den += f.star2 * f0 * f0;
    }
    if den > 0.0 {
        num / den
    } else {
        0.0
    }
}

fn sphere_ratio(x: f64) -> f64 {
    if x.abs() < 1.0e-8 {
        1.0
    } else {
        x * x * x / (3.0 * (x * x.cosh() - x.sinh()))
    }
}

fn ma_inferred(b_core: f64) -> f64 {
    let target = b_core.clamp(0.0, 1.0);
    if target >= 1.0 - 1.0e-14 {
        return 0.0;
    }
    let f = |x: f64| x * x * x / (3.0 * (x * x.cosh() - x.sinh()));
    let mut lo = 0.0_f64;
    let mut hi = 50.0_f64;
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if f(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi) / 3.7
}

/// 跑 A-1 v×model 掃描。
pub fn higgs_scan() -> SuiteResult<Vec<HiggsRow>> {
    let full = full_d6();
    let n = full.int_v.len();
    let faces = faces(&full, n);
    let (_, a_v0, _, _) = relax(&full, &faces, 0.0, true, n, 20000);
    let mut rows = Vec::new();
    for v in V_HIGGS {
        for london in [true, false] {
            let (h, a, e, g) = relax(&full, &faces, v, london, n, 20000);
            let bcore = b_core(&full, &a, &a_v0, &faces, 1.8);
            let mtheory = (2.0_f64).sqrt() * v;
            let (ga, gr) = gauge_error(&full, &h, &a, &faces, n, v);
            rows.push(HiggsRow {
                v,
                model: if london { "london" } else { "full" },
                ma_theory: mtheory,
                e_total: e,
                grad_norm: g,
                b_core_over_b0: bcore,
                b_sphere_analytic: sphere_ratio(mtheory * 3.7),
                ma_inferred: ma_inferred(bcore),
                gauge_abs: ga,
                gauge_rel: gr,
                max_grad: g,
            });
        }
    }
    Ok(rows)
}

// A-7
type Reduced = (
    Vec<usize>,
    Vec<f64>,
    Vec<f64>,
    Vec<(usize, usize)>,
    Vec<f64>,
);

fn reduced(dec: &DecComplex) -> Reduced {
    let kept = kept_vertices(dec);
    let mut local = vec![usize::MAX; dec.pos.len()];
    for (k, &g) in kept.iter().enumerate() {
        local[g] = k;
    }
    let vol = kept.iter().map(|&g| dec.vol[g]).collect::<Vec<_>>();
    let diag = kept.iter().map(|&g| dec.diag_sum[g]).collect::<Vec<_>>();
    let mut edges = Vec::new();
    let mut star1 = Vec::new();
    for (eid, &(u, v)) in dec.edges.iter().enumerate() {
        if local[u] != usize::MAX && local[v] != usize::MAX {
            edges.push((local[u], local[v]));
            star1.push(dec.star1[eid]);
        }
    }
    (kept, vol, diag, edges, star1)
}

#[allow(clippy::too_many_arguments)]
fn dual_dense(
    dec: &DecComplex,
    kept: &[usize],
    vol: &[f64],
    diag: &[f64],
    edges: &[(usize, usize)],
    star1: &[f64],
    gamma: f64,
    north: [f64; 3],
    n_d: f64,
    u0: usize,
) -> Vec<[f64; 2]> {
    let n = kept.len();
    let dim = 2 * n;
    let mut d = vec![[0.0_f64; 2]; dim * dim];
    for u in 0..n {
        d[u * dim + u] = [diag[u] / vol[u], 0.0];
        d[(n + u) * dim + n + u] = [diag[u] / vol[u], 0.0];
    }
    for (eid, &(u, v)) in edges.iter().enumerate() {
        let amp = -star1[eid] / (vol[u] * vol[v]).sqrt();
        let theta = string_phase(unit(dec.pos[kept[u]]), unit(dec.pos[kept[v]]), north, n_d);
        let z = [amp * theta.cos(), amp * theta.sin()];
        d[u * dim + v] = z;
        d[v * dim + u] = [z[0], -z[1]];
        d[(n + u) * dim + n + v] = [amp, 0.0];
        d[(n + v) * dim + n + u] = [amp, 0.0];
    }
    d[u0 * dim + n + u0] = [-gamma, 0.0];
    d[(n + u0) * dim + u0] = [-gamma, 0.0];
    d
}

/// A-7 動態單列。
#[derive(Debug, Clone)]
pub struct DualRow {
    pub gamma: f64,
    pub norm_drift: f64,
    pub p_left: f64,
    pub p_right: f64,
    pub string_rotation_diff: f64,
    pub control_diff: f64,
    pub s_full: f64,
    pub min_nu: f64,
    pub stiff_dim: usize,

    pub s_left: f64,
}

/// 跑 A-7 守恆/熵表。
#[allow(clippy::too_many_arguments)]
fn evolve_dir(
    dec: &DecComplex,
    kept: &[usize],
    vol: &[f64],
    diag: &[f64],
    edges: &[(usize, usize)],
    star1: &[f64],
    gamma: f64,
    north: [f64; 3],
    n_d: f64,
    u0: usize,
) -> SuiteResult<(f64, f64, f64, Vec<f64>)> {
    let n = kept.len();
    let d = dual_dense(dec, kept, vol, diag, edges, star1, gamma, north, n_d, u0);
    let h = CsrComplex::from_dense(2 * n, &d).map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let plan = ChebyshevPlanComplex::new(&h, 0.05, None)
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let mut ws = plan.workspace();
    let mut re = vec![0.0_f64; 2 * n];
    let mut im = vec![0.0_f64; 2 * n];
    re[u0] = 1.0;
    let mut drift = 0.0_f64;
    let mut trace = Vec::new();
    for _ in 0..80 {
        plan.step(&mut re, &mut im, &mut ws)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        let mut pl = 0.0;
        let mut pr = 0.0;
        for u in 0..n {
            pl += re[u] * re[u] + im[u] * im[u];
            pr += re[n + u] * re[n + u] + im[n + u] * im[n + u];
        }
        let nn = pl + pr;
        drift = drift.max((nn - 1.0).abs());
        trace.push(pl);
    }
    let pl = trace[trace.len() - 1];
    let mut pr = 0.0;
    for u in 0..n {
        pr += re[n + u] * re[n + u] + im[n + u] * im[n + u];
    }
    Ok((pl, pr, drift, trace))
}

pub fn dual_scan(solver: &dyn SymmetricEigensolver) -> SuiteResult<Vec<DualRow>> {
    let dec = crate::c3_dwave::d6_geometry(7.5, [0.0; 3]);
    let (kept, vol, diag, edges, star1) = reduced(&dec);
    let n = kept.len();
    let u0 = (0..n)
        .min_by(|&a, &b| radius(dec.pos[kept[a]]).total_cmp(&radius(dec.pos[kept[b]])))
        .unwrap();
    let n1 = unit([0.17, 0.29, 0.94]);
    let n2 = unit([-0.61, 0.53, -0.59]);
    let mut rows = Vec::new();
    for gamma in [0.0_f64, 0.02, 0.05, 0.15, 0.25, 0.40, 0.60] {
        let (pl, pr, drift, t1) =
            evolve_dir(&dec, &kept, &vol, &diag, &edges, &star1, gamma, n1, 2.0, u0)?;
        let (_, _, _, t2) =
            evolve_dir(&dec, &kept, &vol, &diag, &edges, &star1, gamma, n2, 2.0, u0)?;
        let diff = t1
            .iter()
            .zip(&t2)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f64, f64::max);
        let control = if (gamma - 0.60).abs() < 1e-12 {
            let (_, _, _, c1) =
                evolve_dir(&dec, &kept, &vol, &diag, &edges, &star1, gamma, n1, 0.5, u0)?;
            let (_, _, _, c2) =
                evolve_dir(&dec, &kept, &vol, &diag, &edges, &star1, gamma, n2, 0.5, u0)?;
            c1.iter()
                .zip(&c2)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0_f64, f64::max)
        } else {
            0.0
        };
        // explicit 2V=606 positive stiffness: both cavities including origin
        let n_all = dec.pos.len();
        let vol_all = dec.vol.clone();
        let diag_all = dec.diag_sum.clone();
        let edges_all = dec.edges.clone();
        let star_all = dec.star1.clone();
        let u0_all = (0..n_all)
            .min_by(|&i, &j| radius(dec.pos[i]).total_cmp(&radius(dec.pos[j])))
            .unwrap();
        let mut kd = vec![0.0_f64; (2 * n_all) * (2 * n_all)];
        for u in 0..n_all {
            kd[u * 2 * n_all + u] = diag_all[u] / vol_all[u];
            kd[(n_all + u) * 2 * n_all + n_all + u] = diag_all[u] / vol_all[u];
        }
        for (eid, &(u, v)) in edges_all.iter().enumerate() {
            let amp = -star_all[eid] / (vol_all[u] * vol_all[v]).sqrt();
            kd[u * 2 * n_all + v] = amp;
            kd[v * 2 * n_all + u] = amp;
            kd[(n_all + u) * 2 * n_all + n_all + v] = amp;
            kd[(n_all + v) * 2 * n_all + n_all + u] = amp;
        }
        kd[u0_all * 2 * n_all + n_all + u0_all] = -gamma;
        kd[(n_all + u0_all) * 2 * n_all + u0_all] = -gamma;
        kd[u0_all * 2 * n_all + u0_all] += gamma;
        kd[(n_all + u0_all) * 2 * n_all + n_all + u0_all] += gamma;
        let kr =
            CsrReal::from_dense(2 * n_all, &kd).map_err(|e| SuiteError::Numeric(e.to_string()))?;
        let state = SymplecticState::new(solver, &kr)?;
        let left = (0..n_all).collect::<Vec<_>>();
        let sl = state.entropy(solver, &left)?;
        let sf = state.full_entropy(solver)?;
        rows.push(DualRow {
            gamma,
            norm_drift: drift,
            p_left: pl,
            p_right: pr,
            string_rotation_diff: diff,
            control_diff: control,
            s_full: sf.s_ee,
            s_left: sl.s_ee,
            min_nu: sf.min_nu_raw,
            stiff_dim: 2 * n_all,
        });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ComputeBackend;
    #[test]
    fn a1_h1c_u1_gauge_invariance_and_meissner_screening() {
        let rows = higgs_scan().expect("A-1");
        for row in &rows {
            assert!(row.gauge_abs < 1.0e-13, "gauge {}", row.gauge_abs);
            assert!(row.gauge_rel < 1.0e-14, "gauge rel {}", row.gauge_rel);
            assert!(row.max_grad < 1.0e-7, "max grad {}", row.max_grad);
        }
        let v08 = rows
            .iter()
            .find(|r| r.v == 0.8 && r.model == "full")
            .expect("v=.8");
        assert!(
            v08.b_core_over_b0 < 0.65,
            "B_core/B0 {}",
            v08.b_core_over_b0
        );
    }
    #[test]
    fn a7_dual_quasicrystal_conservation_entropy_and_topology() {
        let backend = ComputeBackend::select();
        let rows = dual_scan(backend.symmetric().as_ref()).expect("A-7");
        for row in &rows {
            assert!(row.norm_drift < 1.0e-13, "norm {}", row.norm_drift);
            assert!(
                row.string_rotation_diff < 1.0e-13,
                "rot {}",
                row.string_rotation_diff
            );
            assert!(row.s_full < 5.0e-11, "full S {}", row.s_full);
            assert!(row.min_nu > 0.0, "min_nu {}", row.min_nu);
            assert_eq!(row.stiff_dim, 606);
        }
        let ctrl = rows
            .iter()
            .find(|r| (r.gamma - 0.60).abs() < 1e-12)
            .unwrap();
        assert!(ctrl.control_diff > 1.0e-4, "control {}", ctrl.control_diff);
        assert!(
            ctrl.control_diff > 1.0e6 * ctrl.string_rotation_diff,
            "control ratio"
        );
        assert!(ctrl.p_left < 0.90, "P_L {}", ctrl.p_left);
        // 606-dim pure-state entropy FP64 floor; see s_full 5e-11 allowance.
        assert!(rows[0].s_left.abs() < 5.0e-11, "s_left0 {}", rows[0].s_left);
        for pair in rows.windows(2) {
            assert!(pair[1].s_left >= pair[0].s_left - 1.0e-12);
        }
        let strongest = rows
            .iter()
            .max_by(|a, b| a.gamma.total_cmp(&b.gamma))
            .unwrap();
        assert!(strongest.p_left < 0.98, "P_L {}", strongest.p_left);
    }

    #[test]
    fn a1_finite_buffer_locks() {
        let full = full_d6();
        let n = full.int_v.len();
        let faces = faces(&full, n);
        let v = 0.8_f64;
        let h0 = (0..n)
            .map(|u| {
                [
                    0.55 + 0.11 * (u as f64).sin(),
                    0.07 * ((u * 3 + 1) as f64).cos(),
                ]
            })
            .collect::<Vec<_>>();
        let a0 = (0..full.edges.len())
            .map(|eid| a_ext(&full, eid) + 0.13 * ((eid * 5 + 2) as f64).sin())
            .collect::<Vec<_>>();
        let (gh, ga) = gradients(&full, &h0, &a0, &faces, n, v);
        let eps = 1.0e-5;
        let mut mixed = 0.0_f64;
        for u in 0..n {
            for c in 0..2 {
                let mut hp = h0.clone();
                hp[u][c] += eps;
                let mut hm = h0.clone();
                hm[u][c] -= eps;
                let ep = energy(&full, &hp, &a0, &faces, n, v);
                let em = energy(&full, &hm, &a0, &faces, n, v);
                let num = (ep - em) / (2.0 * eps);
                let ana = gh[u][c];
                mixed = mixed.max((num - ana).abs() / (1.0 + ana.abs()));
            }
        }
        for (eid, &(u, vv)) in full.edges.iter().enumerate() {
            if u >= n || vv >= n || outer_edge(&full, eid) {
                continue;
            }
            let mut ap = a0.clone();
            ap[eid] += eps;
            let mut am = a0.clone();
            am[eid] -= eps;
            let ep = energy(&full, &h0, &ap, &faces, n, v);
            let em = energy(&full, &h0, &am, &faces, n, v);
            let num = (ep - em) / (2.0 * eps);
            let ana = ga[eid];
            mixed = mixed.max((num - ana).abs() / (1.0 + ana.abs()));
        }
        let mut dh = vec![[0.0; 2]; n];
        let mut da = vec![0.0; full.edges.len()];
        let mut nn = 0.0;
        for (u, d) in dh.iter_mut().enumerate() {
            *d = [((u * 7 + 1) as f64).sin(), ((u * 11 + 3) as f64).cos()];
            nn += d[0] * d[0] + d[1] * d[1];
        }
        for (eid, &(u, vv)) in full.edges.iter().enumerate() {
            if u < n && vv < n && !outer_edge(&full, eid) {
                da[eid] = ((eid * 13 + 5) as f64).sin();
                nn += da[eid] * da[eid];
            }
        }
        let inv = 1.0 / nn.sqrt();
        for x in &mut dh {
            x[0] *= inv;
            x[1] *= inv;
        }
        for x in &mut da {
            *x *= inv;
        }
        let mut hp = h0.clone();
        let mut hm = h0.clone();
        let mut ap = a0.clone();
        let mut am = a0.clone();
        for u in 0..n {
            hp[u] = [h0[u][0] + eps * dh[u][0], h0[u][1] + eps * dh[u][1]];
            hm[u] = [h0[u][0] - eps * dh[u][0], h0[u][1] - eps * dh[u][1]];
        }
        for eid in 0..full.edges.len() {
            ap[eid] = a0[eid] + eps * da[eid];
            am[eid] = a0[eid] - eps * da[eid];
        }
        let num = (energy(&full, &hp, &ap, &faces, n, v) - energy(&full, &hm, &am, &faces, n, v))
            / (2.0 * eps);
        let mut ana = 0.0;
        for u in 0..n {
            ana += gh[u][0] * dh[u][0] + gh[u][1] * dh[u][1];
        }
        for eid in 0..full.edges.len() {
            ana += ga[eid] * da[eid];
        }
        let dir = (num - ana).abs() / num.abs().max(1e-30);

        assert!(mixed < 1e-7, "mixed {mixed}");
        assert!(dir < 1e-8, "dir {dir}");
    }
}
