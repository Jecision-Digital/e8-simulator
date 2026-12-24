//! sim-search：Zone B 平行剪枝、高吞吐 I/O 與搜尋排程。
//!
//! 本 crate 嚴禁開啟 sim-oracle/blind-eval，由獨立的
//! cargo check -p sim-search --all-targets 門禁鎖死。
//!
//! E8SIM-6 模組：
//! - [`io`]：.e8bin / .e8meta.json / .e8mesh 零依賴二進位 I/O 與 Sink 實作；
//! - [`pipeline`]：幾何 -> Dirac/光子卡尺 -> 訓練裁判之單點／批次評測管線。
//!
//! E8SIM-7B 模組（feature 預設全關，未開時自動回退純 Rust 黃金核）：
//! - accel：Apple Accelerate / OpenBLAS FP64 後端與差分審計度量。
//!
//! E8SIM-10A 模組：
//! - [`sampling`]：零外部依賴確定性 Halton(2,3,5) 與幾何旋鈕掃描盒；
//! - [`dsi`]：Stage 1 幾何加權 ln(phi)-DSI 掃描（Q_geom、Pisot 週期、相子平均）。
//!
//! E8SIM-10B 模組（實驗即資料）：
//! - [`spec`]：`ExperimentSpec` 純資料結構、驗證與確定性網格推導（零 C-1 魔數）；
//! - [`pipeline`]：通用 spec 驅動的 Stage 1／2A／2B／2C 執行引擎。

// 加速 feature 互斥與平台防呆（編譯期而不是 linker 期）。
#[cfg(all(feature = "accel-accelerate", feature = "accel-openblas"))]
compile_error!(
    "accel-accelerate and accel-openblas are mutually exclusive; enable only one backend."
);
#[cfg(all(feature = "accel-accelerate", not(target_os = "macos")))]
compile_error!("accel-accelerate is macOS-only; use accel-openblas on Linux.");

pub mod backend;
pub mod dsi;
pub mod hash;
pub mod io;
pub mod manifest;
pub mod pipeline;
pub mod runtime;
pub mod sampling;
pub mod spec;

#[cfg(any(
    feature = "accel-accelerate",
    feature = "accel-cusolver",
    feature = "accel-openblas"
))]
pub mod accel;
pub mod suites;
pub mod vtu;

pub use suites::{
    c2_harmonic_rge, c3_dwave, cg3_self_gravity, cg_metric_probe, ch1_higgs_gravity,
    ch1b_mexican_hat, cm1_monopole, cqg_quantum_gravity, cs1_resonance_lightcone,
    cw1_zeeman_wavepacket, cw2_gauge_higgs, cw2_su2_monopole,
};

pub use backend::ComputeBackend;
pub use dsi::{
    mean_diag_over_vol, phason_shifts, q_geom, scale_grid, scan_ln_phi_dsi, scan_ln_phi_dsi_bundle,
    stage0_probe, DsiConfig, DsiError, DsiScan, DsiScanBundle, Stage0Probe, DEFAULT_M_PH,
    DEFAULT_N_S, DEFAULT_PHASON_RADIUS, LN_PHI, PHI, Q_GEOM_DEFINITION,
};
pub use io::{
    DedupMeta, DsiMeta, E8BinReader, E8BinWriter, E8Meta, MeshBinReader, MeshBinWriter, PruningMode,
};
pub use pipeline::{
    apply_super_k_policy, deterministic_dsi_candidates, dsi_meta_for, dsi_pruning_mode,
    evaluate_canonical_batch, evaluate_canonical_point, evaluate_canonical_point_detailed,
    evaluate_stage1_dsi_batch, evaluate_stage1_dsi_point, measure_canonical_point,
    pruning_mode_for, score_measurement, CandidatePoint, DsiCandidate, DsiScanScope,
    PointDiagnostics, PointEvaluation, PointMeasurement, Stage1Evaluation, SuperKPolicy,
    SUPER_K_TAU_P_LOWER_BOUND_YEARS,
};
pub use runtime::{
    eta_seconds, run_budgeted_stage, Checkpoint, DedupCache, DedupStats, NoProgress, PoolConfig,
    ProgressSink, RuntimeConfig, RuntimeError, RuntimePools, StageBudget, StageOutcome,
    StageStatus, StderrProgress, CHECKPOINT_KEY_BYTES, CHECKPOINT_MAGIC, CHECKPOINT_MAX_VALUES,
    CHECKPOINT_RECORD_BYTES,
};
pub use sampling::{halton, halton3, lerp_range, GeomScanBox};
pub use spec::{
    C2Spec, C3Spec, ExperimentSpec, G2Spec, G3Spec, GeometrySpec, M1Spec, SchemeKind, SpecError,
    Stage1Spec, Stage2Spec, SuiteSpec, SPEC_SCHEMA_VERSION,
};

/// 本 crate 在 workspace 中的名稱。
pub const CRATE_NAME: &str = "sim-search";

/// 四個上游 workspace crate 名稱（編譯期煙霧：依賴全數接線）。
pub const UPSTREAM_CRATES: [&str; 4] = [
    sim_core::CRATE_NAME,
    sim_geom::CRATE_NAME,
    sim_fields::CRATE_NAME,
    sim_oracle::CRATE_NAME,
];

/// Zone B 外部依賴（rayon）接線煙霧：平行加總。
pub fn parallel_sum(values: &[f64]) -> f64 {
    use rayon::prelude::*;
    values.par_iter().copied().sum()
}

#[cfg(test)]
mod tests {
    use super::{parallel_sum, CRATE_NAME, UPSTREAM_CRATES};

    #[test]
    fn rayon_external_dependency_is_wired() {
        let sum = parallel_sum(&[1.0, 2.0, 3.0]);
        assert!((sum - 6.0).abs() < f64::EPSILON);
    }

    #[test]
    fn upstream_workspace_crates_are_wired() {
        assert_eq!(CRATE_NAME, "sim-search");
        assert_eq!(
            UPSTREAM_CRATES,
            ["sim-core", "sim-geom", "sim-fields", "sim-oracle"]
        );
    }
}
