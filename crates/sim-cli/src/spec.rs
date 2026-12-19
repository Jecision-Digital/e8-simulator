//! E8SIM-10B：`sim-cli` 的實驗設定檔薄殼。
//!
//! TOML 子集解析器與 `ExperimentSpecLoader` 介面位於 `sim-search::spec`
//! （Zone B 通用引擎，零外部依賴）；本模組只做 re-export，方便 CLI 端使用
//! 與未來替換載入器（JSON / Web Playground）時保持呼叫端不變。

pub use sim_search::spec::{ExperimentSpecLoader, TomlSubsetLoader};
