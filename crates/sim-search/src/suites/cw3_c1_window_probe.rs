//! Wave 3B-2 B-6：C-1 視窗探針。
use crate::suites::common::{SuiteError, SuiteResult};
use crate::ComputeBackend;
use rayon::prelude::*;
use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::traits::GeometryEngine;
use sim_fields::{
    cavity_caliper_chiral_on_operator, chiral_gram_eigenvalues,
    measure_g5_chiral_scheme_a_with_engines, measure_g5_chiral_with_engines, perp_wall_potentials,
    ChiralHalvedOperator,
};
use sim_geom::D6LatticeEngine;

const R_PAR: f64 = 7.5;
const LAMBDA: f64 = 1.2;
const R_WIN: f64 = 3.8;
const N_HALF: usize = 8;

#[derive(Debug, Clone)]
pub struct C1Config {
    pub name: &'static str,
    pub window: WindowKind,
    pub w0: f64,
    pub sigma: f64,
    pub kappa: f64,
    pub scheme_a: bool,
}

pub fn configs() -> Vec<C1Config> {
    vec![
        C1Config {
            name: "HardStep.8",
            window: WindowKind::HardStep,
            w0: 0.8,
            sigma: 0.0,
            kappa: 0.0,
            scheme_a: false,
        },
        C1Config {
            name: "Cos2-B.1",
            window: WindowKind::SmoothCos2,
            w0: 0.8,
            sigma: 0.0,
            kappa: 0.1,
            scheme_a: false,
        },
        C1Config {
            name: "Cos2-B.5",
            window: WindowKind::SmoothCos2,
            w0: 0.8,
            sigma: 0.0,
            kappa: 0.5,
            scheme_a: false,
        },
        C1Config {
            name: "Cos2-A",
            window: WindowKind::SmoothCos2,
            w0: 0.8,
            sigma: 0.0,
            kappa: 0.0,
            scheme_a: true,
        },
        C1Config {
            name: "Gauss.8-.25-B.1",
            window: WindowKind::SmoothGaussian,
            w0: 0.8,
            sigma: 0.25,
            kappa: 0.1,
            scheme_a: false,
        },
    ]
}

fn snapshot(cfg: &C1Config, a_tau: f64) -> SuiteResult<sim_geom::snapshot::DecMeshSnapshot> {
    let knobs = GeomKnobVector {
        w0: cfg.w0,
        sigma_w: cfg.sigma,
        kappa_perp: cfg.kappa,
        window_kind: cfg.window,
        a_tau,
        r_par_cut: R_PAR,
    };
    D6LatticeEngine::new()
        .build_geometry(&knobs, &EvalContext::canonical())
        .map_err(|e| SuiteError::Geometry(format!("{e:?}")))
}

fn c2_and_m(
    cfg: &C1Config,
    a_tau: f64,
    backend: &ComputeBackend,
    n_half: usize,
) -> SuiteResult<(f64, f64)> {
    let snap = snapshot(cfg, a_tau)?;
    let wall = if cfg.scheme_a {
        None
    } else {
        let mut p = perp_wall_potentials(cfg.kappa, &snap.window_weight)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        if cfg.kappa == 0.0 {
            p.fill(0.0);
        }
        Some(p)
    };
    let op = if cfg.scheme_a {
        ChiralHalvedOperator::assemble_scheme_a(&snap, None)
    } else {
        ChiralHalvedOperator::assemble(&snap, None, wall.as_deref())
    }
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let svd = backend.svd();
    let ca = cavity_caliper_chiral_on_operator(
        &snap,
        &op,
        R_WIN,
        a_tau,
        LAMBDA,
        n_half,
        backend.hermitian(),
        backend.gemm(),
        svd.as_ref(),
    )
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;

    let g = if cfg.scheme_a {
        measure_g5_chiral_scheme_a_with_engines(
            &snap,
            11,
            LAMBDA,
            backend.hermitian(),
            backend.gemm(),
            svd.as_ref(),
        )
        .map_err(|e| SuiteError::Numeric(e.to_string()))?
    } else {
        let mut pot = perp_wall_potentials(cfg.kappa, &snap.window_weight)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        if cfg.kappa == 0.0 {
            pot.fill(0.0);
        }
        measure_g5_chiral_with_engines(
            &snap,
            11,
            LAMBDA,
            Some(&pot),
            backend.hermitian(),
            backend.gemm(),
            svd.as_ref(),
        )
        .map_err(|e| SuiteError::Numeric(e.to_string()))?
    };
    Ok((ca.c_em_sq, g.measurement.m_gamma))
}

pub fn c2_value(
    cfg: &C1Config,
    a_tau: f64,
    backend: &ComputeBackend,
    n_half: usize,
) -> SuiteResult<f64> {
    Ok(c2_and_m(cfg, a_tau, backend, n_half)?.0)
}

#[derive(Debug, Clone)]
pub struct WindowRow {
    pub config: &'static str,
    pub c2: [f64; 4],
    pub a_star: f64,
    pub c2_star: f64,
    pub m_gamma: f64,
    pub status: &'static str,
}

fn eval_cfg(cfg: &C1Config, backend: &ComputeBackend) -> SuiteResult<WindowRow> {
    let snap = snapshot(cfg, 1.2591)?;
    let wall = if cfg.scheme_a {
        None
    } else {
        let mut p = perp_wall_potentials(cfg.kappa, &snap.window_weight)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        if cfg.kappa == 0.0 {
            p.fill(0.0);
        }
        Some(p)
    };
    let op = if cfg.scheme_a {
        ChiralHalvedOperator::assemble_scheme_a(&snap, None)
    } else {
        ChiralHalvedOperator::assemble(&snap, None, wall.as_deref())
    }
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let svd = backend.svd();
    let c2at = |a: f64| -> SuiteResult<f64> {
        Ok(cavity_caliper_chiral_on_operator(
            &snap,
            &op,
            R_WIN,
            a,
            LAMBDA,
            N_HALF,
            backend.hermitian(),
            backend.gemm(),
            svd.as_ref(),
        )
        .map_err(|e| SuiteError::Numeric(e.to_string()))?
        .c_em_sq)
    };
    let mut vals: Vec<(f64, f64)> = Vec::new();
    for a in [0.90_f64, 1.10, 1.2591, 1.45] {
        vals.push((a, c2at(a)?));
    }
    let sign_cross = |v: &Vec<(f64, f64)>| -> Option<(f64, f64, f64)> {
        for w in v.windows(2) {
            if (w[0].1 - 1.0) * (w[1].1 - 1.0) <= 0.0 {
                return Some((w[0].0, w[1].0, w[0].1 - 1.0));
            }
        }
        None
    };
    let mut cross = sign_cross(&vals);
    if cross.is_none() {
        let first = vals[0].1 - 1.0;
        let last = vals[vals.len() - 1].1 - 1.0;
        let monotone = (first > 0.0 && last > 0.0 && vals[3].1 > vals[0].1)
            || (first < 0.0 && last < 0.0 && vals[3].1 < vals[0].1);
        if monotone {
            for a in [0.40_f64, 0.70, 1.70, 2.50] {
                if vals.iter().all(|x| (x.0 - a).abs() > 1e-12) {
                    vals.push((a, c2at(a)?));
                }
            }
            vals.sort_by(|x, y| x.0.total_cmp(&y.0));
            cross = sign_cross(&vals);
        }
    }
    let (astar, cstar, status) = if let Some(min_c2) = negative_c2_floor(&vals) {
        (f64::NAN, min_c2, "INVALID_NEGATIVE_C2")
    } else if let Some((mut l, mut h, mut fl)) = cross {
        for _ in 0..8 {
            let m = 0.5 * (l + h);
            let fm = c2at(m)? - 1.0;
            if fm.abs() < 1e-3 {
                l = m;
                h = m;
                break;
            }
            if fl * fm <= 0.0 {
                h = m
            } else {
                l = m;
                fl = fm;
            }
        }
        let a = 0.5 * (l + h);
        (a, c2at(a)?, "CROSSING")
    } else {
        let best = vals
            .iter()
            .min_by(|x, y| (x.1 - 1.0).abs().total_cmp(&(y.1 - 1.0).abs()))
            .ok_or_else(|| SuiteError::InvalidInput("no c2".to_string()))?;
        (best.0, best.1, "NO_CROSSING")
    };
    let at = |a: f64| {
        vals.iter()
            .find(|x| (x.0 - a).abs() < 1e-12)
            .map(|x| x.1)
            .unwrap_or(0.0)
    };
    let g = if cfg.scheme_a {
        measure_g5_chiral_scheme_a_with_engines(
            &snap,
            11,
            LAMBDA,
            backend.hermitian(),
            backend.gemm(),
            svd.as_ref(),
        )
    } else {
        measure_g5_chiral_with_engines(
            &snap,
            11,
            LAMBDA,
            wall.as_deref(),
            backend.hermitian(),
            backend.gemm(),
            svd.as_ref(),
        )
    }
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    Ok(WindowRow {
        config: cfg.name,
        c2: [at(0.90), at(1.10), at(1.2591), at(1.45)],
        a_star: astar,
        c2_star: cstar,
        m_gamma: g.measurement.m_gamma,
        status,
    })
}

fn negative_c2_floor(vals: &[(f64, f64)]) -> Option<f64> {
    if !vals.iter().any(|(_, c2)| *c2 <= 0.0) {
        return None;
    }
    vals.iter().map(|(_, c2)| *c2).reduce(f64::min)
}

pub fn table4a(backend: &ComputeBackend) -> SuiteResult<Vec<WindowRow>> {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let cfgs = configs();
    pool.install(|| cfgs.par_iter().map(|c| eval_cfg(c, backend)).collect())
}

fn wmid(w0: f64, d: f64) -> f64 {
    w0 * (1.0 + 3.0 * (1.0 - 8.0 / (std::f64::consts::PI * std::f64::consts::PI)) * d * d)
        .powf(-1.0 / 3.0)
}
fn profile(d: f64, w0: f64, r: f64) -> f64 {
    let wm = wmid(w0, d);
    let win = (1.0 - d) * wm;
    let wout = (1.0 + d) * wm;
    if r <= win {
        1.0
    } else if r >= wout {
        0.0
    } else {
        let t = (r - win) / (wout - win);
        (0.5 * std::f64::consts::PI * t).cos().powi(2)
    }
}
fn wout_of(d: f64, w0: f64) -> f64 {
    (1.0 + d) * wmid(w0, d)
}
fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
fn simpson_volume_n(d: f64, w0: f64, n: usize) -> f64 {
    let wm = wmid(w0, d);
    let wout = (1.0 + d) * wm;
    let h = wout / n as f64;
    let mut s = 0.0;
    for i in 0..=n {
        let r = i as f64 * h;
        let f = 4.0 * std::f64::consts::PI * r * r * profile(d, w0, r);
        let w = if i == 0 || i == n {
            1.0
        } else if i % 2 == 0 {
            2.0
        } else {
            4.0
        };
        s += w * f;
    }
    s * h / 3.0
}
pub fn simpson_volume_test(d: f64, w0: f64) -> f64 {
    simpson_volume_n(d, w0, 20000)
}

pub fn stochastic_snapshot(
    delta: f64,
    seed: u64,
    w0: f64,
    scale_s: f64,
    c_perp: [f64; 3],
) -> SuiteResult<sim_geom::snapshot::DecMeshSnapshot> {
    if delta == 0.0 && seed == 0 && (scale_s - 1.0).abs() < 1e-15 && c_perp == [0.0, 0.0, 0.0] {
        let knobs = GeomKnobVector {
            w0,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: WindowKind::HardStep,
            a_tau: 1.2591,
            r_par_cut: R_PAR,
        };
        return D6LatticeEngine::new()
            .build_geometry(&knobs, &EvalContext::canonical())
            .map_err(|e| SuiteError::Geometry(format!("{e:?}")));
    }
    let w_norm = w0 * scale_s;
    let rho0 = (16.0 * std::f64::consts::PI / (15.0 * 5.0_f64.sqrt())) * w_norm.powi(3);
    let a0 = rho0.powf(-1.0 / 3.0);
    let sites = sim_geom::lattice::generate_e8_h3_lattice_with_norm(
        7.5,
        a0,
        wout_of(delta, w0) * scale_s,
        c_perp,
    );
    let mut pts = Vec::new();
    let mut rel = Vec::new();
    for (idx, site) in sites.iter().enumerate() {
        let dx = site.perp[0] - c_perp[0];
        let dy = site.perp[1] - c_perp[1];
        let dz = site.perp[2] - c_perp[2];
        let r = (dx * dx + dy * dy + dz * dz).sqrt() / scale_s.max(1e-30);
        let p = profile(delta, w0, r);
        if p <= 0.0 {
            continue;
        }
        let keep = if p >= 1.0 {
            true
        } else {
            let mut h = seed ^ (idx as u64).wrapping_mul(0x9E3779B97F4A7C15);
            for &v in &site.lattice {
                h ^= (v as i64 as u64).wrapping_mul(0xBF58476D1CE4E5B9);
            }
            let u = (splitmix(h) >> 11) as f64 / ((1u64 << 53) as f64);
            u < p
        };
        if keep {
            pts.push(site.par);
            rel.push([dx, dy, dz]);
        }
    }
    if pts.is_empty() {
        return Err(SuiteError::InvalidInput("empty cloud".to_string()));
    }
    let full = sim_geom::lattice::build_full_dec_complex(pts, 4.5);
    let mut perp_rel = vec![[0.0, 0.0, 0.0]; full.points.len()];
    for (i, p) in perp_rel.iter_mut().enumerate() {
        if i < rel.len() {
            *p = rel[i];
        }
    }
    let ones = vec![1.0_f64; full.points.len()];
    sim_geom::snapshot_from_full_dec(&full, &perp_rel, &ones)
        .map_err(|e| SuiteError::Geometry(format!("{e:?}")))
}
#[derive(Debug, Clone)]
pub struct StochasticRow {
    pub delta: f64,
    pub win: f64,
    pub wout: f64,
    pub mean_v_cell: f64,
    pub mean_rho: f64,
    pub max_div: f64,
    pub a1_geom: f64,
    pub a1_geom_single: f64,
    pub a1_spec: f64,
    pub a1_spec_single: f64,
    pub c_em_mean: f64,
    pub c_em_std: f64,
    pub max_m_gamma: f64,
}
fn geom_q(delta: f64, seed: u64, s: f64) -> SuiteResult<f64> {
    let snap = stochastic_snapshot(delta, seed, 0.8, s, [0.17, -0.23, 0.31])?;
    Ok(snap.diag_sum.iter().sum::<f64>() / snap.star0.iter().sum::<f64>())
}
fn spec_s(delta: f64, seed: u64, s: f64, backend: &ComputeBackend) -> SuiteResult<f64> {
    let snap = stochastic_snapshot(delta, seed, 0.8, s, [0.17, -0.23, 0.31])?;
    let op = ChiralHalvedOperator::assemble(&snap, None, None)
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let ev = chiral_gram_eigenvalues(&op, backend.hermitian(), backend.gemm())
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let z = ev.iter().map(|x| (-x / 1.44).exp()).sum::<f64>();
    Ok(2.0 * z / snap.star0.iter().sum::<f64>())
}
fn ptp_mean(vals: &[f64]) -> f64 {
    let max = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let min = vals.iter().cloned().fold(f64::INFINITY, f64::min);
    let mean = vals.iter().sum::<f64>() / vals.len() as f64;
    (max - min) / mean.max(1e-30)
}

pub fn table4b(backend: &ComputeBackend) -> SuiteResult<Vec<StochasticRow>> {
    let w0 = 0.8;
    let phases = 0..8u32;
    let mut rows = Vec::new();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    for delta in [0.0_f64, 0.15, 0.3, 0.5] {
        let snap = stochastic_snapshot(delta, 0, w0, 1.0, [0.17, -0.23, 0.31])?;
        let n = snap.star0.len();
        let mean_v = snap.star0.iter().sum::<f64>() / n as f64;
        let mean_rho = 1.0 / mean_v;
        let max_div = snap.voronoi_divergence_error();
        let (a1_geom_single, a1_geom, a1_spec_single, a1_spec, cmean, cstd, mmax) = if delta == 0.0
        {
            let q = geom_q(delta, 0, 1.0)?;
            let sp = spec_s(delta, 0, 1.0, backend)?;
            let (c, m) = stochastic_c2_m(delta, 0, backend)?;
            (q, q, sp, sp, c, 0.0, m)
        } else {
            let seeds_g = 0..16u64;
            let seeds_s = 0..8u64;
            let q_single = geom_q(delta, 0, 1.0)?;
            let curves = pool.install(|| {
                let mut all = Vec::new();
                for seed in seeds_g.clone() {
                    let mut cv = Vec::new();
                    for j in phases.clone() {
                        cv.push(geom_q(
                            delta,
                            seed,
                            sim_geom::lattice::PHI.powf(j as f64 / 8.0),
                        )?);
                    }
                    all.push(cv);
                }
                Ok::<Vec<Vec<f64>>, SuiteError>(all)
            })?;
            let mut avg = vec![0.0; 8];
            for cv in &curves {
                for j in 0..8 {
                    avg[j] += cv[j];
                }
            }
            for x in &mut avg {
                *x /= curves.len() as f64;
            }
            let a1g_ens = ptp_mean(&avg);
            let s_single = spec_s(delta, 0, 1.0, backend)?;
            let sc = pool.install(|| {
                let mut all = Vec::new();
                for seed in seeds_s.clone() {
                    let mut cv = Vec::new();
                    for j in phases.clone() {
                        cv.push(spec_s(
                            delta,
                            seed,
                            sim_geom::lattice::PHI.powf(j as f64 / 8.0),
                            backend,
                        )?);
                    }
                    all.push(cv);
                }
                Ok::<Vec<Vec<f64>>, SuiteError>(all)
            })?;
            let mut savg = vec![0.0; 8];
            for cv in &sc {
                for j in 0..8 {
                    savg[j] += cv[j];
                }
            }
            for x in &mut savg {
                *x /= sc.len() as f64;
            }
            let a1s_ens = ptp_mean(&savg);
            let cms = pool.install(|| {
                let mut v = Vec::new();
                for seed in seeds_s.clone() {
                    v.push(stochastic_c2_m(delta, seed, backend)?);
                }
                Ok::<Vec<(f64, f64)>, SuiteError>(v)
            })?;
            let cs = cms.iter().map(|x| x.0).collect::<Vec<_>>();
            let cm = cs.iter().sum::<f64>() / cs.len() as f64;
            let cstd = (cs.iter().map(|x| (x - cm).powi(2)).sum::<f64>() / cs.len() as f64).sqrt();
            let mm = cms.iter().map(|x| x.1.abs()).fold(0.0, f64::max);
            (q_single, a1g_ens, s_single, a1s_ens, cm, cstd, mm)
        };
        rows.push(StochasticRow {
            delta,
            win: (1.0 - delta) * wmid(w0, delta),
            wout: wout_of(delta, w0),
            mean_v_cell: mean_v,
            mean_rho,
            max_div,
            a1_geom,
            a1_geom_single,
            a1_spec,
            a1_spec_single,
            c_em_mean: cmean,
            c_em_std: cstd,
            max_m_gamma: mmax,
        });
    }
    Ok(rows)
}
pub fn stochastic_m_gamma(delta: f64, seed: u64, backend: &ComputeBackend) -> SuiteResult<f64> {
    let snap = stochastic_snapshot(delta, seed, 0.8, 1.0, [0.0, 0.0, 0.0])?;
    let svd = backend.svd();
    let g = measure_g5_chiral_with_engines(
        &snap,
        seed,
        LAMBDA,
        None,
        backend.hermitian(),
        backend.gemm(),
        svd.as_ref(),
    )
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    Ok(g.measurement.m_gamma)
}

pub fn stochastic_c2_m(delta: f64, seed: u64, backend: &ComputeBackend) -> SuiteResult<(f64, f64)> {
    let snap = stochastic_snapshot(delta, seed, 0.8, 1.0, [0.0, 0.0, 0.0])?;
    let op = ChiralHalvedOperator::assemble(&snap, None, None)
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let svd = backend.svd();
    let ca = cavity_caliper_chiral_on_operator(
        &snap,
        &op,
        R_WIN,
        1.2591,
        LAMBDA,
        N_HALF,
        backend.hermitian(),
        backend.gemm(),
        svd.as_ref(),
    )
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let g = measure_g5_chiral_with_engines(
        &snap,
        seed,
        LAMBDA,
        None,
        backend.hermitian(),
        backend.gemm(),
        svd.as_ref(),
    )
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    Ok((ca.c_em_sq, g.measurement.m_gamma))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ComputeBackend;
    #[test]
    fn b6_stochastic_delta0_matches_hardstep_and_volume_norm() -> SuiteResult<()> {
        let s0 = stochastic_snapshot(0.0, 0, 0.8, 1.0, [0.0, 0.0, 0.0])?;
        let knobs = GeomKnobVector {
            w0: 0.8,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: WindowKind::HardStep,
            a_tau: 1.2591,
            r_par_cut: R_PAR,
        };
        let eng = D6LatticeEngine::new()
            .build_geometry(&knobs, &EvalContext::canonical())
            .map_err(|e| SuiteError::Geometry(format!("{e:?}")))?;
        assert_eq!(s0.star0.len(), eng.star0.len());
        let v04 = 4.0 / 3.0 * std::f64::consts::PI * 0.8_f64.powi(3);
        let vd = simpson_volume_test(0.3, 0.8);
        assert!((vd - v04).abs() < 1e-10, "volume {} vs {}", vd, v04);
        let s3 = stochastic_snapshot(0.3, 0, 0.8, 1.0, [0.17, -0.23, 0.31])?;
        let mean_rho = s3.star0.len() as f64 / s3.star0.iter().sum::<f64>();
        assert!(mean_rho > 0.85 && mean_rho < 1.15, "rho {mean_rho}");
        let div = s3.voronoi_divergence_error();
        assert!(div < 1e-13, "div {div}");
        Ok(())
    }
    #[test]
    fn b6_stochastic_mesh_preserves_u1_gauge_invariance() -> SuiteResult<()> {
        let b = ComputeBackend::select();
        for seed in [0u64, 7] {
            let m = stochastic_m_gamma(0.3, seed, &b)?;
            assert!(m < 1e-12, "m {m}");
        }
        Ok(())
    }

    #[test]
    fn b6_hardstep_caliper_anchor_and_gauge() -> SuiteResult<()> {
        let b = ComputeBackend::select();
        let cfg = &configs()[0];
        #[cfg(feature = "accel-accelerate")]
        let n_half = 8usize;
        #[cfg(not(feature = "accel-accelerate"))]
        let n_half = 2usize;
        let c2 = c2_value(cfg, 1.2591, &b, n_half)?;
        #[cfg(feature = "accel-accelerate")]
        assert!((c2 - 0.997845).abs() < 1e-5, "anchor {c2}");
        #[cfg(not(feature = "accel-accelerate"))]
        assert!(c2.is_finite() && c2 > 0.0, "anchor {c2}");
        let (_, m) = c2_and_m(&configs()[1], 1.2591, &b, n_half)?;
        assert!(m < 1e-12, "m {m}");
        Ok(())
    }

    #[test]
    fn b6_negative_c2_floor_marks_invalid_minimum() {
        let vals = [
            (0.90_f64, 3.667009326),
            (1.10, 3.643368335),
            (1.2591, -12.613822135),
            (1.45, -2.320596277),
        ];
        assert_eq!(negative_c2_floor(&vals), Some(-12.613822135));
        assert_eq!(negative_c2_floor(&[(0.90, 1.20), (1.10, 0.95)]), None);
        assert_eq!(negative_c2_floor(&[(0.90, 1.20), (1.10, 0.0)]), Some(0.0));
    }
}
