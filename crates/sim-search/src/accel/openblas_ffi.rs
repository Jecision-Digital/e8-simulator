#![allow(unsafe_code)]
//! OpenBLAS LP64 backend（Linux 一等公民路徑）。
//!
//! 本檔所有 unsafe 都集中在 LP64 gfortran FFI 介面；字元參數的隱藏長度參數
//! 位於每個 extern 宣告尾端。OpenBLAS 預設多執行緒會與 Rayon 搶核，首次呼叫
//! 前以 Once 檢查 OPENBLAS_NUM_THREADS，未顯式設定則設為 1。

use std::ffi::{c_char, c_int};
use std::sync::Once;

use sim_core::traits::{
    BackendKind, ComplexGemmEngine, ComplexSvd, ComplexSvdEngine, GemmDescriptor, GemmTranspose,
    HermitianEigensolver, SolverDescriptor, SvdDescriptor, SymmetricEigensolver,
};

type LapackInt = i32;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct OpenBlasComplex {
    pub(crate) re: f64,
    pub(crate) im: f64,
}

extern "C" {
    fn zheevd_(
        jobz: *const c_char,
        uplo: *const c_char,
        n: *const LapackInt,
        a: *mut OpenBlasComplex,
        lda: *const LapackInt,
        w: *mut f64,
        work: *mut OpenBlasComplex,
        lwork: *const LapackInt,
        rwork: *mut f64,
        lrwork: *const LapackInt,
        iwork: *mut LapackInt,
        liwork: *const LapackInt,
        info: *mut LapackInt,
        jobz_len: usize,
        uplo_len: usize,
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
        jobz_len: usize,
        uplo_len: usize,
    );

    fn zgesdd_(
        jobz: *const c_char,
        m: *const LapackInt,
        n: *const LapackInt,
        a: *mut OpenBlasComplex,
        lda: *const LapackInt,
        s: *mut f64,
        u: *mut OpenBlasComplex,
        ldu: *const LapackInt,
        vt: *mut OpenBlasComplex,
        ldvt: *const LapackInt,
        work: *mut OpenBlasComplex,
        lwork: *const LapackInt,
        rwork: *mut f64,
        iwork: *mut LapackInt,
        info: *mut LapackInt,
        jobz_len: usize,
    );

    fn zgemm_(
        transa: *const c_char,
        transb: *const c_char,
        m: *const LapackInt,
        n: *const LapackInt,
        k: *const LapackInt,
        alpha: *const OpenBlasComplex,
        a: *const OpenBlasComplex,
        lda: *const LapackInt,
        b: *const OpenBlasComplex,
        ldb: *const LapackInt,
        beta: *const OpenBlasComplex,
        c: *mut OpenBlasComplex,
        ldc: *const LapackInt,
        transa_len: usize,
        transb_len: usize,
    );

    fn openblas_set_num_threads(num_threads: c_int);
}

static OPENBLAS_INIT: Once = Once::new();

fn init_threads() {
    OPENBLAS_INIT.call_once(|| {
        if std::env::var_os("OPENBLAS_NUM_THREADS").is_none() {
            // SAFETY: 呼叫 OpenBLAS C API 設定全域執行緒數；無指標或緩衝前置條件。
            unsafe {
                openblas_set_num_threads(1);
            }
        }
    });
}

pub(crate) const HERMITIAN_SOLVER_NAME: &str = "openblas-zheevd-fp64";
pub(crate) const SYMMETRIC_SOLVER_NAME: &str = "openblas-dsyevd-fp64";
pub(crate) const GEMM_NAME: &str = "openblas-zgemm-fp64";
pub(crate) const SVD_NAME: &str = "openblas-zgesdd-fp64";
const MAX_AUDIT_ABS_ERROR: f64 = 1.0e-13;
const GEMM_MAX_AUDIT_REL_ERROR: f64 = 1.0e-14;
const SVD_MAX_AUDIT_REL_ERROR: f64 = 1.0e-12;
const CHAR_LEN: usize = 1;

fn lapack_int(value: usize, message: &'static str) -> Result<LapackInt, &'static str> {
    LapackInt::try_from(value).map_err(|_| message)
}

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

fn validate_hermitian(n: usize, matrix: &[[f64; 2]]) -> Result<(), &'static str> {
    if n == 0 {
        return Err("matrix dimension must be non-zero");
    }
    let entries = n.checked_mul(n).ok_or("matrix dimension overflow")?;
    if matrix.len() != entries {
        return Err("matrix length must equal n * n");
    }
    if matrix
        .iter()
        .any(|entry| !entry[0].is_finite() || !entry[1].is_finite())
    {
        return Err("matrix contains a non-finite entry");
    }
    Ok(())
}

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

fn hermitian_buffer(n: usize, matrix: &[[f64; 2]]) -> Vec<OpenBlasComplex> {
    let mut buffer = vec![OpenBlasComplex::default(); n * n];
    for row in 0..n {
        for col in row..n {
            let entry = matrix[row * n + col];
            buffer[row + col * n] = OpenBlasComplex {
                re: entry[0],
                im: entry[1],
            };
            if row != col {
                buffer[col + row * n] = OpenBlasComplex {
                    re: entry[0],
                    im: -entry[1],
                };
            }
        }
    }
    buffer
}

fn symmetric_buffer(n: usize, matrix: &[f64]) -> Vec<f64> {
    let mut buffer = vec![0.0; n * n];
    for row in 0..n {
        for col in row..n {
            let value = matrix[row * n + col];
            buffer[row + col * n] = value;
            if row != col {
                buffer[col + row * n] = value;
            }
        }
    }
    buffer
}

fn zheevd(
    n: usize,
    a: &mut [OpenBlasComplex],
    evals: &mut [f64],
    jobz: u8,
) -> Result<(), &'static str> {
    init_threads();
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
    let jobz = jobz as c_char;
    let uplo = b'U' as c_char;
    let query: LapackInt = -1;
    let mut info: LapackInt = 0;
    let mut work_query = OpenBlasComplex::default();
    let mut rwork_query = 0.0_f64;
    let mut iwork_query: LapackInt = 0;
    // SAFETY: n_int > 0；a/evals 為已檢查長度的可寫借用；lwork=-1 的查詢只寫入
    // work/rwork/iwork 三個純量與 info，不觸碰矩陣內容。兩個字元隱藏長度皆為 1。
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
            CHAR_LEN,
            CHAR_LEN,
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
    let mut work = vec![OpenBlasComplex::default(); lwork];
    let mut rwork = vec![0.0_f64; lrwork];
    let mut iwork = vec![0 as LapackInt; liwork];
    // SAFETY: work/rwork/iwork 長度等於前一步 workspace query 回報值；a 長度
    // n*n、evals 長度 n、lda=n、n_int>0；所有指標來自互不重疊的可寫 Vec。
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
            CHAR_LEN,
            CHAR_LEN,
        );
    }
    if info != 0 {
        return Err("zheevd failed to converge");
    }
    Ok(())
}

fn dsyevd(n: usize, a: &mut [f64], evals: &mut [f64]) -> Result<(), &'static str> {
    init_threads();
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
    let query: LapackInt = -1;
    let mut info: LapackInt = 0;
    let mut work_query = 0.0_f64;
    let mut iwork_query: LapackInt = 0;
    // SAFETY: lwork=-1、liwork=-1 的查詢只寫入兩個純量與 info；其餘為已驗證
    // 的可寫緩衝；兩個字元隱藏長度皆為 1。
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
            CHAR_LEN,
            CHAR_LEN,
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
    let mut work = vec![0.0_f64; lwork];
    let mut iwork = vec![0 as LapackInt; iwork_query as usize];
    // SAFETY: work/iwork 長度等於 workspace query 結果；a/evals 已驗證，
    // n_int>0、lda=n_int，所有指標皆有效。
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
            CHAR_LEN,
            CHAR_LEN,
        );
    }
    if info != 0 {
        return Err("dsyevd failed to converge");
    }
    Ok(())
}

fn operand_len(
    trans: GemmTranspose,
    rows: usize,
    cols: usize,
    ld: usize,
) -> Result<usize, &'static str> {
    let (physical_rows, physical_cols) = match trans {
        GemmTranspose::None => (rows, cols),
        GemmTranspose::ConjTranspose => (cols, rows),
    };
    if ld < physical_rows.max(1) {
        return Err("leading dimension must cover the physical operand rows");
    }
    if physical_rows == 0 || physical_cols == 0 {
        return Ok(0);
    }
    Ok((physical_cols - 1) * ld + physical_rows)
}

#[allow(clippy::too_many_arguments)]
fn openblas_zgemm(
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
    init_threads();
    if m == 0 || n == 0 {
        return Ok(());
    }
    let c_len = operand_len(GemmTranspose::None, m, n, ldc)?;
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
    let a_len = operand_len(trans_a, m, k, lda)?;
    if a.len() < a_len {
        return Err("A buffer length must cover op(A) with the given lda");
    }
    let b_len = operand_len(trans_b, k, n, ldb)?;
    if b.len() < b_len {
        return Err("B buffer length must cover op(B) with the given ldb");
    }
    let (trans_a, trans_b) = match (trans_a, trans_b) {
        (GemmTranspose::None, GemmTranspose::None) => (b'N' as c_char, b'N' as c_char),
        (GemmTranspose::None, GemmTranspose::ConjTranspose) => (b'N' as c_char, b'C' as c_char),
        (GemmTranspose::ConjTranspose, GemmTranspose::None) => (b'C' as c_char, b'N' as c_char),
        (GemmTranspose::ConjTranspose, GemmTranspose::ConjTranspose) => {
            (b'C' as c_char, b'C' as c_char)
        }
    };
    let m_int = lapack_int(m, "matrix dimension exceeds the LAPACK integer range")?;
    let n_int = lapack_int(n, "matrix dimension exceeds the LAPACK integer range")?;
    let k_int = lapack_int(k, "matrix dimension exceeds the LAPACK integer range")?;
    let lda_int = lapack_int(lda, "lda exceeds the LAPACK integer range")?;
    let ldb_int = lapack_int(ldb, "ldb exceeds the LAPACK integer range")?;
    let ldc_int = lapack_int(ldc, "ldc exceeds the LAPACK integer range")?;
    let alpha = OpenBlasComplex {
        re: alpha[0],
        im: alpha[1],
    };
    let beta = OpenBlasComplex {
        re: beta[0],
        im: beta[1],
    };
    // SAFETY: a/b 的實體長度已依 op 佈局驗證；c 已驗證可覆蓋 m x n；指標指向
    // 有效的共享或互斥借用；alpha/beta 是有效純量；兩個字元隱藏長度皆為 1。
    unsafe {
        zgemm_(
            &trans_a,
            &trans_b,
            &m_int,
            &n_int,
            &k_int,
            &alpha,
            a.as_ptr() as *const OpenBlasComplex,
            &lda_int,
            b.as_ptr() as *const OpenBlasComplex,
            &ldb_int,
            &beta,
            c.as_mut_ptr() as *mut OpenBlasComplex,
            &ldc_int,
            CHAR_LEN,
            CHAR_LEN,
        );
    }
    Ok(())
}

#[allow(clippy::type_complexity)]
fn zgesdd(
    m: usize,
    n: usize,
    a: &[[f64; 2]],
    lda: usize,
) -> Result<(Vec<f64>, Vec<OpenBlasComplex>, Vec<OpenBlasComplex>), &'static str> {
    init_threads();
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
    let minmn2 = minmn
        .checked_mul(minmn)
        .ok_or("zgesdd: minmn * minmn overflows usize")?;
    let lrwork = minmn2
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
    let mut mat: Vec<OpenBlasComplex> = a[..a_len]
        .iter()
        .map(|p| OpenBlasComplex { re: p[0], im: p[1] })
        .collect();
    let jobz = b'A' as c_char;
    let mut s = vec![0.0_f64; minmn];
    let mut u = vec![OpenBlasComplex::default(); u_len];
    let mut vt = vec![OpenBlasComplex::default(); vt_len];
    let mut rwork = vec![0.0_f64; lrwork];
    let mut iwork = vec![0 as LapackInt; liwork];
    let mut info: LapackInt = 0;
    let mut workq = OpenBlasComplex::default();
    let lwork_query: LapackInt = -1;
    // SAFETY: lwork=-1 查詢只寫 workq 與 info；輸入 mat 已驗證覆蓋 lda*n；
    // u/vt/rwork/iwork 長度已配置；jobz 隱藏長度為 1。
    unsafe {
        zgesdd_(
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
            CHAR_LEN,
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
    let mut work = vec![OpenBlasComplex::default(); lwork];
    info = 0;
    // SAFETY: work 長度 = query 回報值；其餘緩衝與前次查詢相同且有效；
    // jobz 隱藏長度為 1。
    unsafe {
        zgesdd_(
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
            CHAR_LEN,
        );
    }
    if info != 0 {
        return Err("zgesdd: decomposition failed");
    }
    Ok((s, u, vt))
}

/// OpenBLAS 複數厄米求解器（zheevd_）。
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenBlasHermitianEigensolver;

impl OpenBlasHermitianEigensolver {
    pub const fn new() -> Self {
        Self
    }

    pub fn solve_complex_hermitian_eigenvalues(
        &self,
        n: usize,
        matrix_re_im: &[[f64; 2]],
    ) -> Result<Vec<f64>, &'static str> {
        validate_hermitian(n, matrix_re_im)?;
        let mut buffer = hermitian_buffer(n, matrix_re_im);
        let mut evals = vec![0.0_f64; n];
        zheevd(n, &mut buffer, &mut evals, b'N')?;
        Ok(evals)
    }
}

impl HermitianEigensolver for OpenBlasHermitianEigensolver {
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
        let mut buffer = hermitian_buffer(n, matrix_re_im);
        let mut evals = vec![0.0_f64; n];
        zheevd(n, &mut buffer, &mut evals, b'V')?;
        let evecs = buffer.iter().map(|value| [value.re, value.im]).collect();
        Ok((evals, evecs))
    }
}

/// OpenBLAS 實對稱求解器（dsyevd_）。
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenBlasSymmetricEigensolver;

impl OpenBlasSymmetricEigensolver {
    pub const fn new() -> Self {
        Self
    }
}

impl SymmetricEigensolver for OpenBlasSymmetricEigensolver {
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
        let mut buffer = symmetric_buffer(n, matrix);
        let mut evals = vec![0.0_f64; n];
        dsyevd(n, &mut buffer, &mut evals)?;
        Ok((evals, buffer))
    }
}

/// OpenBLAS 複數 GEMM 引擎（zgemm_）。
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenBlasComplexGemm;

impl OpenBlasComplexGemm {
    pub const fn new() -> Self {
        Self
    }
}

impl ComplexGemmEngine for OpenBlasComplexGemm {
    fn descriptor(&self) -> GemmDescriptor {
        GemmDescriptor {
            name: GEMM_NAME,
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
        openblas_zgemm(
            trans_a, trans_b, m, n, k, alpha, a, lda, b, ldb, beta, c, ldc,
        )
    }
}

/// OpenBLAS 複數 SVD 引擎（zgesdd_）。
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenBlasComplexSvd;

impl OpenBlasComplexSvd {
    pub const fn new() -> Self {
        Self
    }
}

impl ComplexSvdEngine for OpenBlasComplexSvd {
    fn descriptor(&self) -> SvdDescriptor {
        SvdDescriptor {
            name: SVD_NAME,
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
        let (s, u, vt) = zgesdd(m, n, a, lda)?;
        let to_pairs =
            |v: &[OpenBlasComplex]| v.iter().map(|c| [c.re, c.im]).collect::<Vec<[f64; 2]>>();
        Ok(ComplexSvd {
            singular_values: s,
            u: to_pairs(&u),
            vt: to_pairs(&vt),
        })
    }
}
