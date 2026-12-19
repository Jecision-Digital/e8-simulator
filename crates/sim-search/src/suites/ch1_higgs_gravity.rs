//! H-1A：希格斯–重力玻色星（Higgs–gravity boson star）。
//!
//! 在 G-3 的 DEC 自重力星體（crate::cg3_self_gravity）上加入希格斯四次自交互
//! E_int = lambda_h Σ φ⁴ / v_tilde，並提供三張表所需的靜態星體與 Strang 呼吸模態。
//!
//! 靜態部分直接复用 P-1 的稀疏自洽求解器 solve_soliton_sparse（PCG 泊松＋Lanczos 基態）。
//! 時間演化使用對稱 Strang 分裂：
//!
//! 1. 半步非線性相位踢 exp(-i dt/2 [Φ + 2 lambda_h |φ|² / v])（以 PCG 重算 Φ）；
//! 2. 以 ChebyshevPlanReal 做完整 exp(-i dt K) 步；
//! 3. 再半步步相位踢（重算 Φ）。
//!
//! 其中 K 是 DEC 動能矩陣。H-1A 只處理 alpha_pn = 0 的動力學（ADM 共形反作用
//! 已由靜態求解器覆蓋），故 v_tilde = vol。

use std::time::Instant;

use sim_core::traits::SymmetricEigensolver;
use sim_fields::sparse::{bessel_j_all, pcg_solve_real, ChebyshevPlanReal, CsrReal};

use crate::cg3_self_gravity::{solve_soliton_sparse, Geo, Soliton};
use crate::suites::common::{SuiteError, SuiteResult};

/// H-1A 預設重力耦合。
pub const DEFAULT_G: f64 = 20.0;
/// H-1A 預設內域半徑。
pub const DEFAULT_R_INT: f64 = 9.0;
/// H-1A Table 2 的坍縮代表耦合 alpha_pn。
pub const DEFAULT_ALPHA_PN: f64 = 0.20;
/// H-1A 預設時間步長。
pub const DEFAULT_DT: f64 = 0.10;
/// H-1A 預設 Strang 步數。
pub const DEFAULT_STEPS: usize = 256;
/// 徑向擠壓比例（2%）。
pub const SQUEEZE_FRACTION: f64 = 0.02;
/// r_rms < 0.2 判為坍縮。
pub const COLLAPSED_R_RMS: f64 = 0.2;
/// r_rms > 1.5 判為被希格斯項救回。
pub const RESCUED_R_RMS: f64 = 1.5;

/// 希格斯–重力星體的三態分類（依觀測到的 r_rms）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarPhase {
    /// 相對論性坍縮：r_rms < 0.2。
    Collapsed,
    /// 介於坍縮與救回門檻之間的穩定星體。
    Stable,
    /// 四次自交互把星體撐回 r_rms > 1.5。
    Rescued,
}

impl StarPhase {
    /// 表格輸出用的短字串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Collapsed => "collapsed",
            Self::Stable => "stable",
            Self::Rescued => "rescued",
        }
    }
}

/// 依 r_rms 分類星體狀態。
pub fn classify_phase(r_rms: f64) -> StarPhase {
    if r_rms < COLLAPSED_R_RMS {
        StarPhase::Collapsed
    } else if r_rms > RESCUED_R_RMS {
        StarPhase::Rescued
    } else {
        StarPhase::Stable
    }
}

/// 一顆靜態 H-1A 星體（幾何＋收斂 Soliton＋建構/求解耗時）。
#[derive(Debug, Clone)]
pub struct StarRun {
    /// D6 幾何。
    pub geo: Geo,
    /// 收斂的靜態自洽解。
    pub sol: Soliton,
    /// 幾何建構耗時（秒）。
    pub t_geom_s: f64,
    /// 自洽求解耗時（秒）。
    pub t_solve_s: f64,
}

impl StarRun {
    /// 頂點數 V。
    pub fn vertices(&self) -> usize {
        self.geo.n()
    }
}

fn validate_positive_finite(value: f64, label: &str) -> SuiteResult<()> {
    if !value.is_finite() || value <= 0.0 {
        return Err(SuiteError::InvalidInput(format!(
            "{label} must be finite and > 0 (got {value})"
        )));
    }
    Ok(())
}

/// 建構 D6 幾何並求解一顆靜態 H-1A 星體。
///
/// lambda_h = 0 時退化為 G-3 的 SN/ADM 自洽解；lambda_h > 0 時
/// 對角項加入 2 lambda_h φ²/v_tilde，能量會計入 E_int。
pub fn run_star(
    r_int: f64,
    g_grav: f64,
    alpha_pn: f64,
    lambda_h: f64,
    seed: u64,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<StarRun> {
    validate_positive_finite(r_int, "r_int")?;
    validate_positive_finite(g_grav, "g_grav")?;
    if !alpha_pn.is_finite() || !lambda_h.is_finite() {
        return Err(SuiteError::InvalidInput(
            "alpha_pn and lambda_h must be finite".to_string(),
        ));
    }
    let geom_timer = Instant::now();
    let geo = Geo::d6(r_int + 3.0);
    let t_geom_s = geom_timer.elapsed().as_secs_f64();
    if geo.n() == 0 {
        return Err(SuiteError::Geometry(
            "D6 geometry has no interior vertices".to_string(),
        ));
    }
    let solve_timer = Instant::now();
    let sol = solve_soliton_sparse(&geo, g_grav, r_int, alpha_pn, lambda_h, seed, solver)?;
    let t_solve_s = solve_timer.elapsed().as_secs_f64();
    Ok(StarRun {
        geo,
        sol,
        t_geom_s,
        t_solve_s,
    })
}

/// 建構裸 DEC 動能矩陣 K（零位能）。
fn kinetic_csr(geo: &Geo) -> SuiteResult<CsrReal> {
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

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn norm(re: &[f64], im: &[f64]) -> f64 {
    re.iter()
        .zip(im.iter())
        .map(|(a, b)| a * a + b * b)
        .sum::<f64>()
        .sqrt()
}

fn radius_squared(pos: &[[f64; 3]]) -> Vec<f64> {
    pos.iter()
        .map(|p| p[0] * p[0] + p[1] * p[1] + p[2] * p[2])
        .collect()
}

fn rms_radius(re: &[f64], im: &[f64], r2: &[f64]) -> f64 {
    let norm2 = re
        .iter()
        .zip(im.iter())
        .map(|(a, b)| a * a + b * b)
        .sum::<f64>();
    if norm2 <= 0.0 {
        return 0.0;
    }
    let moment = re
        .iter()
        .zip(im.iter())
        .zip(r2.iter())
        .map(|((a, b), radius2)| (a * a + b * b) * radius2)
        .sum::<f64>();
    (moment / norm2).sqrt()
}

fn normalized_squeeze(phi: &[f64], r2: &[f64], kappa: f64) -> Vec<f64> {
    let mut out = phi
        .iter()
        .zip(r2.iter())
        .map(|(value, radius2)| value * (-kappa * radius2).exp())
        .collect::<Vec<_>>();
    let scale = dot(&out, &out).sqrt();
    if scale > 0.0 {
        for value in &mut out {
            *value /= scale;
        }
    }
    out
}

fn squeezed_state(
    phi: &[f64],
    pos: &[[f64; 3]],
    target_r_rms: f64,
) -> SuiteResult<(Vec<f64>, f64)> {
    if target_r_rms <= 0.0 || !target_r_rms.is_finite() {
        return Err(SuiteError::InvalidInput(
            "squeezed target r_rms must be finite and > 0".to_string(),
        ));
    }
    let r2 = radius_squared(pos);
    let zero = vec![0.0_f64; phi.len()];
    let rms_of = |kappa: f64| -> f64 {
        let state = normalized_squeeze(phi, &r2, kappa);
        rms_radius(&state, &zero, &r2)
    };
    let unsqueezed = rms_of(0.0);
    if target_r_rms >= unsqueezed {
        // 目標比原星體還大：不做壓縮，回傳原態。
        let mut state = phi.to_vec();
        let scale = dot(&state, &state).sqrt();
        if scale > 0.0 {
            for value in &mut state {
                *value /= scale;
            }
        }
        return Ok((state, unsqueezed));
    }
    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    while rms_of(hi) > target_r_rms && hi < 1.0e6 {
        hi *= 2.0;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if rms_of(mid) > target_r_rms {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let kappa = 0.5 * (lo + hi);
    let state = normalized_squeeze(phi, &r2, kappa);
    Ok((state, rms_of(kappa)))
}

struct PoissonContext<'a> {
    k_csr: &'a CsrReal,
    inv_sqrt_vol: &'a [f64],
    g_grav: f64,
    shell: f64,
}

impl PoissonContext<'_> {
    fn solve_potential(
        &self,
        prob: &[f64],
        y_poisson: &mut [f64],
        rhs: &mut [f64],
        potential: &mut [f64],
    ) -> SuiteResult<()> {
        let n = prob.len();
        for (i, &density) in prob.iter().enumerate() {
            rhs[i] = self.g_grav * density * self.inv_sqrt_vol[i];
        }
        pcg_solve_real(self.k_csr, rhs, y_poisson, 1.0e-13, 600)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        for (i, &solved) in y_poisson.iter().enumerate().take(n) {
            potential[i] = -solved * self.inv_sqrt_vol[i] - self.shell;
        }
        Ok(())
    }
}

/// 單步能量會計（DEC 動能＋牛頓位能＋希格斯四次項）。
#[derive(Debug, Clone, Copy)]
pub struct HiggsEnergy {
    /// 動能 T = <φ|K|φ>。
    pub t: f64,
    /// 位能 W = U/2 = 1/2 Σ Φ |φ|²。
    pub w: f64,
    /// 希格斯自交互能 E_int = lambda_h Σ |φ|⁴ / v。
    pub e_int: f64,
    /// E_tot = T + W + E_int。
    pub total: f64,
}

struct EnergyScratch {
    k_re: Vec<f64>,
    k_im: Vec<f64>,
}

impl EnergyScratch {
    fn new(n: usize) -> Self {
        Self {
            k_re: vec![0.0; n],
            k_im: vec![0.0; n],
        }
    }
}

fn measure_energy(
    k_csr: &CsrReal,
    vol: &[f64],
    potential: &[f64],
    re: &[f64],
    im: &[f64],
    lambda_h: f64,
    scratch: &mut EnergyScratch,
) -> SuiteResult<HiggsEnergy> {
    k_csr
        .spmv(re, &mut scratch.k_re)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    k_csr
        .spmv(im, &mut scratch.k_im)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let t = dot(re, &scratch.k_re) + dot(im, &scratch.k_im);
    let mut u = 0.0_f64;
    let mut e_int = 0.0_f64;
    for i in 0..re.len() {
        let density = re[i] * re[i] + im[i] * im[i];
        u += potential[i] * density;
        e_int += density * density / vol[i];
    }
    let e_int = lambda_h * e_int;
    let w = 0.5 * u;
    Ok(HiggsEnergy {
        t,
        w,
        e_int,
        total: t + w + e_int,
    })
}

/// 半步非線性相位踢：φ ← exp(-i dt/2 [Φ + 2 λ |φ|²/v]) φ。
///
/// 傳入的 dt 是完整 Strang 步長；函式內部乘 1/2。
fn half_phase_kick(
    re: &mut [f64],
    im: &mut [f64],
    potential: &[f64],
    vol: &[f64],
    lambda_h: f64,
    dt: f64,
) {
    let half = -0.5 * dt;
    for i in 0..re.len() {
        let density = re[i] * re[i] + im[i] * im[i];
        let angle = half * (potential[i] + 2.0 * lambda_h * density / vol[i]);
        let (sin, cos) = angle.sin_cos();
        let (a, b) = (re[i], im[i]);
        re[i] = cos * a - sin * b;
        im[i] = sin * a + cos * b;
    }
}

/// Strang 呼吸模態的參數。
#[derive(Debug, Clone, Copy)]
pub struct BreathingConfig {
    /// 重力耦合 g。
    pub g_grav: f64,
    /// 內域半徑 R_int。
    pub r_int: f64,
    /// 希格斯四次耦合 λ_h。
    pub lambda_h: f64,
    /// 完整 Strang 步長。
    pub dt: f64,
    /// 步數 Nt。
    pub steps: usize,
    /// 初始徑向擠壓比例（0.02 = 2%）。
    pub squeeze_fraction: f64,
    /// 初始擾動種子。
    pub seed: u64,
}

impl Default for BreathingConfig {
    fn default() -> Self {
        Self {
            g_grav: DEFAULT_G,
            r_int: DEFAULT_R_INT,
            lambda_h: 0.0,
            dt: DEFAULT_DT,
            steps: DEFAULT_STEPS,
            squeeze_fraction: SQUEEZE_FRACTION,
            seed: 0xC1_0003,
        }
    }
}

/// Strang 呼吸模態的完整輸出。
#[derive(Debug, Clone)]
pub struct BreathingRun {
    /// 頂點數 V。
    pub vertices: usize,
    /// 初始（擠壓後）r_rms。
    pub initial_r_rms: f64,
    /// 時間序列（含 t=0，長度 steps+1）。
    pub times: Vec<f64>,
    /// r_rms(t) 時間序列。
    pub r_rms: Vec<f64>,
    /// 最大 |N(t)-N(0)|/N(0)。
    pub norm_drift: f64,
    /// 最大 |E(t)-E(0)|/|E(0)|。
    pub energy_drift_rel: f64,
    /// 零填充 DFT 的呼吸峰值角頻率。
    pub omega_breath: f64,
    /// ChebyshevPlanReal 實際使用的階數 M。
    pub cheb_order_m: usize,
    /// 以 Gershgorin 區間＋Bessel 截斷估計的參考階數。
    pub gersh_order_ref: usize,
    /// Chebyshev plan 建構耗時（秒）。
    pub t_plan_s: f64,
    /// Strang 傳播迴圈耗時（秒）。
    pub t_prop_s: f64,
    /// 靜態自洽求解耗時（秒）。
    pub t_solve_s: f64,
    /// 傳播期間 r_rms 最小值。
    pub r_rms_min: f64,
    /// 傳播期間 r_rms 最大值。
    pub r_rms_max: f64,
    /// 最終機率密度 |φ|²（未除 vol）。
    pub final_prob: Vec<f64>,
    /// 最終牛頓位能 Φ。
    pub final_potential: Vec<f64>,
}

/// 由 r_rms(t) 找呼吸模態的 FFT 峰值角頻率。
///
/// 先去均值，再以 16 倍零填充的離散 Fourier 變換找 k >= 1 的最大振幅；
/// 回傳 omega = 2π k / (M dt)。這裡刻意不套 Hann 窗：Table 3 的 25.6 時間單位
/// 只涵蓋約 1.1 個呼吸週期，窗函式的主瓣會把峰值系統性拉低。資料少於 4 點或
/// 時間跨度非正時回傳 0。
pub fn breathing_frequency(times: &[f64], r_rms: &[f64]) -> f64 {
    let n = times.len().min(r_rms.len());
    if n < 4 {
        return 0.0;
    }
    let span = times[n - 1] - times[0];
    if !span.is_finite() || span <= 0.0 {
        return 0.0;
    }
    let dt = span / (n - 1) as f64;
    let mean = r_rms[..n].iter().sum::<f64>() / n as f64;
    let m = (n * 16).max(1024).next_power_of_two();
    let mut best_k = 1usize;
    let mut best_mag = 0.0_f64;
    for k in 1..m / 2 {
        let mut acc_re = 0.0_f64;
        let mut acc_im = 0.0_f64;
        for (j, &value) in r_rms[..n].iter().enumerate() {
            let phase = -2.0 * std::f64::consts::PI * k as f64 * j as f64 / m as f64;
            let (sin, cos) = phase.sin_cos();
            let centered = value - mean;
            acc_re += centered * cos;
            acc_im += centered * sin;
        }
        let magnitude = acc_re * acc_re + acc_im * acc_im;
        if magnitude > best_mag {
            best_mag = magnitude;
            best_k = k;
        }
    }
    best_k as f64 * 2.0 * std::f64::consts::PI / (m as f64 * dt)
}

/// 執行 2% 徑向擠壓後的 Strang 呼吸模態。
///
/// geo 必須是 Geo::d6(r_int + 3.0)；動力學固定 alpha_pn = 0，因為
/// H-1A Table 3 的共形反作用掃描由靜態求解器負責。時間積分為
/// 半步相位踢（PCG 重算 Φ）＋完整 Chebyshev K 步＋半步相位踢。
pub fn run_breathing(
    geo: &Geo,
    config: &BreathingConfig,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<BreathingRun> {
    validate_positive_finite(config.r_int, "r_int")?;
    validate_positive_finite(config.g_grav, "g_grav")?;
    validate_positive_finite(config.dt, "dt")?;
    if !config.lambda_h.is_finite() {
        return Err(SuiteError::InvalidInput(
            "lambda_h must be finite".to_string(),
        ));
    }
    if config.steps == 0 {
        return Err(SuiteError::InvalidInput(
            "steps must be at least 1".to_string(),
        ));
    }
    if !(0.0..1.0).contains(&config.squeeze_fraction) {
        return Err(SuiteError::InvalidInput(
            "squeeze_fraction must be in [0, 1)".to_string(),
        ));
    }
    let n = geo.n();
    if n == 0 {
        return Err(SuiteError::Geometry(
            "breathing run requires a non-empty geometry".to_string(),
        ));
    }

    let solve_timer = Instant::now();
    let sol = solve_soliton_sparse(
        geo,
        config.g_grav,
        config.r_int,
        0.0,
        config.lambda_h,
        config.seed,
        solver,
    )?;
    let t_solve_s = solve_timer.elapsed().as_secs_f64();

    let target = (1.0 - config.squeeze_fraction) * sol.r_rms;
    let (mut re, initial_r_rms) = squeezed_state(&sol.phi, &geo.pos, target)?;
    let mut im = vec![0.0_f64; n];

    let k_csr = kinetic_csr(geo)?;
    let inv_sqrt_vol = geo
        .vol
        .iter()
        .map(|vol| 1.0 / vol.sqrt())
        .collect::<Vec<_>>();
    let ctx = PoissonContext {
        k_csr: &k_csr,
        inv_sqrt_vol: &inv_sqrt_vol,
        g_grav: config.g_grav,
        shell: config.g_grav / (4.0 * std::f64::consts::PI * config.r_int),
    };

    let mut y_poisson = vec![0.0_f64; n];
    let mut rhs = vec![0.0_f64; n];
    let mut potential = vec![0.0_f64; n];
    let mut prob = vec![0.0_f64; n];
    for i in 0..n {
        prob[i] = re[i] * re[i] + im[i] * im[i];
    }
    ctx.solve_potential(&prob, &mut y_poisson, &mut rhs, &mut potential)?;

    let plan_timer = Instant::now();
    let plan = ChebyshevPlanReal::new(&k_csr, config.dt, None)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let t_plan_s = plan_timer.elapsed().as_secs_f64();
    let mut workspace = plan.workspace();
    let cheb_order_m = plan.order();
    let (gersh_lo, gersh_hi) = k_csr.gershgorin_bounds();
    let beta_ref = 0.5 * (gersh_hi - gersh_lo) * config.dt.abs();
    let gersh_order_ref = bessel_j_all(beta_ref, 1.0e-15).len().saturating_sub(1);

    let r2 = radius_squared(&geo.pos);
    let mut scratch = EnergyScratch::new(n);
    let norm0 = norm(&re, &im);
    let energy0 = measure_energy(
        &k_csr,
        &geo.vol,
        &potential,
        &re,
        &im,
        config.lambda_h,
        &mut scratch,
    )?;
    let mut norm_drift = 0.0_f64;
    let mut energy_drift_rel = 0.0_f64;
    let mut r_rms_min = f64::INFINITY;
    let mut r_rms_max = 0.0_f64;
    let mut times = Vec::with_capacity(config.steps + 1);
    let mut r_rms_series = Vec::with_capacity(config.steps + 1);

    let propagate_timer = Instant::now();
    for step in 0..=config.steps {
        let radius = rms_radius(&re, &im, &r2);
        r_rms_min = r_rms_min.min(radius);
        r_rms_max = r_rms_max.max(radius);
        times.push(step as f64 * config.dt);
        r_rms_series.push(radius);

        let current_norm = norm(&re, &im);
        norm_drift = norm_drift.max((current_norm - norm0).abs() / norm0);
        let energy = measure_energy(
            &k_csr,
            &geo.vol,
            &potential,
            &re,
            &im,
            config.lambda_h,
            &mut scratch,
        )?;
        let scale = if energy0.total.abs() > 0.0 {
            energy0.total.abs()
        } else {
            1.0
        };
        energy_drift_rel = energy_drift_rel.max((energy.total - energy0.total).abs() / scale);

        if step == config.steps {
            break;
        }
        half_phase_kick(
            &mut re,
            &mut im,
            &potential,
            &geo.vol,
            config.lambda_h,
            config.dt,
        );
        plan.step(&mut re, &mut im, &mut workspace)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        for i in 0..n {
            prob[i] = re[i] * re[i] + im[i] * im[i];
        }
        ctx.solve_potential(&prob, &mut y_poisson, &mut rhs, &mut potential)?;
        half_phase_kick(
            &mut re,
            &mut im,
            &potential,
            &geo.vol,
            config.lambda_h,
            config.dt,
        );
    }
    let t_prop_s = propagate_timer.elapsed().as_secs_f64();

    let final_prob = re
        .iter()
        .zip(im.iter())
        .map(|(a, b)| a * a + b * b)
        .collect::<Vec<_>>();
    let omega_breath = breathing_frequency(&times, &r_rms_series);
    Ok(BreathingRun {
        vertices: n,
        initial_r_rms,
        times,
        r_rms: r_rms_series,
        norm_drift,
        energy_drift_rel,
        omega_breath,
        cheb_order_m,
        gersh_order_ref,
        t_plan_s,
        t_prop_s,
        t_solve_s,
        r_rms_min,
        r_rms_max,
        final_prob,
        final_potential: potential,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cg3_self_gravity::{decompose_k, solve_soliton};
    use sim_geom::eigensolver::PureRustSymmetricEigensolver;

    fn max_abs_diff(a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0_f64, f64::max)
    }

    #[test]
    fn sparse_soliton_matches_dense_g3() {
        let geo = Geo::d6(10.5); // R_int = 7.5
        let solver = PureRustSymmetricEigensolver::new();
        let eig = decompose_k(&geo, &solver).expect("K eigensolve");
        for alpha in [0.0_f64, 0.05] {
            let dense =
                solve_soliton(&geo, &eig, 20.0, 7.5, alpha, 0xC3_0001).expect("dense soliton");
            let sparse = solve_soliton_sparse(&geo, 20.0, 7.5, alpha, 0.0, 0xC3_0001, &solver)
                .expect("sparse soliton");
            let phi_diff = max_abs_diff(&dense.phi, &sparse.phi);
            let potential_diff = max_abs_diff(&dense.potential, &sparse.potential);
            let h_diff = max_abs_diff(&dense.h, &sparse.h);
            println!("alpha={alpha}: phi={phi_diff:e} potential={potential_diff:e} H={h_diff:e}");
            assert!(phi_diff < 1.0e-10, "alpha={alpha}: phi diff {phi_diff:e}");
            assert!(
                potential_diff < 1.0e-10,
                "alpha={alpha}: potential diff {potential_diff:e}"
            );
            assert!(h_diff < 1.0e-10, "alpha={alpha}: H diff {h_diff:e}");
            for (label, dense_value, sparse_value) in [
                ("e0", dense.e0, sparse.e0),
                ("t", dense.t, sparse.t),
                ("u", dense.u, sparse.u),
                ("w", dense.w, sparse.w),
                ("etot", dense.etot, sparse.etot),
                ("virial", dense.virial, sparse.virial),
                ("r_rms", dense.r_rms, sparse.r_rms),
                ("max_psi_c", dense.max_psi_c, sparse.max_psi_c),
            ] {
                let diff = (dense_value - sparse_value).abs();
                assert!(diff < 1.0e-10, "alpha={alpha}: {label} diff {diff:e}");
            }
        }
    }

    #[test]
    fn higgs_quartic_rescues_relativity_collapse() {
        let solver = PureRustSymmetricEigensolver::new();
        let collapsed = run_star(9.0, 20.0, 0.20, 0.0, 0xC1_0002, &solver).expect("collapsed");
        let rescued = run_star(9.0, 20.0, 0.20, 20.0, 0xC1_0002, &solver).expect("rescued");
        println!(
            "lambda=0: r_rms={:.6} max_psi_c={:.6}; lambda=20: r_rms={:.6} max_psi_c={:.6}",
            collapsed.sol.r_rms, collapsed.sol.max_psi_c, rescued.sol.r_rms, rescued.sol.max_psi_c
        );
        assert!(
            collapsed.sol.r_rms < 0.2,
            "lambda=0 should collapse, r_rms={}",
            collapsed.sol.r_rms
        );
        assert!(
            rescued.sol.r_rms > 1.5,
            "lambda=20 should rescue, r_rms={}",
            rescued.sol.r_rms
        );
        assert_eq!(classify_phase(collapsed.sol.r_rms), StarPhase::Collapsed);
        assert_eq!(classify_phase(rescued.sol.r_rms), StarPhase::Rescued);
    }

    #[test]
    fn breathing_mode_conserves_norm_and_energy() {
        let geo = Geo::d6(12.0); // R_int = 9.0
        let solver = PureRustSymmetricEigensolver::new();
        let run = run_breathing(
            &geo,
            &BreathingConfig {
                steps: 32,
                ..BreathingConfig::default()
            },
            &solver,
        )
        .expect("breathing run");
        println!(
            "steps=32 norm_drift={:.3e} energy_drift_rel={:.3e} cheb_order_M={} gersh_order_ref={}",
            run.norm_drift, run.energy_drift_rel, run.cheb_order_m, run.gersh_order_ref
        );
        assert!(run.norm_drift < 1.0e-12, "norm drift {}", run.norm_drift);
        assert!(
            run.energy_drift_rel < 1.0e-4,
            "energy drift {}",
            run.energy_drift_rel
        );
        assert!((run.initial_r_rms - 0.98 * 4.206_357).abs() < 1.0e-2);
    }
}
