//! E8SIM-10A：Stage 1 幾何加權 ln(phi)-DSI 掃描器（Zone B）。
//!
//! 唯一觀測量（TA 拍板）：
//!
//! ```text
//! Q_geom(s, c_perp) = sum_u diag_sum_weighted[u] / sum_u star0_weighted[u]
//! ```
//!
//! 兩者皆以 **proper（物理）DEC 單位**計：快照存的是主動縮放表示
//! `star0_stored = s^3 * star0_proper`、`diag_sum_weighted_stored = s^1 * diag_sum_weighted_proper`
//! （見 sim-geom engine 的 DEC 線性映射規則），故逐項除回 proper 單位後才取比值。
//! 由於 proper 點雲由密度歸一化固定在正典腔體（r_par_cut）內，該比值無整體尺度漂移，
//! 其殘餘變化即為 Pisot 週期 `ln(phi)` 的幾何 DSI 訊號。
//!
//! 掃描網格：
//! - 縮放：`s_j = exp(j * ln(phi) / N_s)`，`j = 0..=N_s`（涵蓋一個完整 Pisot 週期 [1, phi)，
//!   端點 `s_{N_s} = phi` 與 `s_0 = 1` 在 proper 單位下同構，作為週期性自檢）；
//! - 相子：`M_ph` 組**反演對稱**的確定性 Halton(2,3,5) 球內偏移 `c0_m`，實際
//!   `c_perp = s_j * c0_m`（與 Paper 6 wave1 Exp3A 的球半徑隨 s 縮放一致）；
//! - 對每個 s_j 取相位平均 `\bar{Q}(s_j)`，再取 peak-to-peak
//!   `dsi_amp = (max_j \bar{Q}(s_j) - min_j \bar{Q}(s_j)) / mean_j \bar{Q}(s_j)`，
//!   與 Paper 6 口徑對齊。
//!
//! 本模組只做幾何；不呼叫任何訓練裁判（`TrainingOracle::evaluate_training` 紅線）。

use rayon::prelude::*;

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground};
use sim_core::traits::{GeomError, NumericalSanityGate};
use sim_geom::engine::Stage1Geometry;
use sim_geom::lattice::{VoronoiScratch, WindowSpec};
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};

use crate::sampling::halton3;

/// 黃金比例 phi = (1 + sqrt(5)) / 2（與 sim-geom lattice::PHI 同值）。
pub const PHI: f64 = 1.618_033_988_749_895;

/// ln(phi)（Pisot 週期；與 PHI.ln() 同值，固定常數確保跨平台一致）。
pub const LN_PHI: f64 = 0.481_211_825_059_603_47;

/// Stage 1 預設縮放取樣數 N_s（j = 0..=N_s 共 N_s + 1 點）。
pub const DEFAULT_N_S: usize = 12;

/// Stage 1 預設相子取樣數 M_ph（Paper 6 DSI 週期掃描預設 32 組偏移）。
pub const DEFAULT_M_PH: usize = 32;

/// 相子球半徑（以 proper 內空間單位計；Paper 6 wave1 Exp3A 採 1.2）。
pub const DEFAULT_PHASON_RADIUS: f64 = 1.2;

/// 正典 D6 腔體半徑（Paper 5/6；r_int = r_par_cut - 3.0）。
pub const CANONICAL_R_PAR_CUT: f64 = 7.50;

/// Q_geom 的明文定義（寫入 .e8meta.json；不得省略）。
pub const Q_GEOM_DEFINITION: &str = concat!(
    "Q_geom(s,c_perp) = sum_u diag_sum_weighted[u] / sum_u star0_weighted[u] ",
    "with both DEC operators converted to proper units: ",
    "diag_proper[u] = diag_sum_weighted_stored[u] / s, ",
    "star0_proper[u] = star0_weighted_stored[u] / s^3; ",
    "s_j = exp(j*ln(phi)/N_s), j = 0..=N_s; ",
    "phase average over M_ph deterministic inversion-symmetric Halton(2,3,5) shifts ",
    "c_perp = s_j * c0, c0 uniform in a ball of radius R; ",
    "dsi_amp = (max_j Q_bar(s_j) - min_j Q_bar(s_j)) / mean_j Q_bar(s_j) (peak-to-peak)."
);

/// Stage 1 掃描設定（所有參數都會寫入 .e8meta.json）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DsiConfig {
    /// 一個 Pisot 週期內的縮放取樣數 N_s（>= 1）。
    pub n_s: usize,
    /// 每個 s_j 的相子取樣數 M_ph（>= 1）。
    pub m_ph: usize,
    /// 相子球半徑（proper 內空間單位，>= 0）。
    pub phason_radius: f64,
    /// 平行空間截斷半徑（> CANONICAL_INTERIOR_BUFFER = 3.0）。
    pub r_par_cut: f64,
}

impl DsiConfig {
    /// 正典設定（Paper 6 口徑）：N_s = 12、M_ph = 32、球半徑 1.2、r_par_cut = 7.50。
    pub const fn canonical() -> Self {
        Self {
            n_s: DEFAULT_N_S,
            m_ph: DEFAULT_M_PH,
            phason_radius: DEFAULT_PHASON_RADIUS,
            r_par_cut: CANONICAL_R_PAR_CUT,
        }
    }

    /// 快速設定（粗篩）：N_s = 12、M_ph = 4、r_par_cut = 5.00（r_int = 2.00）。
    pub const fn fast() -> Self {
        Self {
            n_s: DEFAULT_N_S,
            m_ph: 4,
            phason_radius: DEFAULT_PHASON_RADIUS,
            r_par_cut: 5.00,
        }
    }

    /// 設定驗證（避免 N_s = 0 / M_ph = 0 / 非有限半徑 / 退化腔體）。
    pub fn validate(&self) -> Result<(), DsiError> {
        if self.n_s == 0 || self.m_ph == 0 {
            return Err(DsiError::InvalidConfig);
        }
        if !(self.phason_radius.is_finite() && self.phason_radius >= 0.0) {
            return Err(DsiError::InvalidConfig);
        }
        if !(self.r_par_cut.is_finite() && self.r_par_cut > 3.0) {
            return Err(DsiError::InvalidConfig);
        }
        Ok(())
    }
}

impl Default for DsiConfig {
    fn default() -> Self {
        Self::canonical()
    }
}

/// 掃描失敗原因（幾何、非有限 Q、或設定錯誤）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DsiError {
    /// 幾何建構失敗（含退化 Voronoi／空點雲／窗參數越界）。
    Geometry(GeomError),
    /// 掃描過程中任一幾何的 Voronoi 散度未過 Stage 0 閘門（呼叫端視為 Stage 0 早停）。
    Stage0SanityFail,
    /// Q_geom 非有限（理論上被 snapshot 驗證擋住，作防禦性回報）。
    NonFiniteObservable,
    /// 設定非法（N_s = 0 / M_ph = 0 / 半徑或腔體非法）。
    InvalidConfig,
}

impl From<GeomError> for DsiError {
    fn from(error: GeomError) -> Self {
        Self::Geometry(error)
    }
}

/// 同一批幾何快照上的兩種互補觀測量（一次掃描同時取得）。
///
/// - `weighted`：TA 拍板的 `Q_geom`（體積加權比值）peak-to-peak，填 `dsi_amp`；
/// - `mean_diag_over_vol`：Paper 6 wave1 Exp3A 的**未加權** `<diag/vol>`
///   （每頂點 proper `diag/star0` 的算術平均），僅用於黃金校準的幾何保真段，
///   不進 `.e8bin`。
#[derive(Debug, Clone, PartialEq)]
pub struct DsiScanBundle {
    /// TA `Q_geom` 的掃描結果（`dsi_amp` 來源）。
    pub weighted: DsiScan,
    /// Paper 6 幾何保真對照量 `<diag/vol>` 的掃描結果。
    pub mean_diag_over_vol: DsiScan,
    /// 端點週期性 `|Q(phi) - Q(1)| / mean`。
    pub endpoint_relative_gap: f64,
    /// 端點是否逐位元相等（Pisot 週期性的最強自檢）。
    pub endpoint_bitwise_equal: bool,
}

/// 一次完整 ln(phi)-DSI 掃描結果。
#[derive(Debug, Clone, PartialEq)]
pub struct DsiScan {
    /// 相位平均後的 `\bar{Q}(s_j)`（長度 N_s + 1，j 由 0 遞增）。
    pub samples: Vec<f64>,
    /// peak-to-peak 振幅 `(max - min) / mean`（Paper 6 口徑）。
    pub amplitude: f64,
    /// `\bar{Q}` 的 mean。
    pub mean: f64,
    /// `\bar{Q}` 的 min。
    pub min: f64,
    /// `\bar{Q}` 的 max。
    pub max: f64,
}

/// 一個 Pisot 週期的縮放網格 `s_j = exp(j ln(phi) / N_s)`（j = 0..=N_s）。
pub fn scale_grid(n_s: usize) -> Vec<f64> {
    (0..=n_s)
        .map(|j| (j as f64 * LN_PHI / n_s as f64).exp())
        .collect()
}

/// 反演對稱的確定性相子偏移（Halton 底 2/3/5 → 均勻球）。
///
/// - `m_ph == 1`：單一零偏移（純相位 c_perp = 0）；
/// - `m_ph` 為奇數：先放零偏移，再補 `(m_ph - 1) / 2` 組正負對；
/// - `m_ph` 為偶數：`m_ph / 2` 組正負對（與 Paper 6 的 32 組反演對稱取樣同構造）。
///
/// 第 k 組：`u = halton3(k)`，`z = 2 u_0 - 1`、`phi = 2 pi u_1`、
/// `r = R * cbrt(u_2)`，偏移 `r (sqrt(1-z^2) cos(phi), sqrt(1-z^2) sin(phi), z)`。
pub fn phason_shifts(m_ph: usize, radius: f64) -> Vec<[f64; 3]> {
    debug_assert!(m_ph >= 1, "M_ph must be >= 1");
    let mut shifts = Vec::with_capacity(m_ph);
    if m_ph % 2 == 1 {
        shifts.push([0.0; 3]);
    }
    let pairs = (m_ph - shifts.len()) / 2;
    for k in 1..=pairs {
        let u = halton3(k as u64);
        let z = 2.0 * u[0] - 1.0;
        let azimuth = 2.0 * std::f64::consts::PI * u[1];
        let rho = (1.0 - z * z).sqrt();
        let r = radius * u[2].cbrt();
        let c = [r * rho * azimuth.cos(), r * rho * azimuth.sin(), r * z];
        shifts.push(c);
        shifts.push([-c[0], -c[1], -c[2]]);
    }
    shifts
}

/// 由快照計算 proper 單位的 `Q_geom(s)`；非有限或非正分母回傳 `None`。
pub fn q_geom(snapshot: &DecMeshSnapshot, scale_s: f64) -> Option<f64> {
    if !(scale_s.is_finite() && scale_s > 0.0) {
        return None;
    }
    let mut sum_diag = 0.0_f64;
    for &diag in &snapshot.diag_sum_weighted {
        sum_diag += diag / scale_s;
    }
    let s3 = scale_s * scale_s * scale_s;
    let mut sum_star0 = 0.0_f64;
    for &star0 in &snapshot.star0_weighted {
        sum_star0 += star0 / s3;
    }
    if !(sum_diag.is_finite() && sum_star0.is_finite() && sum_star0 > 0.0) {
        return None;
    }
    let q = sum_diag / sum_star0;
    q.is_finite().then_some(q)
}

/// Stage 0 幾何探針：只做幾何與 `sanity.stage0_passed()`（Voronoi 正定與散度）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stage0Probe {
    /// 內域頂點數。
    pub vertex_count: usize,
    /// 內域邊數。
    pub edge_count: usize,
    /// Paper 5 G1 Voronoi 散度誤差。
    pub voronoi_div_err: f64,
}

impl Stage0Probe {
    /// 幾何是否通過 Stage 0 數值閘門（NaN / 非有限一律不通過）。
    pub fn stage0_passed(&self) -> bool {
        NumericalSanityGate {
            voronoi_div_err: self.voronoi_div_err,
            hermiticity_err: f64::NAN,
            gauge_cov_err: f64::NAN,
            m_gamma: f64::NAN,
        }
        .stage0_passed()
    }
}

/// 以正典背景建構「候選本體」幾何並回報 Stage 0 探針。
///
/// 此步驟是 Stage 0 的唯一合法入口：只建幾何、只檢查 `sanity.stage0_passed()`；
/// 失敗（幾何 Err 或 Voronoi 散度超標）時呼叫端必須早停，不得進入 Stage 1 或裁判。
pub fn stage0_probe(knobs: &GeomKnobVector) -> Result<Stage0Probe, GeomError> {
    // FN-3C：改走「無 2D 面／無 star2／無內層 spawn」的 Stage 1 幾何路徑。
    // 三項輸出與舊路徑逐位元等價（`flat_voronoi_equivalence` 已鎖 star0/diag/div_err）。
    let mut scratch = sim_geom::lattice::VoronoiScratch::new();
    let geometry = D6LatticeEngine::new().build_geometry_weights_ready_with_scratch(
        knobs,
        &EvalContext::canonical(),
        &mut scratch,
    )?;
    Ok(Stage0Probe {
        vertex_count: geometry.vertex_count(),
        edge_count: geometry.interior_edge_count(),
        voronoi_div_err: geometry.voronoi_divergence_error(),
    })
}

/// 每頂點 proper `diag/star0` 的**未加權**算術平均 `<diag/vol>`。
///
/// 這是 Paper 6 wave1 Exp3A 的幾何觀測量：`diag_proper = D/s`、
/// `vol_proper = Z/s^3`，故 `diag/vol = s^2 * D / Z`。只供黃金校準的幾何保真段，
/// 不寫進 `.e8bin`、不改 `dsi_amp` 定義。
pub fn mean_diag_over_vol(snapshot: &DecMeshSnapshot, scale_s: f64) -> Option<f64> {
    if !(scale_s.is_finite() && scale_s > 0.0) {
        return None;
    }
    let n = snapshot.vertex_count();
    if n == 0 {
        return None;
    }
    let s2 = scale_s * scale_s;
    let mut sum = 0.0_f64;
    for (&diag, &star0) in snapshot
        .diag_sum_weighted
        .iter()
        .zip(snapshot.star0_weighted.iter())
    {
        if !(diag.is_finite() && star0.is_finite() && star0 > 0.0) {
            return None;
        }
        sum += s2 * diag / star0;
    }
    let value = sum / n as f64;
    value.is_finite().then_some(value)
}

/// 單一視窗形態的 Phase 1 樣本序列：`(Q_geom 樣本, <diag/vol> 樣本)`，長度 N_s + 1。
pub type PhaseSamples = (Vec<f64>, Vec<f64>);

/// Stage-1 共用幾何掃描：對「點雲/DEC 等價」的一組視窗形態只建一次幾何。
///
/// E8SIM-10P Zone B 迴圈互換：外層是幾何（同 `r_par_cut` 與同一有效 `w_cut` 的
/// 候選共用），內層才輪到視窗形態（HardStep / Cos2 / Cos4 / 各 sigma 的 Gaussian）。
/// 幾何建構走 `D6LatticeEngine::build_geometry_weights_ready`（無 2D 面 / star2），
/// `star0` / `diag_sum_weighted` 與完整快照逐位元相同，故 `dsi_amp` 逐位元不變。
///
/// `windows` 的所有成員**必須**共用同一 `(r_par_cut, w_cut)`（呼叫端契約；
/// pipeline 以 effective_perp_cutoff 分組）。回傳與 `windows` 同序的
/// `(q_samples, ud_samples)`，長度皆 N_s + 1（j = 0..=N_s）。
///
/// 每個 j 內的相子迴圈與視窗迴圈皆保持固定順序，故樣本逐位元可重現。
pub fn scan_ln_phi_dsi_shared(
    knobs: &GeomKnobVector,
    windows: &[WindowSpec],
    config: &DsiConfig,
) -> Result<Vec<PhaseSamples>, DsiError> {
    scan_ln_phi_dsi_shared_impl(knobs, windows, config, true)
}

/// 只回傳 `Q_geom` 樣本的共用幾何掃描（E8SIM-14B 改動 D：批次掃描路徑專用）。
///
/// 與 `scan_ln_phi_dsi_shared` 完全共用同一條幾何/累加路徑，只是不再逐頂點算
/// `<diag/vol>`（Stage 1 落盤只用到 `dsi_amp`）。Q 樣本與完整版逐位元相同。
pub fn scan_ln_phi_dsi_shared_weighted(
    knobs: &GeomKnobVector,
    windows: &[WindowSpec],
    config: &DsiConfig,
) -> Result<Vec<Vec<f64>>, DsiError> {
    let rows = scan_ln_phi_dsi_shared_impl(knobs, windows, config, false)?;
    Ok(rows.into_iter().map(|(q_samples, _)| q_samples).collect())
}

/// 共用幾何掃描的單一實作（`want_mean_diag` 決定是否同時算 `<diag/vol>`）。
///
/// E8SIM-14B 改動 D：外層 `pool_geom` 已對幾何組做 `groups.par_iter()`；此處
/// 仍以跨尺度平行攤平工作量，但每個平行任務以 `map_init` 持有一份
/// `VoronoiScratch`，逐相子（以及同一任務內的多個尺度）複用零配置工作區。
fn scan_ln_phi_dsi_shared_impl(
    knobs: &GeomKnobVector,
    windows: &[WindowSpec],
    config: &DsiConfig,
    want_mean_diag: bool,
) -> Result<Vec<PhaseSamples>, DsiError> {
    config.validate()?;
    let engine = D6LatticeEngine::new();
    let scales = scale_grid(config.n_s);
    let shifts = phason_shifts(config.m_ph, config.phason_radius);
    let phases = shifts.len() as f64;
    let rows: Vec<Result<Vec<(f64, f64)>, DsiError>> = scales
        .par_iter()
        .map_init(VoronoiScratch::new, |scratch, &scale_s| {
            let mut q_sums = vec![0.0_f64; windows.len()];
            let mut ud_sums = vec![0.0_f64; windows.len()];
            for c0 in &shifts {
                let ctx = EvalContext {
                    c_perp: [c0[0] * scale_s, c0[1] * scale_s, c0[2] * scale_s],
                    background: MetricBackground::Conformal { scale_s },
                };
                let geometry =
                    engine.build_geometry_weights_ready_with_scratch(knobs, &ctx, scratch)?;
                if !stage0_gate_weights_ready(&geometry).stage0_passed() {
                    return Err(DsiError::Stage0SanityFail);
                }
                for (index, window) in windows.iter().enumerate() {
                    if want_mean_diag {
                        let (q, ud) = geometry
                            .q_and_mean_diag(*window, scale_s)
                            .ok_or(DsiError::NonFiniteObservable)?;
                        q_sums[index] += q;
                        ud_sums[index] += ud;
                    } else {
                        let q = geometry
                            .q_geom_fast(*window, scale_s)
                            .ok_or(DsiError::NonFiniteObservable)?;
                        q_sums[index] += q;
                    }
                }
            }
            Ok(windows
                .iter()
                .enumerate()
                .map(|(index, _)| {
                    let ud = if want_mean_diag {
                        ud_sums[index] / phases
                    } else {
                        0.0
                    };
                    (q_sums[index] / phases, ud)
                })
                .collect())
        })
        .collect();
    let mut samples: Vec<(Vec<f64>, Vec<f64>)> = windows
        .iter()
        .map(|_| {
            (
                Vec::with_capacity(scales.len()),
                Vec::with_capacity(scales.len()),
            )
        })
        .collect();
    for row in rows {
        let row = row?;
        for (index, (q, ud)) in row.into_iter().enumerate() {
            samples[index].0.push(q);
            samples[index].1.push(ud);
        }
    }
    Ok(samples)
}

/// 由已完成的樣本序列組裝 bundle（單候選與共用掃描共用同一組裝邏輯）。
pub(crate) fn bundle_from_samples(
    q_samples: Vec<f64>,
    ud_samples: Vec<f64>,
) -> Result<DsiScanBundle, DsiError> {
    let weighted = summarize(&q_samples).ok_or(DsiError::NonFiniteObservable)?;
    let mean_diag_over_vol = summarize(&ud_samples).ok_or(DsiError::NonFiniteObservable)?;
    let endpoint_relative_gap = if weighted.mean != 0.0 {
        (q_samples[q_samples.len() - 1] - q_samples[0]).abs() / weighted.mean.abs()
    } else {
        f64::NAN
    };
    // 由 summarize 取得 min/max/mean 前已確認有限；此處直接比較端點位元。
    let endpoint_bitwise_equal = q_samples[0].to_bits() == q_samples[q_samples.len() - 1].to_bits();
    Ok(DsiScanBundle {
        weighted,
        mean_diag_over_vol,
        endpoint_relative_gap,
        endpoint_bitwise_equal,
    })
}

/// 由 `Q_geom` 樣本序列組裝 `DsiScan`（批次掃描路徑；不產生 `<diag/vol>`）。
pub fn scan_from_q_samples(q_samples: Vec<f64>) -> Result<DsiScan, DsiError> {
    summarize(&q_samples).ok_or(DsiError::NonFiniteObservable)
}

/// Stage-0 數值閘門（weights-ready 幾何版；只用 Voronoi 散度誤差）。
fn stage0_gate_weights_ready(geometry: &Stage1Geometry) -> NumericalSanityGate {
    NumericalSanityGate {
        voronoi_div_err: geometry.voronoi_divergence_error(),
        hermiticity_err: f64::NAN,
        gauge_cov_err: f64::NAN,
        m_gamma: f64::NAN,
    }
}

/// 對單一候選旋鈕執行完整 ln(phi)-DSI 掃描，同時回傳 TA `Q_geom` 與
/// Paper 6 幾何保真對照量 `<diag/vol>`（同一批幾何，不重複建幾何）。
///
/// 縮放點 j 以 rayon 平行計算；每個 j 內的相子迴圈保持固定順序，
/// 因此樣本逐位元可重現（與執行緒數無關）。
/// 任何掃描點的幾何失敗或 Voronoi 散度超標都會回傳錯誤（呼叫端視為 Stage 0 早停）。
pub fn scan_ln_phi_dsi_bundle(
    knobs: &GeomKnobVector,
    config: &DsiConfig,
) -> Result<DsiScanBundle, DsiError> {
    let window = WindowSpec {
        kind: knobs.window_kind,
        w0: knobs.w0,
        sigma_w: knobs.sigma_w,
    };
    let mut samples = scan_ln_phi_dsi_shared(knobs, &[window], config)?;
    let (q_samples, ud_samples) = samples
        .pop()
        .expect("single-window scan must return exactly one sample row");
    bundle_from_samples(q_samples, ud_samples)
}

/// 對單一候選旋鈕執行完整 ln(phi)-DSI 掃描（純幾何、無裁判）。
///
/// 成功時回傳 N_s + 1 個相位平均 `Q_geom` 樣本與 peak-to-peak 振幅（`dsi_amp`）。
pub fn scan_ln_phi_dsi(knobs: &GeomKnobVector, config: &DsiConfig) -> Result<DsiScan, DsiError> {
    scan_ln_phi_dsi_bundle(knobs, config).map(|bundle| bundle.weighted)
}

fn summarize(samples: &[f64]) -> Option<DsiScan> {
    if samples.len() < 2 {
        return None;
    }
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut sum = 0.0_f64;
    for &value in samples {
        if !value.is_finite() {
            return None;
        }
        min = min.min(value);
        max = max.max(value);
        sum += value;
    }
    let mean = sum / samples.len() as f64;
    if !(mean.is_finite() && mean != 0.0) {
        return None;
    }
    let amplitude = (max - min) / mean;
    amplitude.is_finite().then_some(DsiScan {
        samples: samples.to_vec(),
        amplitude,
        mean,
        min,
        max,
    })
}
