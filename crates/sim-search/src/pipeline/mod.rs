//! E8SIM-6：單點／批次評測管線（幾何 -> Dirac/光子卡尺 -> 訓練裁判）。
//!
//! 串接順序（唯一正典路徑）：
//! 1. sim_geom::D6LatticeEngine 建 DecMeshSnapshot（Paper 5 G1 Voronoi 散度）；
//! 2. sim_fields 量測 G2 厄米性 / G3 U(1) 協變 / G5 光子質量 m_gamma；
//! 3. sim_oracle::Paper4TrainingOracle（TrainingOracle trait）計物理 chi^2。
//!
//! 裁判政策紅線（E8SIM-5 G4 承接）：
//! - Super-K 單邊下界：tau_p < 2.4e34 yr -> Verdict::HardFail；tau_p >= 2.4e34 yr
//!   零懲罰（Delta chi^2 = 0.0）。裁判評分前一律把 super_k_tau_p 從 PhysicalObservables
//!   移除，確保高於下界的點不會被任何 chi^2 目標懲罰。
//! - Hyper-K 目標屬未來盲測保險箱，本模組絕不以其作為訓練剪枝條件。
//! - 未配置任何門檻（dsi_acceptance_band = None 且 chi2_prune_threshold = INFINITY）
//!   一律回報 PruningMode::UnprunedSweep，絕不宣稱通過剪枝篩選。
//!
//! 批次路徑以 rayon::par_iter() 平行評測，再依 CandidateId 排序後確定性寫入
//! sim_core::io::CandidateSink。

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use rayon::prelude::*;

use sim_geom::lattice::WindowSpec;

use sim_core::io::{CandidateSink, IoError};
use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground, WindowKind};
use sim_core::records::{CandidateRecord, EvalStage, Verdict};
use sim_core::traits::{
    ComplexGemmEngine, GemmDescriptor, GeometryEngine, HermitianEigensolver, NumericalSanityGate,
    OracleReport, PhysicalObservables, SolverDescriptor, TrainingOracle,
};
use sim_core::units::CandidateId;
use sim_fields::gates::{measure_g2, measure_g3, measure_g5_detailed};
use sim_fields::FieldsError;
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};
use sim_oracle::TrainingOracleConfig;

use crate::dsi::{self, DsiConfig, DsiError, DsiScan, Stage0Probe};
use crate::io::{
    BackendMeta, CampaignMeta, DedupMeta, DsiMeta, E8Meta, MemorySink, PruningMode, SpecMeta,
};
use crate::runtime::{
    eta_seconds, run_budgeted_stage, run_dedup_stage, Checkpoint, DedupStats, NoProgress,
    ProgressSink, RuntimeConfig, RuntimePools, StageBudget, StageStatus, StderrProgress,
};
use crate::sampling::GeomScanBox;
use crate::spec::{ExperimentSpec, SchemeKind};

mod canonical_point;
mod dedup_keys;
mod stage1_batch;
mod stage2_campaign;
mod stage2_g5_caliper;

pub use canonical_point::*;
pub use dedup_keys::*;
pub use stage1_batch::*;
pub use stage2_campaign::*;
pub use stage2_g5_caliper::*;

/// 通用掃描錯誤（spec / I/O / 幾何 / 場論 / 數值）。
#[derive(Debug)]
pub enum CampaignError {
    /// 實驗規格驗證失敗。
    Spec(crate::spec::SpecError),
    /// 落盤 I/O 失敗。
    Io(IoError),
    /// 幾何建構失敗。
    Geometry(sim_core::traits::GeomError),
    /// 場論算子組裝或量測失敗。
    Fields(FieldsError),
    /// 數值退化（非有限觀測量、掃描點 Stage 0 閘門未過等）。
    Numeric(String),
}

impl core::fmt::Display for CampaignError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Spec(error) => write!(f, "{error}"),
            Self::Io(error) => write!(f, "{error:?}"),
            Self::Geometry(error) => write!(f, "{error:?}"),
            Self::Fields(error) => write!(f, "{error}"),
            Self::Numeric(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CampaignError {}

impl From<crate::spec::SpecError> for CampaignError {
    fn from(error: crate::spec::SpecError) -> Self {
        Self::Spec(error)
    }
}

impl From<IoError> for CampaignError {
    fn from(error: IoError) -> Self {
        Self::Io(error)
    }
}

impl From<FieldsError> for CampaignError {
    fn from(error: FieldsError) -> Self {
        Self::Fields(error)
    }
}

/// 特徵值求解後端（Stage 2A 只求譜；JOBZ=N 加速入口 + 純 Rust 黃金核回退）。
pub enum C1BackendKind {
    /// Apple Accelerate zheevd_（JOBZ=N，feature accel-accelerate + macOS）。
    #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
    Accelerate(crate::accel::AccelerateHermitianEigensolver),
    /// Apple Accelerate zheevr$NEWLAPACK（MRRR 全譜；`--solver-mrrr` opt-in）。
    ///
    /// 預設**不使用**：TA amendment 尚未簽核（n=1212 正交性只作 diagnostic）。
    #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
    Mrrr(crate::accel::AccelerateZheevrEigensolver),
    /// OpenBLAS zheevd_（feature accel-openblas；Linux 一等公民的 FP64 路徑）。
    #[cfg(feature = "accel-openblas")]
    OpenBlas(crate::accel::OpenBlasHermitianEigensolver),
    /// 純 Rust CpuReference（零 feature 時的黃金回退；慢但同口徑）。
    Reference(sim_fields::PureRustHermitianEigensolver),
    /// 測試用計數後端：與 Reference 完全同數值路徑，僅多計一次 eigenvalues 呼叫。
    ///
    /// 用於證明 HardStep／κ=0 的去重路徑真的只解一次（TA 直驗核彈 5 的回歸鎖）。
    Instrumented {
        /// 實際求解器。
        inner: sim_fields::PureRustHermitianEigensolver,
        /// eigenvalues 呼叫次數。
        eigenvalue_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    },
}

/// 計算核心的顯式求解模式（取代隱形環境變數 `E8SIM_LEGACY_4V`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SolverMode {
    /// 2V 手性減半（生產預設；強制 FP64 spectral path）。
    #[default]
    Chiral2V,
    /// 舊 4V Wilson–Dirac 黃金參考路徑（僅供對照）。
    Legacy4V,
}

impl SolverMode {
    /// 穩定字串（寫入 `.e8meta.json` 與 `.e8ckpt` 指紋）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Chiral2V => "chiral_2v",
            Self::Legacy4V => "legacy_4v",
        }
    }
}

/// 特徵值求解後端＋顯式求解模式。
pub struct C1EigenBackend {
    kind: C1BackendKind,
    solver_mode: SolverMode,
}
impl C1EigenBackend {
    /// 依編譯 feature 選擇後端（OpenBLAS / Accelerate，否則純 Rust）。
    pub fn select() -> Self {
        #[cfg(feature = "accel-openblas")]
        {
            Self::with_default_kind(C1BackendKind::OpenBlas(
                crate::accel::OpenBlasHermitianEigensolver::new(),
            ))
        }
        #[cfg(all(
            not(feature = "accel-openblas"),
            all(feature = "accel-accelerate", target_os = "macos")
        ))]
        {
            Self::with_default_kind(C1BackendKind::Accelerate(
                crate::accel::AccelerateHermitianEigensolver::new(),
            ))
        }
        #[cfg(not(any(
            feature = "accel-openblas",
            all(feature = "accel-accelerate", target_os = "macos")
        )))]
        {
            Self::with_default_kind(C1BackendKind::Reference(
                sim_fields::PureRustHermitianEigensolver::new(),
            ))
        }
    }

    /// 依 `--solver-mrrr` 選擇 MRRR 全譜後端（feature 關閉時回退純 Rust）。
    ///
    /// MRRR 只在 G5／卡尺的全譜路徑有意義；Stage 2A 的 eigenvalues 會退化为
    /// 全譜求解（正確但較慢），因本模式是 opt-in 實驗後端。
    pub fn select_mrrr() -> Self {
        #[cfg(feature = "accel-openblas")]
        {
            Self::with_default_kind(C1BackendKind::OpenBlas(
                crate::accel::OpenBlasHermitianEigensolver::new(),
            ))
        }
        #[cfg(all(
            not(feature = "accel-openblas"),
            all(feature = "accel-accelerate", target_os = "macos")
        ))]
        {
            Self::with_default_kind(C1BackendKind::Mrrr(
                crate::accel::AccelerateZheevrEigensolver::new(),
            ))
        }
        #[cfg(not(any(
            feature = "accel-openblas",
            all(feature = "accel-accelerate", target_os = "macos")
        )))]
        {
            Self::with_default_kind(C1BackendKind::Reference(
                sim_fields::PureRustHermitianEigensolver::new(),
            ))
        }
    }

    /// 本次執行使用的複數 GEMM 引擎（feature 開啟時 Accelerate，否則純 Rust）。
    ///
    /// E8SIM-12 注入點：G5 的 `B = V†Y` 與光子卡尺的 10 次 `V†Y` 都經此引擎。
    pub fn gemm(&self) -> &'static dyn ComplexGemmEngine {
        #[cfg(feature = "accel-openblas")]
        {
            static GEMM: crate::accel::OpenBlasComplexGemm = crate::accel::OpenBlasComplexGemm;
            &GEMM
        }
        #[cfg(all(
            not(feature = "accel-openblas"),
            all(feature = "accel-accelerate", target_os = "macos")
        ))]
        {
            static GEMM: crate::accel::AccelerateComplexGemm = crate::accel::AccelerateComplexGemm;
            &GEMM
        }
        #[cfg(not(any(
            feature = "accel-openblas",
            all(feature = "accel-accelerate", target_os = "macos")
        )))]
        {
            static GEMM: sim_fields::gemm::PureRustComplexGemm =
                sim_fields::gemm::PureRustComplexGemm;
            &GEMM
        }
    }

    /// GEMM 後端描述子（寫入 .e8meta.json 與階段摘要）。
    pub fn gemm_descriptor(&self) -> GemmDescriptor {
        self.gemm().descriptor()
    }

    /// 求解器回退次數（只有 MRRR 可能非零；其餘路徑恆為 0）。
    pub fn solver_fallbacks(&self) -> usize {
        #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
        {
            match &self.kind {
                C1BackendKind::Mrrr(solver) => solver.fallback_count(),
                _ => 0,
            }
        }
        #[cfg(not(all(feature = "accel-accelerate", target_os = "macos")))]
        {
            0
        }
    }

    /// 後端揭露區塊（寫入 `.e8meta.json` 的 `backend` 欄位）。
    pub fn backend_meta(&self) -> BackendMeta {
        BackendMeta {
            gemm: self.gemm_descriptor().name.to_string(),
            solver: self.descriptor().name.to_string(),
            solver_fallbacks: self.solver_fallbacks() as u64,
            solver_mode: self.solver_mode().as_str().to_string(),
        }
    }

    /// 階段摘要單行：`[backend] gemm=... solver=... fallbacks=...`。
    pub fn summary_line(&self) -> String {
        format!(
            "[backend] gemm={} solver={} fallbacks={}",
            self.gemm_descriptor().name,
            self.descriptor().name,
            self.solver_fallbacks()
        )
    }

    /// 測試用計數後端（與 Reference 同路徑；只累計 eigenvalues 呼叫次數）。
    pub fn instrumented_reference() -> Self {
        Self::with_default_kind(C1BackendKind::Instrumented {
            inner: sim_fields::PureRustHermitianEigensolver::new(),
            eigenvalue_calls: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        })
    }

    fn with_default_kind(kind: C1BackendKind) -> Self {
        Self {
            kind,
            solver_mode: SolverMode::Chiral2V,
        }
    }

    /// 本次執行的求解模式。
    pub const fn solver_mode(&self) -> SolverMode {
        self.solver_mode
    }

    /// 以顯式模式建構後端（CLI 入口層唯一合法注入點）。
    pub fn with_solver_mode(mut self, mode: SolverMode) -> Self {
        self.solver_mode = mode;
        self
    }

    /// 是否走 2V 手性路徑。
    pub const fn use_chiral_2v(&self) -> bool {
        matches!(self.solver_mode, SolverMode::Chiral2V)
    }

    /// 計數後端目前已呼叫 eigenvalues 的次數（非計數後端回 None）。
    pub fn eigenvalue_calls(&self) -> Option<usize> {
        match &self.kind {
            C1BackendKind::Instrumented {
                eigenvalue_calls, ..
            } => Some(eigenvalue_calls.load(std::sync::atomic::Ordering::SeqCst)),
            _ => None,
        }
    }

    /// 是否為硬體加速後端。
    pub fn is_accelerated(&self) -> bool {
        #[cfg(feature = "accel-openblas")]
        {
            matches!(&self.kind, C1BackendKind::OpenBlas(_))
        }
        #[cfg(all(
            not(feature = "accel-openblas"),
            all(feature = "accel-accelerate", target_os = "macos")
        ))]
        {
            matches!(
                &self.kind,
                C1BackendKind::Accelerate(_) | C1BackendKind::Mrrr(_)
            )
        }
        #[cfg(not(any(
            feature = "accel-openblas",
            all(feature = "accel-accelerate", target_os = "macos")
        )))]
        {
            false
        }
    }

    /// 求解器描述子（寫入 meta 供溯源）。
    pub fn descriptor(&self) -> SolverDescriptor {
        match &self.kind {
            #[cfg(feature = "accel-openblas")]
            C1BackendKind::OpenBlas(solver) => solver.descriptor(),
            #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
            C1BackendKind::Accelerate(solver) => solver.descriptor(),
            #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
            C1BackendKind::Mrrr(solver) => solver.descriptor(),
            C1BackendKind::Reference(solver) => solver.descriptor(),
            C1BackendKind::Instrumented { inner, .. } => inner.descriptor(),
        }
    }

    /// 轉為特徵向量注入介面（G5 與光子卡尺需要全譜特徵向量）。
    pub fn as_solver(&self) -> &dyn sim_core::traits::HermitianEigensolver {
        match &self.kind {
            #[cfg(feature = "accel-openblas")]
            C1BackendKind::OpenBlas(solver) => solver,
            #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
            C1BackendKind::Accelerate(solver) => solver,
            #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
            C1BackendKind::Mrrr(solver) => solver,
            C1BackendKind::Reference(solver) => solver,
            C1BackendKind::Instrumented { inner, .. } => inner,
        }
    }

    /// 只求升序特徵值（Stage 2A 用；加速後端走 JOBZ=N）。
    pub fn eigenvalues(&self, n: usize, matrix: &[[f64; 2]]) -> Result<Vec<f64>, CampaignError> {
        match &self.kind {
            #[cfg(feature = "accel-openblas")]
            C1BackendKind::OpenBlas(solver) => solver
                .solve_complex_hermitian_eigenvalues(n, matrix)
                .map_err(|reason| CampaignError::Numeric(format!("eigensolver: {reason}"))),
            #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
            C1BackendKind::Accelerate(solver) => solver
                .solve_complex_hermitian_eigenvalues(n, matrix)
                .map_err(|reason| CampaignError::Numeric(format!("eigensolver: {reason}"))),
            #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
            C1BackendKind::Mrrr(solver) => {
                // zheevr$NEWLAPACK 沒有「只求特徵值」模式：以全譜求解後丟棄向量。
                let (evals, _vectors) = solver
                    .solve_complex_hermitian(n, matrix)
                    .map_err(|reason| CampaignError::Numeric(format!("eigensolver: {reason}")))?;
                Ok(evals)
            }
            C1BackendKind::Reference(solver) => {
                let (evals, _vectors) = solver
                    .solve_complex_hermitian(n, matrix)
                    .map_err(|reason| CampaignError::Numeric(format!("eigensolver: {reason}")))?;
                Ok(evals)
            }
            C1BackendKind::Instrumented {
                inner,
                eigenvalue_calls,
            } => {
                eigenvalue_calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let (evals, _vectors) = inner
                    .solve_complex_hermitian(n, matrix)
                    .map_err(|reason| CampaignError::Numeric(format!("eigensolver: {reason}")))?;
                Ok(evals)
            }
        }
    }
}

/// Stage 2A 求解精度（TA option A：FP32 粗篩、FP64 確認）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage2APrecision {
    /// FP32 cheevd_ 粗篩（僅 macOS + accel-accelerate；非加速後端自動回退 FP64）。
    Fp32Screen,
    /// 全 FP64（zheevd_；Top-N 複核／G5／光子卡尺一律此精度）。
    Fp64,
}

impl Stage2APrecision {
    /// 穩定字串（寫入 .e8meta.json）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fp32Screen => "fp32_coarse",
            Self::Fp64 => "fp64_strict",
        }
    }
}

impl C1EigenBackend {
    /// 預設 Stage 2A 精度：有 Accelerate 用 FP32 粗篩，否則（純 Rust）只能 FP64。
    /// OpenBLAS 後端目前只提供 FP64，也回傳 FP64。
    pub fn default_stage2a_precision(&self) -> Stage2APrecision {
        #[cfg(feature = "accel-openblas")]
        {
            Stage2APrecision::Fp64
        }
        #[cfg(not(feature = "accel-openblas"))]
        if self.is_accelerated() {
            Stage2APrecision::Fp32Screen
        } else {
            Stage2APrecision::Fp64
        }
    }

    /// Stage 2A 專用：依精度選擇 FP32 粗篩或 FP64 求解。
    ///
    /// FP32 只允許出現在 Stage 2A 掃描；呼叫端（refine／G5／卡尺）一律傳 Fp64。
    pub fn eigenvalues_with_precision(
        &self,
        n: usize,
        matrix: &[[f64; 2]],
        precision: Stage2APrecision,
    ) -> Result<Vec<f64>, CampaignError> {
        if precision == Stage2APrecision::Fp32Screen {
            #[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
            {
                if let C1BackendKind::Accelerate(solver) = &self.kind {
                    let evals = solver
                        .solve_complex_hermitian_eigenvalues_f32(n, matrix)
                        .map_err(|reason| {
                            CampaignError::Numeric(format!("fp32 screening eigensolver: {reason}"))
                        })?;
                    if evals.len() != n {
                        return Err(CampaignError::Numeric(
                            "fp32 screening eigensolver returned wrong eigenvalue count"
                                .to_string(),
                        ));
                    }
                    return Ok(evals);
                }
            }
        }
        self.eigenvalues(n, matrix)
    }
}

/// 階段執行期上下文（池、進度、檢查點與預算來源）。
pub struct StageRuntime<'a> {
    /// 執行期設定（三池 + 每階段預算 + resume）。
    pub config: &'a RuntimeConfig,
    /// 已建置的三池。
    pub pools: &'a RuntimePools,
    /// 進度接收器。
    pub progress: &'a dyn ProgressSink,
    /// 續跑檢查點（`None` 表示不讀不寫）。
    pub checkpoint: Option<&'a Checkpoint>,
}

impl StageRuntime<'_> {
    /// 為新階段建立預算（每階段各自起算）。
    pub(crate) fn budget(&self) -> StageBudget {
        StageBudget::new(self.config.max_stage_seconds)
    }

    pub(crate) fn dense_concurrency(&self) -> usize {
        self.pools.config().dense
    }

    pub(crate) fn sparse_concurrency(&self) -> usize {
        self.pools.config().sparse
    }

    pub(crate) fn geom_concurrency(&self) -> usize {
        self.pools.config().geom
    }
}

/// 單一階段報告（進度契約＋續跑狀態）。
#[derive(Debug, Clone)]
pub struct StageReport {
    /// 階段名稱（`stage1`／`stage2a`／`refine`／`g5`／`caliper`）。
    pub stage: String,
    /// 階段狀態。
    pub status: StageStatus,
    /// 已完成任務數。
    pub completed: usize,
    /// 總任務數。
    pub total: usize,
    /// 階段 wall clock（秒）。
    pub elapsed_s: f64,
    /// 本階段去重統計（無去重階段為 0）。
    pub dedup: DedupStats,
}

impl StageReport {
    /// 階段耗時（毫秒）。
    pub fn elapsed_ms(&self) -> u128 {
        (self.elapsed_s * 1000.0).round() as u128
    }

    /// 是否完整跑完。
    pub fn is_complete(&self) -> bool {
        self.status == StageStatus::Complete
    }
}

/// 整次執行的狀態（寫入 `.e8meta.json` 的 `run_status`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    /// 所有階段完成。
    Complete,
    /// 至少一個階段因 `--max-stage-seconds` 提前結束。
    TimedOutPartial,
}

impl RunStatus {
    /// 穩定字串（`complete`／`timed_out_partial`）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::TimedOutPartial => "timed_out_partial",
        }
    }
}

/// 整次執行的階段彙總（逾時欄位與去重總帳）。
#[derive(Debug, Clone, Default)]
pub struct RunReport {
    /// 已執行階段的報告（依執行順序）。
    pub stages: Vec<StageReport>,
    /// 由 `.e8ckpt` 重放的完成項次數。
    pub checkpoint_replays: usize,
}

impl RunReport {
    /// 追加一個階段報告。
    pub fn push_stage(&mut self, report: StageReport) {
        self.stages.push(report);
    }

    /// 整次執行狀態（任一階段逾時即 `TimedOutPartial`）。
    pub fn status(&self) -> RunStatus {
        if self.stages.iter().any(|stage| !stage.is_complete()) {
            RunStatus::TimedOutPartial
        } else {
            RunStatus::Complete
        }
    }

    /// 已完成任務總數。
    pub fn completed_tasks(&self) -> usize {
        self.stages.iter().map(|stage| stage.completed).sum()
    }

    /// 已執行階段宣告的任務總數。
    pub fn total_tasks(&self) -> usize {
        self.stages.iter().map(|stage| stage.total).sum()
    }

    /// 跨階段去重總帳。
    pub fn dedup(&self) -> DedupStats {
        self.stages
            .iter()
            .fold(DedupStats::default(), |acc, stage| acc.merge(stage.dedup))
    }

    /// 第一個逾時階段（若無則 None）。
    pub fn timed_out_stage(&self) -> Option<&StageReport> {
        self.stages.iter().find(|stage| !stage.is_complete())
    }
}

/// 把 runtime 揭露欄位**結構化寫入** `.e8meta.json`：`run_status／completed_tasks／
/// total_tasks／dedup{unique,executed,hits}`。
///
/// 實作方式：複製 `E8Meta` 後直接設定四個 `Option` 欄位，再交給
/// `E8Meta::to_json` 序列化；**不再**用 `find／format!` 字串注入
/// （找不到 campaign 區塊時不會靜默丟欄位）。欄位由 io 模組的 `E8Meta` 定義
/// （L2 已核准擴大白名單，僅新增四欄與其序列化，不動既有欄位名／順序語意）。
///
/// `checkpoint_replays` **刻意不進 meta**：它是「這次怎麼跑」的過程量，
/// 寫進 meta 會讓續跑產物與一次跑完不再 byte-identical（票面 A3 硬要求）。
/// CLI 與測試共用本函式作為唯一序列化點。
pub fn meta_json_with_run_report(meta: &E8Meta, report: &RunReport) -> String {
    // 結構化寫入：直接填 E8Meta 的四個 runtime 欄位再序列化（不再以字串
    // find／拼接注入；找不到 campaign 也不會靜默丟欄位）。
    let mut meta = meta.clone();
    meta.run_status = Some(report.status().as_str().to_string());
    meta.completed_tasks = Some(report.completed_tasks() as u64);
    meta.total_tasks = Some(report.total_tasks() as u64);
    let dedup = report.dedup();
    meta.dedup = Some(DedupMeta {
        unique: dedup.unique as u64,
        executed: dedup.executed as u64,
        hits: dedup.hits as u64,
    });
    meta.to_json()
}

/// 把 `RuntimeError` 轉成通用實驗錯誤。
pub fn runtime_error(error: crate::runtime::RuntimeError) -> CampaignError {
    CampaignError::Numeric(format!("runtime: {error}"))
}
