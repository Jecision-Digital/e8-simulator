//! 核心運算、幾何引擎與訓練組裁判合約。
//! 注意：盲測保險箱型別嚴禁定義於 sim-core！
//! 盲測模組僅存在於 `sim-oracle` 的可選 feature `blind-eval` 內，於編譯期徹底杜絕 `sim-search` 偷看。

use crate::params::{EvalContext, GeomKnobVector};
use crate::records::Verdict;
use crate::units::{Dimensionless, GeV, Years};

/// 計算後端標記（供差分審計與實驗報表紀錄溯源）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BackendKind {
    /// Zone A 零依賴純 Rust 真值基準核
    CpuReference,
    /// CPU 最佳化線性代數後端（如 Apple Accelerate LAPACK / OpenBLAS）
    CpuBlasLapack,
    /// GPU FP64 加速後端（CUDA cuSOLVER / ROCm rocSOLVER / WGPU）
    GpuFp64,
    /// 未來擴充之異質加速器（NPU / ASIC / 客製算子）
    CustomAccel,
}

/// 求解器描述子（v1.2.1：不 derive Eq，因含 f64）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolverDescriptor {
    pub name: &'static str,
    pub backend: BackendKind,
    /// 對 Zone A CpuReference 的最大允許特徵值差分誤差上界（FP64 嚴格鎖定 1e-13）
    pub max_audit_abs_error: f64,
}

/// 熱點算子 #1：實對稱特徵值求解器（用於 Laplacian / Regge / 3d 原子軌域 C-3）
pub trait SymmetricEigensolver: Send + Sync {
    fn descriptor(&self) -> SolverDescriptor;

    /// 輸入實對稱矩陣（展平 n x n 列優先：`matrix[row * n + col]`），
    /// 回傳升序實數特徵值 `Vec<f64>` 與對應特徵向量 `Vec<f64>`（欄連續：第 k 個向量第 row 分量為 `vecs[k * n + row]`）。
    fn solve_real_symmetric(
        &self,
        n: usize,
        matrix: &[f64],
    ) -> Result<(Vec<f64>, Vec<f64>), &'static str>;
}

/// 熱點算子 #2：複數厄米特徵值求解器（核心 95% 瓶頸！用於 4V x 4V 複數 Wilson-Dirac H_W[g, U]）
pub trait HermitianEigensolver: Send + Sync {
    fn descriptor(&self) -> SolverDescriptor;

    /// 輸入複數厄米矩陣（展平 n x n 列優先：`matrix_re_im[row * n + col] = [re, im]`），
    /// 回傳升序實數特徵值 `Vec<f64>` 與對應複數特徵向量 `Vec<[f64; 2]>`：
    /// **固定索引約定**：第 `k` 個特徵向量之第 `row` 分量位於 `vecs[k * n + row]`（便於對接 Accelerate/LAPACK 欄優先佈局）。
    fn solve_complex_hermitian(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<(Vec<f64>, Vec<[f64; 2]>), &'static str>;
}

/// 複數矩陣相乘的轉置模式（GEMM 的 `op(·)`；對齊 CBLAS `NoTrans`／`ConjTrans`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GemmTranspose {
    /// `op(M) = M`（CBLAS `CblasNoTrans`）。
    None,
    /// `op(M) = M^H`（複共軛轉置；CBLAS `CblasConjTrans`）。
    ConjTranspose,
}

/// 複數矩陣乘法後端描述子（供差分審計與實驗報表溯源）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GemmDescriptor {
    /// 後端名稱（如 `pure-rust-complex-gemm`、`apple-accelerate-cblas-zgemm-fp64`）。
    pub name: &'static str,
    /// 計算後端標記。
    pub backend: BackendKind,
    /// 對 Zone A CpuReference 的最大允許 Frobenius 相對誤差上界
    /// （PureRust 真值核恆為 0.0；Accelerate FP64 嚴格鎖定 1e-14）。
    pub max_audit_rel_error: f64,
}

/// 熱點算子 #3：複數矩陣乘法引擎 `C = alpha·op(A)·op(B) + beta·C`（E8SIM-12）。
///
/// 記憶體契約（與 `HermitianEigensolver` 的 `vecs[k * n + row]` 同序）：
/// - **欄優先（column-major）**、交錯 `[re, im]`；
/// - 元素 `(row, col)` 位於 `a[row + col * lda]`；
/// - 複數純量 `alpha`／`beta` 以 `[re, im]` 表示。
///
/// 左／右運算元各自支援 `NoTrans`／`ConjTranspose`（D1 裁決）。
/// Zone A 逐位元鎖（D4）：
/// - `zgemm(None, None, …)` 的每個輸出元素必須以 k 遞增累加，並在
///   `op(A)(i, k) == 0` 時跳過，與 `photon.rs::matmul_cpx` 的 i-k-j 相同；
/// - `zgemm(ConjTranspose, None, …)` 必須與 `duhamel_second_variation` 的
///   `B = V^H Y` 迴圈逐位元相同。
pub trait ComplexGemmEngine: Send + Sync {
    fn descriptor(&self) -> GemmDescriptor;

    /// `C(m×n) = alpha·op(A)·op(B) + beta·C`。
    ///
    /// - `op(A)` 為 m×k、`op(B)` 為 k×n；physical A／B 的維度由 `trans_*` 決定；
    /// - `a`／`b`／`c` 為欄優先交錯複數緩衝，領先維度分別為 `lda`／`ldb`／`ldc`；
    /// - `beta == [0, 0]` 時不讀取 `c` 的舊值（BLAS 慣例；本引擎仍會把 `c` 覆寫為 0）。
    #[allow(clippy::too_many_arguments)]
    fn zgemm(
        &self,
        trans_a: GemmTranspose,
        trans_b: GemmTranspose,
        m: usize,
        n: usize,
        k: usize,
        alpha: [f64; 2],
        a: &[[f64; 2]],
        lda: usize,
        b: &[[f64; 2]],
        ldb: usize,
        beta: [f64; 2],
        c: &mut [[f64; 2]],
        ldc: usize,
    ) -> Result<(), &'static str>;
}

/// 複數奇異值分解結果（E8SIM-12B）。
///
/// 記憶體契約與 LAPACK `zgesdd` 一致：
/// - `singular_values` 為**降序**（LAPACK 慣例）；
/// - `u` 為 m×m **欄優先**交錯緩衝：`u[row + col * m] = U(row, col)`；
/// - `vt` 為 n×n 欄優先交錯緩衝：`vt[row + col * n] = V^H(row, col)`
///   （**不是 V**；重建時 `A = U · diag(s) · V^H` 直接使用 `vt`）。
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexSvd {
    /// 降序奇異值（長度 `min(m, n)`；本票使用方陣 m = n）。
    pub singular_values: Vec<f64>,
    /// 左奇異向量矩陣 `U`（m×m 欄優先）。
    pub u: Vec<[f64; 2]>,
    /// 右奇異向量共軛轉置 `V^H`（n×n 欄優先）。
    pub vt: Vec<[f64; 2]>,
}

/// 複數奇異值分解後端描述子（供差分審計與實驗報表溯源）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvdDescriptor {
    /// 後端名稱（如 `pure-rust-gram-svd`、`apple-accelerate-zgesdd-fp64`）。
    pub name: &'static str,
    /// 計算後端標記。
    pub backend: BackendKind,
    /// 對 Zone A CpuReference 的最大允許重建相對誤差上界
    /// （PureRust 真值核恆為 0.0；Accelerate FP64 嚴格鎖定 1e-12）。
    pub max_audit_rel_error: f64,
}

/// 熱點算子 #4：複數奇異值分解 `A = U · diag(s) · V^H`（E8SIM-12B）。
///
/// 供手性減半的 Gram 路徑在奇異值過小、或 `||A||_inf` 超過門檻時走直接
/// 2V×2V SVD（避免 `A^H A` 平方條件數）。`a` 為 `m×n` **欄優先**交錯緩衝
/// （`a[row + col * lda]`）。
pub trait ComplexSvdEngine: Send + Sync {
    fn descriptor(&self) -> SvdDescriptor;

    /// 對欄優先 `m×n` 矩陣做完整奇異值分解（`JOBZ = 'A'`）。
    fn zgesvd(
        &self,
        m: usize,
        n: usize,
        a: &[[f64; 2]],
        lda: usize,
    ) -> Result<ComplexSvd, &'static str>;
}

/// 程式正確性與數值穩定硬閘門（Hard Sanity Gate）
/// 嚴禁混入物理實驗 chi^2！任何一項超標均代表數值退化或程式碼錯誤。
#[derive(Debug, Clone, Copy)]
pub struct NumericalSanityGate {
    /// Paper 5 G1: Voronoi 閉合細胞散度誤差（門檻 < 1e-14）
    pub voronoi_div_err: f64,
    /// Dirac 算子厄米誤差（門檻 < 1e-14；Stage 0 尚未計算時為 f64::NAN）
    pub hermiticity_err: f64,
    /// U(1) 連桿規範協變誤差（門檻 < 1e-14；Stage 0 尚未計算時為 f64::NAN）
    pub gauge_cov_err: f64,
    /// Paper 5 G2-G5: 無質量光子質量殘差（門檻 < 1e-12；Stage 0 尚未計算時為 f64::NAN）
    pub m_gamma: f64,
}

impl NumericalSanityGate {
    pub const VORONOI_DIV_TOL: f64 = 1.0e-14;
    pub const HERMITICITY_TOL: f64 = 1.0e-14;
    pub const GAUGE_COV_TOL: f64 = 1.0e-14;
    pub const M_GAMMA_TOL: f64 = 1.0e-12;

    /// Stage 0（幾何拓撲階段）閘門：只檢核 Voronoi 散度誤差（NaN 視為不通過）
    pub fn stage0_passed(&self) -> bool {
        self.voronoi_div_err < Self::VORONOI_DIV_TOL
    }

    /// Stage 1+（Dirac 與光子卡尺階段）全數值閘門（任一欄位為 NaN 均視為不通過）
    pub fn stage1_passed(&self) -> bool {
        self.stage0_passed()
            && self.hermiticity_err < Self::HERMITICITY_TOL
            && self.gauge_cov_err < Self::GAUGE_COV_TOL
            && self.m_gamma < Self::M_GAMMA_TOL
    }
}

/// 訓練組純物理觀測量（支援四階段早停以 Option 表示尚未計算之階段，嚴禁偽造假值）
#[derive(Debug, Clone, Copy, Default)]
pub struct PhysicalObservables {
    pub dsi_amp: Option<Dimensionless>,
    pub c_em_sq: Option<Dimensionless>,
    pub z_harm: Option<Dimensionless>,
    pub alpha_gut_inv: Option<Dimensionless>,
    pub m_gut: Option<GeV>,
    pub super_k_tau_p: Option<Years>,
}

/// 裁判評分報告
#[derive(Debug, Clone, Copy)]
pub struct OracleReport {
    pub verdict: Verdict,
    pub max_norm_residual: f64,
    pub total_chi2: f64,
}

/// 訓練組裁判介面（sim-search 唯一可見之裁判介面；先檢核數值閘門，再依已計算物理量計 chi^2）
pub trait TrainingOracle: Send + Sync {
    /// Stage 1 快速早停剪枝（僅需 ln(phi)-DSI 振幅即可決定是否剪除）
    fn eval_stage1_dsi(&self, dsi_amp: Dimensionless) -> Verdict;

    /// 完整或階段性物理對撞評分
    fn evaluate_training(
        &self,
        sanity: &NumericalSanityGate,
        phys: &PhysicalObservables,
    ) -> OracleReport;
}

/// 幾何引擎錯誤
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeomError {
    EmptyPointCloud,
    NonPositiveDualStar0 {
        vertex: usize,
    },
    NonPositiveDualStar1 {
        edge: usize,
    },
    DegenerateVoronoiCell {
        vertex: usize,
    },
    InvalidScaleFactor,
    /// 平滑視窗參數違反安全上限（如 SmoothGaussian 超出 sigma_w <= 0.30 或 w_cut <= 1.25）
    WindowCutoffExceeded,
}

/// 單次幾何構建合約（顯式區分理論旋鈕 knobs 與評測背景 ctx，原生支援 G0-1 與 DSI 掃描）
pub trait GeometryEngine<M>: Send + Sync {
    fn build_geometry(&self, knobs: &GeomKnobVector, ctx: &EvalContext) -> Result<M, GeomError>;
}

#[cfg(test)]
mod tests {
    use super::{
        BackendKind, NumericalSanityGate, OracleReport, PhysicalObservables, SolverDescriptor,
    };
    use crate::records::Verdict;

    #[test]
    fn stage0_passes_when_only_stage1_fields_are_nan() {
        let gate = NumericalSanityGate {
            voronoi_div_err: 0.0,
            hermiticity_err: f64::NAN,
            gauge_cov_err: f64::NAN,
            m_gamma: f64::NAN,
        };
        assert!(gate.stage0_passed());
        assert!(!gate.stage1_passed());
    }

    #[test]
    fn stage1_requires_all_numerical_metrics_below_tolerance() {
        let gate = NumericalSanityGate {
            voronoi_div_err: 0.0,
            hermiticity_err: 0.0,
            gauge_cov_err: 0.0,
            m_gamma: f64::NAN,
        };
        assert!(gate.stage0_passed());
        assert!(!gate.stage1_passed());

        let gate = NumericalSanityGate {
            voronoi_div_err: 1.0e-15,
            hermiticity_err: 1.0e-15,
            gauge_cov_err: 1.0e-15,
            m_gamma: 1.0e-13,
        };
        assert!(gate.stage0_passed());
        assert!(gate.stage1_passed());

        let failing_voronoi = NumericalSanityGate {
            voronoi_div_err: 1.0e-13,
            hermiticity_err: f64::NAN,
            gauge_cov_err: f64::NAN,
            m_gamma: f64::NAN,
        };
        assert!(!failing_voronoi.stage0_passed());
        assert!(!failing_voronoi.stage1_passed());
    }

    #[test]
    fn physical_observables_default_to_not_yet_computed() {
        let phys = PhysicalObservables::default();
        assert!(phys.dsi_amp.is_none());
        assert!(phys.c_em_sq.is_none());
        assert!(phys.z_harm.is_none());
        assert!(phys.alpha_gut_inv.is_none());
        assert!(phys.m_gut.is_none());
        assert!(phys.super_k_tau_p.is_none());
    }

    #[test]
    fn solver_descriptor_is_partial_eq_without_eq() {
        let descriptor = SolverDescriptor {
            name: "cpu-reference",
            backend: BackendKind::CpuReference,
            max_audit_abs_error: 1.0e-13,
        };
        assert_eq!(descriptor, descriptor);
        assert_eq!(descriptor.backend, BackendKind::CpuReference);
    }

    #[test]
    fn oracle_report_keeps_verdict_separate_from_chi2() {
        let report = OracleReport {
            verdict: Verdict::NumericalSanityFail,
            max_norm_residual: f64::NAN,
            total_chi2: f64::NAN,
        };
        assert_eq!(report.verdict, Verdict::NumericalSanityFail);
        assert!(report.max_norm_residual.is_nan());
        assert!(report.total_chi2.is_nan());
    }
}
