//! Wave 4A-1 A-2：spin-2 / Maxwell 1-form。
use crate::suites::common::{SuiteError, SuiteResult};
use crate::ComputeBackend;
use sim_fields::sparse::CsrReal;
use sim_geom::lattice::{
    build_dec_complex, build_full_dec_complex, generate_cubic_points, generate_e8_h3_lattice,
    DecComplex,
};
use sim_geom::snapshot::DecMeshSnapshot;
use std::f64::consts::PI;

#[allow(clippy::approx_constant)]
pub const BASIS: [[[f64; 3]; 3]; 5] = [
    [
        [0.7071067811865476, 0.0, 0.0],
        [0.0, -0.7071067811865476, 0.0],
        [0.0, 0.0, 0.0],
    ],
    [
        [0.0, 0.7071067811865476, 0.0],
        [0.7071067811865476, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ],
    [
        [0.4082482904638631, 0.0, 0.0],
        [0.0, 0.4082482904638631, 0.0],
        [0.0, 0.0, -0.8164965809277261],
    ],
    [
        [0.0, 0.0, 0.7071067811865476],
        [0.0, 0.0, 0.0],
        [0.7071067811865476, 0.0, 0.0],
    ],
    [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.7071067811865476],
        [0.0, 0.7071067811865476, 0.0],
    ],
];
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let n = norm(a).max(1e-30);
    [a[0] / n, a[1] / n, a[2] / n]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn transverse(k: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let kk = unit(k);
    let a = if kk[0].abs() < 0.8 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let e1 = unit(cross(kk, a));
    let e2 = cross(kk, e1);
    (e1, e2)
}

// Lean4-Anchor: E8Simulator.QuantumGravity.spin2_helicity_45_and_90
pub fn pol_weights_rotated(khat: [f64; 3], kind: &str, theta: f64) -> [f64; 5] {
    let (e1, e2) = transverse(khat);
    let (s, c) = theta.sin_cos();
    let a = [
        c * e1[0] + s * e2[0],
        c * e1[1] + s * e2[1],
        c * e1[2] + s * e2[2],
    ];
    let b = [
        -s * e1[0] + c * e2[0],
        -s * e1[1] + c * e2[1],
        -s * e1[2] + c * e2[2],
    ];
    let k = unit(khat);
    let mut t = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            t[i][j] = match kind {
                "plus" => (a[i] * a[j] - b[i] * b[j]) / 2.0_f64.sqrt(),
                "cross" => (a[i] * b[j] + b[i] * a[j]) / 2.0_f64.sqrt(),
                "lvec1" => (a[i] * k[j] + k[i] * a[j]) / 2.0_f64.sqrt(),
                "lvec2" => (b[i] * k[j] + k[i] * b[j]) / 2.0_f64.sqrt(),
                "lscal" => (2.0 * k[i] * k[j] - a[i] * a[j] - b[i] * b[j]) / 6.0_f64.sqrt(),
                _ => 0.0,
            };
        }
    }
    let mut w = [0.0_f64; 5];
    for p in 0..5 {
        let mut z = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                z += BASIS[p][i][j] * t[i][j];
            }
        }
        w[p] = z;
    }
    w
}
pub fn pol_weights(kind: &str) -> [f64; 5] {
    pol_weights_rotated([0.0, 0.0, 1.0], kind, 0.0)
}

pub struct Spin2Operator {
    pub n: usize,
    pub dim: usize,
    pub k: CsrReal,
    pub edges: Vec<(usize, usize)>,
    pub b: Vec<[[f64; 3]; 5]>,
    pub inv_sqrt_vol: Vec<f64>,
    pub beta: f64,
}
impl Spin2Operator {
    pub fn from_dec(dec: &DecComplex, _r_int: f64, beta: f64) -> SuiteResult<Self> {
        Self::from_parts(
            &dec.pos,
            &dec.vol,
            &dec.diag_sum,
            &dec.edges,
            &dec.star1,
            beta,
        )
    }
    pub fn from_snapshot(s: &DecMeshSnapshot, beta: f64) -> SuiteResult<Self> {
        let edges = s
            .edge_u
            .iter()
            .zip(&s.edge_v)
            .map(|(&u, &v)| (u as usize, v as usize))
            .collect::<Vec<_>>();
        Self::from_parts(
            &s.coords_par,
            &s.star0,
            &s.diag_sum_weighted,
            &edges,
            &s.star1_weighted,
            beta,
        )
    }
    pub fn from_parts(
        pos: &[[f64; 3]],
        vol: &[f64],
        diag: &[f64],
        edges: &[(usize, usize)],
        star1: &[f64],
        beta: f64,
    ) -> SuiteResult<Self> {
        let n = pos.len();
        let zeros = vec![0.0; n];
        let k = CsrReal::from_dec_scalar(vol, diag, edges, star1, &zeros, None)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        let inv_sqrt_vol: Vec<f64> = vol.iter().map(|v| 1.0 / v.sqrt()).collect();
        let mut b = vec![[[0.0_f64; 3]; 5]; edges.len()];
        for (eid, &(u, v)) in edges.iter().enumerate() {
            let d = [
                pos[v][0] - pos[u][0],
                pos[v][1] - pos[u][1],
                pos[v][2] - pos[u][2],
            ];
            let ell = norm(d).max(1e-30);
            let eh = [d[0] / ell, d[1] / ell, d[2] / ell];
            let ce = 0.5 * star1[eid] * ell;
            for a in 0..5 {
                for i in 0..3 {
                    let mut z = 0.0;
                    for j in 0..3 {
                        z += BASIS[a][i][j] * eh[j];
                    }
                    b[eid][a][i] = ce * z;
                }
            }
        }
        let mut tk = Vec::new();
        for i in 0..n {
            for p in k.row_ptr[i] as usize..k.row_ptr[i + 1] as usize {
                let j = k.col_idx[p] as usize;
                for aa in 0..5 {
                    tk.push((5 * i + aa, 5 * j + aa, k.val[p]));
                }
            }
        }
        let k5 =
            CsrReal::from_triplets(5 * n, &tk).map_err(|e| SuiteError::Numeric(e.to_string()))?;
        Ok(Self {
            n,
            dim: 5 * n,
            k: k5,
            edges: edges.to_vec(),
            b,
            inv_sqrt_vol,
            beta,
        })
    }
    pub fn apply_div_real(&self, phi: &[f64]) -> Vec<[f64; 3]> {
        let mut d = vec![[0.0_f64; 3]; self.n];
        for (eid, &(u, v)) in self.edges.iter().enumerate() {
            let iu = self.inv_sqrt_vol[u];
            let iv = self.inv_sqrt_vol[v];
            let mut dh = [0.0_f64; 5];
            for a in 0..5 {
                dh[a] = phi[5 * v + a] * iv - phi[5 * u + a] * iu;
            }
            let mut s = [0.0_f64; 3];
            for a in 0..5 {
                for i in 0..3 {
                    s[i] += self.b[eid][a][i] * dh[a];
                }
            }
            for i in 0..3 {
                d[u][i] += s[i] * iu;
                d[v][i] += s[i] * iv;
            }
        }
        d
    }
    pub fn apply_div_t_real(&self, d: &[[f64; 3]]) -> Vec<f64> {
        let mut out = vec![0.0_f64; self.dim];
        for (eid, &(u, v)) in self.edges.iter().enumerate() {
            let iu = self.inv_sqrt_vol[u];
            let iv = self.inv_sqrt_vol[v];
            let mut g = [0.0_f64; 3];
            for i in 0..3 {
                g[i] = d[u][i] * iu + d[v][i] * iv;
            }
            for a in 0..5 {
                let mut t = 0.0_f64;
                for i in 0..3 {
                    t += self.b[eid][a][i] * g[i];
                }
                out[5 * v + a] += t * iv;
                out[5 * u + a] -= t * iu;
            }
        }
        out
    }
    pub fn rayleigh(&self, h: &[[f64; 2]]) -> SuiteResult<f64> {
        let mut y = vec![[0.0_f64; 2]; self.dim];
        let re: Vec<f64> = h.iter().map(|z| z[0]).collect();
        let im: Vec<f64> = h.iter().map(|z| z[1]).collect();
        let mut yr = vec![0.0_f64; self.dim];
        let mut yi = vec![0.0_f64; self.dim];
        self.k
            .spmv_on_complex_soa(&re, &im, &mut yr, &mut yi)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        for i in 0..self.dim {
            y[i] = [yr[i], yi[i]];
        }
        let dr = self.apply_div_real(&re);
        let di = self.apply_div_real(&im);
        let dtr = self.apply_div_t_real(&dr);
        let dti = self.apply_div_t_real(&di);
        for i in 0..self.dim {
            y[i][0] += self.beta * dtr[i];
            y[i][1] += self.beta * dti[i];
        }
        let mut num = 0.0;
        let mut den = 0.0;
        for i in 0..self.dim {
            num += h[i][0] * y[i][0] + h[i][1] * y[i][1];
            den += h[i][0] * h[i][0] + h[i][1] * h[i][1];
        }
        Ok(num / den.max(1e-30))
    }
}

fn pts_for(grid: &str, r: f64) -> Vec<[f64; 3]> {
    if grid == "D6" {
        generate_e8_h3_lattice(r + 3.0, 0.80, [0.0; 3])
            .into_iter()
            .map(|s| s.par)
            .collect()
    } else {
        generate_cubic_points(r + 3.0)
    }
}
fn wave_h(
    op: &Spin2Operator,
    pos: &[[f64; 3]],
    vol: &[f64],
    k: [f64; 3],
    w: &[f64; 5],
    sigma: f64,
) -> Vec<[f64; 2]> {
    let mut h = vec![[0.0_f64; 2]; op.dim];
    for u in 0..op.n {
        let r2 = pos[u][0] * pos[u][0] + pos[u][1] * pos[u][1] + pos[u][2] * pos[u][2];
        let amp = vol[u].sqrt() * (-r2 / (2.0 * sigma * sigma)).exp();
        let ph = k[0] * pos[u][0] + k[1] * pos[u][1] + k[2] * pos[u][2];
        for a in 0..5 {
            h[5 * u + a] = [w[a] * amp * ph.cos(), w[a] * amp * ph.sin()];
        }
    }
    h
}

#[derive(Debug, Clone)]
pub struct DispRow {
    pub grid: &'static str,
    pub k: f64,
    pub pol: &'static str,
    pub c_sq: f64,
    pub cth_sq: f64,
    pub eta: f64,
    pub rms: f64,
}
pub fn table1a(backend: &ComputeBackend) -> SuiteResult<Vec<DispRow>> {
    let _ = backend;
    let mut rows = Vec::new();
    let cth = [1.0, 1.0, 2.0, 2.0, 7.0 / 3.0];
    for grid in ["D6", "Z3"] {
        let pts = pts_for(grid, 9.0);
        let dec = build_dec_complex(pts, 9.0, "s2");
        let op = Spin2Operator::from_dec(&dec, 9.0, 2.0)?;
        let dir = [0.0, 0.0, 1.0];
        for (pi, (name, _)) in [
            ("plus", 0),
            ("cross", 1),
            ("lvec1", 2),
            ("lvec2", 3),
            ("lscal", 4),
        ]
        .iter()
        .enumerate()
        {
            let w = pol_weights_rotated(dir, name, 0.0);
            let mut vs = Vec::new();
            for &k0 in &[0.2_f64, 0.35, 0.5, 0.7, 0.9] {
                let h = wave_h(&op, &dec.pos, &dec.vol, [0.0, 0.0, k0], &w, 4.0);
                let r = op.rayleigh(&h)?;
                let h0 = wave_h(&op, &dec.pos, &dec.vol, [0.0; 3], &w, 4.0);
                let r0 = op.rayleigh(&h0)?;
                vs.push((k0 * k0, (r - r0) / (k0 * k0)));
            }
            let mut sx = 0.0;
            let mut sy = 0.0;
            let mut sxx = 0.0;
            let mut sxy = 0.0;
            for &(x, y) in &vs {
                sx += x;
                sy += y;
                sxx += x * x;
                sxy += x * y;
            }
            let n = vs.len() as f64;
            let den = n * sxx - sx * sx;
            let c2 = if den.abs() < 1e-30 {
                sy / n
            } else {
                (sy * sxx - sx * sxy) / den
            };
            let c2slope = if den.abs() < 1e-30 {
                0.0
            } else {
                (n * sxy - sx * sy) / den
            };
            let c_sq = c2.max(0.0);
            let eta = c2slope / c2.max(1e-30);
            let mut rms = 0.0;
            for &(x, y) in &vs {
                let fit = c2 + c2slope * x;
                rms += (y - fit).powi(2);
            }
            rms = (rms / n).sqrt();
            rows.push(DispRow {
                grid,
                k: 0.5,
                pol: name,
                c_sq,
                cth_sq: cth[pi],
                eta,
                rms,
            });
        }
    }
    Ok(rows)
}

pub fn theta_tt() -> SuiteResult<Vec<(f64, f64, f64)>> {
    let pts = pts_for("D6", 9.0);
    let dec = build_dec_complex(pts, 9.0, "theta");
    let op = Spin2Operator::from_dec(&dec, 9.0, 2.0)?;
    let k0 = 0.5;
    let mut out = Vec::new();
    for theta in [0.0_f64, PI / 8.0, PI / 4.0, 3.0 * PI / 8.0, PI / 2.0] {
        let wp = pol_weights_rotated([0.0, 0.0, 1.0], "plus", theta);
        let wx = pol_weights_rotated([0.0, 0.0, 1.0], "cross", theta);
        let hp = wave_h(&op, &dec.pos, &dec.vol, [0.0, 0.0, k0], &wp, 4.0);
        let hx = wave_h(&op, &dec.pos, &dec.vol, [0.0, 0.0, k0], &wx, 4.0);
        let hp0 = wave_h(&op, &dec.pos, &dec.vol, [0.0; 3], &wp, 4.0);
        let hx0 = wave_h(&op, &dec.pos, &dec.vol, [0.0; 3], &wx, 4.0);
        let cp = (op.rayleigh(&hp)? - op.rayleigh(&hp0)?) / (k0 * k0);
        let cx = (op.rayleigh(&hx)? - op.rayleigh(&hx0)?) / (k0 * k0);
        out.push((theta, cp, cx));
    }
    Ok(out)
}

pub struct Maxwell {
    pub n_e: usize,
    pub faces: Vec<(f64, Vec<(usize, f64)>)>,
    pub star1: Vec<f64>,
    pub d1d0: f64,
}
impl Maxwell {
    pub fn from_snapshot(s: &DecMeshSnapshot) -> Self {
        let mut faces = Vec::new();
        for f in 0..s.face_ptr.len().saturating_sub(1) {
            let lo = s.face_ptr[f] as usize;
            let hi = s.face_ptr[f + 1] as usize;
            if hi - lo < 3 {
                continue;
            }
            let mut deg = std::collections::HashMap::new();
            let mut coef = Vec::new();
            for &er in &s.face_edges[lo..hi] {
                let (eid, rev) = DecMeshSnapshot::decode_face_edge(er);
                let u = s.edge_u[eid] as usize;
                let v = s.edge_v[eid] as usize;
                *deg.entry(u).or_insert(0) += 1;
                *deg.entry(v).or_insert(0) += 1;
                coef.push((eid, if rev { -1.0 } else { 1.0 }));
            }
            if deg.values().any(|&x| x != 2) {
                continue;
            }
            faces.push((s.star2[f], coef));
        }
        let chi = |p: [f64; 3]| (0.73 * p[0] + 1.1 * p[1] - 0.5 * p[2]).sin();
        let mut a = vec![[0.0_f64; 2]; s.star1.len()];
        for e in 0..a.len() {
            let u = s.edge_u[e] as usize;
            let v = s.edge_v[e] as usize;
            a[e] = [chi(s.coords_par[v]) - chi(s.coords_par[u]), 0.0];
        }
        let m = Self {
            n_e: s.star1.len(),
            faces,
            star1: s.star1.clone(),
            d1d0: 0.0,
        };
        let d1d0 = m.d1_norm(&a);
        Self {
            n_e: m.n_e,
            faces: m.faces,
            star1: m.star1,
            d1d0,
        }
    }
    fn d1_norm(&self, a: &[[f64; 2]]) -> f64 {
        let mut m = 0.0;
        for (st, coef) in &self.faces {
            let mut cr = 0.0;
            let mut ci = 0.0;
            for &(eid, s) in coef {
                cr += s * a[eid][0];
                ci += s * a[eid][1];
            }
            m += st * (cr * cr + ci * ci);
        }
        m
    }
    pub fn rayleigh(&self, a: &[[f64; 2]], k2: f64) -> f64 {
        let num = self.d1_norm(a);
        let den = self
            .star1
            .iter()
            .zip(a)
            .map(|(w, z)| w * (z[0] * z[0] + z[1] * z[1]))
            .sum::<f64>();
        num / (k2.max(1e-30) * den.max(1e-30))
    }
}
fn fit_c(vs: &[(f64, f64)]) -> (f64, f64) {
    let mut sx = 0.0;
    let mut sy = 0.0;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    for &(x, y) in vs {
        sx += x;
        sy += y;
        sxx += x * x;
        sxy += x * y;
    }
    let n = vs.len() as f64;
    let den = n * sxx - sx * sx;
    let c0 = if den.abs() < 1e-30 {
        sy / n
    } else {
        (sy * sxx - sx * sxy) / den
    };
    let c2 = if den.abs() < 1e-30 {
        0.0
    } else {
        (n * sxy - sx * sy) / den
    };
    (c0, c2)
}
fn edge_wave(s: &DecMeshSnapshot, e1: [f64; 3], k: [f64; 3], sigma: f64) -> Vec<[f64; 2]> {
    let mut a = vec![[0.0; 2]; s.star1.len()];
    for e in 0..a.len() {
        let u = s.edge_u[e] as usize;
        let v = s.edge_v[e] as usize;
        let dx = [
            s.coords_par[v][0] - s.coords_par[u][0],
            s.coords_par[v][1] - s.coords_par[u][1],
            s.coords_par[v][2] - s.coords_par[u][2],
        ];
        let mid = [
            0.5 * (s.coords_par[v][0] + s.coords_par[u][0]),
            0.5 * (s.coords_par[v][1] + s.coords_par[u][1]),
            0.5 * (s.coords_par[v][2] + s.coords_par[u][2]),
        ];
        let rr = mid[0] * mid[0] + mid[1] * mid[1] + mid[2] * mid[2];
        let amp = dot(e1, dx) * (-rr / (2.0 * sigma * sigma)).exp();
        let ph = k[0] * mid[0] + k[1] * mid[1] + k[2] * mid[2];
        a[e] = [amp * ph.cos(), amp * ph.sin()];
    }
    a
}
#[derive(Debug, Clone)]
pub struct MatchRow {
    pub grid: &'static str,
    pub n_v: usize,
    pub n_e: usize,
    pub n_f: usize,
    pub d1d0: f64,
    pub cg_sq: f64,
    pub ce_sq: f64,
    pub abs_diff: f64,
    pub eta_g: f64,
    pub eta_e: f64,
}
pub fn table1b(_backend: &ComputeBackend) -> SuiteResult<Vec<MatchRow>> {
    let dirs = [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [1.0, -1.0, 0.0],
        [1.0, 0.0, -1.0],
        [1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0],
        [1.0, 1.0, 2.0],
    ];
    let ks = [0.25_f64, 0.40, 0.55, 0.70, 0.85];
    let mut rows = Vec::new();
    for grid in ["D6", "Z3"] {
        let pts = pts_for(grid, 6.0);
        let full = build_full_dec_complex(pts, 6.0);
        let zeros = vec![[0.0; 3]; full.points.len()];
        let ones = vec![1.0; full.points.len()];
        let snap = sim_geom::snapshot_from_full_dec(&full, &zeros, &ones)
            .map_err(|e| SuiteError::Geometry(format!("{e:?}")))?;
        let op = Spin2Operator::from_snapshot(&snap, 2.0)?;
        let mw = Maxwell::from_snapshot(&snap);
        let mut gv = Vec::new();
        let mut ev = Vec::new();
        for d in dirs {
            let dd = unit(d);
            let (e1, e2) = transverse(dd);
            let wp = pol_weights_rotated(dd, "plus", 0.0);
            let wx = pol_weights_rotated(dd, "cross", 0.0);
            for &k0 in &ks {
                let k = [k0 * dd[0], k0 * dd[1], k0 * dd[2]];
                let hp = wave_h(&op, &snap.coords_par, &snap.star0, k, &wp, 2.4);
                let hx = wave_h(&op, &snap.coords_par, &snap.star0, k, &wx, 2.4);
                let rp = op.rayleigh(&hp)?;
                let rx = op.rayleigh(&hx)?;
                let hp0 = wave_h(&op, &snap.coords_par, &snap.star0, [0.0; 3], &wp, 2.4);
                let hx0 = wave_h(&op, &snap.coords_par, &snap.star0, [0.0; 3], &wx, 2.4);
                let r0p = op.rayleigh(&hp0)?;
                let r0x = op.rayleigh(&hx0)?;
                let yg = 0.5 * ((rp - r0p) + (rx - r0x)) / (k0 * k0);
                let ap = edge_wave(&snap, e1, k, 2.4);
                let ax = edge_wave(&snap, e2, k, 2.4);
                let ap0 = edge_wave(&snap, e1, [0.0; 3], 2.4);
                let ax0 = edge_wave(&snap, e2, [0.0; 3], 2.4);
                let ep = mw.rayleigh(&ap, k0 * k0);
                let ex = mw.rayleigh(&ax, k0 * k0);
                let e0p = mw.rayleigh(&ap0, k0 * k0);
                let e0x = mw.rayleigh(&ax0, k0 * k0);
                let ye = 0.5 * ((ep - e0p) + (ex - e0x));
                gv.push((k0 * k0, yg));
                ev.push((k0 * k0, ye));
            }
        }
        let (g0, g2) = fit_c(&gv);
        let (e0, e2) = fit_c(&ev);
        rows.push(MatchRow {
            grid,
            n_v: snap.star0.len(),
            n_e: snap.star1.len(),
            n_f: full.face_int_edges.len(),
            d1d0: mw.d1d0,
            cg_sq: g0.max(0.0),
            ce_sq: e0.max(0.0),
            abs_diff: (g0 - e0).abs(),
            eta_g: g2 / g0.max(1e-30),
            eta_e: e2 / e0.max(1e-30),
        });
    }
    Ok(rows)
}

#[derive(Debug, Clone)]
pub struct IsoRow {
    pub grid: &'static str,
    pub mean_c: f64,
    pub std_c: f64,
    pub ptp_c: f64,
    pub mean_eta: f64,
    pub std_eta: f64,
    pub ptp_eta: f64,
    pub details: Vec<(f64, f64, f64)>,
}

fn norm_vec(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

pub fn table1c() -> SuiteResult<Vec<IsoRow>> {
    let dirs = [
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 1.0, 0.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [1.0, -1.0, 0.0],
        [1.0, 0.0, -1.0],
        [1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0],
        [1.0, 1.0, 2.0],
    ];
    let ks = [0.20_f64, 0.35, 0.50, 0.70, 0.90];
    let mut out = Vec::new();
    for grid in ["D6", "Z3"] {
        let pts = pts_for(grid, 9.0);
        let dec = build_dec_complex(pts, 9.0, "iso");
        let op = Spin2Operator::from_dec(&dec, 9.0, 2.0)?;
        let mut cs = Vec::new();
        let mut es = Vec::new();
        let mut details = Vec::new();
        for d in dirs {
            let dd = unit(d);
            let wp = pol_weights_rotated(dd, "plus", 0.0);
            let wx = pol_weights_rotated(dd, "cross", 0.0);
            let mut vv = Vec::new();
            for &k0 in &ks {
                let k = [k0 * dd[0], k0 * dd[1], k0 * dd[2]];
                let hp = wave_h(&op, &dec.pos, &dec.vol, k, &wp, 4.0);
                let hx = wave_h(&op, &dec.pos, &dec.vol, k, &wx, 4.0);
                let hp0 = wave_h(&op, &dec.pos, &dec.vol, [0.0; 3], &wp, 4.0);
                let hx0 = wave_h(&op, &dec.pos, &dec.vol, [0.0; 3], &wx, 4.0);
                let y = 0.5
                    * ((op.rayleigh(&hp)? - op.rayleigh(&hp0)?)
                        + (op.rayleigh(&hx)? - op.rayleigh(&hx0)?))
                    / (k0 * k0);
                vv.push((k0 * k0, y));
            }
            let (c0, c2) = (fit_c(&vv).0, fit_c(&vv).1);
            let c = c0.max(0.0);
            let eta = c2 / c0.max(1e-30);
            cs.push(c);
            es.push(eta);
            details.push((d[0], d[1], c));
        }
        let mean_c = cs.iter().sum::<f64>() / cs.len() as f64;
        let std_c = (cs.iter().map(|x| (x - mean_c).powi(2)).sum::<f64>() / cs.len() as f64).sqrt();
        let ptp_c = cs.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
            - cs.iter().cloned().fold(f64::INFINITY, f64::min);
        let mean_e = es.iter().sum::<f64>() / es.len() as f64;
        let std_e = (es.iter().map(|x| (x - mean_e).powi(2)).sum::<f64>() / es.len() as f64).sqrt();
        let ptp_e = es.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
            - es.iter().cloned().fold(f64::INFINITY, f64::min);
        out.push(IsoRow {
            grid,
            mean_c,
            std_c,
            ptp_c,
            mean_eta: mean_e,
            std_eta: std_e,
            ptp_eta: ptp_e,
            details,
        });
    }
    Ok(out)
}

impl Spin2Operator {
    pub fn apply_real(&self, h: &[f64]) -> Vec<f64> {
        let mut y = vec![0.0_f64; self.dim];
        let _ = self.k.spmv(h, &mut y);
        let d = self.apply_div_real(h);
        let t = self.apply_div_t_real(&d);
        for i in 0..self.dim {
            y[i] += self.beta * t[i];
        }
        y
    }
    pub fn apply_complex_split(&self, re: &[f64], im: &[f64]) -> (Vec<f64>, Vec<f64>) {
        (self.apply_real(re), self.apply_real(im))
    }
}

#[allow(clippy::too_many_arguments)]
fn wave_tt(
    op: &Spin2Operator,
    dec: &DecComplex,
    kind: &str,
    k0: f64,
    omega0: f64,
    r0: [f64; 3],
    sigma: f64,
    sin_phase: bool,
) -> (Vec<f64>, Vec<f64>) {
    let w = pol_weights_rotated([0.0, 0.0, 1.0], kind, 0.0);
    let mut h = vec![0.0; op.dim];
    let mut v = vec![0.0; op.dim];
    for u in 0..op.n {
        let dx = dec.pos[u][0] - r0[0];
        let dy = dec.pos[u][1] - r0[1];
        let dz = dec.pos[u][2] - r0[2];
        let env =
            (-(dx * dx + dy * dy + dz * dz) / (2.0 * sigma * sigma)).exp() * dec.vol[u].sqrt();
        let ph = k0 * dz;
        let c = ph.cos();
        let sn = ph.sin();
        for a in 0..5 {
            h[5 * u + a] = w[a] * env * c;
            v[5 * u + a] = if sin_phase {
                omega0 * w[a] * env * sn
            } else {
                0.0
            };
        }
    }
    (h, v)
}
fn div_ratio(op: &Spin2Operator, h: &[f64]) -> f64 {
    let d = op.apply_div_real(h);
    let dn = d
        .iter()
        .map(|x| x.iter().map(|y| y * y).sum::<f64>())
        .sum::<f64>()
        .sqrt();
    let hn = h.iter().map(|x| x * x).sum::<f64>().sqrt();
    let r = dn / hn.max(1e-30);
    r * r
}

#[derive(Debug, Clone)]
pub struct WaveRow {
    pub t: f64,
    pub energy: f64,
    pub rel_drift: f64,
    pub z_mean: f64,
    pub v_group: f64,
    pub div_ratio: f64,
}
pub struct WaveRun {
    pub h: Vec<f64>,
    pub v: Vec<f64>,
    pub pos: Vec<[f64; 3]>,
    pub vol: Vec<f64>,
    pub edges: Vec<(usize, usize)>,
    pub star1: Vec<f64>,
    pub h_plus: Vec<f64>,
    pub h_cross: Vec<f64>,
    pub gw_energy: Vec<f64>,
    pub div_norm: Vec<f64>,
    pub rows: Vec<WaveRow>,
    pub cfl: f64,
    pub lam_max: f64,
    pub reversal_err: f64,
    pub lscal_div: f64,
}

pub fn table1d() -> SuiteResult<WaveRun> {
    let pts = pts_for("D6", 9.0);
    let dec = build_dec_complex(pts, 9.0, "wave");
    let op = Spin2Operator::from_dec(&dec, 9.0, 2.0)?;
    // power iteration
    let mut x = vec![1.0_f64; op.dim];
    for (i, value) in x.iter_mut().enumerate() {
        *value = ((i * 13 + 7) % 97) as f64 / 97.0 - 0.5;
    }
    let mut lam = 0.0;
    for _ in 0..20 {
        let y = op.apply_real(&x);
        let n = norm_vec(&y);
        x = y.iter().map(|z| z / n).collect();
        lam = x.iter().zip(op.apply_real(&x)).map(|(a, b)| a * b).sum();
    }
    let lam_max = lam;
    let cfl = lam_max.sqrt() * 0.025;
    let (mut h, mut v) = wave_tt(&op, &dec, "plus", 0.65, 0.65, [0.0, 0.0, -2.5], 1.6, true);
    let h_init = h.clone();
    let dt = 0.025;
    let mut rows = Vec::new();
    let e0 = 0.5 * v.iter().map(|x| x * x).sum::<f64>()
        + 0.5
            * h.iter()
                .zip(op.apply_real(&h))
                .map(|(a, b)| a * b)
                .sum::<f64>();
    let z0 = {
        let mut num = 0.0;
        let mut den = 0.0;
        for u in 0..op.n {
            let w: f64 = (0..5).map(|a| h[5 * u + a] * h[5 * u + a]).sum();
            num += w * dec.pos[u][2];
            den += w;
        }
        num / den.max(1e-30)
    };
    for step in 1..=200 {
        let a = op.apply_real(&h).iter().map(|x| -x).collect::<Vec<_>>();
        for i in 0..op.dim {
            v[i] += 0.5 * dt * a[i];
            h[i] += dt * v[i];
        }
        let a2 = op.apply_real(&h).iter().map(|x| -x).collect::<Vec<_>>();
        for i in 0..op.dim {
            v[i] += 0.5 * dt * a2[i];
        }
        if step % 50 == 0 {
            let e = 0.5 * v.iter().map(|x| x * x).sum::<f64>()
                + 0.5
                    * h.iter()
                        .zip(op.apply_real(&h))
                        .map(|(a, b)| a * b)
                        .sum::<f64>();
            let z = {
                let mut num = 0.0;
                let mut den = 0.0;
                for u in 0..op.n {
                    let ww: f64 = (0..5).map(|a| h[5 * u + a] * h[5 * u + a]).sum();
                    num += ww * dec.pos[u][2];
                    den += ww;
                }
                num / den.max(1e-30)
            };
            let t = step as f64 * dt;
            rows.push(WaveRow {
                t,
                energy: e,
                rel_drift: (e - e0).abs() / e0.abs().max(1e-30),
                z_mean: z,
                v_group: (z - z0) / t,
                div_ratio: div_ratio(&op, &h),
            });
        }
    }
    let h_snap = h.clone();
    let v_snap = v.clone();
    let hh = op.apply_real(&h);
    let div = op.apply_div_real(&h);
    let mut h_plus = vec![0.0; op.n];
    let mut h_cross = vec![0.0; op.n];
    let mut gw_energy = vec![0.0; op.n];
    let mut div_norm = vec![0.0; op.n];
    for u in 0..op.n {
        h_plus[u] = h[5 * u];
        h_cross[u] = h[5 * u + 1];
        let mut en = 0.0;
        let mut dn = 0.0;
        for a in 0..5 {
            en += 0.5 * v[5 * u + a] * v[5 * u + a] + 0.5 * h[5 * u + a] * hh[5 * u + a];
        }
        for value in &div[u] {
            dn += value * value;
        }
        gw_energy[u] = en;
        div_norm[u] = dn.sqrt();
    }
    let pos_snap = dec.pos.clone();
    let vol_snap = dec.vol.clone();
    let edges_snap = dec.edges.clone();
    let star1_snap = dec.star1.clone();
    // reversal
    let h_end = h.clone();
    for z in &mut v {
        *z = -*z;
    }
    for _ in 0..200 {
        let a = op.apply_real(&h).iter().map(|x| -x).collect::<Vec<_>>();
        for i in 0..op.dim {
            v[i] += 0.5 * dt * a[i];
            h[i] += dt * v[i];
        }
        let a2 = op.apply_real(&h).iter().map(|x| -x).collect::<Vec<_>>();
        for i in 0..op.dim {
            v[i] += 0.5 * dt * a2[i];
        }
    }
    let rev = h
        .iter()
        .zip(&h_init)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    let _ = h_end;
    let (hl, _) = wave_tt(&op, &dec, "lscal", 0.65, 0.65, [0.0, 0.0, -2.5], 1.6, true);
    let ld = div_ratio(&op, &hl).sqrt();
    Ok(WaveRun {
        rows,
        cfl,
        lam_max,
        reversal_err: rev,
        h: h_snap,
        v: v_snap,
        pos: pos_snap,
        vol: vol_snap,
        edges: edges_snap,
        star1: star1_snap,
        h_plus,
        h_cross,
        gw_energy,
        div_norm,
        lscal_div: ld,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ComputeBackend;
    use std::f64::consts::PI;
    #[test]
    #[allow(clippy::needless_range_loop)]
    fn a2_basis_orthonormal_and_helicity45() {
        for a in 0..5 {
            let mut tr = 0.0;
            let mut nn = 0.0;
            for i in 0..3 {
                tr += BASIS[a][i][i];
                for j in 0..3 {
                    nn += BASIS[a][i][j] * BASIS[a][i][j];
                }
            }
            assert!(tr.abs() < 1e-12);
            assert!((nn - 1.0).abs() < 1e-12);
        }
        let p45 = pol_weights_rotated([0.0, 0.0, 1.0], "plus", PI / 4.0);
        let x = pol_weights_rotated([0.0, 0.0, 1.0], "cross", 0.0);
        for i in 0..5 {
            assert!((p45[i] - x[i]).abs() < 1e-12);
        }
        let p90 = pol_weights_rotated([0.0, 0.0, 1.0], "plus", PI / 2.0);
        let p0 = pol_weights_rotated([0.0, 0.0, 1.0], "plus", 0.0);
        for i in 0..5 {
            assert!((p90[i] + p0[i]).abs() < 1e-12);
        }
    }
    #[test]
    fn a2_five_polarization_dispersion() -> SuiteResult<()> {
        let rows = table1a(&ComputeBackend::select())?;
        for r in &rows {
            if r.pol == "plus" || r.pol == "cross" {
                assert!(
                    (r.c_sq - 1.0).abs() < 0.1,
                    "{} {} c2 {}",
                    r.grid,
                    r.pol,
                    r.c_sq
                );
            }
            if r.pol == "lvec1" || r.pol == "lvec2" {
                assert!(
                    r.c_sq > 1.8 && r.c_sq < 2.2,
                    "{} {} c2 {}",
                    r.grid,
                    r.pol,
                    r.c_sq
                );
            }
            if r.pol == "lscal" {
                assert!(r.c_sq > 2.1 && r.c_sq < 2.6, "{} c2 {}", r.grid, r.c_sq);
            }
        }
        Ok(())
    }
    #[test]
    fn a2_apple_to_apple_maxwell_spin2() -> SuiteResult<()> {
        let rows = table1b(&ComputeBackend::select())?;
        for r in &rows {
            assert!(r.d1d0 < 1e-24);
            assert!(r.cg_sq > 0.9 && r.cg_sq < 1.1, "cg {}", r.cg_sq);
            assert!(r.ce_sq > 0.9 && r.ce_sq < 1.1, "ce {}", r.ce_sq);
            assert!(r.abs_diff < 0.05, "diff {}", r.abs_diff);
        }
        Ok(())
    }

    #[test]
    fn a2_12dir_tt_isotropy_d6_beats_z3() -> SuiteResult<()> {
        let rows = table1c()?;
        let mut d6 = None;
        let mut z3 = None;
        for r in &rows {
            if r.grid == "D6" {
                d6 = Some(r);
            }
            if r.grid == "Z3" {
                z3 = Some(r);
            }
        }
        let d = d6.ok_or_else(|| SuiteError::InvalidInput("d6".to_string()))?;
        let z = z3.ok_or_else(|| SuiteError::InvalidInput("z3".to_string()))?;
        assert!((d.mean_c - 1.0).abs() < 0.05, "d6 mean {}", d.mean_c);
        assert!(d.std_c < 0.01, "d6 std {}", d.std_c);
        assert!(d.ptp_eta < z.ptp_eta, "d6 {} z3 {}", d.ptp_eta, z.ptp_eta);
        assert!(z.ptp_eta < 0.25, "z3 {}", z.ptp_eta);
        Ok(())
    }
    #[test]
    fn a2_verlet_gw_wavepacket_energy_tt_and_reversal() -> SuiteResult<()> {
        let run = table1d()?;
        assert!(run.cfl < 1.0, "cfl {}", run.cfl);
        assert!(run.rows.iter().all(|r| r.rel_drift < 1e-2));
        let first = run
            .rows
            .first()
            .ok_or_else(|| SuiteError::InvalidInput("rows".to_string()))?;
        assert!(
            first.v_group > 0.85 && first.v_group < 1.10,
            "vg {}",
            first.v_group
        );
        assert!(
            run.rows.iter().all(|r| r.div_ratio < 0.15),
            "rho {}",
            run.rows[0].div_ratio
        );
        assert!(run.lscal_div > 0.45, "lscal {}", run.lscal_div);
        assert!(run.reversal_err < 1e-12, "rev {}", run.reversal_err);
        Ok(())
    }
}
