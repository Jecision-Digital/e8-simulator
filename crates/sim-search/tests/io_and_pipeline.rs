//! E8SIM-6 sim-search 整合測試：.e8bin / .e8mesh 往返、Super-K 單邊政策與 Hyper-K 防漏。
//!
//! 測試資料一律為確定性合成資料（不含任何真實盲測金鑰或數值）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use rayon::prelude::*;

use sim_core::io::{CandidateSink, MeshFrameSink};
use sim_core::params::{EvalContext, GeomKnobVector};
use sim_core::records::{CandidateRecord, EvalStage, Verdict};
use sim_core::traits::{
    GeometryEngine, NumericalSanityGate, OracleReport, PhysicalObservables, TrainingOracle,
};
use sim_core::units::{CandidateId, Dimensionless, Years};
use sim_geom::D6LatticeEngine;
use sim_oracle::{ObservableTarget, OracleTargets, Paper4TrainingOracle, TrainingOracleConfig};
use sim_search::io::{
    E8BinReader, E8BinWriter, MemorySink, MeshBinReader, MeshBinWriter, MeshFrame,
};
use sim_search::pipeline::{
    apply_super_k_policy, evaluate_canonical_batch, measure_canonical_point, score_measurement,
    CandidatePoint, PointDiagnostics, PointMeasurement, SuperKPolicy,
    SUPER_K_TAU_P_LOWER_BOUND_YEARS,
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// 測試用臨時目錄（Drop 時清除，避免外部 crate 依賴）。
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let unique = TEMP_COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "e8sim6-test-{}-{unique}-{label}",
            std::process::id()
        ));
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn assert_float_bits(actual: f64, expected: f64, label: &str) {
    if expected.is_nan() {
        assert!(actual.is_nan(), "{label}: NaN sentinel lost");
    } else {
        assert_eq!(
            actual.to_bits(),
            expected.to_bits(),
            "{label}: bit pattern changed"
        );
    }
}

fn synthetic_records(count: usize) -> Vec<CandidateRecord> {
    let mut records = Vec::with_capacity(count);
    for index in 0..count {
        let id = (index as u64) * 3 + 1;
        let mut record = CandidateRecord::new_unevaluated(
            CandidateId(id),
            EvalStage::Stage3StrongField,
            Verdict::Pass,
            (index % 4) as u8,
            0.5 + index as f64 * 1.0e-3,
            (index % 3) as f64 * 0.1,
            (index % 5) as f64 * 0.2,
            1.2591,
        );
        // 刻意帶非零 _pad：寫入 .e8bin 前必須被正規化為全零。
        record._pad = [(index % 251) as u8, 11, 22, 33, 44];
        match index % 4 {
            0 => {
                record.dsi_amp = 0.03125 + index as f64 * 1.0e-6;
                record.m_gamma = 4.5e-13;
                record.c_em_sq = 1.000_000_2;
                record.z_harm = 43.36;
                record.max_norm_residual = 0.5;
                record.total_chi2 = 2.25;
                record.voronoi_div_err = 1.0e-15;
            }
            1 => {
                record.dsi_amp = 0.0625;
                record.m_gamma = 1.0e-13;
            }
            2 => {
                record.c_em_sq = 0.999_999_8;
                record.z_harm = 43.3;
            }
            _ => {}
        }
        // 特殊有限值（負零、次正規數、極大值）必須逐位元保留。
        if index % 97 == 0 {
            record.w0 = -0.0;
        }
        if index % 89 == 0 {
            record.sigma_w = f64::from_bits(1);
        }
        if index % 83 == 0 {
            record.kappa_perp = f64::MAX;
        }
        records.push(record);
    }
    records
}

#[test]
fn test_e8bin_10k_rayon_parallel_roundtrip() {
    let dir = TempDir::new("10k");
    let path = dir.path().join("phase_space.e8bin");
    let records = synthetic_records(10_000);
    assert_eq!(records.len(), 10_000);

    let writer = E8BinWriter::create(&path).expect("create .e8bin");
    // 多執行緒並行、分塊批次寫入；實作以 Mutex 序列化 chunk。
    records.par_chunks(137).for_each(|chunk| {
        writer.write_batch(chunk).expect("parallel write_batch");
    });
    writer.flush().expect("flush rewrites record_count");
    drop(writer);

    let raw = std::fs::read(&path).expect("read raw .e8bin");
    assert_eq!(&raw[0..8], b"E8SIM001");
    assert_eq!(
        u64::from_le_bytes(raw[16..24].try_into().unwrap()),
        10_000,
        "header record_count must equal 10,000"
    );
    assert_eq!(
        raw.len() as u64,
        (32 + 10_000 * CandidateRecord::BYTE_SIZE) as u64
    );

    // 原始檔位元層檢查：每筆紀錄的 _pad（record offset 11..16）必須全零。
    for index in 0..10_000usize {
        let start = 32 + index * CandidateRecord::BYTE_SIZE;
        assert_eq!(
            &raw[start + 11..start + 16],
            &[0u8; 5],
            "record {index} _pad bytes must be normalized to zero on disk"
        );
    }

    let reader = E8BinReader::open(&path).expect("read back .e8bin");
    assert_eq!(reader.header.flags, 0);
    assert_eq!(reader.header.reserved, [0u8; 8]);
    assert_eq!(reader.header.record_count, 10_000);
    assert_eq!(reader.records.len(), 10_000);

    let expected: BTreeMap<u64, CandidateRecord> =
        records.iter().map(|record| (record.id, *record)).collect();
    let mut seen: BTreeSet<u64> = BTreeSet::new();
    for decoded in &reader.records {
        let original = expected
            .get(&decoded.id)
            .expect("decoded id must exist in input");
        assert!(seen.insert(decoded.id), "duplicate id in file");
        assert_eq!(decoded.stage_reached, original.stage_reached);
        assert_eq!(decoded.verdict, original.verdict);
        assert_eq!(decoded.window_kind, original.window_kind);
        assert_eq!(decoded._pad, [0u8; 5], "writer must zero _pad");
        assert_float_bits(decoded.w0, original.w0, "w0");
        assert_float_bits(decoded.sigma_w, original.sigma_w, "sigma_w");
        assert_float_bits(decoded.kappa_perp, original.kappa_perp, "kappa_perp");
        assert_float_bits(decoded.a_tau, original.a_tau, "a_tau");
        assert_float_bits(decoded.dsi_amp, original.dsi_amp, "dsi_amp");
        assert_float_bits(decoded.m_gamma, original.m_gamma, "m_gamma");
        assert_float_bits(decoded.c_em_sq, original.c_em_sq, "c_em_sq");
        assert_float_bits(decoded.z_harm, original.z_harm, "z_harm");
        assert_float_bits(
            decoded.max_norm_residual,
            original.max_norm_residual,
            "max_norm_residual",
        );
        assert_float_bits(decoded.total_chi2, original.total_chi2, "total_chi2");
        assert_float_bits(
            decoded.voronoi_div_err,
            original.voronoi_div_err,
            "voronoi_div_err",
        );
    }
    assert_eq!(seen.len(), 10_000, "every id must be present exactly once");
}

#[test]
fn test_e8mesh_roundtrip_canonical_d6() {
    let knobs = GeomKnobVector::canonical_hard(5.0);
    let snapshot = D6LatticeEngine::new()
        .build_geometry(&knobs, &EvalContext::canonical())
        .expect("canonical D6 mesh must build");
    let vertex_count = snapshot.vertex_count();
    let edge_count = snapshot.edge_count();
    assert!(vertex_count > 0 && edge_count > 0);
    println!(
        "[e8mesh] canonical r_par_cut = 5.00: V = {vertex_count}, E = {edge_count}, file_len = {} bytes",
        MeshFrame::file_len(vertex_count, edge_count)
    );

    let dir = TempDir::new("mesh");
    let path = dir.path().join("mesh.e8mesh");
    let writer = MeshBinWriter::create(&path).expect("create .e8mesh");
    writer
        .write_mesh_frame(7, &snapshot.as_view())
        .expect("write mesh frame");
    drop(writer);

    let frame = MeshBinReader::open(&path).expect("read back .e8mesh");
    assert_eq!(frame.frame_id, 7);
    assert_eq!(frame.coords_par.len(), vertex_count);
    assert_eq!(frame.coords_perp.len(), vertex_count);
    assert_eq!(frame.window_weight.len(), vertex_count);
    assert_eq!(frame.star0.len(), vertex_count);
    assert_eq!(frame.edge_u.len(), edge_count);
    assert_eq!(frame.edge_v.len(), edge_count);
    assert_eq!(frame.star1.len(), edge_count);
    assert_eq!(
        std::fs::metadata(&path).unwrap().len() as usize,
        MeshFrame::file_len(vertex_count, edge_count)
    );

    for (index, coord) in snapshot.coords_par.iter().enumerate() {
        for axis in 0..3 {
            assert_eq!(
                frame.coords_par[index][axis].to_bits(),
                coord[axis].to_bits()
            );
        }
    }
    for (index, coord) in snapshot.coords_perp.iter().enumerate() {
        for axis in 0..3 {
            assert_eq!(
                frame.coords_perp[index][axis].to_bits(),
                coord[axis].to_bits()
            );
        }
    }
    for (index, value) in snapshot.window_weight.iter().enumerate() {
        assert_eq!(frame.window_weight[index].to_bits(), value.to_bits());
    }
    for (index, value) in snapshot.star0.iter().enumerate() {
        assert_eq!(frame.star0[index].to_bits(), value.to_bits());
    }
    for (index, value) in snapshot.edge_u.iter().enumerate() {
        assert_eq!(frame.edge_u[index], *value);
    }
    for (index, value) in snapshot.edge_v.iter().enumerate() {
        assert_eq!(frame.edge_v[index], *value);
    }
    for (index, value) in snapshot.star1.iter().enumerate() {
        assert_eq!(frame.star1[index].to_bits(), value.to_bits());
    }
}

#[test]
fn test_super_k_one_sided_policy_and_no_hyper_k_leak() {
    assert_eq!(SUPER_K_TAU_P_LOWER_BOUND_YEARS, 2.4e34);
    assert_eq!(
        apply_super_k_policy(&PhysicalObservables::default()),
        SuperKPolicy::NotProvided
    );
    assert_eq!(
        apply_super_k_policy(&PhysicalObservables {
            super_k_tau_p: Some(Years(f64::NAN)),
            ..Default::default()
        }),
        SuperKPolicy::NonFinite
    );

    let ctx = EvalContext::canonical();
    let knobs = GeomKnobVector::canonical_hard(5.0);
    let measurement = measure_canonical_point(&knobs, &ctx);
    assert!(
        measurement.failure.is_none(),
        "small-cavity measurement must succeed: {:?}",
        measurement.failure
    );
    assert!(measurement.diagnostics.m_gamma < 1.0e-12);

    let neutral_oracle = Paper4TrainingOracle::new(TrainingOracleConfig::new(
        OracleTargets::none(),
        None,
        f64::INFINITY,
    ));

    let below = PhysicalObservables {
        super_k_tau_p: Some(Years(2.0e34)),
        ..Default::default()
    };
    let below_eval = score_measurement(
        CandidateId(1),
        &knobs,
        measurement.clone(),
        &below,
        &neutral_oracle,
    );
    assert_eq!(
        below_eval.super_k,
        SuperKPolicy::HardFail {
            tau_p_years: 2.0e34
        }
    );
    assert_eq!(below_eval.record.verdict, Verdict::HardFail as u8);

    // 5.0e34 低於 Hyper-K 目標但高於 Super-K 下界：零懲罰、不得被訓練組剪除。
    // 即使呼叫端把 super_k_tau_p 當成 chi^2 目標注入，管線也會在評分前移除它。
    let strict_targets = OracleTargets {
        super_k_tau_p: Some(ObservableTarget::symmetric(
            SUPER_K_TAU_P_LOWER_BOUND_YEARS,
            1.0e33,
        )),
        ..OracleTargets::none()
    };
    let strict_oracle =
        Paper4TrainingOracle::new(TrainingOracleConfig::new(strict_targets, None, 0.0));
    let above = PhysicalObservables {
        super_k_tau_p: Some(Years(5.0e34)),
        ..Default::default()
    };
    let above_eval = score_measurement(
        CandidateId(2),
        &knobs,
        measurement.clone(),
        &above,
        &strict_oracle,
    );
    assert_eq!(above_eval.super_k, SuperKPolicy::ZeroPenalty);
    assert_eq!(
        above_eval.record.verdict,
        Verdict::Pass as u8,
        "Super-K-above point must not be pruned or hard-failed"
    );
    assert_eq!(
        above_eval.record.total_chi2, 0.0,
        "Super-K-above must add exactly zero penalty"
    );

    // 原始碼防漏：訓練管線不得以 Hyper-K 數值字面值或目標作為剪枝條件。
    let pipeline_source = concat!(
        include_str!("../src/pipeline/mod.rs"),
        include_str!("../src/pipeline/dedup_keys.rs"),
        include_str!("../src/pipeline/canonical_point.rs"),
        include_str!("../src/pipeline/stage1_batch.rs"),
        include_str!("../src/pipeline/stage2_campaign.rs"),
        include_str!("../src/pipeline/stage2_g5_caliper.rs"),
    );
    for forbidden in ["1.3e35", "1.3E35", "1.3e+35", "HYPER_K"] {
        assert!(
            !pipeline_source.contains(forbidden),
            "training pipeline must not reference Hyper-K pruning literal: {forbidden}"
        );
    }
}

#[test]
fn test_rayon_batch_pipeline_reduces_by_candidate_id() {
    let ctx = EvalContext::canonical();
    let knobs = GeomKnobVector::canonical_hard(5.0);
    let oracle = Paper4TrainingOracle::new(TrainingOracleConfig::new(
        OracleTargets::none(),
        None,
        f64::INFINITY,
    ));
    // 刻意以非遞增順序送入，驗證 par_iter 後仍依 CandidateId 確定性歸約。
    let points = [
        CandidatePoint {
            id: CandidateId(9),
            knobs,
            physics: PhysicalObservables::default(),
        },
        CandidatePoint {
            id: CandidateId(2),
            knobs,
            physics: PhysicalObservables::default(),
        },
    ];
    let sink = MemorySink::new();
    let written = evaluate_canonical_batch(&points, &ctx, &oracle, &sink)
        .expect("batch evaluation must write successfully");
    assert_eq!(written, 2);
    let records = sink.records();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].id, 2, "batch reduction must sort by CandidateId");
    assert_eq!(records[1].id, 9);
    for record in &records {
        assert_eq!(record.verdict, Verdict::Pass as u8);
        assert_eq!(record.stage_reached, EvalStage::Stage3StrongField as u8);
        assert!(record.m_gamma < 1.0e-12);
    }
}

/// 測試用裁判：記錄 evaluate_training 被呼叫次數，並在入口斷言四項閘門已填齊。
#[derive(Debug, Default)]
struct CountingOracle {
    training_calls: AtomicUsize,
}

impl TrainingOracle for CountingOracle {
    fn eval_stage1_dsi(&self, _dsi_amp: Dimensionless) -> Verdict {
        Verdict::Pass
    }

    fn evaluate_training(
        &self,
        sanity: &NumericalSanityGate,
        _phys: &PhysicalObservables,
    ) -> OracleReport {
        self.training_calls.fetch_add(1, Ordering::SeqCst);
        assert!(
            sanity.stage1_passed(),
            "funnel must fill all four numerical gates before the oracle is called"
        );
        OracleReport {
            verdict: Verdict::Pass,
            max_norm_residual: 0.0,
            total_chi2: 0.0,
        }
    }
}

fn synthetic_measurement(
    voronoi_div_err: f64,
    hermiticity_err: f64,
    gauge_cov_err: f64,
    m_gamma: f64,
) -> PointMeasurement {
    PointMeasurement {
        diagnostics: PointDiagnostics {
            vertex_count: 0,
            edge_count: 0,
            voronoi_div_err,
            hermiticity_err,
            gauge_cov_err,
            m_gamma,
        },
        snapshot: None,
        failure: None,
    }
}

#[test]
fn test_stage0_vs_stage1_funnel_short_circuit() {
    let ctx = EvalContext::canonical();
    let knobs_5 = GeomKnobVector::canonical_hard(5.0);
    let knobs_degenerate = GeomKnobVector::canonical_hard(2.0);
    let physics = PhysicalObservables::default();

    // (A) 退化幾何（r_par_cut <= 3.0）只走 Stage 0：留在 Stage0Topo、NumericalSanityFail、
    //     未評欄位全 NaN，且裁判絕不被呼叫。
    let degenerate = measure_canonical_point(&knobs_degenerate, &ctx);
    assert!(matches!(
        degenerate.failure,
        Some(sim_search::pipeline::PointFailure::Geometry(_))
    ));
    assert!(degenerate.diagnostics.voronoi_div_err.is_nan());
    let oracle_a = CountingOracle::default();
    let eval_a = score_measurement(
        CandidateId(101),
        &knobs_degenerate,
        degenerate,
        &physics,
        &oracle_a,
    );
    assert_eq!(
        oracle_a.training_calls.load(Ordering::SeqCst),
        0,
        "Stage 0 short-circuit must never call evaluate_training"
    );
    assert_eq!(eval_a.record.stage_reached, EvalStage::Stage0Topo as u8);
    assert_eq!(eval_a.record.verdict, Verdict::NumericalSanityFail as u8);
    for (label, value) in [
        ("dsi_amp", eval_a.record.dsi_amp),
        ("m_gamma", eval_a.record.m_gamma),
        ("c_em_sq", eval_a.record.c_em_sq),
        ("z_harm", eval_a.record.z_harm),
        ("max_norm_residual", eval_a.record.max_norm_residual),
        ("total_chi2", eval_a.record.total_chi2),
        ("voronoi_div_err", eval_a.record.voronoi_div_err),
    ] {
        assert!(value.is_nan(), "Stage 0 early stop must keep {label} NaN");
    }
    assert!(!eval_a.oracle_report.total_chi2.is_finite());

    // (A2) 幾何建得起來但 stage0_passed() 未過（Voronoi 散度超標）：也只走 Stage 0。
    let oracle_a2 = CountingOracle::default();
    let eval_a2 = score_measurement(
        CandidateId(102),
        &knobs_5,
        synthetic_measurement(1.0e-13, f64::NAN, f64::NAN, f64::NAN),
        &physics,
        &oracle_a2,
    );
    assert_eq!(oracle_a2.training_calls.load(Ordering::SeqCst), 0);
    assert_eq!(eval_a2.record.stage_reached, EvalStage::Stage0Topo as u8);
    assert_eq!(eval_a2.record.verdict, Verdict::NumericalSanityFail as u8);
    assert_eq!(eval_a2.record.voronoi_div_err, 1.0e-13);
    assert!(eval_a2.record.m_gamma.is_nan());
    assert!(eval_a2.record.total_chi2.is_nan());

    // (A3) Stage 0 過、但 Stage 1 四項數值閘門未過（m_gamma 超標）：同樣不呼叫裁判。
    let oracle_a3 = CountingOracle::default();
    let eval_a3 = score_measurement(
        CandidateId(103),
        &knobs_5,
        synthetic_measurement(0.0, 0.0, 0.0, 1.0e-9),
        &physics,
        &oracle_a3,
    );
    assert_eq!(
        oracle_a3.training_calls.load(Ordering::SeqCst),
        0,
        "Stage 1 gate failure must short-circuit before the oracle"
    );
    assert_eq!(eval_a3.record.verdict, Verdict::NumericalSanityFail as u8);
    assert_eq!(
        eval_a3.record.stage_reached,
        EvalStage::Stage2Spectrum as u8
    );
    assert!(eval_a3.record.total_chi2.is_nan());

    // (B) 合法正典幾何：Stage 0 通過後才進 Stage 1，四項閘門填齊後裁判恰好被呼叫一次。
    let valid = measure_canonical_point(&knobs_5, &ctx);
    assert!(valid.failure.is_none());
    assert!(valid.diagnostics.voronoi_div_err < NumericalSanityGate::VORONOI_DIV_TOL);
    let oracle_b = CountingOracle::default();
    let eval_b = score_measurement(CandidateId(104), &knobs_5, valid, &physics, &oracle_b);
    assert_eq!(
        oracle_b.training_calls.load(Ordering::SeqCst),
        1,
        "valid geometry must pass Stage 0 and reach the oracle exactly once"
    );
    assert_eq!(
        eval_b.record.stage_reached,
        EvalStage::Stage3StrongField as u8
    );
    assert_eq!(eval_b.record.verdict, Verdict::Pass as u8);
    assert_eq!(eval_b.record.total_chi2, 0.0);
    assert!(eval_b.record.voronoi_div_err < NumericalSanityGate::VORONOI_DIV_TOL);
    assert!(eval_b.record.m_gamma < NumericalSanityGate::M_GAMMA_TOL);
}
