//! v0.7-W2：`QG-3A` 動態 Regge + R² 邊長系綜的 HMC 引擎、平直背景精確解析 Hessian
//! （曲率雅可比 `J`、`H^(R^2)`、`H^(EH)`、精確 `gamma_crit`）與物理／規範漲落分解。
//!
//! 全部動態量只依賴 `sim_geom::regge`（Zone A）公開 API；本模組為純 Zone B，
//! 對稱特徵分解一律經 `ComputeBackend::symmetric()` 注入。

use sim_geom::regge::{
    evaluate_action, evaluate_action_and_gradient, ReggeActionParams, ReggeError, ReggeEvaluation,
    SimplicialComplex,
};
use std::f64::consts::PI;

use crate::suites::common::{SuiteError, SuiteResult};

fn to_suite(error: ReggeError) -> SuiteError {
    SuiteError::Numeric(format!("regge: {error}"))
}

/// SplitMix64 狀態推進。
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn uniform01(state: &mut u64) -> f64 {
    (splitmix64(state) >> 11) as f64 / ((1u64 << 53) as f64)
}

/// 標準常態取樣（Box–Muller；零外部依賴）。
fn gaussian(state: &mut u64) -> f64 {
    let u1 = uniform01(state).max(1.0e-300);
    let u2 = uniform01(state);
    (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
}

/// HMC 參數。
#[derive(Debug, Clone, Copy)]
pub struct HmcParams {
    /// Regge + R² 幾何作用量參數（`kappa_eh, gamma_r2, lambda_vol, mu_barrier`）。
    pub action: ReggeActionParams,
    /// 反溫度 `beta > 0`。
    pub beta: f64,
    /// 路徑積分測度冪次：`prod l^alpha dl = prod e^{(alpha+1)sigma} dsigma`。
    pub alpha: f64,
    /// 燒機軌跡數（僅此階段允許自適應步長）。
    pub burn_in: usize,
    /// 生產軌跡數（步長嚴格凍結）。
    pub production: usize,
    /// 每條軌跡的 Leapfrog 步數 `L`。
    pub leapfrog_steps: usize,
    /// 每 `thin` 條生產軌跡保留一個樣本。
    pub thin: usize,
    /// 初始步長（燒機期會微調）。
    pub eps_init: f64,
    /// RNG 種子（確定性可重現）。
    pub seed: u64,
    /// 燒機期自適應目標接受率。
    pub target_acc: f64,
    /// 燒機前的確定性梯度下降步數（`0` = 從參考態直接起跑）。
    pub pre_minimize_steps: usize,
    /// 是否自動校準／自適應步長（`false` 時完全採用 `eps_init`，供撞牆測試用）。
    pub auto_tune: bool,
}

impl Default for HmcParams {
    fn default() -> Self {
        Self {
            action: ReggeActionParams::default(),
            beta: 1.0,
            alpha: -1.0,
            burn_in: 100,
            production: 200,
            leapfrog_steps: 10,
            thin: 1,
            eps_init: 0.05,
            seed: 0xC5_0001,
            target_acc: 0.75,
            pre_minimize_steps: 0,
            auto_tune: true,
        }
    }
}

/// HMC 系綜輸出（`samples` 為完整長度 `sigma` 向量，供 Wave 4 直接消費）。
#[derive(Debug, Clone)]
pub struct HmcEnsemble {
    /// 動態自由邊索引（升序）。
    pub free_edges: Vec<usize>,
    /// 生產期樣本（每 `thin` 條軌跡一個，完整 `sigma` 向量）。
    pub samples: Vec<Vec<f64>>,
    /// 生產期每樣本的自由邊 `sigma` 平均值。
    pub sample_mean_sigma: Vec<f64>,
    /// 每條自由邊樣本方差（`1/(M-1)`）。
    pub sample_var_sigma: Vec<f64>,
    /// 凍結邊參考值。
    pub reference: Vec<f64>,
    /// 生產期凍結步長。
    pub eps_used: f64,
    /// 接受率（生產期 + 燒機期軌跡）。
    pub acc_rate: f64,
    /// 撞上退化牆而被整條拒絕的軌跡數。
    pub simplex_rejects: usize,
    /// `mean |Delta H|`（合法提案）。
    pub mean_abs_dh: f64,
    /// `mean exp(-Delta H)`（Jarzynski 監測，理論 = 1）。
    pub jarzynski_mean: f64,
    /// 精確 Schwinger–Dyson 均分指標（理論 = 1）。
    pub sd_eq: f64,
    /// `epsilon_rms` 生產序列的 lag-1 自相關。
    pub rho1_eps: f64,
    /// 生產期每樣本的內域均方根虧角 `epsilon_rms`。
    pub eps_rms_series: Vec<f64>,
    /// 生產期每樣本的最大絕對內域虧角。
    pub eps_max_series: Vec<f64>,
    /// 燒機期最終 `epsilon_rms` 序列（診斷用）。
    pub eps_rms_burn: Vec<f64>,
}

/// 有效作用量（含測度雅可比位移）。
fn effective_action(
    complex: &SimplicialComplex,
    sigma: &[f64],
    free_edges: &[usize],
    action: &ReggeActionParams,
    alpha: f64,
) -> Result<(f64, Vec<f64>), ReggeError> {
    let (evaluation, mut gradient) = evaluate_action_and_gradient(complex, sigma, action)?;
    let shift = alpha + 1.0;
    let mut total = evaluation.total;
    for &edge in free_edges {
        total -= shift * sigma[edge];
        gradient[edge] -= shift;
    }
    Ok((total, gradient))
}

fn check_params(params: &HmcParams) -> SuiteResult<()> {
    let finite = params.beta.is_finite()
        && params.alpha.is_finite()
        && params.eps_init.is_finite()
        && params.target_acc.is_finite();
    if !finite || params.beta <= 0.0 || params.eps_init <= 0.0 {
        return Err(SuiteError::InvalidInput("hmc parameters".to_string()));
    }
    if !params.action.is_finite() {
        return Err(SuiteError::InvalidInput("action parameters".to_string()));
    }
    if params.leapfrog_steps == 0 || params.thin == 0 {
        return Err(SuiteError::InvalidInput("leapfrog_steps/thin".to_string()));
    }
    Ok(())
}

fn check_free_edges(complex: &SimplicialComplex, free_edges: &[usize]) -> SuiteResult<()> {
    if free_edges.is_empty() {
        return Err(SuiteError::InvalidInput("free_edges empty".to_string()));
    }
    let mut last = 0usize;
    for (index, &edge) in free_edges.iter().enumerate() {
        if edge >= complex.edges.len() || (index > 0 && edge <= last) {
            return Err(SuiteError::InvalidInput(
                "free_edges must be ascending in range".to_string(),
            ));
        }
        last = edge;
    }
    Ok(())
}

/// 單條 Leapfrog 軌跡（診斷與時間反演鎖用）：回傳終點 `(sigma, p)`。
/// 任一中間步退化即回傳 `Err`（呼叫端視為 `S = +inf` 硬牆）。
pub fn leapfrog_trajectory(
    complex: &SimplicialComplex,
    sigma: &[f64],
    momenta: &[f64],
    free_edges: &[usize],
    params: &HmcParams,
    eps: f64,
    steps: usize,
) -> Result<(Vec<f64>, Vec<f64>), ReggeError> {
    let (_, mut gradient) =
        effective_action(complex, sigma, free_edges, &params.action, params.alpha)?;
    let mut position = sigma.to_vec();
    let mut p = momenta.to_vec();
    let beta = params.beta;
    for _step in 0..steps {
        for i in 0..free_edges.len() {
            p[i] -= 0.5 * eps * beta * gradient[free_edges[i]];
        }
        for i in 0..free_edges.len() {
            position[free_edges[i]] += eps * p[i];
        }
        let (_, next) =
            effective_action(complex, &position, free_edges, &params.action, params.alpha)?;
        gradient = next;
        for i in 0..free_edges.len() {
            p[i] -= 0.5 * eps * beta * gradient[free_edges[i]];
        }
    }
    Ok((position, p))
}

/// 內域虧角真 RMS 與最大絕對值。
fn eps_rms_of(complex: &SimplicialComplex, evaluation: &ReggeEvaluation) -> (f64, f64) {
    let mut sum2 = 0.0_f64;
    let mut count = 0usize;
    let mut peak = 0.0_f64;
    for (edge, &interior) in complex.is_interior_edge.iter().enumerate() {
        if interior {
            let deficit = evaluation.deficits[edge];
            sum2 += deficit * deficit;
            count += 1;
            if deficit.abs() > peak {
                peak = deficit.abs();
            }
        }
    }
    let rms = if count > 0 {
        (sum2 / count as f64).sqrt()
    } else {
        0.0
    };
    (rms, peak)
}

fn kinetic(momenta: &[f64]) -> f64 {
    0.5 * momenta.iter().map(|p| p * p).sum::<f64>()
}

fn lag1_autocorrelation(series: &[f64]) -> f64 {
    if series.len() < 3 {
        return 0.0;
    }
    let mean = series.iter().sum::<f64>() / series.len() as f64;
    let mut num = 0.0;
    let mut den = 0.0;
    for (i, &value) in series.iter().enumerate() {
        let centred = value - mean;
        den += centred * centred;
        if i + 1 < series.len() {
            num += centred * (series[i + 1] - mean);
        }
    }
    if den <= 0.0 {
        0.0
    } else {
        num / den
    }
}

/// 以「固定軌跡長度之接受率 ≈ 0.75」對 `log eps` 二分，回傳校準步長。
fn calibrate_eps(
    complex: &SimplicialComplex,
    sigma: &[f64],
    free_edges: &[usize],
    params: &HmcParams,
    seed: u64,
) -> Result<f64, ReggeError> {
    let mut rng = seed;
    let mut low = 1.0e-5_f64.ln();
    let mut high = 0.2_f64.ln();
    let mut best = 1.0e-3_f64;
    for _ in 0..18 {
        let middle = 0.5 * (low + high);
        let eps = middle.exp();
        let mut accepted = 0usize;
        let trials = 3usize;
        for _ in 0..trials {
            let (energy0, _) =
                effective_action(complex, sigma, free_edges, &params.action, params.alpha)?;
            let momenta: Vec<f64> = (0..free_edges.len()).map(|_| gaussian(&mut rng)).collect();
            if let Ok((candidate, final_momenta)) = leapfrog_trajectory(
                complex,
                sigma,
                &momenta,
                free_edges,
                params,
                eps,
                params.leapfrog_steps,
            ) {
                let (energy1, _) = effective_action(
                    complex,
                    &candidate,
                    free_edges,
                    &params.action,
                    params.alpha,
                )?;
                let delta_h =
                    params.beta * (energy1 - energy0) + kinetic(&final_momenta) - kinetic(&momenta);
                if delta_h <= 0.0 || (uniform01(&mut rng).max(1.0e-300).ln() < -delta_h) {
                    accepted += 1;
                }
            }
        }
        let acceptance = accepted as f64 / trials as f64;
        if acceptance > 0.75 {
            low = middle;
            best = eps;
        } else {
            high = middle;
        }
    }
    Ok(best.clamp(1.0e-5, 0.2))
}

/// 跑無偏可逆 HMC（燒機期自適應步長、生產期嚴格凍結）。
pub fn run_hmc(
    complex: &SimplicialComplex,
    reference: &[f64],
    free_edges: &[usize],
    params: &HmcParams,
) -> SuiteResult<HmcEnsemble> {
    check_params(params)?;
    check_free_edges(complex, free_edges)?;
    if reference.len() != complex.edges.len() {
        return Err(SuiteError::InvalidInput("reference length".to_string()));
    }
    let n_free = free_edges.len();
    let mut sigma = reference.to_vec();
    // 燒機前的確定性暖身（必須在步長校準之前）：回溯線搜尋梯度下降至典型集，
    // 避免從遠離平衡的參考態起步時以過大動量衝過勢能谷而卡在剛性尾端。
    if params.pre_minimize_steps > 0 {
        let mut step_size = 0.05_f64;
        for _ in 0..params.pre_minimize_steps {
            let (energy0, gradient) =
                effective_action(complex, &sigma, free_edges, &params.action, params.alpha)
                    .map_err(to_suite)?;
            let mut trial = step_size;
            let mut moved = false;
            for _ in 0..40 {
                let mut candidate = sigma.clone();
                for &edge in free_edges {
                    candidate[edge] -= trial * gradient[edge];
                }
                if let Ok((energy1, _)) = effective_action(
                    complex,
                    &candidate,
                    free_edges,
                    &params.action,
                    params.alpha,
                ) {
                    if energy1 < energy0 {
                        sigma = candidate;
                        moved = true;
                        step_size = (trial * 1.2).min(0.25);
                        break;
                    }
                }
                trial *= 0.5;
            }
            if !moved {
                break;
            }
        }
    }
    let mut rng = params.seed;
    let calibrated = if params.auto_tune {
        calibrate_eps(complex, &sigma, free_edges, params, params.seed ^ 0xA5A5)
            .map_err(to_suite)?
    } else {
        params.eps_init.clamp(1.0e-5, 0.25)
    };
    let mut eps = calibrated;
    let eps_min = (0.3 * calibrated).max(1.0e-5);
    let eps_max = (3.0 * calibrated).min(0.2);
    let mut acc_ema = 0.5_f64;
    let mut accepted = 0usize;
    let mut proposals = 0usize;
    let mut simplex_rejects = 0usize;
    let mut dh_sum = 0.0;
    let mut dh_count = 0usize;
    let mut jarzynski_sum = 0.0;
    let mut samples: Vec<Vec<f64>> = Vec::new();
    let mut eps_rms_series: Vec<f64> = Vec::new();
    let mut eps_max_series: Vec<f64> = Vec::new();
    let mut eps_rms_burn: Vec<f64> = Vec::new();
    let total_steps = params.burn_in + params.production;
    for step in 0..total_steps {
        let production = step >= params.burn_in;
        let (energy0, _) =
            effective_action(complex, &sigma, free_edges, &params.action, params.alpha)
                .map_err(to_suite)?;
        let momenta: Vec<f64> = (0..n_free).map(|_| gaussian(&mut rng)).collect();
        let proposal = leapfrog_trajectory(
            complex,
            &sigma,
            &momenta,
            free_edges,
            params,
            eps,
            params.leapfrog_steps,
        );
        if production {
            proposals += 1;
        }
        let mut accepted_this = false;
        match proposal {
            Err(_) => {
                if production {
                    simplex_rejects += 1;
                }
            }
            Ok((candidate, final_momenta)) => {
                let (energy1, _) = effective_action(
                    complex,
                    &candidate,
                    free_edges,
                    &params.action,
                    params.alpha,
                )
                .map_err(to_suite)?;
                let delta_h =
                    params.beta * (energy1 - energy0) + kinetic(&final_momenta) - kinetic(&momenta);
                if delta_h.is_finite() {
                    if production {
                        dh_sum += delta_h.abs();
                        dh_count += 1;
                        jarzynski_sum += (-delta_h).exp().min(1.0e12);
                    }
                    let accept = if delta_h <= 0.0 {
                        true
                    } else {
                        let u = uniform01(&mut rng).max(1.0e-300);
                        u.ln() < -delta_h
                    };
                    if accept {
                        sigma = candidate;
                        accepted_this = true;
                        if production {
                            accepted += 1;
                        }
                    }
                }
            }
        }
        if !production {
            // 溫和自適應（僅燒機期）：EMA 接受率與每 10 條軌跡的小增益調整，
            // 夾在校準值 [0.3, 3] 倍內，生產期嚴格凍結。
            let indicator = if accepted_this { 1.0 } else { 0.0 };
            acc_ema = 0.9 * acc_ema + 0.1 * indicator;
            if params.auto_tune && (step + 1) % 10 == 0 {
                let gain = (acc_ema - params.target_acc).clamp(-0.5, 0.5);
                eps = (eps * (0.5 * gain).exp()).clamp(eps_min, eps_max);
            }
            let evaluation = evaluate_action(complex, &sigma, &params.action).map_err(to_suite)?;
            let (rms, _peak) = eps_rms_of(complex, &evaluation);
            eps_rms_burn.push(rms);
        } else {
            let evaluation = evaluate_action(complex, &sigma, &params.action).map_err(to_suite)?;
            let (rms, peak) = eps_rms_of(complex, &evaluation);
            eps_rms_series.push(rms);
            eps_max_series.push(peak);
            let production_index = step - params.burn_in;
            if production_index % params.thin == 0 {
                samples.push(sigma.clone());
            }
        }
        if step + 1 == params.burn_in {
            eps = eps.clamp(1.0e-5, 0.25);
        }
    }
    if samples.is_empty() {
        return Err(SuiteError::InvalidInput(
            "no production samples".to_string(),
        ));
    }
    // 每自由邊樣本均值／方差。
    let m = samples.len() as f64;
    let mut sample_mean_sigma = vec![0.0_f64; n_free];
    for sample in &samples {
        for (i, &edge) in free_edges.iter().enumerate() {
            sample_mean_sigma[i] += sample[edge];
        }
    }
    for mean in &mut sample_mean_sigma {
        *mean /= m;
    }
    let mut sample_var_sigma = vec![0.0_f64; n_free];
    if samples.len() > 1 {
        for sample in &samples {
            for (i, &edge) in free_edges.iter().enumerate() {
                let d = sample[edge] - sample_mean_sigma[i];
                sample_var_sigma[i] += d * d;
            }
        }
        for var in &mut sample_var_sigma {
            *var /= (samples.len() - 1) as f64;
        }
    }
    // Schwinger–Dyson 均分指標。
    let mut sd_sum = 0.0;
    for sample in &samples {
        let (_, gradient) =
            effective_action(complex, sample, free_edges, &params.action, params.alpha)
                .map_err(to_suite)?;
        for (i, &edge) in free_edges.iter().enumerate() {
            sd_sum += (sample[edge] - sample_mean_sigma[i]) * gradient[edge];
        }
    }
    let sd_eq = params.beta / n_free as f64 * sd_sum / m;
    // epsilon_rms 的 lag-1 自相關。
    let rho1_eps = lag1_autocorrelation(&eps_rms_series);
    Ok(HmcEnsemble {
        free_edges: free_edges.to_vec(),
        samples,
        sample_mean_sigma,
        sample_var_sigma,
        reference: reference.to_vec(),
        eps_used: eps,
        acc_rate: accepted as f64 / proposals as f64,
        simplex_rejects,
        mean_abs_dh: dh_sum / dh_count.max(1) as f64,
        jarzynski_mean: jarzynski_sum / dh_count.max(1) as f64,
        sd_eq,
        rho1_eps,
        eps_rms_series,
        eps_max_series,
        eps_rms_burn,
    })
}
