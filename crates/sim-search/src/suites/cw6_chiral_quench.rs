//! v0.7-W3 Zone B 牆 2：真 16V D6 雙牆 8V Wilson–Callias 零模非平衡 CP 淬火。
//!
//! 直接複用 `cw2_su2_monopole::relaxed_d6_monopole(1.0)`（實測 R_int=4.5、V=303，
//! 8V=2424、16V=4848），以 y=1.5、r_W=0.25 組裝 `H_L = [[W, D†], [D, -W]]`；
//! 右牆為嚴格鏡像 `H_R = X H_L X`（X 交換上下 4V 塊），零模 `|ψ0_R> = X|ψ0_L>`
//! 嚴格等譜且手性相反。反湯川對照利用 A-5 恆等式 `H_L(-y) = -X H_L(y) X = -H_R`。
//! 慣例：Σ = diag(+I_4V, -I_4V)（上塊 +1），χ_L/χ_R 為未除以 |c_w|² 的期望值，
//! χ_tot = χ_L + χ_R；核心／外殼機率為兩牆合計、每站 8 分量機率（r ≤ 1.5 為 core）。
use crate::suites::common::{SuiteError, SuiteResult};
use crate::suites::cw2_su2_monopole::relaxed_d6_monopole;
use crate::ComputeBackend;
use sim_fields::sparse::{lanczos_lowest_complex, ChebyshevPlanComplex, CsrComplex};

use super::cw6_chiral_quench_ops::{
    build_h, cadd, cmul, mirror_operator, negate_operator, swap_block, Triplet,
};

const Y_JR: f64 = 1.5;
const R_W: f64 = 0.25;
const R_INIT: f64 = 0.5;
const DELTA_R: f64 = 10.0;
const XI_W: f64 = 1.0;
const T_Q: f64 = 6.0;
const T_FINAL: f64 = 16.0;
const DT: f64 = 0.1;
const CORE_R: f64 = 1.5;
const GAMMA0: f64 = 0.8;
const TAU_Q: f64 = 2.0;
const POST_WINDOW: f64 = 4.0;

/// Table 3A 單列。
#[derive(Debug, Clone, PartialEq)]
pub struct Table3ARow {
    pub theta_cp: f64,
    pub norm_drift: f64,
    pub chi_tot_final: f64,
    pub chi_l_final: f64,
    pub chi_r_final: f64,
    pub p_l_final: f64,
    pub bulk_leakage: f64,
    pub pred_2lvl: f64,
    pub post_quench_drift: f64,
}

/// Table 3B 單列。
#[derive(Debug, Clone, PartialEq)]
pub struct Table3BRow {
    pub label: &'static str,
    pub tau_q: f64,
    pub gamma0: f64,
    pub chi_tot_final: f64,
    pub bulk_leakage: f64,
}

/// Table 4 摘要。
#[derive(Debug, Clone, PartialEq)]
pub struct Table4Summary {
    pub reversal_l2: f64,
    pub core_probability: f64,
    pub shell_probability: f64,
}

/// 零模求解結果。
#[derive(Debug, Clone)]
pub struct ZeroMode {
    pub e: f64,
    pub chirality: f64,
    pub residual: f64,
    pub r_rms: f64,
    pub psi: Vec<[f64; 2]>,
}

/// 雙牆系統（左右牆算符與共享鏡像零模）。
pub struct WallSystem {
    pub v: usize,
    pub n4: usize,
    pub u0: usize,
    pub points: Vec<[f64; 3]>,
    pub h_l: CsrComplex,
    pub h_r: CsrComplex,
    pub h_anti: CsrComplex,
    pub psi0_l: Vec<[f64; 2]>,
    pub psi0_r: Vec<[f64; 2]>,
    pub e0_l: f64,
    pub chi0_l: f64,
    pub chi0_r: f64,
    pub portal_weight: f64,
    pub residual_l: f64,
    pub r_rms_l: f64,
}

/// 淬火參數。
#[derive(Debug, Clone, Copy)]
pub struct QuenchParams {
    pub theta_cp: f64,
    pub tau_q: f64,
    pub gamma0: f64,
    pub t_q: f64,
    pub t_final: f64,
    pub dt: f64,
    pub anti_yukawa: bool,
}

impl Default for QuenchParams {
    fn default() -> Self {
        Self {
            theta_cp: std::f64::consts::FRAC_PI_2,
            tau_q: TAU_Q,
            gamma0: GAMMA0,
            t_q: T_Q,
            t_final: T_FINAL,
            dt: DT,
            anti_yukawa: false,
        }
    }
}

/// 淬火實測結果。
#[derive(Debug, Clone, PartialEq)]
pub struct QuenchResult {
    pub theta_cp: f64,
    pub tau_q: f64,
    pub gamma0: f64,
    pub norm_drift: f64,
    pub chi_tot_final: f64,
    pub chi_l_final: f64,
    pub chi_r_final: f64,
    pub p_l_final: f64,
    pub bulk_leakage: f64,
    pub pred_2lvl: f64,
    pub post_quench_drift: f64,
    pub core_probability: f64,
    pub shell_probability: f64,
    pub chi_proj_final: f64,
    pub chi_proj_window: f64,
}

impl QuenchResult {
    /// 零模投影手性 `χ_proj = χ0_L |<ψ0L|Ψ_L>|² + χ0_R |<ψ0R|Ψ_R>|²`，
    /// 回傳 `(T 時刻, T-4 窗口起點)`；投影子空間內兩零模等能，故除殘餘門戶
    /// γ(12)=2.26e-5 造成的 ~1e-4 微小轉動外精確凍結。
    pub fn zero_mode_projected_chiralities(&self) -> (f64, f64) {
        (self.chi_proj_final, self.chi_proj_window)
    }
}

fn csr_mul(a: &CsrComplex, b: &CsrComplex) -> SuiteResult<CsrComplex> {
    let n = a.nrows();
    if b.nrows() != n {
        return Err(SuiteError::Numeric("CSR dimension mismatch".into()));
    }
    let mut trips: Vec<Triplet> = Vec::new();
    let mut row = vec![[0.0_f64; 2]; n];
    let mut seen = vec![false; n];
    let mut touched: Vec<usize> = Vec::new();
    for i in 0..n {
        for p in a.row_ptr[i] as usize..a.row_ptr[i + 1] as usize {
            let k = a.col_idx[p] as usize;
            let av = a.val[p];
            for q in b.row_ptr[k] as usize..b.row_ptr[k + 1] as usize {
                let j = b.col_idx[q] as usize;
                if !seen[j] {
                    seen[j] = true;
                    touched.push(j);
                }
                row[j] = cadd(row[j], cmul(av, b.val[q]));
            }
        }
        for &j in &touched {
            let v = row[j];
            if v != [0.0, 0.0] {
                trips.push((i, j, v));
            }
            row[j] = [0.0, 0.0];
            seen[j] = false;
        }
        touched.clear();
    }
    CsrComplex::from_triplets(n, &trips).map_err(|e| SuiteError::Numeric(e.to_string()))
}

fn chirality_vec(psi: &[[f64; 2]], n4: usize) -> f64 {
    let mut chi = 0.0_f64;
    for (i, z) in psi.iter().enumerate() {
        let p = z[0] * z[0] + z[1] * z[1];
        if i < n4 {
            chi += p;
        } else {
            chi -= p;
        }
    }
    chi
}

fn radius_rms(psi: &[[f64; 2]], n4: usize, points: &[[f64; 3]]) -> f64 {
    let mut s = 0.0_f64;
    for (u, p) in points.iter().enumerate() {
        let mut prob = 0.0_f64;
        for z in 0..4 {
            let a = psi[4 * u + z];
            let b = psi[n4 + 4 * u + z];
            prob += a[0] * a[0] + a[1] * a[1] + b[0] * b[0] + b[1] * b[1];
        }
        s += prob * (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]);
    }
    s.sqrt()
}

/// 以 `H^2` 稀疏 block-Lanczos 取得最小 |E| 模（拓撲零模），再做 H Rayleigh 投影。
pub fn solve_zero_mode(
    backend: &ComputeBackend,
    h: &CsrComplex,
    n4: usize,
    points: &[[f64; 3]],
) -> SuiteResult<ZeroMode> {
    let n = h.nrows();
    if n != 2 * n4 {
        return Err(SuiteError::InvalidInput(
            "Callias dimension mismatch".into(),
        ));
    }
    let h2 = csr_mul(h, h)?;
    let k = 2usize;
    let (evals, vecs, _, _) =
        lanczos_lowest_complex(&h2, k, 2, 80, 1.0e-10, 300, backend.hermitian(), None)
            .map_err(|e| SuiteError::Eigensolver(e.to_string()))?;
    let mut best: Option<ZeroMode> = None;
    for i in 0..evals.len().min(k) {
        let mut psi = vecs[i * n..(i + 1) * n].to_vec();
        let norm2: f64 = psi.iter().map(|z| z[0] * z[0] + z[1] * z[1]).sum();
        if !norm2.is_finite() || norm2 <= 0.0 {
            continue;
        }
        let inv = 1.0 / norm2.sqrt();
        for z in &mut psi {
            z[0] *= inv;
            z[1] *= inv;
        }
        let mut hp = vec![[0.0_f64; 2]; n];
        h.spmv_complex(&psi, &mut hp)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        let mut e = 0.0_f64;
        for q in 0..n {
            let z = psi[q];
            e += z[0] * hp[q][0] + z[1] * hp[q][1];
        }
        let mut res2 = 0.0_f64;
        for q in 0..n {
            let r0 = hp[q][0] - e * psi[q][0];
            let r1 = hp[q][1] - e * psi[q][1];
            res2 += r0 * r0 + r1 * r1;
        }
        let cand = ZeroMode {
            e,
            chirality: chirality_vec(&psi, n4),
            residual: res2.sqrt(),
            r_rms: radius_rms(&psi, n4, points),
            psi,
        };
        let better = match &best {
            None => true,
            Some(b) => cand.e.abs() < b.e.abs(),
        };
        if better {
            best = Some(cand);
        }
    }
    match best {
        Some(z) => Ok(z),
        None => Err(SuiteError::Eigensolver(
            "no Callias zero-mode candidate".into(),
        )),
    }
}

/// 建立 8V Callias 鏡像雙牆系統。
pub fn build_wall_system() -> SuiteResult<WallSystem> {
    let backend = ComputeBackend::select();
    let relaxed = relaxed_d6_monopole(1.0);
    let n = relaxed.full.int_v.len();
    if n == 0 {
        return Err(SuiteError::Geometry("empty monopole interior".into()));
    }
    let points: Vec<[f64; 3]> = relaxed.full.points[..n].to_vec();
    let n4 = 4 * n;
    let n8 = 2 * n4;
    let mut u0 = 0usize;
    let mut rmin = f64::INFINITY;
    for (u, p) in points.iter().enumerate() {
        let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
        if r2 < rmin {
            rmin = r2;
            u0 = u;
        }
    }
    let h_l = build_h(&relaxed.full, &relaxed.phi, &relaxed.q, Y_JR, R_W)?;
    let h_r = mirror_operator(&h_l, n4)?;
    let h_anti = negate_operator(&h_r);
    let zm = solve_zero_mode(&backend, &h_l, n4, &points)?;
    let psi0_l = zm.psi.clone();
    let mut psi0_r = vec![[0.0_f64; 2]; n8];
    for i in 0..n8 {
        psi0_r[i] = psi0_l[swap_block(i, n4)];
    }
    let chi0_l = chirality_vec(&psi0_l, n4);
    let chi0_r = chirality_vec(&psi0_r, n4);
    let mut portal_weight = 0.0_f64;
    for z in 0..4 {
        let k = n4 + 4 * u0 + z;
        portal_weight += psi0_l[k][0] * psi0_l[k][0] + psi0_l[k][1] * psi0_l[k][1];
    }
    Ok(WallSystem {
        v: n,
        n4,
        u0,
        points,
        h_l,
        h_r,
        h_anti,
        psi0_l,
        psi0_r,
        e0_l: zm.e,
        chi0_l,
        chi0_r,
        portal_weight,
        residual_l: zm.residual,
        r_rms_l: zm.r_rms,
    })
}

/// `H_R` 與精確置換 `X H_L X` 的最大逐元素誤差。
pub fn mirror_operator_error(system: &WallSystem) -> f64 {
    let n = system.h_l.nrows();
    let mut max = 0.0_f64;
    let mut entries: Vec<(usize, [f64; 2])> = Vec::new();
    for i in 0..n {
        let mi = swap_block(i, system.n4);
        entries.clear();
        for p in system.h_l.row_ptr[mi] as usize..system.h_l.row_ptr[mi + 1] as usize {
            let j = swap_block(system.h_l.col_idx[p] as usize, system.n4);
            entries.push((j, system.h_l.val[p]));
        }
        entries.sort_unstable_by_key(|e| e.0);
        let start = system.h_r.row_ptr[i] as usize;
        let end = system.h_r.row_ptr[i + 1] as usize;
        if entries.len() != end - start {
            max = max.max(f64::INFINITY);
            continue;
        }
        for (k, &(j, v)) in entries.iter().enumerate() {
            let q = start + k;
            if system.h_r.col_idx[q] as usize != j {
                max = max.max(f64::INFINITY);
            } else {
                let w = system.h_r.val[q];
                max = max.max((v[0] - w[0]).abs().max((v[1] - w[1]).abs()));
            }
        }
    }
    max
}

fn gamma_at(t: f64, params: &QuenchParams) -> f64 {
    let rw = R_INIT + DELTA_R * 0.5 * (1.0 + ((t - params.t_q) / params.tau_q).tanh());
    params.gamma0 * (-rw / XI_W).exp()
}

struct EvoState {
    re_l: Vec<f64>,
    im_l: Vec<f64>,
    re_r: Vec<f64>,
    im_r: Vec<f64>,
}

fn portal_rotate(theta: f64, alpha: f64, st: &mut EvoState, n4: usize, u0: usize) {
    let (s, c) = (alpha.sin(), alpha.cos());
    let (stht, cth) = (theta.sin(), theta.cos());
    let q = [s * stht, -s * cth];
    let p = [-s * stht, -s * cth];
    for z in 0..4 {
        let il = n4 + 4 * u0 + z;
        let ir = 4 * u0 + z;
        let (xr, xi) = (st.re_l[il], st.im_l[il]);
        let (yr, yi) = (st.re_r[ir], st.im_r[ir]);
        let qy = [q[0] * yr - q[1] * yi, q[0] * yi + q[1] * yr];
        let px = [p[0] * xr - p[1] * xi, p[0] * xi + p[1] * xr];
        st.re_l[il] = c * xr + qy[0];
        st.im_l[il] = c * xi + qy[1];
        st.re_r[ir] = c * yr + px[0];
        st.im_r[ir] = c * yi + px[1];
    }
}

fn wall_stats(re: &[f64], im: &[f64], n4: usize) -> (f64, f64) {
    let (mut prob, mut chi) = (0.0_f64, 0.0_f64);
    for i in 0..re.len() {
        let p = re[i] * re[i] + im[i] * im[i];
        prob += p;
        if i < n4 {
            chi += p;
        } else {
            chi -= p;
        }
    }
    (prob, chi)
}

fn overlap_abs_sq(psi: &[[f64; 2]], re: &[f64], im: &[f64]) -> f64 {
    let (mut d0, mut d1) = (0.0_f64, 0.0_f64);
    for (i, z) in psi.iter().enumerate() {
        d0 += z[0] * re[i] + z[1] * im[i];
        d1 += z[0] * im[i] - z[1] * re[i];
    }
    d0 * d0 + d1 * d1
}

fn core_shell(points: &[[f64; 3]], n4: usize, st: &EvoState) -> (f64, f64) {
    let (mut core, mut shell) = (0.0_f64, 0.0_f64);
    for (u, p) in points.iter().enumerate() {
        let mut prob = 0.0_f64;
        for z in 0..4 {
            for (re, im) in [(&st.re_l, &st.im_l), (&st.re_r, &st.im_r)] {
                let a = 4 * u + z;
                let b = n4 + 4 * u + z;
                prob += re[a] * re[a] + im[a] * im[a] + re[b] * re[b] + im[b] * im[b];
            }
        }
        let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if r <= CORE_R {
            core += prob;
        } else {
            shell += prob;
        }
    }
    (core, shell)
}

fn evolve(
    params: &QuenchParams,
    system: &WallSystem,
    do_reverse: bool,
) -> SuiteResult<(QuenchResult, f64)> {
    if !params.dt.is_finite()
        || params.dt <= 0.0
        || !params.t_final.is_finite()
        || params.t_final <= 0.0
        || !params.tau_q.is_finite()
        || params.tau_q <= 0.0
        || !params.t_q.is_finite()
        || !params.gamma0.is_finite()
        || !params.theta_cp.is_finite()
    {
        return Err(SuiteError::InvalidInput("invalid quench parameters".into()));
    }
    let steps_f = (params.t_final / params.dt).round();
    if !steps_f.is_finite() || steps_f < 1.0 {
        return Err(SuiteError::InvalidInput("zero quench steps".into()));
    }
    let steps = steps_f as usize;
    let n4 = system.n4;
    let n8 = system.psi0_l.len();
    let h_r = if params.anti_yukawa {
        &system.h_anti
    } else {
        &system.h_r
    };
    let inv_s = std::f64::consts::FRAC_1_SQRT_2;
    let mut st = EvoState {
        re_l: vec![0.0_f64; n8],
        im_l: vec![0.0_f64; n8],
        re_r: vec![0.0_f64; n8],
        im_r: vec![0.0_f64; n8],
    };
    for i in 0..n8 {
        st.re_l[i] = system.psi0_l[i][0] * inv_s;
        st.im_l[i] = system.psi0_l[i][1] * inv_s;
        st.re_r[i] = system.psi0_r[i][0] * inv_s;
        st.im_r[i] = system.psi0_r[i][1] * inv_s;
    }
    let init = (
        st.re_l.clone(),
        st.im_l.clone(),
        st.re_r.clone(),
        st.im_r.clone(),
    );
    let plan_l = ChebyshevPlanComplex::new(&system.h_l, params.dt, None)
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let plan_r = ChebyshevPlanComplex::new(h_r, params.dt, None)
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let (mut ws_l, mut ws_r) = (plan_l.workspace(), plan_r.workspace());
    let window_steps = (POST_WINDOW / params.dt).round().max(0.0) as usize;
    let drift_index = steps.saturating_sub(window_steps);
    let mut chi_window: Option<f64> = None;
    let mut chi_proj_window = system.chi0_l * overlap_abs_sq(&system.psi0_l, &st.re_l, &st.im_l)
        + system.chi0_r * overlap_abs_sq(&system.psi0_r, &st.re_r, &st.im_r);
    let mut norm_drift = 0.0_f64;
    let mut phi_gamma = 0.0_f64;
    for n in 0..steps {
        let tm = (n as f64 + 0.5) * params.dt;
        let g = gamma_at(tm, params);
        phi_gamma += g * params.dt;
        let alpha = 0.5 * params.dt * g;
        portal_rotate(params.theta_cp, alpha, &mut st, n4, system.u0);
        plan_l
            .step(&mut st.re_l, &mut st.im_l, &mut ws_l)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        plan_r
            .step(&mut st.re_r, &mut st.im_r, &mut ws_r)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        portal_rotate(params.theta_cp, alpha, &mut st, n4, system.u0);
        let (pl, chl) = wall_stats(&st.re_l, &st.im_l, n4);
        let (pr, chr) = wall_stats(&st.re_r, &st.im_r, n4);
        norm_drift = norm_drift.max((pl + pr - 1.0).abs());
        if n + 1 == drift_index {
            chi_window = Some(chl + chr);
            let olw = overlap_abs_sq(&system.psi0_l, &st.re_l, &st.im_l);
            let orw = overlap_abs_sq(&system.psi0_r, &st.re_r, &st.im_r);
            chi_proj_window = system.chi0_l * olw + system.chi0_r * orw;
        }
    }
    let (p_l, chi_l) = wall_stats(&st.re_l, &st.im_l, n4);
    let (_, chi_r) = wall_stats(&st.re_r, &st.im_r, n4);
    let chi_tot = chi_l + chi_r;
    let post_quench_drift = match chi_window {
        Some(v) => (chi_tot - v).abs(),
        None => 0.0,
    };
    let phi_rot = 2.0 * system.portal_weight * phi_gamma;
    // 有號二能階預言：χ0_L < 0，故與實測同號；規格書 |<Σ>_L| 形式差一負號。
    let pred = system.chi0_l * params.theta_cp.sin() * phi_rot.sin();
    let ol = overlap_abs_sq(&system.psi0_l, &st.re_l, &st.im_l);
    let or = overlap_abs_sq(&system.psi0_r, &st.re_r, &st.im_r);
    let bulk_leakage = 1.0 - (ol + or);
    let chi_proj_final = system.chi0_l * ol + system.chi0_r * or;
    let (core, shell) = core_shell(&system.points, n4, &st);
    let result = QuenchResult {
        theta_cp: params.theta_cp,
        tau_q: params.tau_q,
        gamma0: params.gamma0,
        norm_drift,
        chi_tot_final: chi_tot,
        chi_l_final: chi_l,
        chi_r_final: chi_r,
        p_l_final: p_l,
        bulk_leakage,
        pred_2lvl: pred,
        post_quench_drift,
        core_probability: core,
        shell_probability: shell,
        chi_proj_final,
        chi_proj_window,
    };
    let mut reversal = 0.0_f64;
    if do_reverse {
        let rev_l = ChebyshevPlanComplex::new(&system.h_l, -params.dt, None)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        let rev_r = ChebyshevPlanComplex::new(h_r, -params.dt, None)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
        let (mut rw_l, mut rw_r) = (rev_l.workspace(), rev_r.workspace());
        for n in (0..steps).rev() {
            let tm = (n as f64 + 0.5) * params.dt;
            let g = gamma_at(tm, params);
            let alpha = -0.5 * params.dt * g;
            portal_rotate(params.theta_cp, alpha, &mut st, n4, system.u0);
            rev_l
                .step(&mut st.re_l, &mut st.im_l, &mut rw_l)
                .map_err(|e| SuiteError::Numeric(e.to_string()))?;
            rev_r
                .step(&mut st.re_r, &mut st.im_r, &mut rw_r)
                .map_err(|e| SuiteError::Numeric(e.to_string()))?;
            portal_rotate(params.theta_cp, alpha, &mut st, n4, system.u0);
        }
        let mut l2 = 0.0_f64;
        for i in 0..n8 {
            l2 += (st.re_l[i] - init.0[i]).powi(2)
                + (st.im_l[i] - init.1[i]).powi(2)
                + (st.re_r[i] - init.2[i]).powi(2)
                + (st.im_r[i] - init.3[i]).powi(2);
        }
        reversal = l2.sqrt();
    }
    Ok((result, reversal))
}

/// 單次淬火（不計算時間反演）。
pub fn run_quench(params: &QuenchParams, system: &WallSystem) -> SuiteResult<QuenchResult> {
    Ok(evolve(params, system, false)?.0)
}

/// 單次淬火 + 倒轉淬火時間反演 L2 誤差。
pub fn run_quench_with_reversal(
    params: &QuenchParams,
    system: &WallSystem,
) -> SuiteResult<(QuenchResult, f64)> {
    evolve(params, system, true)
}

/// Table 3A：CP 相位掃描。
pub fn table3a() -> SuiteResult<Vec<Table3ARow>> {
    let system = build_wall_system()?;
    let thetas = [
        0.0_f64,
        std::f64::consts::FRAC_PI_6,
        std::f64::consts::FRAC_PI_3,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
    ];
    let mut rows = Vec::with_capacity(thetas.len());
    for theta in thetas {
        let params = QuenchParams {
            theta_cp: theta,
            ..QuenchParams::default()
        };
        let r = run_quench(&params, &system)?;
        rows.push(Table3ARow {
            theta_cp: theta,
            norm_drift: r.norm_drift,
            chi_tot_final: r.chi_tot_final,
            chi_l_final: r.chi_l_final,
            chi_r_final: r.chi_r_final,
            p_l_final: r.p_l_final,
            bulk_leakage: r.bulk_leakage,
            pred_2lvl: r.pred_2lvl,
            post_quench_drift: r.post_quench_drift,
        });
    }
    Ok(rows)
}

/// Table 3B：淬火速率、強門戶與反湯川對照。
pub fn table3b() -> SuiteResult<Vec<Table3BRow>> {
    let system = build_wall_system()?;
    let mut rows = Vec::new();
    for tau in [0.2_f64, 0.8, 2.0, 5.0, 12.0] {
        let params = QuenchParams {
            tau_q: tau,
            ..QuenchParams::default()
        };
        let r = run_quench(&params, &system)?;
        rows.push(Table3BRow {
            label: "rate",
            tau_q: tau,
            gamma0: params.gamma0,
            chi_tot_final: r.chi_tot_final,
            bulk_leakage: r.bulk_leakage,
        });
    }
    for (label, params) in [
        (
            "strong_portal",
            QuenchParams {
                gamma0: 3.0,
                ..QuenchParams::default()
            },
        ),
        (
            "anti_yukawa",
            QuenchParams {
                anti_yukawa: true,
                ..QuenchParams::default()
            },
        ),
    ] {
        let r = run_quench(&params, &system)?;
        rows.push(Table3BRow {
            label,
            tau_q: params.tau_q,
            gamma0: params.gamma0,
            chi_tot_final: r.chi_tot_final,
            bulk_leakage: r.bulk_leakage,
        });
    }
    Ok(rows)
}

/// Table 4：時間反演鎖與終態核心／外殼機率（兩牆合計、所有 8 分量）。
pub fn table4() -> SuiteResult<Table4Summary> {
    let system = build_wall_system()?;
    let (res, reversal_l2) = run_quench_with_reversal(&QuenchParams::default(), &system)?;
    Ok(Table4Summary {
        reversal_l2,
        core_probability: res.core_probability,
        shell_probability: res.shell_probability,
    })
}
