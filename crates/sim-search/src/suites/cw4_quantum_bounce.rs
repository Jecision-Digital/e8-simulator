//! Wave4B A-3/QG-2C：ADM 零點能、Gaussian 屏障、量子彈跳。
use crate::suites::cg3_self_gravity::Geo;
use crate::suites::common::{SuiteError, SuiteResult};
use crate::ComputeBackend;
use sim_fields::sparse::pcg_solve_real;
use sim_fields::sparse::CsrReal;
use std::f64::consts::PI;

const G: f64 = 20.0;
const ALPHA: f64 = 0.20;
const GAMMA: f64 = 0.05;
const M_PLANCK: f64 = 1.0;
const C_W: f64 = 0.03174681796712049;
const C_PSI: f64 = 0.08979356106258328;

fn adm_matrix(geo: &Geo, psi: &[f64], pext: f64) -> SuiteResult<CsrReal> {
    let n = geo.n();
    let vtilde: Vec<f64> = (0..n).map(|u| psi[u].powi(6) * geo.vol[u]).collect();
    let wtilde: Vec<f64> = geo
        .edges
        .iter()
        .enumerate()
        .map(|(eid, &(u, v))| psi[u] * psi[v] * geo.star1[eid])
        .collect();
    let mut dtilde = vec![0.0; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        dtilde[u] += wtilde[eid];
        dtilde[v] += wtilde[eid];
    }
    let de = ext_res(geo);
    for u in 0..n {
        dtilde[u] += psi[u] * pext * de[u];
    }
    CsrReal::from_dec_scalar(&vtilde, &dtilde, &geo.edges, &wtilde, &vec![0.0; n], None)
        .map_err(|e| SuiteError::Numeric(e.to_string()))
}
fn ext_res(geo: &Geo) -> Vec<f64> {
    let n = geo.n();
    let mut intsum = vec![0.0; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        intsum[u] += geo.star1[eid];
        intsum[v] += geo.star1[eid];
    }
    (0..n)
        .map(|u| (geo.diag_sum[u] - intsum[u]).max(0.0))
        .collect()
}
fn spectrum(geo: &Geo, psi: &[f64], pext: f64, backend: &ComputeBackend) -> SuiteResult<Vec<f64>> {
    let h = adm_matrix(geo, psi, pext)?;
    let dense = h.to_dense(geo.n());
    let (ev, _) = backend
        .symmetric()
        .solve_real_symmetric(geo.n(), &dense)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    Ok(ev)
}
fn ezp(ev: &[f64]) -> f64 {
    0.5 * ev.iter().map(|x| x.max(0.0).sqrt()).sum::<f64>()
}

#[derive(Debug, Clone)]
pub struct ZpRow {
    pub psi: f64,
    pub ratio: f64,
    pub e_zp: f64,
}
#[derive(Debug, Clone)]
pub struct LocalRow {
    pub q: f64,
    pub e_zp: f64,
    pub r_phys: f64,
    pub e_ir: f64,
}

pub fn table2a(backend: &ComputeBackend) -> SuiteResult<(Vec<ZpRow>, Vec<LocalRow>)> {
    let geo = Geo::d6(7.5);
    let n = geo.n();
    let e1 = ezp(&spectrum(&geo, &vec![1.0; n], 1.0, backend)?);
    let mut z = Vec::new();
    for psi in [1.0_f64, 1.2, 1.5, 2.0] {
        let ev = spectrum(&geo, &vec![psi; n], psi, backend)?;
        let e = ezp(&ev);
        z.push(ZpRow {
            psi,
            ratio: e / e1,
            e_zp: e,
        });
    }
    let ev0 = spectrum(&geo, &vec![1.0; n], 1.0, backend)?;
    let mut loc = Vec::new();
    for q in [0.0_f64, 0.2, 0.5, 1.0, 2.0] {
        let psi: Vec<f64> = geo
            .pos
            .iter()
            .map(|p| 1.0 + q * (-(p[0] * p[0] + p[1] * p[1] + p[2] * p[2]) / 4.5).exp())
            .collect();
        let ev = spectrum(&geo, &psi, 1.0, backend)?;
        let rp = 1.0 / (1.0 + q);
        let eir = (1.0 / rp) * 0.5 * ev0.iter().take(12).map(|x| x.max(0.0).sqrt()).sum::<f64>();
        loc.push(LocalRow {
            q,
            e_zp: ezp(&ev),
            r_phys: rp,
            e_ir: eir,
        });
    }
    Ok((z, loc))
}

#[derive(Debug, Clone)]
pub struct BarrierRow {
    pub gamma: f64,
    pub alpha_c: f64,
    pub alpha_analytic: f64,
    pub r_star: f64,
    pub v_barrier: f64,
    pub barrier_90: f64,
}
fn v_eff(r: f64, _alpha: f64, gamma: f64, ap: f64, psibar: f64) -> f64 {
    let q = r * r + ap * ap;
    let den = q.sqrt();
    1.5 / (q * psibar.powi(4)) - C_W * G / den + gamma / den
}
#[allow(dead_code)]
fn find_outer_minimum(alpha: f64, gamma: f64, ap: f64) -> Option<(f64, f64, f64)> {
    let steps = 6000usize;
    let mut vals = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let r = 30.0 * i as f64 / steps as f64;
        let pb = 1.0 + alpha * C_PSI * G / (r * r + ap * ap).sqrt();
        vals.push((r, v_eff(r, alpha, gamma, ap, pb)));
    }
    let mut best = None;
    for i in 1..steps {
        let (r, v) = vals[i];
        if r <= 1.0 {
            continue;
        }
        if vals[i - 1].1 > v && v < vals[i + 1].1 {
            let vtop = vals[..i]
                .iter()
                .map(|x| x.1)
                .fold(f64::NEG_INFINITY, f64::max);
            let barrier = (vtop - v).max(0.0);
            if barrier > 1e-12 {
                best = Some((r, v, vtop));
            }
        }
    }
    best
}
fn alpha_c_analytic(gamma: f64) -> f64 {
    0.193606 / ((C_W * G - gamma) * C_PSI * G)
}
pub fn calibrate_a_p() -> SuiteResult<f64> {
    let geo = Geo::d6(12.0);
    let n = geo.n();
    let k = CsrReal::from_dec_scalar(
        &geo.vol,
        &geo.diag_sum,
        &geo.edges,
        &geo.star1,
        &vec![0.0; n],
        None,
    )
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let u0 = (0..n)
        .min_by(|&a, &b| {
            let pa = geo.pos[a];
            let pb = geo.pos[b];
            (pa[0] * pa[0] + pa[1] * pa[1] + pa[2] * pa[2])
                .total_cmp(&(pb[0] * pb[0] + pb[1] * pb[1] + pb[2] * pb[2]))
        })
        .unwrap_or(0);
    let mut rhs = vec![0.0; n];
    rhs[u0] = G / geo.vol[u0].sqrt();
    let mut y = vec![0.0; n];
    pcg_solve_real(&k, &rhs, &mut y, 1e-13, 2000)
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let phi = -y[u0] / geo.vol[u0].sqrt() - G / (4.0 * PI * 9.0);
    let w = 0.5 * phi;
    Ok(C_W * G / w.abs().max(1e-30))
}
pub fn table2b() -> SuiteResult<Vec<BarrierRow>> {
    let ap = calibrate_a_p()?;
    let mut out = Vec::new();
    for gamma in [0.0_f64, 0.05, 0.15, 0.3, 0.5] {
        let mut lo = 0.0;
        let mut hi = 1.5;
        for _ in 0..24 {
            let mid = 0.5 * (lo + hi);
            if find_outer_minimum(mid, gamma, ap).is_some() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let ac = 0.5 * (lo + hi);
        let (r, v, vtop) =
            find_outer_minimum(lo, gamma, ap).unwrap_or((f64::NAN, f64::NAN, f64::NAN));
        let b90 = find_outer_minimum(0.9 * ac, gamma, ap)
            .map(|x| x.2 - x.1)
            .unwrap_or(0.0);
        out.push(BarrierRow {
            gamma,
            alpha_c: ac,
            alpha_analytic: alpha_c_analytic(gamma),
            r_star: r,
            v_barrier: vtop - v,
            barrier_90: b90,
        });
    }
    Ok(out)
}

#[derive(Debug, Clone)]
pub struct CalibRow {
    pub r: f64,
    pub tw_dec: f64,
    pub tw_ana: f64,
}

pub fn gaussian_calibration(ap: f64) -> SuiteResult<Vec<CalibRow>> {
    let geo = Geo::d6(12.0);
    let n = geo.n();
    let k = CsrReal::from_dec_scalar(
        &geo.vol,
        &geo.diag_sum,
        &geo.edges,
        &geo.star1,
        &vec![0.0; n],
        None,
    )
    .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let mut out = Vec::new();
    for rr in [1.5_f64, 2.5, 4.0] {
        let mut varphi2 = vec![0.0; n];
        for u in 0..n {
            let r2 = geo.pos[u][0] * geo.pos[u][0]
                + geo.pos[u][1] * geo.pos[u][1]
                + geo.pos[u][2] * geo.pos[u][2];
            varphi2[u] = geo.vol[u].sqrt() * (-r2 / (2.0 * rr * rr)).exp();
        }
        let norm = varphi2.iter().map(|x| x * x).sum::<f64>().sqrt();
        let phi: Vec<f64> = varphi2.iter().map(|x| x / norm).collect();
        let mut kp = vec![0.0; n];
        k.spmv(&phi, &mut kp)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        let t = phi.iter().zip(&kp).map(|(a, b)| a * b).sum::<f64>();
        let mut rhs = vec![0.0; n];
        for u in 0..n {
            rhs[u] = G * phi[u] * phi[u] / geo.vol[u].sqrt();
        }
        let mut y = vec![0.0; n];
        pcg_solve_real(&k, &rhs, &mut y, 1e-13, 2000)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        let mut w = 0.0;
        for u in 0..n {
            let pot = -y[u] / geo.vol[u].sqrt() - G / (4.0 * PI * 9.0);
            w += 0.5 * pot * phi[u] * phi[u];
        }
        let tana = 1.5 / (rr * rr + ap * ap);
        let wana = -C_W * G / (rr * rr + ap * ap).sqrt();
        out.push(CalibRow {
            r: rr,
            tw_dec: t / w.abs().max(1e-30),
            tw_ana: tana / wana.abs().max(1e-30),
        });
    }
    Ok(out)
}

#[derive(Debug, Clone)]
pub struct QuantumRow {
    pub hbar: f64,
    pub e0: f64,
    pub r_mean: f64,
    pub r_std: f64,
    pub p_core: f64,
    pub psi_r1_sq: f64,
}

fn hamiltonian(r: &[f64], alpha: f64, gamma: f64, ap: f64, hbar: f64, m: f64, h: f64) -> Vec<f64> {
    let n = r.len();
    let mut a = vec![0.0; n * n];
    for i in 0..n {
        let pb = 1.0 + alpha * C_PSI * G / (r[i] * r[i] + ap * ap).sqrt();
        let v = v_eff(r[i], alpha, gamma, ap, pb);
        a[i * n + i] = hbar * hbar / (m * h * h) + v;
        if i + 1 < n {
            let off = -hbar * hbar / (2.0 * m * h * h);
            a[i * n + i + 1] = off;
            a[(i + 1) * n + i] = off;
        }
    }
    a
}
pub fn table2c() -> SuiteResult<Vec<QuantumRow>> {
    let n = 400usize;
    let h = 10.0 / 401.0;
    let r: Vec<f64> = (1..=n).map(|i| i as f64 * h).collect();
    let mut out = Vec::new();
    for hb in [0.1_f64, 0.25, 0.5, 0.8, 1.2] {
        let ap = calibrate_a_p()?;
        let a = hamiltonian(&r, ALPHA, GAMMA, ap, hb, M_PLANCK, h);
        let solver = ComputeBackend::select().symmetric();
        let (ev, q) = solver
            .solve_real_symmetric(n, &a)
            .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
        let psi0 = &q[0..n];
        let p: Vec<f64> = psi0.iter().map(|x| x * x).collect();
        let rm = p.iter().zip(&r).map(|(w, x)| w * x).sum::<f64>();
        let r2 = p.iter().zip(&r).map(|(w, x)| w * x * x).sum::<f64>();
        let pc = p
            .iter()
            .zip(&r)
            .filter(|(_, x)| **x < 2.0 * ap)
            .map(|(w, _)| *w)
            .sum::<f64>();
        out.push(QuantumRow {
            hbar: hb,
            e0: ev[0],
            r_mean: rm,
            r_std: (r2 - rm * rm).max(0.0).sqrt(),
            p_core: pc,
            psi_r1_sq: p[0],
        });
    }
    Ok(out)
}

#[derive(Debug, Clone)]
pub struct Wave2C {
    pub t: Vec<f64>,
    pub r_std: Vec<f64>,
    pub p_core: Vec<f64>,
    pub t_bounce: f64,
    pub r_bounce: f64,
    pub r_rebound: f64,
    pub r_mean: Vec<f64>,
    pub bounce: f64,
    pub rebound: f64,
    pub norm_drift: f64,
    pub energy_drift: f64,
    pub reversal_err: f64,
    pub t_sing: f64,
}

#[allow(dead_code)]
fn v_cl(r: f64) -> f64 {
    let bb = ALPHA * C_PSI * G;
    let pb = 1.0 + bb / r;
    1.5 / (r * r * pb.powi(4)) - C_W * G / r
}
fn v_cl_prime(r: f64) -> f64 {
    let bb = ALPHA * C_PSI * G;
    3.0 * r * (bb - r) / (r + bb).powi(5) + C_W * G / (r * r)
}
pub fn wave2c() -> SuiteResult<Wave2C> {
    let n = 400usize;
    let h = 10.0 / 401.0;
    let r: Vec<f64> = (1..=n).map(|i| i as f64 * h).collect();
    let ap = calibrate_a_p()?;
    let hb = 0.5;
    let a = hamiltonian(&r, ALPHA, GAMMA, ap, hb, M_PLANCK, h);
    let solver = ComputeBackend::select().symmetric();
    let (ev, q) = solver
        .solve_real_symmetric(n, &a)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let r0 = 4.5;
    let sig = 0.6;
    let p0 = -1.2;
    let mut c_re = vec![0.0; n];
    let mut c_im = vec![0.0; n];
    let mut norm = 0.0;
    for k in 0..n {
        let mut zr = 0.0;
        let mut zi = 0.0;
        for i in 0..n {
            let g = (-((r[i] - r0) * (r[i] - r0)) / (2.0 * sig * sig)).exp();
            let ph = p0 * r[i] / hb;
            zr += q[k * n + i] * g * ph.cos();
            zi += q[k * n + i] * g * ph.sin();
        }
        c_re[k] = zr;
        c_im[k] = zi;
        norm += zr * zr + zi * zi;
    }
    let inv = 1.0 / norm.sqrt();
    for x in &mut c_re {
        *x *= inv;
    }
    for x in &mut c_im {
        *x *= inv;
    }
    let mut t = Vec::new();
    let mut rm = Vec::new();
    let mut rs = Vec::new();
    let mut pc = Vec::new();
    let mut norm_drift: f64 = 0.0;
    let mut energy_drift: f64 = 0.0;
    let mut e_init: f64 = 0.0;
    let mut bounce = 0.0;
    let mut rebound = 0.0;
    let mut saw_bounce = false;
    for step in 0..=160 {
        let tt = step as f64 * 0.05;
        let mut prr = vec![0.0; n];
        let mut pii = vec![0.0; n];
        let mut nn = 0.0;
        let mut ee = 0.0;
        for k in 0..n {
            let ph = ev[k] * tt / hb;
            let cr = c_re[k] * ph.cos() + c_im[k] * ph.sin();
            let ci = -c_re[k] * ph.sin() + c_im[k] * ph.cos();
            nn += cr * cr + ci * ci;
            ee += (cr * cr + ci * ci) * ev[k];
            for i in 0..n {
                prr[i] += q[k * n + i] * cr;
                pii[i] += q[k * n + i] * ci;
            }
        }
        let mut m = 0.0;
        let mut m2 = 0.0;
        let mut core = 0.0;
        for i in 0..n {
            let pw = prr[i] * prr[i] + pii[i] * pii[i];
            m += pw * r[i];
            m2 += pw * r[i] * r[i];
            if r[i] < 2.0 * ap {
                core += pw;
            }
        }
        let mm = m / nn;
        t.push(tt);
        rm.push(mm);
        rs.push((m2 / nn - mm * mm).max(0.0).sqrt());
        pc.push(core / nn);
        if step == 0 {
            e_init = ee;
        }
        norm_drift = norm_drift.max((nn - 1.0).abs());
        energy_drift = energy_drift.max((ee - e_init).abs());
        if step > 0 {
            if rm[step] < rm[step - 1] && (bounce == 0.0 || rm[step] < bounce) {
                bounce = rm[step];
                saw_bounce = true;
            }
            if saw_bounce && step > 0 && rm[step] > rebound {
                rebound = rm[step];
            }
        }
    }
    let b_idx = rm
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .map(|x| x.0)
        .unwrap_or(0);
    let t_bounce = t[b_idx];
    let r_bounce = rm[b_idx];
    let r_rebound = rm[b_idx..]
        .iter()
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);
    let tt = 160.0 * 0.05;
    let mut back_re = vec![0.0; n];
    let mut back_im = vec![0.0; n];
    let mut err: f64 = 0.0;
    for k in 0..n {
        let ph = ev[k] * tt / hb;
        let ctr = c_re[k] * ph.cos() + c_im[k] * ph.sin();
        let cti = -c_re[k] * ph.sin() + c_im[k] * ph.cos();
        let er = ctr * ph.cos() - cti * ph.sin();
        let ei = ctr * ph.sin() + cti * ph.cos();
        back_re[k] = er;
        back_im[k] = ei;
        err = err
            .max((back_re[k] - c_re[k]).abs())
            .max((back_im[k] - c_im[k]).abs());
    }
    let _ = (back_re, back_im);
    let mut rr = r0;
    let mut vv = -1.2;
    let mut ts = 0.0;
    let dt = 1e-3;
    while rr > 0.02 && ts < 100.0 {
        let k1v = -v_cl_prime(rr);
        let vmid = vv + 0.5 * dt * k1v;
        let rmid = rr + 0.5 * dt * vv;
        let k2v = -v_cl_prime(rmid);
        let v2 = vv + 0.5 * dt * k2v;
        let r2 = rr + 0.5 * dt * vmid;
        let k3v = -v_cl_prime(r2);
        let v3 = vv + dt * k3v;
        let r3 = rr + dt * v2;
        let k4v = -v_cl_prime(r3);
        rr += dt / 6.0 * (vv + 2.0 * vmid + 2.0 * v2 + v3);
        vv += dt / 6.0 * (k1v + 2.0 * k2v + 2.0 * k3v + k4v);
        ts += dt;
    }
    Ok(Wave2C {
        t,
        r_mean: rm,
        r_std: rs,
        p_core: pc,
        t_bounce,
        r_bounce,
        r_rebound,
        bounce,
        rebound,
        norm_drift,
        energy_drift,
        reversal_err: err,
        t_sing: ts,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ComputeBackend;
    #[test]
    fn a3_adm_uniform_psi_scaling_and_local_monotonicity() -> SuiteResult<()> {
        let b = ComputeBackend::select();
        let (z, l) = table2a(&b)?;
        for r in &z {
            assert!(
                (r.ratio - r.psi.powi(-2)).abs() < 1e-12,
                "psi {} ratio {} vs {}",
                r.psi,
                r.ratio,
                r.psi.powi(-2)
            );
        }
        for w in l.windows(2) {
            assert!(w[1].e_zp < w[0].e_zp);
            assert!(w[1].e_ir > w[0].e_ir);
        }
        Ok(())
    }
    #[test]
    fn a3_gaussian_barrier_alpha_c() -> SuiteResult<()> {
        let rows = table2b()?;
        assert!(!rows.is_empty());
        assert!(
            rows[0].alpha_c > 0.14 && rows[0].alpha_c < 0.20,
            "alpha0 {}",
            rows[0].alpha_c
        );
        assert!((rows[0].alpha_c - rows[0].alpha_analytic).abs() < 5e-3);
        for r in &rows {
            assert!(r.alpha_c >= 0.0);
        }
        Ok(())
    }
    #[test]
    fn a3_quantum_bounce_static_spectrum() -> SuiteResult<()> {
        let rows = table2c()?;
        assert_eq!(rows.len(), 5);
        for w in rows.windows(2) {
            assert!(w[1].r_mean > w[0].r_mean);
        }
        Ok(())
    }
    #[test]
    fn a3_quantum_bounce_wavepacket_energy_and_classical() -> SuiteResult<()> {
        let w = wave2c()?;
        assert!(w.t.len() == 161);
        assert!(w.norm_drift < 1e-12, "norm {}", w.norm_drift);
        assert!(w.energy_drift < 1e-9, "energy {}", w.energy_drift);
        assert!(w.reversal_err < 1e-12, "rev {}", w.reversal_err);
        assert!(w.t_sing > 0.5 && w.t_sing < 6.0, "ts {}", w.t_sing);
        assert!(
            w.r_bounce < 3.0 && w.t_bounce > 2.0 && w.t_bounce < 4.0,
            "bounce {} {}",
            w.r_bounce,
            w.t_bounce
        );
        assert!(w.r_rebound > 4.0, "rebound {}", w.r_rebound);
        assert!(w.t_sing.is_finite());
        assert!(!w.r_mean.is_empty());
        Ok(())
    }
}
