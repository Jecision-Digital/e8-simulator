//! Wave 3A-2 B-3：雙向自洽重力/Higgs 與 Gaussian modular 第一定律。
use crate::suites::cg3_self_gravity::{build_hamiltonian_sparse, Geo};
use crate::suites::ch1b_mexican_hat::{background_from_g3, lap_dec, solve_higgs, Background};
use crate::suites::common::{SuiteError, SuiteResult};
use crate::ComputeBackend;
use sim_core::traits::SymmetricEigensolver;
use sim_fields::sparse::{lanczos_lowest_real, pcg_solve_real, CsrReal};

const G_GRAV: f64 = 20.0;
const ALPHA_PN: f64 = 0.08;
const V_HIGGS: f64 = 1.0;
const LAMBDA_H: f64 = 0.607;
const XI: f64 = 1.0;

#[derive(Debug, Clone)]
pub struct SelfRow {
    pub eta: f64,
    pub min_mu: f64,
    pub max_psi_c: f64,
    pub r_rms: f64,
    pub h_core: f64,
    pub e_tot: f64,
    pub iters: usize,
    pub residual: f64,
    pub phase: &'static str,
}

fn build_keff_sparse(geo: &Geo, mu: &[f64], eta: f64) -> SuiteResult<(CsrReal, f64)> {
    let n = geo.n();
    let mu_ext = 1.0 - eta * V_HIGGS * V_HIGGS;
    let mut int_sum = vec![0.0_f64; n];
    let mut d_eff = vec![0.0_f64; n];
    let mut off = vec![0.0_f64; geo.edges.len()];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let w = 0.5 * (mu[u] + mu[v]) * geo.star1[eid];
        int_sum[u] += geo.star1[eid];
        int_sum[v] += geo.star1[eid];
        d_eff[u] += w;
        d_eff[v] += w;
        off[eid] = -w / (geo.vol[u] * geo.vol[v]).sqrt();
    }
    let mut t = Vec::with_capacity(2 * geo.edges.len() + n);
    for u in 0..n {
        let de = (geo.diag_sum[u] - int_sum[u]).max(0.0);
        d_eff[u] += 0.5 * (mu[u] + mu_ext) * de;
        t.push((u, u, d_eff[u] / geo.vol[u]));
    }
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        t.push((u, v, off[eid]));
        t.push((v, u, off[eid]));
    }
    Ok((
        CsrReal::from_triplets(n, &t).map_err(|e| SuiteError::Numeric(e.to_string()))?,
        mu_ext,
    ))
}

pub fn self_scan(backend: &ComputeBackend) -> SuiteResult<Vec<SelfRow>> {
    let geo = Geo::d6(10.5);
    let n = geo.n();
    let solver = backend.symmetric();
    let r_int = 7.5_f64;
    let mut rows = Vec::new();
    for eta in [0.0_f64, 0.05, 0.15, 0.20, 0.30] {
        let mut h = vec![1.0_f64; n];
        let mut varphi = {
            let mut v = vec![0.0_f64; n];
            let mut norm = 0.0_f64;
            for (i, p) in geo.pos.iter().enumerate() {
                let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
                v[i] = (-0.5 * r2).exp();
                norm += v[i] * v[i];
            }
            let inv = 1.0 / norm.sqrt();
            for x in &mut v {
                *x *= inv;
            }
            v
        };
        let mut phi = vec![0.0_f64; n];
        let mut residual = 1.0;
        let mut iters = 0;
        let mut e0 = 0.0;
        let mut y = vec![0.0_f64; n];
        for it in 0..300 {
            iters = it + 1;
            let mu: Vec<f64> = h.iter().map(|x| (1.0 - eta * x * x).max(0.1)).collect();
            let (k, mu_ext) = build_keff_sparse(&geo, &mu, eta)?;
            let rhs: Vec<f64> = (0..n)
                .map(|u| G_GRAV * varphi[u] * varphi[u] / geo.vol[u].sqrt())
                .collect();
            let (_its, res) = pcg_solve_real(&k, &rhs, &mut y, 1.0e-13, 600)
                .map_err(|e| SuiteError::Numeric(e.to_string()))?;
            let phi_new: Vec<f64> = (0..n)
                .map(|i| {
                    -y[i] / geo.vol[i].sqrt()
                        - G_GRAV / (4.0 * std::f64::consts::PI * mu_ext * r_int)
                })
                .collect();
            let max_dp = phi_new
                .iter()
                .zip(&phi)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            for i in 0..n {
                phi[i] = 0.5 * phi[i] + 0.5 * phi_new[i];
            }
            let psi: Vec<f64> = phi.iter().map(|p| (1.0 - ALPHA_PN * p).max(0.05)).collect();
            let psi_ext = 1.0 + ALPHA_PN * G_GRAV / (4.0 * std::f64::consts::PI * mu_ext * r_int);
            let (diag, off) =
                build_hamiltonian_sparse(&geo, &phi, ALPHA_PN, G_GRAV / mu_ext, r_int);
            let mut t = Vec::with_capacity(n + 2 * geo.edges.len());
            for (u, d) in diag.iter().enumerate() {
                t.push((u, u, *d));
            }
            for (eid, &(u, v)) in geo.edges.iter().enumerate() {
                t.push((u, v, off[eid]));
                t.push((v, u, off[eid]));
            }
            let hadm =
                CsrReal::from_triplets(n, &t).map_err(|e| SuiteError::Numeric(e.to_string()))?;
            let (ev, vecs, _, _) =
                lanczos_lowest_real(&hadm, 1, 1, 24, 1.0e-12, 30, solver.as_ref(), Some(&varphi))
                    .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
            e0 = ev[0];
            varphi = vecs[0..n].to_vec();
            let lap = lap_dec(&geo, &psi, psi_ext)?;
            // B-3 曲率峰值：psi_c = 5/4 由 256p^5 - 3125p + 3125 的雙根給出。
            // Lean4-Anchor: E8Simulator.QuantumGravity.adm_ricci_peak_factorization
            // Lean4-Anchor: E8Simulator.QuantumGravity.adm_ricci_peak_global_bound
            let r3: Vec<f64> = psi
                .iter()
                .enumerate()
                .map(|(i, p)| -8.0 * p.powi(-5) * lap[i])
                .collect();
            let bg = Background {
                alpha_pn: ALPHA_PN,
                psi_c: psi.clone(),
                ricci_r3: r3.clone(),
                max_r3: r3.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                t_solve_s: 0.0,
            };
            let sol = solve_higgs(&geo, &bg, LAMBDA_H, XI, V_HIGGS)?;
            let max_dh = sol
                .h
                .iter()
                .zip(&h)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f64::max);
            for i in 0..n {
                h[i] = 0.5 * h[i] + 0.5 * sol.h[i];
            }
            residual = max_dp.max(max_dh).max(res);
            if residual < 1e-11 && it > 2 {
                break;
            }
        }
        let mu_min = (1.0 - eta * h.iter().map(|x| x * x).fold(0.0, f64::max)).max(0.1);
        let mut core = 0usize;
        let mut best = f64::INFINITY;
        for (i, p) in geo.pos.iter().enumerate() {
            let r = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            if r < best {
                best = r;
                core = i;
            }
        }
        let max_psi = phi
            .iter()
            .map(|p| (1.0 - ALPHA_PN * p).max(0.05))
            .fold(0.0, f64::max);
        let r_rms = (varphi
            .iter()
            .enumerate()
            .map(|(i, x)| {
                x * x
                    * (geo.pos[i][0] * geo.pos[i][0]
                        + geo.pos[i][1] * geo.pos[i][1]
                        + geo.pos[i][2] * geo.pos[i][2])
            })
            .sum::<f64>())
        .sqrt();
        let u_obs: f64 = phi.iter().zip(&varphi).map(|(p, v)| p * v * v).sum();
        let w_obs = 0.5 * u_obs;
        let e_tot = e0 - w_obs;
        rows.push(SelfRow {
            eta,
            min_mu: mu_min,
            max_psi_c: max_psi,
            r_rms,
            h_core: h[core],
            e_tot,
            iters,
            residual,
            phase: if r_rms < 0.5 { "collapsed" } else { "smooth" },
        });
    }
    Ok(rows)
}

fn sqrt_inv(
    a: &[f64],
    n: usize,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<(Vec<f64>, Vec<f64>)> {
    let (ev, q) = solver
        .solve_real_symmetric(n, a)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let mut s = vec![0.0_f64; n * n];
    let mut si = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in 0..n {
            let mut a1 = 0.0;
            let mut a2 = 0.0;
            for k in 0..n {
                let l = ev[k].max(1e-14);
                a1 += q[k * n + i] * l.sqrt() * q[k * n + j];
                a2 += q[k * n + i] / l.sqrt() * q[k * n + j];
            }
            s[i * n + j] = a1;
            si[i * n + j] = a2;
        }
    }
    Ok((s, si))
}
fn mul(a: &[f64], b: &[f64], n: usize) -> Vec<f64> {
    let mut c = vec![0.0_f64; n * n];
    for i in 0..n {
        for k in 0..n {
            if a[i * n + k] != 0.0 {
                for j in 0..n {
                    c[i * n + j] += a[i * n + k] * b[k * n + j];
                }
            }
        }
    }
    c
}

fn sub(a: &[f64], n: usize, reg: &[usize]) -> Vec<f64> {
    let na = reg.len();
    let mut s = vec![0.0_f64; na * na];
    for i in 0..na {
        for j in 0..na {
            s[i * na + j] = a[reg[i] * n + reg[j]];
        }
    }
    s
}
fn tr(a: &[f64], n: usize) -> f64 {
    (0..n).map(|i| a[i * n + i]).sum()
}
// Lean4-Anchor: E8Simulator.QuantumGravity.symmetric_2x2_real_discriminant
fn ent(m: &[f64], n: usize, solver: &dyn SymmetricEigensolver) -> SuiteResult<f64> {
    let (ev, _) = solver
        .solve_real_symmetric(n, m)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let mut s = 0.0;
    for l in ev {
        let nu = l.max(0.0).sqrt();
        let d = nu - 0.5;
        if d > 1e-15 {
            s += (nu + 0.5) * (nu + 0.5).ln() - d * d.ln();
        }
    }
    Ok(s)
}

#[derive(Debug, Clone)]
pub struct GaussRow {
    pub pert: &'static str,
    pub r_a: f64,
    pub n_a: usize,
    pub s0: f64,
    pub ds: f64,
    pub dk: f64,
    pub rel: f64,
}

pub fn gaussian_scan(backend: &ComputeBackend) -> SuiteResult<Vec<GaussRow>> {
    let geo = Geo::d6(7.5);
    let n = geo.n();
    let solver = backend.symmetric();
    let m0 = 0.25_f64;
    let mut k = vec![0.0_f64; n * n];
    for u in 0..n {
        k[u * n + u] = geo.diag_sum[u] / geo.vol[u] + m0 * m0;
    }
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let off = -geo.star1[eid] / (geo.vol[u] * geo.vol[v]).sqrt();
        k[u * n + v] = off;
        k[v * n + u] = off;
    }
    let (sx, inv) = sqrt_inv(&k, n, solver.as_ref())?;
    let mut x = vec![0.0_f64; n * n];
    let mut p = vec![0.0_f64; n * n];
    for i in 0..n * n {
        x[i] = 0.5 * inv[i];
        p[i] = 0.5 * sx[i];
    }
    let bg = background_from_g3(&geo, ALPHA_PN, G_GRAV, 4.5, 11, solver.as_ref())?;
    let mut rows = Vec::new();
    let eps = 1e-6;
    for r_a in [1.8_f64, 2.5, 3.2] {
        let reg: Vec<usize> = (0..n)
            .filter(|&u| {
                let q = geo.pos[u];
                (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() <= r_a
            })
            .collect();
        let na = reg.len();
        let xa = sub(&x, n, &reg);
        let pa = sub(&p, n, &reg);
        let (sxa, invxa) = sqrt_inv(&xa, na, solver.as_ref())?;
        let m = mul(&mul(&sxa, &pa, na), &sxa, na);
        let (lam, q) = solver
            .solve_real_symmetric(na, &m)
            .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
        let mut nu = vec![0.0_f64; na];
        let mut beta = vec![0.0_f64; na];
        for kk in 0..na {
            nu[kk] = lam[kk].max(0.25).sqrt();
            beta[kk] = if nu[kk] > 0.5 + 1e-12 {
                ((nu[kk] + 0.5) / (nu[kk] - 0.5)).ln()
            } else {
                0.0
            };
        }
        let s0 = ent(&m, na, solver.as_ref())?;
        let mut hx = vec![0.0_f64; na * na];
        let mut hp = vec![0.0_f64; na * na];
        for i in 0..na {
            for j in 0..na {
                let mut a1 = 0.0;
                let mut a2 = 0.0;
                for kk in 0..na {
                    a1 += q[kk * na + i] * beta[kk] * nu[kk] * q[kk * na + j];
                    a2 += q[kk * na + i] * beta[kk] / nu[kk] * q[kk * na + j];
                }
                hx[i * na + j] = a1;
                hp[i * na + j] = a2;
            }
        }
        let hx = mul(&mul(&invxa, &hx, na), &invxa, na);
        let hp = mul(&mul(&sxa, &hp, na), &sxa, na);
        for (name, dmat) in [
            ("uniform_mass", {
                let mut d = vec![0.0_f64; n * n];
                for u in 0..n {
                    d[u * n + u] = 1.0;
                }
                d
            }),
            ("diag_R3", {
                let mut d = vec![0.0_f64; n * n];
                for u in 0..n {
                    d[u * n + u] = bg.ricci_r3[u];
                }
                d
            }),
        ] {
            let mut kp = k.clone();
            let mut km = k.clone();
            for i in 0..n * n {
                kp[i] += eps * dmat[i];
                km[i] -= eps * dmat[i];
            }
            let (sxp, invp) = sqrt_inv(&kp, n, solver.as_ref())?;
            let (sxm, invm) = sqrt_inv(&km, n, solver.as_ref())?;
            let xp: Vec<f64> = invp.iter().map(|v| 0.5 * v).collect();
            let pp: Vec<f64> = sxp.iter().map(|v| 0.5 * v).collect();
            let xm: Vec<f64> = invm.iter().map(|v| 0.5 * v).collect();
            let pm: Vec<f64> = sxm.iter().map(|v| 0.5 * v).collect();
            let xap = sub(&xp, n, &reg);
            let pap = sub(&pp, n, &reg);
            let xam = sub(&xm, n, &reg);
            let pam = sub(&pm, n, &reg);
            let (sxap, _) = sqrt_inv(&xap, na, solver.as_ref())?;
            let (sxam, _) = sqrt_inv(&xam, na, solver.as_ref())?;
            let mp = mul(&mul(&sxap, &pap, na), &sxap, na);
            let mm = mul(&mul(&sxam, &pam, na), &sxam, na);
            let ds =
                (ent(&mp, na, solver.as_ref())? - ent(&mm, na, solver.as_ref())?) / (2.0 * eps);
            let dx: Vec<f64> = xap
                .iter()
                .zip(&xam)
                .map(|(a, b)| (a - b) / (2.0 * eps))
                .collect();
            let dp: Vec<f64> = pap
                .iter()
                .zip(&pam)
                .map(|(a, b)| (a - b) / (2.0 * eps))
                .collect();
            let dk = 0.5 * (tr(&mul(&hx, &dx, na), na) + tr(&mul(&hp, &dp, na), na));
            let rel = (ds - dk).abs() / dk.abs().max(1e-30);
            rows.push(GaussRow {
                pert: name,
                r_a,
                n_a: na,
                s0,
                ds,
                dk,
                rel,
            });
        }
    }
    Ok(rows)
}

pub fn modular_reconstruction(backend: &ComputeBackend, r_a: f64) -> SuiteResult<f64> {
    let geo = Geo::d6(7.5);
    let n = geo.n();
    let solver = backend.symmetric();
    let m0 = 0.25_f64;
    let mut k = vec![0.0_f64; n * n];
    for u in 0..n {
        k[u * n + u] = geo.diag_sum[u] / geo.vol[u] + m0 * m0;
    }
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let o = -geo.star1[eid] / (geo.vol[u] * geo.vol[v]).sqrt();
        k[u * n + v] = o;
        k[v * n + u] = o;
    }
    // Lean4-Anchor: E8Simulator.QuantumGravity.pure_gaussian_symplectic_similarity
    let (sx, inv) = sqrt_inv(&k, n, solver.as_ref())?;
    let mut x = vec![0.0_f64; n * n];
    let mut p = vec![0.0_f64; n * n];
    for i in 0..n * n {
        x[i] = 0.5 * inv[i];
        p[i] = 0.5 * sx[i];
    }
    let reg: Vec<usize> = (0..n)
        .filter(|&u| {
            let q = geo.pos[u];
            (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt() <= r_a
        })
        .collect();
    let na = reg.len();
    let xa = sub(&x, n, &reg);
    let pa = sub(&p, n, &reg);
    let (sxa, _) = sqrt_inv(&xa, na, solver.as_ref())?;
    let m = mul(&mul(&sxa, &pa, na), &sxa, na);
    let (lam, q) = solver
        .solve_real_symmetric(na, &m)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let mut max = 0.0_f64;
    for i in 0..na {
        for j in 0..na {
            let mut rec = 0.0_f64;
            for k in 0..na {
                rec += q[k * na + i] * lam[k] * q[k * na + j];
            }
            max = max.max((m[i * na + j] - rec).abs());
        }
    }
    Ok(max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ComputeBackend;

    #[test]
    fn b3_bidirectional_variable_g_and_higgs_closure() -> SuiteResult<()> {
        let rows = self_scan(&ComputeBackend::select())?;
        for r in &rows {
            assert!(r.residual < 1.0e-10, "res {}", r.residual);
            assert!(r.min_mu > 0.5, "min mu {}", r.min_mu);
        }
        for w in rows.windows(2) {
            assert!(w[1].max_psi_c > w[0].max_psi_c);
            assert!(w[1].r_rms < w[0].r_rms);
            assert!(w[1].e_tot < w[0].e_tot);
        }
        for r in &rows {
            assert!(r.residual < 1e-10);
            assert!(r.min_mu > 0.5);
            assert!(r.e_tot < 0.0);
            if r.eta <= 0.15 {
                assert_eq!(r.phase, "smooth");
                assert!(r.r_rms > 2.5);
            }
        }
        let smooth = rows.iter().filter(|r| r.eta <= 0.15).collect::<Vec<_>>();
        for w in smooth.windows(2) {
            assert!(w[1].h_core < w[0].h_core);
        }
        for r in rows.iter().filter(|r| r.eta >= 0.20) {
            assert_eq!(r.phase, "collapsed");
            assert!(r.r_rms < 0.2);
            assert!(r.h_core < 0.85);
        }
        let geo = crate::suites::cg3_self_gravity::Geo::d6(10.5);
        let solver = ComputeBackend::select().symmetric();
        let sol = crate::suites::cg3_self_gravity::solve_soliton_sparse(
            &geo,
            G_GRAV,
            7.5,
            ALPHA_PN,
            0.0,
            0,
            solver.as_ref(),
        )?;
        let psi: Vec<f64> = sol
            .potential
            .iter()
            .map(|p| (1.0 - ALPHA_PN * p).max(0.05))
            .collect();
        let psi_ext = 1.0 + ALPHA_PN * G_GRAV / (4.0 * std::f64::consts::PI * 7.5);
        let lap = lap_dec(&geo, &psi, psi_ext)?;
        let r3: Vec<f64> = psi
            .iter()
            .enumerate()
            .map(|(i, p)| -8.0 * p.powi(-5) * lap[i])
            .collect();
        let bg = Background {
            alpha_pn: ALPHA_PN,
            psi_c: psi.clone(),
            ricci_r3: r3,
            max_r3: 0.0,
            t_solve_s: 0.0,
        };
        let hig = solve_higgs(&geo, &bg, LAMBDA_H, XI, V_HIGGS)?;
        let mut core = 0usize;
        let mut best = f64::INFINITY;
        for (i, p) in geo.pos.iter().enumerate() {
            let rr = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            if rr < best {
                best = rr;
                core = i;
            }
        }
        let max_psi_one = psi.iter().cloned().fold(0.0_f64, f64::max);
        let one = [max_psi_one, sol.r_rms, hig.h[core], sol.etot];
        let zero = [
            rows[0].max_psi_c,
            rows[0].r_rms,
            rows[0].h_core,
            rows[0].e_tot,
        ];
        let mut md = 0.0_f64;
        for (a, b) in one.iter().zip(&zero) {
            md = md.max((a - b).abs());
        }
        println!("eta0 one-way max diff = {md:.3e}");
        assert!(md < 1e-8);
        Ok(())
    }

    #[test]
    fn b3_gaussian_modular_first_law_exact() -> SuiteResult<()> {
        let rows = gaussian_scan(&ComputeBackend::select())?;
        for r in &rows {
            assert!(r.s0 > 0.1, "S0 {}", r.s0);
            assert!(r.dk.abs() > 1e-4, "dK {}", r.dk);
            assert!(r.rel < 1e-5, "rel {}", r.rel);
        }
        assert!(modular_reconstruction(&ComputeBackend::select(), 2.5)? < 1e-12);
        Ok(())
    }
}
