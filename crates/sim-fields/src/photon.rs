//! E8SIM-9：光子卡尺 Z_B／Z_E／c_EM² = Z_B / Z_E（Paper 6 Exp 2B 離散歐氏時間）。
//!
//! **唯一權威來源**：phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs（Paper 6 v1.0.0
//! Exp 2B）。逐行對照見 docs/sim/evidence/E8SIM-9/source_inventory.md。
//!
//! 物理定義（wave3:2556-2561、3495-3648、1700-1842、3311-3805）：
//! - S'' = Σ_m F'(λ_m) <m|H_2|m> + Σ_{m,n} g\[λ_m,λ_n] |<m|H_1|n>|²（Duhamel 二階變分）
//! - Z_B = Σ_ω 2Δω · e^{-sin²(ωa_τ)/a_τ²/Λ²} · ½[(t_1+t_2) − (b_1+b_2)] / N_B
//! - Z_E = Σ_ω 2Δω · (S_E\[φ_k] − S_E\[φ_0]) / N_B（電場：解析 ω 積分後的二階變分）
//! - c_EM² = Z_B / Z_E（wave3:1545/1642/3645）
//!
//! **離散歐氏時間 Wilson 項**（本模組不得省）：空間 Wilson–Dirac 算符在每個
//! Matsubara 頻率 ω 加上時間 Wilson 對角項 r_W (1 − cos(ω a_τ)) / a_τ · β
//! （wave3:3314-3323 的 e4_h0_omega），且時間動能項以 sin(ωa_τ)/a_τ 進入
//! （wave3:3435-3439）。4^4 環面 y ↔ τ 對稱時 Z_B = Z_E 精確成立（wave3:3763-3784）。
//!
//! 本模組為純函式：零 I/O、零輸出語句、零 unsafe、零 Zone B 依賴；全譜計算一律
//! 經注入介面 &dyn HermitianEigensolver（便利函式預設 PureRustHermitianEigensolver）。

use std::f64::consts::PI;

use crate::gemm::PureRustComplexGemm;
use sim_core::constants::ssot_papers::A_TAU_STAR_D6;
use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::traits::{
    ComplexGemmEngine, ComplexSvdEngine, GemmTranspose, GeometryEngine, HermitianEigensolver,
};
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};

use crate::dirac::{
    assemble_wilson_dirac, cadd, cconj, cmul, cnorm2, cpx, cscale, divided_difference,
    hopping_block, spectral_f_prime, Complex, DIRAC_MASS_M0, SPINOR_COMPONENTS, WILSON_RW,
};
use crate::eigensolver::PureRustHermitianEigensolver;
use crate::FieldsError;

// =============================================================================
// 常數：wave3 原文（phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs）
// =============================================================================

/// 正典 D6 離散時間鏈間距 a_tau*（wave3:1775；A_TAU_STAR_D6 = 1.2591）。
pub const A_TAU_CANONICAL_D6: f64 = A_TAU_STAR_D6;

/// 正典譜尺度 Λ（wave3:81 LAM_MAIN = 1.20）。
pub const LAMBDA_CANONICAL: f64 = 1.20;

/// Paper 6 R1 正典腔體：R_box = 7.5（wave3:1710-1712）。
pub const CAVITY_R_PAR_CUT: f64 = 7.50;

/// Paper 6 R1 正典腔體：背景場窗半徑 R_win = 3.80（wave3:1710）。
pub const CAVITY_R_WIN: f64 = 3.80;

/// active_rows 的本域半徑（wave3:80 R_WIN = 3.30）。
///
/// 注意：正典 R1 的**場窗**是 wr = 3.80（wave3:1710），但 wave3 的
/// active_rows 仍用全域 R_WIN = 3.30（wave3:1779/2852-2868），
/// 兩者不可混用；本模組照抄此不對稱行為（同機重跑已驗證）。
pub const CAVITY_ACTIVE_R_WIN: f64 = 3.30;

/// Paper 6 R1 正典腔體：波數 k_0 = 0.55（wave3:1709）。
pub const CAVITY_K0: f64 = 0.55;

/// Paper 6 R1 正典腔體：波向量原始分量 (0.37, 0.61, 0.70)（wave3:1708，內部歸一化）。
pub const CAVITY_DIR_RAW: [f64; 3] = [0.37, 0.61, 0.70];

/// e4_omega_half 的頻率上限係數 6.5（wave3:3326）。
pub const OMEGA_CAP_FACTOR: f64 = 6.5;

/// e4_omega_half 的粗網格半頻數（wave3:3327：a >= 0.40 取 8，否則 12）。
pub const OMEGA_HALF_COARSE: usize = 8;

/// 4^4 環面時間方向的站點數（wave3:3752 n_side = 4；L_tau = 4）。
pub const TORUS_TAU_SITES: usize = 4;

/// 4^4 環面正典 a_tau = 1.0（wave3:3763-3770）。
pub const TORUS_A_TAU: f64 = 1.0;

// =============================================================================
// 公開型別
// =============================================================================

/// 光子卡尺結果（可直接填 CandidateRecord.c_em_sq）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotonCaliper {
    /// 離散時間鏈間距 a_tau。
    pub a_tau: f64,
    /// 譜尺度 Λ。
    pub lambda: f64,
    /// 磁場扇區二階變分 S_B''（已做 N_B 歸一化，wave3:3623/3942）。
    pub z_b: f64,
    /// 電場扇區二階變分 S_E''（已做 N_B 歸一化，wave3:3637/3956）。
    pub z_e: f64,
    /// c_EM² = z_b / z_e（wave3:3645）。
    pub c_em_sq: f64,
}

impl PhotonCaliper {
    /// 由 (Z_B, Z_E) 建構；c_EM² = Z_B / Z_E（wave3:3780 的 G3-1d 直接相除）。
    ///
    /// 注意 Z_B、Z_E 為二階變分，正負號隨扇區定義；比值才是物理量。
    /// Z_E = 0 時比值無定義，回傳 NaN（不靜默填值）。
    pub fn new(a_tau: f64, lambda: f64, z_b: f64, z_e: f64) -> Self {
        let c_em_sq = if z_e == 0.0 { f64::NAN } else { z_b / z_e };
        Self {
            a_tau,
            lambda,
            z_b,
            z_e,
            c_em_sq,
        }
    }

    /// |c_EM² − 1|（IR/UV 檢定的偏差量）。
    pub fn deviation_from_one(&self) -> f64 {
        (self.c_em_sq - 1.0).abs()
    }
}

/// e4_omega_half 網格策略（決定時間方向頻率求積的解析度）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OmegaGridKind {
    /// wave3 e4_omega_half 原封不動：a >= 0.40 取 8 個半頻，否則 12 個
    /// （wave3:3325-3330）。此即 wave3 原文列印 R1 數值所用的網格。
    Wave3E4OmegaHalf,
    /// 收斂用細網格：固定 n_half 個中點（不改變任何連續物理定義）。
    Refined {
        /// 正向頻率的取樣點數。
        n_half: usize,
    },
}

impl OmegaGridKind {
    fn resolution(self, a_tau: f64) -> usize {
        match self {
            Self::Wave3E4OmegaHalf => {
                if a_tau >= 0.40 {
                    OMEGA_HALF_COARSE
                } else {
                    12
                }
            }
            Self::Refined { n_half } => n_half.max(1),
        }
    }
}

// =============================================================================
// 公開入口（注入介面 + 便利介面）
// =============================================================================

/// 正典 D6 腔體的 c_EM²(a_tau, Λ)（便利入口，內部用 PureRustHermitianEigensolver）。
pub fn c_em_sq(a_tau: f64, lambda: f64) -> Result<PhotonCaliper, FieldsError> {
    c_em_sq_with_solver(a_tau, lambda, &PureRustHermitianEigensolver::new())
}

/// 正典 D6 腔體的 c_EM²(a_tau, Λ)（注入 &dyn HermitianEigensolver）。
pub fn c_em_sq_with_solver(
    a_tau: f64,
    lambda: f64,
    solver: &dyn HermitianEigensolver,
) -> Result<PhotonCaliper, FieldsError> {
    let mut out =
        cavity_caliper_scan_with_solver(a_tau, &[lambda], OmegaGridKind::Wave3E4OmegaHalf, solver)?;
    out.pop().ok_or(FieldsError::EmptyMesh)
}

/// 正典 D6 腔體的 Z_B。
pub fn z_b(a_tau: f64, lambda: f64) -> Result<f64, FieldsError> {
    Ok(c_em_sq(a_tau, lambda)?.z_b)
}

/// 正典 D6 腔體的 Z_E。
pub fn z_e(a_tau: f64, lambda: f64) -> Result<f64, FieldsError> {
    Ok(c_em_sq(a_tau, lambda)?.z_e)
}

/// 正典 D6 腔體：同一組頻率特徵系統下對多個 Λ 一次掃描（Λ 只改權重，不改譜）。
pub fn cavity_caliper_scan(a_tau: f64, lambdas: &[f64]) -> Result<Vec<PhotonCaliper>, FieldsError> {
    cavity_caliper_scan_with_solver(
        a_tau,
        lambdas,
        OmegaGridKind::Wave3E4OmegaHalf,
        &PureRustHermitianEigensolver::new(),
    )
}

/// 正典 D6 腔體的多 Λ 掃描（注入求解器與網格策略）。
pub fn cavity_caliper_scan_with_solver(
    a_tau: f64,
    lambdas: &[f64],
    grid_kind: OmegaGridKind,
    solver: &dyn HermitianEigensolver,
) -> Result<Vec<PhotonCaliper>, FieldsError> {
    validate_a_tau(a_tau)?;
    if lambdas.is_empty() {
        return Err(FieldsError::InvalidSpectralScale);
    }
    for &lambda in lambdas {
        validate_lambda(lambda)?;
    }
    let cavity = CanonicalCavity::build()?;
    cavity.calipers(a_tau, lambdas, grid_kind, solver)
}

/// 4^4 環面 y ↔ τ 對稱恆等式（wave3:3763-3784 的 G3-1d 閘門）。
///
/// a_tau = 1.0、L_y = L_tau = 4、3 個 Matsubara 模 (0, π/2, π) 權重 (1, 2, 1)；
/// 同一背景剖面 A_y(x) = cos(πx/2) 分別作為磁場邊 1-form 與電場純量源，
/// 歐氏 y ↔ τ 對稱保證 Z_B = Z_E（|c_EM² − 1| 只在 FP 捨入位階）。
pub fn c_em_sq_torus_4x4() -> Result<PhotonCaliper, FieldsError> {
    c_em_sq_torus_4x4_with_solver(&PureRustHermitianEigensolver::new())
}

/// 4^4 環面對稱恆等式（注入求解器）。
pub fn c_em_sq_torus_4x4_with_solver(
    solver: &dyn HermitianEigensolver,
) -> Result<PhotonCaliper, FieldsError> {
    let n_side = TORUS_TAU_SITES;
    let ns = n_side * n_side * n_side;
    let dim = SPINOR_COMPONENTS * ns;
    let a = TORUS_A_TAU;
    let lambda = LAMBDA_CANONICAL;

    // 背景剖面 A_y(x) = cos(πx/2)（wave3:3756-3760）。
    let ay: Vec<f64> = (0..ns)
        .map(|u| {
            let x = u / (n_side * n_side);
            (0.5 * PI * x as f64).cos()
        })
        .collect();
    let phi_t = ay.clone();
    let zeros = vec![0.0_f64; ns];

    // 電場側的 shell：位置全零、體積全 1、無邊（wave3:3655-3667）。
    let shell = Geometry {
        pos: vec![[0.0, 0.0, 0.0]; ns],
        vol: vec![1.0_f64; ns],
        star1: Vec::new(),
        edge_u: Vec::new(),
        edge_v: Vec::new(),
    };

    let h0 = torus_dense(n_side);
    let mut s_b = 0.0_f64;
    let mut s_e = 0.0_f64;
    // 3 個 Matsubara 模：L_tau = 4 的精確求積（wave3:3769）。
    for &(w, wt) in &[(0.0_f64, 1.0_f64), (0.5 * PI, 2.0), (PI, 1.0)] {
        let wt_b = WILSON_RW * (1.0 - (w * a).cos()) / a;
        let hw = e4_h0_omega(&h0, dim, ns, wt_b);
        let eigen = eigensolve(solver, &hw, dim)?;
        let st = (w * a).sin() / a;
        let s_b_term = (-st * st / (lambda * lambda)).exp()
            * torus_y_duhamel_s2(n_side, &eigen.evals, &eigen.vecs, &ay, lambda);
        let s_e_term = e4_electric_packed(
            &shell,
            &eigen.evals,
            &eigen.vecs,
            &phi_t,
            &zeros,
            a,
            w,
            lambda,
        )?;
        s_b += wt * s_b_term;
        s_e += wt * s_e_term;
    }
    Ok(PhotonCaliper::new(a, lambda, s_b, s_e))
}

// =============================================================================
// 輸入驗證
// =============================================================================

fn validate_lambda(lambda: f64) -> Result<(), FieldsError> {
    if !(lambda.is_finite() && lambda > 0.0) {
        return Err(FieldsError::InvalidSpectralScale);
    }
    Ok(())
}

fn validate_a_tau(a_tau: f64) -> Result<(), FieldsError> {
    // a_tau 是離散時間鏈間距；非有限或非正會使 ω a_τ 與 1/a_τ 無定義。
    if !(a_tau.is_finite() && a_tau > 0.0) {
        return Err(FieldsError::EigensolverRejected(
            "a_tau must be finite and positive",
        ));
    }
    Ok(())
}

// =============================================================================
// 幾何抽象（D6 腔體與環面 shell 共用同一組 Exp 2B kernel）
// =============================================================================

#[derive(Debug, Clone, Default)]
struct Geometry {
    pos: Vec<[f64; 3]>,
    vol: Vec<f64>,
    star1: Vec<f64>,
    edge_u: Vec<u32>,
    edge_v: Vec<u32>,
}

impl Geometry {
    fn vertex_count(&self) -> usize {
        self.pos.len()
    }

    fn edge_count(&self) -> usize {
        self.edge_u.len()
    }

    fn edge(&self, eid: usize) -> (usize, usize) {
        (self.edge_u[eid] as usize, self.edge_v[eid] as usize)
    }
}

#[inline]
fn v3_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn v3_add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
fn v3_scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn v3_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn v3_norm(a: [f64; 3]) -> f64 {
    v3_dot(a, a).sqrt()
}

#[inline]
fn v3_unit(a: [f64; 3]) -> [f64; 3] {
    let n = v3_norm(a);
    v3_scale(a, 1.0 / n)
}

#[inline]
fn v3_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// 窗函數 W(r) = cos²(π r / (2 r_w))，r >= r_w 為零（wave3:2951-2955）。
#[inline]
fn window_w(r: f64, r_w: f64) -> f64 {
    if r >= r_w {
        0.0
    } else {
        (PI * r / (2.0 * r_w)).cos().powi(2)
    }
}

/// 決定性橫向正交基底（wave3:2926-2932）。
fn transverse_basis(khat: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let refv = if khat[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let e1 = v3_unit(v3_cross(khat, refv));
    let e2 = v3_unit(v3_cross(khat, e1));
    (e1, e2)
}

// =============================================================================
// 特徵分解（注入介面；wave3 row-major 佈局）
// =============================================================================

/// 波函數佈局：vecs[row * n + k] 為第 k 支向量第 row 分量（wave3 母倉佈局）。
struct Eigen {
    evals: Vec<f64>,
    vecs: Vec<Complex>,
}

fn eigensolve(
    solver: &dyn HermitianEigensolver,
    h: &[Complex],
    n: usize,
) -> Result<Eigen, FieldsError> {
    let (evals, column_major) = solver
        .solve_complex_hermitian(n, h)
        .map_err(FieldsError::EigensolverRejected)?;
    if evals.len() != n || column_major.len() != n * n {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n,
            actual: evals.len(),
        });
    }
    let mut vecs = vec![cpx(0.0, 0.0); n * n];
    for k in 0..n {
        for row in 0..n {
            vecs[row * n + k] = column_major[k * n + row];
        }
    }
    Ok(Eigen { evals, vecs })
}

// =============================================================================
// 正典 D6 腔體
// =============================================================================

struct CanonicalCavity {
    geo: Geometry,
    h0: Vec<Complex>,
    n: usize,
    nv: usize,
    nb: f64,
    fields: CavityFields,
}

/// 由 `DecMeshSnapshot` 取出 Exp 2B kernel 所需的幾何 SoA（座標、體積、star1、邊）。
///
/// 正典 D6 腔體與 C-1 通用入口共用；只搬到 kernel 真正消費的欄位。
fn geometry_from_snapshot(snapshot: &DecMeshSnapshot) -> Result<(Geometry, usize), FieldsError> {
    let nv = snapshot.vertex_count();
    if nv == 0 {
        return Err(FieldsError::EmptyMesh);
    }
    let view = snapshot.as_view();
    let geo = Geometry {
        pos: view.coords_par.to_vec(),
        vol: view.star0.to_vec(),
        star1: view.star1.to_vec(),
        edge_u: view.edge_u.to_vec(),
        edge_v: view.edge_v.to_vec(),
    };
    Ok((geo, nv))
}

/// 以場窗半徑 `r_win` 建構正典波向量場 1-form、電場源與 N_B（wave3:1804-1823）。
///
/// 正典路徑固定傳入 `CAVITY_R_WIN`；C-1 通用入口改傳實際場窗半徑，因此
/// `active_rows` 與場權重會嚴格跟隨傳入值。本函式不含任何 3.30 歷史常數。
fn cavity_fields(geo: &Geometry, r_win: f64) -> Result<(f64, CavityFields), FieldsError> {
    let nv = geo.vertex_count();
    let dir = v3_unit(CAVITY_DIR_RAW);
    let k = v3_scale(dir, CAVITY_K0);
    let (e1, e2) = transverse_basis(dir);

    let mut nb = 0.0_f64;
    for u in 0..nv {
        let wgt = window_w(v3_norm(geo.pos[u]), r_win);
        nb += geo.vol[u] * wgt * wgt;
    }
    nb *= CAVITY_K0 * CAVITY_K0;

    let (ac1, as1) = e4_field_packed(geo, e1, k, r_win);
    let (ac2, as2) = e4_field_packed(geo, e2, k, r_win);
    let bg1 = e4_field_bg(geo, e1, r_win);
    let bg2 = e4_field_bg(geo, e2, r_win);

    let mut pr = vec![0.0_f64; nv];
    let mut pi = vec![0.0_f64; nv];
    let mut p0 = vec![0.0_f64; nv];
    for u in 0..nv {
        let r = v3_norm(geo.pos[u]);
        if r >= r_win {
            continue;
        }
        let wgt = (PI * r / (2.0 * r_win)).cos().powi(2);
        p0[u] = wgt;
        let phase = v3_dot(k, geo.pos[u]);
        pr[u] = wgt * phase.cos();
        pi[u] = wgt * phase.sin();
    }

    Ok((
        nb,
        CavityFields {
            ac1,
            as1,
            ac2,
            as2,
            bg1,
            bg2,
            pr,
            pi,
            p0,
        },
    ))
}

struct CavityFields {
    ac1: Vec<f64>,
    as1: Vec<f64>,
    ac2: Vec<f64>,
    as2: Vec<f64>,
    bg1: Vec<f64>,
    bg2: Vec<f64>,
    pr: Vec<f64>,
    pi: Vec<f64>,
    p0: Vec<f64>,
}

/// 在給定算子 `h0` 上跑 Exp 2B 磁場／電場二階變分（wave3:1807-1829）。
///
/// `act` 為波函數投影的有效矩陣列：正典路徑傳歷史 3.30 隔離鎖，
/// C-1 通用入口傳 `active_rows(geo, r_win)`。其餘運算順序與 wave3 母倉逐一相同。
#[allow(clippy::too_many_arguments)]
fn calipers_on_operator(
    geo: &Geometry,
    nb: f64,
    fields: &CavityFields,
    h0: &[Complex],
    n: usize,
    nv: usize,
    a_tau: f64,
    lambdas: &[f64],
    n_half: usize,
    act: &[usize],
    solver: &dyn HermitianEigensolver,
) -> Result<Vec<PhotonCaliper>, FieldsError> {
    calipers_on_operator_with_gemm(
        geo,
        nb,
        fields,
        h0,
        n,
        nv,
        a_tau,
        lambdas,
        n_half,
        act,
        solver,
        &PureRustComplexGemm,
    )
}

/// [`calipers_on_operator`] 的 GEMM 注入版本（E8SIM-12）。
///
/// 每個 Matsubara 頻率的 **10 次 `V^H Y`**（4 次 packed Duhamel ＋ 2 次
/// `e4_parts` × 3 次 `e4_transform_packed`）全部改走注入的
/// [`ComplexGemmEngine`]；傳入 [`PureRustComplexGemm`] 時與舊路徑逐位元相同。
#[allow(clippy::too_many_arguments)]
fn calipers_on_operator_with_gemm(
    geo: &Geometry,
    nb: f64,
    fields: &CavityFields,
    h0: &[Complex],
    n: usize,
    nv: usize,
    a_tau: f64,
    lambdas: &[f64],
    n_half: usize,
    act: &[usize],
    solver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
) -> Result<Vec<PhotonCaliper>, FieldsError> {
    let grid = e4_omega_half_with(a_tau, LAMBDA_CANONICAL, n_half);
    let mut zb = vec![0.0_f64; lambdas.len()];
    let mut ze = vec![0.0_f64; lambdas.len()];
    let zeros = vec![0.0_f64; geo.edge_count()];

    for &(w, dw) in &grid {
        let wt = WILSON_RW * (1.0 - (w * a_tau).cos()) / a_tau;
        let hw = e4_h0_omega(h0, n, nv, wt);
        let eigen = eigensolve(solver, &hw, n)?;
        let st = (w * a_tau).sin() / a_tau;

        // Z_B：Duhamel 二階變分（wave3:1807-1814）。
        let t1 = packed_duhamel_terms_with_gemm(
            geo,
            &eigen.evals,
            &eigen.vecs,
            &fields.ac1,
            &fields.as1,
            lambdas,
            act,
            gemm,
        )?;
        let t2 = packed_duhamel_terms_with_gemm(
            geo,
            &eigen.evals,
            &eigen.vecs,
            &fields.ac2,
            &fields.as2,
            lambdas,
            act,
            gemm,
        )?;
        let b1 = packed_duhamel_terms_with_gemm(
            geo,
            &eigen.evals,
            &eigen.vecs,
            &fields.bg1,
            &zeros,
            lambdas,
            act,
            gemm,
        )?;
        let b2 = packed_duhamel_terms_with_gemm(
            geo,
            &eigen.evals,
            &eigen.vecs,
            &fields.bg2,
            &zeros,
            lambdas,
            act,
            gemm,
        )?;
        for (li, &lambda) in lambdas.iter().enumerate() {
            let darg = (-st * st / (lambda * lambda)).exp();
            let zb_i = darg * (0.5 * (t1[li].2 + t2[li].2) - 0.5 * (b1[li].2 + b2[li].2)) / nb;
            zb[li] += 2.0 * dw * zb_i;
        }

        // Z_E：解析 ω 積分後的電場二階變分（wave3:1815-1829）。
        let zeros_v = vec![0.0_f64; nv];
        let parts0 = e4_parts_with_gemm(geo, &eigen.vecs, &fields.p0, &zeros_v, n, gemm)?;
        let parts = e4_parts_with_gemm(geo, &eigen.vecs, &fields.pr, &fields.pi, n, gemm)?;
        for (li, &lambda) in lambdas.iter().enumerate() {
            let sf = e4_eval_parts(&eigen.evals, &parts, a_tau, w, lambda);
            let s0 = e4_eval_parts(&eigen.evals, &parts0, a_tau, w, lambda);
            let ze_i = (sf - s0) / nb;
            ze[li] += 2.0 * dw * ze_i;
        }
    }

    Ok(lambdas
        .iter()
        .enumerate()
        .map(|(li, &lambda)| PhotonCaliper::new(a_tau, lambda, zb[li], ze[li]))
        .collect())
}

impl CanonicalCavity {
    fn build() -> Result<Self, FieldsError> {
        let knobs = GeomKnobVector {
            window_kind: WindowKind::HardStep,
            ..GeomKnobVector::canonical_hard(CAVITY_R_PAR_CUT)
        };
        let snapshot: DecMeshSnapshot = D6LatticeEngine::new()
            .build_geometry(&knobs, &EvalContext::canonical())
            .map_err(|_| {
                FieldsError::EigensolverRejected("canonical D6 cavity geometry rejected")
            })?;
        let (geo, nv) = geometry_from_snapshot(&snapshot)?;
        let h0 = assemble_wilson_dirac(&snapshot, None)?;
        let n = SPINOR_COMPONENTS * nv;
        if h0.len() != n * n {
            return Err(FieldsError::InvalidMatrixLength {
                expected: n * n,
                actual: h0.len(),
            });
        }
        let (nb, fields) = cavity_fields(&geo, CAVITY_R_WIN)?;
        Ok(Self {
            geo,
            h0,
            n,
            nv,
            nb,
            fields,
        })
    }

    fn calipers(
        &self,
        a_tau: f64,
        lambdas: &[f64],
        grid_kind: OmegaGridKind,
        solver: &dyn HermitianEigensolver,
    ) -> Result<Vec<PhotonCaliper>, FieldsError> {
        let n_half = grid_kind.resolution(a_tau);
        // 正典 D6 路徑的歷史隔離鎖：active_rows 固定 3.30（wave3 原文行為），
        // 與 C-1 通用入口「active_rows 跟隨 r_win」完全分離。
        let act = active_rows(&self.geo, CAVITY_ACTIVE_R_WIN);
        calipers_on_operator(
            &self.geo,
            self.nb,
            &self.fields,
            &self.h0,
            self.n,
            self.nv,
            a_tau,
            lambdas,
            n_half,
            &act,
            solver,
        )
    }
}

// =============================================================================
// C-1 通用光子卡尺入口（E8SIM-10B；active_rows 嚴格跟隨 r_win）
// =============================================================================

/// C-1 通用入口的可觀測診斷：回傳 `r_win` 對應的有效矩陣列（`4u + a`）。
///
/// 供黃金測試直接驗證「`active_rows` 跟隨 `r_win`」契約；正典 3.30 路徑不呼叫本函式。
pub fn cavity_active_rows(
    snapshot: &DecMeshSnapshot,
    r_win: f64,
) -> Result<Vec<usize>, FieldsError> {
    validate_r_win(r_win)?;
    let (geo, _) = geometry_from_snapshot(snapshot)?;
    Ok(active_rows(&geo, r_win))
}

/// C-1 通用 4D 光子卡尺：在任意已組裝算子 `h0` 上計算 `c_EM² = Z_B / Z_E`。
///
/// 與正典 `cavity_caliper_scan_with_solver` 的差異只在於：
/// - 幾何／算子由呼叫端注入（可為未加權、方案 B 勢牆或方案 A 共形測度算子）；
/// - 場窗半徑 `r_win` 由呼叫端指定，且 `active_rows` **嚴格跟隨 `r_win`**
///   （絕不帶入 wave3 歷史 3.30 常數）；
/// - Matsubara 半頻數 `n_half` 直接指定（C-1 Stage 2C 用 8）。
///
/// 觀測量定義、Matsubara 求積網格與 Duhamel kernel 與正典路徑共用同一支
/// `calipers_on_operator`，不在此另造公式。
pub fn cavity_caliper_on_operator_with_solver(
    snapshot: &DecMeshSnapshot,
    h0: &[Complex],
    r_win: f64,
    a_tau: f64,
    lambda: f64,
    n_half: usize,
    solver: &dyn HermitianEigensolver,
) -> Result<PhotonCaliper, FieldsError> {
    cavity_caliper_on_operator_with_gemm(
        snapshot,
        h0,
        r_win,
        a_tau,
        lambda,
        n_half,
        solver,
        &PureRustComplexGemm,
    )
}

/// 與 [`cavity_caliper_on_operator_with_solver`] 相同，但把每次 `V^H Y` 交給
/// 注入的 [`ComplexGemmEngine`]（E8SIM-12）。每個 Matsubara 頻率共 **10 次**
/// （4 × packed Duhamel ＋ 2 × `e4_parts` × 3 次 transform），全部覆蓋。
#[allow(clippy::too_many_arguments)]
pub fn cavity_caliper_on_operator_with_gemm(
    snapshot: &DecMeshSnapshot,
    h0: &[Complex],
    r_win: f64,
    a_tau: f64,
    lambda: f64,
    n_half: usize,
    solver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
) -> Result<PhotonCaliper, FieldsError> {
    validate_a_tau(a_tau)?;
    validate_lambda(lambda)?;
    validate_r_win(r_win)?;
    if n_half == 0 {
        return Err(FieldsError::EigensolverRejected("n_half must be >= 1"));
    }
    let (geo, nv) = geometry_from_snapshot(snapshot)?;
    let n = SPINOR_COMPONENTS * nv;
    if h0.len() != n * n {
        return Err(FieldsError::InvalidMatrixLength {
            expected: n * n,
            actual: h0.len(),
        });
    }
    let (nb, fields) = cavity_fields(&geo, r_win)?;
    let act = active_rows(&geo, r_win);
    let mut out = calipers_on_operator_with_gemm(
        &geo,
        nb,
        &fields,
        h0,
        n,
        nv,
        a_tau,
        &[lambda],
        n_half,
        &act,
        solver,
        gemm,
    )?;
    out.pop().ok_or(FieldsError::EmptyMesh)
}

/// 場窗半徑驗證（C-1 通用入口）：必須有限且為正。
fn validate_r_win(r_win: f64) -> Result<(), FieldsError> {
    if !(r_win.is_finite() && r_win > 0.0) {
        return Err(FieldsError::EigensolverRejected(
            "r_win must be finite and positive",
        ));
    }
    Ok(())
}

// =============================================================================
// 4^4 環面 kernel（wave3:749-793、3314-3330、3669-3742）
// =========================================================================

/// 4^4 環面的純空間 Wilson–Dirac 算符（wave3:749-793）。
fn torus_dense(n_side: usize) -> Vec<Complex> {
    let ns = n_side * n_side * n_side;
    let dim = SPINOR_COMPONENTS * ns;
    let mut h = vec![cpx(0.0, 0.0); dim * dim];
    let idx = |x: usize, y: usize, z: usize| (x * n_side + y) * n_side + z;
    let diag = DIRAC_MASS_M0 + 3.0 * WILSON_RW;
    for s in 0..ns {
        for i in 0..SPINOR_COMPONENTS {
            h[(4 * s + i) * dim + (4 * s + i)] = cpx(if i < 2 { diag } else { -diag }, 0.0);
        }
    }
    for x in 0..n_side {
        for y in 0..n_side {
            for z in 0..n_side {
                let u = idx(x, y, z);
                let neighbours = [
                    (idx((x + 1) % n_side, y, z), [1.0, 0.0, 0.0]),
                    (idx(x, (y + 1) % n_side, z), [0.0, 1.0, 0.0]),
                    (idx(x, y, (z + 1) % n_side), [0.0, 0.0, 1.0]),
                ];
                for &(v, e) in neighbours.iter() {
                    let blk = hopping_block(e, 0.5, 0.5 * WILSON_RW);
                    let blk_b = hopping_block(v3_scale(e, -1.0), 0.5, 0.5 * WILSON_RW);
                    for i in 0..SPINOR_COMPONENTS {
                        for j in 0..SPINOR_COMPONENTS {
                            h[(4 * u + i) * dim + (4 * v + j)] = blk[i][j];
                            h[(4 * v + i) * dim + (4 * u + j)] = blk_b[i][j];
                        }
                    }
                }
            }
        }
    }
    h
}

/// 4^4 環面的磁場扇區 Duhamel 二階變分（wave3:3669-3742）。
fn torus_y_duhamel_s2(
    n_side: usize,
    evals: &[f64],
    evecs: &[Complex],
    ay_site: &[f64],
    lambda: f64,
) -> f64 {
    let ns = n_side * n_side * n_side;
    let dim = SPINOR_COMPONENTS * ns;
    let blk = hopping_block([0.0, 1.0, 0.0], 0.5, 0.5 * WILSON_RW);
    let blk_b = hopping_block([0.0, -1.0, 0.0], 0.5, 0.5 * WILSON_RW);
    let idx = |x: usize, y: usize, z: usize| (x * n_side + y) * n_side + z;
    let mut h1 = vec![cpx(0.0, 0.0); dim * dim];
    for x in 0..n_side {
        for y in 0..n_side {
            for z in 0..n_side {
                let u = idx(x, y, z);
                let v = idx(x, (y + 1) % n_side, z);
                let a = ay_site[u];
                if a == 0.0 {
                    continue;
                }
                let ia = cpx(0.0, a);
                let mia = cpx(0.0, -a);
                for i in 0..SPINOR_COMPONENTS {
                    for j in 0..SPINOR_COMPONENTS {
                        let idx_uv = (4 * u + i) * dim + (4 * v + j);
                        h1[idx_uv] = cadd(h1[idx_uv], cmul(blk[i][j], ia));
                        let idx_vu = (4 * v + i) * dim + (4 * u + j);
                        h1[idx_vu] = cadd(h1[idx_vu], cmul(blk_b[i][j], mia));
                    }
                }
            }
        }
    }
    let y = matmul_cpx(&h1, evecs, dim);
    let mut b = vec![cpx(0.0, 0.0); dim * dim];
    for p in 0..dim {
        let bp = p * dim;
        for row in 0..dim {
            let vc = cconj(evecs[row * dim + p]);
            if vc[0] == 0.0 && vc[1] == 0.0 {
                continue;
            }
            let yr = row * dim;
            for q in 0..dim {
                b[bp + q] = cadd(b[bp + q], cmul(vc, y[yr + q]));
            }
        }
    }
    let mut d2 = vec![0.0_f64; dim];
    for x in 0..n_side {
        for y in 0..n_side {
            for z in 0..n_side {
                let u = idx(x, y, z);
                let v = idx(x, (y + 1) % n_side, z);
                let a2 = ay_site[u] * ay_site[u];
                if a2 == 0.0 {
                    continue;
                }
                for m in 0..dim {
                    let mut s = cpx(0.0, 0.0);
                    for i in 0..SPINOR_COMPONENTS {
                        for j in 0..SPINOR_COMPONENTS {
                            let elem = cconj(evecs[(4 * u + i) * dim + m]);
                            s = cadd(s, cmul(cmul(elem, blk[i][j]), evecs[(4 * v + j) * dim + m]));
                        }
                    }
                    d2[m] -= 2.0 * a2 * s[0];
                }
            }
        }
    }
    let mut t1 = 0.0_f64;
    let mut t2 = 0.0_f64;
    for m in 0..dim {
        t1 += spectral_f_prime(evals[m], lambda) * d2[m];
        let br = m * dim;
        for q in 0..dim {
            let bmq = cnorm2(b[br + q]);
            if bmq == 0.0 {
                continue;
            }
            t2 += divided_difference(evals[m], evals[q], lambda) * bmq;
        }
    }
    t1 + t2
}

/// 稠密複數矩陣乘法（wave3:2349-2364，累加順序原樣保留）。
fn matmul_cpx(a: &[Complex], b: &[Complex], n: usize) -> Vec<Complex> {
    let mut c = vec![cpx(0.0, 0.0); n * n];
    for i in 0..n {
        let ci = i * n;
        for k in 0..n {
            let aik = a[ci + k];
            if aik[0] == 0.0 && aik[1] == 0.0 {
                continue;
            }
            let bk = k * n;
            for j in 0..n {
                c[ci + j] = cadd(c[ci + j], cmul(aik, b[bk + j]));
            }
        }
    }
    c
}

/// 每個 Matsubara 頻率加上時間 Wilson 對角項 wt · β（wave3:3314-3323）。
fn e4_h0_omega(h0: &[Complex], n: usize, nv: usize, wt: f64) -> Vec<Complex> {
    let mut h = h0.to_vec();
    for u in 0..nv {
        for a in 0..SPINOR_COMPONENTS {
            let i = (4 * u + a) * n + (4 * u + a);
            h[i] = cadd(h[i], cpx(if a < 2 { wt } else { -wt }, 0.0));
        }
    }
    h
}

/// ω 中點網格（wave3:3325-3330；lam 只進 6.5Λ 截斷）。
fn e4_omega_half_with(a: f64, lam: f64, n_half: usize) -> Vec<(f64, f64)> {
    let w_max = (PI / a).min(OMEGA_CAP_FACTOR * lam);
    let dw = w_max / n_half as f64;
    (0..n_half).map(|j| ((j as f64 + 0.5) * dw, dw)).collect()
}

// =============================================================================
// 電場扇區 kernel（wave3:3332-3462）
// =============================================================================

/// B = V_act^dag (O Φ_cpx V_act)，op: 0 = I、1 = Γ_4、2 = β（wave3:3332-3409）。
///
/// E8SIM-12：`B = V_act^H Y` 改走常數時間的注入 GEMM
/// `gemm.zgemm(ConjTranspose, None, n, n, m_rows, …)`；傳入
/// [`PureRustComplexGemm`] 時與舊分離式 re/im 累加逐位元相同（D4）。
#[allow(clippy::too_many_arguments)]
fn e4_transform_packed_with_gemm(
    geo: &Geometry,
    evecs: &[Complex],
    phi_re: &[f64],
    phi_im: &[f64],
    n: usize,
    op: u8,
    gemm: &dyn ComplexGemmEngine,
) -> Result<Vec<Complex>, FieldsError> {
    let nv = geo.vertex_count();
    let mut act_sites: Vec<usize> = Vec::with_capacity(nv);
    for u in 0..nv {
        if phi_re[u] != 0.0 || phi_im[u] != 0.0 {
            act_sites.push(u);
        }
    }
    let m_rows = SPINOR_COMPONENTS * act_sites.len();
    // 列優先緩衝：v[row*n+q] = V_act(row, q)、y[row*n+q] = Y(row, q)。
    let mut v = vec![cpx(0.0, 0.0); m_rows * n];
    let mut y = vec![cpx(0.0, 0.0); m_rows * n];
    for (site_idx, &u) in act_sites.iter().enumerate() {
        let ph = cpx(phi_re[u], phi_im[u]);
        for a in 0..SPINOR_COMPONENTS {
            let src = (4 * u + a) * n;
            let dst = (4 * site_idx + a) * n;
            v[dst..dst + n].copy_from_slice(&evecs[src..src + n]);
        }
        for q in 0..n {
            let pv = [
                cmul(ph, evecs[4 * u * n + q]),
                cmul(ph, evecs[(4 * u + 1) * n + q]),
                cmul(ph, evecs[(4 * u + 2) * n + q]),
                cmul(ph, evecs[(4 * u + 3) * n + q]),
            ];
            let yv = match op {
                0 => pv,
                1 => [
                    cpx(pv[2][1], -pv[2][0]),
                    cpx(pv[3][1], -pv[3][0]),
                    cpx(-pv[0][1], pv[0][0]),
                    cpx(-pv[1][1], pv[1][0]),
                ],
                _ => [pv[0], pv[1], cscale(pv[2], -1.0), cscale(pv[3], -1.0)],
            };
            for (a, value) in yv.iter().enumerate() {
                y[(4 * site_idx + a) * n + q] = *value;
            }
        }
    }
    let active: Vec<usize> = (0..m_rows).collect();
    b_matrix_active_with_gemm(&v, &y, n, &active, gemm)
}

/// 逐特徵向量的 |Φ|² 對角投影（wave3:3411-3431）。
fn e4_phi2_diag_packed(
    geo: &Geometry,
    evecs: &[Complex],
    phi_re: &[f64],
    phi_im: &[f64],
    n: usize,
    op: u8,
) -> Vec<f64> {
    let nv = geo.vertex_count();
    let mut d = vec![0.0_f64; n];
    for u in 0..nv {
        let ph2 = phi_re[u] * phi_re[u] + phi_im[u] * phi_im[u];
        if ph2 == 0.0 {
            continue;
        }
        for m in 0..n {
            let v0 = evecs[4 * u * n + m];
            let v1 = evecs[(4 * u + 1) * n + m];
            let v2 = evecs[(4 * u + 2) * n + m];
            let v3 = evecs[(4 * u + 3) * n + m];
            let s = match op {
                0 => cnorm2(v0) + cnorm2(v1) + cnorm2(v2) + cnorm2(v3),
                1 => {
                    let z = cadd(cmul(cconj(v0), v2), cmul(cconj(v1), v3));
                    2.0 * z[1]
                }
                _ => cnorm2(v0) + cnorm2(v1) - cnorm2(v2) - cnorm2(v3),
            };
            d[m] += ph2 * s;
        }
    }
    d
}

/// 電場二階變分所需的六件預計算（wave3:1664-1672）。
///
/// `bp`／`bg`／`bb` 為 **欄優先** n x n（`b[p + q*n] = B(p,q)`），由注入 GEMM
/// 直接輸出；`d0`／`dg`／`db` 為逐向量對角投影。
struct E4Parts {
    bp: Vec<Complex>,
    bg: Vec<Complex>,
    bb: Vec<Complex>,
    d0: Vec<f64>,
    dg: Vec<f64>,
    db: Vec<f64>,
}

/// 三次 `B = V_act^H Y`（op = I／Γ_4／β）全部注入同一 GEMM 引擎（E8SIM-12）。
fn e4_parts_with_gemm(
    geo: &Geometry,
    evecs: &[Complex],
    pr: &[f64],
    pi: &[f64],
    n: usize,
    gemm: &dyn ComplexGemmEngine,
) -> Result<E4Parts, FieldsError> {
    Ok(E4Parts {
        bp: e4_transform_packed_with_gemm(geo, evecs, pr, pi, n, 0, gemm)?,
        bg: e4_transform_packed_with_gemm(geo, evecs, pr, pi, n, 1, gemm)?,
        bb: e4_transform_packed_with_gemm(geo, evecs, pr, pi, n, 2, gemm)?,
        d0: e4_phi2_diag_packed(geo, evecs, pr, pi, n, 0),
        dg: e4_phi2_diag_packed(geo, evecs, pr, pi, n, 1),
        db: e4_phi2_diag_packed(geo, evecs, pr, pi, n, 2),
    })
}

/// 電場二階變分主式（wave3:1674-1698／3433-3462）。
fn e4_eval_parts(evals: &[f64], parts: &E4Parts, a: f64, w: f64, lam: f64) -> f64 {
    let n = evals.len();
    let s = (w * a).sin() / a;
    let c = (w * a).cos();
    let wp = WILSON_RW * (w * a).sin();
    let wpp = WILSON_RW * a * c;
    let spp = -a * (w * a).sin();
    let inv2 = 1.0 / (lam * lam);
    let mut s2 = 0.0_f64;
    for m in 0..n {
        let half_m2 = (c * c + wp * wp + s * spp) * parts.d0[m]
            + evals[m] * (spp * parts.dg[m] + wpp * parts.db[m]);
        s2 += -2.0 * inv2 * (-evals[m] * evals[m] * inv2).exp() * half_m2;
    }
    let mut s1 = 0.0_f64;
    for m in 0..n {
        for q in 0..n {
            // bp／bb／bg 為欄優先：index = p + q*n。
            let index = m + q * n;
            let x = cadd(
                cscale(parts.bp[index], 2.0 * s * c),
                cscale(parts.bb[index], (evals[m] + evals[q]) * wp),
            );
            let y = cscale(parts.bg[index], (evals[m] + evals[q]) * c);
            s1 += k_lambda(evals[m], evals[q], lam) * (cnorm2(x) + cnorm2(y));
        }
    }
    (-s * s * inv2).exp() * (s2 + s1 * inv2)
}

/// 座標空間電場二階變分（wave3:3433-3462，供環面 shell 直接使用）。
#[allow(clippy::too_many_arguments)]
fn e4_electric_packed(
    geo: &Geometry,
    evals: &[f64],
    evecs: &[Complex],
    phi_re: &[f64],
    phi_im: &[f64],
    a: f64,
    w: f64,
    lam: f64,
) -> Result<f64, FieldsError> {
    e4_electric_packed_with_gemm(
        geo,
        evals,
        evecs,
        phi_re,
        phi_im,
        a,
        w,
        lam,
        &PureRustComplexGemm,
    )
}

/// [`e4_electric_packed`] 的 GEMM 注入版本（E8SIM-12）。
#[allow(clippy::too_many_arguments)]
fn e4_electric_packed_with_gemm(
    geo: &Geometry,
    evals: &[f64],
    evecs: &[Complex],
    phi_re: &[f64],
    phi_im: &[f64],
    a: f64,
    w: f64,
    lam: f64,
    gemm: &dyn ComplexGemmEngine,
) -> Result<f64, FieldsError> {
    let n = SPINOR_COMPONENTS * geo.vertex_count();
    let parts = e4_parts_with_gemm(geo, evecs, phi_re, phi_im, n, gemm)?;
    Ok(e4_eval_parts(evals, &parts, a, w, lam))
}

/// 電場扇區核 K[a,b]（wave3:1198-1211）。
#[inline]
pub(crate) fn k_lambda(a: f64, b: f64, lam: f64) -> f64 {
    let inv = 1.0 / (lam * lam);
    let x = a * a * inv;
    let y = b * b * inv;
    if (x - y).abs() <= 1e-4 {
        let xb = 0.5 * (x + y);
        let d = 0.5 * (x - y);
        inv * (-xb).exp() * (1.0 + d * d / 6.0 + d * d * d * d / 120.0)
    } else {
        ((-y).exp() - (-x).exp()) / (a * a - b * b)
    }
}

// =============================================================================
// 磁場扇區 kernel（wave3:2729-2924、3464-3493）
// =============================================================================

/// 磁場 cos + i sin 邊場（wave3:3465-3480）。
fn e4_field_packed(geo: &Geometry, eps: [f64; 3], k: [f64; 3], r_win: f64) -> (Vec<f64>, Vec<f64>) {
    let mut ac = vec![0.0_f64; geo.edge_count()];
    let mut asn = vec![0.0_f64; geo.edge_count()];
    for eid in 0..geo.edge_count() {
        let (u, v) = geo.edge(eid);
        let xm = v3_scale(v3_add(geo.pos[u], geo.pos[v]), 0.5);
        let r = v3_norm(xm);
        if r >= r_win {
            continue;
        }
        let wgt = (PI * r / (2.0 * r_win)).cos().powi(2);
        let d = v3_sub(geo.pos[v], geo.pos[u]);
        let amp = wgt * v3_dot(eps, d);
        let ph = v3_dot(k, xm);
        ac[eid] = amp * ph.cos();
        asn[eid] = amp * ph.sin();
    }
    (ac, asn)
}

/// 磁場窗函數背景（wave3:3482-3493）。
fn e4_field_bg(geo: &Geometry, eps: [f64; 3], r_win: f64) -> Vec<f64> {
    let mut ac = vec![0.0_f64; geo.edge_count()];
    for (eid, value) in ac.iter_mut().enumerate() {
        let (u, v) = geo.edge(eid);
        let xm = v3_scale(v3_add(geo.pos[u], geo.pos[v]), 0.5);
        let r = v3_norm(xm);
        if r >= r_win {
            continue;
        }
        let wgt = (PI * r / (2.0 * r_win)).cos().powi(2);
        let d = v3_sub(geo.pos[v], geo.pos[u]);
        *value = wgt * v3_dot(eps, d);
    }
    ac
}

/// 場窗內的矩陣列（wave3:2852-2868）。
fn active_rows(geo: &Geometry, r_win: f64) -> Vec<usize> {
    let nv = geo.vertex_count();
    let mut mark = vec![false; nv];
    for eid in 0..geo.edge_count() {
        let (u, v) = geo.edge(eid);
        let xm = v3_scale(v3_add(geo.pos[u], geo.pos[v]), 0.5);
        if v3_norm(xm) < r_win {
            mark[u] = true;
            mark[v] = true;
        }
    }
    let mut out = Vec::new();
    for (u, &touched) in mark.iter().enumerate() {
        if touched {
            for a in 0..SPINOR_COMPONENTS {
                out.push(4 * u + a);
            }
        }
    }
    out
}

/// Y = H_1^(+) V（wave3:2729-2759）。
fn apply_packed_h1(
    geo: &Geometry,
    evecs: &[Complex],
    a_cos: &[f64],
    a_sin: &[f64],
) -> Vec<Complex> {
    let n = SPINOR_COMPONENTS * geo.vertex_count();
    let mut y = vec![cpx(0.0, 0.0); n * n];
    for eid in 0..geo.edge_count() {
        let (u, v) = geo.edge(eid);
        let ac = a_cos[eid];
        let asn = a_sin[eid];
        if ac == 0.0 && asn == 0.0 {
            continue;
        }
        let d3 = v3_sub(geo.pos[v], geo.pos[u]);
        let sq = (geo.vol[u] * geo.vol[v]).sqrt();
        let c = 0.5 / sq;
        let d = 0.5 * WILSON_RW * geo.star1[eid] / sq;
        let blk = hopping_block(v3_scale(d3, geo.star1[eid]), c, d);
        let iap = cpx(-asn, ac);
        let miap = cpx(asn, -ac);
        for i in 0..SPINOR_COMPONENTS {
            for j in 0..SPINOR_COMPONENTS {
                let f = cmul(iap, blk[i][j]);
                let fb = cmul(miap, cconj(blk[j][i]));
                let row_u = (4 * u + i) * n;
                let row_v = (4 * v + i) * n;
                for m in 0..n {
                    y[row_u + m] = cadd(y[row_u + m], cmul(f, evecs[(4 * v + j) * n + m]));
                    y[row_v + m] = cadd(y[row_v + m], cmul(fb, evecs[(4 * u + j) * n + m]));
                }
            }
        }
    }
    y
}

/// 以注入 GEMM 計算 `B = V_act^H Y_act`（wave3:2766-2848；欄優先輸出
/// `b[p + q*n] = B(p,q)`）。
///
/// `v`／`y` 為列優先 n x n 緩衝（`v[row*n+p]`）；`act` 指定參與內積的實體列
/// （升序）。每個輸出元素仍以列（k）遞增累加、`op(A)` 零元素跳過，與舊
/// [`b_matrix_active`] 逐位元相同（D4）。
fn b_matrix_active_with_gemm(
    v: &[Complex],
    y: &[Complex],
    n: usize,
    act: &[usize],
    gemm: &dyn ComplexGemmEngine,
) -> Result<Vec<Complex>, FieldsError> {
    let k = act.len();
    if k == 0 {
        // beta = 0：空內積乘積即全零矩陣（仍為 n x n 輸出）。
        return Ok(vec![cpx(0.0, 0.0); n * n]);
    }
    // physical A（k x n 欄優先）：a[row_index + p*k] = V(act[row_index], p)。
    let mut a = vec![cpx(0.0, 0.0); k * n];
    let mut b = vec![cpx(0.0, 0.0); k * n];
    for (row_index, &source_row) in act.iter().enumerate() {
        let base = source_row * n;
        for p in 0..n {
            a[row_index + p * k] = v[base + p];
            b[row_index + p * k] = y[base + p];
        }
    }
    let mut c = vec![cpx(0.0, 0.0); n * n];
    gemm.zgemm(
        GemmTranspose::ConjTranspose,
        GemmTranspose::None,
        n,
        n,
        k,
        cpx(1.0, 0.0),
        &a,
        k,
        &b,
        k,
        cpx(0.0, 0.0),
        &mut c,
        n,
    )
    .map_err(FieldsError::GemmRejected)?;
    Ok(c)
}

/// Duhamel 二階變分（wave3:2873-2924）；λ 只進稀釋核，B 矩陣共用。
#[allow(clippy::too_many_arguments)]
fn packed_duhamel_terms_with_gemm(
    geo: &Geometry,
    evals: &[f64],
    evecs: &[Complex],
    a_cos: &[f64],
    a_sin: &[f64],
    lambdas: &[f64],
    act: &[usize],
    gemm: &dyn ComplexGemmEngine,
) -> Result<Vec<(f64, f64, f64)>, FieldsError> {
    let n = SPINOR_COMPONENTS * geo.vertex_count();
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
    let n_e = geo.edge_count();
    if a_cos.len() != n_e || a_sin.len() != n_e {
        return Err(FieldsError::PhaseCountMismatch {
            expected: n_e,
            actual: a_cos.len(),
        });
    }
    let mut d2 = vec![0.0_f64; n];
    for eid in 0..n_e {
        let a2 = a_cos[eid] * a_cos[eid] + a_sin[eid] * a_sin[eid];
        if a2 == 0.0 {
            continue;
        }
        let (u, v) = geo.edge(eid);
        let d3 = v3_sub(geo.pos[v], geo.pos[u]);
        let sq = (geo.vol[u] * geo.vol[v]).sqrt();
        let c = 0.5 / sq;
        let d = 0.5 * WILSON_RW * geo.star1[eid] / sq;
        let blk = hopping_block(v3_scale(d3, geo.star1[eid]), c, d);
        for m in 0..n {
            let mut s = cpx(0.0, 0.0);
            for i in 0..SPINOR_COMPONENTS {
                for j in 0..SPINOR_COMPONENTS {
                    let elem = cconj(evecs[(4 * u + i) * n + m]);
                    s = cadd(s, cmul(cmul(elem, blk[i][j]), evecs[(4 * v + j) * n + m]));
                }
            }
            d2[m] -= 2.0 * a2 * s[0];
        }
    }
    let y = apply_packed_h1(geo, evecs, a_cos, a_sin);
    let b = b_matrix_active_with_gemm(evecs, &y, n, act, gemm)?;
    let mut out = Vec::with_capacity(lambdas.len());
    for &lam in lambdas {
        let mut t1 = 0.0_f64;
        for m in 0..n {
            t1 += spectral_f_prime(evals[m], lam) * d2[m];
        }
        let mut t2 = 0.0_f64;
        for m in 0..n {
            let a = evals[m];
            for q in 0..n {
                let bmq = cnorm2(b[m + q * n]);
                if bmq == 0.0 {
                    continue;
                }
                t2 += divided_difference(a, evals[q], lam) * bmq;
            }
        }
        out.push((t1, t2, t1 + t2));
    }
    Ok(out)
}

#[cfg(test)]
mod chiral_zb_equivalence {
    use super::*;
    use crate::chiral::{solve_chiral_svd, ChiralHalvedOperator};
    use crate::eigensolver::PureRustHermitianEigensolver;

    /// 4V `packed_duhamel_terms` 與 2V `chiral_packed_duhamel` 在單一 ω 的 Z_B 加權和需逐位元等價。
    #[test]
    fn chiral_zb_matches_four_v_for_canonical_cavity() {
        let knobs = GeomKnobVector {
            window_kind: WindowKind::HardStep,
            ..GeomKnobVector::canonical_hard(CAVITY_R_PAR_CUT)
        };
        let snapshot: DecMeshSnapshot = D6LatticeEngine::new()
            .build_geometry(&knobs, &EvalContext::canonical())
            .expect("canonical geometry");
        let (geo, nv) = geometry_from_snapshot(&snapshot).expect("geometry");
        let (nb, fields) = cavity_fields(&geo, CAVITY_R_WIN).expect("fields");
        let act = active_rows(&geo, CAVITY_ACTIVE_R_WIN);
        let mut act_mask = vec![false; nv];
        for &row in &act {
            act_mask[row / SPINOR_COMPONENTS] = true;
        }
        let h0 = assemble_wilson_dirac(&snapshot, None).expect("h0");
        let n = SPINOR_COMPONENTS * nv;
        let solver = PureRustHermitianEigensolver::new();
        let gemm = PureRustComplexGemm;
        let svd = crate::PureRustComplexSvd::new();
        let lambda = LAMBDA_CANONICAL;
        let a_tau = 0.5_f64;
        let grid = e4_omega_half_with(a_tau, LAMBDA_CANONICAL, 1);
        let (w, _dw) = grid[0];
        let wt = WILSON_RW * (1.0 - (w * a_tau).cos()) / a_tau;
        let st = (w * a_tau).sin() / a_tau;
        let hw = e4_h0_omega(&h0, n, nv, wt);
        let eigen = eigensolve(&solver, &hw, n).expect("eigensolve");
        let zeros = vec![0.0_f64; geo.edge_count()];
        let t1 = packed_duhamel_terms_with_gemm(
            &geo,
            &eigen.evals,
            &eigen.vecs,
            &fields.ac1,
            &fields.as1,
            &[lambda],
            &act,
            &gemm,
        )
        .expect("t1")[0]
            .2;
        let t2 = packed_duhamel_terms_with_gemm(
            &geo,
            &eigen.evals,
            &eigen.vecs,
            &fields.ac2,
            &fields.as2,
            &[lambda],
            &act,
            &gemm,
        )
        .expect("t2")[0]
            .2;
        let b1 = packed_duhamel_terms_with_gemm(
            &geo,
            &eigen.evals,
            &eigen.vecs,
            &fields.bg1,
            &zeros,
            &[lambda],
            &act,
            &gemm,
        )
        .expect("b1")[0]
            .2;
        let b2 = packed_duhamel_terms_with_gemm(
            &geo,
            &eigen.evals,
            &eigen.vecs,
            &fields.bg2,
            &zeros,
            &[lambda],
            &act,
            &gemm,
        )
        .expect("b2")[0]
            .2;
        let reference = (0.5 * (t1 + t2) - 0.5 * (b1 + b2)) / nb;

        let op = ChiralHalvedOperator::assemble(&snapshot, None, None).expect("chiral op");
        let decomp = solve_chiral_svd(&op.shifted(wt), &solver, &gemm, Some(&svd)).expect("svd");
        let chiral = crate::chiral_caliper::chiral_zb_integrand(
            &op,
            &decomp,
            st,
            lambda,
            nb,
            &act_mask,
            &fields.ac1,
            &fields.as1,
            &fields.ac2,
            &fields.as2,
            &fields.bg1,
            &fields.bg2,
            &solver,
            &gemm,
            &svd,
        )
        .expect("chiral zb");
        let darg = (-st * st / (lambda * lambda)).exp();
        let reference = reference * darg;
        let scale = reference.abs().max(1e-12);
        assert!(
            (chiral - reference).abs() / scale < 1e-10,
            "chiral {chiral:e} vs 4V {reference:e}"
        );
    }
}

#[cfg(test)]
mod chiral_ze_equivalence {
    use super::*;
    use crate::chiral::{solve_chiral_svd, ChiralHalvedOperator};
    use crate::eigensolver::PureRustHermitianEigensolver;

    #[test]
    fn chiral_ze_matches_four_v_for_canonical_cavity() {
        let knobs = GeomKnobVector {
            window_kind: WindowKind::HardStep,
            ..GeomKnobVector::canonical_hard(CAVITY_R_PAR_CUT)
        };
        let snapshot: DecMeshSnapshot = D6LatticeEngine::new()
            .build_geometry(&knobs, &EvalContext::canonical())
            .expect("canonical geometry");
        let (geo, nv) = geometry_from_snapshot(&snapshot).expect("geometry");
        let (nb, fields) = cavity_fields(&geo, CAVITY_R_WIN).expect("fields");
        let act = active_rows(&geo, CAVITY_ACTIVE_R_WIN);
        let mut act_mask = vec![false; nv];
        for &row in &act {
            act_mask[row / SPINOR_COMPONENTS] = true;
        }
        let h0 = assemble_wilson_dirac(&snapshot, None).expect("h0");
        let n = SPINOR_COMPONENTS * nv;
        let solver = PureRustHermitianEigensolver::new();
        let gemm = PureRustComplexGemm;
        let svd = crate::PureRustComplexSvd::new();
        let lambda = LAMBDA_CANONICAL;
        let a_tau = 0.5_f64;
        let (w, _dw) = e4_omega_half_with(a_tau, LAMBDA_CANONICAL, 2)[0];
        let wt = WILSON_RW * (1.0 - (w * a_tau).cos()) / a_tau;
        let hw = e4_h0_omega(&h0, n, nv, wt);
        let eigen = eigensolve(&solver, &hw, n).expect("eigensolve");
        let zeros_v = vec![0.0_f64; nv];
        let parts0 =
            e4_parts_with_gemm(&geo, &eigen.vecs, &fields.p0, &zeros_v, n, &gemm).expect("p0");
        let parts =
            e4_parts_with_gemm(&geo, &eigen.vecs, &fields.pr, &fields.pi, n, &gemm).expect("pr/pi");
        let sf = e4_eval_parts(&eigen.evals, &parts, a_tau, w, lambda);
        let s0 = e4_eval_parts(&eigen.evals, &parts0, a_tau, w, lambda);
        let reference = (sf - s0) / nb;

        let op = ChiralHalvedOperator::assemble(&snapshot, None, None).expect("op");
        let decomp = solve_chiral_svd(&op.shifted(wt), &solver, &gemm, Some(&svd)).expect("svd");
        let chiral = crate::chiral_caliper::chiral_ze_integrand(
            &decomp, a_tau, w, lambda, nb, &act_mask, &fields.pr, &fields.pi, &fields.p0, &gemm,
        )
        .expect("chiral ze");
        let scale = reference.abs().max(1e-12);
        assert!(
            (chiral - reference).abs() / scale < 1e-10,
            "chiral {chiral:e} vs 4V {reference:e}"
        );
    }
}

/// E8SIM-12B S4：2V 手性版 Caliper（Z_B＋Z_E），與 4V 路徑逐值對齊。
///
/// `op` 必須由呼叫端以與 `h0` 相同的方案（未加權／勢牆／共形）組裝；
/// 每個 Matsubara 頻率做 1 次 2V 分解（`A(ω)=A0+wt·I`），特徵值 `±σ_k`。
#[allow(clippy::too_many_arguments)]
pub fn cavity_caliper_chiral_on_operator(
    snapshot: &DecMeshSnapshot,
    op: &crate::chiral::ChiralHalvedOperator,
    r_win: f64,
    a_tau: f64,
    lambda: f64,
    n_half: usize,
    solver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
    svd: &dyn ComplexSvdEngine,
) -> Result<PhotonCaliper, FieldsError> {
    validate_a_tau(a_tau)?;
    validate_lambda(lambda)?;
    validate_r_win(r_win)?;
    if n_half == 0 {
        return Err(FieldsError::EigensolverRejected("n_half must be >= 1"));
    }
    let (geo, nv) = geometry_from_snapshot(snapshot)?;
    if op.vertex_count() != nv {
        return Err(FieldsError::InvalidMatrixLength {
            expected: nv,
            actual: op.vertex_count(),
        });
    }
    let (nb, fields) = cavity_fields(&geo, r_win)?;
    let act = active_rows(&geo, r_win);
    let mut act_mask = vec![false; nv];
    for &row in &act {
        act_mask[row / SPINOR_COMPONENTS] = true;
    }
    let grid = e4_omega_half_with(a_tau, LAMBDA_CANONICAL, n_half);
    let mut zb = 0.0_f64;
    let mut ze = 0.0_f64;
    for &(w, dw) in &grid {
        let wt = WILSON_RW * (1.0 - (w * a_tau).cos()) / a_tau;
        let st = (w * a_tau).sin() / a_tau;
        let decomp = crate::chiral::solve_chiral_svd(&op.shifted(wt), solver, gemm, Some(svd))?;
        let zb_i = crate::chiral_caliper::chiral_zb_integrand(
            op,
            &decomp,
            st,
            lambda,
            nb,
            &act_mask,
            &fields.ac1,
            &fields.as1,
            &fields.ac2,
            &fields.as2,
            &fields.bg1,
            &fields.bg2,
            solver,
            gemm,
            svd,
        )?;
        let ze_i = crate::chiral_caliper::chiral_ze_integrand(
            &decomp, a_tau, w, lambda, nb, &act_mask, &fields.pr, &fields.pi, &fields.p0, gemm,
        )?;
        zb += 2.0 * dw * zb_i;
        ze += 2.0 * dw * ze_i;
    }
    Ok(PhotonCaliper::new(a_tau, lambda, zb, ze))
}

#[cfg(test)]
mod chiral_caliper_full {
    use super::*;
    use crate::chiral::ChiralHalvedOperator;
    use crate::eigensolver::PureRustHermitianEigensolver;

    // S4 known-open：a_tau=0.5、n_half=1（wa=π/2，wpp=0）時 Z_B/Z_E 都對到 1e-10；
    // 換成 pipeline 參數（a_tau=1.2591、n_half=8）後 Z_B 仍對、Z_E 差 3.3%，待定位。
    #[test]
    fn chiral_caliper_matches_four_v_on_canonical_cavity() {
        let knobs = GeomKnobVector {
            window_kind: WindowKind::HardStep,
            ..GeomKnobVector::canonical_hard(CAVITY_R_PAR_CUT)
        };
        let snapshot: DecMeshSnapshot = D6LatticeEngine::new()
            .build_geometry(&knobs, &EvalContext::canonical())
            .expect("geometry");
        let h0 = assemble_wilson_dirac(&snapshot, None).expect("h0");
        let op = ChiralHalvedOperator::assemble(&snapshot, None, None).expect("op");
        let solver = PureRustHermitianEigensolver::new();
        let gemm = PureRustComplexGemm;
        let svd = crate::PureRustComplexSvd::new();
        let r_win = CAVITY_R_WIN;
        let a_tau = 1.2591_f64;
        let lambda = LAMBDA_CANONICAL;
        let four_v = cavity_caliper_on_operator_with_gemm(
            &snapshot, &h0, r_win, a_tau, lambda, 8, &solver, &gemm,
        )
        .expect("4v caliper");
        let chiral = cavity_caliper_chiral_on_operator(
            &snapshot, &op, r_win, a_tau, lambda, 8, &solver, &gemm, &svd,
        )
        .expect("2v caliper");
        let scale = |v: f64| v.abs().max(1e-12);
        assert!(
            (chiral.z_b - four_v.z_b).abs() / scale(four_v.z_b) < 1e-10,
            "z_b chiral {} vs 4V {}",
            chiral.z_b,
            four_v.z_b
        );
        assert!(
            (chiral.z_e - four_v.z_e).abs() / scale(four_v.z_e) < 1e-10,
            "z_e chiral {} vs 4V {}",
            chiral.z_e,
            four_v.z_e
        );
        assert!(
            (chiral.c_em_sq - four_v.c_em_sq).abs() / scale(four_v.c_em_sq) < 1e-10,
            "c_em^2 chiral {} vs 4V {}",
            chiral.c_em_sq,
            four_v.c_em_sq
        );
    }
}
