//! D6LatticeEngine：實作 sim-core GeometryEngine，產出正定 DEC 網格快照。
//!
//! 度規背景（MetricBackground）以 Paper 6 的**反變內空間視窗**作用於 D6 -> H3 投影：
//!
//! `W_perp[g](x) = { x_perp : || g^{-1/2} (x_perp - c_perp) || <= w_cut }`
//!
//! 對共形背景 g = s^2 I_3（L = s I_3）：|| x_perp - c_perp || <= s * w_cut，
//! 也就是內空間接受視窗**隨 s 放大**；而平行方向以固定物理半徑 r_par_cut 截斷。
//! 點雲生成端的密度歸一化（a_raw 隨實際窗寬調整）使輸出點密度保持 1，故
//! Voronoi/DEC 幾何在物理（proper）座標上完成；內域半徑同採 proper 尺度
//! r_int = r_par_cut - CANONICAL_INTERIOR_BUFFER。
//!
//! 快照輸出採**主動縮放**表示：coords_par = L y_par，星算子依
//! (star0, star1, star2) -> (s^3, s^1, s^{-1}) 轉換（DEC 線性映射規則）。
//! 因此「儲存座標 + 儲存星算子」在任何 s 下仍自洽（等於把 proper 網格整體放大 s）；
//! 把星算子除回 (s^3, s, s^{-1}) 即得物理 proper DEC 量。
//!
//! Pisot 單位 s = phi 時，Paper 6 Theorem 1 保證反變視窗切出的 proper 點雲與 Flat
//! **同構**（Voronoi-Delaunay 複形與共變 Dirac 譜一致），故除回 proper 的星算子與
//! Flat 逐項相等；非 Pisot 縮放（如 s = 1.15）則切出不同組 D6 格點。
//!
//! 各向異性度規（Diagonal / General）本票不實作：裸歐氏 Voronoi 線性推前會破壞
//! e ⟂ f_dual，star1/star2 在數學上是錯的。Zone A 嚴禁靜默回傳錯誤物理，故明確
//! 回傳 Err(GeomError::InvalidScaleFactor)，待 Stage 3 / G0-2 於物理座標
//! y_par = L x_par 重建 Voronoi 後再開放。

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground};
use sim_core::traits::{GeomError, GeometryEngine};

use crate::lattice::{
    build_full_dec_complex_weighted, build_stage1_dec_core_with_scratch, generate_e8_h3_lattice,
    generate_e8_h3_lattice_with_norm, vnorm, vscale, vsub, VoronoiScratch, WindowSpec,
};
use crate::snapshot::{DecMeshSnapshot, SnapshotParts};

/// 正典點雲外殼半徑與內域半徑之固定緩衝：來源 wave3 R_BOX = 7.0 -> R_INT = 4.0。
///
/// 契約：r_int = r_par_cut - CANONICAL_INTERIOR_BUFFER，且 r_par_cut 必須
/// 嚴格大於本常數，否則回傳 Err（不得 panic）。正典 Paper 5 腔體為
/// r_par_cut = 7.50（=> r_int = 4.50）。
pub const CANONICAL_INTERIOR_BUFFER: f64 = 3.0;

/// D6 -> H3 準晶幾何引擎（Zone A CpuReference 真值核）。
#[derive(Debug, Clone, Copy, Default)]
pub struct D6LatticeEngine;

impl D6LatticeEngine {
    /// 建構引擎（無狀態）。
    pub const fn new() -> Self {
        Self
    }
}

/// 度規背景的線性變換 L（g = L L^T）與星算子縮放規則。
///
/// 尺度口徑（與 sim-core `MetricBackground` rustdoc 同步；零行為變動）：
/// - `Conformal { scale_s: s }`：歷史主動縮放口徑（`coords_C = s·coords_proper`、`star0_C = s³·star0_proper`），
///   維持 E8SIM-3 黃金鎖逐位元不動。
/// - `Diagonal`/`General`：標準物理單位（`rho_phys = V/sum(star0) ≈ 1`）；`S = s I_3` 時
///   `star0_D = star0_C/s³`、`star1_D = star1_C/s`、`star2_D = star2_C·s`。
#[derive(Debug, Clone, Copy)]
enum MetricTransform {
    /// g = I。
    Flat,
    /// g = s^2 I（L = s I）。
    Conformal(f64),
    /// 各向異性度規：於物理座標 y = S x 重建 Voronoi（S 為對稱平方根）。
    Anisotropic(MetricSqrt),
}

impl MetricTransform {
    fn from_background(background: &MetricBackground) -> Result<Self, GeomError> {
        match background {
            MetricBackground::Flat => Ok(Self::Flat),
            MetricBackground::Conformal { scale_s } => {
                if !(scale_s.is_finite() && *scale_s > 0.0) {
                    return Err(GeomError::InvalidScaleFactor);
                }
                Ok(Self::Conformal(*scale_s))
            }
            MetricBackground::Diagonal { stretches } => {
                Ok(Self::Anisotropic(metric_sqrt_diagonal(*stretches)?))
            }
            MetricBackground::General(g) => Ok(Self::Anisotropic(metric_sqrt_general(*g)?)),
        }
    }

    /// 平行座標的主動縮放因子 s（L = s I）。
    fn par_scale(&self) -> f64 {
        match self {
            Self::Flat => 1.0,
            Self::Conformal(s) => *s,
            Self::Anisotropic(_) => 1.0,
        }
    }

    /// 反變內空間視窗的半徑因子：接受半徑 = w_cut * window_scale()。
    fn window_scale(&self) -> f64 {
        self.par_scale()
    }

    /// 內空間位移的物理長度 ||g^{-1/2} d||。
    fn internal_norm(&self, d: [f64; 3]) -> f64 {
        vnorm(d) / self.par_scale()
    }

    /// 平行座標變換 p' = L p。
    fn apply_par(&self, p: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Flat => p,
            Self::Conformal(s) => [p[0] * s, p[1] * s, p[2] * s],
            Self::Anisotropic(m) => metric_apply(m, p),
        }
    }

    /// |det L|（體積變換因子）。
    fn volume_factor(&self) -> f64 {
        match self {
            Self::Flat => 1.0,
            Self::Conformal(s) => s * s * s,
            Self::Anisotropic(m) => m.det,
        }
    }

    /// |L e|。
    fn transformed_norm(&self, e: [f64; 3]) -> f64 {
        vnorm(self.apply_par(e))
    }

    /// |L^{-T} n|：解 L^T x = n 後取歐氏長度。
    fn inverse_transpose_norm(&self, n: [f64; 3]) -> f64 {
        match self {
            Self::Flat => vnorm(n),
            Self::Conformal(s) => vnorm(n) / *s,
            Self::Anisotropic(m) => vnorm(mat3_vec(&m.s_inv, n)),
        }
    }

    /// star1 的度規變換因子：star1' = star1 * detL * |L^{-T} n| * |e| / |L e|。
    ///
    /// 對 L = s I 化簡為 s（=> star1 proper = s^1 * star1 proper 雲端值）。
    fn star1_factor(&self, normal: [f64; 3], edge: [f64; 3]) -> f64 {
        let e_norm = vnorm(edge);
        let l_e = self.transformed_norm(edge);
        self.volume_factor() * self.inverse_transpose_norm(normal) * e_norm / l_e
    }

    /// star2 的度規變換因子：star2' = star2 * |L d| / (detL * |L^{-T} n_hat| * |d|)。
    ///
    /// 對 L = s I 化簡為 1/s（=> star2 proper = s^{-1} * star2 proper 雲端值）。
    fn star2_factor(&self, dual: [f64; 3]) -> f64 {
        let d_norm = vnorm(dual);
        let n_hat = vscale(dual, 1.0 / d_norm);
        let l_d = self.transformed_norm(dual);
        l_d / (self.volume_factor() * self.inverse_transpose_norm(n_hat) * d_norm)
    }
}

/// Stage-1（ln(phi)-DSI）專用幾何（E8SIM-10P）：只保留 Q_geom 與 <diag/vol> 所需欄位。
///
/// 與 `build_geometry` 共用同一點雲生成、正典排序與 Voronoi 核心，但**跳過**
/// 2D 面 / star2 / star1（Stage 1 不需要），並把「視窗權重 → 加權對角」延後到
/// 每次查詢才計算，讓同一份幾何在多個視窗形態（HardStep / Cos2 / Cos4 / 各 sigma
/// 的 Gaussian）之間共用（Zone B 迴圈互換的幾何快取核心）。
///
/// 逐位元等價契約（驗收鎖）：
/// - `star0` 與 `build_geometry` 快照的 `star0` 逐位元相同；
/// - `diag_sum` 與快照的 `diag_sum` 逐位元相同；
/// - `diag_sum_weighted(window)` 與快照的 `diag_sum_weighted` 逐位元相同；
/// - `window_weight_v(window)` 與快照的 `window_weight` 逐位元相同；
/// - `q_geom` / `mean_diag_over_vol` 與 sim-search 的對應函式逐位元相同。
pub struct Stage1Geometry {
    star0: Vec<f64>,
    diag_sum: Vec<f64>,
    r_perp_int: Vec<f64>,
    core: crate::lattice::Stage1DecCore,
    par_scale: f64,
}

impl Stage1Geometry {
    /// 內域頂點數。
    pub fn vertex_count(&self) -> usize {
        self.star0.len()
    }

    /// Paper 5 G1 Voronoi 散度閉合誤差（Stage 0 閘門值）。
    pub fn voronoi_divergence_error(&self) -> f64 {
        self.core.max_div_err()
    }

    /// 內域邊數（僅內域頂點之間、u<v；與完整 DEC 網格 `edge_count` 同義）。
    ///
    /// 由 Stage 1 的 `terms` 反推：每個內域-內域相鄰面在兩側各出現一次，故除以 2。
    pub fn interior_edge_count(&self) -> usize {
        let n_pts = self.core.r_perp_all().len();
        let mut interior = vec![false; n_pts];
        for &global in self.core.int_v() {
            interior[global] = true;
        }
        let mut half = 0usize;
        for &(neighbor, _, _) in self.core.terms() {
            if interior[neighbor as usize] {
                half += 1;
            }
        }
        half / 2
    }

    /// 內域順序的 `star0`（已乘度規體積因子，與快照同值）。
    pub fn star0(&self) -> &[f64] {
        &self.star0
    }

    /// 內域順序的未加權對角 `diag_sum`（已乘度規 par_scale，與快照同值）。
    pub fn diag_sum(&self) -> &[f64] {
        &self.diag_sum
    }

    /// 內域順序的視窗權重 W_u（與快照 `window_weight` 逐位元相同）。
    pub fn window_weight_v(&self, window: WindowSpec) -> Vec<f64> {
        self.r_perp_int
            .iter()
            .map(|&r| crate::lattice::window_weight(window.kind, window.w0, window.sigma_w, r))
            .collect()
    }

    /// 內域順序的視窗加權對角（與快照 `diag_sum_weighted` 逐位元相同）。
    pub fn diag_sum_weighted(&self, window: WindowSpec) -> Vec<f64> {
        self.core
            .diag_sum_weighted(window)
            .into_iter()
            .map(|value| value * self.par_scale)
            .collect()
    }

    /// proper 單位的 `Q_geom(s)`（與 `sim_search::dsi::q_geom` 逐位元一致）。
    pub fn q_geom(&self, window: WindowSpec, scale_s: f64) -> Option<f64> {
        if !(scale_s.is_finite() && scale_s > 0.0) {
            return None;
        }
        let diag = self.diag_sum_weighted(window);
        let weights = self.window_weight_v(window);
        let mut sum_diag = 0.0_f64;
        for &value in &diag {
            sum_diag += value / scale_s;
        }
        let s3 = scale_s * scale_s * scale_s;
        let mut sum_star0 = 0.0_f64;
        for (index, &star0) in self.star0.iter().enumerate() {
            sum_star0 += (weights[index] * star0) / s3;
        }
        if !(sum_diag.is_finite() && sum_star0.is_finite() && sum_star0 > 0.0) {
            return None;
        }
        let q = sum_diag / sum_star0;
        q.is_finite().then_some(q)
    }

    /// 一次走訪同時取得 `Q_geom` 與未加權 `<diag/vol>`（改動 D）。
    ///
    /// `q_geom` 與 `mean_diag_over_vol` 各自會重算一次權重與加權對角；本函式
    /// 只算一次 W 與 diag，再以完全相同的累加順序與算式分別求和，輸出逐位元相同。
    pub fn q_and_mean_diag(&self, window: WindowSpec, scale_s: f64) -> Option<(f64, f64)> {
        if !(scale_s.is_finite() && scale_s > 0.0) {
            return None;
        }
        let n = self.star0.len();
        if n == 0 {
            return None;
        }
        // W 對「全部點（含外殼）」只算一次：內域 W_u 與 window_weight_v 逐位元相同。
        let weights = self.core.window_weights(window);
        let diag_raw = self.core.diag_sum_weighted_with_weights(&weights);
        let diag: Vec<f64> = diag_raw.iter().map(|v| v * self.par_scale).collect();
        let s2 = scale_s * scale_s;
        let s3 = scale_s * scale_s * scale_s;
        let mut sum_diag = 0.0_f64;
        for &value in &diag {
            sum_diag += value / scale_s;
        }
        let mut sum_star0 = 0.0_f64;
        for (index, &star0) in self.star0.iter().enumerate() {
            sum_star0 += (weights[self.core.int_v()[index]] * star0) / s3;
        }
        if !(sum_diag.is_finite() && sum_star0.is_finite() && sum_star0 > 0.0) {
            return None;
        }
        let q = sum_diag / sum_star0;
        if !q.is_finite() {
            return None;
        }
        let mut sum = 0.0_f64;
        for (index, &star0) in self.star0.iter().enumerate() {
            let weighted_star0 = weights[self.core.int_v()[index]] * star0;
            if !(diag[index].is_finite() && weighted_star0.is_finite() && weighted_star0 > 0.0) {
                return None;
            }
            sum += s2 * diag[index] / weighted_star0;
        }
        let value = sum / n as f64;
        if !value.is_finite() {
            return None;
        }
        Some((q, value))
    }

    /// 只取 `Q_geom`（批次掃描路徑）：同一次 W/diag 走訪，免算 `<diag/vol>` 的逐點除法。
    ///
    /// 輸出與 `q_geom` 逐位元相同（同式同序；測試 stage1_fast_equivalence 鎖死）。
    pub fn q_geom_fast(&self, window: WindowSpec, scale_s: f64) -> Option<f64> {
        if !(scale_s.is_finite() && scale_s > 0.0) {
            return None;
        }
        let weights = self.core.window_weights(window);
        let diag_raw = self.core.diag_sum_weighted_with_weights(&weights);
        let mut sum_diag = 0.0_f64;
        for &value in &diag_raw {
            sum_diag += (value * self.par_scale) / scale_s;
        }
        let s3 = scale_s * scale_s * scale_s;
        let mut sum_star0 = 0.0_f64;
        for (index, &star0) in self.star0.iter().enumerate() {
            sum_star0 += (weights[self.core.int_v()[index]] * star0) / s3;
        }
        if !(sum_diag.is_finite() && sum_star0.is_finite() && sum_star0 > 0.0) {
            return None;
        }
        let q = sum_diag / sum_star0;
        q.is_finite().then_some(q)
    }

    /// 未加權 `<diag/vol>`（與 `sim_search::dsi::mean_diag_over_vol` 逐位元一致）。
    pub fn mean_diag_over_vol(&self, window: WindowSpec, scale_s: f64) -> Option<f64> {
        if !(scale_s.is_finite() && scale_s > 0.0) {
            return None;
        }
        let n = self.star0.len();
        if n == 0 {
            return None;
        }
        let weights = self.window_weight_v(window);
        let diag = self.diag_sum_weighted(window);
        let s2 = scale_s * scale_s;
        let mut sum = 0.0_f64;
        for (index, &star0) in self.star0.iter().enumerate() {
            let weighted_star0 = weights[index] * star0;
            if !(diag[index].is_finite() && weighted_star0.is_finite() && weighted_star0 > 0.0) {
                return None;
            }
            sum += s2 * diag[index] / weighted_star0;
        }
        let value = sum / n as f64;
        value.is_finite().then_some(value)
    }
}

/// 視窗權重 W(r_perp)（合約見 sim-core params::WindowKind）。
///
/// r_perp 為**物理內空間距離** ||g^{-1/2}(x_perp - c_perp)||，支援半徑恆為 w0。
/// 實作統一走 `lattice::window_weight`：engine 的 `window_weight` 與
/// `diag_sum_weighted` 累加路徑必須使用同一支視窗函式（E8SIM-8A 契約）。
fn window_weight(knobs: &GeomKnobVector, r_perp: f64) -> f64 {
    crate::lattice::window_weight(knobs.window_kind, knobs.w0, knobs.sigma_w, r_perp)
}

impl D6LatticeEngine {
    /// Stage-1 專用：建構 weights-ready 幾何（契約見 [`Stage1Geometry`]）。
    ///
    /// 與 [`GeometryEngine::build_geometry`] 共用同一點雲生成與 Voronoi 核心，
    /// 但跳過 2D 面 / star2 / star1，並把視窗加權延後到每次查詢，讓同一份幾何
    /// 服務多個視窗形態（Zone B 迴圈互換）。錯誤集合與 `build_geometry` 一致
    /// （截斷半徑護欄、度規驗證、空點雲、空內域）。
    pub fn build_geometry_weights_ready(
        &self,
        knobs: &GeomKnobVector,
        ctx: &EvalContext,
    ) -> Result<Stage1Geometry, GeomError> {
        self.build_geometry_weights_ready_with_scratch(knobs, ctx, &mut VoronoiScratch::new())
    }

    /// 與 `build_geometry_weights_ready` 相同，但由呼叫端提供可複用的
    /// `VoronoiScratch`（Stage 1 批次：`(幾何組, 尺度)` 任務以 `map_init` 共用一份，
    /// 逐相子幾何零重新配置）。
    pub fn build_geometry_weights_ready_with_scratch(
        &self,
        knobs: &GeomKnobVector,
        ctx: &EvalContext,
        scratch: &mut VoronoiScratch,
    ) -> Result<Stage1Geometry, GeomError> {
        // 1) 與 build_geometry 相同的安全護欄與度規驗證順序。
        let w_cut = knobs.effective_perp_cutoff()?;
        let metric = MetricTransform::from_background(&ctx.background)?;
        if matches!(metric, MetricTransform::Anisotropic(_)) {
            return Err(GeomError::InvalidScaleFactor);
        }
        if !(knobs.r_par_cut.is_finite() && knobs.r_par_cut > CANONICAL_INTERIOR_BUFFER) {
            return Err(GeomError::EmptyPointCloud);
        }
        let r_int = knobs.r_par_cut - CANONICAL_INTERIOR_BUFFER;

        // 2) 反變內空間視窗：內空間接受半徑 = s * w_cut（與 build_geometry 相同）。
        let window_radius = w_cut * metric.window_scale();
        let sites = generate_e8_h3_lattice(knobs.r_par_cut, window_radius, ctx.c_perp);
        if sites.is_empty() {
            return Err(GeomError::EmptyPointCloud);
        }

        // 3) proper 平行座標 + 每點（含外殼）物理內空間半徑（與 build_geometry 同式）。
        let mut points: Vec<[f64; 3]> = Vec::with_capacity(sites.len());
        let mut r_perp_all: Vec<f64> = Vec::with_capacity(sites.len());
        for site in &sites {
            points.push(site.par);
            r_perp_all.push(metric.internal_norm(vsub(site.perp, ctx.c_perp)));
        }

        // 4) 精簡 DEC 核心（無 2D 面 / star2），再套度規因子到 star0 / diag_sum。
        //    E8SIM-14B：扁平零配置裁切器＋3D 網格兩段式查詢（scratch 可跨幾何複用）。
        let core = build_stage1_dec_core_with_scratch(points, r_perp_all, r_int, scratch);
        if core.int_v().is_empty() {
            return Err(GeomError::EmptyPointCloud);
        }
        let vol_factor = metric.volume_factor();
        let par_scale = metric.par_scale();
        let n_v = core.int_v().len();
        let mut star0 = Vec::with_capacity(n_v);
        let mut diag_sum = Vec::with_capacity(n_v);
        let mut r_perp_int = Vec::with_capacity(n_v);
        for (local, &global) in core.int_v().iter().enumerate() {
            star0.push(core.star0_all()[global] * vol_factor);
            diag_sum.push(core.diag_sum_int()[local] * par_scale);
            r_perp_int.push(core.r_perp_all()[global]);
        }
        Ok(Stage1Geometry {
            star0,
            diag_sum,
            r_perp_int,
            core,
            par_scale,
        })
    }
}

impl GeometryEngine<DecMeshSnapshot> for D6LatticeEngine {
    fn build_geometry(
        &self,
        knobs: &GeomKnobVector,
        ctx: &EvalContext,
    ) -> Result<DecMeshSnapshot, GeomError> {
        // 1) 先以安全護欄阻斷超限平滑窗（含納入生成視窗前的參數檢查）。
        let w_cut = knobs.effective_perp_cutoff()?;

        // 2) 度規背景驗證（scale_s 非正/非有限 -> InvalidScaleFactor；
        //    Diagonal/General 依 PO 仲裁一律明確拒絕，不靜默回錯誤物理）。
        let metric = MetricTransform::from_background(&ctx.background)?;
        if let MetricTransform::Anisotropic(m) = metric {
            return build_geometry_anisotropic(knobs, ctx, &m);
        }

        // 3) 點雲生成參數（內域半徑採正典 r_par_cut - 3 的固定緩衝）。
        if !(knobs.r_par_cut.is_finite() && knobs.r_par_cut > CANONICAL_INTERIOR_BUFFER) {
            return Err(GeomError::EmptyPointCloud);
        }
        let r_int = knobs.r_par_cut - CANONICAL_INTERIOR_BUFFER;

        // 4) 反變內空間視窗：內空間接受半徑 = s * w_cut（Pisot 等變的來源）。
        let window_radius = w_cut * metric.window_scale();
        let sites = generate_e8_h3_lattice(knobs.r_par_cut, window_radius, ctx.c_perp);
        if sites.is_empty() {
            return Err(GeomError::EmptyPointCloud);
        }

        // proper（物理）平行座標：密度已歸一化為 1，故 Voronoi/DEC 直接在此建立。
        // 同時保留每點（含外殼）的**物理內空間半徑**：加權對角需要外殼鄰居的
        // W_v，而外殼點仍在內空間視窗內，故以與 window_weight 相同口徑可算。
        let mut points: Vec<[f64; 3]> = Vec::with_capacity(sites.len());
        let mut perp_rel: Vec<[f64; 3]> = Vec::with_capacity(sites.len());
        let mut weights: Vec<f64> = Vec::with_capacity(sites.len());
        let mut r_perp_all: Vec<f64> = Vec::with_capacity(sites.len());
        for site in &sites {
            points.push(site.par);
            let d_perp = vsub(site.perp, ctx.c_perp);
            let r_perp = metric.internal_norm(d_perp);
            weights.push(window_weight(knobs, r_perp));
            r_perp_all.push(r_perp);
            perp_rel.push(d_perp);
        }

        // 5) 單一 Voronoi/DEC 核心（與 build_dec_complex 完全共用；r_int 為 proper 尺度）。
        //    E8SIM-8A：視窗形態參數與逐點 r_perp 一併傳入 lattice，由 accumulate_edges
        //    同步累計含外殼鄰居的 diag_sum_weighted（嚴防 E8SIM-4 A6 邊界缺口重演）。
        let window = WindowSpec {
            kind: knobs.window_kind,
            w0: knobs.w0,
            sigma_w: knobs.sigma_w,
        };
        let full = build_full_dec_complex_weighted(points, r_perp_all, r_int, window);
        if full.int_v.is_empty() {
            return Err(GeomError::EmptyPointCloud);
        }

        assemble_snapshot_from_full_dec(
            &full,
            &perp_rel,
            &weights,
            None,
            AssemblyScaling::Metric(&metric),
        )
    }
}

/// 由任意已接受點雲建構未加權（W=1）快照。
///
/// `perp_rel` 為每點相對內空間位移；`weights` 必須逐點為 1。
/// 若 `full.diag_sum_weighted` 尚未計算，使用 `full.diag_sum` 作為加權對角。
pub fn snapshot_from_full_dec(
    full: &crate::lattice::FullDecComplex,
    perp_rel: &[[f64; 3]],
    weights: &[f64],
) -> Result<DecMeshSnapshot, GeomError> {
    if full.int_v.is_empty() {
        return Err(GeomError::EmptyPointCloud);
    }
    if perp_rel.len() != full.points.len() || weights.len() != full.points.len() {
        return Err(GeomError::DegenerateVoronoiCell { vertex: 0 });
    }
    let override_diag = if full.diag_sum_weighted.is_some() {
        None
    } else {
        if weights.iter().any(|w| (w - 1.0).abs() > 1.0e-15) {
            return Err(GeomError::DegenerateVoronoiCell { vertex: 0 });
        }
        Some(full.diag_sum.as_slice())
    };
    assemble_snapshot_from_full_dec(
        full,
        perp_rel,
        weights,
        override_diag,
        AssemblyScaling::Identity,
    )
}
/// `FullDecComplex -> DecMeshSnapshot` 的共用組裝（Flat/Conformal 走度規縮放，Diagonal/General 已物理座標故 identity）。
enum AssemblyScaling<'a> {
    Metric(&'a MetricTransform),
    Identity,
}

fn assemble_snapshot_from_full_dec(
    full: &crate::lattice::FullDecComplex,
    perp_rel: &[[f64; 3]],
    weights: &[f64],
    weighted_diag_override: Option<&[f64]>,
    scaling: AssemblyScaling<'_>,
) -> Result<DecMeshSnapshot, GeomError> {
    let n_pts = full.points.len();
    let mut v_to_int = vec![usize::MAX; n_pts];
    for (local, &global) in full.int_v.iter().enumerate() {
        v_to_int[global] = local;
    }
    let n_v = full.int_v.len();
    let weighted_diag_all = match weighted_diag_override {
        Some(values) => values,
        None => full
            .diag_sum_weighted
            .as_deref()
            .ok_or(GeomError::DegenerateVoronoiCell { vertex: 0 })?,
    };

    let mut coords_par = Vec::with_capacity(n_v);
    let mut coords_perp = Vec::with_capacity(n_v);
    let mut window_weight_v = Vec::with_capacity(n_v);
    let mut star0 = Vec::with_capacity(n_v);
    let mut diag_sum = Vec::with_capacity(n_v);
    let mut diag_sum_weighted = Vec::with_capacity(n_v);
    for &g in &full.int_v {
        let (point, vol_factor, par_scale) = match scaling {
            AssemblyScaling::Metric(metric) => {
                let point = metric.apply_par(full.points[g]);
                if point.iter().any(|v| !v.is_finite()) {
                    return Err(GeomError::InvalidScaleFactor);
                }
                (point, metric.volume_factor(), metric.par_scale())
            }
            AssemblyScaling::Identity => (full.points[g], 1.0, 1.0),
        };
        coords_par.push(point);
        coords_perp.push(perp_rel[g]);
        window_weight_v.push(weights[g]);
        star0.push(full.star0[g] * vol_factor);
        diag_sum.push(full.diag_sum[v_to_int[g]] * par_scale);
        diag_sum_weighted.push(weighted_diag_all[v_to_int[g]] * par_scale);
    }

    let mut edge_u = Vec::with_capacity(full.edges.len());
    let mut edge_v = Vec::with_capacity(full.edges.len());
    let mut star1 = Vec::with_capacity(full.edges.len());
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        let lu = v_to_int[u];
        let lv = v_to_int[v];
        if lu == usize::MAX || lv == usize::MAX {
            return Err(GeomError::DegenerateVoronoiCell { vertex: u });
        }
        let (a, b) = if lu < lv { (lu, lv) } else { (lv, lu) };
        edge_u.push(a as u32);
        edge_v.push(b as u32);
        let factor = match scaling {
            AssemblyScaling::Metric(metric) => {
                let edge = vsub(full.points[v], full.points[u]);
                metric.star1_factor(full.edge_normal[eid], edge)
            }
            AssemblyScaling::Identity => 1.0,
        };
        star1.push(full.star1[eid] * factor);
    }

    let mut face_ptr = Vec::with_capacity(full.face_int_edges.len() + 1);
    let mut face_edges = Vec::new();
    let mut star2 = Vec::with_capacity(full.face_int_edges.len());
    face_ptr.push(0u32);
    for (fid, int_e) in full.face_int_edges.iter().enumerate() {
        for &(eid, sgn) in int_e {
            if eid > (u32::MAX >> 1) as usize {
                return Err(GeomError::DegenerateVoronoiCell { vertex: fid });
            }
            let reversed = u32::from(sgn < 0.0);
            face_edges.push(((eid as u32) << 1) | reversed);
        }
        face_ptr.push(face_edges.len() as u32);
        let factor = match scaling {
            AssemblyScaling::Metric(metric) => metric.star2_factor(full.face_dual_vec[fid]),
            AssemblyScaling::Identity => 1.0,
        };
        star2.push(full.star2[fid] * factor);
    }

    DecMeshSnapshot::from_parts(SnapshotParts {
        coords_par,
        coords_perp,
        window_weight: window_weight_v,
        star0,
        star1,
        diag_sum,
        diag_sum_weighted,
        star2,
        edge_u,
        edge_v,
        face_ptr,
        face_edges,
        voronoi_div_err: full.max_div_err,
    })
}

fn build_geometry_anisotropic(
    knobs: &GeomKnobVector,
    ctx: &EvalContext,
    m: &MetricSqrt,
) -> Result<DecMeshSnapshot, GeomError> {
    let w_cut = knobs.effective_perp_cutoff()?;
    if !(knobs.r_par_cut.is_finite() && knobs.r_par_cut > CANONICAL_INTERIOR_BUFFER) {
        return Err(GeomError::EmptyPointCloud);
    }
    let r_int = knobs.r_par_cut - CANONICAL_INTERIOR_BUFFER;
    // 平直標準歸一化 a0（只依 w_cut，與 BFS 搜索半徑解耦）。
    let rho0 = (16.0 * std::f64::consts::PI / (15.0 * 5.0_f64.sqrt())) * w_cut.powi(3);
    let a0 = rho0.powf(-1.0 / 3.0);
    // 包圍搜尋：|x| <= r_par_cut / s_min、|perp| <= a0 w_cut s_max。
    let r_box = knobs.r_par_cut / m.min_stretch;
    // perp 為 raw 單位（Flat 窗即 w_cut）；放大到橢球的最大方向。
    let w_bfs = w_cut * m.max_stretch;
    if !(r_box.is_finite() && r_box > 0.0 && w_bfs.is_finite() && w_bfs > 0.0) {
        return Err(GeomError::InvalidScaleFactor);
    }
    let sites = generate_e8_h3_lattice_with_norm(r_box, a0, w_bfs, ctx.c_perp);
    if sites.is_empty() {
        return Err(GeomError::EmptyPointCloud);
    }
    let mut y_points: Vec<[f64; 3]> = Vec::with_capacity(sites.len());
    let mut r_perp_all: Vec<f64> = Vec::with_capacity(sites.len());
    let mut perp_rel: Vec<[f64; 3]> = Vec::with_capacity(sites.len());
    let mut weights: Vec<f64> = Vec::with_capacity(sites.len());
    for site in &sites {
        let d_perp = vsub(site.perp, ctx.c_perp);
        let r_perp = metric_internal_norm(m, d_perp);
        if !r_perp.is_finite() || r_perp > w_cut {
            continue;
        }
        let y = metric_apply(m, site.par);
        if y.iter().any(|v| !v.is_finite()) {
            return Err(GeomError::InvalidScaleFactor);
        }
        y_points.push(y);
        r_perp_all.push(r_perp);
        perp_rel.push(d_perp);
        weights.push(window_weight(knobs, r_perp));
    }
    if y_points.is_empty() {
        return Err(GeomError::EmptyPointCloud);
    }
    // 與 lattice 相同的正典排序，同步搬移平行陣列。
    let mut order: Vec<usize> = (0..y_points.len()).collect();
    order.sort_by(|&a, &b| crate::lattice::point_cmp(&y_points[a], &y_points[b]));
    let y_sorted: Vec<[f64; 3]> = order.iter().map(|&i| y_points[i]).collect();
    let r_sorted: Vec<f64> = order.iter().map(|&i| r_perp_all[i]).collect();
    let perp_sorted: Vec<[f64; 3]> = order.iter().map(|&i| perp_rel[i]).collect();
    let weight_sorted: Vec<f64> = order.iter().map(|&i| weights[i]).collect();
    let window = WindowSpec {
        kind: knobs.window_kind,
        w0: knobs.w0,
        sigma_w: knobs.sigma_w,
    };
    // 內域＝物理球面 ||y||_2 <= r_int（歐氏 Voronoi 直接在此物理座標建立）。
    let full = build_full_dec_complex_weighted(y_sorted, r_sorted, r_int, window);
    if full.int_v.is_empty() {
        return Err(GeomError::EmptyPointCloud);
    }
    assemble_snapshot_from_full_dec(
        &full,
        &perp_sorted,
        &weight_sorted,
        None,
        AssemblyScaling::Identity,
    )
}

// =============================================================================
// 度規刻度（E8SIM-Metric / G-1）：3×3 SPD 對稱平方根分解（純 Rust，零外部依賴）。
// =============================================================================

/// 3×3 對稱正定度規的規範對稱平方根：`g = S S`、`S = Q diag(sqrt λ) Q^T`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetricSqrt {
    /// 對稱平方根 S（`g = S S`）。
    pub s: [[f64; 3]; 3],
    /// S^{-1}。
    pub s_inv: [[f64; 3]; 3],
    /// det S = sqrt(det g)。
    pub det: f64,
    /// 譜範數上界 ‖S‖₂（以 max row-sum 計算，對角時即 max stretch）。
    pub op_norm: f64,
    /// 最小奇異值 sqrt(λ_min(g))。
    pub min_stretch: f64,
    /// 最大奇異值 sqrt(λ_max(g))。
    pub max_stretch: f64,
}

#[allow(dead_code)]
fn mat3_mul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

fn mat3_transpose(a: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[j][i];
        }
    }
    out
}

fn mat3_vec(a: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        a[0][0] * v[0] + a[0][1] * v[1] + a[0][2] * v[2],
        a[1][0] * v[0] + a[1][1] * v[1] + a[1][2] * v[2],
        a[2][0] * v[0] + a[2][1] * v[1] + a[2][2] * v[2],
    ]
}

fn mat3_infinity_norm(a: &[[f64; 3]; 3]) -> f64 {
    let mut m = 0.0_f64;
    for row in a {
        m = m.max(row[0].abs() + row[1].abs() + row[2].abs());
    }
    m
}

/// 3×3 對稱矩陣 Jacobi 特徵分解（升序特徵值；特徵向量為行）。
#[allow(clippy::needless_range_loop)]
fn jacobi_eigen(mut a: [[f64; 3]; 3]) -> ([f64; 3], [[f64; 3]; 3]) {
    let mut v = [[1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..64 {
        let mut off = 0.0_f64;
        for i in 0..3 {
            for j in 0..3 {
                if i != j {
                    off += a[i][j] * a[i][j];
                }
            }
        }
        if off < 1.0e-30 {
            break;
        }
        for p in 0..3 {
            for q in (p + 1)..3 {
                if a[p][q].abs() < 1.0e-30 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                let app = a[p][p];
                let aqq = a[q][q];
                let apq = a[p][q];
                a[p][p] = c * c * app - 2.0 * s * c * apq + s * s * aqq;
                a[q][q] = s * s * app + 2.0 * s * c * apq + c * c * aqq;
                a[p][q] = 0.0;
                a[q][p] = 0.0;
                for k in 0..3 {
                    if k != p && k != q {
                        let akp = a[k][p];
                        let akq = a[k][q];
                        a[k][p] = c * akp - s * akq;
                        a[p][k] = a[k][p];
                        a[k][q] = s * akp + c * akq;
                        a[q][k] = a[k][q];
                    }
                }
                for k in 0..3 {
                    let vkp = v[k][p];
                    let vkq = v[k][q];
                    v[k][p] = c * vkp - s * vkq;
                    v[k][q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut pairs = [
        (a[0][0], [v[0][0], v[1][0], v[2][0]]),
        (a[1][1], [v[0][1], v[1][1], v[2][1]]),
        (a[2][2], [v[0][2], v[1][2], v[2][2]]),
    ];
    pairs.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(core::cmp::Ordering::Equal));
    let vals = [pairs[0].0, pairs[1].0, pairs[2].0];
    let vecs = [pairs[0].1, pairs[1].1, pairs[2].1];
    (vals, vecs)
}

/// 由對稱平方根與特徵分解組出 `S = Q diag(sqrt λ) Q^T` 與 `S^{-1}`。
fn sqrt_from_eigen(vals: [f64; 3], q: &[[f64; 3]; 3]) -> ([[f64; 3]; 3], [[f64; 3]; 3], f64) {
    let sq = [vals[0].sqrt(), vals[1].sqrt(), vals[2].sqrt()];
    let mut s = [[0.0_f64; 3]; 3];
    let mut inv = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let mut acc = 0.0_f64;
            let mut acci = 0.0_f64;
            for k in 0..3 {
                // q 為「每列一個特徵向量」，故 q[i][k] 需轉置讀取。
                let qk = q[k][i] * q[k][j];
                acc += qk * sq[k];
                acci += qk / sq[k];
            }
            s[i][j] = acc;
            inv[i][j] = acci;
        }
    }
    (s, inv, sq[0] * sq[1] * sq[2])
}

/// 對角伸縮度規分解：`stretches = (s0,s1,s2)`，回傳 `S = diag(s)`。
///
/// # Examples
///
/// ```
/// use sim_geom::engine::metric_sqrt_diagonal;
/// let metric = metric_sqrt_diagonal([2.0, 0.5, 1.0]).unwrap();
/// assert_eq!(metric.det, 1.0);
/// ```
// Lean4-Anchor: E8Simulator.MetricRuler.sqrt_orthogonal_covariance
pub fn metric_sqrt_diagonal(stretches: [f64; 3]) -> Result<MetricSqrt, GeomError> {
    if !stretches.iter().all(|s| s.is_finite() && *s > 0.0) {
        return Err(GeomError::InvalidScaleFactor);
    }
    let s = [
        [stretches[0], 0.0, 0.0],
        [0.0, stretches[1], 0.0],
        [0.0, 0.0, stretches[2]],
    ];
    let s_inv = [
        [1.0 / stretches[0], 0.0, 0.0],
        [0.0, 1.0 / stretches[1], 0.0],
        [0.0, 0.0, 1.0 / stretches[2]],
    ];
    let op_norm = stretches[0].max(stretches[1]).max(stretches[2]);
    let min_stretch = stretches[0].min(stretches[1]).min(stretches[2]);
    Ok(MetricSqrt {
        s,
        s_inv,
        det: stretches[0] * stretches[1] * stretches[2],
        op_norm,
        min_stretch,
        max_stretch: op_norm,
    })
}

/// 一般 3×3 SPD 度規分解（唯一規範對稱平方根）。
// Lean4-Anchor: E8Simulator.MetricRuler.conformal_dec_scaling_cancel
pub fn metric_sqrt_general(g: [[f64; 3]; 3]) -> Result<MetricSqrt, GeomError> {
    if !g.iter().all(|row| row.iter().all(|x| x.is_finite())) {
        return Err(GeomError::InvalidScaleFactor);
    }
    let scale = mat3_infinity_norm(&g).max(1.0);
    let mut asym = 0.0_f64;
    for i in 0..3 {
        for j in 0..3 {
            asym = asym.max((g[i][j] - g[j][i]).abs());
        }
    }
    if asym > 1.0e-12 * scale {
        return Err(GeomError::InvalidScaleFactor);
    }
    let gt = mat3_transpose(&g);
    let mut sym = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            sym[i][j] = 0.5 * (g[i][j] + gt[i][j]);
        }
    }
    let (vals, vecs) = jacobi_eigen(sym);
    let lmax = vals[2].max(1.0);
    if vals[0] <= 1.0e-12 * lmax {
        return Err(GeomError::InvalidScaleFactor);
    }
    let (s, s_inv, det) = sqrt_from_eigen(vals, &vecs);
    let mut op_norm = 0.0_f64;
    for row in &s {
        op_norm = op_norm.max(row[0].abs() + row[1].abs() + row[2].abs());
    }
    Ok(MetricSqrt {
        s,
        s_inv,
        det,
        op_norm,
        min_stretch: vals[0].sqrt(),
        max_stretch: vals[2].sqrt(),
    })
}

/// 套用度規平方根：`y = S x`。
pub fn metric_apply(s: &MetricSqrt, x: [f64; 3]) -> [f64; 3] {
    mat3_vec(&s.s, x)
}

/// 物理內空間半徑：`||S^{-1} d||`。
pub fn metric_internal_norm(s: &MetricSqrt, d: [f64; 3]) -> f64 {
    vnorm(mat3_vec(&s.s_inv, d))
}

/// 物理體積因子 `det S`。
pub fn metric_volume_factor(s: &MetricSqrt) -> f64 {
    s.det
}

#[cfg(test)]
mod snapshot_from_full_dec_tests {
    use super::*;
    use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};

    fn canonical_full() -> crate::lattice::FullDecComplex {
        let w_cut = 0.8_f64;
        let rho0 = (16.0 * std::f64::consts::PI / (15.0 * 5.0_f64.sqrt())) * w_cut.powi(3);
        let a0 = rho0.powf(-1.0 / 3.0);
        let pts = crate::lattice::generate_e8_h3_lattice_with_norm(7.5, a0, w_cut, [0.0, 0.0, 0.0])
            .into_iter()
            .map(|s| s.par)
            .collect();
        crate::lattice::build_full_dec_complex(pts, 4.5)
    }

    fn close_ulp(a: f64, b: f64) -> bool {
        a.to_bits().abs_diff(b.to_bits()) <= 2 || (a - b).abs() <= 1.0e-15
    }

    #[test]
    fn snapshot_from_full_dec_matches_hardstep_canonical() {
        let full = canonical_full();
        let zeros = vec![[0.0, 0.0, 0.0]; full.points.len()];
        let ones = vec![1.0_f64; full.points.len()];
        let snap = snapshot_from_full_dec(&full, &zeros, &ones).expect("snapshot");
        let engine = D6LatticeEngine::new();
        let knobs = GeomKnobVector {
            w0: 0.8,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: WindowKind::HardStep,
            a_tau: 1.2591,
            r_par_cut: 7.5,
        };
        let eng = engine
            .build_geometry(&knobs, &EvalContext::canonical())
            .expect("engine");
        assert_eq!(snap.star0.len(), eng.star0.len());
        assert_eq!(snap.star1.len(), eng.star1.len());
        assert_eq!(snap.star2.len(), eng.star2.len());
        for i in 0..snap.star0.len() {
            assert!(close_ulp(snap.star0[i], eng.star0[i]));
            assert!(close_ulp(snap.diag_sum[i], eng.diag_sum[i]));
            assert!(close_ulp(
                snap.diag_sum_weighted[i],
                eng.diag_sum_weighted[i]
            ));
        }
        for i in 0..snap.star1.len() {
            assert!(close_ulp(snap.star1[i], eng.star1[i]));
        }
        for i in 0..snap.star2.len() {
            assert!(close_ulp(snap.star2[i], eng.star2[i]));
        }
    }

    #[test]
    fn snapshot_from_full_dec_rejects_invalid_inputs() {
        let empty = crate::lattice::build_full_dec_complex(Vec::new(), 4.5);
        assert!(snapshot_from_full_dec(&empty, &[], &[]).is_err());
        let full = canonical_full();
        assert!(snapshot_from_full_dec(&full, &[], &vec![1.0; full.points.len()]).is_err());
        let zeros = vec![[0.0, 0.0, 0.0]; full.points.len()];
        let mut bad = vec![1.0_f64; full.points.len()];
        if !bad.is_empty() {
            bad[0] = 0.5;
        }
        assert!(snapshot_from_full_dec(&full, &zeros, &bad).is_err());
    }
}
