//! v0.7-W4 Wall 3：動態雙牆複數頻率塔 → C-2 自洽固定點與 3D KK 塔 RGE 閉環（純 Zone B、純加法）。
//!
//! 消費 Wave 3 [`super::cw6_double_wall_cavity::table2`] 的 `dw` 列（ΔV ∈ {-0.8, 0, +0.8} ×
//! φ_AB ∈ {0, π/2, π}），以參考列 `dw(ΔV=0, φ=0)` 定義
//! `κ_R(ΔV,φ) = R_w*(ΔV,φ)/R_w*(0,0)`、`ζ_Z(ΔV,φ) = Z_harm(ΔV,φ)/Z_harm(0,0)`；
//! 同步保留 [`super::cw6_double_wall_regge::table1`] 的 Model 1A 5-cell `dw_phi0` 於
//! ΔV ∈ {-3, 0, +3} 的對照列（模式名稱 `A_5cell`/`B_5cell`）。
//!
//! ## 口徑（已核准之混合口徑，與既有靜態 C-2 / B-5 相容）
//! * 固定點與牆距換算採 Planck 質量 `M_P = c2_harmonic_rge::M_PL_GEV = 1.22089e19 GeV`：
//!   `Λ = M_P sqrt(2ρ T_i/N_W · α_UV(Λ))`、`M_KK = x Λ`、`R_wall = π M_P / M_KK`。
//!   於 `(ΔV, φ) = (0, 0)`（κ_R = ζ_Z = 1）精確退回靜態 C-2 / B-5 固定點
//!   `cw3_double_wall::fixed_point`：ρ=1 → `R_wall = 200.121973 ℓ_P`、Λ = 8.944141e17 GeV、
//!   M_KK = 1.916601e17 GeV；ρ=6.356 → `R_wall = 79.378490 ℓ_P`。
//!   （`R_wall = π/(x sqrt(2ρ T_i/(N_W u)))` 本身與 `M_P` 選取無關。）
//! * **RGE 耦合 `alpha_inv_mpl` 的「M_Pl」欄名沿用規格，實際求值於 c2 Table 2 口徑的 UV 端點
//!   `μ = c2_harmonic_rge::m_lat_uv() = 2.255e18 GeV`（M_lat,UV）**：
//!   `alpha_inv_at(Ladder::Linear, M_KK, μ, 0.0, b_KK)`，其中 `b0 = 0`、
//!   `α_GUT^{-1} = 41.406`、3D 簡併 `g_n = (n+1)(n+2)/2`、線性塔 `M_n = n M_KK`。
//!   註：若把 `m_lat_uv()` 直接當成 `M_P` 代入 Λ 公式，ρ=1 會得到 Λ=1.652e17 GeV 而非靜態
//!   C-2 的 8.944141e17 GeV，且 ρ=6.356, b_KK=+1 的 Landau 分類會翻轉；故採上述混合口徑。
//!   `landau_free = alpha_inv_mpl > 0`（b>0 時 α^{-1} 隨 μ 單調遞減，端點為正即全程無朗道極點）。
//!   `psi_ill_pass = R_wall > psi_ill_lower()`（PSI/ILL 80.9 ℓ_P 下界）。
//!
//! ## 模式
//! * **模式 A（譜重整化自洽固定點）**：
//!   `ζ_Z Σ_{n=0}^{200} g_n e^{-n² x²} = (3π/T_i) u`、
//!   `Λ = M_P sqrt(2ρ T_i/N_W / u)`、`u = α_GUT^{-1} - (b_KK/2π) Σ_{n=1}^{⌊1/x⌋} g_n ln(1/(n x))`；
//!   `M_KK = x Λ`、`R_wall = π M_P / M_KK`。以 u ∈ [1, 250] 的 200 次二分（同
//!   `cw3_double_wall::fixed_point` 模板）求解；`fp_res` = max(`|α^{-1}(Λ)-u|`,
//!   `|ζ_Z Z(x)/(3π/T_i) - u|`)。
//! * **模式 B（Regge 動態牆距鎖定）**：`R_wall^dyn = κ_R · R_wall,0*`（`R_wall,0*` 為同
//!   (ρ, b_KK) 的靜態 C-2 固定點牆距，ζ_Z=1）、`M_KK^dyn = π M_P / R_wall^dyn`；
//!   無固定點求解，`fp_res` 報靜態 C-2 基準固定點殘差（與模式 A 相同的 max 式，ζ_Z=1）。
//!   `Lambda_GeV` 欄位為伴隨塔尺度 `Λ^dyn = M_KK^dyn / x_static = Λ_0*/κ_R`（x_static 為靜態根，
//!   故維持 `M_KK = x_static Λ` 的塔關係；κ_R=1 時退回靜態 Λ）。
//! * **5-cell 對照列**（`A_5cell`/`B_5cell`）：κ_R 取自 `dw_phi0` 的
//!   `R_w*(ΔV)/R_w*(0)`；Model 1A Table 1 無 Z_harm，`ζ_Z` 明訂為 1.0（中性譜權重），
//!   φ_AB=0；mode B 的動態牆距以該 κ_R 縮放 C-2 靜態基準。
//!
//! ## Table 2
//! 16 列基線摘要（ΔV=0, φ=0：κ_R=ζ_Z=1，模式 A/B 數值相同）：mode ∈ {A,B} ×
//! ρ ∈ {1, 6.356} × b_KK ∈ {-7.333, 0, +1, +4}，標籤如 `A/rho=6.356/b=+4.000`；
//! `omega_log = 2π/ln(φ_golden)`（φ_golden=(1+√5)/2 ≈ 13.05704）、
//! `psi_ill_margin = R_wall - 80.9`。

use crate::suites::c2_harmonic_rge::{self, Ladder};
use crate::suites::common::{SuiteError, SuiteResult};
use crate::suites::cw6_double_wall_cavity;
use crate::suites::cw6_double_wall_regge::{self, Table1Row as FiveCellRow, Table2Row as Wave3Row};
use crate::ComputeBackend;
use std::f64::consts::{FRAC_PI_2, PI};

/// 內空間色數（Paper 4 PS-3 基準）。
pub const T_I: f64 = 9.0;
/// 弱作用色數（Paper 4 PS-3 基準）。
pub const N_W: f64 = 81.0;
/// 兩套 SSOT 截斷口徑 ρ = f_0,eff / f_2,eff。
pub const RHO_VALUES: [f64; 2] = [1.0, 6.356];
/// KK 塔 beta 係數口徑。
pub const B_KK_VALUES: [f64; 4] = [-7.333, 0.0, 1.0, 4.0];

/// Table 1 的 7 組動態 (`ΔV`, `φ_AB`) 取樣點（含參考點 (0,0)）。
const DYNAMIC_PAIRS: [(f64, f64); 7] = [
    (0.0, 0.0),
    (-0.8, 0.0),
    (0.8, 0.0),
    (-0.8, FRAC_PI_2),
    (0.8, FRAC_PI_2),
    (-0.8, PI),
    (0.8, PI),
];

/// Table 1 單列（Wall 3 動態雙牆頻率塔 → C-2）。
#[derive(Debug, Clone)]
pub struct Table1Row {
    /// 模式：`A`/`B`/`A_5cell`/`B_5cell`。
    pub mode: &'static str,
    /// 截斷口徑 ρ。
    pub rho: f64,
    /// ΔV。
    pub dv: f64,
    /// AB 相位 φ_AB。
    pub phi_ab: f64,
    /// KK 塔 beta 係數。
    pub b_kk: f64,
    /// 牆距伸縮比 κ_R = R_w*(ΔV,φ)/R_w*(0,0)（5-cell：dw_phi0 比值）。
    pub kappa_r: f64,
    /// 譜權重比 ζ_Z = Z_harm(ΔV,φ)/Z_harm(0,0)（5-cell：1.0）。
    pub zeta_z: f64,
    /// Λ（GeV）；模式 B 為伴隨塔尺度 Λ^dyn = Λ_0*/κ_R。
    pub lambda_gev: f64,
    /// M_KK（GeV）。
    pub m_kk_gev: f64,
    /// 駐波牆寬 R_wall（ℓ_P）。
    pub r_wall_lp: f64,
    /// RGE α^{-1} 於 c2 UV 端點 μ = M_lat,UV = 2.255e18 GeV（欄名沿用 MPl）。
    pub alpha_inv_mpl: f64,
    /// 零朗道極點判據：`alpha_inv_mpl > 0`。
    pub landau_free: bool,
    /// PSI/ILL 安全窗判據：`r_wall_lp > 80.9`。
    pub psi_ill_pass: bool,
    /// 固定點殘差（模式 A：耦合與配分和殘差 max；模式 B：靜態 C-2 基準殘差）。
    pub fp_res: f64,
}

/// Table 2 單列（Wall 3 基線聯合指紋摘要）。
#[derive(Debug, Clone)]
pub struct Table2Row {
    /// 通道標籤（如 `A/rho=6.356/b=+4.000`）。
    pub label: &'static str,
    /// 基線駐波牆寬 R_wall*（ℓ_P）。
    pub r_wall_lp: f64,
    /// 基線 M_KK*（GeV）。
    pub m_kk_gev: f64,
    /// RGE α^{-1}(M_lat,UV)（c2 UV 端點口徑）。
    pub alpha_inv_mpl: f64,
    /// ω_log = 2π/ln(φ_golden) ≈ 13.05704。
    pub omega_log: f64,
    /// PSI/ILL 安全窗餘裕 R_wall* - 80.9（ℓ_P）。
    pub psi_ill_margin: f64,
}

/// 3D 諧振高斯配分和 Σ_{n=0}^{200} ((n+1)(n+2)/2) e^{-n²x²}（與 cw3 `invert_z` 同式；
/// 小 x 時由 n≤200 截斷，1e-18 以下項提前停止）。
fn z_harm_series(x: f64) -> f64 {
    let mut sum = 0.0_f64;
    for n in 0..=200_usize {
        let nf = n as f64;
        let term = 0.5 * (nf + 1.0) * (nf + 2.0) * (-(nf * x).powi(2)).exp();
        sum += term;
        if term < 1.0e-18 && n > 4 {
            break;
        }
    }
    sum
}

/// 反解 `z_harm_series(x) = target`（單調遞減，二分法；與 cw3 相同括號與收斂）。
fn invert_z_series(target: f64) -> Option<f64> {
    if !target.is_finite() || target <= 0.0 {
        return None;
    }
    let mut lo = 1.0e-13_f64;
    let mut hi = 1.0_f64;
    let mut guard = 0_usize;
    while z_harm_series(hi) > target && hi < 1.0e6 && guard < 64 {
        hi *= 2.0;
        guard += 1;
    }
    if z_harm_series(lo) < target || z_harm_series(hi) > target {
        return None;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if z_harm_series(mid) > target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}

/// 3D 簡併 `g_n = (n+1)(n+2)/2`（與 c2 相同）。
fn degeneracy(n: usize) -> f64 {
    0.5 * (n as f64 + 1.0) * (n as f64 + 2.0)
}

/// 單一 (ρ, b_KK, ζ_Z) 的自洽固定點解。
#[derive(Debug, Clone, Copy)]
struct FixedSolution {
    lambda: f64,
    m_kk: f64,
    r_wall: f64,
    residual: f64,
}

/// 塔 RGE 和 `Σ_{n=1}^{n_max} g_n ln(1/(n x))`（n_max = ⌊1/x⌋）。
fn tower_sigma(x: f64) -> f64 {
    let n_max = (1.0 / x).floor() as usize;
    let mut sum = 0.0_f64;
    for n in 1..=n_max {
        let nf = n as f64;
        sum += degeneracy(n) * (1.0 / (nf * x)).ln();
    }
    sum
}

/// 模式 A 自洽固定點：聯立 `ζ_Z Z(x) = (3π/T_i) u` 與塔 RGE 固定點。
fn solve_fixed(rho: f64, b_kk: f64, zeta: f64) -> SuiteResult<FixedSolution> {
    if !rho.is_finite() || rho <= 0.0 || !b_kk.is_finite() || !zeta.is_finite() || zeta <= 0.0 {
        return Err(SuiteError::InvalidInput(
            "fixed point requires rho > 0, finite b_kk and zeta > 0".to_string(),
        ));
    }
    let m_p = c2_harmonic_rge::M_PL_GEV;
    let alpha_gut = c2_harmonic_rge::alpha_gut_inv();
    let ti = T_I;
    let nw = N_W;
    let mut lo = 1.0_f64;
    let mut hi = 250.0_f64;
    let mut best = hi;
    for _ in 0..200 {
        let u = 0.5 * (lo + hi);
        if u <= lo || u >= hi {
            break;
        }
        let zt = 3.0 * PI / ti * u;
        let x = invert_z_series(zt / zeta).ok_or_else(|| {
            SuiteError::Numeric("partition inversion failed in fixed point".to_string())
        })?;
        let sigma = tower_sigma(x);
        let ai = alpha_gut - (b_kk / (2.0 * PI)) * sigma;
        let f = ai - u;
        if f > 0.0 {
            lo = u;
        } else {
            hi = u;
        }
        best = u;
    }
    let u = best;
    let zt = 3.0 * PI / ti * u;
    let x = invert_z_series(zt / zeta).ok_or_else(|| {
        SuiteError::Numeric("partition inversion failed at final fixed point".to_string())
    })?;
    let lambda = m_p * (2.0 * rho * (ti / nw) / u).sqrt();
    let m_kk = x * lambda;
    let r_wall = PI * m_p / m_kk;
    let sigma = tower_sigma(x);
    let ai = alpha_gut - (b_kk / (2.0 * PI)) * sigma;
    let rge_res = (ai - u).abs();
    let part_res = ((zeta * z_harm_series(x) - zt) / (3.0 * PI / ti)).abs();
    let residual = rge_res.max(part_res);
    if !lambda.is_finite() || lambda <= 0.0 || !r_wall.is_finite() || !residual.is_finite() {
        return Err(SuiteError::Numeric(
            "non-finite fixed point solution".to_string(),
        ));
    }
    Ok(FixedSolution {
        lambda,
        m_kk,
        r_wall,
        residual,
    })
}

/// c2 口徑的 UV 端 α^{-1}(M_lat,UV)。
fn alpha_inv_uv(m_kk: f64, b_kk: f64) -> f64 {
    c2_harmonic_rge::alpha_inv_at(Ladder::Linear, m_kk, c2_harmonic_rge::m_lat_uv(), 0.0, b_kk)
}

/// 模式 A 一列（給定已解固定點）。
#[allow(clippy::too_many_arguments)]
fn row_a(
    rho: f64,
    dv: f64,
    phi: f64,
    b_kk: f64,
    kappa_r: f64,
    zeta_z: f64,
    sol: &FixedSolution,
) -> Table1Row {
    let alpha_inv = alpha_inv_uv(sol.m_kk, b_kk);
    Table1Row {
        mode: "A",
        rho,
        dv,
        phi_ab: phi,
        b_kk,
        kappa_r,
        zeta_z,
        lambda_gev: sol.lambda,
        m_kk_gev: sol.m_kk,
        r_wall_lp: sol.r_wall,
        alpha_inv_mpl: alpha_inv,
        landau_free: alpha_inv > 0.0,
        psi_ill_pass: sol.r_wall > c2_harmonic_rge::psi_ill_lower(),
        fp_res: sol.residual,
    }
}

/// 模式 B 一列（由靜態 C-2 基準與 κ_R 鎖定牆距）。
fn row_b(
    rho: f64,
    dv: f64,
    phi: f64,
    b_kk: f64,
    kappa_r: f64,
    zeta_z: f64,
    base: &FixedSolution,
) -> Table1Row {
    let r_wall = kappa_r * base.r_wall;
    let m_kk = PI * c2_harmonic_rge::M_PL_GEV / r_wall;
    let lambda = base.lambda / kappa_r;
    let alpha_inv = alpha_inv_uv(m_kk, b_kk);
    Table1Row {
        mode: "B",
        rho,
        dv,
        phi_ab: phi,
        b_kk,
        kappa_r,
        zeta_z,
        lambda_gev: lambda,
        m_kk_gev: m_kk,
        r_wall_lp: r_wall,
        alpha_inv_mpl: alpha_inv,
        landau_free: alpha_inv > 0.0,
        psi_ill_pass: r_wall > c2_harmonic_rge::psi_ill_lower(),
        fp_res: base.residual,
    }
}

/// 5-cell 動態對照點（由 `cw6_double_wall_regge::table1_for_dvs` 的 `dw_phi0` 萃取）。
#[derive(Debug, Clone, Copy)]
struct FiveCellPoint {
    dv: f64,
    kappa_r: f64,
}

/// 由 Wave 3 的 D6 動態表與 5-cell 表組出 Table 1（供 [`table1`] 與快速鎖／替代腔體重用）。
pub fn table1_from_wave3(rows2: &[Wave3Row], rows5: &[FiveCellRow]) -> SuiteResult<Vec<Table1Row>> {
    let ref_row = rows2
        .iter()
        .find(|r| r.mode == "dw" && r.dv.abs() < 1.0e-12 && r.phi_ab.abs() < 1.0e-12)
        .ok_or_else(|| SuiteError::Numeric("Wave 3 table2 lacks dw(0,0) row".to_string()))?;
    let (r_w0, z0) = (ref_row.r_w_star, ref_row.z_harm);
    if !(r_w0.is_finite() && r_w0 > 0.0 && z0.is_finite() && z0 > 0.0) {
        return Err(SuiteError::Numeric(
            "Wave 3 reference wall/partition invalid".to_string(),
        ));
    }
    let mut dynamic: Vec<(f64, f64, f64, f64)> = Vec::with_capacity(DYNAMIC_PAIRS.len());
    for &(dv, phi) in &DYNAMIC_PAIRS {
        let row = rows2
            .iter()
            .find(|r| {
                r.mode == "dw" && (r.dv - dv).abs() < 1.0e-12 && (r.phi_ab - phi).abs() < 1.0e-12
            })
            .ok_or_else(|| {
                SuiteError::Numeric(format!("Wave 3 table2 lacks dw(dv={dv}, phi={phi}) row"))
            })?;
        dynamic.push((dv, phi, row.r_w_star / r_w0, row.z_harm / z0));
    }

    let ref5 = rows5
        .iter()
        .find(|r| r.mode == "dw_phi0" && r.dv.abs() < 1.0e-12)
        .ok_or_else(|| SuiteError::Numeric("5-cell table1 lacks dw_phi0(0) row".to_string()))?;
    if !(ref5.r_w_star.is_finite() && ref5.r_w_star > 0.0) {
        return Err(SuiteError::Numeric(
            "5-cell reference wall invalid".to_string(),
        ));
    }
    let five_dvs = [-3.0_f64, 0.0, 3.0];
    let mut five: Vec<FiveCellPoint> = Vec::with_capacity(five_dvs.len());
    for &dv in &five_dvs {
        let row = rows5
            .iter()
            .find(|r| r.mode == "dw_phi0" && (r.dv - dv).abs() < 1.0e-12)
            .ok_or_else(|| SuiteError::Numeric(format!("5-cell table1 lacks dw_phi0(dv={dv})")))?;
        five.push(FiveCellPoint {
            dv,
            kappa_r: row.r_w_star / ref5.r_w_star,
        });
    }

    // 靜態 C-2 基準（ζ_Z=1）快取：8 組 (ρ, b_KK)。
    let mut base_cache: Vec<Vec<FixedSolution>> = Vec::with_capacity(RHO_VALUES.len());
    for &rho in &RHO_VALUES {
        let mut per_b = Vec::with_capacity(B_KK_VALUES.len());
        for &b_kk in &B_KK_VALUES {
            per_b.push(solve_fixed(rho, b_kk, 1.0)?);
        }
        base_cache.push(per_b);
    }

    let mut rows: Vec<Table1Row> =
        Vec::with_capacity(2 * RHO_VALUES.len() * dynamic.len() * B_KK_VALUES.len() + 48);
    // 模式 A 與 B：D6 動態表。
    for &(dv, phi, kappa_r, zeta_z) in &dynamic {
        for (ri, &rho) in RHO_VALUES.iter().enumerate() {
            for (bi, &b_kk) in B_KK_VALUES.iter().enumerate() {
                let base = base_cache
                    .get(ri)
                    .and_then(|per| per.get(bi))
                    .ok_or_else(|| SuiteError::Numeric("base cache missing".to_string()))?;
                let sol_a = if zeta_z == 1.0 {
                    *base
                } else {
                    solve_fixed(rho, b_kk, zeta_z)?
                };
                rows.push(row_a(rho, dv, phi, b_kk, kappa_r, zeta_z, &sol_a));
            }
        }
    }
    for &(dv, phi, kappa_r, zeta_z) in &dynamic {
        for &rho in &RHO_VALUES {
            let ri = RHO_VALUES
                .iter()
                .position(|&v| (v - rho).abs() < 1.0e-12)
                .unwrap_or(0);
            for (bi, &b_kk) in B_KK_VALUES.iter().enumerate() {
                let base = base_cache
                    .get(ri)
                    .and_then(|per| per.get(bi))
                    .ok_or_else(|| SuiteError::Numeric("base cache missing".to_string()))?;
                rows.push(row_b(rho, dv, phi, b_kk, kappa_r, zeta_z, base));
            }
        }
    }
    // 5-cell 對照列（A_5cell / B_5cell）：ζ_Z=1.0 明訂。
    for fc in &five {
        for &rho in &RHO_VALUES {
            let ri = RHO_VALUES
                .iter()
                .position(|&v| (v - rho).abs() < 1.0e-12)
                .unwrap_or(0);
            for (bi, &b_kk) in B_KK_VALUES.iter().enumerate() {
                let base = base_cache
                    .get(ri)
                    .and_then(|per| per.get(bi))
                    .ok_or_else(|| SuiteError::Numeric("base cache missing".to_string()))?;
                let mut row = row_a(rho, fc.dv, 0.0, b_kk, fc.kappa_r, 1.0, base);
                row.mode = "A_5cell";
                rows.push(row);
                let mut row = row_b(rho, fc.dv, 0.0, b_kk, fc.kappa_r, 1.0, base);
                row.mode = "B_5cell";
                rows.push(row);
            }
        }
    }
    Ok(rows)
}

/// Table 1：Wall 3 動態雙牆頻率塔 → C-2 固定點（D6 112 列 ＋ 5-cell 48 列）。
pub fn table1(backend: &ComputeBackend) -> SuiteResult<Vec<Table1Row>> {
    let rows2 = cw6_double_wall_cavity::table2(backend)?;
    let rows5 = cw6_double_wall_regge::table1()?;
    table1_from_wave3(&rows2, &rows5)
}

/// Table 2 的 16 個基線標籤（mode × rho × b_KK）。
const TABLE2_LABELS: [[[&str; 4]; 2]; 2] = [
    [
        [
            "A/rho=1.000/b=-7.333",
            "A/rho=1.000/b=+0.000",
            "A/rho=1.000/b=+1.000",
            "A/rho=1.000/b=+4.000",
        ],
        [
            "A/rho=6.356/b=-7.333",
            "A/rho=6.356/b=+0.000",
            "A/rho=6.356/b=+1.000",
            "A/rho=6.356/b=+4.000",
        ],
    ],
    [
        [
            "B/rho=1.000/b=-7.333",
            "B/rho=1.000/b=+0.000",
            "B/rho=1.000/b=+1.000",
            "B/rho=1.000/b=+4.000",
        ],
        [
            "B/rho=6.356/b=-7.333",
            "B/rho=6.356/b=+0.000",
            "B/rho=6.356/b=+1.000",
            "B/rho=6.356/b=+4.000",
        ],
    ],
];

/// Table 2：16 列 Wall 3 基線聯合指紋摘要（ΔV=0, φ=0；mode A/B × ρ × b_KK）。
/// 基線 κ_R=ζ_Z=1，故模式 A 與 B 的數值相同；`alpha_inv_mpl` 為 c2 UV 端點值。
pub fn table2(_backend: &ComputeBackend) -> SuiteResult<Vec<Table2Row>> {
    let golden = 0.5 * (1.0 + 5.0_f64.sqrt());
    let omega_log = 2.0 * PI / golden.ln();
    let lower = c2_harmonic_rge::psi_ill_lower();
    let mut rows = Vec::with_capacity(2 * RHO_VALUES.len() * B_KK_VALUES.len());
    for (mi, mode_idx) in ["A", "B"].iter().enumerate() {
        for (ri, &rho) in RHO_VALUES.iter().enumerate() {
            for (bi, &b_kk) in B_KK_VALUES.iter().enumerate() {
                let base = solve_fixed(rho, b_kk, 1.0)?;
                let alpha_inv = alpha_inv_uv(base.m_kk, b_kk);
                let label = TABLE2_LABELS
                    .get(mi)
                    .and_then(|mode_rows| mode_rows.get(ri))
                    .and_then(|b_rows| b_rows.get(bi))
                    .copied()
                    .unwrap_or(match *mode_idx {
                        "A" => "A",
                        _ => "B",
                    });
                rows.push(Table2Row {
                    label,
                    r_wall_lp: base.r_wall,
                    m_kk_gev: base.m_kk,
                    alpha_inv_mpl: alpha_inv,
                    omega_log,
                    psi_ill_margin: base.r_wall - lower,
                });
            }
        }
    }
    Ok(rows)
}
