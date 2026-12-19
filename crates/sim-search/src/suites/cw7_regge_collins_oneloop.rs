//! v0.7-W4 Wall 4（`QG-3B`）：內稟 `P1` FEM／Whitney 1-形式與單圈 Collins 光速（純 Zone B）。
//! `GAMMA_STATIC = f64::INFINITY` 標記 `static_flat`；`delta_c2_collins = |mean c_EM² − mean c_scalar²|`；`delta_c2_spin_unnorm` 以 `2ΔS^(1)` 計；`aniso_ratio_vs_static` 為光子各向異性比；純量波包分母用一致 P1 質量，`R_deep_max` 取深層內域邊端點最大半徑。
#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]

use crate::suites::common::{SuiteError, SuiteResult};
use crate::suites::cw5_regge_ensemble::{build_mesh, MeshKind, LAMBDA_V, MU_B};
use crate::suites::cw5_regge_hessian::{
    analyze_flat_hessian, gather_deep, hessian_analysis, project_fluctuation,
};
use crate::suites::cw5_regge_hmc::{run_hmc, HmcParams};
use crate::ComputeBackend;
use sim_geom::regge::{simplex_geom, ReggeActionParams, ReggeError, SimplicialComplex};
use std::collections::{BTreeMap, VecDeque};
use std::f64::consts::PI;
pub const G_LOOP: f64 = 0.4;
pub const M_F: f64 = 0.5;
pub const K0_WAVE: f64 = 0.30;
pub const R_SUPP_FRACTION: f64 = 0.85;
pub const GAMMA_STATIC: f64 = f64::INFINITY;
const LOCAL_ENDPOINTS: [[usize; 2]; 6] = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];
// Lean4-Anchor: E8Simulator.ReggeGeometry.whitney_tet_curl_annihilates_grad
const CURL_C: [[f64; 3]; 6] = [
    [0.0, -2.0, 2.0],
    [2.0, 0.0, -2.0],
    [-2.0, 2.0, 0.0],
    [0.0, 0.0, 2.0],
    [0.0, -2.0, 0.0],
    [2.0, 0.0, 0.0],
];
const EDGE_D: [[f64; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [-1.0, 1.0, 0.0],
    [-1.0, 0.0, 1.0],
    [0.0, -1.0, 1.0],
];

fn to_suite(error: ReggeError) -> SuiteError {
    SuiteError::Numeric(format!("regge: {error}"))
}
fn sure(ok: bool) -> SuiteResult<()> {
    ok.then_some(())
        .ok_or_else(|| SuiteError::Numeric("invalid numeric state".into()))
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let n = norm(a);
    scale(a, 1.0 / n)
}
fn edge_length(complex: &SimplicialComplex, u: usize, v: usize) -> SuiteResult<f64> {
    let pair = if u < v { [u, v] } else { [v, u] };
    match complex.edges.binary_search(&pair) {
        Ok(index) => Ok(complex.flat_lengths[index]),
        Err(_) => Err(SuiteError::InvalidInput("missing edge".into())),
    }
}
fn face_of(tet: &[usize; 4], opp: usize) -> [usize; 3] {
    let mut face = [0usize; 3];
    let mut k = 0;
    for (i, &v) in tet.iter().enumerate() {
        if i != opp {
            face[k] = v;
            k += 1;
        }
    }
    face
}

fn place_opposite(face: [[f64; 3]; 3], po: [f64; 3], lens: [f64; 3]) -> SuiteResult<[f64; 3]> {
    let (pa, pb, pc) = (face[0], face[1], face[2]);
    let (la, lb, lc) = (lens[0], lens[1], lens[2]);
    let ab = sub(pb, pa);
    let len = norm(ab);
    let raw = cross(ab, sub(pc, pa));
    let area2 = norm(raw);
    sure(len > 0.0 && area2 > 0.0)?;
    let e1 = scale(ab, 1.0 / len);
    let normal = scale(raw, 1.0 / area2);
    let e2 = cross(normal, e1);
    let w = sub(pc, pa);
    let (c1, c2) = (dot(w, e1), dot(w, e2));
    sure(c2.abs() > 0.0)?;
    let x = (la * la + len * len - lb * lb) / (2.0 * len);
    let y = (la * la - lc * lc + c1 * c1 + c2 * c2 - 2.0 * x * c1) / (2.0 * c2);
    let z2 = la * la - x * x - y * y;
    sure(z2 >= -1.0e-9 * la * la.max(1.0))?;
    let sign = if dot(sub(po, pa), normal) > 0.0 {
        -1.0
    } else {
        1.0
    };
    let base = add(add(pa, scale(e1, x)), scale(e2, y));
    Ok(add(base, scale(normal, sign * z2.max(0.0).sqrt())))
}

pub fn flat_embedding_error(complex: &SimplicialComplex, pos: &[[f64; 3]]) -> f64 {
    let edge_err = |(i, e): (usize, &[usize; 2])| {
        (norm(sub(pos[e[1]], pos[e[0]])) - complex.flat_lengths[i]).abs()
    };
    complex
        .edges
        .iter()
        .enumerate()
        .map(edge_err)
        .fold(0.0_f64, f64::max)
}

/// BFS 平直座標重建；減質心且全邊誤差 `< 1e-11`。
pub fn reconstruct_flat_positions(complex: &SimplicialComplex) -> SuiteResult<Vec<[f64; 3]>> {
    sure(!complex.tets.is_empty())?;
    let nv = complex.num_vertices;
    let mut faces: BTreeMap<[usize; 3], Vec<(usize, usize)>> = BTreeMap::new();
    complex.tets.iter().enumerate().for_each(|(tid, tet)| {
        (0..4).for_each(|opp| faces.entry(face_of(tet, opp)).or_default().push((tid, opp)));
    });
    let mut pos = vec![[0.0_f64; 3]; nv];
    let seed = complex.tets[0];
    let len = |u: usize, v: usize| edge_length(complex, u, v);
    let l01 = len(seed[0], seed[1])?;
    sure(l01 > 0.0)?;
    let l02 = len(seed[0], seed[2])?;
    let l12 = len(seed[1], seed[2])?;
    let x2 = (l02 * l02 + l01 * l01 - l12 * l12) / (2.0 * l01);
    let y2 = (l02 * l02 - x2 * x2).max(0.0).sqrt();
    let l03 = len(seed[0], seed[3])?;
    let l13 = len(seed[1], seed[3])?;
    let l23 = len(seed[2], seed[3])?;
    let x3 = (l03 * l03 + l01 * l01 - l13 * l13) / (2.0 * l01);
    let y3 = ((l03 * l03 + l02 * l02 - l23 * l23) / 2.0 - x3 * x2) / y2;
    pos[seed[0]] = [0.0; 3];
    pos[seed[1]] = [l01, 0.0, 0.0];
    pos[seed[2]] = [x2, y2, 0.0];
    pos[seed[3]] = [x3, y3, (l03 * l03 - x3 * x3 - y3 * y3).max(0.0).sqrt()];
    let mut assigned = vec![false; complex.tets.len()];
    assigned[0] = true;
    let mut placed = vec![false; nv];
    seed.iter().for_each(|&v| placed[v] = true);
    let mut queue = VecDeque::from([0usize]);
    while let Some(tid) = queue.pop_front() {
        let tet = complex.tets[tid];
        for opp in 0..4 {
            let face = face_of(&tet, opp);
            let Some(list) = faces.get(&face) else {
                continue;
            };
            for &(nid, _) in list {
                if nid == tid || assigned[nid] {
                    continue;
                }
                let child = complex.tets[nid];
                let find_v = |t: &[usize; 4]| t.iter().copied().find(|v| !face.contains(v));
                let d = find_v(&child).ok_or(SuiteError::Geometry("face".into()))?;
                if placed[d] {
                    assigned[nid] = true;
                    queue.push_back(nid);
                    continue;
                }
                let po = find_v(&tet).ok_or(SuiteError::Geometry("face".into()))?;
                let lens = [len(face[0], d)?, len(face[1], d)?, len(face[2], d)?];
                let face_pos = [pos[face[0]], pos[face[1]], pos[face[2]]];
                pos[d] = place_opposite(face_pos, pos[po], lens)?;
                placed[d] = true;
                assigned[nid] = true;
                queue.push_back(nid);
            }
        }
    }
    sure(assigned.iter().all(|&flag| flag))?;
    let centroid = [0usize, 1, 2].map(|k| pos.iter().map(|p| p[k]).sum::<f64>() / nv as f64);
    pos.iter_mut()
        .for_each(|p| (0..3).for_each(|k| p[k] -= centroid[k]));
    let be = flat_embedding_error(complex, &pos);
    sure(be < 1.0e-11)?;
    Ok(pos)
}

pub struct SparseSym {
    n: usize,
    rows: Vec<Vec<(usize, f64)>>,
}
impl SparseSym {
    fn zero(n: usize) -> Self {
        Self {
            n,
            rows: vec![Vec::new(); n],
        }
    }
    fn push(&mut self, row: usize, col: usize, value: f64) {
        if value != 0.0 {
            self.rows[row].push((col, value));
        }
    }
    fn finalize(&mut self) -> SuiteResult<()> {
        for row in &mut self.rows {
            row.sort_unstable_by_key(|&(col, _)| col);
            let mut merged: Vec<(usize, f64)> = Vec::with_capacity(row.len());
            for &(col, value) in row.iter() {
                sure(value.is_finite())?;
                match merged.last_mut() {
                    Some(last) if last.0 == col => last.1 += value,
                    _ => merged.push((col, value)),
                }
            }
            merged.retain(|&(_, value)| value != 0.0);
            *row = merged;
        }
        Ok(())
    }
    pub fn mul(&self, x: &[f64]) -> Vec<f64> {
        (0..self.n)
            .map(|i| self.rows[i].iter().map(|&(j, v)| v * x[j]).sum())
            .collect()
    }
    pub fn quadratic(&self, x: &[f64]) -> f64 {
        let y = self.mul(x);
        x.iter().zip(y.iter()).map(|(a, b)| a * b).sum()
    }
    pub fn to_dense(&self) -> Vec<f64> {
        let mut dense = vec![0.0_f64; self.n * self.n];
        self.rows.iter().enumerate().for_each(|(i, row)| {
            row.iter().for_each(|&(j, v)| dense[i * self.n + j] += v);
        });
        dense
    }
}

pub struct Operators {
    pub m0_diag: Vec<f64>,
    pub k0: SparseSym,
    pub s1: SparseSym,
    pub m1: SparseSym,
    pub delta_k0: SparseSym,
    pub delta_s1: SparseSym,
    pub m0_consistent: SparseSym,
    pub local_m1: Vec<[[f64; 6]; 6]>,
    pub local_s1: Vec<[[f64; 6]; 6]>,
    pub local_delta_s1: Vec<[[f64; 6]; 6]>,
}
struct TetData {
    vol: f64,
    g: [[f64; 3]; 3],
    s: [f64; 6],
}

fn gram3(s: &[f64; 6]) -> [[f64; 3]; 3] {
    let h = |a: f64, b: f64, c: f64| 0.5 * (a + b - c);
    [
        [s[0], h(s[0], s[1], s[3]), h(s[0], s[2], s[4])],
        [h(s[0], s[1], s[3]), s[1], h(s[1], s[2], s[5])],
        [h(s[0], s[2], s[4]), h(s[1], s[2], s[5]), s[2]],
    ]
}
fn bilinear(g: &[[f64; 3]; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let mut total = 0.0_f64;
    for i in 0..3 {
        for j in 0..3 {
            total += a[i] * g[i][j] * b[j];
        }
    }
    total
}
fn s1_block(vol: f64, g: &[[f64; 3]; 3]) -> [[f64; 6]; 6] {
    std::array::from_fn(|m| {
        std::array::from_fn(|n| bilinear(g, CURL_C[m], CURL_C[n]) / (36.0 * vol))
    })
}
fn m1_block(vol: f64, m: &[[f64; 4]; 4]) -> [[f64; 6]; 6] {
    let delta = |x: bool| if x { 1.0 } else { 0.0 };
    std::array::from_fn(|mm| {
        let (a, b) = (LOCAL_ENDPOINTS[mm][0], LOCAL_ENDPOINTS[mm][1]);
        std::array::from_fn(|nn| {
            let (c, d) = (LOCAL_ENDPOINTS[nn][0], LOCAL_ENDPOINTS[nn][1]);
            let value = (1.0 + delta(a == c)) * m[b][d]
                - (1.0 + delta(a == d)) * m[b][c]
                - (1.0 + delta(b == c)) * m[a][d]
                + (1.0 + delta(b == d)) * m[a][c];
            vol / 20.0 * value
        })
    })
}
fn interior_vertex_map(complex: &SimplicialComplex) -> (Vec<usize>, usize) {
    let mut interior = vec![true; complex.num_vertices];
    for (i, e) in complex.edges.iter().enumerate() {
        if !complex.is_interior_edge[i] {
            interior[e[0]] = false;
            interior[e[1]] = false;
        }
    }
    let mut map = vec![usize::MAX; complex.num_vertices];
    let mut count = 0usize;
    for (v, &flag) in interior.iter().enumerate() {
        if flag {
            map[v] = count;
            count += 1;
        }
    }
    (map, count)
}

impl Operators {
    pub fn zero(complex: &SimplicialComplex) -> Self {
        let nt = complex.tets.len();
        Self {
            m0_diag: vec![0.0; complex.num_vertices],
            k0: SparseSym::zero(complex.num_vertices),
            s1: SparseSym::zero(complex.edges.len()),
            m1: SparseSym::zero(complex.edges.len()),
            delta_k0: SparseSym::zero(complex.num_vertices),
            delta_s1: SparseSym::zero(complex.edges.len()),
            m0_consistent: SparseSym::zero(complex.num_vertices),
            local_m1: vec![[[0.0; 6]; 6]; nt],
            local_s1: vec![[[0.0; 6]; 6]; nt],
            local_delta_s1: vec![[[0.0; 6]; 6]; nt],
        }
    }

    pub fn accumulate(
        &mut self,
        complex: &SimplicialComplex,
        sigma: &[f64],
        weight: f64,
        g_loop: f64,
        backend: &ComputeBackend,
    ) -> SuiteResult<()> {
        sure(sigma.len() == complex.edges.len() && weight.is_finite() && g_loop.is_finite())?;
        let nv = complex.num_vertices;
        let (imap, n_int) = interior_vertex_map(complex);
        let mut m0 = vec![0.0_f64; nv];
        let mut k_int = vec![0.0_f64; n_int * n_int];
        let mut tet_data = Vec::with_capacity(complex.tets.len());
        for (tid, tet) in complex.tets.iter().enumerate() {
            let s = std::array::from_fn(|k| (2.0 * sigma[complex.tet_edges[tid][k]]).exp());
            sure(s.iter().all(|v| v.is_finite() && *v > 0.0))?;
            let geom = simplex_geom(s).map_err(to_suite)?;
            let (vol, m) = (geom.volume, geom.face_gram_m);
            let g = gram3(&s);
            tet.iter().for_each(|&v| m0[v] += 0.25 * vol);
            let wt = weight * vol;
            let m0v = |i: usize, j: usize| weight * vol * if i == j { 0.1 } else { 0.05 };
            (0..4).for_each(|i| {
                (0..4).for_each(|j| self.m0_consistent.push(tet[i], tet[j], m0v(i, j)))
            });
            (0..4).for_each(|i| (0..4).for_each(|j| self.k0.push(tet[i], tet[j], wt * m[i][j])));
            let lt: [usize; 4] = std::array::from_fn(|i| imap[tet[i]]);
            (0..4).for_each(|i| {
                (0..4).for_each(|j| {
                    if lt[i] != usize::MAX && lt[j] != usize::MAX {
                        k_int[lt[i] * n_int + lt[j]] += vol * m[i][j];
                    }
                });
            });
            let (sb, mb) = (s1_block(vol, &g), m1_block(vol, &m));
            let edges = &complex.tet_edges[tid];
            for a in 0..6 {
                for b in 0..6 {
                    let sv = weight * sb[a][b];
                    let mv = weight * mb[a][b];
                    self.s1.push(edges[a], edges[b], sv);
                    self.m1.push(edges[a], edges[b], mv);
                    self.local_s1[tid][a][b] += sv;
                    self.local_m1[tid][a][b] += mv;
                }
            }
            tet_data.push(TetData { vol, g, s });
        }
        self.m0_diag
            .iter_mut()
            .zip(&m0)
            .for_each(|(dst, &src)| *dst += weight * src);
        if g_loop == 0.0 {
            return Ok(());
        }
        sure(n_int > 0)?;
        let interior_mass: Vec<f64> = (0..nv)
            .filter(|&v| imap[v] != usize::MAX)
            .map(|v| m0[v])
            .collect();
        sure(interior_mass.iter().all(|&m| m > 0.0 && m.is_finite()))?;
        let inv_sqrt: Vec<f64> = interior_mass.iter().map(|m| 1.0 / m.sqrt()).collect();
        let mut a: Vec<f64> = (0..n_int * n_int)
            .map(|idx| k_int[idx] * inv_sqrt[idx / n_int] * inv_sqrt[idx % n_int])
            .collect();
        (0..n_int).for_each(|i| a[i * n_int + i] += M_F * M_F);
        let (evals, evecs) = backend
            .symmetric()
            .solve_real_symmetric(n_int, &a)
            .map_err(|message| SuiteError::Eigensolver(message.to_string()))?;
        sure(evals.len() == n_int && evecs.len() == n_int * n_int)?;
        let mut ainv = vec![0.0_f64; n_int * n_int];
        for (k, &lambda) in evals.iter().enumerate() {
            sure(lambda > 0.0 && lambda.is_finite())?;
            let inv = 1.0 / lambda;
            let vk = &evecs[k * n_int..(k + 1) * n_int];
            (0..n_int).for_each(|i| {
                (0..=i).for_each(|j| ainv[i * n_int + j] += inv * vk[i] * vk[j]);
            });
        }
        let mut gtilde = vec![0.0_f64; n_int * n_int];
        (0..n_int).for_each(|i| {
            (0..=i).for_each(|j| {
                gtilde[i * n_int + j] = ainv[i * n_int + j] * inv_sqrt[i] * inv_sqrt[j];
            });
        });
        (0..n_int).for_each(|i| {
            (0..i).for_each(|j| gtilde[j * n_int + i] = gtilde[i * n_int + j]);
        });
        let g2 = g_loop * g_loop;
        for (tid, tet) in complex.tets.iter().enumerate() {
            let data = &tet_data[tid];
            let vol = data.vol;
            let bubble: [f64; 6] = std::array::from_fn(|k| {
                let (lp, lq) = (
                    imap[tet[LOCAL_ENDPOINTS[k][0]]],
                    imap[tet[LOCAL_ENDPOINTS[k][1]]],
                );
                if lp == usize::MAX || lq == usize::MAX {
                    0.0
                } else {
                    let value = gtilde[lp * n_int + lq];
                    value * value
                }
            });
            let mut dk = [[0.0_f64; 4]; 4];
            (0..6).for_each(|k| {
                let (p, q) = (LOCAL_ENDPOINTS[k][0], LOCAL_ENDPOINTS[k][1]);
                let w = g2 * (vol / 6.0) * bubble[k] / data.s[k];
                dk[p][p] += w;
                dk[q][q] += w;
                dk[p][q] -= w;
                dk[q][p] -= w;
            });
            (0..4).for_each(|i| {
                (0..4).for_each(|j| self.delta_k0.push(tet[i], tet[j], weight * dk[i][j]));
            });
            let sb = s1_block(vol, &data.g);
            let cgd: [[f64; 6]; 6] = std::array::from_fn(|mm| {
                std::array::from_fn(|k| bilinear(&data.g, CURL_C[mm], EDGE_D[k]))
            });
            let sum_b: f64 = bubble.iter().sum();
            let edges = &complex.tet_edges[tid];
            for mm in 0..6 {
                for nn in 0..6 {
                    let mut second = 0.0_f64;
                    for k in 0..6 {
                        second += (bubble[k] / data.s[k]) * cgd[mm][k] * cgd[nn][k];
                    }
                    let value =
                        weight * 0.5 * g2 * ((sum_b / 6.0) * sb[mm][nn] - second / (216.0 * vol));
                    self.delta_s1.push(edges[mm], edges[nn], value);
                    self.local_delta_s1[tid][mm][nn] += value;
                }
            }
        }
        Ok(())
    }

    fn finish(mut self) -> SuiteResult<Self> {
        self.m0_consistent.finalize()?;
        self.k0.finalize()?;
        self.s1.finalize()?;
        self.m1.finalize()?;
        self.delta_k0.finalize()?;
        self.delta_s1.finalize()?;
        Ok(self)
    }
}

pub fn assemble_operators(
    complex: &SimplicialComplex,
    sigma: &[f64],
    g_loop: f64,
    backend: &ComputeBackend,
) -> SuiteResult<Operators> {
    let mut ops = Operators::zero(complex);
    ops.accumulate(complex, sigma, 1.0, g_loop, backend)?;
    ops.finish()
}
pub fn average_operators(
    complex: &SimplicialComplex,
    samples: &[Vec<f64>],
    g_loop: f64,
    backend: &ComputeBackend,
) -> SuiteResult<Operators> {
    sure(!samples.is_empty())?;
    let weight = 1.0 / samples.len() as f64;
    let mut ops = Operators::zero(complex);
    for sample in samples {
        ops.accumulate(complex, sample, weight, g_loop, backend)?;
    }
    ops.finish()
}

#[derive(Clone, Copy)]
pub struct DirectionalSpeeds {
    pub scalar_mean: f64,
    pub scalar_aniso: f64,
    pub em_mean: f64,
    pub em_aniso: f64,
    pub delta_c2_collins: f64,
    pub delta_c2_spin_unnorm: f64,
}
/// 12 方向零包絡誤差相速度平方（緊支撐 `w(r)=cos²(πr/(2R_supp))`，`R_supp=0.85 R_deep_max`）。
#[rustfmt::skip]
pub fn measure_speeds(ops: &Operators, complex: &SimplicialComplex, positions: &[[f64; 3]]) -> SuiteResult<DirectionalSpeeds> {
    let (nv, ne) = (ops.m0_diag.len(), ops.m1.n);
    sure(positions.len() == nv && complex.num_vertices == nv && complex.edges.len() == ne)?;
    let mut deep_ep = vec![false; nv];
    for (i, e) in complex.edges.iter().enumerate() {
        if complex.is_deep_interior_edge[i] { deep_ep[e[0]] = true; deep_ep[e[1]] = true; }
    }
    let r_deep_max = (0..nv).filter(|&v| deep_ep[v]).map(|v| norm(positions[v])).fold(0.0_f64, f64::max);
    sure(r_deep_max > 0.0)?;
    let r_supp = R_SUPP_FRACTION * r_deep_max;
    let env = |r: f64| { let c = (PI * r / (2.0 * r_supp)).cos(); if r < r_supp { c * c } else { 0.0 } };
    let golden = 0.5 * (1.0 + 5.0_f64.sqrt());
    let directions: Vec<[f64; 3]> = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
        .iter()
        .flat_map(|&(s1, s2)| [[0.0, s1, s2 * golden], [s1, s2 * golden, 0.0], [s2 * golden, 0.0, s1]])
        .map(unit)
        .collect();
    let w: Vec<f64> = positions.iter().map(|p| env(norm(*p))).collect();
    let midpoints: Vec<[f64; 3]> = complex.edges.iter().map(|e| scale(add(positions[e[0]], positions[e[1]]), 0.5)).collect();
    let deltas: Vec<[f64; 3]> = complex.edges.iter().map(|e| sub(positions[e[1]], positions[e[0]])).collect();
    let env_edge: Vec<f64> = midpoints.iter().map(|m| env(norm(*m))).collect();
    let m0_w2: f64 = ops.m0_consistent.quadratic(&w);
    let denom_scalar = K0_WAVE * K0_WAVE * m0_w2;
    sure(denom_scalar > 0.0 && denom_scalar.is_finite())?;
    let subtract = ops.k0.quadratic(&w) + ops.delta_k0.quadratic(&w);
    let dirs = directions.len();
    let (mut scalar, mut em, mut em_unnorm) = (vec![0.0_f64; dirs], vec![0.0_f64; dirs], vec![0.0_f64; dirs]);
    for (d, n) in directions.into_iter().enumerate() {
        let refv = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let pol = unit(cross(n, refv));
        let pr: Vec<f64> = positions.iter().enumerate().map(|(v, p)| w[v] * (K0_WAVE * dot(n, *p)).cos()).collect();
        let pi: Vec<f64> = positions.iter().enumerate().map(|(v, p)| w[v] * (K0_WAVE * dot(n, *p)).sin()).collect();
        let num = ops.k0.quadratic(&pr) + ops.k0.quadratic(&pi) + ops.delta_k0.quadratic(&pr) + ops.delta_k0.quadratic(&pi) - subtract;
        scalar[d] = num / denom_scalar;
        let a0: Vec<f64> = (0..ne).map(|i| env_edge[i] * dot(pol, deltas[i])).collect();
        let ar: Vec<f64> = (0..ne).map(|i| a0[i] * (K0_WAVE * dot(n, midpoints[i])).cos()).collect();
        let ai: Vec<f64> = (0..ne).map(|i| a0[i] * (K0_WAVE * dot(n, midpoints[i])).sin()).collect();
        let tree = ops.s1.quadratic(&ar) + ops.s1.quadratic(&ai) - ops.s1.quadratic(&a0);
        let lp = ops.delta_s1.quadratic(&ar) + ops.delta_s1.quadratic(&ai) - ops.delta_s1.quadratic(&a0);
        let denom_em = K0_WAVE * K0_WAVE * ops.m1.quadratic(&a0);
        sure(denom_em > 0.0 && denom_em.is_finite())?;
        em[d] = (tree + lp) / denom_em;
        em_unnorm[d] = (tree + 2.0 * lp) / denom_em;
    }
    sure(scalar.iter().chain(em.iter()).chain(em_unnorm.iter()).all(|v| v.is_finite()))?;
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let aniso = |v: &[f64], m: f64| {
        let hi = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let lo = v.iter().copied().fold(f64::INFINITY, f64::min);
        if m == 0.0 { 0.0 } else { (hi - lo) / m }
    };
    let (scalar_mean, em_mean, em_unnorm_mean) = (mean(&scalar), mean(&em), mean(&em_unnorm));
    Ok(DirectionalSpeeds {
        scalar_mean,
        scalar_aniso: aniso(&scalar, scalar_mean),
        em_mean,
        em_aniso: aniso(&em, em_mean),
        delta_c2_collins: (em_mean - scalar_mean).abs(),
        delta_c2_spin_unnorm: (em_unnorm_mean - scalar_mean).abs(),
    })
}

pub struct Table3Row {
    pub mesh: &'static str,
    pub gamma: f64,
    pub rms_phys: f64,
    pub eps_rms: f64,
    pub c2_sc_mean: f64,
    pub c2_sc_aniso: f64,
    pub c2_em_mean: f64,
    pub c2_em_aniso: f64,
    pub delta_c2_collins: f64,
    pub delta_c2_spin_unnorm: f64,
    pub aniso_ratio_vs_static: f64,
}
pub struct Table4Row {
    pub item: &'static str,
    pub value: f64,
}
const TABLE3_MESHES: [(u64, MeshKind); 3] = [
    (0xC3B0_0001, MeshKind::D6),
    (0xC3B0_0002, MeshKind::CubicZ3),
    (0xC3B0_0003, MeshKind::Poisson),
];

pub fn table3(backend: &ComputeBackend) -> SuiteResult<Vec<Table3Row>> {
    let mut rows = Vec::with_capacity(12);
    for (mi, &(seed, kind)) in TABLE3_MESHES.iter().enumerate() {
        let complex = build_mesh(kind, 6.0, seed)?;
        let positions = reconstruct_flat_positions(&complex)?;
        let flat = complex.flat_sigma();
        let static_ops = assemble_operators(&complex, &flat, G_LOOP, backend)?;
        let static_sp = measure_speeds(&static_ops, &complex, &positions)?;
        let free: Vec<usize> = (0..complex.edges.len())
            .filter(|&e| complex.is_deep_interior_edge[e])
            .collect();
        let flat_hessian = analyze_flat_hessian(&complex)?;
        let analysis = hessian_analysis(&flat_hessian, backend)?;
        for (gi, &gamma) in [GAMMA_STATIC, 2.0, 0.5, 0.15].iter().enumerate() {
            let (mut rms_phys, mut eps_rms) = (0.0, 0.0);
            let sp = if gamma.is_finite() {
                let action = ReggeActionParams {
                    gamma_r2: gamma,
                    lambda_vol: LAMBDA_V,
                    mu_barrier: MU_B,
                    ..ReggeActionParams::default()
                };
                let params = HmcParams {
                    action,
                    burn_in: 80,
                    production: 120,
                    eps_init: 0.02,
                    seed: 0xC7_0100 + (mi * 16 + gi) as u64,
                    pre_minimize_steps: 200,
                    ..HmcParams::default()
                };
                let ensemble = run_hmc(&complex, &flat, &free, &params)?;
                let ns = ensemble.samples.len() as f64;
                let mean_deep: Vec<f64> = flat_hessian
                    .deep_edges
                    .iter()
                    .map(|&e| ensemble.samples.iter().map(|s| s[e]).sum::<f64>() / ns)
                    .collect();
                let phys2: f64 = ensemble
                    .samples
                    .iter()
                    .map(|sample| {
                        let deep = gather_deep(&flat_hessian, sample);
                        let delta: Vec<f64> =
                            deep.iter().zip(&mean_deep).map(|(a, b)| a - b).collect();
                        let p = project_fluctuation(&analysis, &delta).0;
                        p * p
                    })
                    .sum();
                rms_phys = (phys2 / ns).sqrt();
                eps_rms = ensemble.eps_rms_series.iter().sum::<f64>()
                    / ensemble.eps_rms_series.len().max(1) as f64;
                let dyn_ops = average_operators(&complex, &ensemble.samples, G_LOOP, backend)?;
                measure_speeds(&dyn_ops, &complex, &positions)?
            } else {
                static_sp
            };
            let ratio = if !gamma.is_finite() {
                1.0
            } else if static_sp.em_aniso > 0.0 {
                sp.em_aniso / static_sp.em_aniso
            } else {
                0.0
            };
            rows.push(Table3Row {
                mesh: kind.label(),
                gamma,
                rms_phys,
                eps_rms,
                c2_sc_mean: sp.scalar_mean,
                c2_sc_aniso: sp.scalar_aniso,
                c2_em_mean: sp.em_mean,
                c2_em_aniso: sp.em_aniso,
                delta_c2_collins: sp.delta_c2_collins,
                delta_c2_spin_unnorm: sp.delta_c2_spin_unnorm,
                aniso_ratio_vs_static: ratio,
            });
        }
    }
    Ok(rows)
}

const TABLE4_SCALAR: [&str; 4] = [
    "loop_delta_c2_scalar_g0.0",
    "loop_delta_c2_scalar_g0.2",
    "loop_delta_c2_scalar_g0.4",
    "loop_delta_c2_scalar_g0.6",
];
const TABLE4_EM: [&str; 4] = [
    "loop_delta_c2_em_g0.0",
    "loop_delta_c2_em_g0.2",
    "loop_delta_c2_em_g0.4",
    "loop_delta_c2_em_g0.6",
];
pub fn table4(backend: &ComputeBackend) -> SuiteResult<Vec<Table4Row>> {
    let complex = build_mesh(MeshKind::D6, 6.0, 0xC3B0_0001)?;
    let positions = reconstruct_flat_positions(&complex)?;
    let sigma = complex.flat_sigma();
    let potential: Vec<f64> = positions
        .iter()
        .map(|p| p[0] + 0.5 * p[1] - 0.25 * p[2])
        .collect();
    let d0: Vec<f64> = complex
        .edges
        .iter()
        .map(|e| potential[e[1]] - potential[e[0]])
        .collect();
    let max_abs = |v: &[f64]| v.iter().map(|x| x.abs()).fold(0.0_f64, f64::max);
    let ops = assemble_operators(&complex, &sigma, G_LOOP, backend)?;
    let row = |item: &'static str, value: f64| Table4Row { item, value };
    let mut rows = vec![
        row("bfs_embed_err", flat_embedding_error(&complex, &positions)),
        row("norm_S1_d0_inf", max_abs(&ops.s1.mul(&d0))),
        row("norm_delta_S1_d0_inf", max_abs(&ops.delta_s1.mul(&d0))),
    ];
    let base_ops = assemble_operators(&complex, &sigma, 0.0, backend)?;
    let base = measure_speeds(&base_ops, &complex, &positions)?;
    let gs = [0.0_f64, 0.2, 0.4, 0.6];
    let mut shifts = [(0.0_f64, 0.0_f64); 4];
    for (i, &g) in gs.iter().enumerate() {
        let ops_g = assemble_operators(&complex, &sigma, g, backend)?;
        let sp = measure_speeds(&ops_g, &complex, &positions)?;
        shifts[i] = (sp.scalar_mean - base.scalar_mean, sp.em_mean - base.em_mean);
    }
    for (i, &(sc, em)) in shifts.iter().enumerate() {
        rows.push(row(TABLE4_SCALAR[i], sc));
        rows.push(row(TABLE4_EM[i], em));
    }
    let ratio = |num: f64, den: f64| if den != 0.0 { num / den } else { 0.0 };
    rows.push(row(
        "quadratic_ratio_scalar_g0.4_over_g0.2",
        ratio(shifts[2].0, shifts[1].0),
    ));
    rows.push(row(
        "quadratic_ratio_em_g0.4_over_g0.2",
        ratio(shifts[2].1, shifts[1].1),
    ));
    Ok(rows)
}
