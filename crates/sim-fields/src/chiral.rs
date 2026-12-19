//! E8SIM-12B：Wilson–Dirac 手性維度減半（4V x 4V -> 2V x 2V）算子拆解。
//!
//! 精確代數（零近似）：標準 Dirac 表示下 H_W = [[W ox I2, K], [K^H, -W]]
//! （beta = diag(1,1,-1,-1)、alpha_k = [[0, sigma_k], [sigma_k, 0]]），以
//! U_Sigma = 1/sqrt(2) [[I, I], [iI, -iI]] 變換後：
//!
//! ```text
//! U_Sigma^H H_W U_Sigma = [[0, A^H], [A, 0]],  A = W ox I2 + i K (2V x 2V)
//! ```
//!
//! 因此 3D 譜作用量跡、4D 卡尺（H_4 = H_sp + w~ Gamma_4 的 2x2 旋轉塊）與 Duhamel
//! 都可只在 2V x 2V 上完成。本模組直接自 DecMeshSnapshot 組裝 2V 的 A，全程不配置、
//! 不建構任何 4V x 4V 矩陣（4V 僅出現在測試作為黃金參考）。
//!
//! Sigma/Gamma_4 符號約定（重要）：photon.rs 的 4D 時間算子使用
//! Gamma_4 = [[0, -iI], [iI, 0]]（e4_transform_packed 的 op = 1），本模組一律採此
//! 約定（它是 U_Sigma 對角化的本徵基底）。以碼內 alpha_entry 的順序算出的
//! alpha_1 alpha_2 alpha_3 beta = [[0, +iI], [-iI, 0]] = -Gamma_4；兩者都與所有
//! alpha_k / beta 反對易，物理等價（僅交換手性標籤），數值鎖見 tests/chiral_halving.rs。
//!
//! 雙軌護欄：CHIRAL_GRAM_NORM_THRESHOLD = 25.0（以 ||A||_inf 判斷）。
//! - ||A||_inf <= 25：Gram 路徑 G = A^H A（8x 維度減半）-> U = A V Sigma^{-1}；
//!   若出現 sigma_k < 1e-12 自動回退直接 SVD。
//! - ||A||_inf > 25：走注入的 ComplexSvdEngine（Accelerate zgesdd$NEWLAPACK）直接
//!   2V x 2V SVD，不平方條件數（4x 維度減半）。
//!
//! 為了讓 "直接組 2V" 與 "4V 黃金參考切塊" 逐位元一致，2x2 子塊以與
//! dirac.rs::hopping_block 完全相同的實數 alpha 累加順序與複數乘加順序填充；
//! 本模組從不解引用任何 4V 緩衝。
//!
//! Zone A 契約：零外部依賴、零 unsafe、零輸出語句；所有引擎一律以 &dyn 注入
//! （HermitianEigensolver / ComplexGemmEngine / ComplexSvdEngine）。

use std::sync::atomic::{AtomicU64, Ordering};

use sim_core::io::MeshView;
use sim_core::traits::{
    ComplexGemmEngine, ComplexSvd, ComplexSvdEngine, GemmTranspose, HermitianEigensolver,
    SvdDescriptor,
};
use sim_geom::DecMeshSnapshot;

use crate::dirac::{
    alpha_entry, beta_entry, cadd, cmul, cpx, cscale, divided_difference, scheme_a_diagonal_mass,
    spectral_f_prime, validate_face_edge_references, Complex, DIRAC_MASS_M0, WILSON_RW,
};
use crate::eigensolver::PureRustHermitianEigensolver;
use crate::gates::{m_gamma_from_duhamel, G5Measurement};
use crate::links::pure_gauge_phases;
use crate::FieldsError;

/// 雙軌護欄門檻：以 ||A||_inf（最大列絕對和）快速判斷是否走 Gram 路徑。
///
/// A^H A 會把條件數平方；剛性方案 B（高 kappa_perp、V_max = 100）的 A 範數
/// 可達數十，此時必須走直接 SVD 才不會污染 m_gamma。
pub const CHIRAL_GRAM_NORM_THRESHOLD: f64 = 25.0;

/// Gram 路徑的奇異值下限：低於此值時 A V Sigma^{-1} 的 U 不可靠，自動回退 SVD。
pub const CHIRAL_TINY_SINGULAR_VALUE: f64 = 1.0e-12;

/// 手性自旋分量數（每個頂點 2 個）。
pub const CHIRAL_SPINOR_COMPONENTS: usize = 2;

/// 手性減半的求解路徑（供差分審計與統計計數）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChiralPath {
    /// Gram 路徑：G = A^H A + 厄米特徵解 + U = A V Sigma^{-1}。
    Gram,
    /// 直接 SVD 路徑：2V x 2V ComplexSvdEngine（不平方條件數）。
    DirectSvd,
}

/// 手性路徑計數器（統計結構；供 pipeline 與審計記錄實際走哪條路）。
#[derive(Debug, Default)]
pub struct ChiralPathCounters {
    gram: AtomicU64,
    svd: AtomicU64,
}

impl ChiralPathCounters {
    /// 建立全零計數器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 記錄一次路徑選擇。
    pub fn record(&self, path: ChiralPath) {
        match path {
            ChiralPath::Gram => self.gram.fetch_add(1, Ordering::Relaxed),
            ChiralPath::DirectSvd => self.svd.fetch_add(1, Ordering::Relaxed),
        };
    }

    /// Gram 路徑次數。
    pub fn gram(&self) -> u64 {
        self.gram.load(Ordering::Relaxed)
    }

    /// 直接 SVD 路徑次數。
    pub fn svd(&self) -> u64 {
        self.svd.load(Ordering::Relaxed)
    }

    /// 總次數。
    pub fn total(&self) -> u64 {
        self.gram() + self.svd()
    }
}

/// 依 ||A||_inf 選擇路徑（門檻常數的單一映射點）。
pub fn select_chiral_path(norm_inf: f64) -> ChiralPath {
    if norm_inf <= CHIRAL_GRAM_NORM_THRESHOLD {
        ChiralPath::Gram
    } else {
        ChiralPath::DirectSvd
    }
}

/// 邊幾何摘要（2V 迭代用；組裝時保存，避免 G5 再握有 snapshot）。
#[derive(Debug, Clone)]
pub(crate) struct ChiralEdgeTable {
    pub(crate) vertex_count: usize,
    pub(crate) edge_u: Vec<usize>,
    pub(crate) edge_v: Vec<usize>,
    pub(crate) star0: Vec<f64>,
    pub(crate) star1: Vec<f64>,
    pub(crate) coords: Vec<[f64; 3]>,
}

impl ChiralEdgeTable {
    fn from_view(view: &MeshView<'_>) -> Self {
        let nv = view.star0.len();
        let ne = view.star1.len();
        let mut edge_u = Vec::with_capacity(ne);
        let mut edge_v = Vec::with_capacity(ne);
        for eid in 0..ne {
            edge_u.push(view.edge_u[eid] as usize);
            edge_v.push(view.edge_v[eid] as usize);
        }
        Self {
            vertex_count: nv,
            edge_u,
            edge_v,
            star0: view.star0.to_vec(),
            star1: view.star1.to_vec(),
            coords: view.coords_par.to_vec(),
        }
    }
}

/// 手性減半算子 A = W ox I2 + iK（2V x 2V，列優先交錯複數緩衝）。
///
/// 索引約定：2V 索引 p = 2 u + a 對應頂點 u 與手性自旋分量 a in {0, 1}。
/// 矩陣元素 (row, col) 位於 a[row * n2 + col]（列優先；與 sim-core 的
/// HermitianEigensolver 輸入佈局同序）。
#[derive(Debug, Clone)]
pub struct ChiralHalvedOperator {
    a: Vec<Complex>,
    n2: usize,
    nv: usize,
    norm_inf: f64,
    edges: ChiralEdgeTable,
}

impl ChiralHalvedOperator {
    /// 自 snapshot + 方案 B 勢牆（None 等價未加權）直接組裝 2V x 2V 的 A。
    ///
    /// 與 assemble_wilson_dirac_with_wall 語意相同：phases\[e] 為邊 e 的實數
    /// U(1) 連桿角；wall\[u] 為方案 B 逐頂點勢牆 V_perp(u)。
    // Lean4-Anchor: E8Simulator.ChiralHalving.u_sigma_unitary_scaled
    pub fn assemble(
        snapshot: &DecMeshSnapshot,
        phases: Option<&[f64]>,
        wall: Option<&[f64]>,
    ) -> Result<Self, FieldsError> {
        validate_face_edge_references(snapshot)?;
        let view = snapshot.as_view();
        let masses = wall_masses(&view, &snapshot.diag_sum, wall)?;
        Self::assemble_with_masses(&view, &masses, phases)
    }

    /// MeshView 版本（供只持有 SoA 視圖的呼叫端；diag_sum 由呼叫端傳入）。
    // Lean4-Anchor: E8Simulator.ChiralHalving.chiral_block_offdiag
    pub fn assemble_view(
        view: &MeshView<'_>,
        diag_sum: &[f64],
        phases: Option<&[f64]>,
        wall: Option<&[f64]>,
    ) -> Result<Self, FieldsError> {
        let masses = wall_masses(view, diag_sum, wall)?;
        Self::assemble_with_masses(view, &masses, phases)
    }

    /// 方案 A（共形測度加權對照路徑）版本：對角改吃 diag_sum_weighted 的夾緊公式。
    // Lean4-Anchor: E8Simulator.ChiralHalving.chiral_sq_block_diag
    pub fn assemble_scheme_a(
        snapshot: &DecMeshSnapshot,
        phases: Option<&[f64]>,
    ) -> Result<Self, FieldsError> {
        validate_face_edge_references(snapshot)?;
        let view = snapshot.as_view();
        let masses = scheme_a_masses(&view, &snapshot.diag_sum_weighted)?;
        Self::assemble_with_masses(&view, &masses, phases)
    }

    fn assemble_with_masses(
        view: &MeshView<'_>,
        masses: &[f64],
        phases: Option<&[f64]>,
    ) -> Result<Self, FieldsError> {
        let nv = view.star0.len();
        if nv == 0 {
            return Err(FieldsError::EmptyMesh);
        }
        if masses.len() != nv {
            return Err(FieldsError::DiagSumLengthMismatch {
                expected: nv,
                actual: masses.len(),
            });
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

        let n2 = CHIRAL_SPINOR_COMPONENTS * nv;
        let mut a = vec![cpx(0.0, 0.0); n2 * n2];

        // (1) 對角：A[u,u] = diag_mass(u) * I2（對角為 W ox I2 的質量項）。
        for u in 0..nv {
            if !(view.star0[u] > 0.0 && view.star0[u].is_finite()) {
                return Err(FieldsError::NonPositiveStar { index: u });
            }
            for comp in 0..CHIRAL_SPINOR_COMPONENTS {
                let idx = 2 * u + comp;
                a[idx * n2 + idx] = cpx(masses[u], 0.0);
            }
        }

        // (2) 每條邊的 2x2 子塊：A_uv = e^{i theta}(c E - d I)、A_vu = e^{-i theta}(-c E - d I)。
        //     以與 dirac.rs::hopping_block 相同的運算順序填充（逐位元對齊 4V 參考）。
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
            let e_uv = [
                d3[0] * view.star1[eid],
                d3[1] * view.star1[eid],
                d3[2] * view.star1[eid],
            ];
            let e_vu = [-e_uv[0], -e_uv[1], -e_uv[2]];
            let (blk_uu_f, blk_ul_f) = spinor_upper_blocks(e_uv, c, d);
            let (blk_uu_b, blk_ul_b) = spinor_upper_blocks(e_vu, c, d);
            let (cu, ci) = match phases {
                Some(p) => (p[eid].cos(), p[eid].sin()),
                None => (1.0, 0.0),
            };
            let uu = cpx(cu, ci);
            let uuc = cpx(cu, -ci);
            for aa in 0..CHIRAL_SPINOR_COMPONENTS {
                for bb in 0..CHIRAL_SPINOR_COMPONENTS {
                    let h_uu_f = cmul(blk_uu_f[aa][bb], uu);
                    let h_ul_f = cmul(blk_ul_f[aa][bb], uu);
                    a[(2 * u + aa) * n2 + (2 * v + bb)] = cadd(h_uu_f, imag_times(h_ul_f));
                    let h_uu_b = cmul(blk_uu_b[aa][bb], uuc);
                    let h_ul_b = cmul(blk_ul_b[aa][bb], uuc);
                    a[(2 * v + aa) * n2 + (2 * u + bb)] = cadd(h_uu_b, imag_times(h_ul_b));
                }
            }
        }

        let mut norm_inf = 0.0_f64;
        for row in 0..n2 {
            let mut sum = 0.0_f64;
            for col in 0..n2 {
                let value = a[row * n2 + col];
                if !value[0].is_finite() || !value[1].is_finite() {
                    return Err(FieldsError::NonFiniteMatrixEntry);
                }
                sum += (value[0] * value[0] + value[1] * value[1]).sqrt();
            }
            if sum > norm_inf {
                norm_inf = sum;
            }
        }
        Ok(Self {
            a,
            n2,
            nv,
            norm_inf,
            edges: ChiralEdgeTable::from_view(view),
        })
    }

    /// 2V 維度。
    pub fn dimension(&self) -> usize {
        self.n2
    }

    /// 頂點數 V。
    pub fn vertex_count(&self) -> usize {
        self.nv
    }

    /// ||A||_inf = max_i sum_j |A_ij|。
    pub fn infinity_norm(&self) -> f64 {
        self.norm_inf
    }

    /// A 的列優先交錯複數緩衝。
    pub fn matrix(&self) -> &[Complex] {
        &self.a
    }

    /// 依 ||A||_inf 自動選擇的求解路徑。
    pub fn path(&self) -> ChiralPath {
        select_chiral_path(self.norm_inf)
    }

    /// 回傳 A + shift*I（卡尺的 4D 算子 A(w~) = A + w~ I；Gram/SVD 皆可重算）。
    pub fn shifted(&self, shift: f64) -> Self {
        let mut a = self.a.clone();
        for idx in 0..self.n2 {
            let diag = a[idx * self.n2 + idx];
            a[idx * self.n2 + idx] = cpx(diag[0] + shift, diag[1]);
        }
        let mut norm_inf = 0.0_f64;
        for row in 0..self.n2 {
            let mut sum = 0.0_f64;
            for col in 0..self.n2 {
                let value = a[row * self.n2 + col];
                sum += (value[0] * value[0] + value[1] * value[1]).sqrt();
            }
            if sum > norm_inf {
                norm_inf = sum;
            }
        }
        Self {
            a,
            n2: self.n2,
            nv: self.nv,
            norm_inf,
            edges: self.edges.clone(),
        }
    }

    pub(crate) fn edges(&self) -> &ChiralEdgeTable {
        &self.edges
    }
}

/// 逐頂點對角質量（未加權／方案 B 勢牆）：m0 + r_W diag_sum/(2 star0) + V_perp。
fn wall_masses(
    view: &MeshView<'_>,
    diag_sum: &[f64],
    wall: Option<&[f64]>,
) -> Result<Vec<f64>, FieldsError> {
    let nv = view.star0.len();
    if diag_sum.len() != nv {
        return Err(FieldsError::DiagSumLengthMismatch {
            expected: nv,
            actual: diag_sum.len(),
        });
    }
    for (vertex, &value) in diag_sum.iter().enumerate() {
        if !value.is_finite() {
            return Err(FieldsError::NonFiniteDiagSum { vertex });
        }
    }
    if let Some(values) = wall {
        if values.len() != nv {
            return Err(FieldsError::WallLengthMismatch {
                expected: nv,
                actual: values.len(),
            });
        }
        for (vertex, &value) in values.iter().enumerate() {
            if !value.is_finite() {
                return Err(FieldsError::NonFiniteWallPotential { vertex });
            }
        }
    }
    let mut masses = Vec::with_capacity(nv);
    for u in 0..nv {
        let base = DIRAC_MASS_M0 + 0.5 * WILSON_RW * diag_sum[u] / view.star0[u];
        let value = match wall {
            Some(values) => base + values[u],
            None => base,
        };
        masses.push(value);
    }
    Ok(masses)
}

/// 逐頂點對角質量（方案 A 共形測度加權，TA 定案夾緊公式）。
fn scheme_a_masses(
    view: &MeshView<'_>,
    diag_sum_weighted: &[f64],
) -> Result<Vec<f64>, FieldsError> {
    let nv = view.star0.len();
    if view.window_weight.len() != nv {
        return Err(FieldsError::WindowWeightLengthMismatch {
            expected: nv,
            actual: view.window_weight.len(),
        });
    }
    if diag_sum_weighted.len() != nv {
        return Err(FieldsError::WeightedDiagSumLengthMismatch {
            expected: nv,
            actual: diag_sum_weighted.len(),
        });
    }
    let mut masses = Vec::with_capacity(nv);
    for u in 0..nv {
        if !diag_sum_weighted[u].is_finite() {
            return Err(FieldsError::NonFiniteWeightedDiagSum { vertex: u });
        }
        if !view.window_weight[u].is_finite() {
            return Err(FieldsError::NonFiniteWindowWeight { vertex: u });
        }
        let value =
            scheme_a_diagonal_mass(view.window_weight[u], view.star0[u], diag_sum_weighted[u]);
        if !value.is_finite() {
            return Err(FieldsError::NonFiniteDiagMass { vertex: u });
        }
        masses.push(value);
    }
    Ok(masses)
}

/// 4V hopping_block 的上左／上右 spinor 2x2 子塊（逐位元對齊版）。
///
/// 上左 block 只含 -d beta（beta 上 2x2 = +I）；上右 block 只含 -i c (e . alpha)。
/// 運算順序與 dirac.rs::hopping_block 完全相同（含零元素跳過與 cadd 順序）。
fn spinor_upper_blocks(e: [f64; 3], c: f64, d: f64) -> ([[Complex; 2]; 2], [[Complex; 2]; 2]) {
    let mut blk_uu = [[cpx(0.0, 0.0); 2]; 2];
    let mut blk_ul = [[cpx(0.0, 0.0); 2]; 2];
    for aa in 0..CHIRAL_SPINOR_COMPONENTS {
        for bb in 0..CHIRAL_SPINOR_COMPONENTS {
            // 上左：kin 恆為 (0, -0.0)（alpha 上左 block 為零），wil = -d beta(aa,bb)。
            let kin_uu = cpx(0.0 * c, -0.0 * c);
            let wil_uu = cscale(beta_entry(aa, bb), -d);
            blk_uu[aa][bb] = cadd(kin_uu, wil_uu);
            // 上右：wil = -d beta(aa, bb+2) = 0（beta 非對角），kin = -i c (e . alpha)。
            let mut s = cpx(0.0, 0.0);
            for (axis, comp) in e.iter().enumerate() {
                if *comp != 0.0 {
                    s = cadd(s, cscale(alpha_entry(axis, aa, bb + 2), *comp));
                }
            }
            let kin_ul = cpx(s[1] * c, -s[0] * c);
            let wil_ul = cscale(beta_entry(aa, bb + 2), -d);
            blk_ul[aa][bb] = cadd(kin_ul, wil_ul);
        }
    }
    (blk_uu, blk_ul)
}

/// i * z（複數乘 i；用於 A = H_UU + i H_UL 的切塊恆等式）。
#[inline]
fn imag_times(z: Complex) -> Complex {
    cpx(-z[1], z[0])
}

/// A^H A（欄優先輸出；以注入 GEMM 計算）。
pub fn chiral_gram_matrix(
    op: &ChiralHalvedOperator,
    gemm: &dyn ComplexGemmEngine,
) -> Result<Vec<Complex>, FieldsError> {
    let n2 = op.dimension();
    let mut gram = vec![cpx(0.0, 0.0); n2 * n2];
    gemm.zgemm(
        GemmTranspose::ConjTranspose,
        GemmTranspose::None,
        n2,
        n2,
        n2,
        cpx(1.0, 0.0),
        op.matrix(),
        n2,
        op.matrix(),
        n2,
        cpx(0.0, 0.0),
        &mut gram,
        n2,
    )
    .map_err(FieldsError::GemmRejected)?;
    Ok(gram)
}

/// 手性 G = A^H A 的**列優先**厄米表示（供 Zone B 的 `JOBZ='N'` 只用特徵值路徑），
/// 回傳 `(n2, row_major)`；`row_major[row * n2 + col] = G(row, col)`。
// Lean4-Anchor: E8Simulator.ChiralHalving.caliper_gamma4_diag_and_beta_offdiag
pub fn chiral_gram_row_major(
    op: &ChiralHalvedOperator,
    gemm: &dyn ComplexGemmEngine,
) -> Result<(usize, Vec<Complex>), FieldsError> {
    let gram = chiral_gram_matrix(op, gemm)?;
    let n2 = op.dimension();
    Ok((n2, column_to_row_hermitian(&gram, n2)))
}

/// 欄優先厄米矩陣轉列優先（HermitianEigensolver 契約）。
fn column_to_row_hermitian(matrix: &[Complex], n: usize) -> Vec<Complex> {
    let mut out = vec![cpx(0.0, 0.0); n * n];
    for row in 0..n {
        for col in 0..n {
            let value = matrix[col + row * n];
            out[row * n + col] = cpx(value[0], -value[1]);
        }
    }
    out
}

/// 手性 G = A^H A 的升序特徵值（Stage 2A 譜作用量跡用）。
pub fn chiral_gram_eigenvalues(
    op: &ChiralHalvedOperator,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
) -> Result<Vec<f64>, FieldsError> {
    let n2 = op.dimension();
    let gram = chiral_gram_matrix(op, gemm)?;
    let gram_row = column_to_row_hermitian(&gram, n2);
    let (evals, _vecs) = eigensolver
        .solve_complex_hermitian(n2, &gram_row)
        .map_err(FieldsError::EigensolverRejected)?;
    if evals.len() != n2 {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n2,
            actual: evals.len(),
        });
    }
    Ok(evals)
}

/// Stage 2A／Refine 的 3D 譜作用量跡：
/// Tr exp(-H_W^2 / Lambda^2) = 2 sum_k exp(-sigma_k^2 / Lambda^2)。
///
/// 全數走 Gram 路徑（票面 B 節：Stage 2A 精度目標 1e-3，A^H A 的條件數平方無害）；
/// 消費注入的 &dyn HermitianEigensolver 與 &dyn ComplexGemmEngine。
pub fn spectral_action_trace_chiral(
    snapshot: &DecMeshSnapshot,
    lambda: f64,
    wall: Option<&[f64]>,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
) -> Result<f64, FieldsError> {
    let op = ChiralHalvedOperator::assemble(snapshot, None, wall)?;
    spectral_action_trace_chiral_operator(&op, lambda, eigensolver, gemm)
}

/// 方案 A（共形測度加權）版本的 3D 譜作用量跡。
pub fn spectral_action_trace_chiral_scheme_a(
    snapshot: &DecMeshSnapshot,
    lambda: f64,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
) -> Result<f64, FieldsError> {
    let op = ChiralHalvedOperator::assemble_scheme_a(snapshot, None)?;
    spectral_action_trace_chiral_operator(&op, lambda, eigensolver, gemm)
}

/// 已在手上的手性算子版本之譜作用量跡。
pub fn spectral_action_trace_chiral_operator(
    op: &ChiralHalvedOperator,
    lambda: f64,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
) -> Result<f64, FieldsError> {
    if !(lambda.is_finite() && lambda > 0.0) {
        return Err(FieldsError::InvalidSpectralScale);
    }
    let sigma_sq = chiral_gram_eigenvalues(op, eigensolver, gemm)?;
    let inv = 1.0 / (lambda * lambda);
    let mut trace = 0.0_f64;
    for value in sigma_sq {
        trace += (-value * inv).exp();
    }
    Ok(2.0 * trace)
}

/// 手性 SVD 結果（A = U diag(s) V^H，降序）。
#[derive(Debug, Clone)]
pub struct ChiralSvd {
    /// 降序奇異值 sigma_k。
    pub singular_values: Vec<f64>,
    /// U（欄優先 n2 x n2：u[row + col * n2]）。
    pub u: Vec<Complex>,
    /// V（欄優先 n2 x n2：v[row + col * n2]）。
    pub v: Vec<Complex>,
    /// 實際走的路徑。
    pub path: ChiralPath,
}

/// 對 2V x 2V 手性算子做 SVD（雙軌自動護欄）。
///
/// - ||A||_inf <= 25：Gram 路徑（G = A^H A -> 厄米特徵解 -> U = A V Sigma^{-1}）；
/// - ||A||_inf > 25，或 Gram 路徑出現 sigma_k < 1e-12：直接 SVD 路徑（需注入引擎）。
pub fn solve_chiral_svd(
    op: &ChiralHalvedOperator,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
    svd: Option<&dyn ComplexSvdEngine>,
) -> Result<ChiralSvd, FieldsError> {
    solve_chiral_svd_with_counters(op, eigensolver, gemm, svd, None)
}

/// 同 solve_chiral_svd，另把實際路徑記進統計結構。
pub fn solve_chiral_svd_with_counters(
    op: &ChiralHalvedOperator,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
    svd: Option<&dyn ComplexSvdEngine>,
    counters: Option<&ChiralPathCounters>,
) -> Result<ChiralSvd, FieldsError> {
    let path = op.path();
    if let Some(c) = counters {
        c.record(path);
    }
    match path {
        ChiralPath::Gram => match gram_svd(op, eigensolver, gemm)? {
            Some(result) => Ok(result),
            None => {
                if let Some(c) = counters {
                    c.record(ChiralPath::DirectSvd);
                }
                let engine = svd.ok_or(FieldsError::SvdRejected(
                    "chiral Gram path hit a tiny singular value and no SVD engine was injected",
                ))?;
                direct_svd(op, engine)
            }
        },
        ChiralPath::DirectSvd => {
            let engine = svd.ok_or(FieldsError::SvdRejected(
                "||A||_inf exceeds the Gram threshold and no SVD engine was injected",
            ))?;
            direct_svd(op, engine)
        }
    }
}

/// Gram 路徑 SVD：G = A^H A -> 升序 lambda/V -> 降序 sigma/U = A V Sigma^{-1}。
///
/// 回傳 None 代表遇到 sigma_k < CHIRAL_TINY_SINGULAR_VALUE（呼叫端應回退直接 SVD）。
fn gram_svd(
    op: &ChiralHalvedOperator,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
) -> Result<Option<ChiralSvd>, FieldsError> {
    let n2 = op.dimension();
    let gram = chiral_gram_matrix(op, gemm)?;
    let gram_row = column_to_row_hermitian(&gram, n2);
    let (evals, vecs) = eigensolver
        .solve_complex_hermitian(n2, &gram_row)
        .map_err(FieldsError::EigensolverRejected)?;
    if evals.len() != n2 || vecs.len() != n2 * n2 {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n2,
            actual: evals.len(),
        });
    }
    // 降序排列（對齊 LAPACK 慣例）。
    let mut singular_values = Vec::with_capacity(n2);
    let mut v = vec![cpx(0.0, 0.0); n2 * n2];
    let mut tiny = false;
    for k in 0..n2 {
        let src = n2 - 1 - k;
        let value = if evals[src] > 0.0 {
            evals[src].sqrt()
        } else {
            0.0
        };
        if value < CHIRAL_TINY_SINGULAR_VALUE {
            tiny = true;
        }
        singular_values.push(value);
        for row in 0..n2 {
            v[row + k * n2] = vecs[src * n2 + row];
        }
    }
    if tiny {
        return Ok(None);
    }
    // U = A V Sigma^{-1}：GEMM 後逐欄縮放。
    let mut av = vec![cpx(0.0, 0.0); n2 * n2];
    gemm.zgemm(
        GemmTranspose::None,
        GemmTranspose::None,
        n2,
        n2,
        n2,
        cpx(1.0, 0.0),
        op.matrix(),
        n2,
        &v,
        n2,
        cpx(0.0, 0.0),
        &mut av,
        n2,
    )
    .map_err(FieldsError::GemmRejected)?;
    let mut u = vec![cpx(0.0, 0.0); n2 * n2];
    for k in 0..n2 {
        let inv = 1.0 / singular_values[k];
        for row in 0..n2 {
            let z = av[row + k * n2];
            u[row + k * n2] = cpx(z[0] * inv, z[1] * inv);
        }
    }
    Ok(Some(ChiralSvd {
        singular_values,
        u,
        v,
        path: ChiralPath::Gram,
    }))
}

/// 直接 2V x 2V SVD（注入引擎；轉成 U/V 欄優先並降序）。
fn direct_svd(
    op: &ChiralHalvedOperator,
    engine: &dyn ComplexSvdEngine,
) -> Result<ChiralSvd, FieldsError> {
    let n2 = op.dimension();
    let raw = engine
        .zgesvd(n2, n2, op.matrix(), n2)
        .map_err(FieldsError::SvdRejected)?;
    if raw.singular_values.len() != n2 || raw.u.len() != n2 * n2 || raw.vt.len() != n2 * n2 {
        return Err(FieldsError::SpectrumLengthMismatch {
            expected: n2,
            actual: raw.singular_values.len(),
        });
    }
    // V[row, k] = conj(V^H(k, row))；vt 為欄優先：vt[col + row * n2] = V^H(row, col)。
    let mut v = vec![cpx(0.0, 0.0); n2 * n2];
    for row in 0..n2 {
        for k in 0..n2 {
            let value = raw.vt[k + row * n2];
            v[row + k * n2] = cpx(value[0], -value[1]);
        }
    }
    Ok(ChiralSvd {
        singular_values: raw.singular_values,
        u: raw.u,
        v,
        path: ChiralPath::DirectSvd,
    })
}

/// 手性 G5 量測結果（含路徑與範數，供統計與審計）。
#[derive(Debug, Clone, Copy)]
pub struct ChiralG5Measurement {
    /// m_gamma 與 Duhamel 分解（與 4V 路徑同語意）。
    pub measurement: G5Measurement,
    /// 實際走的 SVD 路徑。
    pub path: ChiralPath,
    /// ||A||_inf（雙軌判斷依據）。
    pub norm_inf: f64,
}

/// G5（HardStep／未加權或方案 B 勢牆）手性減半量測。
pub fn measure_g5_chiral_with_engines(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    lambda: f64,
    wall: Option<&[f64]>,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
    svd: &dyn ComplexSvdEngine,
) -> Result<ChiralG5Measurement, FieldsError> {
    let op = ChiralHalvedOperator::assemble(snapshot, None, wall)?;
    let field = pure_gauge_phases(snapshot, seed);
    measure_g5_chiral_operator(&op, &field, lambda, eigensolver, gemm, svd, None)
}

/// G5（方案 A 共形測度加權）手性減半量測。
pub fn measure_g5_chiral_scheme_a_with_engines(
    snapshot: &DecMeshSnapshot,
    seed: u64,
    lambda: f64,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
    svd: &dyn ComplexSvdEngine,
) -> Result<ChiralG5Measurement, FieldsError> {
    let op = ChiralHalvedOperator::assemble_scheme_a(snapshot, None)?;
    let field = pure_gauge_phases(snapshot, seed);
    measure_g5_chiral_operator(&op, &field, lambda, eigensolver, gemm, svd, None)
}

/// 手性算子上的 G5 完整量測（可選計數器）。
///
/// 手性化恆等式（純規範場 A_e = phi_u - phi_v）：
/// - H_1 的手性上右 block 為 C = i field (.) A_hop，令 M = U^H C V；
///   <+|H_1|+> = (M + M^H)/2、<+|H_1|-> = (M - M^H)/2，其餘兩塊為負號；
/// - H_2 項化簡為 t1 = -2 sum_k F'(sigma_k)(Y_k + Z_k)，
///   Y_k = sum_e A_e^2 d_e Re(u_k\[u]^H u_k\[v])、Z_k = sum_e A_e^2 Re(v_k^H K_e u_k)。
pub fn measure_g5_chiral_operator(
    op: &ChiralHalvedOperator,
    field: &[f64],
    lambda: f64,
    eigensolver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
    svd: &dyn ComplexSvdEngine,
    counters: Option<&ChiralPathCounters>,
) -> Result<ChiralG5Measurement, FieldsError> {
    if !(lambda.is_finite() && lambda > 0.0) {
        return Err(FieldsError::InvalidSpectralScale);
    }
    let decomp = solve_chiral_svd_with_counters(op, eigensolver, gemm, Some(svd), counters)?;
    let n2 = op.dimension();
    let edges = op.edges();
    if field.len() != edges.star1.len() {
        return Err(FieldsError::PhaseCountMismatch {
            expected: edges.star1.len(),
            actual: field.len(),
        });
    }
    for (edge, &value) in field.iter().enumerate() {
        if !value.is_finite() {
            return Err(FieldsError::NonFinitePhase { edge });
        }
    }
    let c = build_perturbation_block(edges, field)?;
    let m = u_conj_times_times_v(&decomp.u, &c, &decomp.v, n2, gemm)?;
    let t1 = chiral_duhamel_h2_term(edges, &decomp, field, lambda, gemm)?;
    let t2 = chiral_duhamel_h1_term(&decomp, &m, lambda);
    Ok(ChiralG5Measurement {
        measurement: G5Measurement {
            term_h2: t1,
            term_h1: t2,
            s_second: t1 + t2,
            m_gamma: m_gamma_from_duhamel(t1, t2),
        },
        path: decomp.path,
        norm_inf: op.infinity_norm(),
    })
}

/// C = i field (.) A_hop：手性上右 block 的 H_1 微擾（逐邊重建 hop 子塊）。
fn build_perturbation_block(
    edges: &ChiralEdgeTable,
    field: &[f64],
) -> Result<Vec<Complex>, FieldsError> {
    let n2 = CHIRAL_SPINOR_COMPONENTS * edges.vertex_count;
    let mut c = vec![cpx(0.0, 0.0); n2 * n2];
    for (eid, &amp) in field.iter().enumerate() {
        let u = edges.edge_u[eid];
        let v = edges.edge_v[eid];
        let (_, blk_uu_f, blk_ul_f, blk_uu_b, blk_ul_b) = edge_blocks(edges, eid);
        let _ = (blk_uu_f, blk_uu_b);
        // 規範相位對正向邊是 e^{+i eps A_e}、反向邊是 e^{-i eps A_e}；
        // 一次導數後反向邊必須乘 -i A_e（TA Bug #1）。
        let scale_fwd = cpx(0.0, amp);
        let scale_bwd = cpx(0.0, -amp);
        for aa in 0..CHIRAL_SPINOR_COMPONENTS {
            for bb in 0..CHIRAL_SPINOR_COMPONENTS {
                let a_fwd = cadd(blk_uu_f[aa][bb], imag_times(blk_ul_f[aa][bb]));
                let a_bwd = cadd(blk_uu_b[aa][bb], imag_times(blk_ul_b[aa][bb]));
                c[(2 * u + aa) * n2 + (2 * v + bb)] = cmul(scale_fwd, a_fwd);
                c[(2 * v + aa) * n2 + (2 * u + bb)] = cmul(scale_bwd, a_bwd);
            }
        }
    }
    Ok(c)
}

/// 單邊幾何摘要（回傳 (d, blk_uu_f, blk_ul_f, blk_uu_b, blk_ul_b)）。
#[allow(clippy::type_complexity)]
pub(crate) fn edge_blocks(
    edges: &ChiralEdgeTable,
    eid: usize,
) -> (
    f64,
    [[Complex; 2]; 2],
    [[Complex; 2]; 2],
    [[Complex; 2]; 2],
    [[Complex; 2]; 2],
) {
    let u = edges.edge_u[eid];
    let v = edges.edge_v[eid];
    let d3 = [
        edges.coords[v][0] - edges.coords[u][0],
        edges.coords[v][1] - edges.coords[u][1],
        edges.coords[v][2] - edges.coords[u][2],
    ];
    let sq = (edges.star0[u] * edges.star0[v]).sqrt();
    let c = 0.5 / sq;
    let d = 0.5 * WILSON_RW * edges.star1[eid] / sq;
    let e_uv = [
        d3[0] * edges.star1[eid],
        d3[1] * edges.star1[eid],
        d3[2] * edges.star1[eid],
    ];
    let e_vu = [-e_uv[0], -e_uv[1], -e_uv[2]];
    let (blk_uu_f, blk_ul_f) = spinor_upper_blocks(e_uv, c, d);
    let (blk_uu_b, blk_ul_b) = spinor_upper_blocks(e_vu, c, d);
    (d, blk_uu_f, blk_ul_f, blk_uu_b, blk_ul_b)
}

/// M = U^H C V（兩次注入 GEMM；欄優先）。
pub(crate) fn u_conj_times_times_v(
    u: &[Complex],
    c: &[Complex],
    v: &[Complex],
    n: usize,
    gemm: &dyn ComplexGemmEngine,
) -> Result<Vec<Complex>, FieldsError> {
    let mut tmp = vec![cpx(0.0, 0.0); n * n];
    gemm.zgemm(
        GemmTranspose::ConjTranspose,
        GemmTranspose::None,
        n,
        n,
        n,
        cpx(1.0, 0.0),
        u,
        n,
        c,
        n,
        cpx(0.0, 0.0),
        &mut tmp,
        n,
    )
    .map_err(FieldsError::GemmRejected)?;
    let mut m = vec![cpx(0.0, 0.0); n * n];
    gemm.zgemm(
        GemmTranspose::None,
        GemmTranspose::None,
        n,
        n,
        n,
        cpx(1.0, 0.0),
        &tmp,
        n,
        v,
        n,
        cpx(0.0, 0.0),
        &mut m,
        n,
    )
    .map_err(FieldsError::GemmRejected)?;
    Ok(m)
}

/// H_2 項：t1 = 2 sum_k Fp(σ_k) Re(M2_kk)，其中 M2 = U^H C2 V、C2 為 H_2 的 2V 塊。
///
/// C2 的 (u,v) 塊 = -A_e²·a_fwd、(v,u) 塊 = -A_e²·a_bwd（與 `build_perturbation_block` 同一個 a_fwd/a_bwd，
/// 差別只在純實數係數）。用同一支 `u_conj_times_times_v` 與同一組 U/V 計算，
/// 只讀對角 `m2[k*n2 + k]`，因此對 row-major / col-major 佈局免疫（TA 仲裁測試）。
fn chiral_duhamel_h2_term(
    edges: &ChiralEdgeTable,
    decomp: &ChiralSvd,
    field: &[f64],
    lambda: f64,
    gemm: &dyn ComplexGemmEngine,
) -> Result<f64, FieldsError> {
    let n2 = decomp.singular_values.len();
    let mut c2 = vec![cpx(0.0, 0.0); n2 * n2];
    for (eid, &amp) in field.iter().enumerate() {
        let coeff = -(amp * amp);
        if coeff == 0.0 {
            continue;
        }
        let u = edges.edge_u[eid];
        let v = edges.edge_v[eid];
        let (_, blk_uu_f, blk_ul_f, blk_uu_b, blk_ul_b) = edge_blocks(edges, eid);
        let scale = cpx(coeff, 0.0);
        for aa in 0..CHIRAL_SPINOR_COMPONENTS {
            for bb in 0..CHIRAL_SPINOR_COMPONENTS {
                let a_fwd = cadd(blk_uu_f[aa][bb], imag_times(blk_ul_f[aa][bb]));
                let a_bwd = cadd(blk_uu_b[aa][bb], imag_times(blk_ul_b[aa][bb]));
                c2[(2 * u + aa) * n2 + (2 * v + bb)] = cmul(scale, a_fwd);
                c2[(2 * v + aa) * n2 + (2 * u + bb)] = cmul(scale, a_bwd);
            }
        }
    }
    let m2 = u_conj_times_times_v(&decomp.u, &c2, &decomp.v, n2, gemm)?;
    let mut acc = 0.0_f64;
    for k in 0..n2 {
        acc += spectral_f_prime(decomp.singular_values[k], lambda) * m2[k * n2 + k][0];
    }
    Ok(2.0 * acc)
}
/// H_1 項：t2 = 2 sum_{k,l} [ g(s_k,s_l) |B++|^2 + h(s_k,s_l) |B+-|^2 ]。
fn chiral_duhamel_h1_term(decomp: &ChiralSvd, m: &[Complex], lambda: f64) -> f64 {
    let n2 = decomp.singular_values.len();
    let fp: Vec<f64> = decomp
        .singular_values
        .iter()
        .map(|&s| spectral_f_prime(s, lambda))
        .collect();
    let inv = 1.0 / (lambda * lambda);
    let mut t2 = 0.0_f64;
    for k in 0..n2 {
        let sk = decomp.singular_values[k];
        for l in 0..n2 {
            let sl = decomp.singular_values[l];
            let mkl = m[k + l * n2];
            let mlk = m[l + k * n2];
            // B++ = (M + M^H)/2、B+- = (M - M^H)/2。
            let bpp = cpx(0.5 * (mkl[0] + mlk[0]), 0.5 * (mkl[1] - mlk[1]));
            let bpm = cpx(0.5 * (mkl[0] - mlk[0]), 0.5 * (mkl[1] + mlk[1]));
            let g = gram_kernel(sk, sl, fp[k], fp[l], lambda);
            let h = electric_kernel(sk, sl, fp[k], fp[l], inv);
            t2 += 2.0 * (g * cnorm2_local(bpp) + h * cnorm2_local(bpm));
        }
    }
    t2
}

/// g(a,b) = (F'(a) - F'(b))/(a - b)（對齊 dirac::divided_difference 的退化處理）。
#[inline]
pub(crate) fn gram_kernel(a: f64, b: f64, fa: f64, fb: f64, lambda: f64) -> f64 {
    if (a - b).abs() <= 1e-4 {
        divided_difference(a, b, lambda)
    } else {
        (fa - fb) / (a - b)
    }
}

/// h(a,b) = (F'(a) + F'(b))/(a + b)（+- 扇區核；a+b -> 0 取 limit -2/Lambda^2）。
#[inline]
pub(crate) fn electric_kernel(a: f64, b: f64, fa: f64, fb: f64, inv_lambda_sq: f64) -> f64 {
    let sum = a + b;
    if sum.abs() <= 1e-12 {
        -2.0 * inv_lambda_sq
    } else {
        (fa + fb) / sum
    }
}

#[inline]
pub(crate) fn cnorm2_local(z: Complex) -> f64 {
    z[0] * z[0] + z[1] * z[1]
}

/// Zone A 純 Rust SVD 參考實作（供小維度差分審計；走 A^H A + 厄米特徵解）。
///
/// 限制：只支援方陣（本票所有審計矩陣皆為 2V x 2V），且奇異值 < 1e-12 的欄位
/// 以零向量填充（重建誤差不受影響，因 s_k = 0）。
#[derive(Debug, Default, Clone, Copy)]
pub struct PureRustComplexSvd;

impl PureRustComplexSvd {
    /// 建立參考 SVD 引擎。
    pub fn new() -> Self {
        Self
    }
}

impl ComplexSvdEngine for PureRustComplexSvd {
    fn descriptor(&self) -> SvdDescriptor {
        SvdDescriptor {
            name: "pure-rust-gram-svd",
            backend: sim_core::traits::BackendKind::CpuReference,
            max_audit_rel_error: 0.0,
        }
    }

    fn zgesvd(
        &self,
        m: usize,
        n: usize,
        a: &[[f64; 2]],
        lda: usize,
    ) -> Result<ComplexSvd, &'static str> {
        if m == 0 || n == 0 {
            return Err("pure-rust SVD requires a non-empty matrix");
        }
        if m != n {
            return Err("pure-rust SVD reference only supports square matrices");
        }
        if a.len() < n * lda || lda < m {
            return Err("pure-rust SVD matrix buffer length is inconsistent with lda");
        }
        // G = A^H A（列優先厄米）。
        let mut g = vec![cpx(0.0, 0.0); n * n];
        for i in 0..n {
            for j in 0..n {
                let mut acc = cpx(0.0, 0.0);
                for r in 0..m {
                    let ai = a[r + i * lda];
                    let aj = a[r + j * lda];
                    acc = cadd(acc, cmul(cpx(ai[0], -ai[1]), aj));
                }
                g[i * n + j] = acc;
            }
        }
        let solver = PureRustHermitianEigensolver::new();
        let (evals, vecs) = solver
            .solve_complex_hermitian(n, &g)
            .map_err(|_| "pure-rust SVD eigensolver rejected input")?;
        let mut singular_values = vec![0.0_f64; n];
        let mut v = vec![cpx(0.0, 0.0); n * n];
        for k in 0..n {
            let src = n - 1 - k;
            singular_values[k] = if evals[src] > 0.0 {
                evals[src].sqrt()
            } else {
                0.0
            };
            for row in 0..n {
                v[row + k * n] = vecs[src * n + row];
            }
        }
        let mut u = vec![cpx(0.0, 0.0); n * n];
        for k in 0..n {
            if singular_values[k] <= 1e-12 {
                continue;
            }
            let inv = 1.0 / singular_values[k];
            for row in 0..n {
                let mut acc = cpx(0.0, 0.0);
                for col in 0..n {
                    acc = cadd(acc, cmul(a[row + col * lda], v[col + k * n]));
                }
                u[row + k * n] = cpx(acc[0] * inv, acc[1] * inv);
            }
        }
        let mut vt = vec![cpx(0.0, 0.0); n * n];
        for row in 0..n {
            for col in 0..n {
                let value = v[col + row * n];
                // LAPACK 契約：vt 欄優先存 V^H(row, col)；V(row, col) = conj(V^H(col, row))。
                vt[row + col * n] = cpx(value[0], -value[1]);
            }
        }
        Ok(ComplexSvd {
            singular_values,
            u,
            vt,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{select_chiral_path, ChiralPath, CHIRAL_GRAM_NORM_THRESHOLD};

    #[test]
    fn path_threshold_is_inclusive_on_gram_side() {
        assert_eq!(select_chiral_path(0.0), ChiralPath::Gram);
        assert_eq!(
            select_chiral_path(CHIRAL_GRAM_NORM_THRESHOLD),
            ChiralPath::Gram
        );
        assert_eq!(
            select_chiral_path(CHIRAL_GRAM_NORM_THRESHOLD + 1.0),
            ChiralPath::DirectSvd
        );
    }
}
