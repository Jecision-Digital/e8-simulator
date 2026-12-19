//! 複數厄米 Wilson–Dirac 算符 `H_W[U]`（4V x 4V）與 Paper 5 譜作用二階變分。
//!
//! 逐行搬遷自母倉 Paper 5 唯一權威引擎（PO 裁決；行號引用見
//! `docs/sim/evidence/E8SIM-4/source_inventory.md`）：
//! `phase11/e8_stage0a_spectral_action_smoke.rs`
//! - `beta_entry/alpha_entry/hopping_block`：s0a:544-585
//! - `assemble_h`：s0a:587-625、`hermiticity_error`：s0a:627-640
//! - 譜函數與 `duhamel_s2`：s0a:2350-2488
//!
//! 本票不得以 `wave2`／`wave3` 作為實作來源。
//!
//! 幾何只消費 `DecMeshSnapshot::as_view()` 的 SoA 切片；面邊 packed u32 一律經
//! `DecMeshSnapshot::decode_face_edge` 驗證，不以 raw u32 直插 `edge_u`。
//!
//! **Wilson 對角項（E8SIM-3A 合流後）**：直接讀 `DecMeshSnapshot.diag_sum`
//! （該欄位含邊界 Voronoi 鄰居貢獻、與 `coords_par` 同序、不進 `as_view()`），
//! 與 s0a:472-482/s0a:596 的 `diag_sum` 對角完全對齊。
//! - Flat（canonical, s=1）：`diag_sum` 為 proper 幾何量，直接使用。
//! - 非 Flat 背景（Conformal）：`sim_geom::engine` 已於 `diag_sum` 與
//!   `diag_sum_weighted` 出口同步乘上共形縮放 `par_scale = s^{+1}`
//!   （E8SIM-8A 補齊；見 `sim_geom::engine` 的 `diag_sum` 註解），故本模組
//!   直接使用即與主動縮放後的 `coords_par`/`star1` 同表，**不需再乘 `s`**。
//!   （舊註解「非 Flat 未乘 s／本票僅驗證 Flat」已過時，E8SIM-8B 同步更正。）

use crate::gemm::PureRustComplexGemm;
use sim_core::io::MeshView;
use sim_core::traits::{ComplexGemmEngine, GemmTranspose, HermitianEigensolver, SolverDescriptor};
use sim_geom::DecMeshSnapshot;

use crate::eigensolver::PureRustHermitianEigensolver;
use crate::gates::{m_gamma_from_duhamel, G5Measurement};
use crate::links::{generate_gauge_angles, pure_gauge_phases, site_gauge_conjugate};
use crate::window_wall::{V_MAX, W_MIN};
use crate::FieldsError;

/// 複數以 SoA 表示：`[re, im]`（對齊 `sim_core::traits::HermitianEigensolver` 契約）。
pub type Complex = [f64; 2];

/// 4x4 自旋 hopping block。
pub type DiracBlock = [[Complex; 4]; 4];

/// Dirac 質量 `m_0 = 0.05`（母倉 s0a:63 / s0a:63）。
pub const DIRAC_MASS_M0: f64 = 0.05;

/// Wilson 參數 `r_W = 1.0`（母倉 s0a:79 / s0a:79）。
pub const WILSON_RW: f64 = 1.0;

/// 自旋分量數（4 個旋轉分量 x V 個頂點）。
pub const SPINOR_COMPONENTS: usize = 4;

/// 譜作用主尺度 `Λ = 1.20`（母倉 s0a:81 / s0a:81 的 `LAM_MAIN`）。
pub const SPECTRAL_LAMBDA_MAIN: f64 = 1.20;

#[inline]
pub const fn cpx(re: f64, im: f64) -> Complex {
    [re, im]
}

#[inline]
pub fn cadd(a: Complex, b: Complex) -> Complex {
    [a[0] + b[0], a[1] + b[1]]
}

#[inline]
pub fn csub(a: Complex, b: Complex) -> Complex {
    [a[0] - b[0], a[1] - b[1]]
}

/// 複數乘法；運算順序與母倉 `Cpx::mul` 相同（不得重排）。
#[inline]
pub fn cmul(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

#[inline]
pub fn cscale(a: Complex, s: f64) -> Complex {
    [a[0] * s, a[1] * s]
}

#[inline]
pub fn cconj(a: Complex) -> Complex {
    [a[0], -a[1]]
}

#[inline]
pub fn cnorm2(a: Complex) -> f64 {
    a[0] * a[0] + a[1] * a[1]
}

/// `|z| = sqrt(z.re^2 + z.im^2)`（母倉 `Cpx::abs` 用同一乘加順序）。
#[inline]
pub fn cabs(a: Complex) -> f64 {
    cnorm2(a).sqrt()
}

/// beta = diag(1, 1, -1, -1)（母倉 s0a:544-548）。
#[inline]
pub fn beta_entry(i: usize, j: usize) -> Complex {
    if i == j {
        cpx(if i < 2 { 1.0 } else { -1.0 }, 0.0)
    } else {
        cpx(0.0, 0.0)
    }
}

/// 標準 Dirac 表示下的 alpha_x / alpha_y / alpha_z（母倉 s0a:550-563）。
#[inline]
pub fn alpha_entry(axis: usize, i: usize, j: usize) -> Complex {
    debug_assert!(axis < 3, "Dirac alpha axis must be 0..=2");
    let (si, sj) = (i % 2, j % 2);
    let block = (i / 2) != (j / 2);
    if !block {
        return cpx(0.0, 0.0);
    }
    match axis {
        0 => cpx(if si == sj { 0.0 } else { 1.0 }, 0.0),
        1 => cpx(
            0.0,
            if si == 0 && sj == 1 {
                -1.0
            } else if si == 1 && sj == 0 {
                1.0
            } else {
                0.0
            },
        ),
        2 => cpx(
            if (si == 0 && sj == 0) || (si == 1 && sj == 1) {
                if si == 0 {
                    1.0
                } else {
                    -1.0
                }
            } else {
                0.0
            },
            0.0,
        ),
        _ => cpx(0.0, 0.0),
    }
}

/// 4x4 自旋 hopping block：`-i c (e . alpha) - d beta`（母倉 s0a:565-585）。
///
/// - `e`：DEC 對偶 1-form `star1_uv (x_v - x_u)`（母倉 `e_uv`）
/// - `c = 1/(2 sqrt(V_u V_v))`
/// - `d = r_W star1_uv/(2 sqrt(V_u V_v))`
pub fn hopping_block(e: [f64; 3], c: f64, d: f64) -> DiracBlock {
    let mut out = [[cpx(0.0, 0.0); 4]; 4];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            let mut s = cpx(0.0, 0.0);
            for (axis, comp) in e.iter().enumerate() {
                if *comp != 0.0 {
                    s = cadd(s, cscale(alpha_entry(axis, i, j), *comp));
                }
            }
            // 乘上 -i c
            let kin = cpx(s[1] * c, -s[0] * c);
            let wil = cscale(beta_entry(i, j), -d);
            *cell = cadd(kin, wil);
        }
    }
    out
}

/// 內域 incident 邊的 star1 加總：`DecMeshSnapshot.diag_sum` 的**內域下界**。
///
/// `diag_sum`（含邊界 Voronoi 貢獻）才是 Wilson–Dirac 的權威對角；本函式保留
/// 供測試驗證「邊界增量」：對多數邊界鄰居 `diag_sum[v] > Σ_{e∋v} star1[e]`。
pub fn interior_diag_sum(view: &MeshView<'_>) -> Vec<f64> {
    let n_v = view.star0.len();
    let mut diag_sum = vec![0.0_f64; n_v];
    for eid in 0..view.star1.len() {
        let u = view.edge_u[eid] as usize;
        let v = view.edge_v[eid] as usize;
        diag_sum[u] += view.star1[eid];
        diag_sum[v] += view.star1[eid];
    }
    diag_sum
}

/// 驗證所有面邊 packed 參考都能經 `decode_face_edge` 還原成合法 edge id。
///
/// 此函式存在的目的：任何消費 `face_edges` 的路徑都必須經過
/// `DecMeshSnapshot::decode_face_edge`，嚴禁把 raw u32 當 `edge_u` 索引。
pub fn validate_face_edge_references(snapshot: &DecMeshSnapshot) -> Result<(), FieldsError> {
    let n_e = snapshot.edge_count();
    for face in 0..snapshot.face_count() {
        let Some(refs) = snapshot.face_edges_slice(face) else {
            return Err(FieldsError::FaceSliceOutOfRange { face });
        };
        for &raw in refs {
            let (edge_id, _reversed) = DecMeshSnapshot::decode_face_edge(raw);
            if edge_id >= n_e {
                return Err(FieldsError::InvalidFaceEdgeReference { face, raw });
            }
        }
    }
    Ok(())
}

/// 稠密 4V x 4V 威爾遜–狄拉克哈密頓量 `H_W[U]`（row-major：`h[row*n+col]`）。
///
/// `phases[e]` 為邊 `e=(u,v)` 的實數 U(1) 連桿角 `A_uv`；`None` 表示 `U=1`。
/// 對角乘子不含相位（局部 U(1) 協變精確）；非對角 block 乘 `exp(i A_uv)`。
pub fn assemble_wilson_dirac(
    snapshot: &DecMeshSnapshot,
    phases: Option<&[f64]>,
) -> Result<Vec<Complex>, FieldsError> {
    assemble_wilson_dirac_with_wall(snapshot, phases, None)
}

/// 方案 B（E8SIM-8B）內空間束縛勢牆版本：`H_W[U] + diag(V_perp(u) · β)`。
///
/// `wall[u]` 為逐頂點勢牆 `V_perp(u)`（見 `crate::window_wall`）；`None` 等價於
/// 全零勢牆，且與 `assemble_wilson_dirac` **逐位元相同**。勢牆只加在 β 對角：
/// `H[4u+i, 4u+i] = β_ii (mass_diag(u) + V_perp(u))`，
/// **非對角 hopping block 完全不動**（嚴禁方案 X：只壓非對角邊權重而保持對角不變）。
pub fn assemble_wilson_dirac_with_wall(
    snapshot: &DecMeshSnapshot,
    phases: Option<&[f64]>,
    wall: Option<&[f64]>,
) -> Result<Vec<Complex>, FieldsError> {
    validate_face_edge_references(snapshot)?;
    let view = snapshot.as_view();
    assemble_wilson_dirac_view_with_wall(&view, &snapshot.diag_sum, phases, wall)
}

/// `assemble_wilson_dirac` 的 MeshView 版本（供只持有 SoA 視圖的呼叫端）。
///
/// `diag_sum` 必須與 `view.star0` 等長（`DecMeshSnapshot.diag_sum` 不進
/// `MeshView`，由呼叫端直接傳入）。
pub fn assemble_wilson_dirac_view(
    view: &MeshView<'_>,
    diag_sum: &[f64],
    phases: Option<&[f64]>,
) -> Result<Vec<Complex>, FieldsError> {
    assemble_wilson_dirac_view_with_wall(view, diag_sum, phases, None)
}

/// `assemble_wilson_dirac_with_wall` 的 MeshView 版本（供只持有 SoA 視圖的呼叫端）。
pub fn assemble_wilson_dirac_view_with_wall(
    view: &MeshView<'_>,
    diag_sum: &[f64],
    phases: Option<&[f64]>,
    wall: Option<&[f64]>,
) -> Result<Vec<Complex>, FieldsError> {
    let n_v = view.star0.len();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    if diag_sum.len() != n_v {
        return Err(FieldsError::DiagSumLengthMismatch {
            expected: n_v,
            actual: diag_sum.len(),
        });
    }
    for (vertex, &value) in diag_sum.iter().enumerate() {
        if !value.is_finite() {
            return Err(FieldsError::NonFiniteDiagSum { vertex });
        }
    }
    let n_e = view.star1.len();
    if let Some(p) = phases {
        if p.len() != n_e {
            return Err(FieldsError::PhaseCountMismatch {
                expected: n_e,
                actual: p.len(),
            });
        }
        for (edge, &angle) in p.iter().enumerate() {
            if !angle.is_finite() {
                return Err(FieldsError::NonFinitePhase { edge });
            }
        }
    }
    if let Some(values) = wall {
        if values.len() != n_v {
            return Err(FieldsError::WallLengthMismatch {
                expected: n_v,
                actual: values.len(),
            });
        }
        for (vertex, &value) in values.iter().enumerate() {
            if !value.is_finite() {
                return Err(FieldsError::NonFiniteWallPotential { vertex });
            }
        }
    }

    let n = SPINOR_COMPONENTS * n_v;
    let mut h = vec![cpx(0.0, 0.0); n * n];

    // (1) 對角：beta (m_0 + r_W/2 diag_sum/vol + V_perp)，diag_sum 含邊界 Voronoi
    //     貢獻；V_perp 為方案 B 內空間束縛勢牆（`None`／全零時與舊組裝逐位元相同）。
    for u in 0..n_v {
        if !(view.star0[u] > 0.0 && view.star0[u].is_finite()) {
            return Err(FieldsError::NonPositiveStar { index: u });
        }
        let diag = DIRAC_MASS_M0 + 0.5 * WILSON_RW * diag_sum[u] / view.star0[u];
        let diag = match wall {
            Some(values) => diag + values[u],
            None => diag,
        };
        for i in 0..SPINOR_COMPONENTS {
            h[(4 * u + i) * n + (4 * u + i)] = cpx(if i < 2 { diag } else { -diag }, 0.0);
        }
    }

    // (2) hop：每條內域邊雙向 block（與方案 A 共用同一實作；權重相消故不乘 W）
    accumulate_hopping_blocks(view, phases, n, &mut h)?;
    Ok(h)
}

/// 稠密矩陣的非對角 hopping block 累加（h[row * n + col]，n = 4V）。
///
/// **權重相消鎖（E8SIM-8C）**：方案 A 在正交歸一自旋子基底下
/// star1~(uv) / sqrt(star0~(u) * star0~(v)) = star1(uv) / sqrt(V_u * V_v)，
/// 視窗權重因子精確相消，故本函式**不得**接受任何視窗權重乘子。
/// 方案 A 與既有未加權組裝共用本實作；WindowKind::HardStep（W 恆為 1）
/// 逐位元一致即由此保證。
fn accumulate_hopping_blocks(
    view: &MeshView<'_>,
    phases: Option<&[f64]>,
    n: usize,
    h: &mut [Complex],
) -> Result<(), FieldsError> {
    let n_e = view.star1.len();
    for eid in 0..n_e {
        let u = view.edge_u[eid] as usize;
        let v = view.edge_v[eid] as usize;
        if !(view.star1[eid] > 0.0 && view.star1[eid].is_finite()) {
            return Err(FieldsError::NonPositiveStar { index: eid });
        }
        let d3 = [
            view.coords_par[v][0] - view.coords_par[u][0],
            view.coords_par[v][1] - view.coords_par[u][1],
            view.coords_par[v][2] - view.coords_par[u][2],
        ];
        let sq = (view.star0[u] * view.star0[v]).sqrt();
        let c = 0.5 / sq;
        let d = 0.5 * WILSON_RW * view.star1[eid] / sq;
        // DEC 對偶 1-form：star1_uv (x_v - x_u)
        let e_uv = [
            d3[0] * view.star1[eid],
            d3[1] * view.star1[eid],
            d3[2] * view.star1[eid],
        ];
        let blk_fwd = hopping_block(e_uv, c, d);
        let blk_bwd = hopping_block([-e_uv[0], -e_uv[1], -e_uv[2]], c, d);
        let (cu, ci) = match phases {
            Some(p) => (p[eid].cos(), p[eid].sin()),
            None => (1.0, 0.0),
        };
        let uu = cpx(cu, ci);
        let uu_conj = cpx(cu, -ci);
        for i in 0..SPINOR_COMPONENTS {
            for j in 0..SPINOR_COMPONENTS {
                h[(4 * u + i) * n + (4 * v + j)] = cmul(blk_fwd[i][j], uu);
                h[(4 * v + i) * n + (4 * u + j)] = cmul(blk_bwd[i][j], uu_conj);
            }
        }
    }
    Ok(())
}

/// 厄米性誤差：回傳 `(max |H - H†|, max |H|)`（母倉 s0a:627-640）。
pub fn hermiticity_error(h: &[Complex], n: usize) -> (f64, f64) {
    let mut max_err = 0.0_f64;
    let mut max_abs = 0.0_f64;
    for i in 0..n {
        for j in 0..n {
            let a = h[i * n + j];
            let b = cconj(h[j * n + i]);
            let err = cabs(csub(a, b));
            if err > max_err {
                max_err = err;
            }
            let abs = cabs(a);
            if abs > max_abs {
                max_abs = abs;
            }
        }
    }
    (max_err, max_abs)
}

// =============================================================================
// Paper 5 譜作用二階變分（G5 純規範 S'' 檢定用）
// 母倉 s0a:30-34（譜函數定義）、2350-2488（Section 8）；s0a:2360-2489
// =============================================================================

/// 譜函數 `F(x) = exp(-x^2/Λ^2)`（母倉 s0a:2370-2374）。
#[inline]
pub fn spectral_f(x: f64, lam: f64) -> f64 {
    (-x * x / (lam * lam)).exp()
}

/// `F'(x) = (-2x/Λ^2) F(x)`（母倉 s0a:2364-2368）。
#[inline]
pub fn spectral_f_prime(x: f64, lam: f64) -> f64 {
    let inv = 1.0 / (lam * lam);
    (-2.0 * x * inv) * (-x * x * inv).exp()
}

/// 物理學家 Hermite 多項式（僅使用偶階 2/4/6；母倉 s0a:2376-2385）。
#[inline]
fn hermite_poly(k: usize, u: f64) -> f64 {
    match k {
        2 => 4.0 * u * u - 2.0,
        4 => (16.0 * u * u - 48.0) * u * u + 12.0,
        6 => ((64.0 * u * u - 480.0) * u * u + 720.0) * u * u - 120.0,
        _ => f64::NAN,
    }
}

/// `d^k/dx^k exp(-x^2/Λ^2) = (-1)^k Λ^{-k} H_k(x/Λ) exp(-x^2/Λ^2)`
/// （母倉 s0a:2387-2393）。
#[inline]
fn spectral_derivative(k: usize, x: f64, lam: f64) -> f64 {
    let u = x / lam;
    let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
    sign * hermite_poly(k, u) / lam.powi(k as i32) * (-u * u).exp()
}

/// 差商 `g[a,b] = (F'(a) - F'(b))/(a - b)`；近簡併時用四階 Taylor 展開
/// （母倉 s0a:2395-2409）。
#[inline]
pub fn divided_difference(a: f64, b: f64, lam: f64) -> f64 {
    let d = a - b;
    if d.abs() <= 1e-4 {
        let c = 0.5 * (a + b);
        let h2 = 0.25 * d * d;
        spectral_derivative(2, c, lam)
            + h2 / 6.0 * spectral_derivative(4, c, lam)
            + h2 * h2 / 120.0 * spectral_derivative(6, c, lam)
    } else {
        (spectral_f_prime(a, lam) - spectral_f_prime(b, lam)) / d
    }
}

/// 精確 Duhamel 二階變分（母倉 s0a:2411-2488）。
///
/// `S'' = Σ_m F'(λ_m) <m|H_2|m> + Σ_{m,n} g[λ_m,λ_n] |<m|H_1|n>|^2`，
/// 其中 `H_1 = i A (.) H_0`、`H_2 = -A^2 (.) H_0`（僅非對角 block）。
///
/// - `evals`：升序特徵值（長度 n = 4V）
/// - `evecs`：`sim_core::traits::HermitianEigensolver` 欄連續佈局
///   （第 k 支向量第 row 分量 = `evecs[k*n + row]`）
/// - `field`：每條內域邊的實數 1-form `A_e`
///
/// 回傳 `(H_2 term, H_1 term, total)`。
pub fn duhamel_second_variation(
    snapshot: &DecMeshSnapshot,
    evals: &[f64],
    evecs: &[Complex],
    field: &[f64],
    lam: f64,
) -> Result<(f64, f64, f64), FieldsError> {
    duhamel_second_variation_with_gemm(snapshot, evals, evecs, field, lam, &PureRustComplexGemm)
}

/// 精確 Duhamel 二階變分 + 可注入 [`ComplexGemmEngine`]（E8SIM-12）。
///
/// 與 [`duhamel_second_variation`] 的差異只在 `B = V^H Y` 這一步：改走
/// `gemm.zgemm(ConjTranspose, None, n, n, n, …)`。傳入 [`PureRustComplexGemm`]
/// 時，每個 `B(p, q)` 仍以 row（k）遞增累加、零元素跳過，**結果與舊入口逐位元相同**
/// （D4 裁決；由 `tests/gemm_injection.rs` 鎖定）。
pub fn duhamel_second_variation_with_gemm(
    snapshot: &DecMeshSnapshot,
    evals: &[f64],
    evecs: &[Complex],
    field: &[f64],
    lam: f64,
    gemm: &dyn ComplexGemmEngine,
) -> Result<(f64, f64, f64), FieldsError> {
    if !(lam.is_finite() && lam > 0.0) {
        return Err(FieldsError::InvalidSpectralScale);
    }
    let view = snapshot.as_view();
    let n_v = view.star0.len();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let n = SPINOR_COMPONENTS * n_v;
    if evals.len() != n {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n,
            actual: evals.len(),
        });
    }
    if evecs.len() != n * n {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n * n,
            actual: evecs.len(),
        });
    }
    let n_e = view.star1.len();
    if field.len() != n_e {
        return Err(FieldsError::PhaseCountMismatch {
            expected: n_e,
            actual: field.len(),
        });
    }
    for (edge, &a) in field.iter().enumerate() {
        if !a.is_finite() {
            return Err(FieldsError::NonFinitePhase { edge });
        }
    }

    // Y = H_1 V，H_1 = i A (.) H_0（僅非對角 block）；欄優先寫入
    // y[m * n + row] = Y(row, m)，供注入 GEMM 直接當作 physical B（k x n、ldb = n）。
    let mut y = vec![cpx(0.0, 0.0); n * n];
    for eid in 0..n_e {
        let a = field[eid];
        if a == 0.0 {
            continue;
        }
        let u = view.edge_u[eid] as usize;
        let v = view.edge_v[eid] as usize;
        let d3 = [
            view.coords_par[v][0] - view.coords_par[u][0],
            view.coords_par[v][1] - view.coords_par[u][1],
            view.coords_par[v][2] - view.coords_par[u][2],
        ];
        let sq = (view.star0[u] * view.star0[v]).sqrt();
        let c = 0.5 / sq;
        let d = 0.5 * WILSON_RW * view.star1[eid] / sq;
        let e_uv = [
            d3[0] * view.star1[eid],
            d3[1] * view.star1[eid],
            d3[2] * view.star1[eid],
        ];
        let blk = hopping_block(e_uv, c, d);
        let ia = cpx(0.0, a);
        let mia = cpx(0.0, -a);
        for i in 0..SPINOR_COMPONENTS {
            for j in 0..SPINOR_COMPONENTS {
                let f = cmul(ia, blk[i][j]);
                let fb = cmul(mia, cconj(blk[j][i]));
                // 欄優先：y[m * n + row] = Y(row, m)，row = 4*vertex + spinor。
                let row_u = 4 * u + i;
                let row_v = 4 * v + i;
                for m in 0..n {
                    y[m * n + row_u] = cadd(y[m * n + row_u], cmul(f, evecs[m * n + (4 * v + j)]));
                    y[m * n + row_v] = cadd(y[m * n + row_v], cmul(fb, evecs[m * n + (4 * u + j)]));
                }
            }
        }
    }

    // B = V† Y（欄優先 b[p + q*n] = B(p,q) = <p|Y|q>；由注入 GEMM 引擎計算）。
    // 註：純 Rust 引擎對每個元素仍以 row（k）遞增累加並跳過零元素，
    // 因此與舊三重迴圈逐位元相同（D4）。
    let mut b = vec![cpx(0.0, 0.0); n * n];
    gemm.zgemm(
        GemmTranspose::ConjTranspose,
        GemmTranspose::None,
        n,
        n,
        n,
        cpx(1.0, 0.0),
        evecs,
        n,
        &y,
        n,
        cpx(0.0, 0.0),
        &mut b,
        n,
    )
    .map_err(FieldsError::GemmRejected)?;

    // <m|H_2|m> = -Σ_e A_e^2 <m|block_e|m>（雙向 block 各貢獻，母倉乘 2）
    let mut d2 = vec![0.0_f64; n];
    for eid in 0..n_e {
        let a2 = field[eid] * field[eid];
        if a2 == 0.0 {
            continue;
        }
        let u = view.edge_u[eid] as usize;
        let v = view.edge_v[eid] as usize;
        let d3 = [
            view.coords_par[v][0] - view.coords_par[u][0],
            view.coords_par[v][1] - view.coords_par[u][1],
            view.coords_par[v][2] - view.coords_par[u][2],
        ];
        let sq = (view.star0[u] * view.star0[v]).sqrt();
        let c = 0.5 / sq;
        let d = 0.5 * WILSON_RW * view.star1[eid] / sq;
        let e_uv = [
            d3[0] * view.star1[eid],
            d3[1] * view.star1[eid],
            d3[2] * view.star1[eid],
        ];
        let blk = hopping_block(e_uv, c, d);
        for m in 0..n {
            let mut s = cpx(0.0, 0.0);
            for i in 0..SPINOR_COMPONENTS {
                for j in 0..SPINOR_COMPONENTS {
                    s = cadd(
                        s,
                        cmul(
                            cmul(cconj(evecs[m * n + (4 * u + i)]), blk[i][j]),
                            evecs[m * n + (4 * v + j)],
                        ),
                    );
                }
            }
            d2[m] -= 2.0 * a2 * s[0];
        }
    }

    let mut t1 = 0.0_f64;
    let mut t2 = 0.0_f64;
    for m in 0..n {
        t1 += spectral_f_prime(evals[m], lam) * d2[m];
        let a = evals[m];
        for q in 0..n {
            let bmq = cnorm2(b[m + q * n]);
            if bmq == 0.0 {
                continue;
            }
            t2 += divided_difference(a, evals[q], lam) * bmq;
        }
    }
    Ok((t1, t2, t1 + t2))
}

// =============================================================================
// 方案 A：共形測度加權對照路徑（E8SIM-8C）
//
// 數學定義（TA 定案；見 docs/sim/evidence/g4_wave2_batch1_and_batch2_guidance.md
// Part 3 的防雷寫法）：
//
//   star0~(u)     = W_u * star0(u)
//   star1~(uv)    = sqrt(W_u * W_v) * star1(uv)
//   diag~(u)      = Σ over ALL Voronoi 鄰居 sqrt(W_u * W_v) * star1(uv)
//                 = snapshot.diag_sum_weighted[u]        （E8SIM-8A 交付）
//   ratio(u)      = diag~(u) / star0~(u)
//   diag_mass(u)  = m_0 + min(0.5 * r_W * ratio(u), V_MAX)
//
// 非對角 hopping block 在正交歸一自旋子基底下的權重因子
//   star1~(uv) / sqrt(star0~(u) star0~(v)) = star1(uv) / sqrt(V_u V_v)
// 精確相消，故方案 A 完全沿用未加權 hopping（不得乘任何 W 因子）。
//
// 連續夾緊護欄（TA 定案，照抄不得簡化）：
// - W_u >= W_MIN      : ratio = diag~(u) / (W_u * star0(u))；
// - 0.0 < W_u < W_MIN : ratio = diag~(u) / (sqrt(W_u) * sqrt(W_MIN) * star0(u))
//                       （精確消去分子內的 sqrt(W_u)，在 W_u = W_MIN 處 C^0 連續）；
// - W_u <= 0.0        : 完全紫外退耦 -> diag_mass = m_0 + V_MAX。
//
// 嚴禁方案 X：不得「只壓非對角而對角不動」。本模組的對角質量在 W_u -> 0^+
// 時被推向 m_0 + V_MAX，與 window_wall（方案 B）為兩條獨立可切換路徑
// （assemble_wilson_dirac_scheme_a 對比
// window_wall::assemble_wilson_dirac_window_wall），互不污染。
// =============================================================================

/// 方案 A 對角質量的單頂點精確公式（唯一映射點）。
///
/// - `window_weight` = `W_u`、`star0` = `star0(u)`、`diag_sum_weighted` = `diag~(u)`；
/// - 非有限 `W_u`、非正 `star0`、非有限 `diag~(u)` 一律回傳 `NaN`（呼叫端
///   [`assemble_wilson_dirac_view_scheme_a`] 會先以顯式錯誤擋下，本函式
///   不回退到任何假輕模數值）；
/// - `W_u <= 0.0`（含 `+0.0`）視為完全紫外退耦，回傳 `m_0 + V_MAX`；
/// - 其餘依 TA 分段比例式再夾緊到 `V_MAX`。
#[inline]
pub fn scheme_a_diagonal_mass(window_weight: f64, star0: f64, diag_sum_weighted: f64) -> f64 {
    if !window_weight.is_finite()
        || !star0.is_finite()
        || star0 <= 0.0
        || !diag_sum_weighted.is_finite()
    {
        return f64::NAN;
    }
    if window_weight <= 0.0 {
        return DIRAC_MASS_M0 + V_MAX;
    }
    let ratio = if window_weight >= W_MIN {
        diag_sum_weighted / (window_weight * star0)
    } else {
        diag_sum_weighted / (window_weight.sqrt() * W_MIN.sqrt() * star0)
    };
    DIRAC_MASS_M0 + (0.5 * WILSON_RW * ratio).min(V_MAX)
}

/// 方案 A 組裝入口：對角吃 `snapshot.diag_sum_weighted` 與 `window_weight`，
/// 非對角與 [`assemble_wilson_dirac`] 共用同一 hop block（權重精確相消）。
///
/// `phases` 語意與未加權組裝相同（`None` 表示 `U = 1`）。
pub fn assemble_wilson_dirac_scheme_a(
    snapshot: &DecMeshSnapshot,
    phases: Option<&[f64]>,
) -> Result<Vec<Complex>, FieldsError> {
    validate_face_edge_references(snapshot)?;
    let view = snapshot.as_view();
    assemble_wilson_dirac_view_scheme_a(&view, &snapshot.diag_sum_weighted, phases)
}

/// [`assemble_wilson_dirac_scheme_a`] 的 MeshView 版本
/// （`diag_sum_weighted` 不進 `MeshView`，由呼叫端傳入）。
pub fn assemble_wilson_dirac_view_scheme_a(
    view: &MeshView<'_>,
    diag_sum_weighted: &[f64],
    phases: Option<&[f64]>,
) -> Result<Vec<Complex>, FieldsError> {
    let n_v = view.star0.len();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    if view.window_weight.len() != n_v {
        return Err(FieldsError::WindowWeightLengthMismatch {
            expected: n_v,
            actual: view.window_weight.len(),
        });
    }
    if diag_sum_weighted.len() != n_v {
        return Err(FieldsError::WeightedDiagSumLengthMismatch {
            expected: n_v,
            actual: diag_sum_weighted.len(),
        });
    }
    for (vertex, &value) in diag_sum_weighted.iter().enumerate() {
        if !value.is_finite() {
            return Err(FieldsError::NonFiniteWeightedDiagSum { vertex });
        }
    }
    for (vertex, &weight) in view.window_weight.iter().enumerate() {
        if !weight.is_finite() {
            return Err(FieldsError::NonFiniteWindowWeight { vertex });
        }
    }
    let n_e = view.star1.len();
    if let Some(p) = phases {
        if p.len() != n_e {
            return Err(FieldsError::PhaseCountMismatch {
                expected: n_e,
                actual: p.len(),
            });
        }
        for (edge, &angle) in p.iter().enumerate() {
            if !angle.is_finite() {
                return Err(FieldsError::NonFinitePhase { edge });
            }
        }
    }

    let n = SPINOR_COMPONENTS * n_v;
    let mut h = vec![cpx(0.0, 0.0); n * n];

    // (1) 對角：beta * diag_mass(u)，diag_mass 由加權對角 / 加權 star0 的夾緊比例決定。
    for u in 0..n_v {
        if !(view.star0[u] > 0.0 && view.star0[u].is_finite()) {
            return Err(FieldsError::NonPositiveStar { index: u });
        }
        let diag =
            scheme_a_diagonal_mass(view.window_weight[u], view.star0[u], diag_sum_weighted[u]);
        if !diag.is_finite() {
            return Err(FieldsError::NonFiniteDiagMass { vertex: u });
        }
        for i in 0..SPINOR_COMPONENTS {
            h[(4 * u + i) * n + (4 * u + i)] = cpx(if i < 2 { diag } else { -diag }, 0.0);
        }
    }

    // (2) 非對角：與未加權組裝逐位元相同的 hop block（權重精確相消，不得乘 W）。
    accumulate_hopping_blocks(view, phases, n, &mut h)?;
    Ok(h)
}

/// 方案 A 全譜結果（與方案 B 的 [`crate::window_wall::WindowWallSpectrum`] 對稱；
/// 方案 A 沒有內空間勢曲率參數，故不帶 kappa 欄位）。
#[derive(Debug, Clone)]
pub struct SchemeASpectrum {
    /// 升序特徵值（長度 4V）。
    pub evals: Vec<f64>,
    /// 欄連續特徵向量：第 k 支向量第 row 分量 = `evecs[k * n + row]`
    /// （`sim_core::traits::HermitianEigensolver` 契約）。
    pub evecs: Vec<Complex>,
    /// 實際使用的求解器描述子（供差分審計溯源）。
    pub solver: SolverDescriptor,
}

/// 方案 A 全譜計算入口：接受外部注入的 `&dyn HermitianEigensolver`。
///
/// 與 [`crate::window_wall::spectrum_window_wall`] 同型的依賴反轉接口：
/// Zone B（`sim-search`）可注入硬體加速求解器，`sim-fields`（Zone A）
/// 本身仍零外部依賴。
pub fn spectrum_scheme_a(
    snapshot: &DecMeshSnapshot,
    solver: &dyn HermitianEigensolver,
) -> Result<SchemeASpectrum, FieldsError> {
    let n_v = snapshot.vertex_count();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let n = SPINOR_COMPONENTS * n_v;
    let h = assemble_wilson_dirac_scheme_a(snapshot, None)?;
    let (evals, evecs) = solver
        .solve_complex_hermitian(n, &h)
        .map_err(FieldsError::EigensolverRejected)?;
    if evals.len() != n {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n,
            actual: evals.len(),
        });
    }
    if evecs.len() != n * n {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n * n,
            actual: evecs.len(),
        });
    }
    Ok(SchemeASpectrum {
        evals,
        evecs,
        solver: solver.descriptor(),
    })
}

/// 方案 A 全譜計算的便利入口：內部委派 [`PureRustHermitianEigensolver`]。
pub fn spectrum_scheme_a_default(
    snapshot: &DecMeshSnapshot,
) -> Result<SchemeASpectrum, FieldsError> {
    spectrum_scheme_a(snapshot, &PureRustHermitianEigensolver::new())
}

/// 方案 A 算子的 U(1) 規範協變誤差（G3 的方案 A 版本）：
/// `max |H_A[U^g] - G H_A[1] G†|` 與 `max |H_A[U^g]|`。
///
/// 純規範位形 `A_uv = phi_u - phi_v`、`G = diag(e^{i phi_u})`，
/// 與 [`crate::links::gauge_covariance_error`] 同一 stage0a 慣例；差異僅在
/// 兩側矩陣都改用方案 A 組裝（對角質量為 gauge-invariant 純量）。
pub fn gauge_covariance_error_scheme_a(
    snapshot: &DecMeshSnapshot,
    seed: u64,
) -> Result<(f64, f64), FieldsError> {
    let n_v = snapshot.vertex_count();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let n = SPINOR_COMPONENTS * n_v;
    let phi = generate_gauge_angles(n_v, seed);
    let mut phases = Vec::with_capacity(snapshot.edge_count());
    for eid in 0..snapshot.edge_count() {
        let u = snapshot.edge_u[eid] as usize;
        let v = snapshot.edge_v[eid] as usize;
        phases.push(phi[u] - phi[v]);
    }
    let h_free = assemble_wilson_dirac_scheme_a(snapshot, None)?;
    let h_gauge = assemble_wilson_dirac_scheme_a(snapshot, Some(&phases))?;
    let h_conj = site_gauge_conjugate(&h_free, n_v, &phi);

    let mut max_err = 0.0_f64;
    let mut max_abs = 0.0_f64;
    for row in 0..n {
        for col in 0..n {
            let lhs = h_gauge[row * n + col];
            let rhs = h_conj[row * n + col];
            let err = cabs(csub(lhs, rhs));
            if err > max_err {
                max_err = err;
            }
            let abs = cabs(lhs);
            if abs > max_abs {
                max_abs = abs;
            }
        }
    }
    Ok((max_err, max_abs))
}

/// 方案 A 的 G5 完整量測（便利入口，內部委派 [`PureRustHermitianEigensolver`]）。
pub fn measure_g5_scheme_a(
    snapshot: &DecMeshSnapshot,
    seed: u64,
) -> Result<G5Measurement, FieldsError> {
    measure_g5_scheme_a_with_solver(snapshot, seed, &PureRustHermitianEigensolver::new())
}

/// 方案 A 的 G5 完整量測 + 求解器注入入口（對應方案 B 的
/// [`crate::gates::measure_g5_detailed_window_wall_with_solver`]）。
///
/// 流程：方案 A 組裝 `H_W[1]` -> 全譜分解（外部求解器）-> stage0a 純規範
/// Duhamel 二階變分 -> PO/TA 定案的 `m_gamma`。`H_1 = iA (.) H_0` 仍只取
/// 非對角 hopping block（與方案 A「權重相消」的分解一致）。
pub fn measure_g5_scheme_a_with_solver(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    solver: &dyn HermitianEigensolver,
) -> Result<G5Measurement, FieldsError> {
    let n_v = snapshot.vertex_count();
    if n_v == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let n = SPINOR_COMPONENTS * n_v;
    let h = assemble_wilson_dirac_scheme_a(snapshot, None)?;
    if h.len() != n * n {
        return Err(FieldsError::InvalidMatrixLength {
            expected: n * n,
            actual: h.len(),
        });
    }
    let (evals, evecs) = solver
        .solve_complex_hermitian(n, &h)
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
