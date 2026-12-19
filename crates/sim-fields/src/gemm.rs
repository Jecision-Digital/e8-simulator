//! 純 Rust 複數 GEMM（Zone A CpuReference 黃金核；E8SIM-12）。
//!
//! 位置：依 L2 裁決（PO 質疑 sim-core 膨脹），實作放在 `sim-fields::gemm`；
//! `sim-core` 只保留 `ComplexGemmEngine` 合約。模組路徑與介面簽名、數值、位元
//! 均不因搬移而改變。
//!
//! D4 裁決：既有熱點以 `_with_gemm` 注入本引擎；原公開入口一律委派本引擎，
//! 逐位元結果不變。逐位元契約：
//! - 每個輸出元素 `(i, j)` 以 k **遞增**累加（與 `photon.rs::matmul_cpx` 的 i-k-j、
//!   以及 `dirac.rs`／`photon.rs` 的 `B = V^H Y` 迴圈相同）；
//! - `op(A)(i, k) == [0, 0]` 時跳過該項（與既有迴圈的 `if a[i][k] == 0 { continue }` 相同）；
//! - 複數乘加使用與 `sim_fields::dirac::{cmul, cadd}` 完全相同的運算順序。
//!
//! 注意：為了保留欄優先（column-major）記憶體契約又不犧牲快取效率，實作會把
//! `ConjTranspose` 的運算元**複製**成等價的 `NoTrans` 欄優先視圖（只做佈局搬移與
//! 取共軛，不改變任何元素對的乘加次序）；因此每個輸出元素的加法順序仍嚴格是
//! k 遞增，逐位元等價性由每元素累加次序決定，與外層走訪方向無關。
//!
//! 本模組零外部依賴、零 unsafe、零輸出語句。

use sim_core::traits::{BackendKind, ComplexGemmEngine, GemmDescriptor, GemmTranspose};

/// 後端名稱（差分審計溯源）。
pub const PURE_RUST_GEMM_NAME: &str = "pure-rust-complex-gemm";
/// 對 Zone A CpuReference 的最大允許 Frobenius 相對誤差上界（真值核恆為 0）。
pub const PURE_RUST_GEMM_MAX_AUDIT_REL_ERROR: f64 = 0.0;

/// 純 Rust 複數矩陣乘法引擎（Zone A 黃金參考）。
#[derive(Debug, Clone, Copy, Default)]
pub struct PureRustComplexGemm;

impl PureRustComplexGemm {
    /// 建構引擎（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

/// 複數乘法；運算順序與 `sim_fields::dirac::cmul` 完全相同（不得重排）。
#[inline]
fn cmul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

/// 複數加法；運算順序與 `sim_fields::dirac::cadd` 完全相同。
#[inline]
fn cadd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// 複共軛。
#[inline]
fn cconj(a: [f64; 2]) -> [f64; 2] {
    [a[0], -a[1]]
}

/// 複數是否為精確零（兩個分量都 == 0.0；與既有迴圈的 zero-skip 判準相同）。
#[inline]
fn is_zero(a: [f64; 2]) -> bool {
    a[0] == 0.0 && a[1] == 0.0
}

/// 驗證單一運算元的領先維度與所需長度。
///
/// `rows`／`cols` 為 `op(M)` 的維度；回傳實體緩衝所需的最小長度。
fn operand_len(
    trans: GemmTranspose,
    rows: usize,
    cols: usize,
    ld: usize,
    message: &'static str,
) -> Result<usize, &'static str> {
    let (physical_rows, physical_cols) = match trans {
        GemmTranspose::None => (rows, cols),
        GemmTranspose::ConjTranspose => (cols, rows),
    };
    if ld < physical_rows {
        return Err(message);
    }
    if physical_rows == 0 || physical_cols == 0 {
        return Ok(0);
    }
    Ok((physical_cols - 1) * ld + physical_rows)
}

impl ComplexGemmEngine for PureRustComplexGemm {
    fn descriptor(&self) -> GemmDescriptor {
        GemmDescriptor {
            name: PURE_RUST_GEMM_NAME,
            backend: BackendKind::CpuReference,
            max_audit_rel_error: PURE_RUST_GEMM_MAX_AUDIT_REL_ERROR,
        }
    }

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
        if m == 0 || n == 0 {
            return Ok(());
        }
        let c_len = operand_len(GemmTranspose::None, m, n, ldc, "ldc must be >= m")?;
        if c.len() < c_len {
            return Err("output buffer length must cover m x n with the given ldc");
        }

        // beta 縮放（BLAS 慣例：beta == 0 時不讀舊值）。
        if beta == [0.0, 0.0] {
            for j in 0..n {
                for i in 0..m {
                    c[i + j * ldc] = [0.0, 0.0];
                }
            }
        } else if beta != [1.0, 0.0] {
            for j in 0..n {
                for i in 0..m {
                    let index = i + j * ldc;
                    c[index] = cmul(beta, c[index]);
                }
            }
        }

        if k == 0 {
            return Ok(());
        }

        let a_len = operand_len(trans_a, m, k, lda, "lda must cover op(A) physical rows")?;
        if a.len() < a_len {
            return Err("A buffer length must cover op(A) with the given lda");
        }
        let b_len = operand_len(trans_b, k, n, ldb, "ldb must cover op(B) physical rows")?;
        if b.len() < b_len {
            return Err("B buffer length must cover op(B) with the given ldb");
        }

        // ConjTranspose 的運算元先正規化成 NoTrans 欄優先視圖（只搬佈局與取共軛）。
        let a_conj = match trans_a {
            GemmTranspose::ConjTranspose => {
                let mut buffer = vec![[0.0_f64, 0.0_f64]; m * k];
                for column in 0..k {
                    for row in 0..m {
                        buffer[row + column * m] = cconj(a[column + row * lda]);
                    }
                }
                Some(buffer)
            }
            GemmTranspose::None => None,
        };
        let a_view: &[[f64; 2]] = a_conj.as_deref().unwrap_or(a);
        let a_ld = if a_conj.is_some() { m } else { lda };

        let b_conj = match trans_b {
            GemmTranspose::ConjTranspose => {
                let mut buffer = vec![[0.0_f64, 0.0_f64]; k * n];
                for column in 0..n {
                    for row in 0..k {
                        buffer[row + column * k] = cconj(b[column + row * ldb]);
                    }
                }
                Some(buffer)
            }
            GemmTranspose::None => None,
        };
        let b_view: &[[f64; 2]] = b_conj.as_deref().unwrap_or(b);
        let b_ld = if b_conj.is_some() { k } else { ldb };

        // C(i, j) += alpha · A(i, p) · B(p, j)：每個輸出元素的 p 由 0 遞增。
        let alpha_is_one = alpha == [1.0, 0.0];
        // 若 A 沒有任何精確零元素，zero-skip 保證不會觸發，可走無分支內迴圈
        // （每項運算與累加次序完全相同，逐位元等價；純 Rust 參考路徑的效能修正）。
        let mut a_has_zero = false;
        'scan: for column in 0..k {
            for row in 0..m {
                if is_zero(a_view[row + column * a_ld]) {
                    a_has_zero = true;
                    break 'scan;
                }
            }
        }
        if a_has_zero {
            for column in 0..n {
                for pivot in 0..k {
                    let b_op = b_view[pivot + column * b_ld];
                    for row in 0..m {
                        let a_op = a_view[row + pivot * a_ld];
                        if is_zero(a_op) {
                            continue;
                        }
                        let product = cmul(a_op, b_op);
                        let term = if alpha_is_one {
                            product
                        } else {
                            cmul(alpha, product)
                        };
                        let index = row + column * ldc;
                        c[index] = cadd(c[index], term);
                    }
                }
            }
        } else {
            for column in 0..n {
                for pivot in 0..k {
                    let b_op = b_view[pivot + column * b_ld];
                    for row in 0..m {
                        let a_op = a_view[row + pivot * a_ld];
                        let product = cmul(a_op, b_op);
                        let term = if alpha_is_one {
                            product
                        } else {
                            cmul(alpha, product)
                        };
                        let index = row + column * ldc;
                        c[index] = cadd(c[index], term);
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{PureRustComplexGemm, PURE_RUST_GEMM_MAX_AUDIT_REL_ERROR, PURE_RUST_GEMM_NAME};
    use sim_core::traits::{BackendKind, ComplexGemmEngine, GemmTranspose};

    #[inline]
    fn cmul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
        [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
    }

    #[inline]
    fn cadd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
        [a[0] + b[0], a[1] + b[1]]
    }

    #[inline]
    fn cconj(a: [f64; 2]) -> [f64; 2] {
        [a[0], -a[1]]
    }

    /// 確定性填充（不依賴外部 crate）。
    fn fill(len: usize, seed: u64) -> Vec<[f64; 2]> {
        let mut state = seed | 1;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64 - 1.0
        };
        (0..len).map(|_| [next(), next()]).collect()
    }

    #[test]
    fn descriptor_is_cpu_reference_with_zero_error_bound() {
        let descriptor = PureRustComplexGemm.descriptor();
        assert_eq!(descriptor.name, PURE_RUST_GEMM_NAME);
        assert_eq!(descriptor.backend, BackendKind::CpuReference);
        assert_eq!(
            descriptor.max_audit_rel_error,
            PURE_RUST_GEMM_MAX_AUDIT_REL_ERROR
        );
        assert_eq!(descriptor.max_audit_rel_error, 0.0);
    }

    /// 與 `photon.rs::matmul_cpx` 的 i-k-j 迴圈逐位元相同。
    ///
    /// row-major A/B 先轉成欄優先實體緩衝，等價於 trait 的 `(row, col) = buffer[row + col*ld]`。
    #[test]
    fn no_transpose_is_bitwise_equal_to_matmul_cpx_loop() {
        let n = 7;
        let a_rm = fill(n * n, 0xE851_1200_0000_0001);
        let b_rm = fill(n * n, 0xE851_1200_0000_0002);
        // 將 row-major 矩陣 A(row, col) 轉成欄優先緩衝：a[row + col*n] = A(row, col)。
        let mut a_cm = vec![[0.0_f64, 0.0]; n * n];
        let mut b_cm = vec![[0.0_f64, 0.0]; n * n];
        for row in 0..n {
            for col in 0..n {
                a_cm[row + col * n] = a_rm[row * n + col];
                b_cm[row + col * n] = b_rm[row * n + col];
            }
        }
        // 母倉 matmul_cpx（i-k-j、a[i][k] == 0 跳過）逐位元複刻。
        let mut reference = vec![[0.0_f64, 0.0]; n * n];
        for i in 0..n {
            let ci = i * n;
            for p in 0..n {
                let aip = a_rm[ci + p];
                if aip[0] == 0.0 && aip[1] == 0.0 {
                    continue;
                }
                let bp = p * n;
                for j in 0..n {
                    reference[ci + j] = cadd(reference[ci + j], cmul(aip, b_rm[bp + j]));
                }
            }
        }
        let mut out = vec![[0.0_f64, 0.0]; n * n];
        PureRustComplexGemm
            .zgemm(
                GemmTranspose::None,
                GemmTranspose::None,
                n,
                n,
                n,
                [1.0, 0.0],
                &a_cm,
                n,
                &b_cm,
                n,
                [0.0, 0.0],
                &mut out,
                n,
            )
            .expect("pure Rust gemm must succeed");
        for i in 0..n {
            for j in 0..n {
                let lhs = out[i + j * n];
                let rhs = reference[i * n + j];
                assert_eq!(lhs[0].to_bits(), rhs[0].to_bits(), "C({i},{j}).re");
                assert_eq!(lhs[1].to_bits(), rhs[1].to_bits(), "C({i},{j}).im");
            }
        }
    }

    /// 無精確零的稠密 A：無分支快路徑必須與歷史 i-k-j 迴圈（含 zero-skip）
    /// 逐位元相同（n = 64、256；兼作 PureRust 參考路徑效能修正的位元鎖）。
    #[test]
    fn dense_branch_free_path_is_bitwise_equal_to_historical_loop() {
        for n in [64_usize, 256] {
            let mut a_rm = fill(n * n, 0xE851_1200_0000_0100 ^ n as u64);
            let mut b_rm = fill(n * n, 0xE851_1200_0000_0200 ^ n as u64);
            for entry in a_rm.iter_mut().chain(b_rm.iter_mut()) {
                if entry[0] == 0.0 && entry[1] == 0.0 {
                    entry[0] = 0.5;
                }
            }
            let mut a_cm = vec![[0.0_f64, 0.0]; n * n];
            let mut b_cm = vec![[0.0_f64, 0.0]; n * n];
            for row in 0..n {
                for col in 0..n {
                    a_cm[row + col * n] = a_rm[row * n + col];
                    b_cm[row + col * n] = b_rm[row * n + col];
                }
            }
            let mut reference = vec![[0.0_f64, 0.0]; n * n];
            for i in 0..n {
                let ci = i * n;
                for p in 0..n {
                    let aip = a_rm[ci + p];
                    if aip[0] == 0.0 && aip[1] == 0.0 {
                        continue;
                    }
                    let bp = p * n;
                    for j in 0..n {
                        reference[ci + j] = cadd(reference[ci + j], cmul(aip, b_rm[bp + j]));
                    }
                }
            }
            let mut out = vec![[0.0_f64, 0.0]; n * n];
            PureRustComplexGemm
                .zgemm(
                    GemmTranspose::None,
                    GemmTranspose::None,
                    n,
                    n,
                    n,
                    [1.0, 0.0],
                    &a_cm,
                    n,
                    &b_cm,
                    n,
                    [0.0, 0.0],
                    &mut out,
                    n,
                )
                .expect("pure Rust gemm must succeed");
            for i in 0..n {
                for j in 0..n {
                    let lhs = out[i + j * n];
                    let rhs = reference[i * n + j];
                    assert_eq!(lhs[0].to_bits(), rhs[0].to_bits(), "n={n} C({i},{j}).re");
                    assert_eq!(lhs[1].to_bits(), rhs[1].to_bits(), "n={n} C({i},{j}).im");
                }
            }
        }
    }

    /// 與 `dirac.rs` 的 `B = V^H Y` 迴圈逐位元相同。
    ///
    /// `evecs[k*n + row] = V(row, k)`（HermitianEigensolver 欄連續佈局），
    /// 因此可直接作為 `ConjTranspose` 的 physical A（lda = n）。
    #[test]
    fn conj_transpose_is_bitwise_equal_to_v_dagger_y_loop() {
        let n = 9;
        let evecs = fill(n * n, 0xE851_1200_0000_0003);
        let y_rm = fill(n * n, 0xE851_1200_0000_0004);
        // physical B（k x n 欄優先）= Y 的欄優先視圖：b[p + q*n] = Y(p, q)。
        let mut y_cm = vec![[0.0_f64, 0.0]; n * n];
        for p in 0..n {
            for q in 0..n {
                y_cm[p + q * n] = y_rm[p * n + q];
            }
        }
        // 母倉 B = V^H Y 迴圈（p-row-q）。
        let mut reference = vec![[0.0_f64, 0.0]; n * n];
        for p in 0..n {
            let bp = p * n;
            for row in 0..n {
                let vc = cconj(evecs[p * n + row]);
                if vc[0] == 0.0 && vc[1] == 0.0 {
                    continue;
                }
                let yr = row * n;
                for q in 0..n {
                    reference[bp + q] = cadd(reference[bp + q], cmul(vc, y_rm[yr + q]));
                }
            }
        }
        let mut out = vec![[0.0_f64, 0.0]; n * n];
        PureRustComplexGemm
            .zgemm(
                GemmTranspose::ConjTranspose,
                GemmTranspose::None,
                n,
                n,
                n,
                [1.0, 0.0],
                &evecs,
                n,
                &y_cm,
                n,
                [0.0, 0.0],
                &mut out,
                n,
            )
            .expect("pure Rust gemm must succeed");
        for p in 0..n {
            for q in 0..n {
                let lhs = out[p + q * n];
                let rhs = reference[p * n + q];
                assert_eq!(lhs[0].to_bits(), rhs[0].to_bits(), "B({p},{q}).re");
                assert_eq!(lhs[1].to_bits(), rhs[1].to_bits(), "B({p},{q}).im");
            }
        }
    }

    /// 一般 alpha／beta 的已知 2x2 例子（手算錨點）。
    #[test]
    fn alpha_and_beta_scale_as_documented() {
        // 欄優先展平：a[i + j*2] = A(i, j)。
        let a = [[1.0_f64, 0.0], [3.0, 0.0], [2.0, 0.0], [4.0, 0.0]]; // A = [[1, 2], [3, 4]]
        let b = [[5.0_f64, 0.0], [7.0, 0.0], [6.0, 0.0], [8.0, 0.0]]; // B = [[5, 6], [7, 8]]
        let mut c = [[1.0_f64, 0.0], [0.0, 0.0], [0.0, 0.0], [1.0, 0.0]]; // C = I
                                                                          // alpha = 2、beta = 1：C = 2*A*B + C。
        PureRustComplexGemm
            .zgemm(
                GemmTranspose::None,
                GemmTranspose::None,
                2,
                2,
                2,
                [2.0, 0.0],
                &a,
                2,
                &b,
                2,
                [1.0, 0.0],
                &mut c,
                2,
            )
            .expect("pure Rust gemm must succeed");
        // 欄優先解讀：A = [[1,2],[3,4]]、B = [[5,6],[7,8]]、A*B = [[19,22],[43,50]]；
        // C = 2*A*B + I = [[39,44],[86,101]]。
        assert_eq!(c[0], [39.0, 0.0]);
        assert_eq!(c[1], [86.0, 0.0]);
        assert_eq!(c[2], [44.0, 0.0]);
        assert_eq!(c[3], [101.0, 0.0]);
    }

    #[test]
    fn invalid_leading_dimensions_and_buffers_are_rejected() {
        let a = vec![[1.0_f64, 0.0]; 4];
        let b = vec![[1.0_f64, 0.0]; 4];
        let mut c = vec![[0.0_f64, 0.0]; 4];
        let engine = PureRustComplexGemm;
        assert!(engine
            .zgemm(
                GemmTranspose::None,
                GemmTranspose::None,
                2,
                2,
                2,
                [1.0, 0.0],
                &a,
                1,
                &b,
                2,
                [0.0, 0.0],
                &mut c,
                2
            )
            .is_err());
        assert!(engine
            .zgemm(
                GemmTranspose::None,
                GemmTranspose::None,
                2,
                2,
                2,
                [1.0, 0.0],
                &a,
                2,
                &b,
                2,
                [0.0, 0.0],
                &mut c,
                1
            )
            .is_err());
        let mut too_short = vec![[0.0_f64, 0.0]; 3];
        assert!(engine
            .zgemm(
                GemmTranspose::None,
                GemmTranspose::None,
                2,
                2,
                2,
                [1.0, 0.0],
                &a,
                2,
                &b,
                2,
                [0.0, 0.0],
                &mut too_short,
                2
            )
            .is_err());
        // 空維度是合法的 no-op。
        assert!(engine
            .zgemm(
                GemmTranspose::None,
                GemmTranspose::None,
                0,
                2,
                2,
                [1.0, 0.0],
                &a,
                2,
                &b,
                2,
                [0.0, 0.0],
                &mut c,
                2
            )
            .is_ok());
    }
}
