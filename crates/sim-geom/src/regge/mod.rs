//! Zone A Layer 3：內稟動態 Regge 幾何（`sim-v0.7` W1 純加法模組）。
//!
//! 本模組只依賴 `sim-core` 與既有 `sim-geom::lattice` 的公開 API，
//! 不修改 `lattice.rs`／`engine.rs`／`snapshot.rs` 任何一行。
//! 所有幾何量只依賴邊長（或對數邊長），完全不使用環境座標：
//! 建好 `SimplicialComplex` 拓撲後，體積／面積／二面角／虧角與作用量皆為純內稟。

use core::fmt;

pub mod action;
pub mod complex;
pub mod simplex;

pub use action::{
    evaluate_action, evaluate_action_and_gradient, ReggeActionParams, ReggeEvaluation,
};
pub use complex::SimplicialComplex;
pub use simplex::{simplex_geom, simplex_geom_and_derivs, SimplexDerivs, SimplexGeom};

/// Regge 模組的型別化錯誤（無 panic、無 `unwrap`）。
#[derive(Debug, Clone, PartialEq)]
pub enum ReggeError {
    /// 四面體退化：Gram 矩陣未通過 Sylvester 正定檢定或行列式低於門檻。
    DegenerateSimplex {
        /// 四面體索引（單體獨立呼叫時為 0）。
        tet: usize,
        /// 實測 Gram 行列式。
        det_g: f64,
    },
    /// 對數邊長非有限或超出安全界（|sigma| > 300）。
    NonFiniteLength {
        /// 邊索引。
        edge: usize,
        /// 實測對數邊長。
        sigma: f64,
    },
    /// 對數邊長數量與複形邊數不符。
    LengthCountMismatch {
        /// 複形邊數。
        expected: usize,
        /// 傳入的長度數量。
        got: usize,
    },
    /// 建構結果為空（無任何合法四面體）。
    EmptyComplex,
    /// 三角形共享次數不是 1 或 2：非流形複形。
    NonManifoldFace {
        /// 第幾個不重複三角形（排序後位置）。
        triangle: usize,
        /// 實際共享次數。
        count: u32,
    },
    /// 參數非法（非有限、非正或超出允許範圍）。
    InvalidParameter {
        /// 參數名稱。
        what: &'static str,
    },
}

impl fmt::Display for ReggeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DegenerateSimplex { tet, det_g } => {
                write!(f, "degenerate simplex at tet {tet}: det G = {det_g:e}")
            }
            Self::NonFiniteLength { edge, sigma } => {
                write!(f, "non-finite log length at edge {edge}: sigma = {sigma:e}")
            }
            Self::LengthCountMismatch { expected, got } => {
                write!(f, "length count mismatch: expected {expected}, got {got}")
            }
            Self::EmptyComplex => write!(f, "simplicial complex is empty"),
            Self::NonManifoldFace { triangle, count } => {
                write!(f, "non-manifold face {triangle}: shared by {count} tets")
            }
            Self::InvalidParameter { what } => write!(f, "invalid parameter: {what}"),
        }
    }
}

impl std::error::Error for ReggeError {}
