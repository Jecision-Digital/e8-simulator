#![allow(unsafe_code)]
//! Apple Accelerate LAPACK FFI：zheevd_ / dsyevd_ / cheevd_ 的最小封裝。
//!
//! 本檔是 sim-search 唯一允許 unsafe 的位置；模組層以 #[allow(unsafe_code)]
//! 放行，其餘模組維持 workspace 的 unsafe_code = deny。
//!
//! 契約（sim_core::traits）：
//! - 輸入一律欄優先（Fortran）緩衝；呼叫端負責列優先 <-> 欄優先轉置。
//! - 只使用 UPLO='U'；JOBZ='V'（全譜分解）或 JOBZ='N'（只求特徵值，Stage 2A 加速）。
//! - 兩階段 workspace query（lwork/lrwork/liwork = -1 先查）。
//! - 任何 LAPACK 回報 info != 0 一律轉為錯誤字串。

use std::ffi::{c_char, c_int};

/// C 端 __LAPACK_int（LP64 下為 32-bit int）。
pub(crate) type LapackInt = i32;

/// C 端 __LAPACK_double_complex（C99 double _Complex；ABI 為兩個連續 f64）。
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct LapackComplex {
    pub(crate) re: f64,
    pub(crate) im: f64,
}

/// C 端 __LAPACK_float_complex（C99 float _Complex；ABI 為兩個連續 f32）。
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct LapackComplexF32 {
    pub(crate) re: f32,
    pub(crate) im: f32,
}

extern "C" {
    fn zheevd_(
        jobz: *const c_char,
        uplo: *const c_char,
        n: *const LapackInt,
        a: *mut LapackComplex,
        lda: *const LapackInt,
        w: *mut f64,
        work: *mut LapackComplex,
        lwork: *const LapackInt,
        rwork: *mut f64,
        lrwork: *const LapackInt,
        iwork: *mut LapackInt,
        liwork: *const LapackInt,
        info: *mut LapackInt,
    );

    /// 複數厄米全譜分解（新 LAPACK 介面；與 zheevd_ 參數列完全相同）。
    ///
    /// 符號名本機實測為 zheevd$NEWLAPACK（$ 前沒有下劃線）。L2 實測 n=1212
    /// JOBZ='V' 比 legacy zheevd_ 快約 1.37x，可作為正交性較佳的生產後端候選。
    #[link_name = "zheevd$NEWLAPACK"]
    fn zheevd_newlapack_(
        jobz: *const c_char,
        uplo: *const c_char,
        n: *const LapackInt,
        a: *mut LapackComplex,
        lda: *const LapackInt,
        w: *mut f64,
        work: *mut LapackComplex,
        lwork: *const LapackInt,
        rwork: *mut f64,
        lrwork: *const LapackInt,
        iwork: *mut LapackInt,
        liwork: *const LapackInt,
        info: *mut LapackInt,
    );

    fn dsyevd_(
        jobz: *const c_char,
        uplo: *const c_char,
        n: *const LapackInt,
        a: *mut f64,
        lda: *const LapackInt,
        w: *mut f64,
        work: *mut f64,
        lwork: *const LapackInt,
        iwork: *mut LapackInt,
        liwork: *const LapackInt,
        info: *mut LapackInt,
    );

    /// 複數厄米 FP32（complex*8）只求特徵值；ABI 與 zheevd_ 相同但精度為 f32。
    fn cheevd_(
        jobz: *const c_char,
        uplo: *const c_char,
        n: *const LapackInt,
        a: *mut LapackComplexF32,
        lda: *const LapackInt,
        w: *mut f32,
        work: *mut LapackComplexF32,
        lwork: *const LapackInt,
        rwork: *mut f32,
        lrwork: *const LapackInt,
        iwork: *mut LapackInt,
        liwork: *const LapackInt,
        info: *mut LapackInt,
    );

    /// 複數厄米全譜分解（MRRR；macOS Accelerate 新 LAPACK 介面）。
    ///
    /// 符號名本機實測為 `zheevr$NEWLAPACK`（**`$` 前沒有下劃線**；`zheevr_` 是舊介面）。
    /// 參數列與 zheevd_ 不同（多 range/vl/vu/il/iu/abstol/m/isuppz），不可共用宣告。
    /// 一律 RANGE='A'、JOBZ='V'、UPLO='U'（全譜）。
    #[link_name = "zheevr$NEWLAPACK"]
    fn zheevr_newlapack(
        jobz: *const c_char,
        range: *const c_char,
        uplo: *const c_char,
        n: *const LapackInt,
        a: *mut LapackComplex,
        lda: *const LapackInt,
        vl: *const f64,
        vu: *const f64,
        il: *const LapackInt,
        iu: *const LapackInt,
        abstol: *const f64,
        m: *mut LapackInt,
        w: *mut f64,
        z: *mut LapackComplex,
        ldz: *const LapackInt,
        isuppz: *mut LapackInt,
        work: *mut LapackComplex,
        lwork: *const LapackInt,
        rwork: *mut f64,
        lrwork: *const LapackInt,
        iwork: *mut LapackInt,
        liwork: *const LapackInt,
        info: *mut LapackInt,
    );

    /// CBLAS 複數 GEMM（非 ILP64 介面：維度為 C int；complex*16 交錯 double[2]）。
    fn cblas_zgemm(
        order: c_int,
        trans_a: c_int,
        trans_b: c_int,
        m: c_int,
        n: c_int,
        k: c_int,
        alpha: *const LapackComplex,
        a: *const LapackComplex,
        lda: c_int,
        b: *const LapackComplex,
        ldb: c_int,
        beta: *const LapackComplex,
        c: *mut LapackComplex,
        ldc: c_int,
    );
}

/// 維度轉 LAPACK 整數（超出 i32 時回報錯誤，不靜默截斷）。
fn lapack_int(value: usize, message: &'static str) -> Result<LapackInt, &'static str> {
    LapackInt::try_from(value).map_err(|_| message)
}

/// workspace query 回傳的 f64 長度轉 usize（必須有限、>= 1、且在 i32 範圍內）。
fn workspace_len(value: f64) -> Result<usize, &'static str> {
    if !value.is_finite() || value < 1.0 {
        return Err("LAPACK workspace query returned an invalid buffer length");
    }
    let rounded = value.ceil();
    if rounded > f64::from(LapackInt::MAX) {
        return Err("LAPACK workspace length exceeds the integer range");
    }
    Ok(rounded as usize)
}

/// workspace query 回傳的 f32 長度轉 usize（必須有限、>= 1、且在 i32 範圍內）。
fn workspace_len_f32(value: f32) -> Result<usize, &'static str> {
    if !value.is_finite() || value < 1.0 {
        return Err("LAPACK workspace query returned an invalid buffer length");
    }
    let rounded = value.ceil();
    if rounded > LapackInt::MAX as f32 {
        return Err("LAPACK workspace length exceeds the integer range");
    }
    Ok(rounded as usize)
}

/// zheevd 的 LAPACK 介面選擇（legacy zheevd_ vs 新 zheevd$NEWLAPACK）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZheevdInterface {
    /// 舊 LAPACK 符號 zheevd_。
    Legacy,
    /// 新 LAPACK 符號 zheevd$NEWLAPACK（與 legacy 參數列完全相同）。
    NewLapack,
}

/// 呼叫選定的 zheevd 介面（兩個符號參數列完全相同）。
///
/// # Safety
/// 指標契約與 zheevd_ 完全相同：呼叫端必須保證 a/evals/work/rwork/iwork 的
/// 長度與 lda 符合 LAPACK 要求，且所有指標指向有效的可寫緩衝。
#[allow(clippy::too_many_arguments)]
unsafe fn zheevd_route(
    interface: ZheevdInterface,
    jobz: *const c_char,
    uplo: *const c_char,
    n: *const LapackInt,
    a: *mut LapackComplex,
    lda: *const LapackInt,
    w: *mut f64,
    work: *mut LapackComplex,
    lwork: *const LapackInt,
    rwork: *mut f64,
    lrwork: *const LapackInt,
    iwork: *mut LapackInt,
    liwork: *const LapackInt,
    info: *mut LapackInt,
) {
    // SAFETY: 由呼叫端（zheevd_eigenvectors_with_interface）保證的同一組 LAPACK
    // 指標契約；兩個符號的參數列逐項相同，只有連結符號不同。
    unsafe {
        match interface {
            ZheevdInterface::Legacy => zheevd_(
                jobz, uplo, n, a, lda, w, work, lwork, rwork, lrwork, iwork, liwork, info,
            ),
            ZheevdInterface::NewLapack => zheevd_newlapack_(
                jobz, uplo, n, a, lda, w, work, lwork, rwork, lrwork, iwork, liwork, info,
            ),
        }
    }
}

/// 複數厄米全譜分解（zheevd 系列、JOBZ='V'、UPLO='U'）。
///
/// 輸入 a 為欄優先 n x n（a[row + col * n] = H(row, col)），輸出覆寫為欄優先
/// 特徵向量（第 k 欄即第 k 支向量）；evals 依升序填寫。
fn zheevd_eigenvectors_with_interface(
    n: usize,
    a: &mut [LapackComplex],
    evals: &mut [f64],
    interface: ZheevdInterface,
) -> Result<(), &'static str> {
    if n == 0 {
        return Err("zheevd requires a non-empty matrix (n > 0)");
    }
    let entries = n.checked_mul(n).ok_or("matrix dimension overflow")?;
    if a.is_empty() || a.len() != entries {
        return Err("zheevd matrix buffer length must equal n * n");
    }
    if evals.len() != n {
        return Err("zheevd eigenvalue buffer length must equal n");
    }

    let n_int = lapack_int(n, "matrix dimension exceeds the LAPACK integer range")?;
    let lda = n_int;
    let jobz = b'V' as c_char;
    let uplo = b'U' as c_char;
    let query = -1 as LapackInt;
    let mut info: LapackInt = 0;
    let mut work_query = LapackComplex::default();
    let mut rwork_query = 0.0_f64;
    let mut iwork_query: LapackInt = 0;

    // SAFETY: n_int > 0 且 lda = n；a 與 evals 為已驗證長度的可寫借用；
    // query 指向的 work/rwork/iwork 各為單一有效元素，LAPACK 在 lwork = -1 時
    // 只寫入這三個查詢純量與 info，不會觸碰 a 或 evals 的內容。
    unsafe {
        zheevd_route(
            interface,
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            &mut work_query,
            &query,
            &mut rwork_query,
            &query,
            &mut iwork_query,
            &query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("zheevd workspace query failed");
    }

    let lwork = workspace_len(work_query.re)?;
    let lrwork = workspace_len(rwork_query)?;
    if iwork_query < 1 {
        return Err("zheevd workspace query returned an invalid iwork length");
    }
    let liwork = iwork_query as usize;
    let lwork_int = lapack_int(lwork, "lwork exceeds the LAPACK integer range")?;
    let lrwork_int = lapack_int(lrwork, "lrwork exceeds the LAPACK integer range")?;

    let mut work = vec![LapackComplex::default(); lwork];
    let mut rwork = vec![0.0_f64; lrwork];
    let mut iwork = vec![0 as LapackInt; liwork];

    // SAFETY: 第二階段傳入的 work/rwork/iwork 長度逐項等於上一階段查詢結果
    // （lwork/lrwork/liwork），a 長度為 n*n、evals 長度為 n、lda = n、n_int > 0；
    // 所有指標皆來自互不重疊的可寫 Vec 借用，info 為有效的可寫純量。
    unsafe {
        zheevd_route(
            interface,
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            work.as_mut_ptr(),
            &lwork_int,
            rwork.as_mut_ptr(),
            &lrwork_int,
            iwork.as_mut_ptr(),
            &iwork_query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("zheevd failed to converge");
    }
    Ok(())
}

/// 複數厄米全譜分解（legacy zheevd_；既有 E8SIM-7B 生產路徑）。
pub(crate) fn zheevd_eigenvectors(
    n: usize,
    a: &mut [LapackComplex],
    evals: &mut [f64],
) -> Result<(), &'static str> {
    zheevd_eigenvectors_with_interface(n, a, evals, ZheevdInterface::Legacy)
}

/// 複數厄米全譜分解（新 LAPACK zheevd$NEWLAPACK）。
///
/// 與 legacy zheevd_ 共用同一 workspace 查詢契約；本機實測符號可直接連結。
pub(crate) fn zheevd_newlapack_eigenvectors(
    n: usize,
    a: &mut [LapackComplex],
    evals: &mut [f64],
) -> Result<(), &'static str> {
    zheevd_eigenvectors_with_interface(n, a, evals, ZheevdInterface::NewLapack)
}

/// 複數厄米**只求特徵值**（zheevd_、JOBZ='N'、UPLO='U'）。
///
/// 與 zheevd_eigenvectors 共用同一 buffer 佈局與兩階段 workspace query，
/// 但不求特徵向量；evals 依升序填寫（LAPACK 保證）。輸入 a 的內容不保證保留，
/// 呼叫端不得在呼叫後重用 a（本模組只做一次性分解）。
///
/// 這是 Stage 2A「只需要譜」路徑的加速入口：JOBZ='N' 讓 LAPACK 跳過
/// 三對角反變換與向量累積，顯著降低 O(n^3) 常數（典型 1.5–3× 加速）。
pub(crate) fn zheevd_eigenvalues_only(
    n: usize,
    a: &mut [LapackComplex],
    evals: &mut [f64],
) -> Result<(), &'static str> {
    if n == 0 {
        return Err("zheevd requires a non-empty matrix (n > 0)");
    }
    let entries = n.checked_mul(n).ok_or("matrix dimension overflow")?;
    if a.is_empty() || a.len() != entries {
        return Err("zheevd matrix buffer length must equal n * n");
    }
    if evals.len() != n {
        return Err("zheevd eigenvalue buffer length must equal n");
    }

    let n_int = lapack_int(n, "matrix dimension exceeds the LAPACK integer range")?;
    let lda = n_int;
    let jobz = b'N' as c_char;
    let uplo = b'U' as c_char;
    let query = -1 as LapackInt;
    let mut info: LapackInt = 0;
    let mut work_query = LapackComplex::default();
    let mut rwork_query = 0.0_f64;
    let mut iwork_query: LapackInt = 0;

    // SAFETY: n_int > 0 且 lda = n；a 與 evals 為已驗證長度的可寫借用；
    // query 指向的 work/rwork/iwork 各為單一有效元素，LAPACK 在 lwork = -1 時
    // 只寫入這三個查詢純量與 info，不會觸碰 a 或 evals 的內容。
    unsafe {
        zheevd_(
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            &mut work_query,
            &query,
            &mut rwork_query,
            &query,
            &mut iwork_query,
            &query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("zheevd workspace query failed");
    }

    // JOBZ='N' 的 workspace query 常只回最小 lwork（遠小於 n*NB），ZHETRD 因此
    // 退化為 Level-2 ZHETD2（記憶體頻寬受限；TA perf P0）。取查詢值與 n*64 的
    // 較大者，強制走分塊 Level-3 BLAS（ZHER2K/AMX）路徑。
    let queried_lwork = workspace_len(work_query.re)?;
    let lwork = queried_lwork.max(n.saturating_mul(64)).max(2 * n + 1);
    let lrwork = workspace_len(rwork_query)?;
    if iwork_query < 1 {
        return Err("zheevd workspace query returned an invalid iwork length");
    }
    let liwork = iwork_query as usize;
    let lwork_int = lapack_int(lwork, "lwork exceeds the LAPACK integer range")?;
    let lrwork_int = lapack_int(lrwork, "lrwork exceeds the LAPACK integer range")?;

    let mut work = vec![LapackComplex::default(); lwork];
    let mut rwork = vec![0.0_f64; lrwork];
    let mut iwork = vec![0 as LapackInt; liwork];

    // SAFETY: 第二階段傳入的 work/rwork/iwork 長度為 lwork（取查詢值與 n*64 的
    // 較大者）／lrwork／liwork，a 長度為 n*n、evals 長度為 n、lda = n、n_int > 0；
    // 所有指標皆來自互不重疊的可寫 Vec 借用，info 為有效的可寫純量。
    unsafe {
        zheevd_(
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            work.as_mut_ptr(),
            &lwork_int,
            rwork.as_mut_ptr(),
            &lrwork_int,
            iwork.as_mut_ptr(),
            &iwork_query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("zheevd failed to converge");
    }
    Ok(())
}

/// 實對稱全譜分解（dsyevd_、JOBZ='V'、UPLO='U'）。
///
/// 輸入 a 為欄優先 n x n，輸出覆寫為欄優先特徵向量；evals 依升序填寫。
pub(crate) fn dsyevd_eigenvectors(
    n: usize,
    a: &mut [f64],
    evals: &mut [f64],
) -> Result<(), &'static str> {
    if n == 0 {
        return Err("dsyevd requires a non-empty matrix (n > 0)");
    }
    let entries = n.checked_mul(n).ok_or("matrix dimension overflow")?;
    if a.is_empty() || a.len() != entries {
        return Err("dsyevd matrix buffer length must equal n * n");
    }
    if evals.len() != n {
        return Err("dsyevd eigenvalue buffer length must equal n");
    }

    let n_int = lapack_int(n, "matrix dimension exceeds the LAPACK integer range")?;
    let lda = n_int;
    let jobz = b'V' as c_char;
    let uplo = b'U' as c_char;
    let query = -1 as LapackInt;
    let mut info: LapackInt = 0;
    let mut work_query = 0.0_f64;
    let mut iwork_query: LapackInt = 0;

    // SAFETY: n_int > 0 且 lda = n；a 與 evals 為已驗證長度的可寫借用；
    // 查詢階段只寫入 work_query / iwork_query / info 三個純量。
    unsafe {
        dsyevd_(
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            &mut work_query,
            &query,
            &mut iwork_query,
            &query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("dsyevd workspace query failed");
    }

    let lwork = workspace_len(work_query)?;
    if iwork_query < 1 {
        return Err("dsyevd workspace query returned an invalid iwork length");
    }
    let lwork_int = lapack_int(lwork, "lwork exceeds the LAPACK integer range")?;
    let liwork = iwork_query as usize;

    let mut work = vec![0.0_f64; lwork];
    let mut iwork = vec![0 as LapackInt; liwork];

    // SAFETY: 第二階段 work/iwork 長度等於查詢結果，a 長度 n*n、evals 長度 n、
    // lda = n、n_int > 0；所有指標來自互不重疊的可寫 Vec 借用。
    unsafe {
        dsyevd_(
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            work.as_mut_ptr(),
            &lwork_int,
            iwork.as_mut_ptr(),
            &iwork_query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("dsyevd failed to converge");
    }
    Ok(())
}

/// 實對稱**只求特徵值**（dsyevd_、JOBZ='N'、UPLO='U'）。
///
/// 與 dsyevd_eigenvectors 共用同一佈局與兩階段 workspace query，但不求特徵向量；
/// evals 依升序填寫。輸入 a 的內容不保證保留，呼叫端不得在呼叫後重用 a。
///
/// Stage 2A 加速入口：只需要譜時避免三對角反變換與向量累積。
pub(crate) fn dsyevd_eigenvalues_only(
    n: usize,
    a: &mut [f64],
    evals: &mut [f64],
) -> Result<(), &'static str> {
    if n == 0 {
        return Err("dsyevd requires a non-empty matrix (n > 0)");
    }
    let entries = n.checked_mul(n).ok_or("matrix dimension overflow")?;
    if a.is_empty() || a.len() != entries {
        return Err("dsyevd matrix buffer length must equal n * n");
    }
    if evals.len() != n {
        return Err("dsyevd eigenvalue buffer length must equal n");
    }

    let n_int = lapack_int(n, "matrix dimension exceeds the LAPACK integer range")?;
    let lda = n_int;
    let jobz = b'N' as c_char;
    let uplo = b'U' as c_char;
    let query = -1 as LapackInt;
    let mut info: LapackInt = 0;
    let mut work_query = 0.0_f64;
    let mut iwork_query: LapackInt = 0;

    // SAFETY: n_int > 0 且 lda = n；a 與 evals 為已驗證長度的可寫借用；
    // 查詢階段只寫入 work_query / iwork_query / info 三個純量。
    unsafe {
        dsyevd_(
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            &mut work_query,
            &query,
            &mut iwork_query,
            &query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("dsyevd workspace query failed");
    }

    // JOBZ='N' 的 lwork 同樣補到 n*64（實對稱 NB 約 32-64），避免 ZHETRD 退化為
    // Level-2 ZHETD2（TA perf P0）。
    let queried_lwork = workspace_len(work_query)?;
    let lwork = queried_lwork.max(n.saturating_mul(64));
    if iwork_query < 1 {
        return Err("dsyevd workspace query returned an invalid iwork length");
    }
    let lwork_int = lapack_int(lwork, "lwork exceeds the LAPACK integer range")?;
    let liwork = iwork_query as usize;

    let mut work = vec![0.0_f64; lwork];
    let mut iwork = vec![0 as LapackInt; liwork];

    // SAFETY: 第二階段 work 長度為 lwork（取查詢值與 n*64 的較大者）／iwork 為
    // 查詢值，a 長度 n*n、evals 長度 n、lda = n、n_int > 0；所有指標來自互不重疊的
    // 可寫 Vec 借用。
    unsafe {
        dsyevd_(
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            work.as_mut_ptr(),
            &lwork_int,
            iwork.as_mut_ptr(),
            &iwork_query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("dsyevd failed to converge");
    }
    Ok(())
}

/// 複數厄米**只求特徵值**（cheevd_、JOBZ='N'、UPLO='U'、complex FP32）。
///
/// 供 C-1 Stage 2A 粗篩使用：精度 f32 但把 O(N^3) 全譜分解成本減半，
/// Top-N 複核／G5／卡尺仍一律使用 FP64 zheevd_ 確認。
pub(crate) fn cheevd_eigenvalues_only(
    n: usize,
    a: &mut [LapackComplexF32],
    evals: &mut [f32],
) -> Result<(), &'static str> {
    if n == 0 {
        return Err("cheevd requires a non-empty matrix (n > 0)");
    }
    let entries = n.checked_mul(n).ok_or("matrix dimension overflow")?;
    if a.is_empty() || a.len() != entries {
        return Err("cheevd matrix buffer length must equal n * n");
    }
    if evals.len() != n {
        return Err("cheevd eigenvalue buffer length must equal n");
    }

    let n_int = lapack_int(n, "matrix dimension exceeds the LAPACK integer range")?;
    let lda = n_int;
    let jobz = b'N' as c_char;
    let uplo = b'U' as c_char;
    let query = -1 as LapackInt;
    let mut info: LapackInt = 0;
    let mut work_query = LapackComplexF32::default();
    let mut rwork_query = 0.0_f32;
    let mut iwork_query: LapackInt = 0;

    // SAFETY: n_int > 0 且 lda = n；a 與 evals 為已驗證長度的可寫借用；
    // query 指向的 work/rwork/iwork 各為單一有效元素，LAPACK 在 lwork = -1 時
    // 只寫入三個查詢純量與 info，不會觸碰 a 或 evals 的內容。
    unsafe {
        cheevd_(
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            &mut work_query,
            &query,
            &mut rwork_query,
            &query,
            &mut iwork_query,
            &query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("cheevd workspace query failed");
    }

    // FP32 的 workspace query 同樣常只回最小 lwork；取查詢值與 n*64 的較大者，
    // 讓 ZHETRD/CHETRD 走分塊 Level-3 路徑（與 JOBZ=N FP64 同策略）。
    let queried_lwork = workspace_len_f32(work_query.re)?;
    let lwork = queried_lwork.max(n.saturating_mul(64)).max(2 * n + 1);
    let lrwork = workspace_len_f32(rwork_query)?;
    if iwork_query < 1 {
        return Err("cheevd workspace query returned an invalid iwork length");
    }
    let liwork = iwork_query as usize;
    let lwork_int = lapack_int(lwork, "lwork exceeds the LAPACK integer range")?;
    let lrwork_int = lapack_int(lrwork, "lrwork exceeds the LAPACK integer range")?;

    let mut work = vec![LapackComplexF32::default(); lwork];
    let mut rwork = vec![0.0_f32; lrwork];
    let mut iwork = vec![0 as LapackInt; liwork];

    // SAFETY: 第二階段傳入的 work/rwork/iwork 長度為 lwork（取查詢值與 n*64 的
    // 較大者）／lrwork／liwork，a 長度為 n*n、evals 長度為 n、lda = n、n_int > 0；
    // 所有指標皆來自互不重疊的可寫 Vec 借用，info 為有效的可寫純量。
    unsafe {
        cheevd_(
            &jobz,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            evals.as_mut_ptr(),
            work.as_mut_ptr(),
            &lwork_int,
            rwork.as_mut_ptr(),
            &lrwork_int,
            iwork.as_mut_ptr(),
            &iwork_query,
            &mut info,
        );
    }
    if info != 0 {
        return Err("cheevd failed to converge");
    }
    Ok(())
}
// =============================================================================
// E8SIM-12：cblas_zgemm（AMX）與 zheevr$NEWLAPACK（MRRR）
// =============================================================================

/// CBLAS 欄優先（Fortran）佈局。
pub(crate) const CBLAS_COL_MAJOR: c_int = 102;
/// CBLAS 不轉置。
pub(crate) const CBLAS_NO_TRANS: c_int = 111;
/// CBLAS 複共軛轉置。
pub(crate) const CBLAS_CONJ_TRANS: c_int = 113;

/// 維度轉 CBLAS 整數（超出 i32 時回報錯誤，不靜默截斷）。
fn cblas_int(value: usize, message: &'static str) -> Result<c_int, &'static str> {
    c_int::try_from(value).map_err(|_| message)
}

/// 驗證單一運算元（op(M) 為 rows x cols）的領先維度與實體緩衝長度。
fn cblas_operand_len(
    trans: c_int,
    rows: usize,
    cols: usize,
    ld: usize,
) -> Result<usize, &'static str> {
    let (physical_rows, physical_cols) = if trans == CBLAS_NO_TRANS {
        (rows, cols)
    } else {
        (cols, rows)
    };
    if ld < physical_rows.max(1) {
        return Err("leading dimension must cover the physical operand rows");
    }
    if physical_rows == 0 || physical_cols == 0 {
        return Ok(0);
    }
    Ok((physical_cols - 1) * ld + physical_rows)
}

/// C(m x n) = alpha * op(A) * op(B) + beta * C（欄優先、交錯 [re, im]）。
///
/// 契約與 sim_core::traits::ComplexGemmEngine 相同；只接受
/// CBLAS_NO_TRANS／CBLAS_CONJ_TRANS。beta == 0 時 CBLAS 不讀舊 C。
#[allow(clippy::too_many_arguments)]
pub(crate) fn zgemm(
    trans_a: c_int,
    trans_b: c_int,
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
    for trans in [trans_a, trans_b] {
        if trans != CBLAS_NO_TRANS && trans != CBLAS_CONJ_TRANS {
            return Err("unsupported CBLAS transpose mode");
        }
    }
    if m == 0 || n == 0 {
        return Ok(());
    }
    // BLAS 慣例（與 PureRustComplexGemm 一致）：k == 0 時只做 C = beta * C。
    let c_len = cblas_operand_len(CBLAS_NO_TRANS, m, n, ldc)?;
    if c.len() < c_len {
        return Err("C buffer length must cover m x n with the given ldc");
    }
    if k == 0 {
        if beta == [0.0, 0.0] {
            for value in c[..c_len].iter_mut() {
                *value = [0.0, 0.0];
            }
        } else if beta != [1.0, 0.0] {
            for value in c[..c_len].iter_mut() {
                let [cr, ci] = *value;
                *value = [beta[0] * cr - beta[1] * ci, beta[0] * ci + beta[1] * cr];
            }
        }
        return Ok(());
    }
    let a_len = cblas_operand_len(trans_a, m, k, lda)?;
    if a.len() < a_len {
        return Err("A buffer length must cover op(A) with the given lda");
    }
    let b_len = cblas_operand_len(trans_b, k, n, ldb)?;
    if b.len() < b_len {
        return Err("B buffer length must cover op(B) with the given ldb");
    }
    let m_int = cblas_int(m, "matrix dimension exceeds the CBLAS integer range")?;
    let n_int = cblas_int(n, "matrix dimension exceeds the CBLAS integer range")?;
    let k_int = cblas_int(k, "matrix dimension exceeds the CBLAS integer range")?;
    let lda_int = cblas_int(lda, "lda exceeds the CBLAS integer range")?;
    let ldb_int = cblas_int(ldb, "ldb exceeds the CBLAS integer range")?;
    let ldc_int = cblas_int(ldc, "ldc exceeds the CBLAS integer range")?;
    let alpha_scalar = LapackComplex {
        re: alpha[0],
        im: alpha[1],
    };
    let beta_scalar = LapackComplex {
        re: beta[0],
        im: beta[1],
    };

    // SAFETY: [f64; 2] 與 repr(C) 的 LapackComplex 皆為兩個連續 f64、對齊相同，
    // 因此可把切片指標重新詮釋為 C99 double _Complex 指標；前面已依 trans 佈局
    // 驗證 a/b/c 的實體長度足以覆蓋 CBLAS 依 (lda/ldb/ldc, m/n/k) 會觸碰的所有
    // 元素，且 a/b 為唯讀借用、c 為互斥可寫借用（Rust 保證不與 a/b 別名）；
    // alpha/beta 為指向有效堆疊純量的指標，CBLAS 只讀取它們。
    unsafe {
        cblas_zgemm(
            CBLAS_COL_MAJOR,
            trans_a,
            trans_b,
            m_int,
            n_int,
            k_int,
            &alpha_scalar,
            a.as_ptr() as *const LapackComplex,
            lda_int,
            b.as_ptr() as *const LapackComplex,
            ldb_int,
            &beta_scalar,
            c.as_mut_ptr() as *mut LapackComplex,
            ldc_int,
        );
    }
    Ok(())
}

/// zheevr$NEWLAPACK 的失敗原因。
///
/// 呼叫端（AccelerateZheevrEigensolver）必須把任一變體視為「回退 zheevd_」的訊號，
/// 計數並記錄，不得靜默吞掉（D6 裁決）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ZheevrError {
    /// workspace query 回報 info != 0。
    WorkspaceQuery(LapackInt),
    /// 正式求解回報 info != 0。
    Info(LapackInt),
    /// RANGE='A' 卻回報 m != n（只拿到部分譜）。
    EigenvectorCount { expected: usize, actual: LapackInt },
    /// 輸入驗證或 workspace 長度不合法。
    Invalid(&'static str),
}

impl ZheevrError {
    /// 供階段摘要記錄的穩定理由字串。
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Self::WorkspaceQuery(_) => "zheevr workspace query returned info != 0",
            Self::Info(_) => "zheevr returned info != 0",
            Self::EigenvectorCount { .. } => "zheevr returned m != n (partial spectrum)",
            Self::Invalid(message) => message,
        }
    }
}

/// 複數厄米全譜分解（MRRR、zheevr$NEWLAPACK、RANGE='A'、JOBZ='V'、UPLO='U'）。
///
/// 輸入 a 為欄優先 n x n；成功時 a 覆寫為欄優先特徵向量（第 k 欄即第 k 支向量），
/// evals 依升序填寫。任何 LAPACK 失敗（info != 0 或 m != n）都以 ZheevrError
/// 回報，由呼叫端決定回退。
pub(crate) fn zheevr_eigenvectors(
    n: usize,
    a: &mut [LapackComplex],
    evals: &mut [f64],
) -> Result<(), ZheevrError> {
    if n == 0 {
        return Err(ZheevrError::Invalid(
            "zheevr requires a non-empty matrix (n > 0)",
        ));
    }
    let entries = n
        .checked_mul(n)
        .ok_or(ZheevrError::Invalid("zheevr matrix dimension overflow"))?;
    if a.len() != entries {
        return Err(ZheevrError::Invalid(
            "zheevr matrix buffer length must equal n * n",
        ));
    }
    if evals.len() != n {
        return Err(ZheevrError::Invalid(
            "zheevr eigenvalue buffer length must equal n",
        ));
    }

    let n_int = LapackInt::try_from(n)
        .map_err(|_| ZheevrError::Invalid("zheevr matrix dimension exceeds the LAPACK range"))?;
    let lda = n_int;
    let ldz = n_int;
    let jobz = b'V' as c_char;
    let range = b'A' as c_char;
    let uplo = b'U' as c_char;
    let vl = 0.0_f64;
    let vu = 0.0_f64;
    let il = 1 as LapackInt;
    let iu = n_int;
    let abstol = 0.0_f64;
    let mut m: LapackInt = 0;
    let mut isuppz = vec![0 as LapackInt; 2 * n];
    let query = -1 as LapackInt;
    let mut info: LapackInt = 0;
    let mut work_query = LapackComplex::default();
    let mut rwork_query = 0.0_f64;
    let mut iwork_query: LapackInt = 0;
    // 特徵向量輸出用獨立緩衝（避免 A/Z 別名；Z 不與 A 共用記憶體）。
    let mut z = vec![LapackComplex::default(); entries];

    // SAFETY: n_int > 0 且 lda = ldz = n；a 長度為 n*n、evals 長度為 n、
    // z/isuppz 長度分別為 n*n 與 2n；query 指向的 work/rwork/iwork 各為單一有效
    // 元素，lwork = lrwork = liwork = -1 時 LAPACK 只寫入三個查詢純量與 m/info，
    // 不觸碰 a/evals/z 的內容；所有指標皆來自互不重疊的有效借用。
    unsafe {
        zheevr_newlapack(
            &jobz,
            &range,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            &vl,
            &vu,
            &il,
            &iu,
            &abstol,
            &mut m,
            evals.as_mut_ptr(),
            z.as_mut_ptr(),
            &ldz,
            isuppz.as_mut_ptr(),
            &mut work_query,
            &query,
            &mut rwork_query,
            &query,
            &mut iwork_query,
            &query,
            &mut info,
        );
    }
    if info != 0 {
        return Err(ZheevrError::WorkspaceQuery(info));
    }

    let lwork = workspace_len(work_query.re).map_err(ZheevrError::Invalid)?;
    let lrwork = workspace_len(rwork_query).map_err(ZheevrError::Invalid)?;
    if iwork_query < 1 {
        return Err(ZheevrError::Invalid(
            "zheevr workspace query returned an invalid iwork length",
        ));
    }
    let liwork = iwork_query as usize;
    let lwork_int = lapack_int(lwork, "lwork exceeds the LAPACK integer range")
        .map_err(ZheevrError::Invalid)?;
    let lrwork_int = lapack_int(lrwork, "lrwork exceeds the LAPACK integer range")
        .map_err(ZheevrError::Invalid)?;

    let mut work = vec![LapackComplex::default(); lwork];
    let mut rwork = vec![0.0_f64; lrwork];
    let mut iwork = vec![0 as LapackInt; liwork];

    // SAFETY: 第二階段傳入的 work/rwork/iwork 長度逐項等於上一階段查詢結果，
    // a 長度為 n*n、evals 長度為 n、z 長度為 n*n、lda = ldz = n、n_int > 0；
    // 所有指標皆來自互不重疊的可寫 Vec 借用，info/m 為有效的可寫純量。
    unsafe {
        zheevr_newlapack(
            &jobz,
            &range,
            &uplo,
            &n_int,
            a.as_mut_ptr(),
            &lda,
            &vl,
            &vu,
            &il,
            &iu,
            &abstol,
            &mut m,
            evals.as_mut_ptr(),
            z.as_mut_ptr(),
            &ldz,
            isuppz.as_mut_ptr(),
            work.as_mut_ptr(),
            &lwork_int,
            rwork.as_mut_ptr(),
            &lrwork_int,
            iwork.as_mut_ptr(),
            &iwork_query,
            &mut info,
        );
    }
    if info != 0 {
        return Err(ZheevrError::Info(info));
    }
    if m != n_int {
        return Err(ZheevrError::EigenvectorCount {
            expected: n,
            actual: m,
        });
    }
    a.copy_from_slice(&z);
    Ok(())
}

// -----------------------------------------------------------------------------
// zgesdd$NEWLAPACK：複數奇異值分解（E8SIM-12B S3）
// -----------------------------------------------------------------------------

extern "C" {
    /// 新 LAPACK 複數 SVD（JOBZ='A' 完整分解）。
    ///
    /// 符號名本機 dlsym 實測為 `zgesdd$NEWLAPACK`（$ 前無下劃線）。
    /// 參數列與 LAPACK 3.9 `ZGESDD` 相同；欄優先、A/U/VT 皆交錯 double complex。
    #[link_name = "zgesdd$NEWLAPACK"]
    fn zgesdd_newlapack(
        jobz: *const c_char,
        m: *const LapackInt,
        n: *const LapackInt,
        a: *mut LapackComplex,
        lda: *const LapackInt,
        s: *mut f64,
        u: *mut LapackComplex,
        ldu: *const LapackInt,
        vt: *mut LapackComplex,
        ldvt: *const LapackInt,
        work: *mut LapackComplex,
        lwork: *const LapackInt,
        rwork: *mut f64,
        iwork: *mut LapackInt,
        info: *mut LapackInt,
    );
}

/// 完整複數 SVD（欄優先）：回傳 `(s, U, V^H)`，三者在 LAPACK 之後的記憶體契約
/// 與 `sim_core::traits::ComplexSvd` 相同（s 降序、U/VT 欄優先）。
///
/// 一律先做 workspace query（`lwork = -1`）再配置，`info != 0` 直接轉錯誤。
#[allow(clippy::type_complexity)]
pub(crate) fn zgesdd_full_svd(
    m: usize,
    n: usize,
    a: &[[f64; 2]],
    lda: usize,
) -> Result<(Vec<f64>, Vec<LapackComplex>, Vec<LapackComplex>), &'static str> {
    if m == 0 || n == 0 {
        return Err("zgesdd: empty matrix");
    }
    if lda < m {
        return Err("zgesdd: lda must be >= m");
    }
    let a_len = lda
        .checked_mul(n)
        .ok_or("zgesdd: lda * n overflows usize")?;
    if a.len() < a_len {
        return Err("zgesdd: invalid lda or buffer length");
    }
    if a[..a_len]
        .iter()
        .any(|p| !p[0].is_finite() || !p[1].is_finite())
    {
        return Err("zgesdd: input contains non-finite values");
    }

    let minmn = m.min(n);
    let mm = lapack_int(m, "zgesdd: m exceeds LAPACK integer range")?;
    let nn = lapack_int(n, "zgesdd: n exceeds LAPACK integer range")?;
    let lda_i = lapack_int(lda, "zgesdd: lda exceeds LAPACK integer range")?;
    let ldu = lapack_int(m, "zgesdd: ldu exceeds LAPACK integer range")?;
    let ldvt = lapack_int(n, "zgesdd: ldvt exceeds LAPACK integer range")?;
    let u_len = m.checked_mul(m).ok_or("zgesdd: m * m overflows usize")?;
    let vt_len = n.checked_mul(n).ok_or("zgesdd: n * n overflows usize")?;
    let mn2 = minmn
        .checked_mul(minmn)
        .ok_or("zgesdd: minmn * minmn overflows usize")?;
    let lrwork = mn2
        .checked_mul(5)
        .and_then(|v| v.checked_add(minmn.checked_mul(7)?))
        .ok_or("zgesdd: rwork size overflows usize")?
        .max(1);
    let liwork = minmn
        .checked_mul(8)
        .ok_or("zgesdd: iwork size overflows usize")?
        .max(1);
    if lrwork > LapackInt::MAX as usize || liwork > LapackInt::MAX as usize {
        return Err("zgesdd: workspace size exceeds LAPACK integer range");
    }

    let mut mat: Vec<LapackComplex> = a[..a_len]
        .iter()
        .map(|p| LapackComplex { re: p[0], im: p[1] })
        .collect();
    let jobz = b'A' as c_char;
    let mut s = vec![0.0_f64; minmn];
    let mut u = vec![LapackComplex::default(); u_len];
    let mut vt = vec![LapackComplex::default(); vt_len];
    let mut rwork = vec![0.0_f64; lrwork];
    let mut iwork = vec![0 as LapackInt; liwork];
    let mut info: LapackInt = 0;
    let lwork_query: LapackInt = -1;
    let mut workq = LapackComplex::default();
    // SAFETY: workspace query 只寫 workq（1 個元素）與 info；其餘緩衝長度已按
    // LAPACK 契約配置（rwork/liwork 用 checked 上界；u/vt 為 m×m、n×n）。
    unsafe {
        zgesdd_newlapack(
            &jobz,
            &mm,
            &nn,
            mat.as_mut_ptr(),
            &lda_i,
            s.as_mut_ptr(),
            u.as_mut_ptr(),
            &ldu,
            vt.as_mut_ptr(),
            &ldvt,
            &mut workq,
            &lwork_query,
            rwork.as_mut_ptr(),
            iwork.as_mut_ptr(),
            &mut info,
        );
    }
    if info != 0 {
        return Err("zgesdd: workspace query failed");
    }
    let lwork = workspace_len(workq.re)?;
    let lwork_i = lapack_int(
        lwork,
        "zgesdd: workspace length exceeds LAPACK integer range",
    )?;
    let mut work = vec![LapackComplex::default(); lwork];
    info = 0;
    // SAFETY: work 長度 = query 回報的 optimal；輸入 mat 已驗證覆蓋 lda * n 且全有限；
    // 其餘緩衝與 query 相同。info 由 LAPACK 寫入。
    unsafe {
        zgesdd_newlapack(
            &jobz,
            &mm,
            &nn,
            mat.as_mut_ptr(),
            &lda_i,
            s.as_mut_ptr(),
            u.as_mut_ptr(),
            &ldu,
            vt.as_mut_ptr(),
            &ldvt,
            work.as_mut_ptr(),
            &lwork_i,
            rwork.as_mut_ptr(),
            iwork.as_mut_ptr(),
            &mut info,
        );
    }
    if info != 0 {
        return Err("zgesdd: decomposition failed");
    }
    Ok((s, u, vt))
}
