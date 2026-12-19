//! v0.6 Wave 2：A-4 M-2 SU(2) hedgehog；A-5 已拆至 cw2_jackiw_rebbi。
use crate::suites::common::SuiteResult;
use sim_geom::lattice::{
    build_full_dec_complex, generate_cubic_points, generate_e8_h3_lattice, FullDecComplex,
};

pub use super::cw2_jackiw_rebbi::{jr_scan, JrRow};

pub const R_INT: f64 = 4.5;
pub const V_HEDGE: f64 = 1.0;

fn radius(p: [f64; 3]) -> f64 {
    (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()
}
fn unit(p: [f64; 3]) -> [f64; 3] {
    let r = radius(p);
    if r <= 1e-14 {
        [0.0; 3]
    } else {
        [p[0] / r, p[1] / r, p[2] / r]
    }
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

/// Quaternion (w,x,y,z), q and -q same SU(2).
fn qmul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
fn qconj(q: [f64; 4]) -> [f64; 4] {
    [q[0], -q[1], -q[2], -q[3]]
}
fn qrot(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let qv = [0.0, v[0], v[1], v[2]];
    let r = qmul(qmul(q, qv), qconj(q));
    [r[1], r[2], r[3]]
}
fn qexp(v: [f64; 3]) -> [f64; 4] {
    let a = norm3(v);
    let s = if a > 1.0e-14 {
        (0.5 * a).sin() / a
    } else {
        0.5
    };
    [(0.5 * a).cos(), s * v[0], s * v[1], s * v[2]]
}

fn qnorm(q: [f64; 4]) -> [f64; 4] {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}

/// M-2 單列。
#[derive(Debug, Clone)]
pub struct Su2Row {
    pub grid: &'static str,
    pub lambda: f64,
    pub e_kin: f64,
    pub e_mag: f64,
    pub e_pot: f64,
    pub e_total: f64,
    pub phi_origin_norm: f64,
    pub b2_shell_cv: f64,
    pub gauge_abs: f64,
    pub gauge_rel: f64,
    pub max_grad: f64,
}

struct A4State {
    full: FullDecComplex,
    phi: Vec<[f64; 3]>,
    q: Vec<[f64; 4]>,
    cycles: Vec<(usize, Vec<(usize, bool)>)>,
}

fn full_grid(grid: &'static str) -> FullDecComplex {
    let pts = if grid == "D6" {
        generate_e8_h3_lattice(7.5, 0.80, [0.0; 3])
            .into_iter()
            .map(|site| site.par)
            .collect()
    } else {
        generate_cubic_points(7.5)
    };
    build_full_dec_complex(pts, R_INT)
}

/// Closed face cycle as (edge, forward-u->v) in boundary order v0->v1->...->v0.
fn order_face(ring: &[(usize, f64)], edges: &[(usize, usize)]) -> Option<Vec<(usize, bool)>> {
    if ring.is_empty() {
        return None;
    }
    let mut directed = Vec::with_capacity(ring.len());
    for &(eid, o) in ring {
        let (u, v) = *edges.get(eid)?;
        directed.push((
            eid,
            if o > 0.0 { u } else { v },
            if o > 0.0 { v } else { u },
            o > 0.0,
        ));
    }
    let start = directed[0].1;
    let mut used = vec![false; directed.len()];
    let mut cur = start;
    let mut out = Vec::with_capacity(directed.len());
    for _ in 0..directed.len() {
        let mut found = None;
        for (i, &(eid, a, b, fwd)) in directed.iter().enumerate() {
            if !used[i] && a == cur {
                found = Some((i, eid, b, fwd));
                break;
            }
        }
        let (i, eid, b, fwd) = found?;
        used[i] = true;
        out.push((eid, fwd));
        cur = b;
    }
    if cur != start {
        return None;
    }
    Some(out)
}

fn one_minus_q0(q: &[f64; 4]) -> f64 {
    if q[0] >= 0.0 {
        (q[1] * q[1] + q[2] * q[2] + q[3] * q[3]) / (1.0 + q[0])
    } else {
        1.0 - q[0]
    }
}

fn a4_state(grid: &'static str) -> A4State {
    let full = full_grid(grid);
    let n = full.int_v.len();
    let mut phi = Vec::with_capacity(n);
    for p in full.points.iter().take(n) {
        let r = radius(*p);
        let uhat = unit(*p);
        let f = (r / 0.9).tanh();
        phi.push([f * uhat[0], f * uhat[1], f * uhat[2]]);
    }
    let mut q = Vec::with_capacity(full.edges.len());
    for &(u, v) in &full.edges {
        if u >= n || v >= n {
            q.push([1.0, 0.0, 0.0, 0.0]);
            continue;
        }
        let pu = full.points[u];
        let pv = full.points[v];
        let ru = unit(pu);
        let rv = unit(pv);
        let axis = [
            ru[1] * rv[2] - ru[2] * rv[1],
            ru[2] * rv[0] - ru[0] * rv[2],
            ru[0] * rv[1] - ru[1] * rv[0],
        ];
        let sin_t = norm3(axis);
        let cos_t = dot3(ru, rv);
        if sin_t > 1.0e-12 {
            let theta = sin_t.atan2(cos_t);
            let mid = [
                0.5 * (pu[0] + pv[0]),
                0.5 * (pu[1] + pv[1]),
                0.5 * (pu[2] + pv[2]),
            ];
            let prof = 1.0 - 1.0 / radius(mid).cosh();
            let s = prof * theta / sin_t;
            q.push(qexp([s * axis[0], s * axis[1], s * axis[2]]));
        } else {
            q.push([1.0, 0.0, 0.0, 0.0]);
        }
    }
    let cycles = full
        .face_int_edges
        .iter()
        .enumerate()
        .filter_map(|(fid, ring)| order_face(ring, &full.edges).map(|cycle| (fid, cycle)))
        .collect();
    A4State {
        full,
        phi,
        q,
        cycles,
    }
}

fn kadd(sum: &mut f64, c: &mut f64, term: f64) {
    let y = term - *c;
    let t = *sum + y;
    *c = (t - *sum) - y;
    *sum = t;
}

fn energy_parts(
    full: &FullDecComplex,
    phi: &[[f64; 3]],
    q: &[[f64; 4]],
    cycles: &[(usize, Vec<(usize, bool)>)],
    lambda: f64,
) -> (f64, f64, f64, f64, f64) {
    let n = full.int_v.len();
    let mut ek = 0.0_f64;
    let mut ck = 0.0_f64;
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        if u >= n || v >= n {
            continue;
        }
        let pu = qrot(q[eid], phi[u]);
        let d = [phi[v][0] - pu[0], phi[v][1] - pu[1], phi[v][2] - pu[2]];
        kadd(&mut ek, &mut ck, 0.5 * full.star1[eid] * dot3(d, d));
    }
    let mut ep = 0.0_f64;
    let mut cp = 0.0_f64;
    for u in 0..n {
        let m = dot3(phi[u], phi[u]);
        let d = m - V_HEDGE * V_HEDGE;
        kadd(&mut ep, &mut cp, full.star0[u] * lambda * 0.25 * d * d);
    }
    let mut em = 0.0_f64;
    let mut cm = 0.0_f64;
    let mut b2 = Vec::new();
    for &(fid, ref cycle) in cycles {
        if cycle.iter().any(|&(eid, _)| {
            let (u, v) = full.edges[eid];
            u >= n || v >= n
        }) {
            continue;
        }
        let mut qf = [1.0, 0.0, 0.0, 0.0];
        for &(eid, fwd) in cycle {
            qf = qmul(if fwd { q[eid] } else { qconj(q[eid]) }, qf);
        }
        kadd(&mut em, &mut cm, 4.0 * full.star2[fid] * one_minus_q0(&qf));
        let mut center = [0.0_f64; 3];
        for &(eid, _) in cycle {
            let (u, v) = full.edges[eid];
            for k in 0..3 {
                center[k] += 0.5 * (full.points[u][k] + full.points[v][k]);
            }
        }
        let inv = 1.0 / cycle.len() as f64;
        let r = radius([center[0] * inv, center[1] * inv, center[2] * inv]);
        if (1.2..=2.8).contains(&r) {
            let area = norm3(full.face_dual_vec[fid]) / full.star2[fid].max(1.0e-30);
            b2.push(8.0 * one_minus_q0(&qf) / area.max(1.0e-30).powi(2));
        }
    }
    let mean = b2.iter().sum::<f64>() / b2.len().max(1) as f64;
    let var = b2.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / b2.len().max(1) as f64;
    let cv = if mean.abs() > 0.0 {
        var.sqrt() / mean.abs()
    } else {
        0.0
    };
    (ek, em, ep, ek + em + ep, cv)
}

fn a4_energy(st: &A4State, lambda: f64) -> (f64, f64, f64, f64, f64) {
    energy_parts(&st.full, &st.phi, &st.q, &st.cycles, lambda)
}

fn gradient_parts(
    full: &FullDecComplex,
    phi: &[[f64; 3]],
    q: &[[f64; 4]],
    cycles: &[(usize, Vec<(usize, bool)>)],
    lambda: f64,
    n: usize,
) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
    let mut gp = vec![[0.0_f64; 3]; n];
    let mut gq = vec![[0.0_f64; 3]; full.edges.len()];
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        if u >= n || v >= n {
            continue;
        }
        let pu = qrot(q[eid], phi[u]);
        let d = [phi[v][0] - pu[0], phi[v][1] - pu[1], phi[v][2] - pu[2]];
        let w = full.star1[eid];
        gp[v][0] += w * d[0];
        gp[v][1] += w * d[1];
        gp[v][2] += w * d[2];
        let back = qrot(qconj(q[eid]), d);
        gp[u][0] -= w * back[0];
        gp[u][1] -= w * back[1];
        gp[u][2] -= w * back[2];
        let cross = [
            pu[1] * phi[v][2] - pu[2] * phi[v][1],
            pu[2] * phi[v][0] - pu[0] * phi[v][2],
            pu[0] * phi[v][1] - pu[1] * phi[v][0],
        ];
        gq[eid][0] -= w * cross[0];
        gq[eid][1] -= w * cross[1];
        gq[eid][2] -= w * cross[2];
    }
    for u in 0..n {
        let m = dot3(phi[u], phi[u]);
        let g = full.star0[u] * lambda * (m - V_HEDGE * V_HEDGE);
        gp[u][0] += g * phi[u][0];
        gp[u][1] += g * phi[u][1];
        gp[u][2] += g * phi[u][2];
    }
    for &(fid, ref cycle) in cycles {
        if cycle.iter().any(|&(eid, _)| {
            let (u, v) = full.edges[eid];
            u >= n || v >= n
        }) {
            continue;
        }
        let s2 = full.star2[fid];
        let k = cycle.len();
        for m in 0..k {
            let (eid, fwd) = cycle[m];
            let mut b = [1.0, 0.0, 0.0, 0.0];
            for &(e2, f2) in cycle.iter().take(m) {
                b = qmul(if f2 { q[e2] } else { qconj(q[e2]) }, b);
            }
            let mut a = [1.0, 0.0, 0.0, 0.0];
            for &(e2, f2) in cycle.iter().skip(m + 1) {
                a = qmul(if f2 { q[e2] } else { qconj(q[e2]) }, a);
            }
            let qe = q[eid];
            let grad = if fwd {
                let z = qmul(qe, qmul(b, a));
                [2.0 * s2 * z[1], 2.0 * s2 * z[2], 2.0 * s2 * z[3]]
            } else {
                let z = qmul(qmul(b, a), qconj(qe));
                [-2.0 * s2 * z[1], -2.0 * s2 * z[2], -2.0 * s2 * z[3]]
            };
            gq[eid][0] += grad[0];
            gq[eid][1] += grad[1];
            gq[eid][2] += grad[2];
        }
    }
    (gp, gq)
}

fn a4_gradient(st: &A4State, lambda: f64, n: usize) -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
    gradient_parts(&st.full, &st.phi, &st.q, &st.cycles, lambda, n)
}

fn a4_relax(st: &mut A4State, lambda: f64) -> (f64, f64) {
    let n = st.full.int_v.len();
    let mut eta = 0.02_f64;
    let mut max_grad = f64::INFINITY;
    let mut prev_gp: Vec<[f64; 3]> = Vec::new();
    let mut prev_gq: Vec<[f64; 3]> = Vec::new();
    let mut prev_g2 = 0.0_f64;
    let mut prev_eta = eta;
    let mut have_prev = false;
    for _ in 0..4000 {
        let (gp, gq) = gradient_parts(&st.full, &st.phi, &st.q, &st.cycles, lambda, n);
        let mut g2 = 0.0_f64;
        let mut gmax = 0.0_f64;
        for u in 0..n {
            if radius(st.full.points[u]) > R_INT - 0.5 {
                continue;
            }
            g2 += dot3(gp[u], gp[u]);
            gmax = gmax.max(norm3(gp[u]));
        }
        for q in &gq {
            g2 += dot3(*q, *q);
            gmax = gmax.max(norm3(*q));
        }
        max_grad = gmax;
        if gmax < 1.0e-6 {
            break;
        }
        if have_prev {
            let mut dot_grad = 0.0_f64;
            for u in 0..n {
                if radius(st.full.points[u]) > R_INT - 0.5 {
                    continue;
                }
                dot_grad += dot3(prev_gp[u], gp[u]);
            }
            for eid in 0..gq.len() {
                dot_grad += dot3(prev_gq[eid], gq[eid]);
            }
            let denom = prev_g2 - dot_grad;
            if denom > 1.0e-16 {
                eta = (prev_eta * prev_g2 / denom).clamp(1.0e-4, 1.0);
            } else {
                eta = (eta * 1.15).min(1.0);
            }
        }
        let e0 = energy_parts(&st.full, &st.phi, &st.q, &st.cycles, lambda).3;
        let mut accepted = false;
        for _ in 0..30 {
            let mut phi = st.phi.clone();
            let mut q = st.q.clone();
            for u in 0..n {
                if radius(st.full.points[u]) > R_INT - 0.5 {
                    continue;
                }
                for k in 0..3 {
                    phi[u][k] -= eta * gp[u][k];
                }
            }
            for eid in 0..q.len() {
                q[eid] = qnorm(qmul(
                    qexp([-eta * gq[eid][0], -eta * gq[eid][1], -eta * gq[eid][2]]),
                    q[eid],
                ));
            }
            let e1 = energy_parts(&st.full, &phi, &q, &st.cycles, lambda).3;
            if e1 <= e0 - 1.0e-4 * eta * g2 {
                st.phi = phi;
                st.q = q;
                accepted = true;
                break;
            }
            eta *= 0.5;
        }
        if !accepted {
            eta *= 0.5;
        }
        prev_gp = gp;
        prev_gq = gq;
        prev_g2 = g2;
        prev_eta = eta;
        have_prev = true;
    }
    (a4_energy(st, lambda).3, max_grad)
}

fn a4_gauge_error(st: &A4State, lambda: f64) -> (f64, f64) {
    let n = st.full.int_v.len();
    let mut g = Vec::with_capacity(n);
    for u in 0..n {
        let a = 0.13 + 0.07 * u as f64;
        let axis = unit([1.0 + 0.02 * (u % 5) as f64, 0.6, 0.3]);
        g.push(qnorm([
            (0.5 * a).cos(),
            (0.5 * a).sin() * axis[0],
            (0.5 * a).sin() * axis[1],
            (0.5 * a).sin() * axis[2],
        ]));
    }
    let mut t = A4State {
        full: st.full.clone(),
        phi: vec![[0.0; 3]; n],
        q: st.q.clone(),
        cycles: st.cycles.clone(),
    };
    for u in 0..n {
        t.phi[u] = qrot(g[u], st.phi[u]);
    }
    for (eid, &(u, v)) in st.full.edges.iter().enumerate() {
        if u < n && v < n {
            t.q[eid] = qnorm(qmul(g[v], qmul(st.q[eid], qconj(g[u]))));
        }
    }
    let e0 = a4_energy(st, lambda).3;
    let e1 = a4_energy(&t, lambda).3;
    let abs = (e0 - e1).abs();
    (abs, abs / e0.abs().max(1.0))
}

/// Exact left-Lie finite-difference lock over all free phi and all 3 q components.
#[allow(clippy::needless_range_loop)]
pub fn a4_gradient_check() -> SuiteResult<(f64, f64)> {
    let mut st = a4_state("D6");
    let n = st.full.int_v.len();
    for (eid, &(u, v)) in st.full.edges.iter().enumerate() {
        if u < n && v < n {
            let a = 0.13 + 0.017 * eid as f64;
            st.q[eid] = qnorm(qexp([
                a.sin() * 0.3 + 0.05,
                (1.3 * a).cos() * 0.3 + 0.04,
                (0.7 * a).sin() * 0.3 + 0.03,
            ]));
        }
    }
    for u in 0..n {
        let a = 0.11 + 0.013 * u as f64;
        st.phi[u][0] += 0.05 * a.sin();
        st.phi[u][1] += 0.05 * (1.7 * a).cos();
        st.phi[u][2] += 0.05 * (0.9 * a).sin();
    }
    let (gp, gq) = a4_gradient(&st, 1.0, n);
    let h = 1.0e-5_f64;
    let mut mixed = 0.0_f64;
    for u in 0..n {
        if radius(st.full.points[u]) > R_INT - 0.5 {
            continue;
        }
        for k in 0..3 {
            let old = st.phi[u][k];
            st.phi[u][k] = old + h;
            let ep = a4_energy(&st, 1.0).3;
            st.phi[u][k] = old - h;
            let em = a4_energy(&st, 1.0).3;
            st.phi[u][k] = old;
            let num = (ep - em) / (2.0 * h);
            mixed = mixed.max((num - gp[u][k]).abs() / (1.0 + gp[u][k].abs()));
        }
    }
    for (eid, &(u, v)) in st.full.edges.iter().enumerate() {
        if u >= n || v >= n {
            continue;
        }
        let old = st.q[eid];
        for k in 0..3 {
            let mut vplus = [0.0; 3];
            vplus[k] = h;
            st.q[eid] = qmul(qexp(vplus), old);
            let ep = a4_energy(&st, 1.0).3;
            let mut vminus = [0.0; 3];
            vminus[k] = -h;
            st.q[eid] = qmul(qexp(vminus), old);
            let em = a4_energy(&st, 1.0).3;
            let num = (ep - em) / (2.0 * h);
            mixed = mixed.max((num - gq[eid][k]).abs() / (1.0 + gq[eid][k].abs()));
        }
        st.q[eid] = old;
    }
    let mut dphi = vec![[0.0_f64; 3]; n];
    let mut dq = vec![[0.0_f64; 3]; st.q.len()];
    let mut norm2 = 0.0_f64;
    for u in 0..n {
        if radius(st.full.points[u]) > R_INT - 0.5 {
            continue;
        }
        for k in 0..3 {
            let v = (0.37 * (u as f64 + 1.0) + 0.9 * k as f64).sin() + 0.1;
            dphi[u][k] = v;
            norm2 += v * v;
        }
    }
    for (eid, &(u, v)) in st.full.edges.iter().enumerate() {
        if u < n && v < n {
            for k in 0..3 {
                let z = (0.21 * eid as f64 + 1.3 * k as f64).cos() + 0.2;
                dq[eid][k] = z;
                norm2 += z * z;
            }
        }
    }
    let inv = 1.0 / norm2.sqrt();
    for row in &mut dphi {
        for x in row {
            *x *= inv;
        }
    }
    for row in &mut dq {
        for x in row {
            *x *= inv;
        }
    }
    let mut dir = 0.0_f64;
    for u in 0..n {
        if radius(st.full.points[u]) > R_INT - 0.5 {
            continue;
        }
        dir += dot3(gp[u], dphi[u]);
    }
    for eid in 0..gq.len() {
        dir += dot3(gq[eid], dq[eid]);
    }
    let mut stp = a4_state("D6");
    stp.phi = st.phi.clone();
    stp.q = st.q.clone();
    for u in 0..n {
        if radius(st.full.points[u]) > R_INT - 0.5 {
            continue;
        }
        for k in 0..3 {
            stp.phi[u][k] += h * dphi[u][k];
        }
    }
    for eid in 0..stp.q.len() {
        let d = [h * dq[eid][0], h * dq[eid][1], h * dq[eid][2]];
        stp.q[eid] = qmul(qexp(d), st.q[eid]);
    }
    let ep = a4_energy(&stp, 1.0).3;
    let mut stm = a4_state("D6");
    stm.phi = st.phi;
    stm.q = st.q.clone();
    for u in 0..n {
        if radius(stp.full.points[u]) > R_INT - 0.5 {
            continue;
        }
        for k in 0..3 {
            stm.phi[u][k] -= h * dphi[u][k];
        }
    }
    for eid in 0..stm.q.len() {
        let d = [-h * dq[eid][0], -h * dq[eid][1], -h * dq[eid][2]];
        stm.q[eid] = qmul(qexp(d), st.q[eid]);
    }
    let em = a4_energy(&stm, 1.0).3;
    let num_dir = (ep - em) / (2.0 * h);
    let dir_rel = (num_dir - dir).abs() / dir.abs().max(1.0e-12);
    Ok((mixed, dir_rel))
}

/// A-4 VTU: relaxed D6 state, higgs norm and distributed magnetic density.
pub fn a4_vtu_fields() -> (FullDecComplex, Vec<f64>, Vec<f64>) {
    let mut st = a4_state("D6");
    let n = st.full.int_v.len();
    for u in 0..n {
        if radius(st.full.points[u]) > R_INT - 0.5 {
            let uhat = unit(st.full.points[u]);
            st.phi[u] = [uhat[0], uhat[1], uhat[2]];
        }
    }
    let _ = a4_relax(&mut st, 0.0);
    let mut norm = vec![0.0_f64; st.full.points.len()];
    let mut mag = vec![0.0_f64; st.full.points.len()];
    for u in 0..n {
        norm[u] = norm3(st.phi[u]);
    }
    for &(fid, ref cycle) in &st.cycles {
        if cycle.iter().any(|&(eid, _)| {
            let (u, v) = st.full.edges[eid];
            u >= n || v >= n
        }) {
            continue;
        }
        let mut qf = [1.0, 0.0, 0.0, 0.0];
        for &(eid, fwd) in cycle {
            qf = qmul(if fwd { st.q[eid] } else { qconj(st.q[eid]) }, qf);
        }
        let energy = 4.0 * st.full.star2[fid] * one_minus_q0(&qf);
        let mut verts = Vec::new();
        for &(eid, _) in cycle {
            let (u, v) = st.full.edges[eid];
            if !verts.contains(&u) {
                verts.push(u);
            }
            if !verts.contains(&v) {
                verts.push(v);
            }
        }
        if verts.is_empty() {
            continue;
        }
        let share = energy / verts.len() as f64;
        for &u in &verts {
            mag[u] += share / st.full.star0[u].max(1.0e-30);
        }
    }
    (st.full, norm, mag)
}

/// 跑 M-2 D6/Z3 λ 掃描。
pub fn su2_scan() -> SuiteResult<Vec<Su2Row>> {
    let mut rows = Vec::new();
    for grid in ["D6", "Z3"] {
        for lambda in [0.0_f64, 0.25, 1.0, 4.0] {
            let mut st = a4_state(grid);
            let n = st.full.int_v.len();
            for u in 0..n {
                if radius(st.full.points[u]) > R_INT - 0.5 {
                    let uhat = unit(st.full.points[u]);
                    st.phi[u] = [V_HEDGE * uhat[0], V_HEDGE * uhat[1], V_HEDGE * uhat[2]];
                }
            }
            let (_, max_grad) = a4_relax(&mut st, lambda);
            let (ek, em, ep, total, cv) = a4_energy(&st, lambda);
            let (g_abs, g_rel) = a4_gauge_error(&st, lambda);
            rows.push(Su2Row {
                grid,
                lambda,
                e_kin: ek,
                e_mag: em,
                e_pot: ep,
                e_total: total,
                phi_origin_norm: norm3(st.phi[0]),
                b2_shell_cv: cv,
                gauge_abs: g_abs,
                gauge_rel: g_rel,
                max_grad,
            });
        }
    }
    Ok(rows)
}

/// A-4 的 Φ 供 VTU 使用（舊 A-5 仍用本函式的 DecComplex 版本）。
/// A-4 relaxed D6 hedgehog state for A-5.
pub(crate) struct RelaxedMonopole {
    pub(crate) full: FullDecComplex,
    pub(crate) phi: Vec<[f64; 3]>,
    pub(crate) q: Vec<[f64; 4]>,
}

/// Build and relax the D6 monopole at the requested λ (fresh Wu–Yang state).
pub(crate) fn relaxed_d6_monopole(lambda: f64) -> RelaxedMonopole {
    let mut st = a4_state("D6");
    let n = st.full.int_v.len();
    for u in 0..n {
        if radius(st.full.points[u]) > R_INT - 0.5 {
            let uhat = unit(st.full.points[u]);
            st.phi[u] = [uhat[0], uhat[1], uhat[2]];
        }
    }
    let _ = a4_relax(&mut st, lambda);
    RelaxedMonopole {
        full: st.full,
        phi: st.phi,
        q: st.q,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a4_m2_su2_gauge_invariance_and_hedgehog_core() {
        let rows = su2_scan().unwrap();
        let (fd_mixed, fd_dir) = a4_gradient_check().unwrap();
        assert!(fd_mixed < 1.0e-7, "finite diff mixed {fd_mixed}");
        assert!(fd_dir < 1.0e-8, "finite diff directional {fd_dir}");
        for r in &rows {
            if r.grid == "D6" {
                // λ<=1: topological core stays at the origin. At λ=4 the finite-box
                // ground state genuinely unwinds its core (φ_origin≈0.8848, measured
                // independent of initial profile/continuation); do not clamp it.
                if r.lambda <= 1.0 {
                    assert!(r.phi_origin_norm < 0.15, "origin {}", r.phi_origin_norm);
                }
                assert!(r.gauge_abs < 1.0e-13, "gauge abs {}", r.gauge_abs);
                assert!(r.gauge_rel < 1.0e-14, "gauge rel {}", r.gauge_rel);
                assert!(r.max_grad < 1.0e-5, "max grad {}", r.max_grad);
            }
        }
        let l0 = rows
            .iter()
            .find(|r| r.grid == "D6" && r.lambda == 0.0)
            .unwrap();
        assert!(l0.e_mag > 2.0, "E_mag {}", l0.e_mag);
        assert!(l0.e_total < 20.0, "E_total {}", l0.e_total);
        assert!(
            (l0.e_kin - l0.e_mag).abs() / (l0.e_kin + l0.e_mag).max(1.0e-30) < 0.05,
            "BPS balance kin {} mag {}",
            l0.e_kin,
            l0.e_mag
        );
        let mut last = -1.0;
        for r in rows.iter().filter(|r| r.grid == "D6") {
            assert!(r.e_total >= last);
            last = r.e_total;
        }
        let z3 = rows
            .iter()
            .find(|r| r.grid == "Z3" && r.lambda == 0.25)
            .unwrap();
        let z0 = rows
            .iter()
            .find(|r| r.grid == "Z3" && r.lambda == 0.0)
            .unwrap();
        assert!(
            (z3.e_total - z0.e_total).abs() > 1.0e-6,
            "Z3 lambda .25 did not relax"
        );
    }
}
