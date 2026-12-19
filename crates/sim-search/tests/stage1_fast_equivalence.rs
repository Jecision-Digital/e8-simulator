//! E8SIM-14B function-level 驗證（FN-3）：Stage 0 幾何去重、批次/單點逐位元等價、
//! 以及 862 vs 104 次 stage0_probe 的微基準。
//!
//! `stage0_dedupe_preserves_records_and_error_propagation`：同一批候選在批次去重
//! 路徑與單點路徑下的落盤紀錄逐位元一致；非法 SmoothGaussian 參數在去重前仍正確
//! 回報 Stage 0 Geometry 錯誤。
//!
//! `fn3_stage0_probe_862_vs_104_ms`：官方實驗規格 862 個候選 vs 104 個相異幾何組的
//! stage0_probe 總耗時（直接跑，輸出 --nocapture）。

use std::collections::HashSet;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use sim_core::params::{GeomKnobVector, WindowKind};
use sim_core::records::{EvalStage, Verdict};
use sim_core::units::CandidateId;
use sim_search::dsi::{self, DsiConfig};
use sim_search::io::{E8BinReader, E8BinWriter};
use sim_search::pipeline::{evaluate_stage1_dsi_batch, evaluate_stage1_dsi_point, DsiCandidate};
use sim_search::spec::{ExperimentSpecLoader, TomlSubsetLoader};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("e8sim14b-{}-{name}", std::process::id()))
}

fn knob(w0: f64, sigma_w: f64, kind: WindowKind, r_par_cut: f64) -> GeomKnobVector {
    GeomKnobVector {
        w0,
        sigma_w,
        kappa_perp: 0.0,
        window_kind: kind,
        a_tau: 1.2591,
        r_par_cut,
    }
}

fn small_config() -> DsiConfig {
    DsiConfig {
        n_s: 1,
        m_ph: 2,
        phason_radius: 0.5,
        r_par_cut: 5.00,
    }
}

/// 去重路徑必須與單點路徑逐位元一致；非法 SmoothGaussian 參數仍回報 Stage 0 錯誤。
#[test]
fn stage0_dedupe_preserves_records_and_error_propagation() {
    let config = small_config();
    // w_cut = 0.80 的同一幾何組橫跨 3 種視窗形態（HardStep / Cos2 / Gaussian），
    // 另有 w_cut = 0.86 的第二組，以及一個 sigma_w 超限的非法候選。
    let candidates = vec![
        DsiCandidate {
            id: CandidateId(0),
            knobs: knob(0.80, 0.0, WindowKind::HardStep, 5.00),
        },
        DsiCandidate {
            id: CandidateId(1),
            knobs: knob(0.80, 0.0, WindowKind::SmoothCos2, 5.00),
        },
        DsiCandidate {
            id: CandidateId(2),
            knobs: knob(0.65, 0.20, WindowKind::SmoothGaussian, 5.00),
        },
        DsiCandidate {
            id: CandidateId(3),
            knobs: knob(0.86, 0.0, WindowKind::HardStep, 5.00),
        },
        DsiCandidate {
            id: CandidateId(4),
            knobs: knob(0.86, 0.0, WindowKind::SmoothCos4, 5.00),
        },
        DsiCandidate {
            id: CandidateId(5),
            knobs: knob(0.80, 0.35, WindowKind::SmoothGaussian, 5.00),
        },
    ];

    let path = temp_path("stage0-dedupe.e8bin");
    let writer = E8BinWriter::create(&path).unwrap();
    let written = evaluate_stage1_dsi_batch(&candidates, &config, None, &writer).unwrap();
    assert_eq!(written, candidates.len());
    let reader = E8BinReader::open(&path).unwrap();
    assert_eq!(reader.records.len(), candidates.len());

    for (index, candidate) in candidates.iter().enumerate() {
        let single = evaluate_stage1_dsi_point(candidate.id, &candidate.knobs, &config, None);
        let batched = reader.records[index];
        assert_eq!(batched.id, candidate.id.0);
        assert_eq!(
            batched.dsi_amp.to_bits(),
            single.record.dsi_amp.to_bits(),
            "dsi_amp must be bitwise equal at candidate {}",
            candidate.id.0
        );
        assert_eq!(
            batched.voronoi_div_err.to_bits(),
            single.record.voronoi_div_err.to_bits(),
            "voronoi_div_err must be bitwise equal at candidate {}",
            candidate.id.0
        );
        assert_eq!(batched.stage_reached, single.record.stage_reached);
        assert_eq!(batched.verdict, single.record.verdict);
    }

    // 非法候選（sigma_w = 0.35 > 0.30）：Stage 0 Geometry 錯誤，欄位與單點路徑相同。
    let invalid = reader.records[5];
    assert_eq!(invalid.stage_reached, EvalStage::Stage0Topo as u8);
    assert_eq!(invalid.verdict, Verdict::NumericalSanityFail as u8);
    assert!(invalid.voronoi_div_err.is_nan());
    assert!(invalid.dsi_amp.is_nan());
    // 合法候選確實走到 Stage 1（去重沒有把錯誤傳播搞混或吞掉）。
    for record in reader.records.iter().take(5) {
        assert_eq!(record.stage_reached, EvalStage::Stage1Fast as u8);
        assert!(record.dsi_amp.is_finite());
    }
    let _ = std::fs::remove_file(&path);
}

/// 862 個候選 vs 104 個相異幾何組的 stage0_probe 總耗時（FN-3 微基準）。
#[test]
fn fn3_stage0_probe_862_vs_104_ms() {
    let path = repo_root().join("experiments/c1_smooth_window_v1_1.toml");
    let (spec, _) = TomlSubsetLoader::new()
        .load_file(&path)
        .expect("official spec must load");
    let candidates = spec.stage1_candidates().expect("stage1 candidates");
    assert_eq!(candidates.len(), 862, "official stage-1 candidate count");

    let mut seen: HashSet<(u64, u64)> = HashSet::new();
    let mut representatives: Vec<&DsiCandidate> = Vec::new();
    for candidate in &candidates {
        let w_cut = candidate
            .knobs
            .effective_perp_cutoff()
            .expect("official candidates must pass the guardrail");
        if seen.insert((candidate.knobs.r_par_cut.to_bits(), w_cut.to_bits())) {
            representatives.push(candidate);
        }
    }
    assert_eq!(representatives.len(), 104, "distinct geometry groups");

    let started = Instant::now();
    for candidate in &candidates {
        black_box(dsi::stage0_probe(&candidate.knobs).expect("probe"));
    }
    let full_ms = started.elapsed().as_secs_f64() * 1e3;

    let started = Instant::now();
    for candidate in &representatives {
        black_box(dsi::stage0_probe(&candidate.knobs).expect("probe"));
    }
    let dedup_ms = started.elapsed().as_secs_f64() * 1e3;

    println!(
        "FN-3 stage0_probe: 862 calls = {full_ms:.1} ms -> 104 calls (dedup) = {dedup_ms:.1} ms"
    );
    assert!(
        dedup_ms < full_ms,
        "deduped probes must be faster ({dedup_ms} >= {full_ms})"
    );
}
