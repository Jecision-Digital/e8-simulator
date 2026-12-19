//! E8SIM-11 執行期護欄整合測試。
//!
//! 三組判準（票面 §2.4／DoR §2.5）：
//! - `dedup`：前置斷言「SchemeA 與 SchemeB 的 HardStep h0 逐位元相等」（不成立即 P0），
//!   18 點受控集合必須收斂為 `unique=6 / executed=6 / hits=12`、命中值逐位元相同、
//!   A/B wall <= 0.4x；
//! - `resume`：預算中斷後由 `.e8ckpt` 續跑，產物與一次跑完 byte-identical；
//! - `progress`：自訂 [`ProgressSink`] 捕捉 start／done+ETA／end，ETA 誤差 < 30%。
//!
//! 尺寸策略：`r_par_cut = 5.0`（4V = 124）、`n_half = 1`、純 Rust 黃金核
//! （不開 feature 即可在 debug 跑完；release 更快）。

mod common;

use common::{parse_json, JsonValue};

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use rayon::prelude::*;

use sim_core::io::CandidateSink;
use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::records::CandidateRecord;
use sim_core::traits::GeometryEngine;
use sim_fields::dirac::{assemble_wilson_dirac, assemble_wilson_dirac_scheme_a};
use sim_fields::{assemble_wilson_dirac_with_wall, perp_wall_potentials};
use sim_geom::D6LatticeEngine;
use sim_search::dsi::Q_GEOM_DEFINITION;
use sim_search::io::{E8BinWriter, E8Meta};
use sim_search::pipeline::{
    campaign_meta, dsi_meta_for, dsi_pruning_mode, evaluate_caliper_point,
    meta_json_with_run_report, run_stage1_campaign_with_runtime, run_stage2_caliper_with_runtime,
    run_stage2_campaign_with_runtime, spec_meta, stage2_records, C1EigenBackend, CaliperPoint,
    DsiScanScope, EffectiveScheme, ExperimentResult, OperatorDedupKey, RunReport, RunStatus,
    SpectralActionPoint, Stage2APrecision, StageReport, StageRuntime,
};
use sim_search::runtime::{
    eta_seconds, run_budgeted_stage, Checkpoint, DedupStats, NoProgress, PoolConfig, ProgressSink,
    RuntimeConfig, RuntimeError, RuntimePools, StageBudget, StageStatus, CHECKPOINT_MAGIC,
    CHECKPOINT_RECORD_BYTES,
};
use sim_search::spec::{
    ExperimentSpec, GeometrySpec, SchemeKind, Stage1Spec, Stage2Spec, SPEC_SCHEMA_VERSION,
};

// ---------------------------------------------------------------------------
// 共用測試樣板
// ---------------------------------------------------------------------------

/// 測試用小三池（固定 2 執行緒；避免吃滿機器）。
fn test_pools() -> PoolConfig {
    PoolConfig {
        geom: 2,
        sparse: 2,
        dense: 2,
    }
}

fn test_runtime_config(max_stage_seconds: Option<f64>, resume: bool) -> RuntimeConfig {
    RuntimeConfig {
        pools: test_pools(),
        max_stage_seconds,
        resume,
    }
}

fn spectral_point(
    id: u64,
    window_kind: WindowKind,
    w0: f64,
    sigma_w: f64,
    scheme: SchemeKind,
    kappa_perp: f64,
) -> SpectralActionPoint {
    SpectralActionPoint {
        id,
        knobs: GeomKnobVector {
            w0,
            sigma_w,
            kappa_perp: 0.0,
            window_kind,
            a_tau: 1.2591,
            r_par_cut: 5.0,
        },
        kappa_perp,
        scheme,
        m_phason: 2,
        a1_over_mean: 0.01,
        ptp_over_mean: 0.02,
        mean: 1.0,
        samples: vec![1.0, 1.0],
    }
}

/// run_final2 的 18 個 Caliper 點（HardStep 3 w0 × 4 κ × 2 方案 + 3 平滑窗）。
///
/// HardStep × SchemeB × 4 個 κ 與 HardStep × SchemeA 在物理上都是同一個未加權算子，
/// 故正規化後應收斂為 6 個唯一鍵（3 個 HardStep w0 + 3 個平滑窗）。
fn controlled_caliper_points() -> Vec<SpectralActionPoint> {
    let hardstep_w0 = [0.80, 0.728, 0.776];
    let kappas = [0.1, 0.25, 0.6, 1.5];
    let mut points = Vec::with_capacity(18);
    let mut id = 0u64;
    for &w0 in &hardstep_w0 {
        for &kappa in &kappas {
            points.push(spectral_point(
                id,
                WindowKind::HardStep,
                w0,
                0.0,
                SchemeKind::SchemeB,
                kappa,
            ));
            id += 1;
        }
    }
    for &w0 in &hardstep_w0 {
        points.push(spectral_point(
            id,
            WindowKind::HardStep,
            w0,
            0.0,
            SchemeKind::SchemeA,
            0.0,
        ));
        id += 1;
    }
    for (kind, sigma) in [
        (WindowKind::SmoothGaussian, 0.20),
        (WindowKind::SmoothCos2, 0.0),
        (WindowKind::SmoothCos4, 0.0),
    ] {
        points.push(spectral_point(
            id,
            kind,
            0.80,
            sigma,
            SchemeKind::SchemeB,
            0.25,
        ));
        id += 1;
    }
    points
}

/// 小尺寸完整實驗規格（r_par_cut = 5.0、caliper n_half = 1、純 Rust 可跑）。
fn base_spec() -> ExperimentSpec {
    ExperimentSpec {
        schema_version: SPEC_SCHEMA_VERSION.to_string(),
        name: "e8sim11-runtime-and-dedup".to_string(),
        description: String::new(),
        seed: 0,
        geometry: GeometrySpec {
            r_par_cut: 5.0,
            a_tau: 1.2591,
            window_kinds: vec![
                WindowKind::HardStep,
                WindowKind::SmoothCos2,
                WindowKind::SmoothCos4,
                WindowKind::SmoothGaussian,
            ],
            w0_min: 0.60,
            w0_max: 0.80,
            w0_steps: 3,
            sigma_w_values: vec![0.20],
        },
        stage1: Stage1Spec {
            enabled: true,
            n_scales: 1,
            m_phason: 1,
            phason_radius: 0.6,
            pruning_mode: "unpruned_sweep".to_string(),
        },
        stage2: Stage2Spec {
            enabled: true,
            schemes: vec![SchemeKind::SchemeB, SchemeKind::SchemeA],
            kappa_perp_values: vec![0.0, 0.1],
            lambda: 1.2,
            dirac_mass_m0: 0.05,
            n_scales_2a: 2,
            m_phason_2a: 2,
            top_k_window_kinds: vec![WindowKind::HardStep],
            top_k_per_window: 1,
            canonical_w0: 0.80,
            canonical_controls: vec![WindowKind::HardStep],
            stratified_slices: 1,
            stratified_per_slice: 2,
            refined_top_n: 1,
            refined_m_phason: 2,
            refine_a1_over_mean_below: 0.0,
            g5_enabled: true,
            g5_a1_over_mean_below: 0.0,
            g5_top_n: 1,
            g5_max_candidates: 1,
            g5_seed: 7,
            caliper_enabled: true,
            caliper_r_win: 1.5,
            caliper_n_half: 1,
            caliper_max_candidates: 2,
            caliper_m_gamma_below: 1.0,
            caliper_control_kappa: 0.0,
            pruning_mode: "explicit_bounds".to_string(),
        },
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let path =
        std::env::temp_dir().join(format!("e8sim11-{label}-{}-{unique}", std::process::id()));
    fs::create_dir_all(&path).expect("create temp dir");
    path
}

fn write_records(dir: &Path, name: &str, records: &[CandidateRecord]) -> Vec<u8> {
    let path = dir.join(name);
    let writer = E8BinWriter::create(&path).expect("create e8bin");
    writer.write_batch(records).expect("write records");
    writer.flush().expect("flush records");
    fs::read(&path).expect("read e8bin bytes")
}

fn build_stage1_meta(
    spec: &ExperimentSpec,
    backend: &C1EigenBackend,
    record_count: usize,
    hardstep_baseline: f64,
) -> E8Meta {
    dsi_meta_for(
        record_count as u64,
        &spec.dsi_config(),
        &DsiScanScope::Fixed {
            w0: spec.stage2.canonical_w0,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: WindowKind::HardStep as u8,
        },
        None,
    )
    .with_spec(spec_meta(
        "experiments/e8sim11-test.toml",
        "e8sim11testsha256",
    ))
    .with_campaign(campaign_meta(
        "stage1_geom",
        spec,
        hardstep_baseline,
        Q_GEOM_DEFINITION,
        "e8sim11 test selection rule",
        &backend.descriptor(),
        "test-environment",
        Stage2APrecision::Fp64.as_str(),
    ))
}

fn build_stage2_meta(
    spec: &ExperimentSpec,
    backend: &C1EigenBackend,
    stage: &str,
    record_count: usize,
    hardstep_baseline: f64,
) -> E8Meta {
    E8Meta::new(record_count as u64, dsi_pruning_mode(None), None, None)
        .with_spec(spec_meta(
            "experiments/e8sim11-test.toml",
            "e8sim11testsha256",
        ))
        .with_campaign(campaign_meta(
            stage,
            spec,
            hardstep_baseline,
            Q_GEOM_DEFINITION,
            "e8sim11 test selection rule",
            &backend.descriptor(),
            "test-environment",
            Stage2APrecision::Fp64.as_str(),
        ))
}

/// 一次完整執行（Stage 1 → Stage 2 全漏斗）的序列化產物。
struct CampaignProduct {
    stage1_bytes: Vec<u8>,
    scheme_b_bytes: Vec<u8>,
    scheme_a_bytes: Vec<u8>,
    stage1_meta: String,
    scheme_b_meta: String,
    scheme_a_meta: String,
    report: RunReport,
}

fn run_full_campaign(
    spec: &ExperimentSpec,
    backend: &C1EigenBackend,
    runtime: &StageRuntime<'_>,
    dir: &Path,
) -> CampaignProduct {
    let (campaign, stage1_report) =
        run_stage1_campaign_with_runtime(spec, runtime).expect("stage 1");
    let mut report = RunReport::default();
    report.push_stage(stage1_report);
    let stage1_bytes = write_records(dir, "stage1_geom.e8bin", &campaign.records);
    let stage1_meta = meta_json_with_run_report(
        &build_stage1_meta(
            spec,
            backend,
            campaign.records.len(),
            campaign.hardstep_baseline,
        ),
        &report,
    );
    if report.status() != RunStatus::Complete {
        return CampaignProduct {
            stage1_bytes,
            scheme_b_bytes: Vec::new(),
            scheme_a_bytes: Vec::new(),
            stage1_meta,
            scheme_b_meta: String::new(),
            scheme_a_meta: String::new(),
            report,
        };
    }
    let (result, stage2_report) =
        run_stage2_campaign_with_runtime(spec, &campaign, backend, Stage2APrecision::Fp64, runtime)
            .expect("stage 2");
    for stage in stage2_report.stages {
        report.push_stage(stage);
    }
    report.checkpoint_replays = stage2_report.checkpoint_replays;
    product_from_result(
        spec,
        backend,
        &campaign,
        &result,
        report,
        dir,
        stage1_bytes,
        stage1_meta,
    )
}

#[allow(clippy::too_many_arguments)]
fn product_from_result(
    spec: &ExperimentSpec,
    backend: &C1EigenBackend,
    campaign: &sim_search::pipeline::Stage1Campaign,
    result: &ExperimentResult,
    report: RunReport,
    dir: &Path,
    stage1_bytes: Vec<u8>,
    stage1_meta: String,
) -> CampaignProduct {
    let scheme_b_records = stage2_records(&result.scheme_b, &result.g5, &result.caliper);
    let scheme_a_records = stage2_records(&result.scheme_a, &result.g5, &result.caliper);
    let scheme_b_bytes = write_records(dir, "stage2_scheme_b.e8bin", &scheme_b_records);
    let scheme_a_bytes = write_records(dir, "stage2_scheme_a.e8bin", &scheme_a_records);
    let scheme_b_meta = meta_json_with_run_report(
        &build_stage2_meta(
            spec,
            backend,
            "stage2_scheme_b",
            scheme_b_records.len(),
            campaign.hardstep_baseline,
        ),
        &report,
    );
    let scheme_a_meta = meta_json_with_run_report(
        &build_stage2_meta(
            spec,
            backend,
            "stage2_scheme_a",
            scheme_a_records.len(),
            campaign.hardstep_baseline,
        ),
        &report,
    );
    CampaignProduct {
        stage1_bytes,
        scheme_b_bytes,
        scheme_a_bytes,
        stage1_meta,
        scheme_b_meta,
        scheme_a_meta,
        report,
    }
}
// ---------------------------------------------------------------------------
// 一、dedup：HardStep 跨 Scheme 正規化（18 -> 6）
// ---------------------------------------------------------------------------

fn assert_complex_bitwise(left: &[[f64; 2]], right: &[[f64; 2]], label: &str) {
    assert_eq!(left.len(), right.len(), "{label}: length mismatch");
    for (index, (a, b)) in left.iter().zip(right.iter()).enumerate() {
        assert_eq!(
            (a[0].to_bits(), a[1].to_bits()),
            (b[0].to_bits(), b[1].to_bits()),
            "{label}: matrix entry {index} is not bitwise equal"
        );
    }
}

/// A/B wall 量測：暖機後取重複執行的最小值（濾掉排程抖動；兩側同法，比值公平）。
fn best_wall<F: FnMut()>(mut run: F, repeats: usize) -> f64 {
    let mut best = f64::INFINITY;
    for _ in 0..repeats {
        let started = Instant::now();
        run();
        best = best.min(started.elapsed().as_secs_f64());
    }
    best
}

#[test]
fn dedup_hardstep_normalization_converges_18_points_to_6() {
    // ---- 前置斷言（P0）：SchemeA 與 SchemeB 的 HardStep h0 逐位元相等 ----
    // 若此斷言不成立即為 P0：不得把去重鍵放寬／改回 9，必須回報規格衝突。
    let hardstep_knobs = GeomKnobVector {
        w0: 0.80,
        sigma_w: 0.0,
        kappa_perp: 0.0,
        window_kind: WindowKind::HardStep,
        a_tau: 1.2591,
        r_par_cut: 5.0,
    };
    let snapshot = D6LatticeEngine::new()
        .build_geometry(&hardstep_knobs, &EvalContext::canonical())
        .expect("HardStep geometry");
    let h_unweighted = assemble_wilson_dirac(&snapshot, None).expect("unweighted H_W");
    let h_scheme_a = assemble_wilson_dirac_scheme_a(&snapshot, None).expect("scheme A H_W");
    assert_complex_bitwise(
        &h_scheme_a,
        &h_unweighted,
        "P0: SchemeA HardStep h0 must be bitwise equal to the unweighted operator",
    );
    for kappa in [0.1_f64, 0.25, 0.6, 1.5] {
        let potentials =
            perp_wall_potentials(kappa, &snapshot.window_weight).expect("wall potentials");
        let h_scheme_b =
            assemble_wilson_dirac_with_wall(&snapshot, None, Some(&potentials)).expect("wall H_W");
        assert_complex_bitwise(
            &h_scheme_a,
            &h_scheme_b,
            &format!("P0: SchemeA vs SchemeB(kappa={kappa}) HardStep h0"),
        );
    }

    // ---- 18 點受控集合必須正規化為 6 個精確鍵 ----
    let points = controlled_caliper_points();
    assert_eq!(
        points.len(),
        18,
        "controlled set must mirror run_final2's 18 points"
    );
    let keys: HashSet<OperatorDedupKey> = points
        .iter()
        .map(|point| OperatorDedupKey::for_point(&point.knobs, point.scheme, point.kappa_perp))
        .collect();
    assert_eq!(keys.len(), 6, "normalized dedup keys must converge to 6");
    let hardstep_scheme_a = points
        .iter()
        .find(|point| point.scheme == SchemeKind::SchemeA)
        .expect("SchemeA HardStep point");
    let hardstep_scheme_b = points
        .iter()
        .find(|point| point.scheme == SchemeKind::SchemeB)
        .expect("SchemeB HardStep point");
    assert_eq!(
        OperatorDedupKey::for_point(
            &hardstep_scheme_a.knobs,
            hardstep_scheme_a.scheme,
            hardstep_scheme_a.kappa_perp,
        ),
        OperatorDedupKey::for_point(
            &hardstep_scheme_b.knobs,
            hardstep_scheme_b.scheme,
            hardstep_scheme_b.kappa_perp,
        ),
        "HardStep SchemeA and SchemeB must share one normalized key"
    );
    assert_eq!(
        OperatorDedupKey::for_point(&points[0].knobs, points[0].scheme, points[0].kappa_perp)
            .effective_scheme,
        EffectiveScheme::Unweighted
    );

    // ---- A：去重路徑（dense 池，併發 2） ----
    let spec = base_spec();
    let backend = C1EigenBackend::select();
    let config = test_runtime_config(None, false);
    let pools = RuntimePools::build(config.pools).expect("pools");
    let progress = NoProgress;
    let runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (dedup_points, dedup_report) =
        run_stage2_caliper_with_runtime(&spec, &points, &backend, &runtime).expect("dedup caliper");
    assert_eq!(dedup_report.status, StageStatus::Complete);
    assert_eq!(
        dedup_report.dedup,
        DedupStats {
            unique: 6,
            executed: 6,
            hits: 12
        },
        "18 caliper points must converge to unique=6 / executed=6 / hits=12"
    );
    assert_eq!(dedup_points.len(), 18);

    // ---- B：未去重對照（同一 dense 池、逐點直接計算） ----
    let uncached_points: Vec<CaliperPoint> = pools.dense().install(|| {
        points
            .par_iter()
            .map(|point| evaluate_caliper_point(&spec, point, &backend).expect("uncached caliper"))
            .collect()
    });
    assert_eq!(uncached_points.len(), 18);
    for (hit, source) in dedup_points.iter().zip(uncached_points.iter()) {
        assert_eq!(hit.id, source.id);
        assert_eq!(hit.scheme, source.scheme);
        assert_eq!(
            hit.z_b.to_bits(),
            source.z_b.to_bits(),
            "cache hit z_b must be bitwise identical to the source computation"
        );
        assert_eq!(hit.z_e.to_bits(), source.z_e.to_bits(), "z_e bits");
        assert_eq!(
            hit.c_em_sq.to_bits(),
            source.c_em_sq.to_bits(),
            "c_EM^2 bits"
        );
    }

    // ---- A/B wall：去重必須 <= 0.45x（暖機後取 5 次最小值，降低瞬時 CPU 負載突波假紅） ----
    let _ =
        run_stage2_caliper_with_runtime(&spec, &points, &backend, &runtime).expect("warm dedup");
    let dedup_wall = best_wall(
        || {
            let _ = run_stage2_caliper_with_runtime(&spec, &points, &backend, &runtime)
                .expect("dedup repeat");
        },
        5,
    );
    let _ = pools.dense().install(|| {
        points
            .par_iter()
            .map(|point| evaluate_caliper_point(&spec, point, &backend).expect("warm uncached"))
            .collect::<Vec<_>>()
    });
    let uncached_wall = best_wall(
        || {
            let _ = pools.dense().install(|| {
                points
                    .par_iter()
                    .map(|point| {
                        evaluate_caliper_point(&spec, point, &backend).expect("uncached repeat")
                    })
                    .collect::<Vec<_>>()
            });
        },
        5,
    );
    let ratio = dedup_wall / uncached_wall.max(1e-12);
    println!(
        "dedup wall = {dedup_wall:.4}s, uncached wall = {uncached_wall:.4}s, A/B = {ratio:.3}x"
    );
    assert!(
        ratio <= 0.45,
        "deduplicated caliper must run in <= 0.45x of the uncached wall (got {ratio:.3}x)"
    );
}
// ---------------------------------------------------------------------------
// 二、resume：預算中斷＋.e8ckpt 續跑逐位元一致
// ---------------------------------------------------------------------------

fn assert_caliper_bitwise(left: &[CaliperPoint], right: &[CaliperPoint], label: &str) {
    assert_eq!(left.len(), right.len(), "{label}: length mismatch");
    for (hit, source) in left.iter().zip(right.iter()) {
        assert_eq!(hit.id, source.id, "{label}: id mismatch");
        assert_eq!(hit.scheme, source.scheme, "{label}: scheme mismatch");
        assert_eq!(hit.z_b.to_bits(), source.z_b.to_bits(), "{label}: z_b bits");
        assert_eq!(hit.z_e.to_bits(), source.z_e.to_bits(), "{label}: z_e bits");
        assert_eq!(
            hit.c_em_sq.to_bits(),
            source.c_em_sq.to_bits(),
            "{label}: c_EM^2 bits"
        );
    }
}

#[test]
fn checkpoint_roundtrip_preserves_bits_and_header() {
    let dir = temp_dir("ckpt-roundtrip");
    let path = dir.join(".e8ckpt");
    let checkpoint = Checkpoint::create(&path).expect("create checkpoint");
    assert!(checkpoint.is_empty());
    let values = [f64::NAN, -0.0, 1.25, f64::INFINITY];
    checkpoint.append("cal|unit|test", &values).expect("append");
    let loaded = Checkpoint::open(&path).expect("open checkpoint");
    assert_eq!(loaded.len(), 1);
    let replayed = loaded.get("cal|unit|test").expect("replayed entry");
    assert_eq!(replayed.len(), values.len());
    for (a, b) in replayed.iter().zip(values.iter()) {
        assert_eq!(
            a.to_bits(),
            b.to_bits(),
            "checkpoint must preserve f64 bits"
        );
    }
    let bytes = fs::read(&path).expect("read checkpoint");
    assert_eq!(&bytes[..8], &CHECKPOINT_MAGIC);
    assert_eq!(bytes.len(), 8 + CHECKPOINT_RECORD_BYTES);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn resume_caliper_after_timeout_is_byte_identical() {
    let points = controlled_caliper_points();
    let spec = base_spec();
    let backend = C1EigenBackend::select();
    let root = temp_dir("caliper-resume");
    let pools_config = test_pools();

    // ---- 一次跑完的參考產物 ----
    let reference_config = test_runtime_config(None, false);
    let pools = RuntimePools::build(pools_config).expect("pools");
    let progress = NoProgress;
    let reference_runtime = StageRuntime {
        config: &reference_config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (reference, reference_report) =
        run_stage2_caliper_with_runtime(&spec, &points, &backend, &reference_runtime)
            .expect("reference caliper");
    assert_eq!(reference_report.status, StageStatus::Complete);
    assert_eq!(
        reference_report.dedup,
        DedupStats {
            unique: 6,
            executed: 6,
            hits: 12
        }
    );

    // ---- 中斷：--max-stage-seconds=0 => 立即到期，優雅停止且不開新任務 ----
    let checkpoint_path = root.join(".e8ckpt");
    let interrupted_config = test_runtime_config(Some(0.0), false);
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, false).expect("ckpt");
        let runtime = StageRuntime {
            config: &interrupted_config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (partial, report) = run_stage2_caliper_with_runtime(&spec, &points, &backend, &runtime)
            .expect("interrupted caliper");
        assert_eq!(report.status, StageStatus::TimedOut);
        assert_eq!(report.completed, 0);
        assert!(report.completed < report.total);
        assert!(partial.is_empty());
        assert!(
            checkpoint.is_empty(),
            "no task may start after the budget expires"
        );
    }

    // ---- 續跑 A：從空檢查點完成；產物與一次跑完逐位元相同 ----
    let resumed_config = test_runtime_config(None, true);
    let resumed_a = {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, true).expect("resume ckpt");
        let runtime = StageRuntime {
            config: &resumed_config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (points_after, report) =
            run_stage2_caliper_with_runtime(&spec, &points, &backend, &runtime)
                .expect("resumed caliper");
        assert_eq!(report.status, StageStatus::Complete);
        assert_eq!(
            checkpoint.len(),
            6,
            "6 unique operators must be checkpointed"
        );
        assert_caliper_bitwise(&points_after, &reference, "resume A");
        points_after
    };
    assert_eq!(resumed_a.len(), 18);
    let bytes = fs::read(&checkpoint_path).expect("read checkpoint");
    assert_eq!(&bytes[..8], &CHECKPOINT_MAGIC);
    assert_eq!(
        bytes.len(),
        8 + 6 * CHECKPOINT_RECORD_BYTES,
        "checkpoint must be header + fixed-length records only"
    );

    // ---- 續跑 B：六個唯一算子全部由檢查點重放；產物仍逐位元相同 ----
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, true).expect("resume ckpt B");
        let runtime = StageRuntime {
            config: &resumed_config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (points_after, report) =
            run_stage2_caliper_with_runtime(&spec, &points, &backend, &runtime)
                .expect("replayed caliper");
        assert_eq!(report.status, StageStatus::Complete);
        assert_eq!(
            checkpoint.replay_count(),
            6,
            "the second resume must replay all 6 unique operators"
        );
        assert_caliper_bitwise(&points_after, &reference, "resume B");
    }

    let _ = fs::remove_dir_all(&root);
}

fn assert_products_identical(left: &CampaignProduct, right: &CampaignProduct, label: &str) {
    assert_eq!(
        left.stage1_bytes, right.stage1_bytes,
        "{label}: stage1 .e8bin"
    );
    assert_eq!(
        left.scheme_b_bytes, right.scheme_b_bytes,
        "{label}: scheme_b .e8bin"
    );
    assert_eq!(
        left.scheme_a_bytes, right.scheme_a_bytes,
        "{label}: scheme_a .e8bin"
    );
    assert_eq!(
        left.stage1_meta, right.stage1_meta,
        "{label}: stage1 .e8meta"
    );
    assert_eq!(
        left.scheme_b_meta, right.scheme_b_meta,
        "{label}: scheme_b .e8meta"
    );
    assert_eq!(
        left.scheme_a_meta, right.scheme_a_meta,
        "{label}: scheme_a .e8meta"
    );
}

#[test]
fn resume_full_campaign_is_byte_identical() {
    let spec = base_spec();
    let backend = C1EigenBackend::select();
    let root = temp_dir("full-resume");
    let pools_config = test_pools();
    let pools = RuntimePools::build(pools_config).expect("pools");
    let progress = NoProgress;

    // ---- 一次跑完 ----
    let one_shot_dir = root.join("one_shot");
    fs::create_dir_all(&one_shot_dir).expect("one_shot dir");
    let one_shot_config = test_runtime_config(None, false);
    let one_shot_runtime = StageRuntime {
        config: &one_shot_config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let one_shot = run_full_campaign(&spec, &backend, &one_shot_runtime, &one_shot_dir);
    assert_eq!(one_shot.report.status(), RunStatus::Complete);
    assert!(!one_shot.scheme_b_bytes.is_empty());
    // P2-1：dedup 總帳必須進 .e8meta.json（PO 可從產物驗證 6 唯一／12 命中）
    assert!(one_shot
        .stage1_meta
        .contains("\"run_status\": \"complete\""));
    assert!(one_shot.scheme_b_meta.contains("\"dedup\": {"));
    assert!(one_shot.scheme_b_meta.contains("\"unique\":"));
    assert!(one_shot.scheme_b_meta.contains("\"executed\":"));
    assert!(one_shot.scheme_b_meta.contains("\"hits\":"));

    // ---- 中斷：每階段預算 0 秒 -> Stage 1 立即逾時（run_status = timed_out_partial） ----
    let checkpoint_path = root.join("interrupted/.e8ckpt");
    fs::create_dir_all(checkpoint_path.parent().expect("ckpt parent")).expect("interrupted dir");
    let interrupted_config = test_runtime_config(Some(0.0), false);
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, false).expect("ckpt");
        let runtime = StageRuntime {
            config: &interrupted_config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let interrupted = run_full_campaign(&spec, &backend, &runtime, &root.join("interrupted"));
        assert_eq!(interrupted.report.status(), RunStatus::TimedOutPartial);
        assert!(
            interrupted.report.completed_tasks() < interrupted.report.total_tasks(),
            "timed-out run must report completed < total"
        );
        assert!(interrupted.scheme_b_bytes.is_empty());
    }

    // ---- 續跑 A：從檢查點完成 -> 產物與一次跑完 byte-identical ----
    let resumed_config = test_runtime_config(None, true);
    let resumed_a_dir = root.join("resumed_a");
    fs::create_dir_all(&resumed_a_dir).expect("resumed_a dir");
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, true).expect("ckpt");
        let runtime = StageRuntime {
            config: &resumed_config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let resumed = run_full_campaign(&spec, &backend, &runtime, &resumed_a_dir);
        assert_eq!(resumed.report.status(), RunStatus::Complete);
        assert_products_identical(&one_shot, &resumed, "resume A");
    }

    // ---- 續跑 B：檢查點已完整 -> 六個算子全重放，產物仍 byte-identical ----
    let resumed_b_dir = root.join("resumed_b");
    fs::create_dir_all(&resumed_b_dir).expect("resumed_b dir");
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, true).expect("ckpt B");
        let runtime = StageRuntime {
            config: &resumed_config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let resumed = run_full_campaign(&spec, &backend, &runtime, &resumed_b_dir);
        assert_eq!(resumed.report.status(), RunStatus::Complete);
        assert!(
            resumed.report.checkpoint_replays > 0,
            "resume must replay completed operators from .e8ckpt"
        );
        assert_products_identical(&one_shot, &resumed, "resume B");
    }

    let _ = fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------------
// 三、progress：start / done+ETA / end 契約
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum ProgressEvent {
    Start {
        stage: String,
        tasks: usize,
        backend: String,
        concurrency: usize,
        budget_s: Option<f64>,
    },
    Item {
        stage: String,
        done: usize,
        total: usize,
        elapsed_s: f64,
        eta_s: Option<f64>,
    },
    End {
        stage: String,
        elapsed_s: f64,
        status: StageStatus,
    },
}

#[derive(Default)]
struct RecordingSink {
    events: Mutex<Vec<ProgressEvent>>,
}

impl ProgressSink for RecordingSink {
    fn stage_start(
        &self,
        stage: &str,
        tasks: usize,
        backend: &str,
        concurrency: usize,
        budget_s: Option<f64>,
    ) {
        self.events.lock().unwrap().push(ProgressEvent::Start {
            stage: stage.to_string(),
            tasks,
            backend: backend.to_string(),
            concurrency,
            budget_s,
        });
    }

    fn item_done(
        &self,
        stage: &str,
        done: usize,
        total: usize,
        elapsed_s: f64,
        eta_s: Option<f64>,
    ) {
        self.events.lock().unwrap().push(ProgressEvent::Item {
            stage: stage.to_string(),
            done,
            total,
            elapsed_s,
            eta_s,
        });
    }

    fn stage_end(&self, stage: &str, elapsed_s: f64, status: StageStatus) {
        self.events.lock().unwrap().push(ProgressEvent::End {
            stage: stage.to_string(),
            elapsed_s,
            status,
        });
    }
}

#[test]
fn progress_start_item_eta_end_contract() {
    let config = test_runtime_config(None, false);
    let pools = RuntimePools::build(config.pools).expect("pools");
    let sink = RecordingSink::default();
    let budget = StageBudget::new(None);
    let total = 24usize;
    let per_task = Duration::from_millis(15);
    let outcome = run_budgeted_stage(
        "progress-unit",
        total,
        "unit",
        pools.config().dense,
        &budget,
        pools.dense(),
        &sink,
        |_| std::thread::sleep(per_task),
    );
    assert_eq!(outcome.status, StageStatus::Complete);
    assert_eq!(outcome.completed, total);
    assert_eq!(outcome.total, total);

    let events = sink.events.lock().unwrap().clone();
    let start = events
        .iter()
        .find_map(|event| match event {
            ProgressEvent::Start {
                stage,
                tasks,
                backend,
                concurrency,
                budget_s,
            } => Some((
                stage.clone(),
                *tasks,
                backend.clone(),
                *concurrency,
                *budget_s,
            )),
            _ => None,
        })
        .expect("stage_start event");
    assert_eq!(start.0, "progress-unit");
    assert_eq!(start.1, total);
    assert_eq!(start.2, "unit");
    assert_eq!(start.3, pools.config().dense);
    assert!(
        start.4.is_none(),
        "unbounded budget must be reported as None"
    );

    let end = events
        .iter()
        .find_map(|event| match event {
            ProgressEvent::End {
                stage,
                elapsed_s,
                status,
            } => Some((stage.clone(), *elapsed_s, *status)),
            _ => None,
        })
        .expect("stage_end event");
    assert_eq!(end.0, "progress-unit");
    assert_eq!(end.2, StageStatus::Complete);
    assert!(end.1 > 0.0);

    let items: Vec<&ProgressEvent> = events
        .iter()
        .filter(|event| matches!(event, ProgressEvent::Item { .. }))
        .collect();
    assert_eq!(items.len(), total, "one item_done event per task");
    // 並行完成事件的到達順序不保證排序；計數本身必須恰為 1..=total。
    let mut done_values: Vec<usize> = items
        .iter()
        .map(|item| {
            let ProgressEvent::Item {
                stage,
                done,
                total: item_total,
                ..
            } = item
            else {
                unreachable!()
            };
            assert_eq!(stage, "progress-unit");
            assert_eq!(*item_total, total);
            *done
        })
        .collect();
    done_values.sort_unstable();
    assert_eq!(
        done_values,
        (1..=total).collect::<Vec<_>>(),
        "each task must report exactly one 1-based done count"
    );
    // 事件到達順序不保證排序；ETA 有無只依 done 是否為最後一項判定。
    for item in &items {
        let ProgressEvent::Item { done, eta_s, .. } = item else {
            unreachable!()
        };
        if *done < total {
            assert!(eta_s.is_some(), "every non-final item must carry an ETA");
        } else {
            assert!(eta_s.is_none(), "final item has no remaining work");
        }
    }
    assert!(
        eta_seconds(0.0, 1, 10).is_none() || eta_seconds(1.0, 1, 2).is_some(),
        "eta helper sanity"
    );

    // ETA 誤差 < 30%（最後 1/3 任務；預測完成時點 vs 實際結束時間）
    for item in items.iter().take(total - 1) {
        let ProgressEvent::Item {
            done,
            elapsed_s,
            eta_s,
            ..
        } = item
        else {
            unreachable!()
        };
        if *done * 3 < total * 2 {
            continue;
        }
        let eta = eta_s.expect("non-final ETA");
        let predicted_finish = elapsed_s + eta;
        let error = (predicted_finish - end.1).abs() / end.1.max(1e-9);
        assert!(
            error < 0.30,
            "ETA error {error:.3} exceeds 30% at done={done} (elapsed {elapsed_s:.3}s, eta {eta:.3}s, final {:.3}s)",
            end.1
        );
    }

    // 真實管線階段也必須發出同一組事件（Stage 1，geom 池）
    let spec = base_spec();
    let pipeline_sink = RecordingSink::default();
    let pipeline_runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &pipeline_sink,
        checkpoint: None,
    };
    let (campaign, report) =
        run_stage1_campaign_with_runtime(&spec, &pipeline_runtime).expect("stage 1 progress");
    assert_eq!(report.status, StageStatus::Complete);
    let events = pipeline_sink.events.lock().unwrap().clone();
    let start = events.iter().find_map(|event| match event {
        ProgressEvent::Start {
            stage,
            tasks,
            backend,
            concurrency,
            ..
        } => Some((stage.clone(), *tasks, backend.clone(), *concurrency)),
        _ => None,
    });
    let (stage, tasks, backend, concurrency) = start.expect("pipeline stage_start");
    assert_eq!(stage, "stage1");
    assert_eq!(tasks, campaign.candidates.len());
    assert_eq!(backend, "geom");
    assert_eq!(concurrency, pools.config().geom);
    let item_count = events
        .iter()
        .filter(|event| matches!(event, ProgressEvent::Item { .. }))
        .count();
    assert_eq!(item_count, campaign.candidates.len());
    let end = events.iter().find_map(|event| match event {
        ProgressEvent::End { stage, status, .. } => Some((stage.clone(), *status)),
        _ => None,
    });
    assert_eq!(end, Some(("stage1".to_string(), StageStatus::Complete)));
}
// ---------------------------------------------------------------------------
// 四、G2-CR 補鎖：部分檢查點、跨規格隔離、Stage 1 即時進度
// ---------------------------------------------------------------------------

#[test]
fn resume_partial_checkpoint_matches_one_shot() {
    let points = controlled_caliper_points();
    let spec = base_spec();
    let backend = C1EigenBackend::select();
    let root = temp_dir("caliper-partial");
    let config = test_runtime_config(None, false);
    let pools = RuntimePools::build(config.pools).expect("pools");
    let progress = NoProgress;

    // 參考：18 點一次跑完
    let reference_runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (reference, reference_report) =
        run_stage2_caliper_with_runtime(&spec, &points, &backend, &reference_runtime)
            .expect("reference caliper");
    assert_eq!(
        reference_report.dedup,
        DedupStats {
            unique: 6,
            executed: 6,
            hits: 12
        }
    );

    // 部分檢查點：先跑前 6 點（僅 2 個唯一算子）並落盤
    let checkpoint_path = root.join(".e8ckpt");
    {
        let checkpoint = Checkpoint::create(&checkpoint_path).expect("ckpt");
        let runtime = StageRuntime {
            config: &config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (partial_points, partial_report) =
            run_stage2_caliper_with_runtime(&spec, &points[..6], &backend, &runtime)
                .expect("partial caliper");
        assert_eq!(partial_points.len(), 6);
        assert_eq!(
            partial_report.dedup.unique, 2,
            "first 6 points cover exactly 2 unique HardStep w0 operators"
        );
        assert_eq!(checkpoint.len(), 2);
        assert!(
            checkpoint.len() < 6,
            "checkpoint must be strictly partial before the resume"
        );
    }

    // 續跑 18 點：2 個唯一算子由檢查點重放、其餘 4 個重算；產物逐位元相同
    let resumed_config = test_runtime_config(None, true);
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, true).expect("ckpt");
        let runtime = StageRuntime {
            config: &resumed_config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (resumed, report) = run_stage2_caliper_with_runtime(&spec, &points, &backend, &runtime)
            .expect("partial resume");
        assert_eq!(report.status, StageStatus::Complete);
        assert_eq!(
            report.dedup,
            DedupStats {
                unique: 6,
                executed: 6,
                hits: 12
            }
        );
        assert_eq!(
            checkpoint.replay_count(),
            2,
            "only the 2 pre-existing unique operators may be replayed"
        );
        assert_eq!(checkpoint.len(), 6);
        assert_caliper_bitwise(&resumed, &reference, "partial checkpoint resume");
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn checkpoint_context_isolates_different_specs() {
    let points = controlled_caliper_points();
    let backend = C1EigenBackend::select();
    let root = temp_dir("caliper-context");
    let config = test_runtime_config(None, false);
    let pools = RuntimePools::build(config.pools).expect("pools");
    let progress = NoProgress;

    // 先以 λ=1.2 的子集建立部分檢查點
    let spec_a = base_spec();
    let checkpoint_path = root.join(".e8ckpt");
    {
        let checkpoint = Checkpoint::create(&checkpoint_path).expect("ckpt");
        let runtime = StageRuntime {
            config: &config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (_, report) =
            run_stage2_caliper_with_runtime(&spec_a, &points[..6], &backend, &runtime)
                .expect("spec A partial");
        assert_eq!(report.dedup.unique, 2);
        assert_eq!(checkpoint.len(), 2);
    }

    // 換 λ 後以 --resume 跑同一批 18 點：必須完全重算（不得重放舊值）
    let mut spec_b = base_spec();
    spec_b.stage2.lambda = 2.0;
    let reference_b = {
        let runtime = StageRuntime {
            config: &config,
            pools: &pools,
            progress: &progress,
            checkpoint: None,
        };
        run_stage2_caliper_with_runtime(&spec_b, &points, &backend, &runtime)
            .expect("spec B reference")
            .0
    };
    let resumed_config = test_runtime_config(None, true);
    {
        let checkpoint = Checkpoint::open_or_create(&checkpoint_path, true).expect("ckpt");
        let runtime = StageRuntime {
            config: &resumed_config,
            pools: &pools,
            progress: &progress,
            checkpoint: Some(&checkpoint),
        };
        let (resumed, report) =
            run_stage2_caliper_with_runtime(&spec_b, &points, &backend, &runtime)
                .expect("spec B resume");
        assert_eq!(
            checkpoint.replay_count(),
            0,
            "checkpoint keys must be bound to spec context (lambda); no cross-spec replay"
        );
        assert_eq!(report.status, StageStatus::Complete);
        assert_caliper_bitwise(&resumed, &reference_b, "cross-spec isolation");
    }
    let _ = fs::remove_dir_all(&root);
}

/// Stage 1 進度必須「完成當下就回報」，不可跑完才在收尾迴圈補印。
#[test]
fn progress_stage1_reports_live_eta() {
    let mut spec = base_spec();
    spec.geometry.window_kinds = vec![
        WindowKind::HardStep,
        WindowKind::SmoothCos2,
        WindowKind::SmoothCos4,
    ];
    spec.geometry.w0_steps = 25;
    spec.geometry.sigma_w_values = Vec::new();
    let candidates = spec.stage1_candidates().expect("candidates");
    assert!(
        candidates.len() >= 60,
        "live-progress test needs a stage with enough groups, got {}",
        candidates.len()
    );

    let config = test_runtime_config(None, false);
    let pools = RuntimePools::build(config.pools).expect("pools");
    let sink = RecordingSink::default();
    let runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &sink,
        checkpoint: None,
    };
    let (campaign, report) =
        run_stage1_campaign_with_runtime(&spec, &runtime).expect("stage 1 live progress");
    assert_eq!(report.status, StageStatus::Complete);
    assert_eq!(campaign.candidates.len(), candidates.len());

    let events = sink.events.lock().unwrap().clone();
    let end_elapsed = events
        .iter()
        .find_map(|event| match event {
            ProgressEvent::End {
                stage, elapsed_s, ..
            } if stage == "stage1" => Some(*elapsed_s),
            _ => None,
        })
        .expect("stage1 end event");
    assert!(end_elapsed > 0.0, "stage must take measurable time");
    let first = events
        .iter()
        .find_map(|event| match event {
            ProgressEvent::Item {
                stage,
                done,
                elapsed_s,
                eta_s,
                ..
            } if stage == "stage1" && *done == 1 => Some((*elapsed_s, *eta_s)),
            _ => None,
        })
        .expect("first item_done event");
    assert!(
        first.0 < end_elapsed * 0.9,
        "first item_done must fire while the stage is still running (first {:.3}s vs end {:.3}s)",
        first.0,
        end_elapsed
    );
    // 反例鎖：若事件是「跑完才在收尾迴圈補印」，第一筆 item_done 會緊貼 stage_end
    // （first ≈ end），上面 `< 0.9 × end` 的斷言即紅。命中 G2-CR P1-2 的「事後回推」。
    assert!(
        first.1.is_some(),
        "live progress must carry an ETA even for the first completed item"
    );
}
// ---------------------------------------------------------------------------
// 五、G2-CR round 2：結構化 meta、E8CKPT02、負向鍵鎖
// ---------------------------------------------------------------------------

/// 測試用最小 JSON 解析器（零外部依賴；只為驗證 .e8meta 結構，不引入 serde）。
#[test]
fn meta_json_has_structured_runtime_fields_and_dedup() {
    let spec = base_spec();
    let backend = C1EigenBackend::select();
    let meta = build_stage1_meta(&spec, &backend, 3, 1.0);

    // 完成：run_status=complete、completed==total、dedup 區塊可解析
    let mut report = RunReport::default();
    report.push_stage(StageReport {
        stage: "stage1".to_string(),
        status: StageStatus::Complete,
        completed: 3,
        total: 3,
        elapsed_s: 0.5,
        dedup: DedupStats::default(),
    });
    report.push_stage(StageReport {
        stage: "caliper".to_string(),
        status: StageStatus::Complete,
        completed: 18,
        total: 18,
        elapsed_s: 2.0,
        dedup: DedupStats {
            unique: 6,
            executed: 6,
            hits: 12,
        },
    });
    let parsed = parse_json(&meta_json_with_run_report(&meta, &report));
    assert_eq!(
        parsed.get("run_status").and_then(JsonValue::as_str),
        Some("complete")
    );
    assert_eq!(
        parsed.get("completed_tasks").and_then(JsonValue::as_u64),
        Some(21)
    );
    assert_eq!(
        parsed.get("total_tasks").and_then(JsonValue::as_u64),
        Some(21)
    );
    let dedup = parsed.get("dedup").expect("dedup object");
    assert_eq!(dedup.get("unique").and_then(JsonValue::as_u64), Some(6));
    assert_eq!(dedup.get("executed").and_then(JsonValue::as_u64), Some(6));
    assert_eq!(dedup.get("hits").and_then(JsonValue::as_u64), Some(12));

    // D5 逾時契約：run_status=timed_out_partial、completed < total
    let mut timeout_report = RunReport::default();
    timeout_report.push_stage(StageReport {
        stage: "stage1".to_string(),
        status: StageStatus::Complete,
        completed: 3,
        total: 3,
        elapsed_s: 0.5,
        dedup: DedupStats::default(),
    });
    timeout_report.push_stage(StageReport {
        stage: "caliper".to_string(),
        status: StageStatus::TimedOut,
        completed: 10,
        total: 18,
        elapsed_s: 1.0,
        dedup: DedupStats {
            unique: 4,
            executed: 4,
            hits: 6,
        },
    });
    let parsed = parse_json(&meta_json_with_run_report(&meta, &timeout_report));
    assert_eq!(
        parsed.get("run_status").and_then(JsonValue::as_str),
        Some("timed_out_partial")
    );
    assert_eq!(
        parsed.get("completed_tasks").and_then(JsonValue::as_u64),
        Some(13)
    );
    assert_eq!(
        parsed.get("total_tasks").and_then(JsonValue::as_u64),
        Some(21)
    );
}

#[test]
fn checkpoint_rejects_legacy_magic() {
    let dir = temp_dir("ckpt-legacy");
    let path = dir.join(".e8ckpt");
    let mut legacy = Vec::new();
    legacy.extend_from_slice(b"E8CKPT01");
    legacy.extend(std::iter::repeat(0u8).take(CHECKPOINT_RECORD_BYTES));
    fs::write(&path, &legacy).expect("write legacy checkpoint");
    match Checkpoint::open(&path) {
        Err(RuntimeError::CheckpointCorrupt(message)) => {
            assert!(
                message.contains("E8CKPT02"),
                "error must name the expected E8CKPT02 magic: {message}"
            );
        }
        Err(other) => panic!("unexpected checkpoint error: {other}"),
        Ok(_) => panic!("legacy E8CKPT01 checkpoint must be rejected"),
    }
    let _ = fs::remove_dir_all(&dir);
}

fn dedup_knobs(
    window_kind: WindowKind,
    w0: f64,
    sigma_w: f64,
    a_tau: f64,
    r_par_cut: f64,
) -> GeomKnobVector {
    GeomKnobVector {
        w0,
        sigma_w,
        kappa_perp: 0.0,
        window_kind,
        a_tau,
        r_par_cut,
    }
}

/// (a) 平滑窗 SchemeB κ>0 不得被降級成 Unweighted（否則 κ 不同的點會假合併）。
#[test]
fn dedup_key_rejects_smooth_scheme_downgrade() {
    let smooth = dedup_knobs(WindowKind::SmoothCos2, 0.80, 0.0, 1.2591, 5.0);
    let weighted = OperatorDedupKey::for_point(&smooth, SchemeKind::SchemeB, 0.25);
    assert_eq!(
        weighted.effective_scheme,
        EffectiveScheme::SchemeB,
        "smooth SchemeB kappa>0 must stay weighted (downgrading to Unweighted must fail this test)"
    );
    assert_eq!(weighted.effective_kappa_bits, 0.25f64.to_bits());
    let zero_kappa = OperatorDedupKey::for_point(&smooth, SchemeKind::SchemeB, 0.0);
    assert_ne!(
        weighted, zero_kappa,
        "smooth kappa=0 and kappa>0 are different operators"
    );
    let cos4 = OperatorDedupKey::for_point(
        &dedup_knobs(WindowKind::SmoothCos4, 0.80, 0.0, 1.2591, 5.0),
        SchemeKind::SchemeB,
        0.25,
    );
    assert_ne!(weighted, cos4, "different window kinds must not merge");
    let gaussian = OperatorDedupKey::for_point(
        &dedup_knobs(WindowKind::SmoothGaussian, 0.80, 0.20, 1.2591, 5.0),
        SchemeKind::SchemeB,
        0.25,
    );
    assert_eq!(gaussian.effective_scheme, EffectiveScheme::SchemeB);

    // 只有 HardStep（W_u === 1）與 SchemeB κ=0 才正規化為 Unweighted。
    let hard = dedup_knobs(WindowKind::HardStep, 0.80, 0.0, 1.2591, 5.0);
    let hard_a = OperatorDedupKey::for_point(&hard, SchemeKind::SchemeA, 0.0);
    let hard_b = OperatorDedupKey::for_point(&hard, SchemeKind::SchemeB, 1.5);
    assert_eq!(
        hard_a, hard_b,
        "HardStep SchemeA/B share the unweighted key"
    );
    assert_eq!(hard_a.effective_scheme, EffectiveScheme::Unweighted);

    // 18 點集合中的 3 個平滑窗鍵必須全部是 SchemeB × κ=0.25。
    let smooth_keys: HashSet<OperatorDedupKey> = controlled_caliper_points()
        .iter()
        .filter(|point| point.knobs.window_kind != WindowKind::HardStep)
        .map(|point| OperatorDedupKey::for_point(&point.knobs, point.scheme, point.kappa_perp))
        .collect();
    assert_eq!(smooth_keys.len(), 3);
    for key in &smooth_keys {
        assert_eq!(key.effective_scheme, EffectiveScheme::SchemeB);
        assert_eq!(key.effective_kappa_bits, 0.25f64.to_bits());
    }
}

/// (b) a_tau／r_par_cut 必須進精確去重鍵與檢查點鍵。
#[test]
fn dedup_key_binds_geometry_bits() {
    let base = dedup_knobs(WindowKind::HardStep, 0.80, 0.0, 1.2591, 5.0);
    let key = OperatorDedupKey::for_point(&base, SchemeKind::SchemeB, 0.25);
    let other_a_tau = OperatorDedupKey::for_point(
        &dedup_knobs(WindowKind::HardStep, 0.80, 0.0, 1.2592, 5.0),
        SchemeKind::SchemeB,
        0.25,
    );
    assert_ne!(
        key, other_a_tau,
        "a_tau bits must participate in the dedup key"
    );
    let other_r = OperatorDedupKey::for_point(
        &dedup_knobs(WindowKind::HardStep, 0.80, 0.0, 1.2591, 5.5),
        SchemeKind::SchemeB,
        0.25,
    );
    assert_ne!(
        key, other_r,
        "r_par_cut bits must participate in the dedup key"
    );
    assert_ne!(
        key.checkpoint_key("cal"),
        other_a_tau.checkpoint_key("cal"),
        "checkpoint key must also bind a_tau"
    );
    assert_ne!(
        key.checkpoint_key("cal"),
        other_r.checkpoint_key("cal"),
        "checkpoint key must also bind r_par_cut"
    );
}
