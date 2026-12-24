//! 統一 `ComputeBackend` 工廠：封裝 Zone B 的求解器／GEMM／SVD 選擇與 `SolverMode`。
//!
//! 目的：讓實驗模組與 examples 不再各自複製後端 cfg 區塊
//! 區塊；所有後端選擇、`.e8meta.json` 揭露與 `.e8ckpt` 指紋都從此入口取得。

use sim_core::traits::{
    ComplexGemmEngine, ComplexSvdEngine, HermitianEigensolver, SymmetricEigensolver,
};

use crate::io::BackendMeta;

/// 本 crate 編譯時是否啟用 macOS Accelerate 後端。
pub const ACCEL_ACCELERATE_ENABLED: bool =
    cfg!(all(feature = "accel-accelerate", target_os = "macos"));
/// 本 crate 編譯時是否啟用 Linux OpenBLAS 後端。
pub const ACCEL_OPENBLAS_ENABLED: bool = cfg!(feature = "accel-openblas");
use crate::pipeline::{C1EigenBackend, SolverMode};

/// 統一計算後端（包裝既有 `C1EigenBackend`，舊符號保持可用）。
///
/// # Examples
///
/// ```
/// use sim_search::ComputeBackend;
/// use sim_search::pipeline::SolverMode;
/// let backend = ComputeBackend::select();
/// assert_eq!(backend.solver_mode(), SolverMode::Chiral2V);
/// assert!(!backend.backend_meta().gemm.is_empty());
/// ```
pub struct ComputeBackend {
    inner: C1EigenBackend,
}

impl ComputeBackend {
    /// 依編譯 feature 選擇後端（OpenBLAS / Accelerate，否則純 Rust）。
    pub fn select() -> Self {
        Self {
            inner: C1EigenBackend::select(),
        }
    }

    /// 選擇 MRRR 全譜後端（`--solver-mrrr` opt-in；feature 關閉時回退純 Rust）。
    pub fn select_mrrr() -> Self {
        Self {
            inner: C1EigenBackend::select_mrrr(),
        }
    }

    /// 設定顯式求解模式（`.e8meta.json` 與 `.e8ckpt` 指紋同步）。
    pub fn with_solver_mode(mut self, mode: SolverMode) -> Self {
        self.inner = self.inner.with_solver_mode(mode);
        self
    }

    /// 本次求解模式。
    pub fn solver_mode(&self) -> SolverMode {
        self.inner.solver_mode()
    }

    /// 底層 `C1EigenBackend`（相容既有呼叫端）。
    pub fn inner(&self) -> &C1EigenBackend {
        &self.inner
    }

    /// 複數厄米特徵解（G5／卡尺全譜）。
    pub fn hermitian(&self) -> &dyn HermitianEigensolver {
        self.inner.as_solver()
    }

    /// 複數 GEMM（G5 的 `V†Y` 與卡尺）。
    pub fn gemm(&self) -> &'static dyn ComplexGemmEngine {
        self.inner.gemm()
    }

    /// 實對稱特徵解（幾何／DEC 純量哈密頓）。
    pub fn symmetric(&self) -> Box<dyn SymmetricEigensolver> {
        #[cfg(feature = "accel-openblas")]
        {
            Box::new(crate::accel::OpenBlasSymmetricEigensolver::new())
        }
        #[cfg(all(
            not(feature = "accel-openblas"),
            all(feature = "accel-accelerate", target_os = "macos")
        ))]
        {
            Box::new(crate::accel::AccelerateSymmetricEigensolver::new())
        }
        #[cfg(not(any(
            feature = "accel-openblas",
            all(feature = "accel-accelerate", target_os = "macos")
        )))]
        {
            Box::new(sim_geom::eigensolver::PureRustSymmetricEigensolver::new())
        }
    }

    /// 複數 SVD（手性 Gram 條件數護欄的 direct 路徑）。
    pub fn svd(&self) -> Box<dyn ComplexSvdEngine> {
        #[cfg(feature = "accel-openblas")]
        {
            Box::new(crate::accel::OpenBlasComplexSvd::new())
        }
        #[cfg(all(
            not(feature = "accel-openblas"),
            all(feature = "accel-accelerate", target_os = "macos")
        ))]
        {
            Box::new(crate::accel::AccelerateComplexSvd::new())
        }
        #[cfg(not(any(
            feature = "accel-openblas",
            all(feature = "accel-accelerate", target_os = "macos")
        )))]
        {
            Box::new(sim_fields::PureRustComplexSvd::new())
        }
    }

    /// `.e8meta.json` 的 `backend` 區塊（含 solver_mode）。
    pub fn backend_meta(&self) -> BackendMeta {
        self.inner.backend_meta()
    }

    /// `.e8ckpt` 情境指紋：GEMM／求解器／SolverMode 任一不同即不命中。
    pub fn context_fingerprint(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        let mut feed = |byte: u8| {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        };
        for byte in format!(
            "gemm={};solver={};mode={}",
            self.inner.gemm_descriptor().name,
            self.inner.descriptor().name,
            self.solver_mode().as_str()
        )
        .bytes()
        {
            feed(byte);
        }
        hash
    }
}

impl From<C1EigenBackend> for ComputeBackend {
    fn from(inner: C1EigenBackend) -> Self {
        Self { inner }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_defaults_to_chiral_and_fingerprints_mode() {
        let default = ComputeBackend::select();
        assert_eq!(default.solver_mode(), SolverMode::Chiral2V);
        assert!(!default.backend_meta().gemm.is_empty());
        assert!(!default.backend_meta().solver.is_empty());
        let legacy = ComputeBackend::select().with_solver_mode(SolverMode::Legacy4V);
        assert_eq!(legacy.solver_mode(), SolverMode::Legacy4V);
        assert_ne!(default.context_fingerprint(), legacy.context_fingerprint());
        assert!(legacy.symmetric().descriptor().name == default.symmetric().descriptor().name);
    }
}
