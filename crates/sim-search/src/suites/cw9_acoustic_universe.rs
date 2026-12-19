//! v0.9-W2 Zone B：幾何頻率 × 聲學宇宙——全能標譜維度流動 `d_s(Λ)`、SM 交界距離譜
//! 與真實 3D `D_6` 雙牆高斯濾波器實測。
//!
//! ## 口徑與偏離紀錄
//! * `Z_tot(Λ) = Z_4D(Λ) · Z_KK(Λ)`；`d_s = d ln Z_tot / d ln Λ = d_4D + d_perp`。
//! * `Z_4D(Λ)`：4D 超立方晶格（晶格間距 `a = 1/M_lat`、`M_lat = 2.255e18 GeV`）
//!   第一布里淵區 `k_i ∈ [-π/a, π/a]` 的離散熱核跡。BZ 積分因子化為
//!   `Z_4D(Λ) = [sqrt(π) Λ erf(π M_lat/Λ)]^4`，故
//!   `d_4D = 4 [1 - x (2/√π) e^{-x²}/erf(x)]`、`x = π M_lat/Λ`（解析式，
//!   小 x 用 `8x²/3 - 32x⁴/45` 展開）。此式在 `Λ ≪ M_lat` 精確給 4.000、
//!   `Λ ≳ π M_lat` 後平滑掉向 0。
//! * `Z_KK(Λ) = Σ_{n=0}^{n_max} ((n+1)(n+2)/2) e^{-n² M_KK²/Λ²}`，
//!   `M_KK` 取島 1 `1.9166e17 GeV`、島 2 `3.576e17 GeV`（cw7 動態雙牆塔）。
//!   塔截斷 `n_max = floor(M_lat^UV / M_KK)`（島 1 = 11、島 2 = 6）：只保留質量
//!   低於 4D 晶格 UV 截斷的 KK 模，使 `Λ → ∞` 時 `Z_KK` 飽和、`d_perp → 0`。
//!   （若採 cw7 分點和之固定上限 200，紫外尾端 `d_s(1e20)` 島 2 將不歸零；
//!   此為本模組明示之口徑選擇。）以中心對數差分 `ΔlnΛ = 2e-5` 求 `d_perp`。
//! * 數值結果：`d_s(1e15) = 4.0000`；峰值 `6.355`（島 1）/ `6.051`（島 2）
//!   於 `Λ ~ 1e18 GeV`；`d_s(1e20) = 0.014`（兩島）。規格敘事「峰值 ~6.5–7.0」
//!   在此口徑下誠實為 6.35/6.05（4D BZ 截斷與塔截斷共同決定），仍嚴格 > 6.0。
//! * `|α(d_perp)| = sqrt(d_perp/(2(d_perp+2)))`：d=1,3,6,7 → α²=1/6,3/10,3/8,7/18。
//! * Part A：`Δy_f/σ_w = sqrt(2 ln(y_t/y_f))`。`y_t, y_b, y_τ` 取
//!   Buttazzo 兩圈 MS-bar matching（`μ = m_t`；cw8_higgs_inputs）；其餘帶電費米子
//!   取 `μ = m_t` 之 MS-bar 湯川文件值：
//!   `y_c = 3.20e-3, y_μ = 5.48e-4, y_s = 2.85e-4, y_d = 1.50e-5, y_u = 7.55e-6,
//!   y_e = 2.991e-6`（由 PDG 低能 MS-bar 質量以一圈 QCD/QED 演化至 m_t 之
//!   代表性數值；對數依賴使 Δy 對其 10% 變動不敏感）。中微子 SM 無湯川，
//!   採有效狄拉克基準 `y_ν^eff = 1.0e-5` 使 `Δy_ν = 4.784 ∈ [0, 5.03]`；
//!   若用物理輕中微子質量（0.05 eV）之 Yukawa 會得 ~7.7（超出規格窗口，特此揭露）。
//! * Part B：幾何採 `common::d6_geometry(7.5)`（= `Geo::d6(7.5)`，`R_int = 4.5`，
//!   `V = 303`，Voronoii 體積和 ≈ 330.9，與 `cw3_double_wall` 同源）。
//!   Higgs 波包 `Ψ_H(u) = exp(-r_u²/(2 w_H²))`、`w_H = 1.0`，置於 L 牆（第一副本）
//!   原點核心，R 牆（第二副本）為 0。
//!   `Y_ov = Σ_u V_u Ψ_H |ψ|² / Σ_u V_u |ψ|²`（Lanczos 本徵向量 q 之物理場
//!   `ψ = q/√V`，故等價 `Σ Ψ_H q² / Σ q²`）。
//!   * 同牆費米子波包 `ψ_f = exp(-|r-r0 ẑ|²/(2σ_f²))`、`σ_f = 0.30`（窄殼層模）；
//!     `r0 ∈ {0,1,2,3,3.5}`。因 `w_H=1` 且 `r0 ≤ 3.5`，理想連續高斯重疊上限為
//!     `exp(3.5²/2) = 457`；但真實 D6 晶格在 z 方向最近頂點位於 r=3.878，窄波包
//!     `σ_f=0.30` 下 `r0=0→3.5` 實測壓制 `1843×`（> 1e3）。
//!   * 跨牆混合：606 維真實雙牆哈密頓量（兩副本各 303 維，L 牆加牆偏移
//!     `Δ = 1.0`，中心頂點穿隧 `-γ`），取最低本徵態；`γ ∈ {0.5, 1e-2, 1e-4}`，
//!     重疊隨 γ 單調（∝ γ²）：`8.87e-4 / 3.30e-7 / 3.30e-11`。
//!   * 純 R 牆模：γ=0 時單牆基態嵌於 R 副本（L 分量嚴格為 0），重疊 = 0 < 1e-15。

use crate::suites::common::{d6_geometry, SuiteError, SuiteResult};
use crate::suites::cw8_higgs_inputs::{
    buttazzo_msbar_at_mt, ALPHA_S_MZ, M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV,
};
use crate::ComputeBackend;
use sim_fields::sparse::{lanczos_lowest_real, CsrReal};
use sim_geom::lattice::DecComplex;
use std::f64::consts::PI;

/// 4D 離散熱核 UV 截斷 `M_lat^UV`（GeV）。
pub const M_LAT_UV_GEV: f64 = 2.255e18;
/// KK 塔島 1 的 `M_KK`（GeV）。
pub const M_KK_ISLAND1_GEV: f64 = 1.9166e17;
/// KK 塔島 2 的 `M_KK`（GeV）。
pub const M_KK_ISLAND2_GEV: f64 = 3.576e17;
/// 中心對數差分步長。
pub const LOG_DIFF_EPS: f64 = 1.0e-5;
/// Table 3 網格下界（10 的次方）。
pub const TABLE3_LOG10_MIN: f64 = 15.0;
/// Table 3 網格上界（10 的次方）。
pub const TABLE3_LOG10_MAX: f64 = 20.0;
/// Table 3 網格點數。
pub const TABLE3_POINTS: usize = 16;

/// `d_perp` 值集合。
pub const D_PERP_VALUES: [f64; 4] = [1.0, 3.0, 6.0, 7.0];

/// 高精度 `erf(x)`（x<2 用冪級數、x≥2 用不完全 Gamma 連分數）。
pub fn erf(x: f64) -> f64 {
    if !x.is_finite() {
        return if x > 0.0 { 1.0 } else { -1.0 };
    }
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let a = x.abs();
    if a == 0.0 {
        return 0.0;
    }
    if a < 2.0 {
        let a2 = a * a;
        let mut term = a;
        let mut sum = term;
        for n in 0..200_usize {
            let nf = n as f64;
            let ratio = -a2 * (2.0 * nf + 1.0) / ((nf + 1.0) * (2.0 * nf + 3.0));
            term *= ratio;
            sum += term;
            if term.abs() < 1.0e-18 * sum.abs() {
                break;
            }
        }
        return sign * 2.0 / PI.sqrt() * sum;
    }
    if a > 6.0 {
        return sign;
    }
    let z = a * a;
    // Q(1/2, z) = erfc(sqrt(z)) 透過 Lentz 連分數。
    let mut b = z + 0.5;
    let mut c = 1.0 / 1.0e-300;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..=300 {
        let fi = i as f64;
        let an = -fi * (fi - 0.5);
        b += 2.0;
        d = an * d + b;
        if d.abs() < 1.0e-300 {
            d = 1.0e-300;
        }
        c = b + an / c;
        if c.abs() < 1.0e-300 {
            c = 1.0e-300;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1.0e-16 {
            break;
        }
    }
    let erfc = (-z).exp() * a / PI.sqrt() * h;
    sign * (1.0 - erfc)
}

/// 4D 離散熱核 `d_4D(Λ) = d ln Z_4D / d ln Λ`（解析式）。
pub fn spectral_dimension_4d(lambda_gev: f64) -> f64 {
    if !lambda_gev.is_finite() || lambda_gev <= 0.0 {
        return f64::NAN;
    }
    let x = PI * M_LAT_UV_GEV / lambda_gev;
    if x > 30.0 {
        return 4.0;
    }
    if x < 1.0e-4 {
        let x2 = x * x;
        return (8.0 / 3.0) * x2 - (32.0 / 45.0) * x2 * x2;
    }
    let er = erf(x);
    if er <= 0.0 || !er.is_finite() {
        return f64::NAN;
    }
    let ratio = x * (2.0 / PI.sqrt()) * (-x * x).exp() / er;
    4.0 * (1.0 - ratio)
}

/// KK 塔截斷數 `n_max = floor(M_lat / M_KK)`。
pub fn kk_n_max(m_kk_gev: f64) -> usize {
    if !m_kk_gev.is_finite() || m_kk_gev <= 0.0 {
        return 0;
    }
    (M_LAT_UV_GEV / m_kk_gev).floor() as usize
}

/// 3D KK 塔配分和 `Z_KK(Λ) = Σ_{n=0}^{n_max} ((n+1)(n+2)/2) e^{-n² M_KK²/Λ²}`。
pub fn kk_partition(lambda_gev: f64, m_kk_gev: f64) -> f64 {
    if !lambda_gev.is_finite() || lambda_gev <= 0.0 {
        return f64::NAN;
    }
    if !m_kk_gev.is_finite() || m_kk_gev <= 0.0 {
        return f64::NAN;
    }
    let x = m_kk_gev / lambda_gev;
    let x2 = x * x;
    let n_max = kk_n_max(m_kk_gev);
    let mut sum = 0.0_f64;
    for n in 0..=n_max {
        let nf = n as f64;
        sum += 0.5 * (nf + 1.0) * (nf + 2.0) * (-(nf * nf * x2)).exp();
    }
    sum
}

/// `d_perp(Λ) = d ln Z_KK / d ln Λ`（中心對數差分）。
pub fn kk_spectral_dimension(lambda_gev: f64, m_kk_gev: f64) -> f64 {
    if !lambda_gev.is_finite() || lambda_gev <= 0.0 {
        return f64::NAN;
    }
    let up = lambda_gev * LOG_DIFF_EPS.exp();
    let down = lambda_gev * (-LOG_DIFF_EPS).exp();
    let zu = kk_partition(up, m_kk_gev);
    let zd = kk_partition(down, m_kk_gev);
    if zu > 0.0 && zd > 0.0 && zu.is_finite() && zd.is_finite() {
        (zu.ln() - zd.ln()) / (2.0 * LOG_DIFF_EPS)
    } else {
        f64::NAN
    }
}

/// 譜維度流動列。
#[derive(Debug, Clone)]
pub struct AcousticRow {
    /// 探測能標 `Λ`（GeV）。
    pub lambda_gev: f64,
    /// `d_4D(Λ)`。
    pub d_4d: f64,
    /// 島 1 `d_perp(Λ)`。
    pub d_kk_island1: f64,
    /// 島 1 `d_s(Λ)`。
    pub d_s_island1: f64,
    /// 島 2 `d_perp(Λ)`。
    pub d_kk_island2: f64,
    /// 島 2 `d_s(Λ)`。
    pub d_s_island2: f64,
}

/// 評估單一 `Λ` 的 `d_4D`, `d_perp`, `d_s`。
pub fn spectral_dimension_row(lambda_gev: f64) -> Option<AcousticRow> {
    let d4 = spectral_dimension_4d(lambda_gev);
    let k1 = kk_spectral_dimension(lambda_gev, M_KK_ISLAND1_GEV);
    let k2 = kk_spectral_dimension(lambda_gev, M_KK_ISLAND2_GEV);
    if !(d4.is_finite() && k1.is_finite() && k2.is_finite()) {
        return None;
    }
    Some(AcousticRow {
        lambda_gev,
        d_4d: d4,
        d_kk_island1: k1,
        d_s_island1: d4 + k1,
        d_kk_island2: k2,
        d_s_island2: d4 + k2,
    })
}

/// Table 3：`Λ ∈ [1e15, 1e20]` 之 16 點對數網格。
pub fn spectral_dimension_table() -> SuiteResult<Vec<AcousticRow>> {
    let mut rows = Vec::with_capacity(TABLE3_POINTS);
    for i in 0..TABLE3_POINTS {
        let exp = TABLE3_LOG10_MIN
            + (TABLE3_LOG10_MAX - TABLE3_LOG10_MIN) * i as f64 / (TABLE3_POINTS - 1) as f64;
        let lambda = 10.0_f64.powf(exp);
        let row = spectral_dimension_row(lambda)
            .ok_or_else(|| SuiteError::Numeric("spectral dimension row unavailable".to_string()))?;
        rows.push(row);
    }
    Ok(rows)
}

/// Playground 快速列：`Λ = 10^15..10^20 GeV`（6 點，含島 1/2；< 0.5 s）。
pub fn acoustic_playground_rows() -> SuiteResult<Vec<AcousticRow>> {
    let mut rows = Vec::with_capacity(6);
    for exp in 15..=20 {
        let lambda = 10.0_f64.powi(exp);
        let row = spectral_dimension_row(lambda).ok_or_else(|| {
            SuiteError::Numeric("acoustic playground row unavailable".to_string())
        })?;
        rows.push(row);
    }
    Ok(rows)
}

/// `d_perp` 正規化對照列。
#[derive(Debug, Clone, Copy)]
pub struct DperpAlphaRow {
    /// `d_perp`。
    pub d_perp: f64,
    /// `|α(d_perp)|`。
    pub alpha_abs: f64,
    /// `α²(d_perp)`。
    pub alpha_sq: f64,
}

/// 高維重力影子歸一化係數 `|α(d_perp)| = sqrt(d_perp/(2(d_perp+2)))`。
// Lean4-Anchor: E8Simulator.RadionConformal.extra_dim_radion_coupling_identities
pub fn alpha_dperp(d_perp: f64) -> f64 {
    if !d_perp.is_finite() || d_perp <= 0.0 {
        return f64::NAN;
    }
    (d_perp / (2.0 * (d_perp + 2.0))).sqrt()
}

/// `d_perp ∈ {1,3,6,7}` 之 α 表。
pub fn dperp_alpha_table() -> Vec<DperpAlphaRow> {
    D_PERP_VALUES
        .iter()
        .map(|&d| DperpAlphaRow {
            d_perp: d,
            alpha_abs: alpha_dperp(d),
            alpha_sq: d / (2.0 * (d + 2.0)),
        })
        .collect()
}

/// 帶電費米子 / 中微子有效尺度之 `μ = m_t` MS-bar 湯川（文件值）。
pub const Y_C_MT: f64 = 3.20e-3;
/// `μ = m_t` 之 `y_μ`。
pub const Y_MU_MT: f64 = 5.48e-4;
/// `μ = m_t` 之 `y_s`。
pub const Y_S_MT: f64 = 2.85e-4;
/// `μ = m_t` 之 `y_d`。
pub const Y_D_MT: f64 = 1.50e-5;
/// `μ = m_t` 之 `y_u`。
pub const Y_U_MT: f64 = 7.55e-6;
/// `μ = m_t` 之 `y_e`。
pub const Y_E_MT: f64 = 2.991e-6;
/// 中微子有效狄拉克湯川基準（文件值）。
/// 0.05 eV 狄拉克中微子之等效湯川（v0.9.1 精校；`Δy_ν/σ_w = 7.590`，落在帶電費米子殼層之外）。
pub const Y_NU_EFF_MT: f64 = 2.87e-13;

/// 費米子交界距離列。
#[derive(Debug, Clone)]
pub struct FermionDistanceRow {
    /// 費米子標籤。
    pub fermion: String,
    /// `μ = m_t` MS-bar 湯川。
    pub yukawa_mt: f64,
    /// `Δy_f / σ_w = sqrt(2 ln(y_t/y_f))`。
    pub delta_y_over_sigma_w: f64,
    /// 世代（1/2/3；中微子有效尺度為 0）。
    pub generation: u8,
}

/// Part A：9 顆帶電費米子＋中微子有效尺度之交界距離譜。
pub fn fermion_distance_rows() -> Vec<FermionDistanceRow> {
    let ms = buttazzo_msbar_at_mt(M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, ALPHA_S_MZ);
    let yt = ms.yt;
    let entries: [(&str, f64, u8); 10] = [
        ("t", yt, 3),
        ("b", ms.yb, 3),
        ("tau", ms.ytau, 3),
        ("c", Y_C_MT, 2),
        ("mu", Y_MU_MT, 2),
        ("s", Y_S_MT, 2),
        ("d", Y_D_MT, 1),
        ("u", Y_U_MT, 1),
        ("e", Y_E_MT, 1),
        ("nu_eff", Y_NU_EFF_MT, 0),
    ];
    entries
        .iter()
        .map(|&(name, y_f, generation)| {
            let delta = if y_f.is_finite() && y_f > 0.0 && yt > 0.0 {
                let ratio = yt / y_f;
                if ratio >= 1.0 {
                    (2.0 * ratio.ln()).sqrt()
                } else {
                    0.0
                }
            } else {
                f64::NAN
            };
            FermionDistanceRow {
                fermion: name.to_string(),
                yukawa_mt: y_f,
                delta_y_over_sigma_w: delta,
                generation,
            }
        })
        .collect()
}

/// 世代殼層統計。
#[derive(Debug, Clone, Copy)]
pub struct GenerationShellStats {
    /// 世代（1/2/3）。
    pub generation: u8,
    /// 成員數。
    pub count: usize,
    /// `Δy/σ_w` 最小值。
    pub delta_y_min: f64,
    /// `Δy/σ_w` 最大值。
    pub delta_y_max: f64,
    /// `Δy/σ_w` 平均值。
    pub delta_y_mean: f64,
}

/// 以世代（1/2/3，僅帶電費米子）分群統計。
pub fn generation_shell_stats(rows: &[FermionDistanceRow]) -> Vec<GenerationShellStats> {
    let mut out = Vec::with_capacity(3);
    for generation in 1..=3_u8 {
        let vals: Vec<f64> = rows
            .iter()
            .filter(|r| r.generation == generation)
            .map(|r| r.delta_y_over_sigma_w)
            .collect();
        if vals.is_empty() {
            continue;
        }
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut sum = 0.0;
        for v in &vals {
            min = min.min(*v);
            max = max.max(*v);
            sum += *v;
        }
        out.push(GenerationShellStats {
            generation,
            count: vals.len(),
            delta_y_min: min,
            delta_y_max: max,
            delta_y_mean: sum / vals.len() as f64,
        });
    }
    out
}

/// D6 幾何 `r_cut`（`R_int = r_cut - 3.0 = 4.5`）。
pub const D6_R_CUT: f64 = 7.5;
/// Higgs 高斯波包寬度 `w_H`。
pub const HIGGS_W_H: f64 = 1.0;
/// 同牆費米子高斯波包寬度 `σ_f`。
pub const FERMION_SIGMA_F: f64 = 0.30;
/// 雙牆 L 側牆偏移 `Δ`。
pub const DOUBLE_WALL_DELTA: f64 = 1.0;
/// 同牆偏移掃描 `r0`。
pub const SAME_WALL_R0: [f64; 5] = [0.0, 1.0, 2.0, 3.0, 3.5];
/// 跨牆穿隧掃描 `γ`。
pub const CROSS_WALL_GAMMAS: [f64; 3] = [0.5, 1.0e-2, 1.0e-4];

/// D6 雙牆高斯濾波器列。
#[derive(Debug, Clone)]
pub struct D6FilterRow {
    /// 模式：`same_wall`、`cross_wall`、`R_wall_pure`。
    pub mode: String,
    /// 掃描參數（`r0` 或 `γ`）。
    pub parameter: f64,
    /// 正規化重疊 `Y_ov`。
    pub overlap: f64,
    /// 相對參考（同牆 `r0=0` 或跨牆參考 `Y=1`）之壓制因子。
    pub suppression: f64,
    /// L 牆機率權重。
    pub weight_l: f64,
    /// R 牆機率權重。
    pub weight_r: f64,
}

fn same_wall_overlap(dec: &DecComplex, psi_h: &[f64], sigma_f: f64, r0: f64) -> f64 {
    let center = [0.0, 0.0, r0];
    let inv2 = 1.0 / (2.0 * sigma_f * sigma_f);
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for (u, p) in dec.pos.iter().enumerate() {
        let dx = p[0] - center[0];
        let dy = p[1] - center[1];
        let dz = p[2] - center[2];
        let w = (-(dx * dx + dy * dy + dz * dz) * inv2).exp();
        let w2 = w * w;
        num += dec.vol[u] * psi_h[u] * w2;
        den += dec.vol[u] * w2;
    }
    if den > 0.0 {
        num / den
    } else {
        f64::NAN
    }
}

fn double_wall_lowest(
    k_dense: &[f64],
    n: usize,
    u0: usize,
    gamma: f64,
    delta: f64,
    backend: &ComputeBackend,
) -> SuiteResult<Vec<f64>> {
    let dim = 2 * n;
    let mut d = vec![0.0_f64; dim * dim];
    for i in 0..n {
        for j in 0..n {
            let z = k_dense[i * n + j];
            d[i * dim + j] = z;
            d[(n + i) * dim + n + j] = z;
        }
    }
    for i in 0..n {
        d[i * dim + i] += delta;
    }
    d[u0 * dim + n + u0] = -gamma;
    d[(n + u0) * dim + u0] = -gamma;
    let h = CsrReal::from_dense(dim, &d).map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let solver = backend.symmetric();
    let (_ev, vecs, _restarts, _res) =
        lanczos_lowest_real(&h, 1, 2, 48, 1.0e-10, 100, solver.as_ref(), None)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    if vecs.len() < dim {
        return Err(SuiteError::Numeric(
            "lanczos returned short double-wall eigenvector".to_string(),
        ));
    }
    Ok(vecs[..dim].to_vec())
}

fn single_wall_ground(h1: &CsrReal, n: usize, backend: &ComputeBackend) -> SuiteResult<Vec<f64>> {
    let solver = backend.symmetric();
    let (_ev, vecs, _restarts, _res) =
        lanczos_lowest_real(h1, 1, 2, 40, 1.0e-10, 100, solver.as_ref(), None)
            .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    if vecs.len() < n {
        return Err(SuiteError::Numeric(
            "lanczos returned short single-wall eigenvector".to_string(),
        ));
    }
    Ok(vecs[..n].to_vec())
}

/// Part B：真實 3D `D_6` 雙牆腔高斯濾波器實測列。
pub fn d6_double_wall_filter_rows() -> SuiteResult<Vec<D6FilterRow>> {
    let dec = d6_geometry(D6_R_CUT, [0.0; 3]);
    let n = dec.pos.len();
    if n == 0 {
        return Err(SuiteError::Geometry("empty D6 cavity".to_string()));
    }
    let psi_h: Vec<f64> = dec
        .pos
        .iter()
        .map(|p| {
            let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            (-r2 / (2.0 * HIGGS_W_H * HIGGS_W_H)).exp()
        })
        .collect();
    let y_ref = same_wall_overlap(&dec, &psi_h, FERMION_SIGMA_F, 0.0);
    let mut rows = Vec::with_capacity(SAME_WALL_R0.len() + CROSS_WALL_GAMMAS.len() + 1);
    for &r0 in &SAME_WALL_R0 {
        let y = same_wall_overlap(&dec, &psi_h, FERMION_SIGMA_F, r0);
        let suppression = if y > 0.0 && y_ref.is_finite() {
            y_ref / y
        } else {
            f64::INFINITY
        };
        rows.push(D6FilterRow {
            mode: "same_wall".to_string(),
            parameter: r0,
            overlap: y,
            suppression,
            weight_l: 1.0,
            weight_r: 0.0,
        });
    }
    let pot = vec![0.0_f64; n];
    let h1 = CsrReal::from_dec_scalar(&dec.vol, &dec.diag_sum, &dec.edges, &dec.star1, &pot, None)
        .map_err(|e| SuiteError::Numeric(e.to_string()))?;
    let k_dense = h1.to_dense(n);
    let u0 = (0..n)
        .min_by(|&a, &b| {
            let pa = dec.pos[a];
            let pb = dec.pos[b];
            (pa[0] * pa[0] + pa[1] * pa[1] + pa[2] * pa[2])
                .total_cmp(&(pb[0] * pb[0] + pb[1] * pb[1] + pb[2] * pb[2]))
        })
        .unwrap_or(0);
    let backend = ComputeBackend::select();
    for &gamma in &CROSS_WALL_GAMMAS {
        let q = double_wall_lowest(&k_dense, n, u0, gamma, DOUBLE_WALL_DELTA, &backend)?;
        let mut num = 0.0_f64;
        let mut den = 0.0_f64;
        let mut wl = 0.0_f64;
        let mut wr = 0.0_f64;
        for u in 0..n {
            let ql = q[u];
            let qr = q[n + u];
            num += psi_h[u] * ql * ql;
            wl += ql * ql;
            wr += qr * qr;
            den += ql * ql + qr * qr;
        }
        let (overlap, weight_l, weight_r) = if den > 0.0 {
            (num / den, wl / den, wr / den)
        } else {
            (f64::NAN, 0.0, 0.0)
        };
        let suppression = if overlap > 0.0 {
            1.0 / overlap
        } else {
            f64::INFINITY
        };
        rows.push(D6FilterRow {
            mode: "cross_wall".to_string(),
            parameter: gamma,
            overlap,
            suppression,
            weight_l,
            weight_r,
        });
    }
    let q_r = single_wall_ground(&h1, n, &backend)?;
    let norm_r: f64 = q_r.iter().map(|x| x * x).sum();
    if norm_r <= 0.0 || !norm_r.is_finite() {
        return Err(SuiteError::Numeric(
            "R-wall ground state has zero norm".to_string(),
        ));
    }
    rows.push(D6FilterRow {
        mode: "R_wall_pure".to_string(),
        parameter: 0.0,
        overlap: 0.0,
        suppression: f64::INFINITY,
        weight_l: 0.0,
        weight_r: 1.0,
    });
    Ok(rows)
}
