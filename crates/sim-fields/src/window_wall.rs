//! 方案 B：內空間束縛勢牆 `V_perp(u) · β`（E8SIM-8B）。
//!
//! 對每個內域頂點 `u`（`W_u = window_weight[u]`）：
//!
//! ```text
//! W_eff(u)  = max(W_u, W_MIN)                                , W_MIN = 1.0e-4
//! V_perp(u) = min(kappa_perp * (W_eff(u)^{-1/2} - 1), V_MAX)  , V_MAX = 100.0
//! H[4u+i, 4u+i] = beta_ii * (mass_diag(u) + V_perp(u))
//! ```
//!
//! `kappa_perp` 一律由 `sim_core::params::GeomKnobVector::kappa_perp` 傳入
//! （本模組不新增任何 sim-core 欄位）。`beta = diag(1, 1, -1, -1)` 沿用
//! `dirac::beta_entry` 的既有對角結構（本模組不另造自旋結構）。
//!
//! **退化連續性鎖（逐位元）**：
//! - `kappa_perp == 0.0` ⇒ 全部 `V_perp == +0.0`，組裝結果與
//!   `dirac::assemble_wilson_dirac` 逐位元相同；
//! - `WindowKind::HardStep` ⇒ `W_u == 1.0` ⇒ `W_eff^{-1/2} == 1.0` ⇒
//!   `V_perp == +0.0`，同樣逐位元退回未加權組裝。
//!
//! **嚴禁方案 X**：本模組不改任何非對角邊權重（`star1`／hopping block 一律不動），
//! 勢牆只落在 β 對角；視窗邊界新進入點因此被推到高能譜（`exp(-V_MAX^2/Lambda^2) == 0.0`），
//! 不會退化成孤立 `±m_0` 假輕模。數值護欄 `W_MIN`／`V_MAX` 為硬常數，不得放寬。
//!
//! 本模組只消費 SoA（`MeshView`）與 `DecMeshSnapshot.diag_sum`，零外部依賴。

use sim_core::io::MeshView;
use sim_core::traits::{HermitianEigensolver, SolverDescriptor};
use sim_geom::DecMeshSnapshot;

use crate::dirac::{
    assemble_wilson_dirac_view_with_wall, assemble_wilson_dirac_with_wall, Complex,
    SPINOR_COMPONENTS,
};
use crate::eigensolver::PureRustHermitianEigensolver;
use crate::links::{generate_gauge_angles, site_gauge_conjugate};
use crate::FieldsError;

/// 視窗權重硬下界：`W_eff = max(W_u, W_MIN)`（TA 定案，不得放寬）。
///
/// 保證 `W_eff^{-1/2} <= 100`，避免平滑窗 `W_u -> 0^+` 時勢牆暴衝。
pub const W_MIN: f64 = 1.0e-4;

/// 束縛勢牆硬上限：`V_perp = min(..., V_MAX)`（TA 定案，不得放寬）。
///
/// 於 `Lambda <= 2.0` 時 `exp(-V_MAX^2 / Lambda^2) == 0.0`（FP64 精確下溢），
/// 同時把 `||H||_F` 壓在 `O(10^2)`，維持 G2/G3 的 `1e-14` 與 G5 的 `1e-12` 精度。
pub const V_MAX: f64 = 100.0;

/// 視窗權重下界護欄：`W_eff = max(W, W_MIN)`。
///
/// 非有限輸入（NaN/±inf）一律回退到 `W_MIN`（純量函式的安全下界；
/// `DecMeshSnapshot` 本身已驗證 `window_weight` 有限且非負）。
#[inline]
pub fn effective_window_weight(window_weight: f64) -> f64 {
    if window_weight.is_finite() {
        window_weight.max(W_MIN)
    } else {
        W_MIN
    }
}

/// 方案 B 逐頂點勢牆：
/// `V_perp(u) = min(kappa_perp * (W_eff(u)^{-1/2} - 1), V_MAX)`。
///
/// - `kappa_perp <= 0`（含 NaN）⇒ 回傳 `+0.0`：κ = 0 時逐位元退化為無牆；
/// - `W_eff = 1`（HardStep）⇒ 括號內恰為 `0.0` ⇒ 回傳 `+0.0`；
/// - 上限一律截斷到 `V_MAX`。
#[inline]
pub fn perp_wall_potential(kappa_perp: f64, window_weight: f64) -> f64 {
    if kappa_perp.is_nan() || kappa_perp <= 0.0 {
        return 0.0;
    }
    let inv_sqrt = 1.0 / effective_window_weight(window_weight).sqrt();
    let raw = kappa_perp * (inv_sqrt - 1.0);
    if raw < V_MAX {
        raw
    } else {
        V_MAX
    }
}

/// 逐頂點勢牆向量版本（逐值套用 `W_MIN`／`V_MAX` 護欄）。
///
/// 錯誤一律顯式回報，不靜默填值：
/// - `kappa_perp` 非有限或負值 ⇒ `InvalidKappaPerp`；
/// - `window_weight` 非有限 ⇒ `NonFiniteWindowWeight`。
pub fn perp_wall_potentials(
    kappa_perp: f64,
    window_weights: &[f64],
) -> Result<Vec<f64>, FieldsError> {
    if !kappa_perp.is_finite() || kappa_perp < 0.0 {
        return Err(FieldsError::InvalidKappaPerp);
    }
    let mut potentials = Vec::with_capacity(window_weights.len());
    for (vertex, &window_weight) in window_weights.iter().enumerate() {
        if !window_weight.is_finite() {
            return Err(FieldsError::NonFiniteWindowWeight { vertex });
        }
        let potential = perp_wall_potential(kappa_perp, window_weight);
        if !potential.is_finite() {
            return Err(FieldsError::NonFiniteWallPotential { vertex });
        }
        potentials.push(potential);
    }
    Ok(potentials)
}

/// 方案 B 勢牆組裝：`assemble_wilson_dirac` + 對角 `V_perp(u) · β`。
///
/// `kappa_perp = 0.0` 或 HardStep 視窗時與 `assemble_wilson_dirac` **逐位元相同**
/// （見 `perp_wall_potentials` 的保零性質）。非對角 block 完全不動。
pub fn assemble_wilson_dirac_window_wall(
    snapshot: &DecMeshSnapshot,
    phases: Option<&[f64]>,
    kappa_perp: f64,
) -> Result<Vec<Complex>, FieldsError> {
    let potentials = perp_wall_potentials(kappa_perp, &snapshot.window_weight)?;
    assemble_wilson_dirac_with_wall(snapshot, phases, Some(&potentials))
}

/// `assemble_wilson_dirac_window_wall` 的 MeshView 版本
/// （`diag_sum` 不進 `MeshView`，由呼叫端傳入）。
pub fn assemble_wilson_dirac_window_wall_view(
    view: &MeshView<'_>,
    diag_sum: &[f64],
    phases: Option<&[f64]>,
    kappa_perp: f64,
) -> Result<Vec<Complex>, FieldsError> {
    let potentials = perp_wall_potentials(kappa_perp, view.window_weight)?;
    assemble_wilson_dirac_view_with_wall(view, diag_sum, phases, Some(&potentials))
}

/// 方案 B 全譜量測結果。
#[derive(Debug, Clone)]
pub struct WindowWallSpectrum {
    /// 傳入的內空間背景勢曲率 `kappa_perp`。
    pub kappa_perp: f64,
    /// 實際套用的逐頂點勢牆 `V_perp(u)`（已含 `W_MIN`／`V_MAX` 護欄）。
    pub wall_potentials: Vec<f64>,
    /// 升序特徵值（長度 `4V`）。
    pub evals: Vec<f64>,
    /// 欄連續特徵向量：第 `k` 支向量第 `row` 分量 = `evecs[k * n + row]`
    /// （`sim_core::traits::HermitianEigensolver` 契約）。
    pub evecs: Vec<Complex>,
    /// 實際使用的求解器描述子（供差分審計溯源）。
    pub solver: SolverDescriptor,
}

/// 方案 B 全譜計算入口：接受外部注入的 `&dyn HermitianEigensolver`。
///
/// 這是 D2 架構接口要求的一部分：Zone B（`sim-search`）可注入
/// `AccelerateHermitianEigensolver`，而 `sim-fields`（Zone A）本身仍零外部依賴。
pub fn spectrum_window_wall(
    snapshot: &DecMeshSnapshot,
    kappa_perp: f64,
    solver: &dyn HermitianEigensolver,
) -> Result<WindowWallSpectrum, FieldsError> {
    let n_v = snapshot.vertex_count();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let n = SPINOR_COMPONENTS * n_v;
    let wall_potentials = perp_wall_potentials(kappa_perp, &snapshot.window_weight)?;
    let h = assemble_wilson_dirac_with_wall(snapshot, None, Some(&wall_potentials))?;
    let (evals, evecs) = solver
        .solve_complex_hermitian(n, &h)
        .map_err(FieldsError::EigensolverRejected)?;
    if evals.len() != n {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n,
            actual: evals.len(),
        });
    }
    if evecs.len() != n * n {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n * n,
            actual: evecs.len(),
        });
    }
    Ok(WindowWallSpectrum {
        kappa_perp,
        wall_potentials,
        evals,
        evecs,
        solver: solver.descriptor(),
    })
}

/// 方案 B 全譜計算的便利入口：內部委派 `PureRustHermitianEigensolver`。
pub fn spectrum_window_wall_default(
    snapshot: &DecMeshSnapshot,
    kappa_perp: f64,
) -> Result<WindowWallSpectrum, FieldsError> {
    spectrum_window_wall(snapshot, kappa_perp, &PureRustHermitianEigensolver::new())
}

/// 方案 B 算子的 U(1) 規範協變誤差（G3 的勢牆版本）：
/// `max |H_wall[U^g] - G H_wall[1] G†|` 與 `max |H_wall[U^g]|`。
///
/// 純規範位形 `A_uv = phi_u - phi_v`、`G = diag(e^{i phi_u})`，
/// 與 `links::gauge_covariance_error` 同一 stage0a 慣例；差異僅在
/// 兩側矩陣都改用方案 B 勢牆組裝（勢牆為 gauge-invariant 對角項）。
pub fn gauge_covariance_error_window_wall(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    kappa_perp: f64,
) -> Result<(f64, f64), FieldsError> {
    let n_v = snapshot.vertex_count();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let n = SPINOR_COMPONENTS * n_v;
    let phi = generate_gauge_angles(n_v, seed);
    let mut phases = Vec::with_capacity(snapshot.edge_count());
    for eid in 0..snapshot.edge_count() {
        let u = snapshot.edge_u[eid] as usize;
        let v = snapshot.edge_v[eid] as usize;
        phases.push(phi[u] - phi[v]);
    }
    let h_free = assemble_wilson_dirac_window_wall(snapshot, None, kappa_perp)?;
    let h_gauge = assemble_wilson_dirac_window_wall(snapshot, Some(&phases), kappa_perp)?;
    let h_conj = site_gauge_conjugate(&h_free, n_v, &phi);

    let mut max_err = 0.0_f64;
    let mut max_abs = 0.0_f64;
    for row in 0..n {
        for col in 0..n {
            let lhs = h_gauge[row * n + col];
            let rhs = h_conj[row * n + col];
            let err = ((lhs[0] - rhs[0]).powi(2) + (lhs[1] - rhs[1]).powi(2)).sqrt();
            if err > max_err {
                max_err = err;
            }
            let abs = lhs[0].hypot(lhs[1]);
            if abs > max_abs {
                max_abs = abs;
            }
        }
    }
    Ok((max_err, max_abs))
}
