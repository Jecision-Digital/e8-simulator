#![forbid(unsafe_code)]
//! sim-oracle：Zone A 實驗規約層（觀測裁判所與盲測評分）。
//!
//! 盲測程式碼僅在 blind-eval feature 開啟時參與編譯；sim-search 嚴禁開啟此 feature。
//!
//! 物理裁判所（E8SIM-5）只由 phase13 四檔 Paper-4 稽核抽取，全部為純函式、
//! 零外部依賴、無 I/O：
//! - [`rge`]：兩圈 Machacek-Vaughn 規範 RGE 與 PS-3 基線。
//! - [`proton_decay`]：精確 `(pi/4)` d=6 質子衰變（Aoki 2017 `W0 = -0.131 GeV^2`）。
//! - [`nufit`]：NuFIT 6.0 官方投影表與 strict max-of-marginals。
//! - [`delta_neff`]：精確 Fermi-Dirac 鏡像電漿 `Delta N_eff`。
//! - [`training_oracle`]：數值閘門與物理 chi^2 嚴格分離的 `TrainingOracle` 實作。

#[cfg(feature = "blind-eval")]
pub mod blind;

pub mod delta_neff;
pub mod nufit;
pub mod proton_decay;
pub mod rge;
pub mod training_oracle;

pub use training_oracle::{
    ObservableTarget, OracleTargets, Paper4TrainingOracle, TrainingOracleConfig,
};

/// 本 crate 在 workspace 中的名稱。
pub const CRATE_NAME: &str = "sim-oracle";

/// 上游 core crate 名稱。
pub use sim_core::CRATE_NAME as CORE_CRATE_NAME;
