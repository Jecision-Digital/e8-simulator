//! Apple Accelerate FP64 後端（E8SIM-7B）：zheevd_ / dsyevd_ 的 trait 實作。
//!
//! 佈局契約：
//! - 輸入 matrix_re_im[row * n + col]（列優先）；
//! - 寫入 LAPACK 時轉成欄優先 Fortran 緩衝 a[row + col * n]；
//! - H 厄米（H† = H），因此緩衝下三角必須顯式寫成上三角的複共軛，
//!   不可只搬索引（那會得到 H 的純轉置 H*，不是 H）；
//! - 特徵向量輸出天然對齊契約 vecs[k * n + row]：LAPACK 欄優先輸出的展平順序
//!   a[row + k * n] 與 vecs[k * n + row] 完全同序。
//!
//! 本檔零 unsafe；所有 FFI 呼叫集中在 accelerate_ffi。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use sim_core::traits::{
    BackendKind, ComplexGemmEngine, ComplexSvd, ComplexSvdEngine, GemmDescriptor, GemmTranspose,
    HermitianEigensolver, SolverDescriptor, SvdDescriptor, SymmetricEigensolver,
};

use super::accelerate_ffi::{self, LapackComplex};

/// 複數厄米求解器名稱（供差分審計與報表溯源）。
pub const HERMITIAN_SOLVER_NAME: &str = "apple-accelerate-zheevd-fp64";
/// 實對稱求解器名稱（供差分審計與報表溯源）。
pub const SYMMETRIC_SOLVER_NAME: &str = "apple-accelerate-dsyevd-fp64";
/// 對 Zone A CpuReference 的最大允許特徵值差分誤差上界（FP64 嚴格鎖定 1e-13）。
pub const MAX_AUDIT_ABS_ERROR: f64 = 1.0e-13;
/// MRRR 全譜求解器名稱（zheevr$NEWLAPACK；D6）。
pub const ZHEEVR_SOLVER_NAME: &str = "apple-accelerate-zheevr-newlapack-fp64";
/// 新 LAPACK zheevd$NEWLAPACK 全譜求解器名稱（正交性與 legacy zheevd 同族）。
pub const NEWLAPACK_SOLVER_NAME: &str = "apple-accelerate-zheevd-newlapack-fp64";
/// 複數 GEMM 後端名稱（cblas_zgemm／AMX）。
pub const CBLAS_GEMM_NAME: &str = "apple-accelerate-cblas-zgemm-fp64";
/// 對 Zone A CpuReference 的最大允許 Frobenius 相對誤差（D1 差分審計鎖定 1e-14）。
pub const GEMM_MAX_AUDIT_REL_ERROR: f64 = 1.0e-14;

/// 複數厄米輸入驗證（n > 0、長度 n*n、有限值）。
fn validate_hermitian(n: usize, matrix_re_im: &[[f64; 2]]) -> Result<(), &'static str> {
    if n == 0 {
        return Err("matrix dimension must be non-zero");
    }
    let entries = n.checked_mul(n).ok_or("matrix dimension overflow")?;
    if matrix_re_im.len() != entries {
        return Err("matrix length must equal n * n");
    }
    if matrix_re_im
        .iter()
        .any(|entry| !entry[0].is_finite() || !entry[1].is_finite())
    {
        return Err("matrix contains a non-finite entry");
    }
    Ok(())
}

/// 實對稱輸入驗證（n > 0、長度 n*n、有限值）。
fn validate_symmetric(n: usize, matrix: &[f64]) -> Result<(), &'static str> {
    if n == 0 {
        return Err("matrix dimension must be non-zero");
    }
    let entries = n.checked_mul(n).ok_or("matrix dimension overflow")?;
    if matrix.len() != entries {
        return Err("matrix length must equal n * n");
    }
    if matrix.iter().any(|entry| !entry.is_finite()) {
        return Err("matrix contains a non-finite entry");
    }
    Ok(())
}

/// 列優先厄米矩陣 -> 欄優先 Fortran 緩衝（UPLO='U'）。
///
/// 上三角 buffer[row + col * n] 直接取 matrix[row * n + col]；
/// 下三角為其複共軛（H† = H）。對角線必為實數，虛部直接沿用輸入（應為 0）。
fn hermitian_to_column_major(n: usize, matrix_re_im: &[[f64; 2]], buffer: &mut [LapackComplex]) {
    for row in 0..n {
        for col in row..n {
            let entry = matrix_re_im[row * n + col];
            buffer[row + col * n] = LapackComplex {
                re: entry[0],
                im: entry[1],
            };
            if row != col {
                buffer[col + row * n] = LapackComplex {
                    re: entry[0],
                    im: -entry[1],
                };
            }
        }
    }
}

/// 列優先實對稱矩陣 -> 欄優先 Fortran 緩衝（UPLO='U'）。
fn symmetric_to_column_major(n: usize, matrix: &[f64], buffer: &mut [f64]) {
    for row in 0..n {
        for col in row..n {
            let value = matrix[row * n + col];
            buffer[row + col * n] = value;
            if row != col {
                buffer[col + row * n] = value;
            }
        }
    }
}

/// Apple Accelerate 複數厄米特徵值求解器（zheevd_）。
#[derive(Debug, Clone, Copy, Default)]
pub struct AccelerateHermitianEigensolver;

impl AccelerateHermitianEigensolver {
    /// 建構求解器（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

impl HermitianEigensolver for AccelerateHermitianEigensolver {
    fn descriptor(&self) -> SolverDescriptor {
        SolverDescriptor {
            name: HERMITIAN_SOLVER_NAME,
            backend: BackendKind::CpuBlasLapack,
            max_audit_abs_error: MAX_AUDIT_ABS_ERROR,
        }
    }

    fn solve_complex_hermitian(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<(Vec<f64>, Vec<[f64; 2]>), &'static str> {
        validate_hermitian(n, matrix_re_im)?;
        let mut buffer = vec![LapackComplex::default(); n * n];
        hermitian_to_column_major(n, matrix_re_im, &mut buffer);
        let mut evals = vec![0.0_f64; n];
        accelerate_ffi::zheevd_eigenvectors(n, &mut buffer, &mut evals)?;
        // LAPACK 欄優先輸出 a[row + k*n] 與契約 vecs[k*n + row] 同序，直接展平。
        let evecs = buffer.iter().map(|value| [value.re, value.im]).collect();
        Ok((evals, evecs))
    }
}

impl AccelerateHermitianEigensolver {
    /// 只求特徵值（cheevd_、JOBZ='N'、complex FP32）：Stage 2A 粗篩入口。
    ///
    /// 輸入仍為 FP64 列優先厄米矩陣（呼叫端介面不變），內部降轉 complex*8 後
    /// 以 FP32 LAPACK 求解，特徵值升回 f64。**只允許用於 Stage 2A 粗篩**；
    /// Top-N 複核／G5／光子卡尺必須使用 FP64 zheevd_。
    ///
    /// 契約：n > 0、matrix_re_im.len() == n * n、全項有限；輸入矩陣不會被修改。
    pub fn solve_complex_hermitian_eigenvalues_f32(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<Vec<f64>, &'static str> {
        validate_hermitian(n, matrix_re_im)?;
        let mut buffer = vec![accelerate_ffi::LapackComplexF32::default(); n * n];
        for row in 0..n {
            for col in row..n {
                let entry = matrix_re_im[row * n + col];
                buffer[row + col * n] = accelerate_ffi::LapackComplexF32 {
                    re: entry[0] as f32,
                    im: entry[1] as f32,
                };
                if row != col {
                    buffer[col + row * n] = accelerate_ffi::LapackComplexF32 {
                        re: entry[0] as f32,
                        im: -(entry[1] as f32),
                    };
                }
            }
        }
        let mut evals = vec![0.0_f32; n];
        accelerate_ffi::cheevd_eigenvalues_only(n, &mut buffer, &mut evals)?;
        Ok(evals.into_iter().map(f64::from).collect())
    }

    /// 只求特徵值（zheevd_、JOBZ='N'）：Stage 2A 只需譜時的加速入口。
    ///
    /// 回傳與 HermitianEigensolver::solve_complex_hermitian 相同口徑的
    /// **升序**特徵值（同一輸入矩陣與同一 FP64 路徑；差分審計見
    /// tests/differential_audit.rs 的 eigenvalue-only 測試）。
    ///
    /// 契約：n > 0、matrix_re_im.len() == n * n、全項有限；否則回傳錯誤字串。
    /// 輸入矩陣不會被修改（內部複製到欄優先緩衝）。
    pub fn solve_complex_hermitian_eigenvalues(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<Vec<f64>, &'static str> {
        validate_hermitian(n, matrix_re_im)?;
        let mut buffer = vec![LapackComplex::default(); n * n];
        hermitian_to_column_major(n, matrix_re_im, &mut buffer);
        let mut evals = vec![0.0_f64; n];
        accelerate_ffi::zheevd_eigenvalues_only(n, &mut buffer, &mut evals)?;
        Ok(evals)
    }
}

/// Apple Accelerate 實對稱特徵值求解器（dsyevd_）。
#[derive(Debug, Clone, Copy, Default)]
pub struct AccelerateSymmetricEigensolver;

impl AccelerateSymmetricEigensolver {
    /// 建構求解器（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

impl AccelerateSymmetricEigensolver {
    /// 只求特徵值（dsyevd_、JOBZ='N'）：Stage 2A 只需譜時的加速入口。
    ///
    /// 回傳升序特徵值（與 SymmetricEigensolver::solve_real_symmetric 同口徑；
    /// 差分審計見 tests/differential_audit.rs）。輸入矩陣不會被修改。
    ///
    /// 契約：n > 0、matrix.len() == n * n、全項有限；否則回傳錯誤字串。
    pub fn solve_real_symmetric_eigenvalues(
        &self,
        n: usize,
        matrix: &[f64],
    ) -> Result<Vec<f64>, &'static str> {
        validate_symmetric(n, matrix)?;
        let mut buffer = vec![0.0_f64; n * n];
        symmetric_to_column_major(n, matrix, &mut buffer);
        let mut evals = vec![0.0_f64; n];
        accelerate_ffi::dsyevd_eigenvalues_only(n, &mut buffer, &mut evals)?;
        Ok(evals)
    }
}

impl SymmetricEigensolver for AccelerateSymmetricEigensolver {
    fn descriptor(&self) -> SolverDescriptor {
        SolverDescriptor {
            name: SYMMETRIC_SOLVER_NAME,
            backend: BackendKind::CpuBlasLapack,
            max_audit_abs_error: MAX_AUDIT_ABS_ERROR,
        }
    }

    fn solve_real_symmetric(
        &self,
        n: usize,
        matrix: &[f64],
    ) -> Result<(Vec<f64>, Vec<f64>), &'static str> {
        validate_symmetric(n, matrix)?;
        let mut buffer = vec![0.0_f64; n * n];
        symmetric_to_column_major(n, matrix, &mut buffer);
        let mut evals = vec![0.0_f64; n];
        accelerate_ffi::dsyevd_eigenvectors(n, &mut buffer, &mut evals)?;
        // dsyevd 欄優先輸出與契約 vecs[k*n + row] 同序，直接回傳。
        Ok((evals, buffer))
    }
}
// =============================================================================
// E8SIM-12：cblas_zgemm（AMX）複數 GEMM 與 zheevr$NEWLAPACK（MRRR）全譜
// =============================================================================

/// Apple Accelerate 複數矩陣乘法引擎（cblas_zgemm；AMX）。
///
/// 記憶體契約完全沿用 sim_core::traits::ComplexGemmEngine：欄優先、交錯 [re, im]。
/// 本型別零 unsafe；所有 FFI 集中在 accelerate_ffi。
#[derive(Debug, Clone, Copy, Default)]
pub struct AccelerateComplexGemm;

impl AccelerateComplexGemm {
    /// 建構引擎（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

impl ComplexGemmEngine for AccelerateComplexGemm {
    fn descriptor(&self) -> GemmDescriptor {
        GemmDescriptor {
            name: CBLAS_GEMM_NAME,
            backend: BackendKind::CpuBlasLapack,
            max_audit_rel_error: GEMM_MAX_AUDIT_REL_ERROR,
        }
    }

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
    ) -> Result<(), &'static str> {
        let cblas_trans_a = match trans_a {
            GemmTranspose::None => accelerate_ffi::CBLAS_NO_TRANS,
            GemmTranspose::ConjTranspose => accelerate_ffi::CBLAS_CONJ_TRANS,
        };
        let cblas_trans_b = match trans_b {
            GemmTranspose::None => accelerate_ffi::CBLAS_NO_TRANS,
            GemmTranspose::ConjTranspose => accelerate_ffi::CBLAS_CONJ_TRANS,
        };
        accelerate_ffi::zgemm(
            cblas_trans_a,
            cblas_trans_b,
            m,
            n,
            k,
            alpha,
            a,
            lda,
            b,
            ldb,
            beta,
            c,
            ldc,
        )
    }
}

/// Apple Accelerate MRRR 全譜求解器（zheevr$NEWLAPACK）。
///
/// D6 裁決：zheevr 回報 info != 0 或 m != n 時**自動回退** zheevd_，並把回退次數與
/// 理由記錄下來（fallback_count / last_fallback_reason / summary_line），
/// 不得靜默吞掉。with_forced_fallback() 是差分審計用的測試鉤子，讓回退路徑
/// 在正常矩陣上也被真的執行。
pub struct AccelerateZheevrEigensolver {
    fallbacks: AtomicUsize,
    last_reason: Mutex<Option<&'static str>>,
    force_fallback: bool,
}

impl AccelerateZheevrEigensolver {
    /// 建構求解器（正常路徑：先試 zheevr）。
    pub fn new() -> Self {
        Self {
            fallbacks: AtomicUsize::new(0),
            last_reason: Mutex::new(None),
            force_fallback: false,
        }
    }

    /// 測試鉤子：強制走 zheevd_ 回退路徑（D6 要求差分審計真的觸發回退）。
    pub fn with_forced_fallback() -> Self {
        Self {
            fallbacks: AtomicUsize::new(0),
            last_reason: Mutex::new(None),
            force_fallback: true,
        }
    }

    /// 累計回退次數。
    pub fn fallback_count(&self) -> usize {
        self.fallbacks.load(Ordering::SeqCst)
    }

    /// 最近一次回退理由（供階段摘要記錄）。
    pub fn last_fallback_reason(&self) -> Option<&'static str> {
        *self
            .last_reason
            .lock()
            .expect("zheevr fallback reason mutex poisoned")
    }

    /// 一行式階段摘要（計數＋理由），供 pipeline／報表直接輸出。
    pub fn summary_line(&self) -> String {
        format!(
            "{ZHEEVR_SOLVER_NAME}: fallbacks={} last_reason={:?}",
            self.fallback_count(),
            self.last_fallback_reason()
        )
    }

    fn record_fallback(&self, reason: &'static str) {
        self.fallbacks.fetch_add(1, Ordering::SeqCst);
        let mut slot = self
            .last_reason
            .lock()
            .expect("zheevr fallback reason mutex poisoned");
        *slot = Some(reason);
    }
}

impl Default for AccelerateZheevrEigensolver {
    fn default() -> Self {
        Self::new()
    }
}

impl HermitianEigensolver for AccelerateZheevrEigensolver {
    fn descriptor(&self) -> SolverDescriptor {
        SolverDescriptor {
            name: ZHEEVR_SOLVER_NAME,
            backend: BackendKind::CpuBlasLapack,
            max_audit_abs_error: MAX_AUDIT_ABS_ERROR,
        }
    }

    fn solve_complex_hermitian(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<(Vec<f64>, Vec<[f64; 2]>), &'static str> {
        validate_hermitian(n, matrix_re_im)?;

        if !self.force_fallback {
            let mut buffer = vec![LapackComplex::default(); n * n];
            hermitian_to_column_major(n, matrix_re_im, &mut buffer);
            let mut evals = vec![0.0_f64; n];
            match accelerate_ffi::zheevr_eigenvectors(n, &mut buffer, &mut evals) {
                Ok(()) => {
                    // zheevr 欄優先輸出與契約 vecs[k*n + row] 同序，直接展平。
                    let evecs = buffer.iter().map(|value| [value.re, value.im]).collect();
                    return Ok((evals, evecs));
                }
                Err(error) => self.record_fallback(error.reason()),
            }
        } else {
            self.record_fallback("forced fallback (test hook)");
        }

        // 回退 zheevd_：zheevr 可能已部分覆寫緩衝，重新由輸入建立欄優先矩陣。
        let mut buffer = vec![LapackComplex::default(); n * n];
        hermitian_to_column_major(n, matrix_re_im, &mut buffer);
        let mut evals = vec![0.0_f64; n];
        accelerate_ffi::zheevd_eigenvectors(n, &mut buffer, &mut evals)?;
        let evecs = buffer.iter().map(|value| [value.re, value.im]).collect();
        Ok((evals, evecs))
    }
}

/// Apple Accelerate 新 LAPACK 全譜求解器（zheevd$NEWLAPACK、JOBZ='V'）。
///
/// 與既有 [`AccelerateHermitianEigensolver`]（legacy zheevd_）的差異只有連結符號；
/// 參數列相同、workspace 契約相同。L2 實測 n=1212 比 legacy 快約 1.37x，
/// 且正交性仍屬 zheevd 家族（不涉及 MRRR 的簡併叢集弱點）。
#[derive(Debug, Clone, Copy, Default)]
pub struct AccelerateZheevdNewLapackEigensolver;

impl AccelerateZheevdNewLapackEigensolver {
    /// 建構求解器（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

impl HermitianEigensolver for AccelerateZheevdNewLapackEigensolver {
    fn descriptor(&self) -> SolverDescriptor {
        SolverDescriptor {
            name: NEWLAPACK_SOLVER_NAME,
            backend: BackendKind::CpuBlasLapack,
            max_audit_abs_error: MAX_AUDIT_ABS_ERROR,
        }
    }

    fn solve_complex_hermitian(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<(Vec<f64>, Vec<[f64; 2]>), &'static str> {
        validate_hermitian(n, matrix_re_im)?;
        let mut buffer = vec![LapackComplex::default(); n * n];
        hermitian_to_column_major(n, matrix_re_im, &mut buffer);
        let mut evals = vec![0.0_f64; n];
        accelerate_ffi::zheevd_newlapack_eigenvectors(n, &mut buffer, &mut evals)?;
        // 欄優先輸出 a[row + k*n] 與契約 vecs[k*n + row] 同序，直接展平。
        let evecs = buffer.iter().map(|value| [value.re, value.im]).collect();
        Ok((evals, evecs))
    }
}

/// 複數 SVD 後端名稱（zgesdd$NEWLAPACK）。
pub const ZGESDD_SVD_NAME: &str = "apple-accelerate-zgesdd-fp64";
/// 對 Zone A CpuReference 的最大重建相對誤差（S3 差分審計鎖定 1e-12）。
pub const SVD_MAX_AUDIT_REL_ERROR: f64 = 1.0e-12;

/// Apple Accelerate 複數 SVD（`zgesdd$NEWLAPACK`，JOBZ='A'）。
#[derive(Debug, Default)]
pub struct AccelerateComplexSvd;

impl AccelerateComplexSvd {
    /// 建構後端（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

impl ComplexSvdEngine for AccelerateComplexSvd {
    fn descriptor(&self) -> SvdDescriptor {
        SvdDescriptor {
            name: ZGESDD_SVD_NAME,
            backend: BackendKind::CpuBlasLapack,
            max_audit_rel_error: SVD_MAX_AUDIT_REL_ERROR,
        }
    }

    fn zgesvd(
        &self,
        m: usize,
        n: usize,
        a: &[[f64; 2]],
        lda: usize,
    ) -> Result<ComplexSvd, &'static str> {
        let (s, u, vt) = accelerate_ffi::zgesdd_full_svd(m, n, a, lda)?;
        let to_pairs =
            |v: &[LapackComplex]| v.iter().map(|c| [c.re, c.im]).collect::<Vec<[f64; 2]>>();
        Ok(ComplexSvd {
            singular_values: s,
            u: to_pairs(&u),
            vt: to_pairs(&vt),
        })
    }
}

#[cfg(all(test, feature = "accel-accelerate", target_os = "macos"))]
mod k0_gemm_contract_tests {
    use super::*;
    use sim_fields::gemm::PureRustComplexGemm;

    #[test]
    fn zgemm_k_zero_matches_pure_rust_beta_scaling() {
        let (m, n, k) = (2usize, 3usize, 0usize);
        let (lda, ldb, ldc) = (2usize, 1usize, 2usize);
        let c0 = vec![
            [1.0_f64, 2.0],
            [3.0, 4.0],
            [5.0, 6.0],
            [7.0, 8.0],
            [9.0, 10.0],
            [11.0, 12.0],
        ];
        for beta in [[0.0_f64, 0.0], [1.0, 0.0], [0.25, -0.5]] {
            let mut accel = c0.clone();
            let mut pure = c0.clone();
            AccelerateComplexGemm::new()
                .zgemm(
                    GemmTranspose::None,
                    GemmTranspose::None,
                    m,
                    n,
                    k,
                    [1.0, 0.0],
                    &[],
                    lda,
                    &[],
                    ldb,
                    beta,
                    &mut accel,
                    ldc,
                )
                .expect("accelerate k=0");
            PureRustComplexGemm
                .zgemm(
                    GemmTranspose::None,
                    GemmTranspose::None,
                    m,
                    n,
                    k,
                    [1.0, 0.0],
                    &[],
                    lda,
                    &[],
                    ldb,
                    beta,
                    &mut pure,
                    ldc,
                )
                .expect("pure k=0");
            assert_eq!(accel, pure, "beta = {beta:?}");
        }
    }
}
