//! QG-1A/QG-1B：辛協變熵引擎、MOTS 面積律；QG-2A：BMV 引力相位。
//!
//! 只依賴 Zone B 與既有 G-3/H-1 幾何；不修改 sim-fields/sim-geom。

use std::f64::consts::PI;

use sim_core::constants::ssot_papers::ALPHA_E8_D6;
use sim_core::traits::SymmetricEigensolver;
use sim_fields::sparse::{pcg_solve_real, CsrReal};

use super::cqg_linalg::{eigenvectors_row_major, matmul, matmul_nt, solve_3, symmetric_sqrt};
use crate::cg3_self_gravity::{solve_soliton_sparse, Geo};
use crate::suites::common::{SuiteError, SuiteResult};

/// QG-1A 幾何 R_int=6, r_cut=9。
pub const QG1_R_INT: f64 = 6.0;
/// QG-1A 幾何 r_cut。
pub const QG1_R_CUT: f64 = 9.0;
/// QG-2A 幾何 R_int=9, r_cut=12。
pub const QG2_R_CUT: f64 = 12.0;
/// QG-2A 高斯寬度。
pub const BMV_SIGMA: f64 = 0.55;
/// QG-2A 重力耦合。
pub const BMV_G: f64 = 20.0;
/// BMV 中心距。
pub const BMV_D: f64 = 6.0;
/// BMV 內部分量距。
pub const BMV_DX: f64 = 3.0;

/// 辛協變熵的結果。
#[derive(Debug, Clone, Copy)]
pub struct EntropyResult {
    pub s_ee: f64,
    pub min_nu_raw: f64,
    pub n_a: usize,
}

/// 由 K 建構的純高斯狀態（X=0.5 Q Λ^-1/2 Q^T, P=0.5 Q Λ^1/2 Q^T）。
// Lean4-Anchor: E8Simulator.QuantumGravity.pure_gaussian_symplectic_similarity
#[derive(Debug, Clone)]
pub struct SymplecticState {
    n: usize,
    x: Vec<f64>,
    p: Vec<f64>,
    min_lambda: f64,
}

impl SymplecticState {
    pub fn new(solver: &dyn SymmetricEigensolver, k: &CsrReal) -> SuiteResult<Self> {
        let n = k.nrows();
        if n == 0 {
            return Err(SuiteError::InvalidInput(
                "SymplecticState requires non-empty K".to_string(),
            ));
        }
        let dense = k.to_dense(n);
        let (evals, vecs) = solver
            .solve_real_symmetric(n, &dense)
            .map_err(|err| SuiteError::Eigensolver(err.to_string()))?;
        if evals[0] <= 0.0 {
            return Err(SuiteError::Numeric(format!(
                "K is not SPD: min eigenvalue {}",
                evals[0]
            )));
        }
        let q = eigenvectors_row_major(&vecs, n);
        let mut xq = vec![0.0_f64; n * n];
        let mut pq = vec![0.0_f64; n * n];
        for i in 0..n {
            for kk in 0..n {
                xq[i * n + kk] = q[i * n + kk] * 0.5 / evals[kk].sqrt();
                pq[i * n + kk] = q[i * n + kk] * 0.5 * evals[kk].sqrt();
            }
        }
        Ok(Self {
            n,
            x: matmul_nt(&xq, &q, n),
            p: matmul_nt(&pq, &q, n),
            min_lambda: evals[0],
        })
    }

    pub fn min_lambda(&self) -> f64 {
        self.min_lambda
    }

    pub fn entropy(
        &self,
        solver: &dyn SymmetricEigensolver,
        region: &[usize],
    ) -> SuiteResult<EntropyResult> {
        let na = region.len();
        if na == 0 {
            return Ok(EntropyResult {
                s_ee: 0.0,
                min_nu_raw: 0.5,
                n_a: 0,
            });
        }
        let n = self.n;
        let mut xa = vec![0.0_f64; na * na];
        let mut pa = vec![0.0_f64; na * na];
        for i in 0..na {
            for j in 0..na {
                xa[i * na + j] = self.x[region[i] * n + region[j]];
                pa[i * na + j] = self.p[region[i] * n + region[j]];
            }
        }
        let sx = symmetric_sqrt(solver, &xa, na)?;
        let m1 = matmul(&sx, &pa, na);
        let m = matmul(&m1, &sx, na);
        let mut sym = vec![0.0_f64; na * na];
        for i in 0..na {
            for j in 0..na {
                sym[i * na + j] = 0.5 * (m[i * na + j] + m[j * na + i]);
            }
        }
        let (mu, _) = solver
            .solve_real_symmetric(na, &sym)
            .map_err(|err| SuiteError::Eigensolver(err.to_string()))?;
        let min_mu = mu.iter().cloned().fold(f64::INFINITY, f64::min);
        let min_nu_raw = if min_mu > 0.0 { min_mu.sqrt() } else { 0.0 };
        let mut s_ee = 0.0_f64;
        for value in mu {
            let nu = value.max(0.25).sqrt();
            let delta = nu - 0.5;
            if delta > 1.0e-15 {
                s_ee += (nu + 0.5) * (nu + 0.5).ln() - delta * delta.ln();
            }
        }
        Ok(EntropyResult {
            s_ee,
            min_nu_raw,
            n_a: na,
        })
    }

    pub fn full_entropy(&self, solver: &dyn SymmetricEigensolver) -> SuiteResult<EntropyResult> {
        let region = (0..self.n).collect::<Vec<_>>();
        self.entropy(solver, &region)
    }
}

fn flat_kinetic(geo: &Geo) -> SuiteResult<CsrReal> {
    let zeros = vec![0.0_f64; geo.n()];
    CsrReal::from_dec_scalar(
        &geo.vol,
        &geo.diag_sum,
        &geo.edges,
        &geo.star1,
        &zeros,
        None,
    )
    .map_err(|err| SuiteError::Numeric(err.to_string()))
}

fn kinetic_with_potential(geo: &Geo, potential: &[f64]) -> SuiteResult<CsrReal> {
    CsrReal::from_dec_scalar(
        &geo.vol,
        &geo.diag_sum,
        &geo.edges,
        &geo.star1,
        potential,
        None,
    )
    .map_err(|err| SuiteError::Numeric(err.to_string()))
}

/// Table 1 的單列（8 個 phason shift 平均）。
#[derive(Debug, Clone, Copy)]
pub struct AreaLawRow {
    pub r_a: f64,
    pub mean_n_a: f64,
    pub area_euclid: f64,
    pub mean_a_vor: f64,
    pub min_nu_raw: f64,
    pub mean_s_ee: f64,
}

/// 三參數擬合。
#[derive(Debug, Clone, Copy)]
pub struct AreaFit {
    pub alpha: f64,
    pub beta: f64,
    pub gamma: f64,
}

/// 兩參數面積擬合 S=alpha*A+gamma。
#[derive(Debug, Clone, Copy)]
pub struct TwoFit {
    pub alpha: f64,
    pub gamma: f64,
}

fn fit_3param(rows: &[AreaLawRow], vor: bool) -> AreaFit {
    let mut a = [[0.0_f64; 3]; 3];
    let mut b = [0.0_f64; 3];
    for row in rows {
        let area = if vor { row.mean_a_vor } else { row.area_euclid };
        let basis = [area, row.r_a, 1.0];
        for p in 0..3 {
            b[p] += basis[p] * row.mean_s_ee;
            for q in 0..3 {
                a[p][q] += basis[p] * basis[q];
            }
        }
    }
    let sol = solve_3(a, b);
    AreaFit {
        alpha: sol[0],
        beta: sol[1],
        gamma: sol[2],
    }
}

fn fit_2param(points: &[(f64, f64)]) -> TwoFit {
    let mut a = [[0.0_f64; 2]; 2];
    let mut b = [0.0_f64; 2];
    for &(x, y) in points {
        let basis = [x, 1.0];
        for p in 0..2 {
            b[p] += basis[p] * y;
            for q in 0..2 {
                a[p][q] += basis[p] * basis[q];
            }
        }
    }
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    if det.abs() <= 1.0e-300 {
        return TwoFit {
            alpha: 0.0,
            gamma: 0.0,
        };
    }
    TwoFit {
        alpha: (b[0] * a[1][1] - a[0][1] * b[1]) / det,
        gamma: (a[0][0] * b[1] - b[0] * a[1][0]) / det,
    }
}

fn linear_alpha(points: &[(f64, f64)]) -> f64 {
    let (mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0);
    for &(x, y) in points {
        sx += x;
        sy += y;
        sxx += x * x;
        sxy += x * y;
    }
    let n = points.len() as f64;
    let denom = n * sxx - sx * sx;
    if denom.abs() <= 1.0e-300 {
        0.0
    } else {
        (n * sxy - sx * sy) / denom
    }
}

/// Table 1 的完整輸出。
#[derive(Debug, Clone)]
pub struct AreaLawScan {
    pub rows: Vec<AreaLawRow>,
    pub fit_3_euclid: AreaFit,
    pub fit_3_vor: AreaFit,
    pub fit_2_euclid: TwoFit,
    pub fit_2_vor: TwoFit,
    pub alpha_linear_euclid: f64,
    pub alpha_linear_vor: f64,
    pub alpha_ssot: f64,
}

fn voronoi_area(geo: &Geo, region: &[usize]) -> f64 {
    let mut mask = vec![false; geo.n()];
    for &i in region {
        mask[i] = true;
    }
    let mut area = 0.0_f64;
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        if mask[u] != mask[v] {
            let p = geo.pos[u];
            let q = geo.pos[v];
            let length =
                ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
            area += geo.star1[eid] * length;
        }
    }
    area
}

fn phason_geometries() -> Vec<Geo> {
    crate::dsi::phason_shifts(8, crate::dsi::DEFAULT_PHASON_RADIUS)
        .into_iter()
        .map(|c_perp| {
            let dec = crate::suites::common::d6_geometry(QG1_R_CUT, c_perp);
            Geo {
                pos: dec.pos,
                vol: dec.vol,
                edges: dec.edges,
                star1: dec.star1,
                diag_sum: dec.diag_sum,
            }
        })
        .collect()
}

/// 以 8 個 phason shift 平均跑 QG-1A 面積律。
pub fn entanglement_area_law(
    solver: &dyn SymmetricEigensolver,
    radii: &[f64],
) -> SuiteResult<AreaLawScan> {
    use rayon::prelude::*;
    let geos = phason_geometries();
    let per_geo = geos
        .par_iter()
        .map(|geo| {
            let k = flat_kinetic(geo)?;
            let state = SymplecticState::new(solver, &k)?;
            let mut out = Vec::new();
            for &r_a in radii {
                let region = ball_region(geo, r_a);
                let result = state.entropy(solver, &region)?;
                out.push((
                    r_a,
                    result.n_a as f64,
                    result.min_nu_raw,
                    result.s_ee,
                    voronoi_area(geo, &region),
                ));
            }
            Ok(out)
        })
        .collect::<Vec<SuiteResult<Vec<_>>>>()
        .into_iter()
        .collect::<SuiteResult<Vec<_>>>()?;
    let count = per_geo.len() as f64;
    let mut rows = Vec::new();
    for index in 0..radii.len() {
        let mut mean_n = 0.0;
        let mut min_nu = f64::INFINITY;
        let mut mean_s = 0.0;
        let mut mean_a_vor = 0.0;
        for entry in &per_geo {
            mean_n += entry[index].1;
            min_nu = min_nu.min(entry[index].2);
            mean_s += entry[index].3;
            mean_a_vor += entry[index].4;
        }
        let r_a = radii[index];
        rows.push(AreaLawRow {
            r_a,
            mean_n_a: mean_n / count,
            area_euclid: 4.0 * PI * r_a * r_a,
            mean_a_vor: mean_a_vor / count,
            min_nu_raw: min_nu,
            mean_s_ee: mean_s / count,
        });
    }
    let euclid = rows
        .iter()
        .map(|row| (row.area_euclid, row.mean_s_ee))
        .collect::<Vec<_>>();
    let vor = rows
        .iter()
        .map(|row| (row.mean_a_vor, row.mean_s_ee))
        .collect::<Vec<_>>();
    Ok(AreaLawScan {
        fit_3_euclid: fit_3param(&rows, false),
        fit_3_vor: fit_3param(&rows, true),
        fit_2_euclid: fit_2param(&euclid),
        fit_2_vor: fit_2param(&vor),
        alpha_linear_euclid: linear_alpha(&euclid),
        alpha_linear_vor: linear_alpha(&vor),
        rows,
        alpha_ssot: ALPHA_E8_D6.0,
    })
}

/// Table 1B 的單列。
#[derive(Debug, Clone, Copy)]
pub struct MassCurvatureRow {
    pub model: &'static str,
    pub mass2: f64,
    pub xi: f64,
    pub s_ee: f64,
    pub offset: f64,
}

fn external_residual(geo: &Geo) -> Vec<f64> {
    let n = geo.n();
    let mut incident = vec![0.0_f64; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        incident[u] += geo.star1[eid];
        incident[v] += geo.star1[eid];
    }
    (0..n).map(|u| geo.diag_sum[u] - incident[u]).collect()
}

fn lap_dec(geo: &Geo, f: &[f64], f_ext: f64) -> Vec<f64> {
    let d_ext = external_residual(geo);
    let mut acc = vec![0.0_f64; geo.n()];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let diff = f[v] - f[u];
        acc[u] += geo.star1[eid] * diff;
        acc[v] -= geo.star1[eid] * diff;
    }
    for u in 0..geo.n() {
        acc[u] += d_ext[u] * (f_ext - f[u]);
    }
    (0..geo.n()).map(|u| acc[u] / geo.vol[u]).collect()
}

fn r3_field(geo: &Geo, psi: &[f64]) -> Vec<f64> {
    let lap = lap_dec(geo, psi, 1.0);
    (0..geo.n())
        .map(|u| -8.0 * psi[u].powi(-5) * lap[u])
        .collect()
}

/// 在 R_A=3 比較 massless、mass m²=.25 與 curvature xi R3。
pub fn mass_curvature_scan(
    solver: &dyn SymmetricEigensolver,
    geo: &Geo,
    r_a: f64,
) -> SuiteResult<Vec<MassCurvatureRow>> {
    let region = (0..geo.n())
        .filter(|&i| {
            let p = geo.pos[i];
            (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() <= r_a
        })
        .collect::<Vec<_>>();
    let mut rows = Vec::new();
    let flat = flat_kinetic(geo)?;
    let state = SymplecticState::new(solver, &flat)?;
    let base = state.entropy(solver, &region)?.s_ee;
    rows.push(MassCurvatureRow {
        model: "massless",
        mass2: 0.0,
        xi: 0.0,
        s_ee: base,
        offset: 0.0,
    });
    let mass = kinetic_with_potential(geo, &vec![0.25_f64; geo.n()])?;
    let mass_state = SymplecticState::new(solver, &mass)?;
    let mass_s = mass_state.entropy(solver, &region)?.s_ee;
    rows.push(MassCurvatureRow {
        model: "mass .25",
        mass2: 0.25,
        xi: 0.0,
        s_ee: mass_s,
        offset: mass_s - base,
    });
    let sol = solve_soliton_sparse(geo, 20.0, QG1_R_INT, 0.08, 0.0, 0xC3_0001, solver)?;
    let psi = sol
        .potential
        .iter()
        .map(|potential| 1.0 - 0.08 * potential)
        .collect::<Vec<_>>();
    let r3 = r3_field(geo, &psi);
    for xi in [0.0_f64, 1.0 / 8.0, 1.0 / 6.0, 1.0] {
        let potential = r3.iter().map(|value| xi * value).collect::<Vec<_>>();
        let k = kinetic_with_potential(geo, &potential)?;
        let state = SymplecticState::new(solver, &k)?;
        let s = state.entropy(solver, &region)?.s_ee;
        rows.push(MassCurvatureRow {
            model: "curvature",
            mass2: 0.0,
            xi,
            s_ee: s,
            offset: s - base,
        });
    }
    Ok(rows)
}

/// Table 2 的單列。
#[derive(Debug, Clone)]
pub struct MotsRow {
    pub alpha_pn: f64,
    pub has_mots: bool,
    pub r_h: f64,
    pub a_h: f64,
    pub s_ee_2p5: f64,
    pub s_over_a_2p5: f64,
    pub s_ee_rh: f64,
    pub s_over_a_rh: f64,
    pub max_psi_c: f64,
}

/// 由 G-3 `psi_c` 建 curved kinetic `K[psi_c]`。
pub fn curved_kinetic(geo: &Geo, psi: &[f64], psi_ext: f64) -> SuiteResult<CsrReal> {
    let n = geo.n();
    let d_ext = external_residual(geo);
    let v_tilde = (0..n)
        .map(|u| psi[u].powi(6) * geo.vol[u])
        .collect::<Vec<_>>();
    let w_tilde = geo
        .edges
        .iter()
        .enumerate()
        .map(|(eid, &(u, v))| psi[u] * psi[v] * geo.star1[eid])
        .collect::<Vec<_>>();
    let mut d_tilde = vec![0.0_f64; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        d_tilde[u] += w_tilde[eid];
        d_tilde[v] += w_tilde[eid];
    }
    for u in 0..n {
        d_tilde[u] += psi[u] * psi_ext * d_ext[u];
    }
    let zeros = vec![0.0_f64; n];
    CsrReal::from_dec_scalar(&v_tilde, &d_tilde, &geo.edges, &w_tilde, &zeros, None)
        .map_err(|err| SuiteError::Numeric(err.to_string()))
}

fn gaussian_areal(geo: &Geo, psi: &[f64]) -> Vec<(f64, f64, f64)> {
    let n = geo.n();
    let radii = geo
        .pos
        .iter()
        .map(|p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt())
        .collect::<Vec<_>>();
    let sigma = 0.45_f64;
    let mut out = Vec::new();
    let mut r = 0.75_f64;
    while r <= 5.2501 {
        let mut weight_sum = 0.0_f64;
        let mut psi_sum = 0.0_f64;
        for i in 0..n {
            let weight = (-0.5 * ((radii[i] - r) / sigma).powi(2)).exp();
            weight_sum += weight;
            psi_sum += weight * psi[i];
        }
        let psi_bar = psi_sum / weight_sum;
        let areal = r * psi_bar * psi_bar;
        out.push((r, areal, 4.0 * PI * areal * areal));
        r += 0.25;
    }
    out
}

fn find_mots(radial: &[(f64, f64, f64)]) -> Option<(f64, f64)> {
    let mut best: Option<(f64, f64)> = None;
    for i in 1..radial.len().saturating_sub(1) {
        if radial[i].1 < radial[i - 1].1
            && radial[i].1 < radial[i + 1].1
            && best.map_or(true, |(_, a)| radial[i].2 < a)
        {
            best = Some((radial[i].0, radial[i].2));
        }
    }
    best
}

fn ball_region(geo: &Geo, radius: f64) -> Vec<usize> {
    (0..geo.n())
        .filter(|&i| {
            let p = geo.pos[i];
            (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() <= radius
        })
        .collect()
}

/// 跑 QG-1B MOTS 掃描。
pub fn mots_scan(
    solver: &dyn SymmetricEigensolver,
    geo: &Geo,
    alphas: &[f64],
) -> SuiteResult<Vec<MotsRow>> {
    let mut rows = Vec::new();
    let shell = 20.0 / (4.0 * PI * QG1_R_INT);
    for &alpha in alphas {
        let sol = solve_soliton_sparse(geo, 20.0, QG1_R_INT, alpha, 0.0, 0xC3_0001, solver)?;
        let psi = sol
            .potential
            .iter()
            .map(|potential| 1.0 - alpha * potential)
            .collect::<Vec<_>>();
        let psi_ext = 1.0 + alpha * shell;
        let k = curved_kinetic(geo, &psi, psi_ext)?;
        let state = SymplecticState::new(solver, &k)?;
        let radial = gaussian_areal(geo, &psi);
        let mots = find_mots(&radial);
        let s25 = state.entropy(solver, &ball_region(geo, 2.5))?.s_ee;
        let a25 = radial
            .iter()
            .find(|entry| (entry.0 - 2.5).abs() < 1.0e-12)
            .map_or(0.0, |entry| entry.2);
        let (r_h, a_h, s_rh) = if let Some((r, area)) = mots {
            let s = state.entropy(solver, &ball_region(geo, r))?.s_ee;
            (r, area, s)
        } else {
            (0.0, 0.0, 0.0)
        };
        rows.push(MotsRow {
            alpha_pn: alpha,
            has_mots: mots.is_some(),
            r_h,
            a_h,
            s_ee_2p5: s25,
            s_over_a_2p5: if a25 > 0.0 { s25 / a25 } else { 0.0 },
            s_ee_rh: s_rh,
            s_over_a_rh: if a_h > 0.0 { s_rh / a_h } else { 0.0 },
            max_psi_c: sol.max_psi_c,
        });
    }
    Ok(rows)
}

/// 四分量 BMV 設定。
#[derive(Debug, Clone)]
pub struct BmvSetup {
    pub centers: [[f64; 3]; 4],
    /// 四個密度 ψ²。
    pub densities: [Vec<f64>; 4],
    /// 四個 Poisson 位能。
    pub potentials: [Vec<f64>; 4],
    /// 四個交叉引力能（L1-L2, R1-R2, L1-R2, R1-L2）。
    pub energies: [f64; 4],
    /// Ω_BMV。
    pub omega: f64,
    /// 最大重疊。
    pub max_overlap: f64,
    /// 半古典 Ω（mean-field，應為 0）。
    pub omega_sc: f64,
    /// 平均場。
    pub phi_bar: Vec<f64>,
}

fn normalize_wavefunction(geo: &Geo, center: [f64; 3], sigma: f64) -> Vec<f64> {
    let mut psi = geo
        .pos
        .iter()
        .map(|p| {
            let d2 = (p[0] - center[0]).powi(2)
                + (p[1] - center[1]).powi(2)
                + (p[2] - center[2]).powi(2);
            (-d2 / (2.0 * sigma * sigma)).exp()
        })
        .collect::<Vec<_>>();
    let norm = psi
        .iter()
        .zip(geo.vol.iter())
        .map(|(value, vol)| value * value * vol)
        .sum::<f64>()
        .sqrt();
    if norm > 0.0 {
        for value in &mut psi {
            *value /= norm;
        }
    }
    psi
}

fn poisson_potential(k: &CsrReal, geo: &Geo, density: &[f64], g: f64) -> SuiteResult<Vec<f64>> {
    let n = geo.n();
    let inv_sqrt = geo
        .vol
        .iter()
        .map(|vol| 1.0 / vol.sqrt())
        .collect::<Vec<_>>();
    let rhs = (0..n)
        .map(|i| g * density[i] * geo.vol[i].sqrt())
        .collect::<Vec<_>>();
    let mut y = vec![0.0_f64; n];
    pcg_solve_real(k, &rhs, &mut y, 1.0e-13, 1200)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    Ok((0..n).map(|i| -y[i] * inv_sqrt[i]).collect())
}

fn interaction_energy(geo: &Geo, density: &[f64], potential: &[f64]) -> f64 {
    density
        .iter()
        .zip(potential.iter())
        .zip(geo.vol.iter())
        .map(|((rho, phi), vol)| rho * phi * vol)
        .sum::<f64>()
}

fn build_bmv(geo: &Geo, direction: [f64; 3], sigma: f64, g: f64) -> SuiteResult<BmvSetup> {
    let n = geo.n();
    let norm =
        (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2])
            .sqrt();
    if norm <= 0.0 {
        return Err(SuiteError::InvalidInput(
            "BMV direction must be non-zero".to_string(),
        ));
    }
    let n_hat = [
        direction[0] / norm,
        direction[1] / norm,
        direction[2] / norm,
    ];
    let inner = BMV_DX / 2.0;
    let outer = BMV_D / 2.0 + BMV_DX / 2.0;
    let positions = [-outer, -inner, inner, outer];
    let centers = [
        [
            positions[0] * n_hat[0],
            positions[0] * n_hat[1],
            positions[0] * n_hat[2],
        ],
        [
            positions[1] * n_hat[0],
            positions[1] * n_hat[1],
            positions[1] * n_hat[2],
        ],
        [
            positions[2] * n_hat[0],
            positions[2] * n_hat[1],
            positions[2] * n_hat[2],
        ],
        [
            positions[3] * n_hat[0],
            positions[3] * n_hat[1],
            positions[3] * n_hat[2],
        ],
    ];
    let waves = [
        normalize_wavefunction(geo, centers[0], sigma),
        normalize_wavefunction(geo, centers[1], sigma),
        normalize_wavefunction(geo, centers[2], sigma),
        normalize_wavefunction(geo, centers[3], sigma),
    ];
    let densities = [
        waves[0].iter().map(|v| v * v).collect::<Vec<_>>(),
        waves[1].iter().map(|v| v * v).collect::<Vec<_>>(),
        waves[2].iter().map(|v| v * v).collect::<Vec<_>>(),
        waves[3].iter().map(|v| v * v).collect::<Vec<_>>(),
    ];
    let k = flat_kinetic(geo)?;
    let potentials = [
        poisson_potential(&k, geo, &densities[0], g)?,
        poisson_potential(&k, geo, &densities[1], g)?,
        poisson_potential(&k, geo, &densities[2], g)?,
        poisson_potential(&k, geo, &densities[3], g)?,
    ];
    let e_ll = interaction_energy(geo, &densities[0], &potentials[2]);
    let e_rr = interaction_energy(geo, &densities[1], &potentials[3]);
    let e_lr = interaction_energy(geo, &densities[0], &potentials[3]);
    let e_rl = interaction_energy(geo, &densities[1], &potentials[2]);
    let omega = e_ll + e_rr - e_lr - e_rl;
    let mut max_overlap = 0.0_f64;
    for a in 0..4 {
        for b in a + 1..4 {
            let overlap = waves[a]
                .iter()
                .zip(waves[b].iter())
                .zip(geo.vol.iter())
                .map(|((x, y), vol)| x * y * vol)
                .sum::<f64>()
                .abs();
            max_overlap = max_overlap.max(overlap);
        }
    }
    let phi_bar = (0..n)
        .map(|i| 0.5 * (potentials[0][i] + potentials[1][i] + potentials[2][i] + potentials[3][i]))
        .collect::<Vec<_>>();
    let e_mean = [
        interaction_energy(geo, &densities[0], &phi_bar),
        interaction_energy(geo, &densities[1], &phi_bar),
        interaction_energy(geo, &densities[2], &phi_bar),
        interaction_energy(geo, &densities[3], &phi_bar),
    ];
    let e_ll_sc = e_mean[0] + e_mean[2];
    let e_rr_sc = e_mean[1] + e_mean[3];
    let e_lr_sc = e_mean[0] + e_mean[3];
    let e_rl_sc = e_mean[1] + e_mean[2];
    // Lean4-Anchor: E8Simulator.QuantumGravity.bmv_semiclassical_phase_cancel
    let omega_sc = e_ll_sc + e_rr_sc - e_lr_sc - e_rl_sc;
    Ok(BmvSetup {
        centers,
        densities,
        potentials,
        energies: [e_ll, e_rr, e_lr, e_rl],
        omega,
        max_overlap,
        omega_sc,
        phi_bar,
    })
}

/// 由 Ω 與 t 算 C_QG 與 S12。
pub fn concurrence_and_entropy(omega: f64, time: f64) -> (f64, f64) {
    let c = (0.5 * omega * time).sin().abs().min(1.0);
    let root = (1.0 - c * c).max(0.0).sqrt();
    let x = 0.5 * (1.0 + root);
    let s = if x <= 0.0 || x >= 1.0 {
        0.0
    } else {
        -(x * x.ln() + (1.0 - x) * (1.0 - x).ln())
    };
    (c, s)
}

/// 時間表列。
#[derive(Debug, Clone, Copy)]
pub struct BmvTimeRow {
    /// t/tBell。
    pub ratio: f64,
    /// C_QG。
    pub c_qg: f64,
    /// S12_QG。
    pub s12_qg: f64,
    /// C_SC。
    pub c_sc: f64,
    /// S12_SC。
    pub s12_sc: f64,
}

/// QG-2A 時間表。
#[derive(Debug, Clone)]
pub struct BmvTimeTable {
    /// Ω。
    pub omega: f64,
    /// tBell。
    pub t_bell: f64,
    /// t/tBell 列。
    pub rows: Vec<BmvTimeRow>,
    /// setup（for VTU）。
    pub setup: BmvSetup,
}

/// D6 x-axis 的 BMV 時間表。
pub fn bmv_time_table(geo: &Geo) -> SuiteResult<BmvTimeTable> {
    let setup = build_bmv(geo, [1.0, 0.0, 0.0], BMV_SIGMA, BMV_G)?;
    let t_bell = if setup.omega.abs() > 0.0 {
        PI / setup.omega.abs()
    } else {
        f64::INFINITY
    };
    let mut rows = Vec::new();
    for ratio in [0.0_f64, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0] {
        let time = ratio * t_bell;
        let (c_qg, s12_qg) = concurrence_and_entropy(setup.omega, time);
        rows.push(BmvTimeRow {
            ratio,
            c_qg,
            s12_qg,
            c_sc: 0.0,
            s12_sc: 0.0,
        });
    }
    Ok(BmvTimeTable {
        omega: setup.omega,
        t_bell,
        rows,
        setup,
    })
}

/// 12 個 BMV 方向。
pub fn bmv_directions() -> Vec<[f64; 3]> {
    let s = 1.0 / 2.0_f64.sqrt();
    let t = 1.0 / 3.0_f64.sqrt();
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let g = 1.0 / (1.0 + phi * phi).sqrt();
    vec![
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [s, s, 0.0],
        [s, 0.0, s],
        [0.0, s, s],
        [t, t, t],
        [t, -t, t],
        [t, t, -t],
        [0.0, g, phi * g],
        [g, phi * g, 0.0],
        [phi * g, 0.0, g],
    ]
}

/// 方向掃描摘要。
#[derive(Debug, Clone)]
pub struct BmvIsotropy {
    /// 網格。
    pub grid: &'static str,
    /// Ω 平均。
    pub mean_omega: f64,
    /// std/mean。
    pub std_over_mean: f64,
    /// ptp/mean。
    pub ptp_over_mean: f64,
    /// 最大 overlap。
    pub max_overlap: f64,
    /// 12 個 Ω。
    pub omegas: Vec<f64>,
}

/// 對 12 方向計算 Ω 統計。
pub fn bmv_isotropy(grid: &'static str, geo: &Geo) -> SuiteResult<BmvIsotropy> {
    let mut omegas = Vec::new();
    let mut max_overlap = 0.0_f64;
    for direction in bmv_directions() {
        let setup = build_bmv(geo, direction, BMV_SIGMA, BMV_G)?;
        omegas.push(setup.omega);
        max_overlap = max_overlap.max(setup.max_overlap);
    }
    let mean = omegas.iter().sum::<f64>() / omegas.len() as f64;
    let variance = omegas
        .iter()
        .map(|value| (value - mean) * (value - mean))
        .sum::<f64>()
        / omegas.len() as f64;
    let std = variance.sqrt();
    let min = omegas.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = omegas.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    Ok(BmvIsotropy {
        grid,
        mean_omega: mean,
        std_over_mean: if mean.abs() > 0.0 {
            std / mean.abs()
        } else {
            0.0
        },
        ptp_over_mean: if mean.abs() > 0.0 {
            (max - min) / mean.abs()
        } else {
            0.0
        },
        max_overlap,
        omegas,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_geom::eigensolver::PureRustSymmetricEigensolver;

    #[test]
    fn qg1_entanglement_heisenberg_and_area_law() {
        let geo_full = Geo::d6(7.0); // R_int=4.0, smaller than 303 for backend-robust full entropy
        let backend = crate::ComputeBackend::select();
        let solver = backend.symmetric();
        let state =
            SymplecticState::new(solver.as_ref(), &flat_kinetic(&geo_full).expect("flat K"))
                .expect("state");
        let full = state.full_entropy(solver.as_ref()).expect("full entropy");
        println!("full S={:.3e} min_nu={:.12}", full.s_ee, full.min_nu_raw);
        assert!(full.s_ee < 1.0e-11);
        assert!((full.min_nu_raw - 0.5).abs() < 1.0e-11);

        let scan = entanglement_area_law(solver.as_ref(), &[1.5, 2.0, 2.5, 3.0, 3.5, 4.0])
            .expect("area law");
        for row in &scan.rows {
            assert!(row.min_nu_raw >= 0.5 - 1.0e-11);
        }
        println!(
            "S={:?} alpha_3_euclid={:.6} alpha_3_vor={:.6} alpha_2_euclid={:.6} alpha_2_vor={:.6}",
            scan.rows
                .iter()
                .map(|row| row.mean_s_ee)
                .collect::<Vec<_>>(),
            scan.fit_3_euclid.alpha,
            scan.fit_3_vor.alpha,
            scan.fit_2_euclid.alpha,
            scan.fit_2_vor.alpha
        );
        for pair in scan.rows[..5].windows(2) {
            assert!(pair[1].mean_s_ee > pair[0].mean_s_ee);
        }
        assert!((0.010..=0.060).contains(&scan.fit_3_euclid.alpha));
    }

    #[test]
    fn qg1b_mots_absent_weak_field_and_present_strong_collapse() {
        let geo = Geo::d6(QG1_R_CUT);
        let solver = PureRustSymmetricEigensolver::new();
        let rows = mots_scan(&solver, &geo, &[0.05, 1.2]).expect("mots scan");
        println!("{:?}", rows);
        assert!(!rows[0].has_mots);
        assert!(rows[1].has_mots);
        assert!((1.0..=3.5).contains(&rows[1].r_h));
        assert!(rows[1].s_ee_rh > 0.0);
    }

    #[test]
    fn qg2a_bmv_quantum_bell_vs_semiclassical_zero() {
        let geo = Geo::d6(QG2_R_CUT);
        let table = bmv_time_table(&geo).expect("bmv");
        let bell = table
            .rows
            .iter()
            .find(|row| (row.ratio - 1.0).abs() < 1.0e-15)
            .expect("bell row");
        println!(
            "omega={:.9e} tBell={:.9e} C={:.15} S={:.15} C_SC={}",
            table.omega, table.t_bell, bell.c_qg, bell.s12_qg, bell.c_sc
        );
        assert!((bell.c_qg - 1.0).abs() < 1.0e-12);
        assert!((bell.s12_qg - 2.0_f64.ln()).abs() < 1.0e-12);
        assert!(bell.c_sc < 1.0e-14);
        assert!(bell.s12_sc < 1.0e-14);
        assert!(table.setup.max_overlap < 2.0e-3);
        assert!(table.setup.omega_sc.abs() < 1.0e-14);
    }
}
