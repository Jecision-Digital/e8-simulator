#![forbid(unsafe_code)]
//! sim-fields：Zone A 場論層（複數厄米 Wilson–Dirac 與 U(1) 連桿）。
//!
//! E8SIM-4：自母倉 Paper 5 唯一權威引擎（`phase11/e8_stage0a_spectral_action_smoke.rs`）
//! 無損搬遷：
//! - 4V x 4V 複數厄米 Wilson–Dirac 算符 `H_W[U]`（`dirac`）
//! - 固定種子 U(1) 連桿相位生成與精確規範協變（`links`）
//! - 純 Rust 複數厄米特徵解（`eigensolver`，實作 `sim_core::traits::HermitianEigensolver`）
//! - Paper 5 G2/G3/G5 數值閘門對接（`gates`；M_γ 定義已由 PO/TA 定案）
//! - 方案 B 內空間束縛勢牆 `V_perp·β` 與求解器注入入口（`window_wall`；E8SIM-8B）
//! - 方案 A 共形測度加權對照路徑（`dirac`；E8SIM-8C，與方案 B 獨立）
//!
//! 幾何一律消費 `sim_geom::DecMeshSnapshot`（`as_view()` 取 SoA）；
//! 面邊參考一律經 `DecMeshSnapshot::decode_face_edge` 解碼，嚴禁把 packed u32
//! 直接當 `edge_u` 索引。本 crate 零外部依賴、零 unsafe。

pub mod chiral;
pub mod dirac;
pub mod eigensolver;
pub mod gates;
pub mod gemm;
pub mod links;
pub mod photon;
pub mod sparse;
pub mod window_wall;

mod chiral_caliper;

pub use chiral::{
    chiral_gram_eigenvalues, chiral_gram_matrix, chiral_gram_row_major, measure_g5_chiral_operator,
    measure_g5_chiral_scheme_a_with_engines, measure_g5_chiral_with_engines, select_chiral_path,
    solve_chiral_svd, solve_chiral_svd_with_counters, spectral_action_trace_chiral,
    spectral_action_trace_chiral_operator, spectral_action_trace_chiral_scheme_a,
    ChiralG5Measurement, ChiralHalvedOperator, ChiralPath, ChiralPathCounters, ChiralSvd,
    PureRustComplexSvd, CHIRAL_GRAM_NORM_THRESHOLD, CHIRAL_SPINOR_COMPONENTS,
    CHIRAL_TINY_SINGULAR_VALUE,
};
pub use dirac::{
    assemble_wilson_dirac, assemble_wilson_dirac_scheme_a, assemble_wilson_dirac_view,
    assemble_wilson_dirac_view_scheme_a, assemble_wilson_dirac_view_with_wall,
    assemble_wilson_dirac_with_wall, duhamel_second_variation, duhamel_second_variation_with_gemm,
    gauge_covariance_error_scheme_a, hermiticity_error, measure_g5_scheme_a,
    measure_g5_scheme_a_with_solver, scheme_a_diagonal_mass, spectrum_scheme_a,
    spectrum_scheme_a_default, Complex, SchemeASpectrum, DIRAC_MASS_M0, SPINOR_COMPONENTS,
    WILSON_RW,
};
pub use eigensolver::{PureRustHermitianEigensolver, MAX_AUDIT_ABS_ERROR, SOLVER_NAME};
pub use gates::{
    m_gamma_from_duhamel, measure_g2_window_wall, measure_g3_window_wall, measure_g5_detailed,
    measure_g5_detailed_window_wall, measure_g5_detailed_window_wall_with_solver,
    measure_g5_detailed_with_solver, FieldGateErrors, G5Measurement, G2_HERMITICITY_TOL,
    G3_GAUGE_COV_TOL, M_GAMMA_DEFINITION, M_GAMMA_DEFINITION_FROZEN_BY_TA, M_GAMMA_DENOM_FLOOR,
    M_GAMMA_TOL,
};
pub use gemm::{PureRustComplexGemm, PURE_RUST_GEMM_MAX_AUDIT_REL_ERROR, PURE_RUST_GEMM_NAME};
pub use links::{
    gauge_covariance_error, gauge_covariance_error_seeded, gauge_transform_phases,
    generate_gauge_angles, pure_gauge_phases, site_gauge_conjugate, u1_link, u1_phases, SplitMix64,
};
pub use photon::{
    c_em_sq, c_em_sq_torus_4x4, c_em_sq_torus_4x4_with_solver, c_em_sq_with_solver,
    cavity_active_rows, cavity_caliper_chiral_on_operator, cavity_caliper_on_operator_with_gemm,
    cavity_caliper_on_operator_with_solver, cavity_caliper_scan, cavity_caliper_scan_with_solver,
    z_b, z_e, OmegaGridKind, PhotonCaliper, A_TAU_CANONICAL_D6, CAVITY_ACTIVE_R_WIN,
    LAMBDA_CANONICAL,
};
pub use window_wall::{
    assemble_wilson_dirac_window_wall, assemble_wilson_dirac_window_wall_view,
    effective_window_weight, gauge_covariance_error_window_wall, perp_wall_potential,
    perp_wall_potentials, spectrum_window_wall, spectrum_window_wall_default, WindowWallSpectrum,
    V_MAX, W_MIN,
};

/// 本 crate 在 workspace 中的名稱。
pub const CRATE_NAME: &str = "sim-fields";

/// 上游 core crate 名稱。
pub use sim_core::CRATE_NAME as CORE_CRATE_NAME;

/// 上游 geom crate 名稱。
pub use sim_geom::CRATE_NAME as GEOM_CRATE_NAME;

/// 場論層錯誤（所有幾何/相位輸入均以顯式錯誤回報，不 panic、不靜默填值）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldsError {
    /// 網格沒有任何內域頂點。
    EmptyMesh,
    /// 相位陣列長度必須等於邊數。
    PhaseCountMismatch { expected: usize, actual: usize },
    /// 連桿相位含非有限值。
    NonFinitePhase { edge: usize },
    /// 規範參數（每頂點）長度不符。
    GaugeCountMismatch { expected: usize, actual: usize },
    /// 規範參數含非有限值。
    NonFiniteGaugeAngle { vertex: usize },
    /// star0 / star1 非正（幾何退化）。
    NonPositiveStar { index: usize },
    /// Dirac 對角 `diag_sum` 長度必須等於頂點數。
    DiagSumLengthMismatch { expected: usize, actual: usize },
    /// Dirac 對角 `diag_sum` 含非有限值。
    NonFiniteDiagSum { vertex: usize },
    /// 厄米矩陣含非有限元素。
    NonFiniteMatrixEntry,
    /// 矩陣展平長度必須等於 n * n。
    InvalidMatrixLength { expected: usize, actual: usize },
    /// 面邊 packed 參考超出邊數（代表未經 decode_face_edge 解碼或資料損毀）。
    InvalidFaceEdgeReference { face: usize, raw: u32 },
    /// 面索引超出 CSR 範圍。
    FaceSliceOutOfRange { face: usize },
    /// 特徵求解器拒絕輸入（長度/非有限值）。
    EigensolverRejected(&'static str),
    /// 特徵分解輸入維度與譜/向量長度不一致。
    SpectrumLengthMismatch { expected: usize, actual: usize },
    /// 譜參數 Λ 必須有限且為正。
    InvalidSpectralScale,
    /// 方案 B 勢牆曲率 `kappa_perp` 必須有限且非負。
    InvalidKappaPerp,
    /// 視窗權重含非有限值（`window_weight` 必須有限）。
    NonFiniteWindowWeight { vertex: usize },
    /// 勢牆向量長度必須等於頂點數。
    WallLengthMismatch { expected: usize, actual: usize },
    /// 勢牆值含非有限值。
    NonFiniteWallPotential { vertex: usize },
    /// 方案 A：`window_weight` 長度必須等於頂點數（`MeshView` 契約檢查）。
    WindowWeightLengthMismatch { expected: usize, actual: usize },
    /// 方案 A：加權對角 `diag_sum_weighted` 長度必須等於頂點數。
    WeightedDiagSumLengthMismatch { expected: usize, actual: usize },
    /// 方案 A：加權對角 `diag_sum_weighted` 含非有限值。
    NonFiniteWeightedDiagSum { vertex: usize },
    /// 方案 A：對角質量計算結果非有限（輸入已驗證；防禦性回報，不得靜默輸出 NaN 矩陣）。
    NonFiniteDiagMass { vertex: usize },
    /// 注入的 `ComplexGemmEngine` 拒絕輸入（長度／領先維度不符或後端失敗）。
    GemmRejected(&'static str),
    /// 注入的 `ComplexSvdEngine` 拒絕輸入（長度／領先維度不符或後端失敗）。
    SvdRejected(&'static str),
    /// 稀疏矩陣：形狀／長度不符（矩陣、向量或區塊緩衝）。
    SparseShapeMismatch { expected: usize, actual: usize },
    /// 稀疏矩陣：索引超出維度。
    SparseIndexOutOfRange { row: usize, col: usize, n: usize },
    /// 稀疏矩陣：輸入或合併後元素非有限。
    SparseNonFiniteEntry,
    /// 稀疏矩陣：`vol` 非有限。
    NonFiniteVolume { vertex: usize },
    /// 稀疏矩陣：`vol` 非正（DEC 體積必須 > 0）。
    NonPositiveVolume { vertex: usize },
    /// 稀疏矩陣：`potential` 非有限。
    NonFinitePotential { vertex: usize },
    /// 稀疏矩陣：`potential` 長度必須等於頂點數。
    SparsePotentialLengthMismatch { expected: usize, actual: usize },
    /// 稀疏矩陣：`star1` 長度必須等於邊數。
    SparseEdgeWeightLengthMismatch { expected: usize, actual: usize },
    /// 稀疏矩陣：`active_mask` 長度必須等於頂點數。
    SparseActiveMaskLengthMismatch { expected: usize, actual: usize },
    /// 稀疏矩陣：參數不合法（區塊寬度、步數、容差等）。
    SparseInvalidParameter(&'static str),
    /// 稀疏矩陣：注入特徵求解器拒絕輸入。
    SparseSolverRejected(&'static str),
    /// 稀疏矩陣：演算法數值分解（PCG 非正定、Krylov 無法建構等）。
    SparseBreakdown(&'static str),
}

impl core::fmt::Display for FieldsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::EmptyMesh => write!(f, "mesh has no interior vertex"),
            Self::PhaseCountMismatch { expected, actual } => {
                write!(f, "phase count mismatch: expected {expected}, got {actual}")
            }
            Self::NonFinitePhase { edge } => write!(f, "non-finite link phase at edge {edge}"),
            Self::GaugeCountMismatch { expected, actual } => {
                write!(
                    f,
                    "gauge angle count mismatch: expected {expected}, got {actual}"
                )
            }
            Self::NonFiniteGaugeAngle { vertex } => {
                write!(f, "non-finite gauge angle at vertex {vertex}")
            }
            Self::NonPositiveStar { index } => write!(f, "non-positive DEC star weight at {index}"),
            Self::DiagSumLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "diag_sum length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::NonFiniteDiagSum { vertex } => {
                write!(f, "non-finite diag_sum at vertex {vertex}")
            }
            Self::NonFiniteMatrixEntry => write!(f, "matrix contains a non-finite entry"),
            Self::InvalidMatrixLength { expected, actual } => {
                write!(
                    f,
                    "matrix length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::InvalidFaceEdgeReference { face, raw } => {
                write!(
                    f,
                    "face {face} references undecoded/out-of-range edge raw u32 {raw}"
                )
            }
            Self::FaceSliceOutOfRange { face } => {
                write!(f, "face CSR slice out of range at {face}")
            }
            Self::EigensolverRejected(reason) => write!(f, "eigensolver rejected input: {reason}"),
            Self::SpectrumLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "spectrum length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::InvalidSpectralScale => write!(f, "spectral scale must be finite and positive"),
            Self::InvalidKappaPerp => {
                write!(f, "kappa_perp must be finite and non-negative")
            }
            Self::NonFiniteWindowWeight { vertex } => {
                write!(f, "non-finite window weight at vertex {vertex}")
            }
            Self::WallLengthMismatch { expected, actual } => {
                write!(f, "wall length mismatch: expected {expected}, got {actual}")
            }
            Self::NonFiniteWallPotential { vertex } => {
                write!(f, "non-finite wall potential at vertex {vertex}")
            }
            Self::WindowWeightLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "window weight length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::WeightedDiagSumLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "weighted diag_sum length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::NonFiniteWeightedDiagSum { vertex } => {
                write!(f, "non-finite weighted diag_sum at vertex {vertex}")
            }
            Self::NonFiniteDiagMass { vertex } => {
                write!(f, "non-finite diagonal mass at vertex {vertex}")
            }
            Self::GemmRejected(reason) => write!(f, "complex gemm engine rejected input: {reason}"),
            Self::SvdRejected(reason) => write!(f, "complex svd engine rejected input: {reason}"),
            Self::SparseShapeMismatch { expected, actual } => {
                write!(
                    f,
                    "sparse shape mismatch: expected {expected}, got {actual}"
                )
            }
            Self::SparseIndexOutOfRange { row, col, n } => {
                write!(
                    f,
                    "sparse index ({row}, {col}) out of range for dimension {n}"
                )
            }
            Self::SparseNonFiniteEntry => write!(f, "sparse input contains a non-finite entry"),
            Self::NonFiniteVolume { vertex } => {
                write!(f, "non-finite DEC volume at vertex {vertex}")
            }
            Self::NonPositiveVolume { vertex } => {
                write!(f, "non-positive DEC volume at vertex {vertex}")
            }
            Self::NonFinitePotential { vertex } => {
                write!(f, "non-finite DEC potential at vertex {vertex}")
            }
            Self::SparsePotentialLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "potential length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::SparseEdgeWeightLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "star1 length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::SparseActiveMaskLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "active_mask length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::SparseInvalidParameter(reason) => write!(f, "invalid sparse parameter: {reason}"),
            Self::SparseSolverRejected(reason) => {
                write!(f, "sparse eigensolver rejected input: {reason}")
            }
            Self::SparseBreakdown(reason) => write!(f, "sparse numerical breakdown: {reason}"),
        }
    }
}

impl std::error::Error for FieldsError {}

#[cfg(test)]
mod tests {
    use super::{CORE_CRATE_NAME, CRATE_NAME, GEOM_CRATE_NAME};

    #[test]
    fn internal_dependencies_are_wired() {
        assert_eq!(CRATE_NAME, "sim-fields");
        assert_eq!(CORE_CRATE_NAME, "sim-core");
        assert_eq!(GEOM_CRATE_NAME, "sim-geom");
    }
}
