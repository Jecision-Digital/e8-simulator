//! v0.8-W3 Zone B：3D D6 vs Z3 體積約束 DEC 臨界氣泡壁鬆弛、球對稱度與 .vtu 匯出。
//!
//! 代表性強一級相變點 m_sigma=122 GeV, lambda_s=0.05, lambda_hs=0.296；此點 S3/T 最小值約 720 > 140，
//! 無熱成核根 T_n，故取 bounce 參考溫度 T_ref=40 GeV（S3_1D/T=1088.9，壁寬約 2.0 格距 @ R_lat=3.2）。
//! 以 1D bounce 初始化 D6/Z3 DEC 網格，固定核心體積荷 `Q[h]=sum V_u h_u^2` 下做投影梯度/BB 鬆弛。
use crate::suites::cg3_self_gravity::Geo;
use crate::suites::common::{SuiteError, SuiteResult};
use crate::suites::cw8_fopt_potential::{
    bounce_profile, optimal_bounce_at, potential_grad_dimless, potential_ht_dimless, z2_model,
    BounceProfile, ModelParams,
};
use crate::vtu::write_mesh_vtu;
use sim_core::io::MeshView;
use std::path::Path;
const M_REF: f64 = 122.0;
const T_REF: f64 = 40.0;
const LAM_HS: f64 = 0.296;
const LAM_S: f64 = 0.05;
const R_LAT: f64 = 3.2;
const R_CUT: f64 = 10.5;
const GRAD_TOL: f64 = 1.0e-7;
const MAX_ITER: usize = 12000;
/// 3D 氣泡壁對照列。
#[derive(Debug, Clone, PartialEq)]
pub struct BubbleRow {
    pub mesh: &'static str,
    pub v: usize,
    pub s3_dec_over_tn: f64,
    pub rel_to_1d: f64,
    pub grad_res: f64,
    pub mu_q: f64,
    pub q_init: f64,
    pub q_final: f64,
    pub r_eff: f64,
    pub cv_5fold: f64,
    pub cv_3fold: f64,
    pub cv_2fold: f64,
    pub cv_all: f64,
    pub mean_5fold: f64,
    pub mean_3fold: f64,
    pub mean_2fold: f64,
}
#[derive(Debug, Clone)]
struct Setup {
    t: f64,
    l_dim: f64,
    l_dim3: f64,
    p: ModelParams,
    u_false: f64,
    s3_1d: f64,
    profile: BounceProfile,
}
fn setup() -> SuiteResult<Setup> {
    let p = z2_model(M_REF, LAM_HS, LAM_S);
    let opt = optimal_bounce_at(M_REF, LAM_HS, LAM_S, T_REF)?;
    let profile = bounce_profile(M_REF, LAM_HS, LAM_S, T_REF, opt.alpha_b)?;
    if !profile.radius.is_finite() || profile.radius <= 0.0 {
        return Err(SuiteError::Numeric("non-positive bounce radius".into()));
    }
    let l_dim = profile.radius / R_LAT;
    let u_false = potential_ht_dimless(0.0, profile.w_dim, T_REF, &p);
    Ok(Setup {
        t: T_REF,
        l_dim,
        l_dim3: l_dim * l_dim * l_dim,
        p,
        u_false,
        s3_1d: opt.s3_over_t,
        profile,
    })
}
fn profile_at(profile: &BounceProfile, rho: f64) -> (f64, f64) {
    if rho <= profile.rho[0] {
        return (profile.h_dim[0], profile.s_dim[0]);
    }
    let last = profile.rho.len() - 1;
    if rho >= profile.rho[last] {
        return (profile.h_dim[last], profile.s_dim[last]);
    }
    let i = profile.rho.partition_point(|&r| r < rho);
    let (r0, r1) = (profile.rho[i - 1], profile.rho[i]);
    let w = ((rho - r0) / (r1 - r0).max(1.0e-30)).clamp(0.0, 1.0);
    (
        profile.h_dim[i - 1] + w * (profile.h_dim[i] - profile.h_dim[i - 1]),
        profile.s_dim[i - 1] + w * (profile.s_dim[i] - profile.s_dim[i - 1]),
    )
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
fn lap_raw(geo: &Geo, d_ext: &[f64], f: &[f64], f_ext: f64) -> Vec<f64> {
    let n = geo.n();
    let mut acc = vec![0.0_f64; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let w = geo.star1[eid];
        let diff = f[v] - f[u];
        acc[u] += w * diff;
        acc[v] -= w * diff;
    }
    for u in 0..n {
        acc[u] += d_ext[u] * (f_ext - f[u]);
        acc[u] /= geo.vol[u];
    }
    acc
}
fn action_dec(
    geo: &Geo,
    d_ext: &[f64],
    s: &Setup,
    x: &[f64],
    y: &[f64],
    x_ext: f64,
    y_ext: f64,
) -> f64 {
    let mut val = 0.0_f64;
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let dx = x[u] - x[v];
        let dy = y[u] - y[v];
        val += s.l_dim * 0.5 * geo.star1[eid] * (dx * dx + dy * dy);
    }
    for u in 0..geo.n() {
        let dx = x[u] - x_ext;
        let dy = y[u] - y_ext;
        val += s.l_dim * 0.5 * d_ext[u] * (dx * dx + dy * dy);
        val += geo.vol[u] * s.l_dim3 * (potential_ht_dimless(x[u], y[u], s.t, &s.p) - s.u_false);
    }
    val
}
fn grad_dec(
    geo: &Geo,
    d_ext: &[f64],
    s: &Setup,
    x: &[f64],
    y: &[f64],
    x_ext: f64,
    y_ext: f64,
) -> (Vec<f64>, Vec<f64>, f64, f64) {
    let n = geo.n();
    let lap_x = lap_raw(geo, d_ext, x, x_ext);
    let lap_y = lap_raw(geo, d_ext, y, y_ext);
    let mut gx = vec![0.0_f64; n];
    let mut gy = vec![0.0_f64; n];
    for u in 0..n {
        let (ux, uy) = potential_grad_dimless(x[u], y[u], s.t, &s.p);
        gx[u] = -geo.vol[u] * s.l_dim * lap_x[u] + geo.vol[u] * s.l_dim3 * ux;
        gy[u] = -geo.vol[u] * s.l_dim * lap_y[u] + geo.vol[u] * s.l_dim3 * uy;
    }
    let mut dot_gn = 0.0_f64;
    let mut dot_nn = 0.0_f64;
    for u in 0..n {
        let nu = 2.0 * geo.vol[u] * x[u];
        dot_gn += gx[u] * nu;
        dot_nn += nu * nu;
    }
    let lam = if dot_nn > 0.0 { dot_gn / dot_nn } else { 0.0 };
    let mut res = 0.0_f64;
    for u in 0..n {
        gx[u] -= lam * 2.0 * geo.vol[u] * x[u];
        res = res.max(gx[u].abs()).max(gy[u].abs());
    }
    (gx, gy, res, lam)
}
fn wall_energy_density(
    geo: &Geo,
    d_ext: &[f64],
    x: &[f64],
    y: &[f64],
    x_ext: f64,
    y_ext: f64,
) -> Vec<f64> {
    let n = geo.n();
    let mut acc = vec![0.0_f64; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let dx = x[u] - x[v];
        let dy = y[u] - y[v];
        let e = 0.5 * geo.star1[eid] * (dx * dx + dy * dy);
        acc[u] += e;
        acc[v] += e;
    }
    for u in 0..n {
        let dx = x[u] - x_ext;
        let dy = y[u] - y_ext;
        acc[u] += 0.5 * d_ext[u] * (dx * dx + dy * dy);
        acc[u] /= geo.vol[u].max(1.0e-30);
    }
    acc
}
fn icosa_dirs() -> [[f64; 3]; 12] {
    let phi = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let norm = (1.0 + phi * phi).sqrt();
    let mut out = [[0.0_f64; 3]; 12];
    let mut k = 0usize;
    for &(a, b) in &[(1.0_f64, 1.0_f64), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        out[k] = [0.0, a / norm, b * phi / norm];
        k += 1;
        out[k] = [a / norm, b * phi / norm, 0.0];
        k += 1;
        out[k] = [b * phi / norm, 0.0, a / norm];
        k += 1;
    }
    out
}
/// 對任意方向族量測壁能密度均值與變異係數（CV）。
fn orbit_wall_cv(
    geo: &Geo,
    x: &[f64],
    density: &[f64],
    v_dim: f64,
    dirs: &[[f64; 3]],
) -> (f64, f64) {
    let m = dirs.len();
    let mut sum = vec![0.0_f64; m];
    let mut cnt = vec![0usize; m];
    let (lo, hi) = (0.2 * v_dim, 0.8 * v_dim);
    for u in 0..geo.n() {
        if !(x[u] > lo && x[u] < hi) {
            continue;
        }
        let p = geo.pos[u];
        let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if r < 1.0e-12 {
            continue;
        }
        let d = [p[0] / r, p[1] / r, p[2] / r];
        let mut best = 0usize;
        let mut bd = f64::NEG_INFINITY;
        for (i, dir) in dirs.iter().enumerate() {
            let dot = d[0] * dir[0] + d[1] * dir[1] + d[2] * dir[2];
            if dot > bd {
                bd = dot;
                best = i;
            }
        }
        sum[best] += density[u];
        cnt[best] += 1;
    }
    let mut means = Vec::new();
    for i in 0..m {
        if cnt[i] > 0 {
            means.push(sum[i] / cnt[i] as f64);
        }
    }
    if means.is_empty() {
        return (0.0, 0.0);
    }
    let mean = means.iter().sum::<f64>() / means.len() as f64;
    if mean.abs() < 1.0e-30 {
        return (0.0, mean);
    }
    let var = means.iter().map(|m| (m - mean).powi(2)).sum::<f64>() / means.len() as f64;
    (var.sqrt() / mean.abs(), mean)
}
struct Relaxed {
    geo: Geo,
    x: Vec<f64>,
    y: Vec<f64>,
    s3_dec: f64,
    grad_res: f64,
    density: Vec<f64>,
    mu_q: f64,
    q_init: f64,
    q_final: f64,
}
fn relax_mesh(geo: Geo, s: &Setup) -> SuiteResult<Relaxed> {
    let n = geo.n();
    let d_ext = external_residual(&geo);
    let x_ext = 0.0_f64;
    let y_ext = s.profile.w_dim;
    let mut x = vec![0.0_f64; n];
    let mut y = vec![0.0_f64; n];
    let mut q_init = 0.0_f64;
    for u in 0..n {
        let p = geo.pos[u];
        let r_lat = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        let (h, sm) = profile_at(&s.profile, s.l_dim * r_lat);
        x[u] = h;
        y[u] = sm;
        q_init += geo.vol[u] * h * h;
    }
    let mut action = action_dec(&geo, &d_ext, s, &x, &y, x_ext, y_ext);
    let mut alpha = 1.0_f64;
    let mut prev_x = x.clone();
    let mut prev_y = y.clone();
    let mut prev_gx = vec![0.0_f64; n];
    let mut prev_gy = vec![0.0_f64; n];
    for iter in 0..MAX_ITER {
        let (mut gx, mut gy, res, _lam) = grad_dec(&geo, &d_ext, s, &x, &y, x_ext, y_ext);
        if res < GRAD_TOL {
            break;
        }
        if iter > 0 {
            let mut ss = 0.0_f64;
            let mut sy = 0.0_f64;
            for u in 0..n {
                let dx = x[u] - prev_x[u];
                let dy = y[u] - prev_y[u];
                ss += dx * dx + dy * dy;
                sy += dx * (gx[u] - prev_gx[u]) + dy * (gy[u] - prev_gy[u]);
            }
            if sy > 1.0e-20 && ss > 0.0 {
                alpha = (ss / sy).clamp(1.0e-8, 1.0e-1);
            } else {
                alpha = 1.0e-2;
            }
        }
        let sum_g2: f64 =
            gx.iter().map(|v| v * v).sum::<f64>() + gy.iter().map(|v| v * v).sum::<f64>();
        if sum_g2 <= 0.0 {
            break;
        }
        let mut step = alpha;
        let mut accepted = false;
        let mut xn = vec![0.0_f64; n];
        let mut yn = vec![0.0_f64; n];
        let mut an = action;
        for _ in 0..40 {
            let mut qn = 0.0_f64;
            for u in 0..n {
                xn[u] = x[u] - step * gx[u];
                qn += geo.vol[u] * xn[u] * xn[u];
                yn[u] = y[u] - step * gy[u];
            }
            let scale = if qn > 0.0 { (q_init / qn).sqrt() } else { 1.0 };
            for v in &mut xn {
                *v *= scale;
            }
            an = action_dec(&geo, &d_ext, s, &xn, &yn, x_ext, y_ext);
            if an <= action - 1.0e-4 * step * sum_g2
                || (step < 1.0e-4 && an <= action + 1.0e-11 * (1.0 + action.abs()))
            {
                accepted = true;
                break;
            }
            step *= 0.5;
            if step < 1.0e-14 {
                break;
            }
        }
        if !accepted {
            break;
        }
        prev_x.copy_from_slice(&x);
        prev_y.copy_from_slice(&y);
        prev_gx.copy_from_slice(&gx);
        prev_gy.copy_from_slice(&gy);
        x.copy_from_slice(&xn);
        y.copy_from_slice(&yn);
        action = an;
        gx.clear();
        gy.clear();
    }
    let density = wall_energy_density(&geo, &d_ext, &x, &y, x_ext, y_ext);
    let (_, _, grad_res, mu_q) = grad_dec(&geo, &d_ext, s, &x, &y, x_ext, y_ext);
    let q_final: f64 = (0..n).map(|u| geo.vol[u] * x[u] * x[u]).sum();
    Ok(Relaxed {
        geo,
        x,
        y,
        s3_dec: action,
        grad_res,
        density,
        mu_q,
        q_init,
        q_final,
    })
}
/// 3D 氣泡壁掃描：D6 與 Z3 網格（代表性強一級相變點 m_sigma=122 GeV, T_ref=40 GeV）。
pub fn bubble_wall_scan() -> SuiteResult<Vec<BubbleRow>> {
    let s = setup()?;
    let v_dim = s.profile.v_dim;
    let dirs5 = icosa_dirs().to_vec();
    let dirs3 = face_center_dirs(&dirs5);
    let dirs2 = edge_mid_dirs(&dirs5);
    let mut all = dirs5.clone();
    all.extend(dirs3.iter().copied());
    all.extend(dirs2.iter().copied());
    let mut rows = Vec::new();
    for mesh in ["D6", "D6_shift", "Z3"] {
        let geo = match mesh {
            "D6" => Geo::d6(R_CUT),
            "D6_shift" => {
                let dec = crate::suites::common::d6_geometry(R_CUT, [0.17, -0.23, 0.31]);
                Geo {
                    pos: dec.pos,
                    vol: dec.vol,
                    edges: dec.edges,
                    star1: dec.star1,
                    diag_sum: dec.diag_sum,
                }
            }
            _ => Geo::z3(R_CUT),
        };
        let rel = relax_mesh(geo, &s)?;
        let (cv5, m5) = orbit_wall_cv(&rel.geo, &rel.x, &rel.density, v_dim, &dirs5);
        let (cv3, m3) = orbit_wall_cv(&rel.geo, &rel.x, &rel.density, v_dim, &dirs3);
        let (cv2, m2) = orbit_wall_cv(&rel.geo, &rel.x, &rel.density, v_dim, &dirs2);
        let (cva, _) = orbit_wall_cv(&rel.geo, &rel.x, &rel.density, v_dim, &all);
        let mut v_in = 0.0;
        for u in 0..rel.geo.n() {
            if rel.x[u] > 0.5 * v_dim {
                v_in += rel.geo.vol[u];
            }
        }
        let r_eff = (3.0 * v_in / (4.0 * std::f64::consts::PI)).cbrt();
        rows.push(BubbleRow {
            mesh,
            v: rel.geo.n(),
            s3_dec_over_tn: rel.s3_dec,
            rel_to_1d: (rel.s3_dec - s.s3_1d) / s.s3_1d,
            grad_res: rel.grad_res,
            mu_q: rel.mu_q,
            q_init: rel.q_init,
            q_final: rel.q_final,
            r_eff,
            cv_5fold: cv5,
            cv_3fold: cv3,
            cv_2fold: cv2,
            cv_all: cva,
            mean_5fold: m5,
            mean_3fold: m3,
            mean_2fold: m2,
        });
    }
    Ok(rows)
}
/// 匯出 D6 氣泡壁 `.vtu`（欄位 h_field, s_field, wall_energy_density；欄位為無因次 h/T, s/T）。
pub fn export_d6_bubble_vtu(path: &Path) -> SuiteResult<()> {
    let s = setup()?;
    let geo = Geo::d6(R_CUT);
    let rel = relax_mesh(geo, &s)?;
    let n = rel.geo.n();
    let weights = vec![1.0_f64; n];
    let edge_u: Vec<u32> = rel.geo.edges.iter().map(|&(u, _)| u as u32).collect();
    let edge_v: Vec<u32> = rel.geo.edges.iter().map(|&(_, v)| v as u32).collect();
    let view = MeshView {
        coords_par: &rel.geo.pos,
        coords_perp: &rel.geo.pos,
        window_weight: &weights,
        star0: &rel.geo.vol,
        edge_u: &edge_u,
        edge_v: &edge_v,
        star1: &rel.geo.star1,
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| SuiteError::Numeric(format!("vtu dir: {e}")))?;
    }
    write_mesh_vtu(
        path,
        &view,
        &[
            ("h_field", &rel.x),
            ("s_field", &rel.y),
            ("wall_energy_density", &rel.density),
        ],
    )
    .map_err(|e| SuiteError::Numeric(format!("vtu: {e:?}")))?;
    Ok(())
}

fn dedup_dirs(mut dirs: Vec<[f64; 3]>) -> Vec<[f64; 3]> {
    let mut out: Vec<[f64; 3]> = Vec::new();
    for d in dirs.drain(..) {
        let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if n < 1.0e-12 {
            continue;
        }
        let u = [d[0] / n, d[1] / n, d[2] / n];
        if !out
            .iter()
            .any(|o| o[0] * u[0] + o[1] * u[1] + o[2] * u[2] > 0.999)
        {
            out.push(u);
        }
    }
    out
}
fn adj5(a: &[f64; 3], b: &[f64; 3]) -> bool {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] > 0.2
}
/// 3-fold 面心軸（20 方向）。
fn face_center_dirs(v: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for i in 0..v.len() {
        for j in (i + 1)..v.len() {
            if !adj5(&v[i], &v[j]) {
                continue;
            }
            for k in (j + 1)..v.len() {
                if adj5(&v[i], &v[k]) && adj5(&v[j], &v[k]) {
                    out.push([
                        v[i][0] + v[j][0] + v[k][0],
                        v[i][1] + v[j][1] + v[k][1],
                        v[i][2] + v[j][2] + v[k][2],
                    ]);
                }
            }
        }
    }
    dedup_dirs(out)
}
/// 2-fold 邊中點軸（30 方向）。
fn edge_mid_dirs(v: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    for i in 0..v.len() {
        for j in (i + 1)..v.len() {
            if adj5(&v[i], &v[j]) {
                out.push([v[i][0] + v[j][0], v[i][1] + v[j][1], v[i][2] + v[j][2]]);
            }
        }
    }
    dedup_dirs(out)
}
/// 3D 氣泡壁診斷列（盲審 M2 補測：跨軌道 CV／拉格朗日乘子 μ_Q）。
#[derive(Debug, Clone, PartialEq)]
pub struct BubbleDiagRow {
    pub mesh: &'static str,
    pub v: usize,
    pub s3_dec_over_t: f64,
    pub rel_to_1d: f64,
    pub grad_res: f64,
    pub mu_q: f64,
    pub q_init: f64,
    pub q_final: f64,
    pub r_eff: f64,
    pub cv_5fold: f64,
    pub cv_3fold: f64,
    pub cv_2fold: f64,
    pub cv_all: f64,
    pub mean_5fold: f64,
    pub mean_3fold: f64,
    pub mean_2fold: f64,
}

/// 3D 氣泡壁診斷：D6、D6（非原點相子偏移 [0.17,-0.23,0.31]）與 Z3 的正則度、μ_Q 與跨軌道球對稱度。
pub fn bubble_wall_diagnostics() -> SuiteResult<Vec<BubbleDiagRow>> {
    let rows = bubble_wall_scan()?;
    Ok(rows
        .into_iter()
        .map(|r| BubbleDiagRow {
            mesh: r.mesh,
            v: r.v,
            s3_dec_over_t: r.s3_dec_over_tn,
            rel_to_1d: r.rel_to_1d,
            grad_res: r.grad_res,
            mu_q: r.mu_q,
            q_init: r.q_init,
            q_final: r.q_final,
            r_eff: r.r_eff,
            cv_5fold: r.cv_5fold,
            cv_3fold: r.cv_3fold,
            cv_2fold: r.cv_2fold,
            cv_all: r.cv_all,
            mean_5fold: r.mean_5fold,
            mean_3fold: r.mean_3fold,
            mean_2fold: r.mean_2fold,
        })
        .collect())
}
