//! E8SIM-7B：Zone B 硬體加速後端（feature 預設全關，未開時自動回退純 Rust 黃金核）。
//!
//! - accel-accelerate：Apple Accelerate zheevd_ / dsyevd_ FP64 後端（macOS 限定）；
//!   全譜分解（JOBZ='V'）與只求特徵值（JOBZ='N'，Stage 2A 加速）共用同一 FFI 模組；
//! - accel-cusolver：CUDA cuSOLVER 介面骨架，無 CUDA SDK 時僅定義純 Rust 型別，零連結負擔；
//! - accel-openblas：OpenBLAS LP64 BLAS/LAPACK FP64 後端（Linux 一等公民路徑）；
//! - audit：差分審計度量（純 Rust，無 unsafe），供 tests/differential_audit.rs 使用。
//!
//! 安全邊界：unsafe 只允許出現在 accelerate_ffi.rs 與 openblas_ffi.rs，且每處都附
//! SAFETY 註解；本檔與 accelerate.rs、audit.rs 一律零 unsafe。

#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
mod accelerate_ffi;

#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
mod accelerate;

pub mod audit;

#[cfg(all(feature = "accel-accelerate", target_os = "macos"))]
pub use accelerate::{
    AccelerateComplexGemm, AccelerateComplexSvd, AccelerateHermitianEigensolver,
    AccelerateSymmetricEigensolver, AccelerateZheevdNewLapackEigensolver,
    AccelerateZheevrEigensolver, CBLAS_GEMM_NAME, GEMM_MAX_AUDIT_REL_ERROR, HERMITIAN_SOLVER_NAME,
    MAX_AUDIT_ABS_ERROR, NEWLAPACK_SOLVER_NAME, SVD_MAX_AUDIT_REL_ERROR, SYMMETRIC_SOLVER_NAME,
    ZGESDD_SVD_NAME, ZHEEVR_SOLVER_NAME,
};

#[cfg(feature = "accel-openblas")]
mod openblas_ffi;

#[cfg(feature = "accel-openblas")]
pub use openblas_ffi::{
    OpenBlasComplexGemm, OpenBlasComplexSvd, OpenBlasHermitianEigensolver,
    OpenBlasSymmetricEigensolver,
};

/// CUDA cuSOLVER 後端介面骨架（E8SIM-7B）。
///
/// 本票只交付「無 SDK 也能乾淨編譯」的介面骨架：不做任何 FFI、不引入第三方 crate，
/// 也不在 accel-cusolver 開啟時改變任何執行路徑。實際 cusolverDnZheevd 綁定需在
/// 後續票據取得 CUDA SDK 後補上，且 unsafe 僅能新增於 FFI 模組。
#[cfg(feature = "accel-cusolver")]
pub mod cusolver {
    /// 骨架狀態：本票不連結真實 cuSOLVER。
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CusolverStatus {
        /// 介面骨架就緒，尚未連結 CUDA SDK。
        SkeletonOnly,
        /// 已連結 CUDA SDK（本票不實作）。
        Linked,
    }

    /// cuSOLVER 複數厄米求解器骨架標記。
    #[derive(Debug, Clone, Copy, Default)]
    pub struct CusolverHermitianEigensolver;

    impl CusolverHermitianEigensolver {
        /// 建構骨架求解器。
        pub const fn new() -> Self {
            Self
        }

        /// 目前後端狀態（本票恆為 SkeletonOnly）。
        pub const fn status(&self) -> CusolverStatus {
            CusolverStatus::SkeletonOnly
        }

        /// 是否可實際求解（本票恆為 false：無 SDK 連結）。
        pub const fn is_available(&self) -> bool {
            false
        }
    }
}
