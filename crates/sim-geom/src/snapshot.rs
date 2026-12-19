//! DOD SoA「DecMeshSnapshot」與唯讀 MeshView 轉接層。
//!
//! 本快照只包含正典內域離散複形（內域頂點 / 內域邊 / 活動原始面），
//! 外殼點僅作為 Voronoi 裁切與共圓面反查的幾何支撐，不進入快照陣列。

use sim_core::io::MeshView;
use sim_core::traits::GeomError;

/// 3D 幾何快照（SoA）；所有陣列長度契約：
/// - 頂點陣列：coords_par、coords_perp、window_weight、star0、star0_weighted、
///   diag_sum、diag_sum_weighted（等長 n_v）
///
/// coords_perp 為**內空間圖卡位移** x_perp - c_perp（未套 g^{-1/2}）；其物理長度
/// `||g^{-1/2} coords_perp||` 才是 window_weight 的引數。Flat 時兩者相同。
/// - 邊陣列：edge_u、edge_v、star1、star1_weighted（等長 n_e，且 edge_u < edge_v）
/// - 面陣列：face_ptr（n_f + 1）、face_edges、star2（face_edges 長度等於 face_ptr 末項）
///
/// face_edges 編碼：每個 u32 為 (edge_id << 1) | reversed_bit，
/// reversed_bit = 1 表示該面環行進方向為 edge_v -> edge_u（與 edge_u < edge_v 相反）；
/// 此編碼保留 phase4_7 face_int_edges 的帶號方向，供 DEC d1 算子重建。
#[derive(Debug, Clone)]
pub struct DecMeshSnapshot {
    /// 平行（physical H3）座標，已套用度規背景。
    pub coords_par: Vec<[f64; 3]>,
    /// 垂直（internal）座標（相對於 c_perp）。
    pub coords_perp: Vec<[f64; 3]>,
    /// 視窗權重 W_u（HardStep = 1；平滑窗 in (0, 1]）。
    pub window_weight: Vec<f64>,
    /// 原始 star0（Voronoi 胞腔體積，嚴格 > 0）；已乘度規體積因子 det L。
    pub star0: Vec<f64>,
    /// DEC 同步加權 star0（W_u * star0\[u]）。
    pub star0_weighted: Vec<f64>,
    /// 邊起點索引（強制小於 edge_v）。
    pub edge_u: Vec<u32>,
    /// 邊終點索引（強制大於 edge_u）。
    pub edge_v: Vec<u32>,
    /// 原始 star1（A_e / l_e，嚴格 > 0）。
    pub star1: Vec<f64>,
    /// DEC 同步加權 star1（sqrt(W_u * W_v) * star1\[uv]）。
    pub star1_weighted: Vec<f64>,
    /// 每內域頂點**含邊界**的 Voronoi 對角項（Paper 5 Dirac 對角）：
    ///
    /// `diag_sum[v] = Σ over v 的所有 Voronoi 面 area / |v - 鄰居|`，
    /// 累加範圍**包含邊界鄰居**（外殼點不在快照內，但其共享 Voronoi 面
    /// 仍計入 v 的對角項）。順序與 `coords_par` 完全一致（第 v 項對應
    /// `coords_par[v]`）。
    ///
    /// 註：`star1` 只涵蓋內域-內域邊，故 `Σ_{e ∋ v} star1[e]` 只是本欄位
    /// 的內域下界；對邊界頂點通常嚴格小於 `diag_sum[v]`。
    ///
    /// `MeshView` 是 sim-core 的凍結合約，本欄位**不進** `as_view()`；
    /// 消費端（如 `sim-fields` 的 Dirac 對角）必須直接讀 `DecMeshSnapshot`。
    pub diag_sum: Vec<f64>,
    /// 每內域頂點**含邊界**的視窗加權 Voronoi 對角項（C-1 Stage 1 幾何 DSI／方案 A）：
    ///
    /// `diag_sum_weighted[u] = Σ over u 的 ALL Voronoi 面鄰居 sqrt(W_u・W_v)・area_uv / |x_v − x_u|`，
    /// 累加範圍**包含外殼（平行空間外）鄰居**；W 與 `star1_weighted` 使用同一組
    /// `window_weight`（HardStep = 1.0；平滑窗 in (0, 1]）。
    ///
    /// 順序與 `coords_par` 完全一致，與 `diag_sum` 並存；HardStep 下與 `diag_sum`
    /// 逐位元相等。與 `diag_sum` / `star1` 同為 length^1 量（Conformal 時
    /// = s^1 × proper 值）。`MeshView` 是 sim-core 的凍結合約，本欄位**不進**
    /// `as_view()`。
    ///
    /// 註：`star1_weighted` 只涵蓋內域-內域邊，故
    /// `Σ_{e ∋ u} sqrt(W_u W_v)・star1[e]` 只是本欄位的內域下界。
    pub diag_sum_weighted: Vec<f64>,
    /// 面 CSR 位移（長度 n_f + 1）。
    pub face_ptr: Vec<u32>,
    /// 面 -> 帶號邊參考（CSR 攤平；編碼見型別 doc）。
    pub face_edges: Vec<u32>,
    /// star2（|e*_f| / |f|，嚴格 > 0）。
    pub star2: Vec<f64>,
    voronoi_div_err: f64,
}

/// 由引擎填充、經驗證後轉為快照的零散 SoA 部件。
pub(crate) struct SnapshotParts {
    pub coords_par: Vec<[f64; 3]>,
    pub coords_perp: Vec<[f64; 3]>,
    pub window_weight: Vec<f64>,
    pub star0: Vec<f64>,
    pub star1: Vec<f64>,
    pub diag_sum: Vec<f64>,
    pub diag_sum_weighted: Vec<f64>,
    pub star2: Vec<f64>,
    pub edge_u: Vec<u32>,
    pub edge_v: Vec<u32>,
    pub face_ptr: Vec<u32>,
    pub face_edges: Vec<u32>,
    pub voronoi_div_err: f64,
}

impl DecMeshSnapshot {
    /// 驗證並建構快照；同時計算 DEC 同步加權星算子。
    pub(crate) fn from_parts(parts: SnapshotParts) -> Result<Self, GeomError> {
        let n_v = parts.coords_par.len();
        let n_e = parts.edge_u.len();
        let n_f = parts.face_ptr.len().saturating_sub(1);
        let lengths_ok = parts.coords_perp.len() == n_v
            && parts.window_weight.len() == n_v
            && parts.star0.len() == n_v
            && parts.diag_sum.len() == n_v
            && parts.diag_sum_weighted.len() == n_v
            && parts.edge_v.len() == n_e
            && parts.star1.len() == n_e
            && parts.star2.len() == n_f
            && parts.face_ptr.first() == Some(&0)
            && parts.face_ptr.last().map(|&v| v as usize) == Some(parts.face_edges.len());
        if !lengths_ok {
            return Err(GeomError::DegenerateVoronoiCell { vertex: 0 });
        }

        for (i, &v) in parts.star0.iter().enumerate() {
            if !(v > 0.0 && v.is_finite()) {
                return Err(GeomError::NonPositiveDualStar0 { vertex: i });
            }
        }
        for (i, &v) in parts.star1.iter().enumerate() {
            if !(v > 0.0 && v.is_finite()) {
                return Err(GeomError::NonPositiveDualStar1 { edge: i });
            }
        }
        // 含邊界對角項：內域頂點的 Voronoi 胞腔有界且鄰居互異，故嚴格為正。
        for (i, &v) in parts.diag_sum.iter().enumerate() {
            if !(v > 0.0 && v.is_finite()) {
                return Err(GeomError::DegenerateVoronoiCell { vertex: i });
            }
        }
        // 加權對角項：W in (0, 1] 且內域頂點至少有一個內域鄰居，故嚴格為正。
        for (i, &v) in parts.diag_sum_weighted.iter().enumerate() {
            if !(v > 0.0 && v.is_finite()) {
                return Err(GeomError::DegenerateVoronoiCell { vertex: i });
            }
        }
        for (i, &v) in parts.star2.iter().enumerate() {
            if !(v > 0.0 && v.is_finite()) {
                return Err(GeomError::DegenerateVoronoiCell { vertex: i });
            }
        }
        for (i, (&u, &v)) in parts.edge_u.iter().zip(parts.edge_v.iter()).enumerate() {
            let (u, v) = (u as usize, v as usize);
            if u >= v || v >= n_v {
                return Err(GeomError::DegenerateVoronoiCell { vertex: u });
            }
            let _ = i;
        }
        for (i, &w) in parts.window_weight.iter().enumerate() {
            if !(w.is_finite() && w >= 0.0) {
                return Err(GeomError::DegenerateVoronoiCell { vertex: i });
            }
        }
        for (i, window) in parts.face_ptr.windows(2).enumerate() {
            if window[0] > window[1] {
                return Err(GeomError::DegenerateVoronoiCell { vertex: i });
            }
        }

        let mut star0_weighted = Vec::with_capacity(n_v);
        for (i, (&w, &s0)) in parts
            .window_weight
            .iter()
            .zip(parts.star0.iter())
            .enumerate()
        {
            let weighted = w * s0;
            if !weighted.is_finite() {
                return Err(GeomError::DegenerateVoronoiCell { vertex: i });
            }
            star0_weighted.push(weighted);
        }
        let mut star1_weighted = Vec::with_capacity(n_e);
        for (i, (&u, &v, &s1)) in parts
            .edge_u
            .iter()
            .zip(parts.edge_v.iter())
            .zip(parts.star1.iter())
            .map(|((u, v), s1)| (u, v, s1))
            .enumerate()
        {
            let w_uv = (parts.window_weight[u as usize] * parts.window_weight[v as usize]).sqrt();
            let weighted = w_uv * s1;
            if !weighted.is_finite() {
                return Err(GeomError::NonPositiveDualStar1 { edge: i });
            }
            star1_weighted.push(weighted);
        }

        Ok(Self {
            coords_par: parts.coords_par,
            coords_perp: parts.coords_perp,
            window_weight: parts.window_weight,
            star0: parts.star0,
            star0_weighted,
            edge_u: parts.edge_u,
            edge_v: parts.edge_v,
            star1: parts.star1,
            star1_weighted,
            diag_sum: parts.diag_sum,
            diag_sum_weighted: parts.diag_sum_weighted,
            face_ptr: parts.face_ptr,
            face_edges: parts.face_edges,
            star2: parts.star2,
            voronoi_div_err: parts.voronoi_div_err,
        })
    }

    /// 唯讀零拷貝 MeshView（sim-core 解耦 I/O 介面）。
    pub fn as_view(&self) -> MeshView<'_> {
        MeshView {
            coords_par: &self.coords_par,
            coords_perp: &self.coords_perp,
            window_weight: &self.window_weight,
            star0: &self.star0,
            edge_u: &self.edge_u,
            edge_v: &self.edge_v,
            star1: &self.star1,
        }
    }

    /// Paper 5 G1：Voronoi 閉合細胞散度誤差最大值（門檻 < 1e-14）。
    pub fn voronoi_divergence_error(&self) -> f64 {
        self.voronoi_div_err
    }

    /// 內域頂點數。
    pub fn vertex_count(&self) -> usize {
        self.coords_par.len()
    }

    /// 內域邊數。
    pub fn edge_count(&self) -> usize {
        self.edge_u.len()
    }

    /// 原始面（2-cell）數。
    pub fn face_count(&self) -> usize {
        self.face_ptr.len().saturating_sub(1)
    }

    /// 取第 face 個面的帶號邊參考切片（越界回傳 None）。
    pub fn face_edges_slice(&self, face: usize) -> Option<&[u32]> {
        if face + 1 >= self.face_ptr.len() {
            return None;
        }
        let start = self.face_ptr[face] as usize;
        let end = self.face_ptr[face + 1] as usize;
        self.face_edges.get(start..end)
    }

    /// 解碼面邊參考為 (edge_id, reversed)：reversed = false 表示面環行進方向與
    /// u -> v 同向（權重 +1），true 表示反向（權重 -1）。
    ///
    /// **合約**：`face_edges` 內的 u32 是打包碼而非邊索引，任何消費端
    /// （如 sim-fields 的 d1 算子）都必須經本 helper 解碼，嚴禁直接
    /// `edge_u[raw]` 直插。編碼為 `(edge_id << 1) | reversed_bit`，
    /// 支援 edge_id < 2^31。
    #[must_use]
    pub fn decode_face_edge(edge_ref: u32) -> (usize, bool) {
        ((edge_ref >> 1) as usize, edge_ref & 1 == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::DecMeshSnapshot;

    /// face_edges 打包碼：raw u32 不得直接當 edge 索引使用。
    #[test]
    fn decode_face_edge_round_trips_packed_reference() {
        for edge_id in [0usize, 1, 2, 17, 1_234_567] {
            for reversed in [false, true] {
                let raw = ((edge_id as u32) << 1) | u32::from(reversed);
                assert_eq!(DecMeshSnapshot::decode_face_edge(raw), (edge_id, reversed));
            }
        }
    }

    /// 反向位元只佔最低位；最高可支援 edge_id = 2^31 - 1。
    #[test]
    fn decode_face_edge_handles_max_supported_edge_id() {
        let max_edge = (u32::MAX >> 1) as usize;
        let raw = (u32::MAX >> 1) << 1 | 1;
        assert_eq!(DecMeshSnapshot::decode_face_edge(raw), (max_edge, true));
        assert_eq!(DecMeshSnapshot::decode_face_edge(0), (0, false));
        assert_eq!(DecMeshSnapshot::decode_face_edge(1), (0, true));
    }
}
