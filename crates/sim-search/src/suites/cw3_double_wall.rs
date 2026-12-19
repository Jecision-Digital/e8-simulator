//! Wave 3A B-5：D6/Z3 腔體、606 雙牆與 fixed point。
use crate::suites::common::{SuiteError, SuiteResult};
use crate::ComputeBackend;
use sim_fields::sparse::{lanczos_lowest_real, CsrReal};
use sim_geom::lattice::{
    build_dec_complex, build_full_dec_complex, generate_cubic_points, generate_e8_h3_lattice,
};
use std::f64::consts::PI;

#[derive(Debug, Clone)]
pub struct CavityRow {
    pub grid: &'static str,
    pub lz: f64,
    pub n: usize,
    pub e0: f64,
    pub e1: f64,
    pub l_eff: f64,
    pub z_cav: f64,
    pub full: bool,
}

fn cavity(grid: &'static str, lz: f64, backend: &ComputeBackend) -> SuiteResult<CavityRow> {
    let pts = if grid == "D6" {
        generate_e8_h3_lattice(10.0, 0.80, [0.0; 3])
            .into_iter()
            .map(|s| s.par)
            .collect::<Vec<_>>()
    } else {
        generate_cubic_points(10.0)
    };
    let dec = build_dec_complex(pts, 7.0, "cavity");
    let mask: Vec<bool> = dec
        .pos
        .iter()
        .map(|p| p[2].abs() <= 0.5 * lz && (p[0] * p[0] + p[1] * p[1]).sqrt() <= 4.0)
        .collect();
    let pot = vec![0.0_f64; dec.vol.len()];
    let h = CsrReal::from_dec_scalar(
        &dec.vol,
        &dec.diag_sum,
        &dec.edges,
        &dec.star1,
        &pot,
        Some(&mask),
    )
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let n = h.nrows();
    let (e0, e1, z, full) = if n <= 600 {
        let dense = h.to_dense(n);
        let (ev, _) = backend
            .symmetric()
            .solve_real_symmetric(n, &dense)
            .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
        let e1 = if ev.len() > 1 { ev[1] } else { 0.0 };
        let z = ev.iter().map(|x| (-x / 4.0).exp()).sum::<f64>();
        (ev[0], e1, z, true)
    } else {
        let (ev, _, _, _) = lanczos_lowest_real(
            &h,
            12,
            4,
            48,
            1.0e-10,
            100,
            backend.symmetric().as_ref(),
            None,
        )
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
        let e1 = if ev.len() > 1 { ev[1] } else { 0.0 };
        let z = ev.iter().map(|x| (-x / 4.0).exp()).sum::<f64>();
        (ev[0], e1, z, false)
    };
    let l_eff = PI / (e0 - (2.404826_f64 / 4.5_f64).powi(2)).max(1.0e-12).sqrt();
    Ok(CavityRow {
        grid,
        lz,
        n,
        e0,
        e1,
        l_eff,
        z_cav: z,
        full,
    })
}

pub fn cavity_scan(backend: &ComputeBackend) -> SuiteResult<Vec<CavityRow>> {
    let mut rows = Vec::new();
    for grid in ["D6", "Z3"] {
        for lz in [2.5_f64, 3.5, 4.5, 6.0] {
            rows.push(cavity(grid, lz, backend)?);
        }
    }
    Ok(rows)
}

type WallSingle = (
    Vec<f64>,
    Vec<f64>,
    Vec<f64>,
    Vec<f64>,
    usize,
    usize,
    Vec<[f64; 3]>,
);

fn single_wall() -> SuiteResult<WallSingle> {
    let full = build_full_dec_complex(
        generate_e8_h3_lattice(7.5, 0.80, [0.0; 3])
            .into_iter()
            .map(|s| s.par)
            .collect(),
        4.5,
    );
    let n = full.int_v.len();
    let mut k = vec![0.0_f64; n * n];
    for u in 0..n {
        k[u * n + u] = full.diag_sum[u] / full.star0[u];
    }
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        if u < n && v < n {
            let a = -full.star1[eid] / (full.star0[u] * full.star0[v]).sqrt();
            k[u * n + v] = a;
            k[v * n + u] = a;
        }
    }
    let backend = ComputeBackend::select();
    let (ev, q) = backend
        .symmetric()
        .solve_real_symmetric(n, &k)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let psi = q[..n].to_vec();
    let u0 = (0..n)
        .min_by(|&a, &b| {
            let pa = full.int_v[a];
            let pb = full.int_v[b];
            (full.points[pa][0].powi(2) + full.points[pa][1].powi(2) + full.points[pa][2].powi(2))
                .total_cmp(
                    &(full.points[pb][0].powi(2)
                        + full.points[pb][1].powi(2)
                        + full.points[pb][2].powi(2)),
                )
        })
        .unwrap_or(0);
    let u1 = full
        .edges
        .iter()
        .find_map(|&(a, b)| {
            if a == u0 && b < n {
                Some(b)
            } else if b == u0 && a < n {
                Some(a)
            } else {
                None
            }
        })
        .unwrap_or((u0 + 1) % n);
    Ok((k, ev, psi, vec![0.0; n], u0, u1, full.points))
}

#[derive(Debug, Clone)]
pub struct WallRow {
    pub gamma: f64,
    pub e_sym: f64,
    pub e_anti: f64,
    pub split: f64,
    pub pert: f64,
    pub rel: f64,
    pub z: f64,
    pub psi0_sq: f64,
}

pub fn wall_scan(backend: &ComputeBackend) -> SuiteResult<Vec<WallRow>> {
    let (k, ev, psi, _, u0, _, _) = single_wall()?;
    let n = 303usize;
    let dim = 2 * n;
    let e0 = ev[0];
    let mut rows = Vec::new();
    for gamma in [0.0_f64, 1.0e-6, 1.0e-4, 1.0e-2, 0.10, 0.40] {
        let mut d = vec![[0.0_f64; 2]; dim * dim];
        for i in 0..n {
            for j in 0..n {
                let z = [k[i * n + j], 0.0];
                d[i * dim + j] = z;
                d[(n + i) * dim + n + j] = z;
            }
        }
        let t = [-gamma, 0.0];
        d[u0 * dim + n + u0] = t;
        d[(n + u0) * dim + u0] = [t[0], -t[1]];
        let (evs, _) = backend
            .hermitian()
            .solve_complex_hermitian(dim, &d)
            .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
        let mut z = 0.0_f64;
        for x in &evs {
            z += (-x / 2.25).exp();
        }
        let split = evs[1] - evs[0];
        let pert = 2.0 * gamma * psi[u0] * psi[u0];
        rows.push(WallRow {
            gamma,
            e_sym: evs[0],
            e_anti: evs[1],
            split,
            pert,
            rel: (split - pert).abs() / pert.max(1e-30),
            z,
            psi0_sq: psi[u0] * psi[u0],
        });
    }
    let _ = e0;
    Ok(rows)
}

pub fn theta_diff(backend: &ComputeBackend) -> SuiteResult<f64> {
    let (k, _, _, _, u0, _, _) = single_wall()?;
    let n = 303usize;
    let dim = 2 * n;
    let build = |th: f64| {
        let mut d = vec![[0.0_f64; 2]; dim * dim];
        for i in 0..n {
            for j in 0..n {
                let z = [k[i * n + j], 0.0];
                d[i * dim + j] = z;
                d[(n + i) * dim + n + j] = z;
            }
        }
        let t = [-0.10 * th.cos(), -0.10 * th.sin()];
        d[u0 * dim + n + u0] = t;
        d[(n + u0) * dim + u0] = [t[0], -t[1]];
        d
    };
    let (a, _) = backend
        .hermitian()
        .solve_complex_hermitian(dim, &build(0.0))
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let (b, _) = backend
        .hermitian()
        .solve_complex_hermitian(dim, &build(PI / 3.0))
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    Ok(a.iter()
        .zip(&b)
        .map(|(x, y)| (x - y).abs())
        .fold(0.0_f64, f64::max))
}

type AbRow = (f64, f64, f64, f64, f64, f64);

pub fn ab_ring(backend: &ComputeBackend, gamma: f64) -> SuiteResult<Vec<AbRow>> {
    let (k, _, _, _, u0, u1, _) = single_wall()?;
    let n = 303usize;
    let dim = 2 * n;
    let mut out = Vec::new();
    let mut z0 = 0.0;
    for phi in [0.0_f64, PI / 4.0, PI / 2.0, 3.0 * PI / 4.0, PI] {
        let mut d = vec![[0.0_f64; 2]; dim * dim];
        for i in 0..n {
            for j in 0..n {
                let z = [k[i * n + j], 0.0];
                d[i * dim + j] = z;
                d[(n + i) * dim + n + j] = z;
            }
        }
        d[u0 * dim + n + u0] = [-gamma, 0.0];
        d[(n + u0) * dim + u0] = [-gamma, 0.0];
        d[u1 * dim + n + u1] = [-gamma * phi.cos(), -gamma * phi.sin()];
        d[(n + u1) * dim + u1] = [-gamma * phi.cos(), gamma * phi.sin()];
        let (ev, _) = backend
            .hermitian()
            .solve_complex_hermitian(dim, &d)
            .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
        let mut z = 0.0_f64;
        for &x in &ev {
            z += (-x / 2.25).exp();
        }
        if phi == 0.0 {
            z0 = z;
        }
        out.push((phi, ev[0], ev[1], ev[1] - ev[0], z, z - z0));
    }
    Ok(out)
}

fn z2(x: f64) -> f64 {
    let mut s = 0.0;
    for n in 0..=200 {
        let nf = n as f64;
        s += 0.5 * (nf + 1.0) * (nf + 2.0) * (-(nf * x).powi(2)).exp();
    }
    s
}

fn invert_z(target: f64) -> f64 {
    let mut lo = 1.0e-13;
    let mut hi = 1.0;
    while z2(hi) > target && hi < 1e6 {
        hi *= 2.0;
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if z2(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

#[derive(Debug, Clone)]
pub struct FixedRow {
    pub rho: f64,
    pub b: f64,
    pub alpha_inv: f64,
    pub lambda: f64,
    pub x: f64,
    pub mkk: f64,
    pub r_wall: f64,
    pub nmax: usize,
    pub nkk: f64,
    pub residual: f64,
    pub found: bool,
}

pub fn fixed_point(rho: f64, b: f64) -> FixedRow {
    let m_gut = 9.394e15_f64;
    let alpha_gut = sim_core::constants::ssot_papers::ALPHA_GUT_INV.0;
    let m_p = 1.22089e19_f64;
    let ti = 9.0_f64;
    let nw = 81.0_f64;
    let _ = m_gut;
    let mut lo = 1.0_f64;
    let mut hi = 250.0_f64;
    let mut best = hi;
    for _ in 0..200 {
        let u = 0.5 * (lo + hi);
        let lambda = m_p * (2.0 * rho * (ti / nw) / u).sqrt();
        let zt = 3.0 * PI / ti * u;
        let x = invert_z(zt);
        let mkk = x * lambda;
        let _rw = PI * m_p / mkk;
        let nmax = (1.0 / x).floor() as usize;
        let sigma = (1..=nmax)
            .map(|n| {
                let nf = n as f64;
                0.5 * (nf + 1.0) * (nf + 2.0) * (1.0 / (nf * x)).ln()
            })
            .sum::<f64>();
        let ai = alpha_gut - (b / (2.0 * PI)) * sigma;
        let f = ai - u;
        if f > 0.0 {
            lo = u;
        } else {
            hi = u;
        }
        best = u;
    }
    let u = best;
    let lambda = m_p * (2.0 * rho * (ti / nw) / u).sqrt();
    let zt = 3.0 * PI / ti * u;
    let x = invert_z(zt);
    let mkk = x * lambda;
    let r_wall = PI * m_p / mkk;
    let nmax = (1.0 / x).floor() as usize;
    let nkk = (1..=nmax)
        .map(|n| 0.5 * (n as f64 + 1.0) * (n as f64 + 2.0))
        .sum::<f64>();
    let sigma = (1..=nmax)
        .map(|n| {
            let nf = n as f64;
            0.5 * (nf + 1.0) * (nf + 2.0) * (1.0 / (nf * x)).ln()
        })
        .sum::<f64>();
    let ai = alpha_gut - (b / (2.0 * PI)) * sigma;
    let residual = (ai - u).abs();
    FixedRow {
        rho,
        b,
        alpha_inv: ai,
        lambda,
        x,
        mkk,
        r_wall,
        nmax,
        nkk,
        residual,
        found: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ComputeBackend;

    #[test]
    fn b5_cavity_slab_d6_strictly_monotone() -> SuiteResult<()> {
        let rows = cavity_scan(&ComputeBackend::select())?;
        let d6 = rows.iter().filter(|r| r.grid == "D6").collect::<Vec<_>>();
        for w in d6.windows(2) {
            assert!(w[0].e0 > w[1].e0);
        }
        let z3 = rows.iter().filter(|r| r.grid == "Z3").collect::<Vec<_>>();
        for w in z3.windows(2) {
            assert!(w[0].e0 >= w[1].e0 - 1e-14);
        }
        let first = z3.first().map(|r| r.e0).unwrap_or(0.0);
        let last = z3.last().map(|r| r.e0).unwrap_or(0.0);
        assert!(first > last);
        Ok(())
    }

    #[test]
    fn b5_double_wall_fp64_tunneling_and_ab_flux_ring() -> SuiteResult<()> {
        let b = ComputeBackend::select();
        let wall = wall_scan(&b)?;
        let r = wall
            .iter()
            .find(|r| (r.gamma - 1e-6).abs() < 1e-18)
            .ok_or_else(|| SuiteError::InvalidInput("gamma".into()))?;
        assert!(r.rel < 1e-3);
        assert!(r.psi0_sq < 0.2);
        let td = theta_diff(&b)?;
        assert!(td < 1e-13);
        let ring = ab_ring(&b, 0.20)?;
        let s0 = ring.first().map(|x| x.3).unwrap_or(0.0);
        let sp = ring.last().map(|x| x.3).unwrap_or(0.0);
        assert!(sp < 0.70 * s0);
        let dz_half = ring[2].5;
        let dz_pi = ring[4].5;
        assert!(
            dz_pi < -1.0e-6 && dz_pi.abs() > 1.0e6 * td,
            "delta Z {dz_pi}"
        );
        assert!(
            (dz_half / dz_pi - 0.5).abs() < 1.0e-2,
            "AB cosine law {}",
            dz_half / dz_pi
        );
        Ok(())
    }

    #[test]
    fn b5_self_consistent_fixed_point_bisection() -> SuiteResult<()> {
        let mut all = Vec::new();
        for rho in [1.0_f64, 2.0, 4.0, 6.356] {
            for b in [-7.333_f64, 0.0, 1.0, 4.0] {
                all.push(fixed_point(rho, b));
            }
        }
        for r in &all {
            assert!(r.residual < 1e-11);
        }
        let one = fixed_point(1.0, 0.0);
        assert!((one.alpha_inv - 41.406).abs() < 1e-9);
        assert!(((one.lambda - 8.944e17) / 8.944e17).abs() < 1e-3);
        assert!((one.r_wall - 200.12).abs() < 0.2);
        let six = fixed_point(6.356, 0.0);
        assert!((six.r_wall - 79.38).abs() < 0.2);
        assert!(fixed_point(1.0, -7.333).alpha_inv > one.alpha_inv);
        assert!(one.alpha_inv > fixed_point(1.0, 1.0).alpha_inv);
        assert!(fixed_point(1.0, 1.0).alpha_inv > fixed_point(1.0, 4.0).alpha_inv);
        Ok(())
    }
}
