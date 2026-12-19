//! v0.6 Wave 1：A-6 Zeeman、B-1 C-3b、A-8 單極子波包、B-7 共軛流。
//!
//! 只依賴 Zone B 與既有幾何/稀疏引擎；不修改 sim-fields/sim-geom。

use std::time::Instant;

use rayon::prelude::*;
use sim_fields::sparse::{
    lanczos_lowest_complex, lanczos_lowest_real, pcg_solve_real, ChebyshevPlanComplex,
    ChebyshevPlanReal, CsrComplex, CsrReal,
};
use sim_geom::lattice::DecComplex;

use crate::c3_dwave::{d6_geometry, z3_geometry, Potential};
use crate::cm1_monopole::{kept_vertices, string_phase};
use crate::suites::common::{unit, vnorm, SuiteError, SuiteResult};
use crate::ComputeBackend;

pub const A6_R_CUT: f64 = 8.2;
pub const A6_B: [f64; 5] = [0.0, 1.0e-4, 1.0e-3, 1.0e-2, 5.0e-2];
pub const B1_L: [f64; 3] = [2.0, 2.5, 3.0];
pub const B1_NPH: usize = 16;
pub const A8_R_CUT: f64 = 9.0;
pub const A8_DT: f64 = 0.04;
pub const A8_STEPS: usize = 40;
pub const B7_R_CUT: f64 = 9.0;
pub const B7_DT: f64 = 0.05;

fn ho4(r: f64) -> f64 {
    0.0625 * r * r + 0.025 * r * r * r * r
}

fn radius(p: [f64; 3]) -> f64 {
    (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()
}

fn quadrupole() -> [fn([f64; 3]) -> f64; 5] {
    [
        |p| p[0] * p[1],
        |p| p[1] * p[2],
        |p| p[2] * p[0],
        |p| p[0] * p[0] - p[1] * p[1],
        |p| 3.0 * p[2] * p[2] - (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]),
    ]
}

fn harmonic_funcs(l: usize) -> Vec<fn([f64; 3]) -> f64> {
    match l {
        1 => vec![|p| p[0], |p| p[1], |p| p[2]],
        2 => quadrupole().to_vec(),
        _ => vec![|_| 0.0],
    }
}

fn complex_d_projection(dec: &DecComplex, vecs: &[[f64; 2]], k: usize, n: usize) -> f64 {
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for f in quadrupole() {
        let mut q = vec![0.0_f64; n];
        for u in 0..n {
            let p = dec.pos[u];
            let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            q[u] = f(p) * dec.vol[u].sqrt() * (-r2 / 8.0).exp();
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
    let mut sum = 0.0_f64;
    for q in &basis {
        let mut ar = 0.0;
        let mut ai = 0.0;
        for u in 0..n {
            ar += q[u] * vecs[k * n + u][0];
            ai += q[u] * vecs[k * n + u][1];
        }
        sum += ar * ar + ai * ai;
    }
    sum
}

/// A-6 單列。
#[derive(Debug, Clone, Copy)]
pub struct ZeemanRow {
    pub grid: &'static str,
    pub b: f64,
    pub e_rel: [f64; 5],
    pub total_span: f64,
    pub span_over_4b: f64,
    pub max_spacing_err: f64,
    pub equidist_rel: f64,
}

/// 跑 A-6 Zeeman 掃描。
pub fn zeeman_scan(backend: &ComputeBackend) -> SuiteResult<Vec<ZeemanRow>> {
    let mut rows = Vec::new();
    for grid in ["D6", "Z3"] {
        let dec = if grid == "D6" {
            d6_geometry(A6_R_CUT, [0.0; 3])
        } else {
            z3_geometry(A6_R_CUT)
        };
        let n = dec.vol.len();
        let potential = (0..n).map(|u| ho4(radius(dec.pos[u]))).collect::<Vec<_>>();
        for b in A6_B {
            let mut phases = vec![0.0_f64; dec.edges.len()];
            for (eid, &(u, v)) in dec.edges.iter().enumerate() {
                phases[eid] =
                    0.5 * b * (dec.pos[u][0] * dec.pos[v][1] - dec.pos[u][1] * dec.pos[v][0]);
            }
            let h = CsrComplex::from_dec_u1(
                &dec.vol,
                &dec.diag_sum,
                &dec.edges,
                &dec.star1,
                &potential,
                &phases,
                None,
            )
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
            let (evals, vecs, _, _) =
                lanczos_lowest_complex(&h, 15, 6, 72, 1.0e-11, 200, backend.hermitian(), None)
                    .map_err(|err| SuiteError::Eigensolver(err.to_string()))?;
            let weights = (0..evals.len())
                .map(|k| complex_d_projection(&dec, &vecs, k, n))
                .collect::<Vec<_>>();
            let mut idx: Vec<usize> = (0..evals.len()).collect();
            idx.sort_by(|&a, &c| weights[c].total_cmp(&weights[a]));
            let mut energies = idx[..5].iter().map(|&k| evals[k]).collect::<Vec<_>>();
            energies.sort_by(f64::total_cmp);
            let base = energies[0];
            let mut e_rel = [0.0_f64; 5];
            for i in 0..5 {
                e_rel[i] = energies[i] - base;
            }
            let span = e_rel[4];
            let spacing = if b > 0.0 { span / 4.0 } else { 0.0 };
            let max_spacing = if spacing > 0.0 {
                (0..4)
                    .map(|i| ((e_rel[i + 1] - e_rel[i]) - spacing).abs())
                    .fold(0.0_f64, f64::max)
            } else {
                0.0
            };
            let equidist_rel = if spacing > 0.0 {
                max_spacing / spacing
            } else {
                0.0
            };
            rows.push(ZeemanRow {
                grid,
                b,
                e_rel,
                total_span: span,
                span_over_4b: if b > 0.0 { span / (4.0 * b) } else { 0.0 },
                max_spacing_err: max_spacing,
                equidist_rel,
            });
        }
    }
    Ok(rows)
}

fn scaled_potential(dec: &DecComplex, l: f64, center: Option<[f64; 3]>) -> Vec<f64> {
    let pot = Potential::Ho4Scaled(l);
    (0..dec.pos.len())
        .map(|u| {
            let r = match center {
                Some(c) => vnorm([
                    dec.pos[u][0] - c[0],
                    dec.pos[u][1] - c[1],
                    dec.pos[u][2] - c[2],
                ]),
                None => radius(dec.pos[u]),
            };
            pot.value(r)
        })
        .collect()
}

fn projection_weights_sparse(
    dec: &DecComplex,
    vecs: &[f64],
    k_count: usize,
    n: usize,
    l: usize,
    scale: f64,
) -> Vec<f64> {
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for f in harmonic_funcs(l) {
        let mut q = vec![0.0_f64; n];
        for u in 0..n {
            let p = dec.pos[u];
            let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            q[u] = f(p) * dec.vol[u].sqrt() * (-r2 / (8.0 * scale * scale)).exp();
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
    (0..k_count)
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
        .collect()
}

fn d_rel_sparse(
    dec: &DecComplex,
    l: f64,
    center: Option<[f64; 3]>,
    solver: &dyn sim_core::traits::SymmetricEigensolver,
) -> SuiteResult<(f64, f64, f64)> {
    let n = dec.vol.len();
    let potential = scaled_potential(dec, l, center);
    let h = CsrReal::from_dec_scalar(
        &dec.vol,
        &dec.diag_sum,
        &dec.edges,
        &dec.star1,
        &potential,
        None,
    )
    .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let (evals, vecs, _, _) = lanczos_lowest_real(&h, 15, 6, 72, 1.0e-9, 30, solver, None)
        .map_err(|err| SuiteError::Eigensolver(err.to_string()))?;
    let wd = projection_weights_sparse(dec, &vecs, evals.len(), n, 2, l);
    let wp = projection_weights_sparse(dec, &vecs, evals.len(), n, 1, l);
    let mut idx: Vec<usize> = (0..evals.len()).collect();
    idx.sort_by(|&a, &b| wd[b].total_cmp(&wd[a]));
    let mut ed = idx[..5].iter().map(|&k| evals[k]).collect::<Vec<_>>();
    ed.sort_by(f64::total_cmp);
    idx.sort_by(|&a, &b| wp[b].total_cmp(&wp[a]));
    let ep = idx[..3].iter().map(|&k| evals[k]).sum::<f64>() / 3.0;
    let split = ed[4] - ed[0];
    let rel = split / (ed.iter().sum::<f64>() / 5.0 - ep).abs().max(1.0e-12);
    Ok((split, rel, ed.iter().sum::<f64>() / 5.0))
}

/// B-1 C-3b 單列。
#[derive(Debug, Clone, Copy)]
pub struct C3bRow {
    pub l: f64,
    pub r_int: f64,
    pub v_d6: usize,
    pub v_z3: usize,
    pub z3_delta_d: f64,
    pub d6_fixed_mean: f64,
    pub d6_fixed_median: f64,
    pub d6_fixed_max: f64,
    pub d6_fixed_sem: f64,
    pub d6_aligned_mean: f64,
    pub gamma_z3: f64,
    pub gamma_d6: f64,
    pub t_wall_s: f64,
}

fn nearest_vertex(dec: &DecComplex) -> [f64; 3] {
    let mut best = dec.pos[0];
    let mut best_r = f64::INFINITY;
    for p in &dec.pos {
        let r = radius(*p);
        if r < best_r {
            best_r = r;
            best = *p;
        }
    }
    best
}

/// 跑 B-1 C-3b L 掃描（16 phasons，rayon）。
pub fn c3b_scan(solver: &dyn sim_core::traits::SymmetricEigensolver) -> SuiteResult<Vec<C3bRow>> {
    c3b_scan_ls(solver, &B1_L)
}

/// 只跑指定 L 的 B-1（供分段/快取使用）。
pub fn c3b_scan_ls(
    solver: &dyn sim_core::traits::SymmetricEigensolver,
    ls: &[f64],
) -> SuiteResult<Vec<C3bRow>> {
    let shifts = crate::dsi::phason_shifts(B1_NPH, 1.2);
    let mut rows = Vec::new();
    for &l in ls {
        let timer = Instant::now();
        let r_int = 4.5 * l;
        let r_cut = r_int + 3.0;
        let z3 = z3_geometry(r_cut);
        let (_, z3_rel, _) = d_rel_sparse(&z3, l, None, solver)?;
        let v_z3 = z3.vol.len();
        let fixed = shifts
            .par_iter()
            .map(|c| {
                let dec = d6_geometry(r_cut, *c);
                d_rel_sparse(&dec, l, None, solver).map(|value| (value.1, dec.vol.len()))
            })
            .collect::<Vec<SuiteResult<(f64, usize)>>>()
            .into_iter()
            .collect::<SuiteResult<Vec<_>>>()?;
        let aligned = shifts
            .par_iter()
            .map(|c| {
                let dec = d6_geometry(r_cut, *c);
                let center = nearest_vertex(&dec);
                d_rel_sparse(&dec, l, Some(center), solver).map(|value| value.1)
            })
            .collect::<Vec<SuiteResult<f64>>>()
            .into_iter()
            .collect::<SuiteResult<Vec<_>>>()?;
        let v_d6 = fixed[0].1;
        let mut values = fixed.iter().map(|value| value.0).collect::<Vec<_>>();
        values.sort_by(f64::total_cmp);
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let median = values[values.len() / 2];
        let max = values[values.len() - 1];
        let var = values.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / values.len() as f64;
        let sem = var.sqrt() / (values.len() as f64).sqrt();
        let aligned_mean = aligned.iter().sum::<f64>() / aligned.len() as f64;
        let (gamma_z3, gamma_d6) = if let Some(prev) = rows.last() {
            let prev: &C3bRow = prev;
            let dz = (l / prev.l).ln();
            (
                -(z3_rel / prev.z3_delta_d).ln() / dz,
                -(mean / prev.d6_fixed_mean).ln() / dz,
            )
        } else {
            (0.0, 0.0)
        };
        eprintln!(
            "[cw1] B1 L={l} done t={:.2}s",
            timer.elapsed().as_secs_f64()
        );
        rows.push(C3bRow {
            l,
            r_int,
            v_d6,
            v_z3,
            z3_delta_d: z3_rel,
            d6_fixed_mean: mean,
            d6_fixed_median: median,
            d6_fixed_max: max,
            d6_fixed_sem: sem,
            d6_aligned_mean: aligned_mean,
            gamma_z3,
            gamma_d6,
            t_wall_s: timer.elapsed().as_secs_f64(),
        });
    }
    Ok(rows)
}

/// 由相鄰 L 重算 gamma（分段快取後用）。
pub fn c3b_recompute_gammas(rows: &mut [C3bRow]) {
    for i in 1..rows.len() {
        let dz = (rows[i].l / rows[i - 1].l).ln();
        rows[i].gamma_z3 = -(rows[i].z3_delta_d / rows[i - 1].z3_delta_d).ln() / dz;
        rows[i].gamma_d6 = -(rows[i].d6_fixed_mean / rows[i - 1].d6_fixed_mean).ln() / dz;
    }
}

// A-8
struct ReducedGeometry {
    kept: Vec<usize>,
    vol: Vec<f64>,
    diag: Vec<f64>,
    edges: Vec<(usize, usize)>,
    star1: Vec<f64>,
}

fn reduced_dec(dec: &DecComplex) -> ReducedGeometry {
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
    ReducedGeometry {
        kept,
        vol,
        diag,
        edges,
        star1,
    }
}

/// A-8 單列。
#[derive(Debug, Clone)]
pub struct ScatterRow {
    pub n_d: f64,
    pub t_prop_s: f64,
    pub norm_drift: f64,
    pub reversal_l2: f64,
    pub mean: [f64; 3],
    pub frames: Vec<ScatterFrame>,
}

/// A-8 單幀（全 V 長度）。
#[derive(Debug, Clone)]
pub struct ScatterFrame {
    pub step: usize,
    pub prob: Vec<f64>,
    pub real: Vec<f64>,
}

/// 跑 A-8 單極子波包散射（n_D=0,5）。
fn monopole_a(r: [f64; 3], n_d: f64) -> [f64; 3] {
    if n_d == 0.0 {
        return [0.0; 3];
    }
    let rad = radius(r);
    let rho = (r[0] * r[0] + r[1] * r[1]).sqrt();
    if rad <= 1.0e-12 || rho <= 1.0e-12 {
        return [0.0; 3];
    }
    let cos_theta = r[2] / rad;
    let denom = rad * (1.0 - cos_theta * cos_theta).sqrt().max(1.0e-12);
    let a_phi = 0.5 * n_d * (1.0 - cos_theta) / denom;
    [-a_phi * r[1] / rho, a_phi * r[0] / rho, 0.0]
}

pub fn monopole_scatter(_backend: &ComputeBackend) -> SuiteResult<Vec<ScatterRow>> {
    let dec = d6_geometry(A8_R_CUT, [0.0; 3]);
    let n_full = dec.pos.len();
    let ReducedGeometry {
        kept,
        vol,
        diag,
        edges,
        star1,
    } = reduced_dec(&dec);
    let n = kept.len();
    let n_north = [0.0, 0.0, 1.0];
    let mut rows = Vec::new();
    for n_d in [0.0_f64, 5.0] {
        let mut phases = vec![0.0_f64; edges.len()];
        for (eid, &(u, v)) in edges.iter().enumerate() {
            let gu = kept[u];
            let gv = kept[v];
            phases[eid] = string_phase(unit(dec.pos[gu]), unit(dec.pos[gv]), n_north, n_d);
        }
        let zeros = vec![0.0_f64; n];
        let h = CsrComplex::from_dec_u1(&vol, &diag, &edges, &star1, &zeros, &phases, None)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        let mut re = vec![0.0_f64; n];
        let mut im = vec![0.0_f64; n];
        let r0 = [-2.6, 1.8, 0.0];
        let p0 = [1.2, 0.0, 0.0];
        let a0 = monopole_a(r0, n_d);
        let k0 = [p0[0] - a0[0], p0[1] - a0[1], p0[2] - a0[2]];
        let sigma = 0.75_f64;
        for (k, &g) in kept.iter().enumerate() {
            let p = dec.pos[g];
            let d2 = (p[0] - r0[0]).powi(2) + (p[1] - r0[1]).powi(2) + (p[2] - r0[2]).powi(2);
            let phase = k0[0] * p[0] + k0[1] * p[1] + k0[2] * p[2];
            let amp = vol[k].sqrt() * (-d2 / (2.0 * sigma * sigma)).exp();
            re[k] = amp * phase.cos();
            im[k] = amp * phase.sin();
        }
        let norm = re
            .iter()
            .zip(im.iter())
            .map(|(a, b)| a * a + b * b)
            .sum::<f64>()
            .sqrt();
        for k in 0..n {
            re[k] /= norm;
            im[k] /= norm;
        }
        let initial_re = re.clone();
        let initial_im = im.clone();
        let plan = ChebyshevPlanComplex::new(&h, A8_DT, None)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        let reverse = ChebyshevPlanComplex::new(&h, -A8_DT, None)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        let mut ws = plan.workspace();
        let mut rws = reverse.workspace();
        let mut frames = Vec::new();
        let mut mean = [0.0_f64; 3];
        let mut norm_drift = 0.0_f64;
        let timer = Instant::now();
        for step in 0..=A8_STEPS {
            let current_norm = re
                .iter()
                .zip(im.iter())
                .map(|(a, b)| a * a + b * b)
                .sum::<f64>()
                .sqrt();
            norm_drift = norm_drift.max((current_norm - 1.0).abs());
            if step == A8_STEPS {
                let mut sum = 0.0_f64;
                for k in 0..n {
                    let w = re[k] * re[k] + im[k] * im[k];
                    let p = dec.pos[kept[k]];
                    mean[0] += w * p[0];
                    mean[1] += w * p[1];
                    mean[2] += w * p[2];
                    sum += w;
                }
                for value in &mut mean {
                    *value /= sum;
                }
            }
            if step % 10 == 0 {
                let mut prob = vec![0.0_f64; n_full];
                let mut real = vec![0.0_f64; n_full];
                for (k, &g) in kept.iter().enumerate() {
                    prob[g] = (re[k] * re[k] + im[k] * im[k]) / dec.vol[g];
                    real[g] = re[k];
                }
                frames.push(ScatterFrame { step, prob, real });
            }
            if step == A8_STEPS {
                break;
            }
            plan.step(&mut re, &mut im, &mut ws)
                .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        }
        let t_prop_s = timer.elapsed().as_secs_f64();
        for _ in 0..A8_STEPS {
            reverse
                .step(&mut re, &mut im, &mut rws)
                .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        }
        let reversal_l2 = re
            .iter()
            .zip(im.iter())
            .zip(initial_re.iter().zip(initial_im.iter()))
            .map(|((a, b), (c, d))| (a - c).powi(2) + (b - d).powi(2))
            .sum::<f64>()
            .sqrt();
        rows.push(ScatterRow {
            n_d,
            t_prop_s,
            norm_drift,
            reversal_l2,
            mean,
            frames,
        });
    }
    Ok(rows)
}

// B-7
fn flat_csr(dec: &DecComplex) -> SuiteResult<CsrReal> {
    let zeros = vec![0.0_f64; dec.vol.len()];
    CsrReal::from_dec_scalar(
        &dec.vol,
        &dec.diag_sum,
        &dec.edges,
        &dec.star1,
        &zeros,
        None,
    )
    .map_err(|err| SuiteError::Numeric(err.to_string()))
}

fn poisson_phi(
    dec: &DecComplex,
    k: &CsrReal,
    re: &[f64],
    im: &[f64],
    g: f64,
) -> SuiteResult<Vec<f64>> {
    let n = dec.vol.len();
    let inv_sqrt = dec.vol.iter().map(|v| 1.0 / v.sqrt()).collect::<Vec<_>>();
    let rhs = (0..n)
        .map(|u| g * (re[u] * re[u] + im[u] * im[u]) * inv_sqrt[u])
        .collect::<Vec<_>>();
    let mut y = vec![0.0_f64; n];
    pcg_solve_real(k, &rhs, &mut y, 1.0e-13, 600)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    Ok((0..n).map(|u| -y[u] * inv_sqrt[u]).collect())
}

fn mean_radius(dec: &DecComplex, re: &[f64], im: &[f64]) -> f64 {
    re.iter()
        .zip(im.iter())
        .enumerate()
        .map(|(u, (a, b))| (a * a + b * b) * radius(dec.pos[u]))
        .sum()
}

fn radial_current(dec: &DecComplex, re: &[f64], im: &[f64]) -> f64 {
    let mut total = 0.0_f64;
    for (eid, &(u, v)) in dec.edges.iter().enumerate() {
        let ru = dec.pos[u];
        let rv = dec.pos[v];
        let mid = [
            0.5 * (ru[0] + rv[0]),
            0.5 * (ru[1] + rv[1]),
            0.5 * (ru[2] + rv[2]),
        ];
        let norm_mid = vnorm(mid);
        if norm_mid <= 1.0e-12 {
            continue;
        }
        let rhat = [mid[0] / norm_mid, mid[1] / norm_mid, mid[2] / norm_mid];
        let dr = [rv[0] - ru[0], rv[1] - ru[1], rv[2] - ru[2]];
        let len = vnorm(dr);
        if len <= 1.0e-12 {
            continue;
        }
        let cos = (dr[0] * rhat[0] + dr[1] * rhat[1] + dr[2] * rhat[2]) / len;
        let im_part = re[u] * im[v] - im[u] * re[v];
        total += 2.0 * dec.star1[eid] * im_part * cos;
    }
    total
}

fn mean_position(dec: &DecComplex, re: &[f64], im: &[f64]) -> [f64; 3] {
    let mut sum = 0.0_f64;
    let mut out = [0.0_f64; 3];
    for u in 0..dec.pos.len() {
        let w = re[u] * re[u] + im[u] * im[u];
        sum += w;
        out[0] += w * dec.pos[u][0];
        out[1] += w * dec.pos[u][1];
        out[2] += w * dec.pos[u][2];
    }
    if sum > 0.0 {
        for value in &mut out {
            *value /= sum;
        }
    }
    out
}

/// B-7 單列。
#[derive(Debug, Clone, Copy)]
pub struct ConjugateRow {
    pub max_phi_diff: f64,
    pub min_phi: f64,
    pub j_plus: f64,
    pub j_minus: f64,
    pub j_sum: f64,
    pub r_mean_plus: [f64; 3],
    pub r_mean_minus: [f64; 3],
    pub r_mean_diff: f64,
    pub mean_radius_0: f64,
    pub mean_radius_plus: f64,
    pub mean_radius_minus: f64,
    pub mean_radius_diff: f64,
}

/// 跑 B-7 共軛波函數與徑向流。
pub fn conjugate_flow(_backend: &ComputeBackend) -> SuiteResult<ConjugateRow> {
    let dec = d6_geometry(B7_R_CUT, [0.0; 3]);
    let n = dec.vol.len();
    let k = flat_csr(&dec)?;
    let sigma = 0.65_f64;
    let mut re_plus = vec![0.0_f64; n];
    let mut im_plus = vec![0.0_f64; n];
    for u in 0..n {
        let r = radius(dec.pos[u]);
        let amp = (-(r - 2.2).powi(2) / (2.0 * sigma * sigma)).exp();
        let phase = -1.5 * r;
        re_plus[u] = amp * phase.cos();
        im_plus[u] = amp * phase.sin();
    }
    let norm = re_plus
        .iter()
        .zip(im_plus.iter())
        .map(|(a, b)| a * a + b * b)
        .sum::<f64>()
        .sqrt();
    for u in 0..n {
        re_plus[u] /= norm;
        im_plus[u] /= norm;
    }
    let re_minus = re_plus.clone();
    let im_minus = im_plus.iter().map(|v| -v).collect::<Vec<_>>();
    let phi_plus = poisson_phi(&dec, &k, &re_plus, &im_plus, 20.0)?;
    let phi_minus = poisson_phi(&dec, &k, &re_minus, &im_minus, 20.0)?;
    let max_phi_diff = phi_plus
        .iter()
        .zip(phi_minus.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f64, f64::max);
    let min_phi = phi_plus.iter().cloned().fold(f64::INFINITY, f64::min);
    let j_plus = radial_current(&dec, &re_plus, &im_plus);
    let j_minus = radial_current(&dec, &re_minus, &im_minus);
    let h = CsrReal::from_dec_scalar(
        &dec.vol,
        &dec.diag_sum,
        &dec.edges,
        &dec.star1,
        &phi_plus,
        None,
    )
    .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let forward = ChebyshevPlanReal::new(&h, B7_DT, None)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let backward = ChebyshevPlanReal::new(&h, -B7_DT, None)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let mean_radius_0 = mean_radius(&dec, &re_plus, &im_plus);
    let mut ws = forward.workspace();
    let mut bws = backward.workspace();
    let mut rp = re_plus.clone();
    let mut ip = im_plus.clone();
    for _ in 0..20 {
        forward
            .step(&mut rp, &mut ip, &mut ws)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    }
    let r_mean_plus = mean_position(&dec, &rp, &ip);
    let mut rm = re_minus.clone();
    let mut im = im_minus.clone();
    for _ in 0..20 {
        backward
            .step(&mut rm, &mut im, &mut bws)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    }
    let r_mean_minus = mean_position(&dec, &rm, &im);
    let r_mean_diff = (0..3)
        .map(|i| (r_mean_plus[i] - r_mean_minus[i]).abs())
        .fold(0.0_f64, f64::max);
    let mean_radius_plus = mean_radius(&dec, &rp, &ip);
    let mean_radius_minus = mean_radius(&dec, &rm, &im);
    let mean_radius_diff = (mean_radius_plus - mean_radius_minus).abs();
    Ok(ConjugateRow {
        max_phi_diff,
        min_phi,
        j_plus,
        j_minus,
        j_sum: (j_plus + j_minus).abs(),
        r_mean_plus,
        r_mean_minus,
        r_mean_diff,
        mean_radius_0,
        mean_radius_plus,
        mean_radius_minus,
        mean_radius_diff,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a6_zeeman_d6_linear_five_lines_vs_z3_drowned() {
        let backend = ComputeBackend::select();
        let rows = zeeman_scan(&backend).expect("A-6");
        for row in &rows {
            if row.grid == "D6" && row.b > 0.0 {
                assert!(
                    (0.55..1.25).contains(&row.span_over_4b),
                    "D6 ratio {}",
                    row.span_over_4b
                );
            }
        }
        let z3_zero = rows
            .iter()
            .find(|row| row.grid == "Z3" && row.b == 0.0)
            .expect("Z3 B=0");
        assert!(z3_zero.total_span > 0.05, "Z3 span {}", z3_zero.total_span);
    }

    #[test]
    fn b1_sparse_c3b_matches_dense_at_l2() {
        let backend = ComputeBackend::select();
        let solver = backend.symmetric();
        let shift = crate::dsi::phason_shifts(16, 1.2)[0];
        let dec = d6_geometry(12.0, shift);
        let (split, rel, _) = d_rel_sparse(&dec, 2.0, None, solver.as_ref()).expect("sparse");
        let dense = crate::c3_dwave::analyze_scaled(
            &dec,
            Potential::Ho4Scaled(2.0),
            None,
            2.0,
            solver.as_ref(),
        )
        .expect("dense");
        let dense_rel = dense.d_split() / (dense.ed - dense.ep).abs().max(1.0e-12);
        assert!(
            (split - dense.d_split()).abs() < 1.0e-5,
            "split {split} vs {}",
            dense.d_split()
        );
        assert!((rel - dense_rel).abs() < 1.0e-5, "rel {rel} vs {dense_rel}");
    }

    #[test]
    fn a8_monopole_wavepacket_deflection_and_reversal() {
        let backend = ComputeBackend::select();
        let rows = monopole_scatter(&backend).expect("A-8");
        assert!(rows[0].reversal_l2 < 1.0e-12);
        assert!(rows[0].norm_drift < 1.0e-13);
        assert!(
            rows[1].mean[2].abs() > 3.0 * rows[0].mean[2].abs() + 1.0e-6,
            "free z {} monopole z {}",
            rows[0].mean[2],
            rows[1].mean[2]
        );
        assert!(
            rows[1].mean[2].abs() > 0.05,
            "monopole deflection too small: {}",
            rows[1].mean[2]
        );
    }

    #[test]
    fn b7_conjugate_wavefunction_invariance_and_flow_flip() {
        let backend = ComputeBackend::select();
        let row = conjugate_flow(&backend).expect("B-7");
        assert!(row.max_phi_diff < 1.0e-14, "phi diff {}", row.max_phi_diff);
        assert!(row.j_sum < 1.0e-12, "J sum {}", row.j_sum);
        assert!(row.r_mean_diff < 1.0e-12, "r mean diff {}", row.r_mean_diff);
        assert!(row.j_plus < 0.0, "J+ {}", row.j_plus);
        assert!(row.j_minus > 0.0, "J- {}", row.j_minus);
        assert!(
            row.mean_radius_plus < row.mean_radius_0 - 1.0e-6,
            "r+ {} r0 {}",
            row.mean_radius_plus,
            row.mean_radius_0
        );
        assert!(
            row.mean_radius_diff < 1.0e-12,
            "radius diff {}",
            row.mean_radius_diff
        );
    }
}
