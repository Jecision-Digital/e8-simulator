//! Paper 5 G2/G3/G5 數值閘門對接（`sim_core::traits::NumericalSanityGate`）。
//!
//! **唯一權威來源**（PO 裁決）：`phase11/e8_stage0a_spectral_action_smoke.rs`
//! - **G2** 厄米性：`max|H - H†| / max|H| < 1e-14`（s0a:627-640、s0a:1717-1727）
//! - **G3** U(1) 協變：`max|H[U^g] - G H[1] G†| / max|H[U^g]| < 1e-14`
//!   （s0a:719-747、s0a:1732-1738）
//! - **G5** 純規範二階變分：`m_gamma < 1e-12`（s0a:1786-1794、s0a:2411-2487）
//!
//! **M_γ 定義（PO/TA 定案，E8SIM-4 DoR 更新；不必等 G4）**：
//! 以 `pure_gauge_field(dec, seed0)` 的純規範位形計算 Duhamel 兩項
//! `term_h2`（逆磁）與 `term_h1`（順磁），`S'' = term_h1 + term_h2`，
//! `denom = |term_h1| + |term_h2|`：
//! - `denom <= 1e-6`（算子退化／零振幅）⇒ 回傳 `f64::NAN`（數值閘門自動 FAIL，
//!   杜絕死算子白嫖過關）；
//! - 否則 `m_gamma = |S''|.max(|S''| / denom)`，單一 f64 同時鎖絕對與相對誤差，
//!   直接對撞 `NumericalSanityGate::M_GAMMA_TOL = 1e-12`。
//!
//! 本模組只提供量測與欄位轉接；是否宣告 G2/G3/G5 通過由上層驗收（Tester/TA）決定。

use sim_core::traits::{HermitianEigensolver, NumericalSanityGate};
use sim_geom::DecMeshSnapshot;

use crate::dirac::{
    assemble_wilson_dirac, duhamel_second_variation, hermiticity_error, Complex,
    SPECTRAL_LAMBDA_MAIN,
};
use crate::eigensolver::PureRustHermitianEigensolver;
use crate::links::{gauge_covariance_error_seeded, pure_gauge_phases};
use crate::window_wall::{assemble_wilson_dirac_window_wall, gauge_covariance_error_window_wall};
use crate::FieldsError;

/// G2 厄米性門檻（Paper 5；與 `NumericalSanityGate::HERMITICITY_TOL` 同值）。
pub const G2_HERMITICITY_TOL: f64 = NumericalSanityGate::HERMITICITY_TOL;

/// G3 U(1) 協變門檻（Paper 5；與 `NumericalSanityGate::GAUGE_COV_TOL` 同值）。
pub const G3_GAUGE_COV_TOL: f64 = NumericalSanityGate::GAUGE_COV_TOL;

/// M_γ（G5）門檻（Paper 5 Table 2；與 `NumericalSanityGate::M_GAMMA_TOL` 同值）。
pub const M_GAMMA_TOL: f64 = NumericalSanityGate::M_GAMMA_TOL;

/// M_γ 公式的分母下限：`denom <= 1e-6` 視為算子退化，回傳 NaN。
pub const M_GAMMA_DENOM_FLOOR: f64 = 1.0e-6;

/// M_γ 定義已由 PO/TA 定案（E8SIM-4 DoR 更新）；保留具名常數供審計溯源。
pub const M_GAMMA_DEFINITION_FROZEN_BY_TA: bool = true;

/// M_γ 工作定義文字鎖（文件／報表引用；不參與計算）。
pub const M_GAMMA_DEFINITION: &str =
    "m_gamma = max(|S''|, |S''|/denom), denom = |term_h1|+|term_h2|; NaN if denom <= 1e-6";

/// 依 PO/TA 定案公式由 Duhamel 兩項計算 `m_gamma`（唯一映射點）。
///
/// `term_h2` 為逆磁項、`term_h1` 為順磁項（`duhamel_second_variation` 的回傳順序
/// 為 `(H_2 term, H_1 term, total)`）。`S'' = term_h1 + term_h2` 與 Duhamel 的
/// `total` 逐位元相同（同一加法順序）。
#[inline]
pub fn m_gamma_from_duhamel(term_h2: f64, term_h1: f64) -> f64 {
    let s_second = term_h2 + term_h1;
    let denom = term_h1.abs() + term_h2.abs();
    if denom <= M_GAMMA_DENOM_FLOOR {
        return f64::NAN;
    }
    let abs = s_second.abs();
    abs.max(abs / denom)
}

/// G2/G3/G5 實測誤差（G2/G3 為無量綱相對量，G5 為 M_γ）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldGateErrors {
    /// G2：`max|H - H†| / max|H|`。
    pub hermiticity_rel_err: f64,
    /// G3：`max|H[U^g] - G H[1] G†| / max|H[U^g]|`。
    pub gauge_cov_rel_err: f64,
    /// G5：PO/TA 定案 `m_gamma`（純規範 `|S''|` 與相對值取大）。
    pub m_gamma: f64,
}

/// G5 的完整量測明細（含兩項分解，供 Table 2 對照與證據）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct G5Measurement {
    /// 逆磁項 `H_2 term`。
    pub term_h2: f64,
    /// 順磁項 `H_1 term`。
    pub term_h1: f64,
    /// 總和二階變分 `S'' = term_h1 + term_h2`。
    pub s_second: f64,
    /// PO/TA 定案光子質量閘門值（退化時為 NaN）。
    pub m_gamma: f64,
}

impl FieldGateErrors {
    /// G2 是否低於門檻（相對厄米性誤差 < 1e-14）。
    pub fn g2_hermiticity_passed(&self) -> bool {
        self.hermiticity_rel_err < G2_HERMITICITY_TOL
    }

    /// G3 是否低於門檻（相對協變誤差 < 1e-14）。
    pub fn g3_gauge_covariance_passed(&self) -> bool {
        self.gauge_cov_rel_err < G3_GAUGE_COV_TOL
    }

    /// G5 是否低於門檻（`m_gamma < 1e-12`；NaN 比較為 false，即退化自動 FAIL）。
    pub fn g5_m_gamma_passed(&self) -> bool {
        self.m_gamma < M_GAMMA_TOL
    }

    /// 轉接為 `sim_core` 硬數值閘門。
    ///
    /// `voronoi_div_err` 由 `DecMeshSnapshot::voronoi_divergence_error()` 提供
    /// （Paper 5 G1；本票不改動 sim-geom）。
    pub fn to_numerical_sanity_gate(&self, voronoi_div_err: f64) -> NumericalSanityGate {
        NumericalSanityGate {
            voronoi_div_err,
            hermiticity_err: self.hermiticity_rel_err,
            gauge_cov_err: self.gauge_cov_rel_err,
            m_gamma: self.m_gamma,
        }
    }
}

/// G2：組裝 canonical 網格 `H_W[1]` 並量測相對厄米性誤差。
pub fn measure_g2(snapshot: &DecMeshSnapshot) -> Result<f64, FieldsError> {
    let n = 4 * snapshot.vertex_count();
    if n == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let h = assemble_wilson_dirac(snapshot, None)?;
    let (max_err, max_abs) = hermiticity_error(&h, n);
    if max_abs > 0.0 {
        Ok(max_err / max_abs)
    } else {
        Ok(0.0)
    }
}

/// G3：母倉 stage0a 固定種子 gauge 軌道下的相對 `U(1)` 協變誤差。
pub fn measure_g3(snapshot: &DecMeshSnapshot, seed: u64) -> Result<f64, FieldsError> {
    let (max_err, max_abs) = gauge_covariance_error_seeded(snapshot, seed)?;
    if max_abs > 0.0 {
        Ok(max_err / max_abs)
    } else {
        Ok(0.0)
    }
}

/// G2（方案 B）：組裝帶 `V_perp·β` 勢牆的 `H_W[1]` 並量測相對厄米性誤差。
pub fn measure_g2_window_wall(
    snapshot: &DecMeshSnapshot,
    kappa_perp: f64,
) -> Result<f64, FieldsError> {
    let n = 4 * snapshot.vertex_count();
    if n == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let h = assemble_wilson_dirac_window_wall(snapshot, None, kappa_perp)?;
    let (max_err, max_abs) = hermiticity_error(&h, n);
    if max_abs > 0.0 {
        Ok(max_err / max_abs)
    } else {
        Ok(0.0)
    }
}

/// G3（方案 B）：固定種子 gauge 軌道下帶勢牆算子的相對 `U(1)` 協變誤差。
pub fn measure_g3_window_wall(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    kappa_perp: f64,
) -> Result<f64, FieldsError> {
    let (max_err, max_abs) = gauge_covariance_error_window_wall(snapshot, seed, kappa_perp)?;
    if max_abs > 0.0 {
        Ok(max_err / max_abs)
    } else {
        Ok(0.0)
    }
}

/// G5：以純 Rust 特徵解 + stage0a 純規範 1-form 計算完整 `G5Measurement`。
///
/// 步驟：`H_W[1]` 全譜分解 → `A_uv = phi_u - phi_v`（U=1 的 gauge orbit）→
/// `S'' = H_2 term + H_1 term`（`dirac::duhamel_second_variation`）→ M_γ 定案公式。
///
/// 便利入口：內部委派 `PureRustHermitianEigensolver`；需要注入外部求解器請用
/// [`measure_g5_detailed_with_solver`]。
pub fn measure_g5_detailed(
    snapshot: &DecMeshSnapshot,
    seed: u64,
) -> Result<G5Measurement, FieldsError> {
    measure_g5_detailed_with_solver(snapshot, seed, &PureRustHermitianEigensolver::new())
}

/// G5：`measure_g5_detailed` 的求解器注入入口（D2 架構接口要求）。
///
/// 接受任意 `&dyn sim_core::traits::HermitianEigensolver`（例如 Zone B 的
/// `AccelerateHermitianEigensolver`），讓 Zone A 場論層在不引入外部依賴的前提下
/// 吃到加速核。其餘流程（`H_W[1]` 全譜 → 純規範 Duhamel → M_γ）與便利入口完全相同。
pub fn measure_g5_detailed_with_solver(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    solver: &dyn HermitianEigensolver,
) -> Result<G5Measurement, FieldsError> {
    let h = assemble_wilson_dirac(snapshot, None)?;
    g5_from_matrix(snapshot, seed, &h, solver)
}

/// G5（方案 B）：帶 `V_perp·β` 勢牆的完整量測（便利入口，委派純 Rust 求解器）。
pub fn measure_g5_detailed_window_wall(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    kappa_perp: f64,
) -> Result<G5Measurement, FieldsError> {
    measure_g5_detailed_window_wall_with_solver(
        snapshot,
        seed,
        kappa_perp,
        &PureRustHermitianEigensolver::new(),
    )
}

/// G5（方案 B）：帶 `V_perp·β` 勢牆 + 外部求解器注入。
///
/// 勢牆是 gauge-invariant 的 β 對角項，`H_1 = i A (.) H_0` 仍只取非對角 hopping
/// block（與 `dirac::duhamel_second_variation` 的既有分解一致）。
pub fn measure_g5_detailed_window_wall_with_solver(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    kappa_perp: f64,
    solver: &dyn HermitianEigensolver,
) -> Result<G5Measurement, FieldsError> {
    let h = assemble_wilson_dirac_window_wall(snapshot, None, kappa_perp)?;
    g5_from_matrix(snapshot, seed, &h, solver)
}

/// 共用 G5 流程：給定已組裝的 `H` 做全譜分解，再走純規範 Duhamel。
fn g5_from_matrix(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    h: &[Complex],
    solver: &dyn HermitianEigensolver,
) -> Result<G5Measurement, FieldsError> {
    let n_v = snapshot.vertex_count();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let n = 4 * n_v;
    if h.len() != n * n {
        return Err(FieldsError::InvalidMatrixLength {
            expected: n * n,
            actual: h.len(),
        });
    }
    let (evals, evecs) = solver
        .solve_complex_hermitian(n, h)
        .map_err(FieldsError::EigensolverRejected)?;
    let field = pure_gauge_phases(snapshot, seed);
    let (term_h2, term_h1, s_second) =
        duhamel_second_variation(snapshot, &evals, &evecs, &field, SPECTRAL_LAMBDA_MAIN)?;
    let m_gamma = m_gamma_from_duhamel(term_h2, term_h1);
    Ok(G5Measurement {
        term_h2,
        term_h1,
        s_second,
        m_gamma,
    })
}

/// G5：只回傳 PO/TA 定案的 `m_gamma`（NaN 代表算子退化，閘門自動 FAIL）。
pub fn measure_g5(snapshot: &DecMeshSnapshot, seed: u64) -> Result<f64, FieldsError> {
    Ok(measure_g5_detailed(snapshot, seed)?.m_gamma)
}

/// 一次量測 G2/G3（同一 canonical 網格）與 G5（小腔體網格）。
pub fn measure_field_gates(
    canonical_snapshot: &DecMeshSnapshot,
    small_cavity_snapshot: &DecMeshSnapshot,
    seed: u64,
) -> Result<FieldGateErrors, FieldsError> {
    Ok(FieldGateErrors {
        hermiticity_rel_err: measure_g2(canonical_snapshot)?,
        gauge_cov_rel_err: measure_g3(canonical_snapshot, seed)?,
        m_gamma: measure_g5(small_cavity_snapshot, seed)?,
    })
}
