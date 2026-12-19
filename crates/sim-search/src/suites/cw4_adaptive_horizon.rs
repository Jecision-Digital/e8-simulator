//! Wave4C B-4：自適應視界與糾纏熵（Table 3A 4 相子／Table 3B MOTS 面積律）。
use crate::suites::common::{d6_geometry, SuiteError, SuiteResult};
use crate::ComputeBackend;
use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::traits::GeometryEngine;
use sim_geom::D6LatticeEngine;
use std::f64::consts::PI;

/// 缺陷核心質量下限（正規化常數，非擬合係數）。
const M0: f64 = 0.25;
/// Table 3A 正式組態：座標視界半徑。
pub const R_COORD: f64 = 4.5;
/// Table 3A 正式組態：視界半徑。
pub const R_H: f64 = 1.8;
/// Table 3B 正式組態：熵積分視窗相對喉部的倍率。
const R_MULT: f64 = 2.5;
const W0: f64 = 0.8;
/// Table 3A 正式尺度序列。
pub const SCALES: [f64; 5] = [1.0, 1.15, 1.3, 1.45, 1.618_033_988_749_895];
/// Table 3B 正式質量序列。
pub const MASSES: [f64; 5] = [0.9, 1.05, 1.2, 1.35, 1.5];

fn dense_from_parts(diag: &[f64], edges: &[(usize, usize)], off: &[f64]) -> Vec<f64> {
    let n = diag.len();
    let mut k = vec![0.0; n * n];
    for i in 0..n {
        k[i * n + i] = diag[i];
    }
    for (eid, &(u, v)) in edges.iter().enumerate() {
        k[u * n + v] = off[eid];
        k[v * n + u] = off[eid];
    }
    k
}

fn entropy(
    k: &[f64],
    n: usize,
    reg: &[usize],
    backend: &ComputeBackend,
) -> SuiteResult<(f64, f64)> {
    let (ev, q) = backend
        .symmetric()
        .solve_real_symmetric(n, k)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    if ev.first().copied().unwrap_or(0.0) <= 1e-12 {
        return Err(SuiteError::Numeric("kernel not SPD".to_string()));
    }
    let m = reg.len();
    let mut x = vec![0.0; m * m];
    let mut pp = vec![0.0; m * m];
    for (a, &ia) in reg.iter().enumerate() {
        for (b, &ib) in reg.iter().enumerate() {
            let mut xs = 0.0;
            let mut ps = 0.0;
            for kk in 0..n {
                let v = q[kk * n + ia] * q[kk * n + ib];
                xs += 0.5 * v / ev[kk].max(1e-30).sqrt();
                ps += 0.5 * v * ev[kk].max(1e-30).sqrt();
            }
            x[a * m + b] = xs;
            pp[a * m + b] = ps;
        }
    }
    let (xe, xq) = backend
        .symmetric()
        .solve_real_symmetric(m, &x)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let mut xs = vec![0.0; m * m];
    for kk in 0..m {
        for i in 0..m {
            for j in 0..m {
                xs[i * m + j] += xq[kk * m + i] * xe[kk].max(0.0).sqrt() * xq[kk * m + j];
            }
        }
    }
    let mut mid = vec![0.0; m * m];
    for i in 0..m {
        for j in 0..m {
            let mut z = 0.0;
            for l in 0..m {
                z += xs[i * m + l] * pp[l * m + j];
            }
            mid[i * m + j] = z;
        }
    }
    let mut mm = vec![0.0; m * m];
    for i in 0..m {
        for j in 0..m {
            let mut z = 0.0;
            for l in 0..m {
                z += mid[i * m + l] * xs[l * m + j];
            }
            mm[i * m + j] = z;
        }
    }
    let (nu, _) = backend
        .symmetric()
        .solve_real_symmetric(m, &mm)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let mut s = 0.0;
    let mut minn = f64::INFINITY;
    for &lam in &nu {
        let v = lam.max(0.0).sqrt();
        minn = minn.min(v);
        if v > 0.5 {
            s += (v + 0.5) * (v + 0.5).ln() - (v - 0.5) * (v - 0.5).ln();
        }
    }
    Ok((s, minn))
}

fn region(geo: &[[f64; 3]], r: f64) -> Vec<usize> {
    (0..geo.len())
        .filter(|&i| {
            let p = geo[i];
            p[0] * p[0] + p[1] * p[1] + p[2] * p[2] <= r * r
        })
        .collect()
}
fn area_vor(geo: &[[f64; 3]], edges: &[(usize, usize)], star1: &[f64], r: f64) -> f64 {
    let mut a = 0.0;
    for (eid, &(u, v)) in edges.iter().enumerate() {
        let iu = geo[u][0] * geo[u][0] + geo[u][1] * geo[u][1] + geo[u][2] * geo[u][2] <= r * r;
        let iv = geo[v][0] * geo[v][0] + geo[v][1] * geo[v][1] + geo[v][2] * geo[v][2] <= r * r;
        if iu != iv {
            let d = [
                geo[v][0] - geo[u][0],
                geo[v][1] - geo[u][1],
                geo[v][2] - geo[u][2],
            ];
            a += star1[eid] * (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        }
    }
    a
}

#[derive(Debug, Clone)]
pub struct Row3A {
    pub s: f64,
    pub psi: f64,
    pub mean_v: f64,
    pub rho: f64,
    pub n_a: f64,
    pub a_eucl: f64,
    pub a_vor: f64,
    pub s_fix: f64,
    pub s_adapt: f64,
    pub s_per_avor: f64,
    pub s_per_aeucl: f64,
    pub min_nu: f64,
    pub gn: f64,
    pub r2: f64,
    pub pisot: f64,
    pub fixed_ratio: f64,
}

pub struct Table3AResult {
    pub rows: Vec<Row3A>,
    pub slope_eucl: f64,
    pub r2_eucl: f64,
    pub gn_eucl: f64,
    pub slope_vor: f64,
    pub r2_vor: f64,
    pub gn_vor: f64,
    pub pisot: f64,
    pub fixed_ratio: f64,
}
fn regress(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let sxx = xs.iter().map(|x| (x - mx) * (x - mx)).sum::<f64>();
    let sxy = xs
        .iter()
        .zip(ys)
        .map(|(x, y)| (x - mx) * (y - my))
        .sum::<f64>();
    let slope = sxy / sxx.max(1e-30);
    let inter = my - slope * mx;
    let ssr = ys
        .iter()
        .zip(xs)
        .map(|(y, x)| (y - (inter + slope * x)).powi(2))
        .sum::<f64>();
    let sst = ys.iter().map(|y| (y - my).powi(2)).sum::<f64>();
    (slope, 1.0 - ssr / sst.max(1e-30))
}

/// 面積律比例回歸 S = k·A（必過原點：零面積零熵），回傳（斜率, 未中心化 R²）。
fn regress_prop(xs: &[f64], ys: &[f64]) -> (f64, f64) {
    let sxy = xs.iter().zip(ys).map(|(x, y)| x * y).sum::<f64>();
    let sxx = xs.iter().map(|x| x * x).sum::<f64>();
    let slope = sxy / sxx.max(1e-30);
    let ssr = ys
        .iter()
        .zip(xs)
        .map(|(y, x)| (y - slope * x).powi(2))
        .sum::<f64>();
    let sst = ys.iter().map(|y| y * y).sum::<f64>();
    (slope, 1.0 - ssr / sst.max(1e-30))
}
/// 4 個離散相子（反變內空間位移）。
pub const PHASONS: [[f64; 3]; 4] = [
    [0.17, -0.23, 0.31],
    [-0.11, 0.27, -0.19],
    [0.23, 0.13, 0.07],
    [-0.29, -0.07, 0.21],
];

/// Table 3A（正式組態）。
pub fn table3a(backend: &ComputeBackend) -> SuiteResult<Table3AResult> {
    table3a_with_params(backend, R_COORD, R_H, &SCALES, &PHASONS)
}

/// Table 3A：參數化組態（單元測試走 light 參數，不重跑完整表）。
pub fn table3a_with_params(
    backend: &ComputeBackend,
    r_coord: f64,
    r_h: f64,
    scales: &[f64],
    phasons: &[[f64; 3]],
) -> SuiteResult<Table3AResult> {
    if scales.is_empty() || phasons.is_empty() {
        return Err(SuiteError::Numeric("3A 組態為空".to_string()));
    }
    let nph = phasons.len() as f64;
    let mut acc = vec![
        Row3A {
            s: 0.0,
            psi: 1.0,
            mean_v: 0.0,
            rho: 0.0,
            n_a: 0.0,
            a_eucl: 0.0,
            a_vor: 0.0,
            s_fix: 0.0,
            s_adapt: 0.0,
            s_per_avor: 0.0,
            s_per_aeucl: 0.0,
            min_nu: f64::INFINITY,
            gn: 0.0,
            r2: 0.0,
            pisot: 0.0,
            fixed_ratio: 0.0,
        };
        scales.len()
    ];
    for (si, &s) in scales.iter().enumerate() {
        acc[si].s = s;
    }
    for &c in phasons {
        let fixed = d6_geometry(r_coord + 3.0, c);
        let n0 = fixed.pos.len();
        let mut mat0 = vec![0.0; n0 * n0];
        for u in 0..n0 {
            mat0[u * n0 + u] = fixed.diag_sum[u] / fixed.vol[u];
        }
        for (eid, &(u, v)) in fixed.edges.iter().enumerate() {
            let off = -fixed.star1[eid] / (fixed.vol[u] * fixed.vol[v]).sqrt();
            mat0[u * n0 + v] = off;
            mat0[v * n0 + u] = off;
        }
        let reg_fix = region(&fixed.pos, r_h);
        for (si, &s) in scales.iter().enumerate() {
            let mut k = mat0.clone();
            for i in 0..n0 {
                for j in 0..n0 {
                    k[i * n0 + j] /= s * s;
                }
                k[i * n0 + i] += M0 * M0;
            }
            let sf = entropy(&k, n0, &reg_fix, backend)?.0;
            let knobs = GeomKnobVector {
                w0: W0,
                sigma_w: 0.0,
                kappa_perp: 0.0,
                window_kind: WindowKind::HardStep,
                a_tau: 1.2591,
                r_par_cut: r_coord * s + 3.0,
            };
            let ctx = EvalContext::diagonal([s, s, s], c);
            let snap = D6LatticeEngine::new()
                .build_geometry(&knobs, &ctx)
                .map_err(|e| SuiteError::Geometry(format!("{e:?}")))?;
            let na = snap.star0.len();
            let mut da = vec![0.0; na];
            for u in 0..na {
                da[u] = snap.diag_sum[u] / snap.star0[u];
            }
            let edges = snap
                .edge_u
                .iter()
                .zip(&snap.edge_v)
                .map(|(&u, &v)| (u as usize, v as usize))
                .collect::<Vec<_>>();
            let offa: Vec<f64> = edges
                .iter()
                .enumerate()
                .map(|(eid, &(u, v))| -snap.star1[eid] / (snap.star0[u] * snap.star0[v]).sqrt())
                .collect();
            let mut ka = dense_from_parts(&da, &edges, &offa);
            for i in 0..na {
                ka[i * na + i] += M0 * M0;
            }
            let reg = region(&snap.coords_par, r_h * s);
            let (sa, mn) = entropy(&ka, na, &reg, backend)?;
            let avor = area_vor(&snap.coords_par, &edges, &snap.star1, r_h * s);
            let aeu = 4.0 * PI * (r_h * s) * (r_h * s);
            let vtot = snap.star0.iter().sum::<f64>();
            let x = &mut acc[si];
            x.mean_v += na as f64;
            x.rho += 1.0 / (vtot / na as f64).max(1e-30);
            // nA 欄是子區域頂點數（meanV 才是整格點數）。
            x.n_a += reg.len() as f64;
            x.a_eucl += aeu;
            x.a_vor += avor;
            x.s_fix += sf;
            x.s_adapt += sa;
            x.min_nu = x.min_nu.min(mn);
        }
    }
    let mut rows = acc;
    for r in &mut rows {
        r.mean_v /= nph;
        r.rho /= nph;
        r.n_a /= nph;
        r.a_eucl /= nph;
        r.a_vor /= nph;
        r.s_fix /= nph;
        r.s_adapt /= nph;
        r.s_per_avor = r.s_adapt / r.a_vor.max(1e-30);
        r.s_per_aeucl = r.s_adapt / r.a_eucl.max(1e-30);
        r.fixed_ratio = r.s_fix / r.s_adapt.max(1e-30);
    }
    let ae: Vec<f64> = rows.iter().map(|r| r.a_eucl).collect();
    let av: Vec<f64> = rows.iter().map(|r| r.a_vor).collect();
    let ys: Vec<f64> = rows.iter().map(|r| r.s_adapt).collect();
    let (slope_eucl, r2_eucl) = regress(&ae, &ys);
    let (slope_vor, r2_vor) = regress(&av, &ys);
    let pisot = rows[rows.len() - 1].s_adapt / rows[0].s_adapt;
    let fr = rows[rows.len() - 1].s_fix / rows[0].s_fix;
    for r in &mut rows {
        r.gn = 1.0 / (4.0 * slope_eucl.abs().max(1e-30));
        r.r2 = r2_eucl;
        r.pisot = pisot;
        r.fixed_ratio = fr;
        r.psi = r.s.sqrt();
    }
    Ok(Table3AResult {
        rows,
        slope_eucl,
        r2_eucl,
        gn_eucl: 1.0 / (4.0 * slope_eucl.abs().max(1e-30)),
        slope_vor,
        r2_vor,
        gn_vor: 1.0 / (4.0 * slope_vor.abs().max(1e-30)),
        pisot,
        fixed_ratio: fr,
    })
}

/// Table 3B 一列（同一 M 的相子平均）。
#[derive(Debug, Clone)]
pub struct Row3B {
    pub m: f64,
    /// 座標喉部半徑 r_h（≈0.401M）。
    pub r_h: f64,
    /// 物理喉部半徑 r_h·ψ_H²（≈1.931M）。
    pub r_h_phys: f64,
    pub psi_h: f64,
    /// 熵積分區內的頂點數（`reg.len()`）。
    pub n_a: f64,
    /// 幾何總頂點數（`snap.star0.len()`）。
    pub mean_v: f64,
    pub a_h: f64,
    pub a_vor: f64,
    pub s: f64,
    pub s_per_avor: f64,
    pub s_per_ah: f64,
    pub min_nu: f64,
}

/// Table 3B 結果：逐列數據＋兩組面積律回歸（S vs A_H、S vs A_vor）。
pub struct Table3BResult {
    pub rows: Vec<Row3B>,
    pub slope_ah: f64,
    pub r2_ah: f64,
    pub gn_ah: f64,
    pub slope_vor: f64,
    pub r2_vor: f64,
    pub gn_vor: f64,
    /// 診斷值：含截距 OLS 對 A_H 的 R²（面積律檢定以 `r2_ah` 為準）。
    pub r2_ah_ols: f64,
    /// 診斷值：含截距 OLS 對 A_vor 的 R²。
    pub r2_vor_ols: f64,
}

/// 喉部徑向函數（缺陷塗抹寬度 0.12M）。
fn psi_of(r: f64, m: f64) -> f64 {
    1.0 + m / (2.0 * (r * r + (0.12 * m).powi(2)).sqrt())
}

/// MOTS：掃描 r·ψ(r)² 最小值，回傳（座標喉部半徑, ψ_H）。
fn mots_radius(m: f64) -> (f64, f64) {
    let mut best = f64::INFINITY;
    let mut rh = 0.0;
    for i in 0..=2000 {
        let r = 0.2 * m + (1.2 * m - 0.2 * m) * i as f64 / 2000.0;
        let rr = r * psi_of(r, m).powi(2);
        if rr < best {
            best = rr;
            rh = r;
        }
    }
    (rh, psi_of(rh, m))
}

/// Table 3B（正式組態）。
pub fn table3b(backend: &ComputeBackend) -> SuiteResult<Table3BResult> {
    table3b_with_params(backend, &MASSES, R_MULT, &PHASONS)
}

/// Table 3B：逐 M 對相子取平均後再做面積律回歸。
pub fn table3b_with_params(
    backend: &ComputeBackend,
    masses: &[f64],
    r_mult: f64,
    phasons: &[[f64; 3]],
) -> SuiteResult<Table3BResult> {
    if masses.is_empty() || phasons.is_empty() {
        return Err(SuiteError::Numeric("3B 組態為空".to_string()));
    }
    let nph = phasons.len() as f64;
    let phi3 = 1.618_033_988_749_895_f64.powi(3);
    let mut rows = Vec::with_capacity(masses.len());
    for &m in masses {
        let (rh, psih) = mots_radius(m);
        let rh_phys = rh * psih * psih;
        let sh = psih * psih;
        let s_eff = sh / phi3;
        let r_int = r_mult * rh_phys;
        let knobs = GeomKnobVector {
            w0: W0,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: WindowKind::HardStep,
            a_tau: 1.2591,
            r_par_cut: r_int + 3.0,
        };
        let mut mean_v = 0.0;
        let mut n_a = 0.0;
        let mut a_vor = 0.0;
        let mut s = 0.0;
        let mut min_nu = f64::INFINITY;
        for &c in phasons {
            let ctx = EvalContext::diagonal([s_eff, s_eff, s_eff], c);
            let snap = D6LatticeEngine::new()
                .build_geometry(&knobs, &ctx)
                .map_err(|e| SuiteError::Geometry(format!("{e:?}")))?;
            let na = snap.star0.len();
            let mut hat = vec![0.0; na];
            for u in 0..na {
                let rr = (snap.coords_par[u][0].powi(2)
                    + snap.coords_par[u][1].powi(2)
                    + snap.coords_par[u][2].powi(2))
                .sqrt()
                    / sh;
                hat[u] = psi_of(rr, m) / psih;
            }
            let edges = snap
                .edge_u
                .iter()
                .zip(&snap.edge_v)
                .map(|(&u, &v)| (u as usize, v as usize))
                .collect::<Vec<_>>();
            let mut v = vec![0.0; na];
            let mut d = vec![0.0; na];
            for u in 0..na {
                v[u] = hat[u].powi(6) * snap.star0[u];
            }
            let mut w = vec![0.0; edges.len()];
            for (eid, &(u, vv)) in edges.iter().enumerate() {
                w[eid] = hat[u] * hat[vv] * snap.star1[eid];
                d[u] += w[eid];
                d[vv] += w[eid];
            }
            let mut inner = vec![0.0; na];
            for (eid, &(u, vv)) in edges.iter().enumerate() {
                inner[u] += snap.star1[eid];
                inner[vv] += snap.star1[eid];
            }
            for u in 0..na {
                let dext = (snap.diag_sum[u] - inner[u]).max(0.0);
                d[u] += hat[u] * dext;
            }
            let da: Vec<f64> = (0..na).map(|u| d[u] / v[u]).collect();
            let off: Vec<f64> = edges
                .iter()
                .enumerate()
                .map(|(eid, &(u, vv))| -w[eid] / (v[u] * v[vv]).sqrt())
                .collect();
            let mut k = dense_from_parts(&da, &edges, &off);
            for i in 0..na {
                k[i * na + i] += M0 * M0;
            }
            let reg = region(&snap.coords_par, rh_phys);
            let (sv, mn) = entropy(&k, na, &reg, backend)?;
            let mut av = 0.0;
            for (eid, &(u, vv)) in edges.iter().enumerate() {
                let iu = snap.coords_par[u][0].powi(2)
                    + snap.coords_par[u][1].powi(2)
                    + snap.coords_par[u][2].powi(2)
                    <= rh_phys * rh_phys;
                let iv = snap.coords_par[vv][0].powi(2)
                    + snap.coords_par[vv][1].powi(2)
                    + snap.coords_par[vv][2].powi(2)
                    <= rh_phys * rh_phys;
                if iu != iv {
                    let dd = [
                        snap.coords_par[vv][0] - snap.coords_par[u][0],
                        snap.coords_par[vv][1] - snap.coords_par[u][1],
                        snap.coords_par[vv][2] - snap.coords_par[u][2],
                    ];
                    av += hat[u]
                        * hat[u]
                        * hat[vv]
                        * hat[vv]
                        * snap.star1[eid]
                        * (dd[0] * dd[0] + dd[1] * dd[1] + dd[2] * dd[2]).sqrt();
                }
            }
            mean_v += na as f64;
            n_a += reg.len() as f64;
            a_vor += av;
            s += sv;
            min_nu = min_nu.min(mn);
        }
        let a_h = 4.0 * PI * rh_phys * rh_phys;
        let s_mean = s / nph;
        let avor_mean = a_vor / nph;
        rows.push(Row3B {
            m,
            r_h: rh,
            r_h_phys: rh_phys,
            psi_h: psih,
            n_a: n_a / nph,
            mean_v: mean_v / nph,
            a_h,
            a_vor: avor_mean,
            s: s_mean,
            s_per_avor: s_mean / avor_mean.max(1e-30),
            s_per_ah: s_mean / a_h.max(1e-30),
            min_nu,
        });
    }
    let ah: Vec<f64> = rows.iter().map(|r| r.a_h).collect();
    let av: Vec<f64> = rows.iter().map(|r| r.a_vor).collect();
    let ys: Vec<f64> = rows.iter().map(|r| r.s).collect();
    // 面積律是比例律 S = k·A（零面積零熵），故採過原點回歸；含截距 OLS 僅作診斷。
    let (slope_ah, r2_ah) = regress_prop(&ah, &ys);
    let (slope_vor, r2_vor) = regress_prop(&av, &ys);
    Ok(Table3BResult {
        rows,
        slope_ah,
        r2_ah,
        gn_ah: 1.0 / (4.0 * slope_ah.abs().max(1e-30)),
        slope_vor,
        r2_vor,
        gn_vor: 1.0 / (4.0 * slope_vor.abs().max(1e-30)),
        r2_ah_ols: regress(&ah, &ys).1,
        r2_vor_ols: regress(&av, &ys).1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // light 組態：保留正式表的拓撲（3 尺度 × 3 相子），Pure Rust 亦 <5 s。
    const LIGHT_R_COORD: f64 = 3.8;
    const LIGHT_R_H: f64 = 1.52;
    const LIGHT_SCALES: [f64; 3] = [1.0, 1.2, 1.4];
    const LIGHT_PHASONS: usize = 3;
    const LIGHT_MASSES: [f64; 3] = [0.75, 0.95, 1.15];
    const LIGHT_R_MULT: f64 = 2.2;

    fn light_3a(b: &ComputeBackend) -> SuiteResult<Table3AResult> {
        table3a_with_params(
            b,
            LIGHT_R_COORD,
            LIGHT_R_H,
            &LIGHT_SCALES,
            &PHASONS[..LIGHT_PHASONS],
        )
    }

    #[test]
    fn b4_small_entropy() -> SuiteResult<()> {
        let b = ComputeBackend::select();
        let k = vec![1.0, 0.0, 0.0, 1.0];
        let reg = [0usize, 1];
        let (s, m) = entropy(&k, 2, &reg, &b)?;
        assert!(s.abs() < 1e-12, "s {s}");
        assert!((m - 0.5).abs() < 1e-12);
        Ok(())
    }

    /// 3A：固定座標熵與自適應熵的次序、面積律與 Pisot 修正。
    #[test]
    fn b4_fixed_vs_adaptive() -> SuiteResult<()> {
        let r = light_3a(&ComputeBackend::select())?;
        assert_eq!(r.rows.len(), LIGHT_SCALES.len());
        for row in &r.rows {
            assert!(
                row.min_nu >= 0.5 - 1e-10,
                "s {} min_nu {}",
                row.s,
                row.min_nu
            );
            if row.s > 1.01 {
                assert!(
                    row.s_adapt > row.s_fix,
                    "s {} adapt {} fix {}",
                    row.s,
                    row.s_adapt,
                    row.s_fix
                );
            }
        }
        assert!(r.fixed_ratio <= 1.02, "fixed_ratio {}", r.fixed_ratio);
        assert!(r.r2_eucl > 0.98, "r2_eucl {}", r.r2_eucl);
        for row in &r.rows {
            assert!(
                (0.012..=0.025).contains(&row.s_per_avor),
                "s {} S/Avor {}",
                row.s,
                row.s_per_avor
            );
        }
        Ok(())
    }

    /// 3A：Pisot 比值（末尺度／首尺度）>1 且與尺度比相符。
    #[test]
    fn b4_pisot() -> SuiteResult<()> {
        let r = light_3a(&ComputeBackend::select())?;
        let expect = LIGHT_SCALES[LIGHT_SCALES.len() - 1] / LIGHT_SCALES[0];
        assert!(r.pisot > 1.0 && r.pisot < 3.2, "pisot {}", r.pisot);
        assert!(
            (r.pisot - expect).abs() < expect,
            "pisot {} vs {}",
            r.pisot,
            expect
        );
        Ok(())
    }

    /// 3B：相子平均後的 MOTS 面積律。
    #[test]
    fn b4_mots() -> SuiteResult<()> {
        let b = ComputeBackend::select();
        let t = table3b_with_params(&b, &LIGHT_MASSES, LIGHT_R_MULT, &PHASONS[..LIGHT_PHASONS])?;
        assert_eq!(t.rows.len(), LIGHT_MASSES.len());
        for r in &t.rows {
            assert!(r.min_nu >= 0.5 - 1e-10, "M {} min_nu {}", r.m, r.min_nu);
            assert!(
                r.r_h > 0.35 * r.m && r.r_h < 0.55 * r.m,
                "M {} r_h {}",
                r.m,
                r.r_h
            );
            assert!(
                r.r_h_phys > 1.5 * r.m && r.r_h_phys < 2.4 * r.m,
                "M {} r_h_phys {}",
                r.m,
                r.r_h_phys
            );
            assert!(r.psi_h > 1.9, "M {} psi_h {}", r.m, r.psi_h);
            assert!(
                (0.010..=0.028).contains(&r.s_per_avor),
                "M {} S/Avor {}",
                r.m,
                r.s_per_avor
            );
        }
        for w in t.rows.windows(2) {
            assert!(w[1].s > w[0].s, "S 非嚴格遞增 {} {}", w[0].s, w[1].s);
        }
        assert!(t.r2_ah > 0.96, "r2_ah {}", t.r2_ah);
        assert!(t.r2_vor > 0.90, "r2_vor {}", t.r2_vor);
        Ok(())
    }
}
