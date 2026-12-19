//! v0.6 Wave 2B：A-5 真 8V Wilson–Callias 零模。
use sim_fields::sparse::{lanczos_lowest_complex, CsrComplex};
use sim_geom::lattice::FullDecComplex;

use crate::suites::common::{SuiteError, SuiteResult};
use crate::suites::cw2_su2_monopole::relaxed_d6_monopole;

const Y_JR: f64 = 1.5;

fn norm3(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
#[cfg(test)]
fn qmul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
#[cfg(test)]
fn qconj(q: [f64; 4]) -> [f64; 4] {
    [q[0], -q[1], -q[2], -q[3]]
}
#[cfg(test)]
fn qrot(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let r = qmul(qmul(q, [0.0, v[0], v[1], v[2]]), qconj(q));
    [r[1], r[2], r[3]]
}
fn cmul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
fn cadd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn cconj(a: [f64; 2]) -> [f64; 2] {
    [a[0], -a[1]]
}
fn cabs(a: [f64; 2]) -> f64 {
    a[0] * a[0] + a[1] * a[1]
}
fn u_mat(q: [f64; 4]) -> [[[f64; 2]; 2]; 2] {
    [
        [[q[0], -q[3]], [-q[2], -q[1]]],
        [[q[2], -q[1]], [q[0], q[3]]],
    ]
}
fn u_dag(q: [f64; 4]) -> [[[f64; 2]; 2]; 2] {
    let u = u_mat(q);
    [
        [cconj(u[0][0]), cconj(u[1][0])],
        [cconj(u[0][1]), cconj(u[1][1])],
    ]
}
fn pauli(e: [f64; 3]) -> [[[f64; 2]; 2]; 2] {
    [[[e[2], 0.0], [e[0], -e[1]]], [[e[0], e[1]], [-e[2], 0.0]]]
}
fn idx(u: usize, a: usize, s: usize) -> usize {
    4 * u + 2 * a + s
}

fn build_d0(full: &FullDecComplex, phi: &[[f64; 3]], q: &[[f64; 4]], y: f64) -> Vec<[f64; 2]> {
    let n = full.int_v.len();
    let dim = 4 * n;
    let mut d = vec![[0.0; 2]; dim * dim];
    for u in 0..n {
        let p = phi[u];
        let m = [[[p[2], 0.0], [p[0], -p[1]]], [[p[0], p[1]], [-p[2], 0.0]]];
        for a in 0..2 {
            for b in 0..2 {
                let v = [y * m[a][b][0], y * m[a][b][1]];
                for s in 0..2 {
                    d[idx(u, a, s) * dim + idx(u, b, s)] =
                        cadd(d[idx(u, a, s) * dim + idx(u, b, s)], v);
                }
            }
        }
    }
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        if u >= n || v >= n {
            continue;
        }
        let dx = [
            full.points[v][0] - full.points[u][0],
            full.points[v][1] - full.points[u][1],
            full.points[v][2] - full.points[u][2],
        ];
        let ell = norm3(dx);
        if ell < 1e-14 {
            continue;
        }
        let ehat = [dx[0] / ell, dx[1] / ell, dx[2] / ell];
        let c = 0.5 * full.star1[eid] * ell / (full.star0[u] * full.star0[v]).sqrt();
        let uq = u_mat(q[eid]);
        let uqd = u_dag(q[eid]);
        let pm = pauli(ehat);
        for a in 0..2 {
            for b in 0..2 {
                for ss in 0..2 {
                    for tt in 0..2 {
                        let fwd = cmul([-c * uq[a][b][0], -c * uq[a][b][1]], pm[ss][tt]);
                        let rev = cmul([c * uqd[a][b][0], c * uqd[a][b][1]], pm[ss][tt]);
                        d[idx(v, a, ss) * dim + idx(u, b, tt)] =
                            cadd(d[idx(v, a, ss) * dim + idx(u, b, tt)], fwd);
                        d[idx(u, a, ss) * dim + idx(v, b, tt)] =
                            cadd(d[idx(u, a, ss) * dim + idx(v, b, tt)], rev);
                    }
                }
            }
        }
    }
    d
}

fn build_w(full: &FullDecComplex, q: &[[f64; 4]], rw: f64) -> Vec<[f64; 2]> {
    let n = full.int_v.len();
    let dim = 4 * n;
    let mut d = vec![[0.0; 2]; dim * dim];
    for u in 0..n {
        let diag = 0.5 * rw * full.diag_sum[u] / full.star0[u];
        for i in 0..4 {
            d[(4 * u + i) * dim + 4 * u + i] = cadd(d[(4 * u + i) * dim + 4 * u + i], [diag, 0.0]);
        }
    }
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        if u >= n || v >= n {
            continue;
        }
        let amp = -0.5 * rw * full.star1[eid] / (full.star0[u] * full.star0[v]).sqrt();
        let uq = u_mat(q[eid]);
        let uqd = u_dag(q[eid]);
        for a in 0..2 {
            for b in 0..2 {
                for s in 0..2 {
                    let f = [amp * uq[a][b][0], amp * uq[a][b][1]];
                    let r = [amp * uqd[a][b][0], amp * uqd[a][b][1]];
                    d[idx(v, a, s) * dim + idx(u, b, s)] =
                        cadd(d[idx(v, a, s) * dim + idx(u, b, s)], f);
                    d[idx(u, a, s) * dim + idx(v, b, s)] =
                        cadd(d[idx(u, a, s) * dim + idx(v, b, s)], r);
                }
            }
        }
    }
    d
}

fn from_dense(dim: usize, d: &[[f64; 2]]) -> SuiteResult<CsrComplex> {
    CsrComplex::from_dense(dim, d).map_err(|e| SuiteError::Numeric(e.to_string()))
}
fn mul(a: &CsrComplex, b: &CsrComplex) -> SuiteResult<CsrComplex> {
    let n = a.nrows();
    let mut t = Vec::new();
    for i in 0..n {
        let mut row = vec![[0.0; 2]; n];
        for p in a.row_ptr[i] as usize..a.row_ptr[i + 1] as usize {
            let k = a.col_idx[p] as usize;
            for z in b.row_ptr[k] as usize..b.row_ptr[k + 1] as usize {
                let j = b.col_idx[z] as usize;
                row[j] = cadd(row[j], cmul(a.val[p], b.val[z]));
            }
        }
        for (j, v) in row.iter().enumerate() {
            if *v != [0.0, 0.0] {
                t.push((i, j, *v));
            }
        }
    }
    CsrComplex::from_triplets(n, &t).map_err(|e| SuiteError::Numeric(e.to_string()))
}
fn spmv(a: &CsrComplex, x: &[[f64; 2]]) -> SuiteResult<Vec<[f64; 2]>> {
    let mut y = vec![[0.0; 2]; x.len()];
    a.spmv_complex(x, &mut y)
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    Ok(y)
}

fn build_h(d0: &[[f64; 2]], w: &[[f64; 2]], n4: usize) -> Vec<[f64; 2]> {
    let n = 2 * n4;
    let mut h = vec![[0.0; 2]; n * n];
    for i in 0..n4 {
        for j in 0..n4 {
            h[i * n + j] = w[i * n4 + j];
            h[i * n + n4 + j] = cconj(d0[j * n4 + i]);
            h[(n4 + i) * n + j] = d0[i * n4 + j];
            h[(n4 + i) * n + n4 + j] = [-w[i * n4 + j][0], -w[i * n4 + j][1]];
        }
    }
    h
}

#[derive(Debug, Clone)]
pub struct Level {
    pub e: f64,
    pub abs_e: f64,
    pub chirality: f64,
    pub r_rms: f64,
    pub singlet: f64,
    pub residual: f64,
}
#[derive(Debug, Clone)]
pub struct JrRow {
    pub config: &'static str,
    pub r_w: f64,
    pub y: f64,
    pub sigma: [f64; 3],
    pub gap_ratio: f64,
    pub zero_mode_r_rms: f64,
    pub singlet_overlap: f64,
    pub chirality_sector: f64,
    pub levels: Vec<Level>,
}

fn row_from_levels(config: &'static str, r_w: f64, y: f64, levels: Vec<Level>) -> JrRow {
    let mut sig = [0.0; 3];
    for k in 0..3 {
        sig[k] = levels[k].abs_e;
    }
    JrRow {
        config,
        r_w,
        y,
        sigma: sig,
        gap_ratio: sig[0] / sig[1].max(1e-30),
        zero_mode_r_rms: levels[0].r_rms,
        singlet_overlap: levels[0].singlet,
        chirality_sector: levels[0].chirality,
        levels,
    }
}

fn solve_levels(
    backend: &crate::ComputeBackend,
    h: &CsrComplex,
    n4: usize,
    points: &[[f64; 3]],
) -> SuiteResult<Vec<Level>> {
    let n = 2 * n4;
    let h2 = mul(h, h)?;
    let (_, vecs, _, _) =
        lanczos_lowest_complex(&h2, 16, 4, 80, 1.0e-10, 200, backend.hermitian(), None)
            .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let mut cand = Vec::with_capacity(32);
    for i in 0..16 {
        let v = vecs[i * n..(i + 1) * n].to_vec();
        cand.push(spmv(h, &v)?);
        cand.push(v);
    }
    let mut basis: Vec<Vec<[f64; 2]>> = Vec::new();
    for v in cand {
        let mut x = v;
        for _pass in 0..2 {
            for q in &basis {
                let mut dot = [0.0_f64; 2];
                for k in 0..n {
                    dot = cadd(dot, cmul(cconj(q[k]), x[k]));
                }
                for k in 0..n {
                    x[k] = [
                        x[k][0] - dot[0] * q[k][0] + dot[1] * q[k][1],
                        x[k][1] - dot[0] * q[k][1] - dot[1] * q[k][0],
                    ];
                }
            }
        }
        let nrm2: f64 = x.iter().map(|z| cabs(*z)).sum();
        if nrm2.sqrt() > 1.0e-7 {
            let inv = 1.0 / nrm2.sqrt();
            for z in &mut x {
                z[0] *= inv;
                z[1] *= inv;
            }
            basis.push(x);
        }
    }
    let m = basis.len();
    let mut hq = Vec::with_capacity(m);
    for q in &basis {
        hq.push(spmv(h, q)?);
    }
    let mut proj = vec![[0.0_f64; 2]; m * m];
    for i in 0..m {
        for j in 0..m {
            let mut z = [0.0_f64; 2];
            for k in 0..n {
                z = cadd(z, cmul(cconj(basis[i][k]), hq[j][k]));
            }
            proj[i * m + j] = z;
        }
    }
    for i in 0..m {
        for j in 0..i {
            let avg = [
                (proj[i * m + j][0] + proj[j * m + i][0]) * 0.5,
                (proj[i * m + j][1] - proj[j * m + i][1]) * 0.5,
            ];
            proj[i * m + j] = avg;
            proj[j * m + i] = [avg[0], -avg[1]];
        }
    }
    let (ev, cv) = backend
        .hermitian()
        .solve_complex_hermitian(m, &proj)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let mut out = Vec::new();
    for k in 0..m {
        let mut psi = vec![[0.0_f64; 2]; n];
        for j in 0..m {
            let c = cv[k * m + j];
            for q in 0..n {
                psi[q] = cadd(psi[q], cmul(c, basis[j][q]));
            }
        }
        let hp = spmv(h, &psi)?;
        let mut res = 0.0;
        for q in 0..n {
            let r = [hp[q][0] - ev[k] * psi[q][0], hp[q][1] - ev[k] * psi[q][1]];
            res += cabs(r);
        }
        let mut vn = 0.0;
        let mut un = 0.0;
        let mut r2 = 0.0;
        let mut sing = 0.0;
        for site in 0..points.len() {
            let mut a = 0.0;
            let mut b = 0.0;
            for z in 0..4 {
                a += cabs(psi[site * 4 + z]);
                b += cabs(psi[n4 + site * 4 + z]);
            }
            vn += a;
            un += b;
            r2 += (a + b) * norm3(points[site]).powi(2);
            let dv = [
                psi[site * 4 + 1][0] - psi[site * 4 + 2][0],
                psi[site * 4 + 1][1] - psi[site * 4 + 2][1],
            ];
            let du = [
                psi[n4 + site * 4 + 1][0] - psi[n4 + site * 4 + 2][0],
                psi[n4 + site * 4 + 1][1] - psi[n4 + site * 4 + 2][1],
            ];
            sing += 0.5 * (cabs(dv) + cabs(du));
        }
        out.push(Level {
            e: ev[k],
            abs_e: ev[k].abs(),
            chirality: vn - un,
            r_rms: r2.sqrt(),
            singlet: sing,
            residual: res.sqrt(),
        });
    }
    out.retain(|level| level.residual < 1.0e-7);
    out.sort_by(|a, b| a.abs_e.total_cmp(&b.abs_e));
    out.truncate(10);
    Ok(out)
}

fn make_h(
    full: &FullDecComplex,
    phi: &[[f64; 3]],
    q: &[[f64; 4]],
    y: f64,
    rw: f64,
) -> SuiteResult<(CsrComplex, usize)> {
    let n = full.int_v.len();
    let n4 = 4 * n;
    let d0 = build_d0(full, phi, q, y);
    let w = build_w(full, q, rw);
    let hd = build_h(&d0, &w, n4);
    Ok((from_dense(2 * n4, &hd)?, n4))
}

/// Run Table-3 scan (rW=0.05,0.10).
pub fn jr_scan(backend: &crate::ComputeBackend) -> SuiteResult<Vec<JrRow>> {
    let relaxed = relaxed_d6_monopole(1.0);
    let n = relaxed.full.int_v.len();
    let triv_phi = vec![[0.0, 0.0, 1.0]; n];
    let triv_q = vec![[1.0, 0.0, 0.0, 0.0]; relaxed.q.len()];
    let mut rows = Vec::new();
    for rw in [0.05_f64, 0.10] {
        let (ht, _) = make_h(&relaxed.full, &triv_phi, &triv_q, Y_JR, rw)?;
        let triv = solve_levels(backend, &ht, 4 * n, &relaxed.full.points[..n])?;
        let triv_e0 = triv[0].abs_e;
        let mut triv_row = row_from_levels("trivial", rw, Y_JR, triv);
        triv_row.gap_ratio = triv_row.sigma[0] / triv_row.sigma[1].max(1.0e-30);
        rows.push(triv_row);
        for (name, phi, q, y) in [
            ("hedgehog+", &relaxed.phi, &relaxed.q, Y_JR),
            ("hedgehog-", &relaxed.phi, &relaxed.q, -Y_JR),
        ] {
            let (h, _) = make_h(&relaxed.full, phi, q, y, rw)?;
            let levels = solve_levels(backend, &h, 4 * n, &relaxed.full.points[..n])?;
            let mut row = row_from_levels(name, rw, y, levels);
            row.gap_ratio = row.sigma[0] / triv_e0.max(1.0e-30);
            rows.push(row);
        }
    }
    Ok(rows)
}

/// Ten lowest states for hedge+ at one rW.
pub fn hedge_spectrum(backend: &crate::ComputeBackend, rw: f64) -> SuiteResult<Vec<Level>> {
    let relaxed = relaxed_d6_monopole(1.0);
    let n = relaxed.full.int_v.len();
    let (h, _) = make_h(&relaxed.full, &relaxed.phi, &relaxed.q, Y_JR, rw)?;
    solve_levels(backend, &h, 4 * n, &relaxed.full.points[..n])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ComputeBackend;

    fn dense(c: &CsrComplex, n: usize) -> Vec<[f64; 2]> {
        let mut d = vec![[0.0; 2]; n * n];
        for i in 0..n {
            for p in c.row_ptr[i] as usize..c.row_ptr[i + 1] as usize {
                d[i * n + c.col_idx[p] as usize] = c.val[p];
            }
        }
        d
    }
    fn gq(u: usize) -> [f64; 4] {
        let a = 0.11 + 0.07 * u as f64;
        let v = [1.0 + 0.02 * (u % 5) as f64, 0.6, 0.3];
        let nn = norm3(v);
        [
            (0.5 * a).cos(),
            (0.5 * a).sin() * v[0] / nn,
            (0.5 * a).sin() * v[1] / nn,
            (0.5 * a).sin() * v[2] / nn,
        ]
    }

    fn gauge_diff(full: &FullDecComplex, phi: &[[f64; 3]], q: &[[f64; 4]], rw: f64) -> f64 {
        let n = full.int_v.len();
        let n4 = 4 * n;
        let h = make_h(full, phi, q, Y_JR, rw).unwrap().0;
        let h0 = dense(&h, 2 * n4);
        let g = (0..n).map(gq).collect::<Vec<_>>();
        let mut p2 = vec![[0.0; 3]; n];
        for u in 0..n {
            p2[u] = qrot(g[u], phi[u]);
        }
        let mut q2 = q.to_vec();
        for (eid, &(u, v)) in full.edges.iter().enumerate() {
            if u < n && v < n {
                q2[eid] = qmul(g[v], qmul(q[eid], qconj(g[u])));
            }
        }
        let h1 = make_h(full, &p2, &q2, Y_JR, rw).unwrap().0;
        let h1d = dense(&h1, 2 * n4);
        let mut max = 0.0_f64;
        for b1 in 0..2 {
            for b2 in 0..2 {
                for v in 0..n {
                    for u in 0..n {
                        let uv = u_mat(g[v]);
                        let uu = u_dag(g[u]);
                        for a in 0..2 {
                            for b in 0..2 {
                                for ss in 0..2 {
                                    for tt in 0..2 {
                                        let mut z = [0.0_f64; 2];
                                        for ap in 0..2 {
                                            for bp in 0..2 {
                                                let x =
                                                    h0[(b1 * n4 + 4 * v + 2 * ap + ss) * 2 * n4
                                                        + (b2 * n4 + 4 * u + 2 * bp + tt)];
                                                let y = cmul(uv[a][ap], x);
                                                z = cadd(z, cmul(y, uu[bp][b]));
                                            }
                                        }
                                        let got = h1d[(b1 * n4 + 4 * v + 2 * a + ss) * 2 * n4
                                            + (b2 * n4 + 4 * u + 2 * b + tt)];
                                        let d = [got[0] - z[0], got[1] - z[1]];
                                        max = max.max(cabs(d).sqrt());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        max
    }

    #[test]
    fn a5_8v_callias_locks() {
        let backend = ComputeBackend::select();
        let relaxed = relaxed_d6_monopole(1.0);
        let n = relaxed.full.int_v.len();
        let n4 = 4 * n;
        let h = make_h(&relaxed.full, &relaxed.phi, &relaxed.q, Y_JR, 0.1)
            .unwrap()
            .0;
        let hd = dense(&h, 2 * n4);
        let mut herm = 0.0_f64;
        for i in 0..2 * n4 {
            for j in 0..2 * n4 {
                let d = [
                    hd[i * 2 * n4 + j][0] - hd[j * 2 * n4 + i][0],
                    hd[i * 2 * n4 + j][1] + hd[j * 2 * n4 + i][1],
                ];
                herm = herm.max(cabs(d).sqrt());
            }
        }
        assert!(herm < 1e-14, "herm {herm}");
        let gauge = gauge_diff(&relaxed.full, &relaxed.phi, &relaxed.q, 0.1);
        assert!(gauge < 1e-13, "gauge {gauge}");
        let hp = jr_scan(&backend).unwrap();
        let triv05 = hp
            .iter()
            .find(|r| r.config == "trivial" && r.r_w == 0.05)
            .unwrap();
        let triv10 = hp
            .iter()
            .find(|r| r.config == "trivial" && r.r_w == 0.10)
            .unwrap();
        let he05 = hp
            .iter()
            .find(|r| r.config == "hedgehog+" && r.r_w == 0.05)
            .unwrap();
        let he10 = hp
            .iter()
            .find(|r| r.config == "hedgehog+" && r.r_w == 0.10)
            .unwrap();
        let hm05 = hp
            .iter()
            .find(|r| r.config == "hedgehog-" && r.r_w == 0.05)
            .unwrap();
        let hm10 = hp
            .iter()
            .find(|r| r.config == "hedgehog-" && r.r_w == 0.10)
            .unwrap();
        assert!(triv05.sigma[0] > 1.49 && triv10.sigma[0] > 1.49);
        for (r, tr) in [(&he05, triv05), (&he10, triv10)] {
            assert!(r.sigma[0] / tr.sigma[0] < 0.10);
            assert!(r.levels[0].e * r.levels[1].e < 0.0);
            assert!(r.sigma[0] < 0.75 * r.sigma[1]);
            assert!(r.zero_mode_r_rms < 1.0);
            assert!(r.singlet_overlap > 0.98);
            assert!(r.chirality_sector < -0.95);
        }
        assert!(hm05.chirality_sector > 0.95 && hm10.chirality_sector > 0.95);
        let ratio = he05.sigma[0] / he10.sigma[0];
        assert!(ratio > 0.48 && ratio < 0.53, "extrap {ratio}");
        for r in &hp {
            for l in &r.levels {
                assert!(l.residual < 1e-7, "res {}", l.residual);
            }
        }
        assert!((he05.sigma[0] - hm05.sigma[0]).abs() < 1e-8);
        assert!((he05.chirality_sector + hm05.chirality_sector).abs() < 1e-8);
        let hm = make_h(&relaxed.full, &relaxed.phi, &relaxed.q, -Y_JR, 0.1)
            .unwrap()
            .0;
        let hmd = dense(&hm, 2 * n4);
        let mut xdiff = 0.0_f64;
        for i in 0..2 * n4 {
            for j in 0..2 * n4 {
                let si = if i < n4 { i + n4 } else { i - n4 };
                let sj = if j < n4 { j + n4 } else { j - n4 };
                let d = [
                    hd[si * 2 * n4 + sj][0] + hmd[i * 2 * n4 + j][0],
                    hd[si * 2 * n4 + sj][1] + hmd[i * 2 * n4 + j][1],
                ];
                xdiff = xdiff.max(cabs(d).sqrt());
            }
        }
        eprintln!(
            "herm {herm:.2e} gauge {gauge:.2e} xplus {xdiff:.2e} ratio {ratio:.6} triv {:.6} {:.6}",
            triv05.sigma[0], triv10.sigma[0]
        );
        assert!(xdiff < 1e-14, "xplus {xdiff}");
    }
}
