//! v0.7-W3 Wall 1B：真實 3D D6 雙牆拉普拉斯腔 × 內稟 D6 Regge 複形聯立鬆弛。
//!（主模組 [`super::cw6_double_wall_regge`] 的 Model 1A 共用常數與 radion/穿隧輔助函式。）
use super::cw6_double_wall_regge::{
    dot, radion_grad, radion_root, regge_params, to_suite, Table2Row, LAMBDA0_D6, LAMBDA_W, R0,
    R_BOX_D6, R_INT_D6, T0, XI_W,
};
use crate::suites::common::{SuiteError, SuiteResult};
use crate::ComputeBackend;
use sim_geom::lattice::{build_full_dec_complex, generate_e8_h3_lattice};
use sim_geom::regge::{evaluate_action, evaluate_action_and_gradient, SimplicialComplex};
use std::f64::consts::PI;

/// D6 單牆腔體（球腔內域頂點上的 DEC 純量 Laplacian K）。
#[derive(Debug, Clone)]
pub struct D6Cavity {
    /// 單牆內域頂點數 V_w。
    pub n: usize,
    k: Vec<f64>,
    u0: usize,
    u1: usize,
    single_z: f64,
}

/// 建立 D6 球腔單牆 Laplacian（`r_int` 內域、`0.80` 相子權重、`c_perp=0`）。
pub fn build_d6_double_wall_cavity(
    backend: &ComputeBackend,
    r_box: f64,
    r_int: f64,
) -> SuiteResult<D6Cavity> {
    if !r_box.is_finite() || !r_int.is_finite() || r_box <= 0.0 || r_int <= 0.0 || r_box <= r_int {
        return Err(SuiteError::InvalidInput(
            "cavity requires 0 < r_int < r_box".to_string(),
        ));
    }
    let points = generate_e8_h3_lattice(r_box, 0.80, [0.0; 3])
        .into_iter()
        .map(|s| s.par)
        .collect::<Vec<[f64; 3]>>();
    let full = build_full_dec_complex(points, r_int);
    let n = full.int_v.len();
    if n < 2 {
        return Err(SuiteError::Geometry(
            "cavity needs >= 2 interior vertices".to_string(),
        ));
    }
    let mut k = vec![0.0_f64; n * n];
    for u in 0..n {
        k[u * n + u] = full.diag_sum[u] / full.star0[u];
    }
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        if u < n && v < n {
            let off = -full.star1[eid] / (full.star0[u] * full.star0[v]).sqrt();
            k[u * n + v] = off;
            k[v * n + u] = off;
        }
    }
    let u0 = (0..n)
        .min_by(|&a, &b| {
            let (pa, pb) = (full.points[full.int_v[a]], full.points[full.int_v[b]]);
            let (ra, rb) = (
                pa[0] * pa[0] + pa[1] * pa[1] + pa[2] * pa[2],
                pb[0] * pb[0] + pb[1] * pb[1] + pb[2] * pb[2],
            );
            ra.total_cmp(&rb)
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
    let solver = backend.symmetric();
    let (evals, _) = solver
        .solve_real_symmetric(n, &k)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let ground = evals.first().copied().unwrap_or(0.0);
    let single_z = evals
        .iter()
        .map(|x| (-(x - ground) / LAMBDA_W).exp())
        .sum::<f64>();
    Ok(D6Cavity {
        n,
        k,
        u0,
        u1,
        single_z,
    })
}

/// 雙牆 H 基態輸出。
#[derive(Debug, Clone, Copy)]
pub struct D6CavityState {
    pub energy: f64,
    pub p_l: f64,
    pub z_harm: f64,
    pub hf_dr: f64,
}

/// 建立並對角化 2n×2n 雙牆 H（經 `backend.hermitian()`），回傳基態與精確 HF 導數。
pub fn d6_cavity_state(
    cavity: &D6Cavity,
    backend: &ComputeBackend,
    dv: f64,
    r: f64,
    phi: f64,
) -> SuiteResult<D6CavityState> {
    if !r.is_finite() || r <= 0.0 || !dv.is_finite() || !phi.is_finite() {
        return Err(SuiteError::InvalidInput(
            "cavity state needs finite parameters and r > 0".to_string(),
        ));
    }
    let (n, dim, t) = (cavity.n, 2 * cavity.n, T0 * (-r / XI_W).exp());
    let mut matrix = vec![[0.0_f64; 2]; dim * dim];
    for i in 0..n {
        for j in 0..n {
            let entry = [cavity.k[i * n + j], 0.0];
            matrix[i * dim + j] = entry;
            matrix[(n + i) * dim + n + j] = entry;
        }
    }
    for i in 0..n {
        matrix[i * dim + i][0] += dv;
    }
    let (u0, u1) = (cavity.u0, cavity.u1);
    let off0 = [-t, 0.0];
    matrix[u0 * dim + n + u0] = off0;
    matrix[(n + u0) * dim + u0] = off0;
    let phase = [phi.cos(), phi.sin()];
    let off1 = [-t * phase[0], -t * phase[1]];
    matrix[u1 * dim + n + u1] = off1;
    matrix[(n + u1) * dim + u1] = [off1[0], -off1[1]];
    let (evals, vecs) = backend
        .hermitian()
        .solve_complex_hermitian(dim, &matrix)
        .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let Some(&ground) = evals.first() else {
        return Err(SuiteError::Eigensolver("empty spectrum".to_string()));
    };
    let z_harm = evals
        .iter()
        .map(|x| (-(x - ground) / LAMBDA_W).exp())
        .sum::<f64>();
    let mut p_l = 0.0_f64;
    for a in vecs.iter().take(n) {
        p_l += a[0] * a[0] + a[1] * a[1];
    }
    let (l0, r0, l1, r1) = (vecs[u0], vecs[n + u0], vecs[u1], vecs[n + u1]);
    let re0 = l0[0] * r0[0] + l0[1] * r0[1];
    let cl = [l1[0], -l1[1]];
    let (prod_re, prod_im) = (cl[0] * r1[0] - cl[1] * r1[1], cl[0] * r1[1] + cl[1] * r1[0]);
    let re1 = phase[0] * prod_re - phase[1] * prod_im;
    let hf_dr = (t / XI_W) * 2.0 * (re0 + re1);
    Ok(D6CavityState {
        energy: ground,
        p_l,
        z_harm,
        hf_dr,
    })
}

#[derive(Clone)]
struct ReggeRef {
    lam: f64,
    x: Vec<f64>,
    h: Vec<f64>,
}

fn regge_eval(
    complex: &SimplicialComplex,
    flat: &[f64],
    deep: &[usize],
    lam: f64,
    x: &[f64],
) -> SuiteResult<(f64, Vec<f64>)> {
    let mut sigma = flat.to_vec();
    for (slot, &edge) in deep.iter().enumerate() {
        sigma[edge] = x[slot];
    }
    let (evaluation, gradient) =
        evaluate_action_and_gradient(complex, &sigma, &regge_params(lam)).map_err(to_suite)?;
    let g = deep
        .iter()
        .map(|&edge| gradient[edge])
        .collect::<Vec<f64>>();
    Ok((evaluation.total, g))
}

/// 全記憶 BFGS（暖啟動逆 Hessian `h0`），Armijo 回溯含數值雜訊容忍。
fn bfgs_d6(
    complex: &SimplicialComplex,
    flat: &[f64],
    deep: &[usize],
    lam: f64,
    x0: Vec<f64>,
    h0: Vec<f64>,
    gtol: f64,
) -> SuiteResult<ReggeRef> {
    let n = x0.len();
    let (mut x, mut h) = (x0, h0);
    let (mut fv, mut g) = regge_eval(complex, flat, deep, lam, &x)?;
    let mut gmax = g.iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
    let mut it = 0usize;
    while it < 900 && gmax > gtol {
        let mut d = vec![0.0_f64; n];
        for (i, di) in d.iter_mut().enumerate() {
            let row = &h[i * n..(i + 1) * n];
            *di = -row.iter().zip(&g).map(|(a, b)| a * b).sum::<f64>();
        }
        let mut dg = dot(&d, &g);
        if dg >= 0.0 || !dg.is_finite() {
            h.fill(0.0);
            for i in 0..n {
                h[i * n + i] = 1.0;
            }
            d = g.iter().map(|v| -v).collect();
            dg = dot(&d, &g);
        }
        let (mut step, mut accepted) = (1.0_f64, false);
        let (mut xn, mut fn_new, mut gn) = (Vec::new(), 0.0_f64, Vec::new());
        for _ in 0..60 {
            let xt: Vec<f64> = x.iter().zip(&d).map(|(a, b)| a + step * b).collect();
            if xt.iter().any(|v| !v.is_finite() || v.abs() > 20.0) {
                step *= 0.5;
                continue;
            }
            if let Ok((ft, gt)) = regge_eval(complex, flat, deep, lam, &xt) {
                if ft <= fv + 1.0e-4 * step * dg + 1.0e-13 * (1.0 + fv.abs()) {
                    xn = xt;
                    fn_new = ft;
                    gn = gt;
                    accepted = true;
                    break;
                }
            }
            step *= 0.5;
        }
        if !accepted {
            break;
        }
        let s: Vec<f64> = xn.iter().zip(&x).map(|(a, b)| a - b).collect();
        let y: Vec<f64> = gn.iter().zip(&g).map(|(a, b)| a - b).collect();
        let sy = dot(&s, &y);
        if sy > 1.0e-30 {
            let mut hy = vec![0.0_f64; n];
            for (i, hyi) in hy.iter_mut().enumerate() {
                let row = &h[i * n..(i + 1) * n];
                *hyi = row.iter().zip(&y).map(|(a, b)| a * b).sum();
            }
            let coeff = (sy + dot(&y, &hy)) / (sy * sy);
            for i in 0..n {
                let (hyi, si) = (hy[i], s[i]);
                let row = &mut h[i * n..(i + 1) * n];
                for (j, value) in row.iter_mut().enumerate() {
                    *value += coeff * si * s[j] - (hyi * s[j] + si * hy[j]) / sy;
                }
            }
        }
        x = xn;
        fv = fn_new;
        g = gn;
        it += 1;
        gmax = g.iter().map(|v| v.abs()).fold(0.0_f64, f64::max);
    }
    let _ = fv;
    let _ = gmax;
    Ok(ReggeRef { lam, x, h })
}

struct ReggeMetrics {
    v_tot: f64,
    r_bar_l: f64,
    eps_rms: f64,
    grad_sigma_max: f64,
}
struct D6Regge {
    complex: SimplicialComplex,
    flat: Vec<f64>,
    deep: Vec<usize>,
    flat_volume: f64,
    refs: Vec<ReggeRef>,
}

impl D6Regge {
    fn new() -> SuiteResult<Self> {
        let complex = SimplicialComplex::from_d6(5.4, [0.0, 0.0, 0.0])
            .map_err(|e| SuiteError::Geometry(e.to_string()))?;
        let flat = complex.flat_sigma();
        let deep = (0..complex.edges.len())
            .filter(|&e| complex.is_deep_interior_edge[e])
            .collect::<Vec<usize>>();
        if deep.is_empty() {
            return Err(SuiteError::Geometry("no deep interior edges".to_string()));
        }
        let flat_volume = evaluate_action(&complex, &flat, &regge_params(LAMBDA0_D6))
            .map_err(to_suite)?
            .total_volume;
        let n_deep = deep.len();
        let x_flat = deep.iter().map(|&e| flat[e]).collect::<Vec<f64>>();
        let mut h_ident = vec![0.0_f64; n_deep * n_deep];
        for i in 0..n_deep {
            h_ident[i * n_deep + i] = 1.0;
        }
        let base2 = bfgs_d6(&complex, &flat, &deep, LAMBDA0_D6, x_flat, h_ident, 1.0e-10)?;
        let base_hi = bfgs_d6(
            &complex,
            &flat,
            &deep,
            LAMBDA0_D6 + 0.8,
            base2.x.clone(),
            base2.h.clone(),
            1.0e-10,
        )?;
        let base_lo = bfgs_d6(
            &complex,
            &flat,
            &deep,
            LAMBDA0_D6 - 0.8,
            base2.x.clone(),
            base2.h.clone(),
            1.0e-10,
        )?;
        Ok(Self {
            complex,
            flat,
            deep,
            flat_volume,
            refs: vec![base_lo, base2, base_hi],
        })
    }
    fn inner(&self, lam: f64) -> SuiteResult<ReggeRef> {
        let nearest = self
            .refs
            .iter()
            .min_by(|a, b| (a.lam - lam).abs().total_cmp(&(b.lam - lam).abs()))
            .ok_or_else(|| SuiteError::Numeric("no D6 Regge reference".to_string()))?;
        if (nearest.lam - lam).abs() < 1.0e-14 {
            return Ok(nearest.clone());
        }
        bfgs_d6(
            &self.complex,
            &self.flat,
            &self.deep,
            lam,
            nearest.x.clone(),
            nearest.h.clone(),
            1.0e-10,
        )
    }
    fn sigma_of(&self, x: &[f64]) -> Vec<f64> {
        let mut sigma = self.flat.clone();
        for (slot, &edge) in self.deep.iter().enumerate() {
            sigma[edge] = x[slot];
        }
        sigma
    }
    fn volume(&self, x: &[f64], lam: f64) -> SuiteResult<f64> {
        let sigma = self.sigma_of(x);
        Ok(evaluate_action(&self.complex, &sigma, &regge_params(lam))
            .map_err(to_suite)?
            .total_volume)
    }
    fn metrics(&self, x: &[f64], lam: f64) -> SuiteResult<ReggeMetrics> {
        let sigma = self.sigma_of(x);
        let (evaluation, gradient) =
            evaluate_action_and_gradient(&self.complex, &sigma, &regge_params(lam))
                .map_err(to_suite)?;
        let (mut weighted, mut sum_eps2, mut n_int) = (0.0_f64, 0.0_f64, 0usize);
        for (edge, &interior) in self.complex.is_interior_edge.iter().enumerate() {
            if interior {
                let deficit = evaluation.deficits[edge];
                weighted += sigma[edge].exp() * deficit;
                sum_eps2 += deficit * deficit;
                n_int += 1;
            }
        }
        let v_tot = evaluation.total_volume;
        let r_bar_l = if v_tot > 0.0 { weighted / v_tot } else { 0.0 };
        let eps_rms = if n_int > 0 {
            (sum_eps2 / n_int as f64).sqrt()
        } else {
            0.0
        };
        let grad_sigma_max = self
            .deep
            .iter()
            .map(|&e| gradient[e].abs())
            .fold(0.0_f64, f64::max);
        Ok(ReggeMetrics {
            v_tot,
            r_bar_l,
            eps_rms,
            grad_sigma_max,
        })
    }
}

struct RowEval {
    gr: f64,
    state: D6CavityState,
    sol: ReggeRef,
    lambda_eff: f64,
}
struct D6Problem<'a> {
    backend: &'a ComputeBackend,
    cavity: &'a D6Cavity,
    regge: &'a D6Regge,
}

impl D6Problem<'_> {
    fn eval_r(&self, dv: f64, phi: f64, r: f64) -> SuiteResult<RowEval> {
        let state_a = d6_cavity_state(self.cavity, self.backend, dv, r, phi)?;
        let state_b = d6_cavity_state(self.cavity, self.backend, 0.0, r, phi)?;
        let lambda_eff = LAMBDA0_D6 + state_a.energy - state_b.energy;
        let d_dele = state_a.hf_dr - state_b.hf_dr;
        let sol = self.regge.inner(lambda_eff)?;
        let v_tot = self.regge.volume(&sol.x, lambda_eff)?;
        let gr = v_tot * d_dele + radion_grad(r);
        Ok(RowEval {
            gr,
            state: state_a,
            sol,
            lambda_eff,
        })
    }
    /// 割線法＋括號保護解 `grad_R(R)=0`（R>0）。
    fn solve_r(&self, dv: f64, phi: f64) -> SuiteResult<(f64, RowEval)> {
        let tol = 1.0e-10_f64;
        let (x0, x1) = (R0, 4.0_f64);
        let e0 = self.eval_r(dv, phi, x0)?;
        if e0.gr.abs() < tol {
            return Ok((x0, e0));
        }
        let e1 = self.eval_r(dv, phi, x1)?;
        if e1.gr.abs() < tol {
            return Ok((x1, e1));
        }
        let (mut a, mut b) = if e0.gr < 0.0 { (x0, x1) } else { (x1, x0) };
        if (e0.gr > 0.0) == (e1.gr > 0.0) {
            let xa = 8.0_f64;
            let ea = self.eval_r(dv, phi, xa)?;
            if ea.gr.abs() < tol {
                return Ok((xa, ea));
            }
            if (ea.gr > 0.0) == (e0.gr > 0.0) {
                return Err(SuiteError::Numeric(
                    "failed to bracket outer R stationary point".to_string(),
                ));
            }
            if ea.gr < 0.0 {
                a = xa;
            } else {
                b = xa;
            }
        }
        let (mut x_prev, mut g_prev, mut x_curr, mut g_curr) = (x0, e0.gr, x1, e1.gr);
        for _ in 0..40 {
            let denom = g_curr - g_prev;
            let mut r = if denom.abs() > 1.0e-30 {
                x_curr - g_curr * (x_curr - x_prev) / denom
            } else {
                0.5 * (a + b)
            };
            let (lo, hi) = (a.min(b), a.max(b));
            if r <= lo + 1.0e-14 || r >= hi - 1.0e-14 {
                r = 0.5 * (a + b);
            }
            let ev = self.eval_r(dv, phi, r)?;
            if ev.gr.abs() < tol || (b - a).abs() < 1.0e-11 {
                return Ok((r, ev));
            }
            if ev.gr < 0.0 {
                a = r;
            } else {
                b = r;
            }
            x_prev = x_curr;
            g_prev = g_curr;
            x_curr = r;
            g_curr = ev.gr;
        }
        Err(SuiteError::Numeric(
            "outer R secant did not converge".to_string(),
        ))
    }
}

/// Table 2：Model 1B 12 列（`bare` 3 列 ＋ `dw` 9 列），預設腔體 `r_box=5.5, r_int=2.9`。
pub fn table2(backend: &ComputeBackend) -> SuiteResult<Vec<Table2Row>> {
    table2_with_radii(backend, R_BOX_D6, R_INT_D6)
}

/// Table 2 自訂腔體半徑版本（鎖用較小腔體加速；物理定義與 [`table2`] 相同）。
pub fn table2_with_radii(
    backend: &ComputeBackend,
    r_box: f64,
    r_int: f64,
) -> SuiteResult<Vec<Table2Row>> {
    let cavity = build_d6_double_wall_cavity(backend, r_box, r_int)?;
    let regge = D6Regge::new()?;
    let problem = D6Problem {
        backend,
        cavity: &cavity,
        regge: &regge,
    };
    let (r_rad, z_ref) = (
        radion_root(),
        d6_cavity_state(&cavity, backend, 0.0, R0, 0.0)?.z_harm,
    );
    let mut rows: Vec<Table2Row> = Vec::new();
    for dv in [-0.8_f64, 0.0, 0.8] {
        let lam = LAMBDA0_D6 + dv;
        let sol = regge.inner(lam)?;
        let m = regge.metrics(&sol.x, lam)?;
        rows.push(Table2Row {
            mode: "bare",
            dv,
            phi_ab: 0.0,
            r_w_star: r_rad,
            p_l_gs: 1.0,
            z_harm: cavity.single_z,
            z_shift_pct: 0.0,
            v_ratio: m.v_tot / regge.flat_volume,
            r_bar_l: m.r_bar_l,
            eps_rms: m.eps_rms,
            eta_resp: 1.0,
            grad_norm: m.grad_sigma_max.max(radion_grad(r_rad).abs()),
        });
    }
    for dv in [-0.8_f64, 0.0, 0.8] {
        for phi in [0.0_f64, 0.5 * PI, PI] {
            let (r_w_star, ev) = if dv == 0.0 {
                let state = d6_cavity_state(&cavity, backend, 0.0, r_rad, phi)?;
                (
                    r_rad,
                    RowEval {
                        gr: radion_grad(r_rad),
                        state,
                        sol: regge.inner(LAMBDA0_D6)?,
                        lambda_eff: LAMBDA0_D6,
                    },
                )
            } else {
                problem.solve_r(dv, phi)?
            };
            let m = regge.metrics(&ev.sol.x, ev.lambda_eff)?;
            let z_shift_pct = 100.0 * (ev.state.z_harm - z_ref) / z_ref;
            rows.push(Table2Row {
                mode: "dw",
                dv,
                phi_ab: phi,
                r_w_star,
                p_l_gs: ev.state.p_l,
                z_harm: ev.state.z_harm,
                z_shift_pct,
                v_ratio: m.v_tot / regge.flat_volume,
                r_bar_l: m.r_bar_l,
                eps_rms: m.eps_rms,
                eta_resp: 0.0,
                grad_norm: m.grad_sigma_max.max(ev.gr.abs()),
            });
        }
    }
    let ref_rbar = rows
        .iter()
        .find(|r| r.mode == "dw" && r.dv.abs() < 1.0e-12 && r.phi_ab.abs() < 1.0e-12)
        .map(|r| r.r_bar_l)
        .unwrap_or(0.0);
    let bare_rbars: Vec<(f64, f64)> = rows
        .iter()
        .filter(|r| r.mode == "bare")
        .map(|r| (r.dv, r.r_bar_l))
        .collect();
    for row in rows.iter_mut() {
        if row.mode == "bare" {
            row.eta_resp = 1.0;
            continue;
        }
        let bare = bare_rbars
            .iter()
            .find(|(dv, _)| (dv - row.dv).abs() < 1.0e-12)
            .map(|(_, v)| *v)
            .unwrap_or(ref_rbar);
        let denom = bare - ref_rbar;
        row.eta_resp = if denom.abs() < 1.0e-12 {
            row.p_l_gs
        } else {
            (row.r_bar_l - ref_rbar) / denom
        };
    }
    Ok(rows)
}
