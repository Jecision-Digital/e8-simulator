//! S-1：Chebyshev 8-cycle 呼吸譜、窄頻共振驅動、V=7039 光錐各向異性/時間反演。
//!
//! Table 1/2 重用 ch1_higgs_gravity 的靜態星體與 Strang/Chebyshev 約定；
//! Table 3 使用裸 DEC 動能矩陣的 Chebyshev 傳播。

use std::f64::consts::PI;
use std::time::Instant;

use rayon::prelude::*;
use sim_core::traits::SymmetricEigensolver;
use sim_fields::sparse::{pcg_solve_real, ChebyshevPlanReal, CsrReal};

use crate::cg3_self_gravity::Geo;
use crate::ch1_higgs_gravity::{run_breathing, run_star, BreathingConfig};
use crate::suites::common::{SuiteError, SuiteResult};

/// Table 1/2 的 D6 內域半徑。
pub const R_INT: f64 = 9.0;
/// Table 1/2 的重力耦合。
pub const G_GRAV: f64 = 20.0;
/// Table 1/2 的徑向擠壓。
pub const SQUEEZE: f64 = 0.02;
/// Table 1 的完整步數。
pub const NT_BREATH: usize = 1920;
/// Table 2 的完整步數。
pub const NT_DRIVE: usize = 1600;
/// Table 1/2 的步長。
pub const DT: f64 = 0.10;
/// Table 3 的步數。
pub const NT_LIGHTCONE: usize = 128;
/// Table 3 的步長。
pub const DT_LIGHTCONE: f64 = 0.05;
/// Table 3 的探針半徑。
pub const PROBE_RADIUS: f64 = 5.0;
/// Table 2 的驅動振幅。
pub const DRIVE_AMPLITUDE: f64 = 1.0e-4;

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

// ---------------------------------------------------------------------------
// FFT helpers
// ---------------------------------------------------------------------------

fn fft_in_place(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    if n <= 1 {
        return;
    }
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2usize;
    while len <= n {
        let angle = -2.0 * PI / len as f64;
        let (step_sin, step_cos) = angle.sin_cos();
        for start in (0..n).step_by(len) {
            let mut wr = 1.0_f64;
            let mut wi = 0.0_f64;
            for k in 0..len / 2 {
                let i = start + k;
                let j = i + len / 2;
                let tr = wr * re[j] - wi * im[j];
                let ti = wr * im[j] + wi * re[j];
                re[j] = re[i] - tr;
                im[j] = im[i] - ti;
                re[i] += tr;
                im[i] += ti;
                let next_wr = wr * step_cos - wi * step_sin;
                wi = wr * step_sin + wi * step_cos;
                wr = next_wr;
            }
        }
        len <<= 1;
    }
}

/// Hann 窗 + 16x 零填充 DFT 峰值，含拋物線內插。
pub fn hann_fft_peak(times: &[f64], values: &[f64], dt: f64) -> f64 {
    let n = times.len().min(values.len());
    if n < 4 || !dt.is_finite() || dt <= 0.0 {
        return 0.0;
    }
    let mean = values[..n].iter().sum::<f64>() / n as f64;
    let m = (n * 16).max(1024).next_power_of_two();
    let mut re = vec![0.0_f64; m];
    let mut im = vec![0.0_f64; m];
    for (j, value) in values[..n].iter().enumerate() {
        let window = 0.5 - 0.5 * (2.0 * PI * j as f64 / (n - 1) as f64).cos();
        re[j] = (value - mean) * window;
    }
    fft_in_place(&mut re, &mut im);
    let power = |k: usize| re[k] * re[k] + im[k] * im[k];
    let mut best_k = 1usize;
    let mut best = power(1);
    for k in 2..m / 2 {
        let value = power(k);
        if value > best {
            best = value;
            best_k = k;
        }
    }
    let mut delta = 0.0_f64;
    if best_k > 1 && best_k + 1 < m / 2 {
        let left = power(best_k - 1);
        let center = power(best_k);
        let right = power(best_k + 1);
        let denom = left - 2.0 * center + right;
        if denom.abs() > 1.0e-300 {
            delta = 0.5 * (left - right) / denom;
            delta = delta.clamp(-0.5, 0.5);
        }
    }
    (best_k as f64 + delta) * 2.0 * PI / (m as f64 * dt)
}

/// 由相鄰谷值週期估計角頻率；谷值不足時退回 FFT。
pub fn valley_frequency(times: &[f64], values: &[f64]) -> f64 {
    let n = times.len().min(values.len());
    if n < 5 {
        return 0.0;
    }
    let mean = values[..n].iter().sum::<f64>() / n as f64;
    let mut valleys = Vec::new();
    for i in 1..n - 1 {
        if values[i] < values[i - 1] && values[i] <= values[i + 1] && values[i] < mean {
            let denom = values[i - 1] - 2.0 * values[i] + values[i + 1];
            let offset = if denom.abs() > 1.0e-300 {
                0.5 * (values[i - 1] - values[i + 1]) / denom
            } else {
                0.0
            };
            let offset = offset.clamp(-0.5, 0.5);
            valleys.push(0.5 * (times[i - 1] + times[i + 1]) + offset * (times[i] - times[i - 1]));
        }
    }
    if valleys.len() < 2 {
        let dt = (times[n - 1] - times[0]) / (n - 1) as f64;
        return hann_fft_peak(times, values, dt);
    }
    let mut sum = 0.0_f64;
    for pair in valleys.windows(2) {
        sum += pair[1] - pair[0];
    }
    let period = sum / (valleys.len() - 1) as f64;
    if period > 0.0 {
        2.0 * PI / period
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// Table 1
// ---------------------------------------------------------------------------

/// Table 1 的單列。
#[derive(Debug, Clone, Copy)]
pub struct BreathingSpectrumRow {
    /// lambda_h。
    pub lambda_h: f64,
    /// 傳播耗時（秒）。
    pub t_prop_s: f64,
    /// 最大 norm 漂移。
    pub norm_drift: f64,
    /// 最大能量相對漂移。
    pub energy_drift_rel: f64,
    /// Hann + 16x zero-pad + parabolic omega。
    pub omega_fft: f64,
    /// 谷值週期 omega。
    pub omega_valley: f64,
    /// 相對 lambda=0 的 FFT 位移百分比。
    pub shift_pct_vs_0: f64,
}

/// 以 rayon 平行跑 Table 1 的 lambda 掃描。
pub fn breathing_spectrum(
    geo: &Geo,
    lambdas: &[f64],
    steps: usize,
    dt: f64,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<Vec<BreathingSpectrumRow>> {
    let mut rows = lambdas
        .par_iter()
        .map(|&lambda_h| {
            let config = BreathingConfig {
                lambda_h,
                steps,
                dt,
                ..BreathingConfig::default()
            };
            let run = run_breathing(geo, &config, solver)?;
            let omega_fft = hann_fft_peak(&run.times, &run.r_rms, dt);
            let omega_valley = valley_frequency(&run.times, &run.r_rms);
            Ok(BreathingSpectrumRow {
                lambda_h,
                t_prop_s: run.t_prop_s,
                norm_drift: run.norm_drift,
                energy_drift_rel: run.energy_drift_rel,
                omega_fft,
                omega_valley,
                shift_pct_vs_0: 0.0,
            })
        })
        .collect::<Vec<SuiteResult<_>>>()
        .into_iter()
        .collect::<SuiteResult<Vec<_>>>()?;
    let omega0 = rows
        .iter()
        .find(|row| row.lambda_h.abs() < 1.0e-15)
        .map(|row| row.omega_fft)
        .unwrap_or(rows.first().map(|row| row.omega_fft).unwrap_or(0.0));
    if omega0.abs() > 0.0 {
        for row in &mut rows {
            row.shift_pct_vs_0 = 100.0 * (row.omega_fft - omega0) / omega0;
        }
    }
    Ok(rows)
}

// ---------------------------------------------------------------------------
// Table 2
// ---------------------------------------------------------------------------

struct StaticStar {
    lambda_h: f64,
    phi: Vec<f64>,
    potential: Vec<f64>,
    r_rms: f64,
}

/// Table 2 的原始列。
#[derive(Debug, Clone, Copy)]
pub struct DriveRow {
    /// lambda_h。
    pub lambda_h: f64,
    /// 驅動角頻率。
    pub omega_d: f64,
    /// max |r_rms(t)-r_rms(0)|。
    pub max_dr_rms: f64,
    /// RMS of r_rms(t)-r_rms(0)。
    pub rms_dr_rms: f64,
    /// max |E(t)-E(0)|。
    pub delta_e_max: f64,
    /// max_dr_rms / max_dr_rms(omega=0.20)。
    pub gain_vs_offres: f64,
}

/// Table 2 的共振摘要。
#[derive(Debug, Clone, Copy)]
pub struct ResonanceSummary {
    /// lambda_h。
    pub lambda_h: f64,
    /// 拋物線內插的峰值 omega。
    pub omega_peak: f64,
    /// FWHM。
    pub fwhm: f64,
    /// Q_eff = omega_peak / FWHM。
    pub q_eff: f64,
    /// 相對 lambda=0 峰值的藍移。
    pub blue_shift_vs_0: f64,
}

/// Table 2 的完整輸出。
#[derive(Debug, Clone)]
pub struct DriveScan {
    /// 22 列。
    pub rows: Vec<DriveRow>,
    /// 每個 lambda 的共振摘要。
    pub summary: Vec<ResonanceSummary>,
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

fn field_energy(
    k_csr: &CsrReal,
    geo: &Geo,
    potential: &[f64],
    re: &[f64],
    im: &[f64],
    lambda_h: f64,
    scratch: &mut EnergyScratch,
) -> SuiteResult<f64> {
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
        e_int += density * density / geo.vol[i];
    }
    Ok(t + 0.5 * u + lambda_h * e_int)
}

fn driven_pair(
    geo: &Geo,
    k_csr: &CsrReal,
    star: &StaticStar,
    omega_d: f64,
    steps: usize,
    dt: f64,
    amplitude: f64,
) -> SuiteResult<(f64, f64, f64)> {
    let n = geo.n();
    let r2 = radius_squared(&geo.pos);
    let inv_sqrt_vol = geo
        .vol
        .iter()
        .map(|vol| 1.0 / vol.sqrt())
        .collect::<Vec<_>>();
    let shell = G_GRAV / (4.0 * PI * R_INT);
    let mut re = star.phi.clone();
    let mut im = vec![0.0_f64; n];
    let mut potential = star.potential.clone();
    let plan = ChebyshevPlanReal::new(k_csr, dt, None)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let mut workspace = plan.workspace();
    let mut y_poisson = vec![0.0_f64; n];
    let mut rhs = vec![0.0_f64; n];
    let mut scratch = EnergyScratch::new(n);
    let r0 = star.r_rms;
    let mut max_dr = 0.0_f64;
    let mut sum_dr2 = 0.0_f64;
    let mut e0 = 0.0_f64;
    let mut delta_e_max = 0.0_f64;
    for step in 0..=steps {
        let radius = rms_radius(&re, &im, &r2);
        let dr = radius - r0;
        max_dr = max_dr.max(dr.abs());
        sum_dr2 += dr * dr;
        let energy = field_energy(
            k_csr,
            geo,
            &potential,
            &re,
            &im,
            star.lambda_h,
            &mut scratch,
        )?;
        if step == 0 {
            e0 = energy;
        } else {
            delta_e_max = delta_e_max.max((energy - e0).abs());
        }
        if step == steps {
            break;
        }
        let t = step as f64 * dt;
        let half = -0.5 * dt;
        for i in 0..n {
            let density = re[i] * re[i] + im[i] * im[i];
            let angle = half
                * (potential[i]
                    + 2.0 * star.lambda_h * density / geo.vol[i]
                    + amplitude * r2[i] * (omega_d * t).sin());
            let (sin, cos) = angle.sin_cos();
            let (a, b) = (re[i], im[i]);
            re[i] = cos * a - sin * b;
            im[i] = sin * a + cos * b;
        }
        plan.step(&mut re, &mut im, &mut workspace)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        for i in 0..n {
            rhs[i] = G_GRAV * (re[i] * re[i] + im[i] * im[i]) * inv_sqrt_vol[i];
        }
        pcg_solve_real(k_csr, &rhs, &mut y_poisson, 1.0e-13, 600)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        for i in 0..n {
            potential[i] = -y_poisson[i] * inv_sqrt_vol[i] - shell;
        }
        let t2 = (step + 1) as f64 * dt;
        for i in 0..n {
            let density = re[i] * re[i] + im[i] * im[i];
            let angle = half
                * (potential[i]
                    + 2.0 * star.lambda_h * density / geo.vol[i]
                    + amplitude * r2[i] * (omega_d * t2).sin());
            let (sin, cos) = angle.sin_cos();
            let (a, b) = (re[i], im[i]);
            re[i] = cos * a - sin * b;
            im[i] = sin * a + cos * b;
        }
    }
    let rms_dr = (sum_dr2 / (steps + 1) as f64).sqrt();
    Ok((max_dr, rms_dr, delta_e_max))
}

fn parabolic_peak(x: &[f64], y: &[f64]) -> f64 {
    if x.len() < 3 {
        return x.first().copied().unwrap_or(0.0);
    }
    let mut peak = 1usize;
    for i in 1..x.len() - 1 {
        if y[i] > y[peak] {
            peak = i;
        }
    }
    if peak == 0 || peak + 1 >= x.len() {
        return x[peak];
    }
    let denom = y[peak - 1] - 2.0 * y[peak] + y[peak + 1];
    if denom.abs() <= 1.0e-300 {
        return x[peak];
    }
    let offset = 0.5 * (y[peak - 1] - y[peak + 1]) / denom;
    x[peak] + offset.clamp(-0.5, 0.5) * (x[peak] - x[peak - 1])
}

fn interpolate_crossing(x0: f64, y0: f64, x1: f64, y1: f64, target: f64) -> f64 {
    let denom = y1 - y0;
    if denom.abs() <= 1.0e-300 {
        0.5 * (x0 + x1)
    } else {
        x0 + (target - y0) * (x1 - x0) / denom
    }
}

/// 以 rayon 平行跑 22 個 (lambda, omega) 驅動對，並計算 FWHM/Q/藍移。
pub fn drive_scan(
    geo: &Geo,
    lambdas: &[f64],
    omegas: &[f64],
    steps: usize,
    dt: f64,
    amplitude: f64,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<DriveScan> {
    let mut stars = Vec::new();
    for &lambda_h in lambdas {
        let run = run_star(R_INT, G_GRAV, 0.0, lambda_h, 0xC1_0003, solver)?;
        stars.push(StaticStar {
            lambda_h,
            phi: run.sol.phi.clone(),
            potential: run.sol.potential.clone(),
            r_rms: run.sol.r_rms,
        });
    }
    let zeros = vec![0.0_f64; geo.n()];
    let k_csr = CsrReal::from_dec_scalar(
        &geo.vol,
        &geo.diag_sum,
        &geo.edges,
        &geo.star1,
        &zeros,
        None,
    )
    .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let mut jobs = Vec::new();
    for star in &stars {
        for &omega_d in omegas {
            jobs.push((star.lambda_h, omega_d));
        }
    }
    let mut rows = jobs
        .par_iter()
        .map(|&(lambda_h, omega_d)| {
            let star = stars
                .iter()
                .find(|candidate| (candidate.lambda_h - lambda_h).abs() < 1.0e-15)
                .ok_or_else(|| SuiteError::InvalidInput("missing static star".to_string()))?;
            let (max_dr, rms_dr, delta_e) =
                driven_pair(geo, &k_csr, star, omega_d, steps, dt, amplitude)?;
            Ok(DriveRow {
                lambda_h,
                omega_d,
                max_dr_rms: max_dr,
                rms_dr_rms: rms_dr,
                delta_e_max: delta_e,
                gain_vs_offres: 0.0,
            })
        })
        .collect::<Vec<SuiteResult<_>>>()
        .into_iter()
        .collect::<SuiteResult<Vec<_>>>()?;
    for index in 0..rows.len() {
        let lambda_h = rows[index].lambda_h;
        let offres = rows
            .iter()
            .find(|candidate| {
                (candidate.lambda_h - lambda_h).abs() < 1.0e-15
                    && (candidate.omega_d - 0.20).abs() < 1.0e-15
            })
            .map(|candidate| candidate.max_dr_rms)
            .unwrap_or(0.0);
        rows[index].gain_vs_offres = if offres > 0.0 {
            rows[index].max_dr_rms / offres
        } else {
            0.0
        };
    }
    let mut summary = Vec::new();
    for &lambda_h in lambdas {
        let mut curve = rows
            .iter()
            .filter(|row| (row.lambda_h - lambda_h).abs() < 1.0e-15)
            .map(|row| (row.omega_d, row.max_dr_rms))
            .collect::<Vec<_>>();
        curve.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(core::cmp::Ordering::Equal));
        let x = curve.iter().map(|pair| pair.0).collect::<Vec<_>>();
        let y = curve.iter().map(|pair| pair.1).collect::<Vec<_>>();
        let omega_peak = parabolic_peak(&x, &y);
        let peak_value = y.iter().cloned().fold(0.0_f64, f64::max);
        let half = 0.5 * peak_value;
        let mut left = *x.first().unwrap_or(&0.0);
        let mut right = *x.last().unwrap_or(&0.0);
        for pair in curve.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            if y0 < half && y1 >= half {
                left = interpolate_crossing(x0, y0, x1, y1, half);
            }
            if y0 >= half && y1 < half {
                right = interpolate_crossing(x0, y0, x1, y1, half);
            }
        }
        let fwhm = right - left;
        let q_eff = if fwhm > 0.0 { omega_peak / fwhm } else { 0.0 };
        summary.push(ResonanceSummary {
            lambda_h,
            omega_peak,
            fwhm,
            q_eff,
            blue_shift_vs_0: 0.0,
        });
    }
    let base = summary
        .iter()
        .find(|row| row.lambda_h.abs() < 1.0e-15)
        .map(|row| row.omega_peak)
        .unwrap_or(0.0);
    for row in &mut summary {
        row.blue_shift_vs_0 = row.omega_peak - base;
    }
    Ok(DriveScan { rows, summary })
}

// ---------------------------------------------------------------------------
// Table 3
// ---------------------------------------------------------------------------

/// Table 3 的單列。
#[derive(Debug, Clone)]
pub struct LightConeRow {
    /// 網格名稱。
    pub grid: &'static str,
    /// 頂點數。
    pub vertices: usize,
    /// 128 步前向傳播耗時。
    pub t_prop_s: f64,
    /// 最大 norm 漂移。
    pub norm_drift: f64,
    /// 時間反演 L2 誤差。
    pub time_reversal_l2_err: f64,
    /// 由 r=3,5,7,9 峰值時間最小平方擬合的速度。
    pub vg: f64,
    /// 軸向 vs 對角方向的相對差。
    pub aniso_axis_vs_diag: f64,
    /// 14 個方向 bin 的 CV。
    pub aniso_cv: f64,
    /// r=5 探針的載波 FFT。
    pub omega_carrier: f64,
    /// r=3,5,7,9 的峰值時間。
    pub t_peaks: [f64; 4],
    /// step 64 的機率密度 |psi|^2/vol。
    pub step64_prob: Vec<f64>,
    /// step 64 的 psi_real。
    pub step64_real: Vec<f64>,
}

const AXES: [[f64; 3]; 6] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 0.0, -1.0],
];

const DIAGONALS: [[f64; 3]; 8] = [
    [
        0.577_350_269_189_625_8,
        0.577_350_269_189_625_8,
        0.577_350_269_189_625_8,
    ],
    [
        0.577_350_269_189_625_8,
        0.577_350_269_189_625_8,
        -0.577_350_269_189_625_8,
    ],
    [
        0.577_350_269_189_625_8,
        -0.577_350_269_189_625_8,
        0.577_350_269_189_625_8,
    ],
    [
        0.577_350_269_189_625_8,
        -0.577_350_269_189_625_8,
        -0.577_350_269_189_625_8,
    ],
    [
        -0.577_350_269_189_625_8,
        0.577_350_269_189_625_8,
        0.577_350_269_189_625_8,
    ],
    [
        -0.577_350_269_189_625_8,
        0.577_350_269_189_625_8,
        -0.577_350_269_189_625_8,
    ],
    [
        -0.577_350_269_189_625_8,
        -0.577_350_269_189_625_8,
        0.577_350_269_189_625_8,
    ],
    [
        -0.577_350_269_189_625_8,
        -0.577_350_269_189_625_8,
        -0.577_350_269_189_625_8,
    ],
];

fn directional_bins(geo: &Geo, re: &[f64], center: f64) -> ([f64; 6], [f64; 8]) {
    let mut axis = [0.0_f64; 6];
    let mut count_axis = [0usize; 6];
    let mut diag = [0.0_f64; 8];
    let mut count_diag = [0usize; 8];
    for (i, p) in geo.pos.iter().enumerate() {
        let radius = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if (radius - center).abs() > 1.0 || radius <= 0.0 {
            continue;
        }
        let value = re[i] * re[i];
        for (j, direction) in AXES.iter().enumerate() {
            let cosine = (p[0] * direction[0] + p[1] * direction[1] + p[2] * direction[2]) / radius;
            if cosine > 0.92 {
                axis[j] += value;
                count_axis[j] += 1;
            }
        }
        for (j, direction) in DIAGONALS.iter().enumerate() {
            let cosine = (p[0] * direction[0] + p[1] * direction[1] + p[2] * direction[2]) / radius;
            if cosine > 0.92 {
                diag[j] += value;
                count_diag[j] += 1;
            }
        }
    }
    for j in 0..6 {
        if count_axis[j] > 0 {
            axis[j] /= count_axis[j] as f64;
        }
    }
    for j in 0..8 {
        if count_diag[j] > 0 {
            diag[j] /= count_diag[j] as f64;
        }
    }
    (axis, diag)
}

fn cv(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    if mean.abs() <= 1.0e-300 {
        return 0.0;
    }
    let variance = values
        .iter()
        .map(|value| (value - mean) * (value - mean))
        .sum::<f64>()
        / values.len() as f64;
    variance.sqrt() / mean.abs()
}

/// 建構裸 DEC 動能矩陣。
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

/// 執行 D6/Z3 的光錐前向、時間反演、各向異性與載波分析。
pub fn lightcone_run(
    grid: &'static str,
    geo: &Geo,
    steps: usize,
    dt: f64,
    probe_radius: f64,
) -> SuiteResult<LightConeRow> {
    let n = geo.n();
    let k_csr = flat_kinetic(geo)?;
    let probes = [3.0_f64, 5.0, 7.0, 9.0];
    let r2 = radius_squared(&geo.pos);
    let radii = r2.iter().map(|value| value.sqrt()).collect::<Vec<_>>();
    let mut re = geo
        .pos
        .iter()
        .enumerate()
        .map(|(u, p)| {
            let r = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
            geo.vol[u].sqrt() * (-r * r / 2.0).exp() * (1.2 * r).cos()
        })
        .collect::<Vec<_>>();
    let scale = dot(&re, &re).sqrt();
    if scale > 0.0 {
        for value in &mut re {
            *value /= scale;
        }
    }
    let mut im = vec![0.0_f64; n];
    let initial_re = re.clone();
    let initial_im = im.clone();
    let plan = ChebyshevPlanReal::new(&k_csr, dt, None)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let reverse = ChebyshevPlanReal::new(&k_csr, -dt, None)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let mut workspace = plan.workspace();
    let mut reverse_workspace = reverse.workspace();
    let probe = (0..n)
        .min_by(|&a, &b| {
            (radii[a] - probe_radius)
                .abs()
                .partial_cmp(&(radii[b] - probe_radius).abs())
                .unwrap_or(core::cmp::Ordering::Equal)
        })
        .unwrap_or(0);
    let mut probe_series = Vec::with_capacity(steps + 1);
    let mut times = Vec::with_capacity(steps + 1);
    let mut peaks = [0.0_f64; 4];
    let mut peak_times = [0.0_f64; 4];
    let mut psi_peak7 = re.clone();
    let mut step64_prob = Vec::new();
    let mut step64_real = Vec::new();
    let mut norm_drift = 0.0_f64;
    let start = Instant::now();
    for step in 0..=steps {
        let time = step as f64 * dt;
        times.push(time);
        probe_series.push(re[probe]);
        let current_norm = norm(&re, &im);
        norm_drift = norm_drift.max((current_norm - 1.0).abs());
        let mut shell = [0.0_f64; 4];
        for i in 0..n {
            let density = re[i] * re[i] + im[i] * im[i];
            for (j, &radius) in probes.iter().enumerate() {
                if (radii[i] - radius).abs() < 0.35 && density > shell[j] {
                    shell[j] = density;
                }
            }
        }
        for j in 0..4 {
            if shell[j] > peaks[j] {
                peaks[j] = shell[j];
                peak_times[j] = time;
            }
        }
        if shell[2] >= peaks[2] {
            psi_peak7.copy_from_slice(&re);
        }
        if step == 64 {
            step64_real = re.clone();
            step64_prob = (0..n)
                .map(|i| (re[i] * re[i] + im[i] * im[i]) / geo.vol[i])
                .collect();
        }
        if step == steps {
            break;
        }
        plan.step(&mut re, &mut im, &mut workspace)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    }
    let t_prop_s = start.elapsed().as_secs_f64();
    let mut rev_re = re.clone();
    let mut rev_im = im.clone();
    for _ in 0..steps {
        reverse
            .step(&mut rev_re, &mut rev_im, &mut reverse_workspace)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    }
    let mut l2 = 0.0_f64;
    for i in 0..n {
        let dr = rev_re[i] - initial_re[i];
        let di = rev_im[i] - initial_im[i];
        l2 += dr * dr + di * di;
    }
    let time_reversal_l2_err = l2.sqrt();
    let mut mean_t = 0.0_f64;
    let mut mean_r = 0.0_f64;
    for j in 0..4 {
        mean_t += peak_times[j];
        mean_r += probes[j];
    }
    mean_t /= 4.0;
    mean_r /= 4.0;
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for j in 0..4 {
        let dtj = peak_times[j] - mean_t;
        num += dtj * (probes[j] - mean_r);
        den += dtj * dtj;
    }
    let vg = if den.abs() > 1.0e-300 { num / den } else { 0.0 };
    let (axis, diag) = directional_bins(geo, &psi_peak7, 7.0);
    let axis_mean = axis.iter().sum::<f64>() / 6.0;
    let diag_mean = diag.iter().sum::<f64>() / 8.0;
    let aniso_axis_vs_diag = if (axis_mean + diag_mean).abs() > 1.0e-300 {
        (axis_mean - diag_mean).abs() / (0.5 * (axis_mean + diag_mean).abs())
    } else {
        0.0
    };
    let mut all_bins = Vec::with_capacity(14);
    all_bins.extend_from_slice(&axis);
    all_bins.extend_from_slice(&diag);
    let aniso_cv = cv(&all_bins);
    let omega_carrier = hann_fft_peak(&times, &probe_series, dt);
    Ok(LightConeRow {
        grid,
        vertices: n,
        t_prop_s,
        norm_drift,
        time_reversal_l2_err,
        vg,
        aniso_axis_vs_diag,
        aniso_cv,
        omega_carrier,
        t_peaks: peak_times,
        step64_prob,
        step64_real,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_geom::eigensolver::PureRustSymmetricEigensolver;

    #[test]
    fn breathing_frequency_stiffens_with_higgs_quartic() {
        let geo = Geo::d6(12.0);
        let solver = PureRustSymmetricEigensolver::new();
        let rows = breathing_spectrum(&geo, &[0.0, 5.0], 640, DT, &solver).expect("breathing scan");
        println!(
            "omega(0)={:.6} omega(5)={:.6} norm={:.3e}/{:.3e}",
            rows[0].omega_fft, rows[1].omega_fft, rows[0].norm_drift, rows[1].norm_drift
        );
        assert!(rows[1].omega_fft > rows[0].omega_fft + 1.0e-4);
        assert!(rows[0].norm_drift < 1.0e-12);
        assert!(rows[1].norm_drift < 1.0e-12);
    }

    #[test]
    fn narrowband_drive_resonates_at_breathing_mode() {
        let geo = Geo::d6(12.0);
        let solver = PureRustSymmetricEigensolver::new();
        let scan = drive_scan(
            &geo,
            &[0.0],
            &[0.20, 0.265],
            1280,
            DT,
            DRIVE_AMPLITUDE,
            &solver,
        )
        .expect("drive scan");
        let off = scan.rows[0].max_dr_rms;
        let on = scan.rows[1].max_dr_rms;
        println!("off={off:.6e} on={on:.6e} gain={:.3}", on / off);
        assert!(on > 3.0 * off);
    }

    #[test]
    fn lightcone_time_reversal_and_isotropy() {
        let d6 = Geo::d6(15.0);
        let z3 = Geo::z3(15.0);
        let d6_row = lightcone_run("D6", &d6, 128, DT_LIGHTCONE, PROBE_RADIUS).expect("D6");
        let z3_row = lightcone_run("Z3", &z3, 128, DT_LIGHTCONE, PROBE_RADIUS).expect("Z3");
        println!(
            "D6 aniso={:.6} cv={:.6}; Z3 aniso={:.6} cv={:.6}",
            d6_row.aniso_axis_vs_diag, d6_row.aniso_cv, z3_row.aniso_axis_vs_diag, z3_row.aniso_cv
        );
        assert!(d6_row.time_reversal_l2_err < 1.0e-12);
        assert!(d6_row.norm_drift < 1.0e-13);
        assert!(d6_row.aniso_axis_vs_diag < 0.5 * z3_row.aniso_axis_vs_diag);
    }
}
