//! E8SIM-10A：Stage 0/1 幾何加權 DSI 掃描器整合測試。
//!
//! 測試刻意分成兩個成本層級：
//! - 一般測試（每次 `cargo test --workspace` 都跑）：小網格、小腔體，只鎖
//!   確定性、排序、Stage 0 早停、meta 欄位與 Q_geom 的 Pisot 週期性；
//! - 黃金校準（`#[ignore]`）：Paper 6 口徑的正典網格（N_s = 12、M_ph = 32、
//!   HardStep(w0 = 0.80)、r_par_cut = 7.50）需要 416 次 Voronoi 建構，
//!   debug 約 5 分鐘。正式證據請以
//!   `cargo test --release -p sim-search --test dsi_scanner -- --ignored --nocapture`
//!   產出（release 約 15 秒），數字記錄於
//!   `docs/sim/evidence/E8SIM-10A/calibration.md`。

use std::path::PathBuf;

use rayon::ThreadPoolBuilder;
use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground, WindowKind};
use sim_core::records::{EvalStage, Verdict};
use sim_core::traits::GeometryEngine;
use sim_core::units::CandidateId;
use sim_geom::lattice::WindowSpec;
use sim_geom::D6LatticeEngine;
use sim_search::dsi::{
    self, q_geom, scan_ln_phi_dsi_bundle, DsiConfig, DsiScan, DsiScanBundle, LN_PHI, PHI,
    Q_GEOM_DEFINITION,
};
use sim_search::io::{E8BinReader, E8BinWriter, E8Meta, PruningMode};
use sim_search::pipeline::{
    deterministic_dsi_candidates, dsi_meta_for, dsi_pruning_mode, evaluate_stage1_dsi_batch,
    evaluate_stage1_dsi_point, DsiCandidate, DsiScanScope,
};
use sim_search::sampling::GeomScanBox;

/// 稍大的小網格（2 個縮放點 × 2 個相子），用於批次確定性測試。
fn small_config() -> DsiConfig {
    DsiConfig {
        n_s: 1,
        m_ph: 2,
        phason_radius: 0.5,
        r_par_cut: 5.00,
    }
}

fn hardstep_knobs(w0: f64, r_par_cut: f64) -> GeomKnobVector {
    GeomKnobVector {
        w0,
        sigma_w: 0.0,
        kappa_perp: 0.0,
        window_kind: WindowKind::HardStep,
        a_tau: 1.2591,
        r_par_cut,
    }
}

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("e8sim10a-{}-{name}", std::process::id()))
}

fn read_file(path: &PathBuf) -> Vec<u8> {
    std::fs::read(path).expect("read .e8bin")
}

/// Paper 6 wave1 dft_a1_pub 的同一口徑：對 j = 0..N_s-1（不含週期端點）取
/// 第一諧波振幅並除以 mean。回傳 (A1/mean, ptp/mean)。
fn first_harmonic_and_ptp(values: &[f64]) -> (f64, f64) {
    let n = values.len();
    let mean = values.iter().sum::<f64>() / n as f64;
    let mut re = 0.0_f64;
    let mut im = 0.0_f64;
    for (j, &value) in values.iter().enumerate() {
        let theta = 2.0 * std::f64::consts::PI * j as f64 / n as f64;
        re += value * theta.cos();
        im -= value * theta.sin();
    }
    let a1 = 2.0 * (re * re + im * im).sqrt() / n as f64;
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    (a1 / mean.abs(), (max - min) / mean.abs())
}

// ---------------------------------------------------------------------------
// 1. 同輸入跑兩次 → .e8bin 逐位元相同（含 CandidateId 排序歸約）
// ---------------------------------------------------------------------------
#[test]
fn test_dsi_scanner_deterministic() {
    let config = small_config();
    let forward = deterministic_dsi_candidates(2, &GeomScanBox::fast());
    // 其中一個候選改用退化腔體（Stage 0 早停），驗證 NaN sentinel 與 _pad 歸零
    // 也不影響位元確定性。
    let mut degenerate = forward[1];
    degenerate.knobs.r_par_cut = 3.0;
    let forward = [forward[0], degenerate];
    let reversed = [forward[1], forward[0]];

    let path_a = temp_path("deterministic-a.e8bin");
    let path_b = temp_path("deterministic-b.e8bin");
    for (path, batch) in [(&path_a, &forward[..]), (&path_b, &reversed[..])] {
        let writer = E8BinWriter::create(path).unwrap();
        let written = evaluate_stage1_dsi_batch(batch, &config, None, &writer).unwrap();
        assert_eq!(written, 2);
    }
    let bytes_a = read_file(&path_a);
    let bytes_b = read_file(&path_b);
    assert_eq!(bytes_a, bytes_b, "two runs must be bitwise identical");

    // 落盤順序必須依 CandidateId 遞增（即使輸入順序相反）。
    let reader = E8BinReader::open(&path_a).unwrap();
    assert_eq!(reader.header.record_count, 2);
    assert_eq!(reader.records[0].id, 0);
    assert_eq!(reader.records[1].id, 1);
    assert_eq!(reader.records[1]._pad, [0u8; 5]);
    // Stage 0 早停候選：stage/verdict 正確、其餘欄位維持 NaN。
    let failed = reader.records[1];
    assert_eq!(failed.stage_reached, EvalStage::Stage0Topo as u8);
    assert_eq!(failed.verdict, Verdict::NumericalSanityFail as u8);
    assert!(failed.dsi_amp.is_nan());
    assert!(failed.m_gamma.is_nan());
    assert!(failed.c_em_sq.is_nan());
    assert!(failed.z_harm.is_nan());
    assert!(failed.max_norm_residual.is_nan());
    assert!(failed.total_chi2.is_nan());
    assert!(failed.voronoi_div_err.is_nan());
    let _ = std::fs::remove_file(&path_a);
    let _ = std::fs::remove_file(&path_b);
}

// ---------------------------------------------------------------------------
// 2. 不同 rayon 執行緒數（1 vs 4）→ 結果逐位元相同
// ---------------------------------------------------------------------------
#[test]
fn test_dsi_scanner_rayon_order() {
    let config = small_config();
    let candidates = deterministic_dsi_candidates(2, &GeomScanBox::fast());
    let path_one = temp_path("rayon-1.e8bin");
    let path_four = temp_path("rayon-4.e8bin");

    for (threads, path) in [(1usize, &path_one), (4usize, &path_four)] {
        let pool = ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        pool.install(|| {
            let writer = E8BinWriter::create(path).unwrap();
            let written = evaluate_stage1_dsi_batch(&candidates, &config, None, &writer).unwrap();
            assert_eq!(written, candidates.len());
        });
    }
    assert_eq!(
        read_file(&path_one),
        read_file(&path_four),
        "rayon thread count must not change a single bit"
    );
    let _ = std::fs::remove_file(&path_one);
    let _ = std::fs::remove_file(&path_four);
}

// ---------------------------------------------------------------------------
// 3. 退化幾何 → 只走 Stage 0、NumericalSanityFail、其餘 NaN
// ---------------------------------------------------------------------------
#[test]
fn test_stage0_short_circuit() {
    // 幾何直接失敗（腔體 <= 內域緩衝 3.0）。
    let mut knobs = hardstep_knobs(0.80, 3.0);
    let evaluation =
        evaluate_stage1_dsi_point(CandidateId(7), &knobs, &DsiConfig::canonical(), None);
    assert_eq!(evaluation.record.stage_reached, EvalStage::Stage0Topo as u8);
    assert_eq!(
        evaluation.record.verdict,
        Verdict::NumericalSanityFail as u8
    );
    assert!(evaluation.stage0.is_none());
    assert!(evaluation.dsi.is_none());
    assert!(evaluation.failure.is_some());
    assert!(!evaluation.stage0_gate_passed());
    assert!(!evaluation.reached_stage1());
    let record = evaluation.record;
    assert!(record.dsi_amp.is_nan());
    assert!(record.m_gamma.is_nan());
    assert!(record.c_em_sq.is_nan());
    assert!(record.z_harm.is_nan());
    assert!(record.max_norm_residual.is_nan());
    assert!(record.total_chi2.is_nan());
    assert!(record.voronoi_div_err.is_nan());

    // 窗參數非法（w0 = NaN）同樣在 Stage 0 早停，且不做任何掃描。
    knobs.w0 = f64::NAN;
    let evaluation =
        evaluate_stage1_dsi_point(CandidateId(8), &knobs, &DsiConfig::canonical(), None);
    assert_eq!(evaluation.record.stage_reached, EvalStage::Stage0Topo as u8);
    assert_eq!(
        evaluation.record.verdict,
        Verdict::NumericalSanityFail as u8
    );
    assert!(evaluation.record.dsi_amp.is_nan());
    // evaluate_stage1_dsi_point 的簽名不存在 TrainingOracle 參數，
    // 故「Stage 0 不得呼叫裁判」在型別層即被結構性保證。
}

// ---------------------------------------------------------------------------
// 4. .e8meta.json 必要欄位齊全、pruning_mode 正確
// ---------------------------------------------------------------------------
#[test]
fn test_e8meta_required_fields() {
    let config = DsiConfig::canonical();

    // 未配置接受帶 -> unpruned_sweep（中性預設，不得宣稱通過剪枝）。
    let meta = dsi_meta_for(
        3,
        &config,
        &DsiScanScope::ScanBox(GeomScanBox::canonical()),
        None,
    );
    assert_eq!(
        meta.pruning_mode,
        prunning(&meta),
        "pruning_mode helper mismatch"
    );
    assert_eq!(meta.pruning_mode, PruningMode::UnprunedSweep);
    assert_eq!(meta.dsi_scan.unwrap().n_s, 12);
    assert_eq!(meta.dsi_scan.unwrap().m_ph, 32);
    let json = meta.to_json();
    for required in [
        "\"pruning_mode\": \"unpruned_sweep\"",
        "\"definition\":",
        "\"n_s\": 12",
        "\"m_ph\": 32",
        "\"w0_range\": [0.65, 0.95]",
        "\"window_kind_range\": [0, 3]",
        "\"window_kind_rule\": \"cycle_by_candidate_id_mod_4\"",
    ] {
        assert!(json.contains(required), "missing {required} in {json}");
    }
    // 定義式必須是 TA 指定的 Q_geom peak-to-peak 明文。
    assert!(json.contains("Q_geom(s,c_perp) = sum_u diag_sum_weighted[u]"));
    assert!(json.contains("peak-to-peak"));
    assert!(Q_GEOM_DEFINITION
        .contains("dsi_amp = (max_j Q_bar(s_j) - min_j Q_bar(s_j)) / mean_j Q_bar(s_j)"));

    // 顯式接受帶 -> explicit_bounds，並落入既有 dsi_band 欄位。
    let band = Some((0.06, 0.01));
    assert_eq!(dsi_pruning_mode(band), PruningMode::ExplicitBounds);
    let explicit = dsi_meta_for(
        0,
        &config,
        &DsiScanScope::ScanBox(GeomScanBox::fast()),
        band,
    );
    let explicit_json = explicit.to_json();
    assert!(explicit_json.contains("\"pruning_mode\": \"explicit_bounds\""));
    assert!(explicit_json.contains("\"dsi_band\": [0.06, 0.01]"));
    // 既有格式契約欄位不得消失或改名。
    for legacy in [
        "\"schema_version\": \"e8meta/v1\"",
        "\"record_size\": 104",
        "\"record_count\":",
        "\"super_k_lower_bound_policy\"",
        "\"endianness\": \"little\"",
        "\"nan_sentinel_rule\"",
    ] {
        assert!(
            explicit_json.contains(legacy),
            "legacy field lost: {legacy}"
        );
    }

    // 固定旋鈕掃描（黃金校準）也要能產生合法 meta。
    let fixed = dsi_meta_for(
        1,
        &config,
        &DsiScanScope::Fixed {
            w0: 0.80,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: WindowKind::HardStep as u8,
        },
        None,
    );
    assert!(fixed.to_json().contains("\"w0_range\": [0.8, 0.8]"));

    // 檔案落盤可讀回且內容逐位元決定性。
    let path = temp_path("meta.e8meta.json");
    meta.write_to(&path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text, json);
    let _ = std::fs::remove_file(path);
}

/// 測試輔助：重用管線的 pruning_mode 判定（避免測試自行另立門檻）。
fn prunning(meta: &E8Meta) -> PruningMode {
    let band = meta.dsi_band;
    dsi_pruning_mode(band)
}

// ---------------------------------------------------------------------------
// 5. 黃金校準（兩段；#[ignore]，以 --release 執行）
// ---------------------------------------------------------------------------
#[test]
#[ignore = "416 Voronoi builds; run with: cargo test --release -p sim-search --test dsi_scanner -- --ignored --nocapture"]
fn test_hardstep_calibration() {
    let knobs = hardstep_knobs(0.80, 7.50);
    let config = DsiConfig::canonical();
    let bundle = scan_ln_phi_dsi_bundle(&knobs, &config).expect("HardStep golden scan");

    // ---- (a) 幾何保真段：對照 Paper 6 wave1 Exp3A Sphere(=HardStep) ----
    // Paper 6 原值：A1/mean = 4.3194%、ptp = 8.4551%（r_box 7.5, r_int 4.5, M_ph 32）。
    let unweighted = &bundle.mean_diag_over_vol;
    let (a1, ptp) = first_harmonic_and_ptp(&unweighted.samples[..config.n_s]);
    println!(
        "[10A calibration] hardstep w0=0.80 r=7.50 M_ph=32 unweighted <diag/vol>: \
         A1/mean = {:.4}% (Paper 6 4.3194%), ptp = {:.4}% (Paper 6 8.4551%), mean = {:.9e}",
        100.0 * a1,
        100.0 * ptp,
        unweighted.mean
    );
    assert!(
        (a1 - 0.043194).abs() <= 0.0015,
        "geometry fidelity A1/mean = {:.6}% outside 4.3194% +/- 0.15%",
        100.0 * a1
    );
    assert!(
        (ptp - 0.084551).abs() <= 0.0025,
        "geometry fidelity ptp = {:.6}% outside 8.4551% +/- 0.25%",
        100.0 * ptp
    );

    // ---- (b) 掃描器回歸段：TA Q_geom（體積加權）peak-to-peak ----
    // 此值是實作回歸鎖，不是 Paper 6 的 4.2% 對標（見 calibration.md）。
    let weighted = &bundle.weighted;
    println!(
        "[10A calibration] weighted Q_geom: ptp = {:.6}% mean = {:.9e} min = {:.9e} max = {:.9e}\
         endpoint_gap = {:.3e} endpoint_bitwise_equal = {}",
        100.0 * weighted.amplitude,
        weighted.mean,
        weighted.min,
        weighted.max,
        bundle.endpoint_relative_gap,
        bundle.endpoint_bitwise_equal
    );
    assert!(
        (weighted.amplitude - 0.061105).abs() <= 0.0010,
        "Q_geom ptp = {:.6}% outside measured 6.1105% +/- 0.10%",
        100.0 * weighted.amplitude
    );
    assert!(
        bundle.endpoint_relative_gap < 1.0e-12,
        "Pisot endpoint periodicity broken: |Q(1)-Q(phi)|/mean = {:.3e}",
        bundle.endpoint_relative_gap
    );
}

// ---------------------------------------------------------------------------
// 6. Q_geom 對 ln(phi) 的週期性（s 與 phi*s 同構）
// ---------------------------------------------------------------------------
#[test]
fn test_qgeom_scale_invariance() {
    let knobs = hardstep_knobs(0.80, 5.00);
    let engine = D6LatticeEngine::new();
    let build = |scale_s: f64, c_perp: [f64; 3]| {
        engine
            .build_geometry(
                &knobs,
                &EvalContext {
                    c_perp,
                    background: MetricBackground::Conformal { scale_s },
                },
            )
            .expect("geometry build")
    };
    // 一個完整 Pisot 週期：s = 1 與 s = phi 的 proper Q_geom 必須一致。
    let snapshot_one = build(1.0, [0.0; 3]);
    let snapshot_phi = build(PHI, [0.0; 3]);
    let q_one = q_geom(&snapshot_one, 1.0).expect("finite Q(1)");
    let q_phi = q_geom(&snapshot_phi, PHI).expect("finite Q(phi)");
    let relative_gap = (q_phi - q_one).abs() / q_one.abs();
    println!(
        "[10A qgeom periodicity] Q(1) = {q_one:.17e}, Q(phi) = {q_phi:.17e}, rel = {relative_gap:.3e}"
    );
    assert!(
        relative_gap < 1.0e-12,
        "Q_geom is not periodic under ln(phi): rel gap = {relative_gap:.3e}"
    );
    // 同一縮放點、不同相子也必須落在合理量級（相位平均的輸入健全性）。
    let snapshot_shift = build(1.0, [0.25, -0.10, 0.05]);
    let q_shift = q_geom(&snapshot_shift, 1.0).expect("finite Q(shift)");
    assert!(q_shift.is_finite() && q_shift > 0.0);
    // 相位掃描本身必須覆蓋完整反演對稱組（M_ph = 32）。
    let shifts = dsi::phason_shifts(32, 1.2);
    assert_eq!(shifts.len(), 32);
    for pair in shifts.chunks_exact(2) {
        assert_eq!(pair[0][0], -pair[1][0]);
        assert_eq!(pair[0][1], -pair[1][1]);
        assert_eq!(pair[0][2], -pair[1][2]);
    }
    // ln(phi) 常數一致性（掃描網格 s_j 的週期定義）。
    assert!((LN_PHI - PHI.ln()).abs() < 1.0e-16);
    // 端點 s_Ns 由 exp(N_s * ln(phi) / N_s) 產生，必落在 phi 的 1 ULP 內。
    let grid = dsi::scale_grid(12);
    assert_eq!(grid.len(), 13);
    assert_eq!(grid[0], 1.0);
    assert!((grid[12] - PHI).abs() < 1.0e-15);
}

// ---------------------------------------------------------------------------
// E8SIM-10P：新掃描器（共用幾何 + weights-ready）vs 舊掃描器的逐位元等價鎖
// ---------------------------------------------------------------------------

/// 舊版單一縮放點相位平均（完整 snapshot 路徑），只存在於測試作為獨立真值。
fn reference_phase_average(
    engine: &D6LatticeEngine,
    knobs: &GeomKnobVector,
    scale_s: f64,
    shifts: &[[f64; 3]],
) -> (f64, f64) {
    let mut q_sum = 0.0_f64;
    let mut ud_sum = 0.0_f64;
    for c0 in shifts {
        let ctx = EvalContext {
            c_perp: [c0[0] * scale_s, c0[1] * scale_s, c0[2] * scale_s],
            background: MetricBackground::Conformal { scale_s },
        };
        let snapshot = engine
            .build_geometry(knobs, &ctx)
            .expect("reference geometry must build");
        q_sum += q_geom(&snapshot, scale_s).expect("reference Q finite");
        ud_sum += dsi::mean_diag_over_vol(&snapshot, scale_s).expect("reference diag/vol finite");
    }
    let phases = shifts.len() as f64;
    (q_sum / phases, ud_sum / phases)
}

/// 舊版掃描器（完整快照路徑）的 bundle 組裝，供等價鎖對照。
fn reference_scan_bundle(knobs: &GeomKnobVector, config: &DsiConfig) -> DsiScanBundle {
    let engine = D6LatticeEngine::new();
    let scales = dsi::scale_grid(config.n_s);
    let shifts = dsi::phason_shifts(config.m_ph, config.phason_radius);
    let rows: Vec<(f64, f64)> = scales
        .iter()
        .map(|&scale_s| reference_phase_average(&engine, knobs, scale_s, &shifts))
        .collect();
    let q_samples: Vec<f64> = rows.iter().map(|row| row.0).collect();
    let ud_samples: Vec<f64> = rows.iter().map(|row| row.1).collect();
    let summarize = |samples: &[f64]| {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut sum = 0.0_f64;
        for &value in samples {
            min = min.min(value);
            max = max.max(value);
            sum += value;
        }
        let mean = sum / samples.len() as f64;
        DsiScan {
            samples: samples.to_vec(),
            amplitude: (max - min) / mean,
            mean,
            min,
            max,
        }
    };
    let weighted = summarize(&q_samples);
    let mean_diag_over_vol = summarize(&ud_samples);
    let endpoint_relative_gap =
        (q_samples[q_samples.len() - 1] - q_samples[0]).abs() / weighted.mean.abs();
    let endpoint_bitwise_equal = q_samples[0].to_bits() == q_samples[q_samples.len() - 1].to_bits();
    DsiScanBundle {
        weighted,
        mean_diag_over_vol,
        endpoint_relative_gap,
        endpoint_bitwise_equal,
    }
}

/// 12 個候選（四種視窗 × w0 × s × c_perp）新舊掃描器 `dsi_amp` 與全部樣本逐位元一致。
#[test]
fn test_optimized_scanner_matches_reference_bitwise() {
    let config = DsiConfig {
        n_s: 1,
        m_ph: 2,
        phason_radius: 0.5,
        r_par_cut: 5.00,
    };
    let candidates = deterministic_dsi_candidates(12, &GeomScanBox::fast());
    for candidate in &candidates {
        let reference = reference_scan_bundle(&candidate.knobs, &config);
        let optimized = sim_search::dsi::scan_ln_phi_dsi_bundle(&candidate.knobs, &config)
            .expect("optimized scan must succeed");
        let bits = |values: &[f64]| values.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        assert_eq!(
            bits(&reference.weighted.samples),
            bits(&optimized.weighted.samples),
            "Q_geom samples drift at candidate {}",
            candidate.id.0
        );
        assert_eq!(
            bits(&reference.mean_diag_over_vol.samples),
            bits(&optimized.mean_diag_over_vol.samples),
            "<diag/vol> samples drift at candidate {}",
            candidate.id.0
        );
        assert_eq!(
            reference.weighted.amplitude.to_bits(),
            optimized.weighted.amplitude.to_bits(),
            "dsi_amp drift at candidate {}",
            candidate.id.0
        );
        assert_eq!(
            reference.weighted.min.to_bits(),
            optimized.weighted.min.to_bits()
        );
        assert_eq!(
            reference.weighted.max.to_bits(),
            optimized.weighted.max.to_bits()
        );
        assert_eq!(
            reference.weighted.mean.to_bits(),
            optimized.weighted.mean.to_bits()
        );
        assert_eq!(
            reference.endpoint_relative_gap.to_bits(),
            optimized.endpoint_relative_gap.to_bits()
        );
        assert_eq!(
            reference.endpoint_bitwise_equal,
            optimized.endpoint_bitwise_equal
        );
    }
}

// ---------------------------------------------------------------------------
// E8SIM-10P G2-CR P0：多視窗共用幾何路徑（windows.len() > 1）實測
// ---------------------------------------------------------------------------

/// E8SIM-10P G2-CR P0：`scan_ln_phi_dsi_shared` 的多視窗分支必須真的被走到。
///
/// 測試刻意讓所有候選共用同一 `(r_par_cut = 5.00, w_cut = 0.80)`，但 `w0` 不同
/// （HardStep 0.80、Gaussian w0=0.70/σ=0.20、Gaussian w0=0.80/σ=0.20、Cos4 0.80）。
/// 若分組鍵誤用 `w0`（N5 突變），`Gaussian(w0=0.70)` 會被拆成 singleton 群組：
/// 本測試的數值仍會相同，但 `pipeline.rs` 的 `geometry_group_key` 單元測試會紅；
/// 而下面「直接兩個 WindowSpec 呼叫 shared scan」則確定覆蓋多視窗程式分支
/// （`windows.len() == 2`，與單視窗 bundle 逐位元比對）。
#[test]
fn test_shared_geometry_multi_window_group() {
    let config = DsiConfig {
        n_s: 1,
        m_ph: 2,
        phason_radius: 0.5,
        r_par_cut: 5.00,
    };
    let base = hardstep_knobs(0.80, 5.00);
    let candidates = vec![
        // 四者 w_cut 皆為 0.80，但 w0 分別為 0.80 / 0.70 / 0.80 / 0.80。
        DsiCandidate {
            id: CandidateId(0),
            knobs: base,
        },
        DsiCandidate {
            id: CandidateId(1),
            knobs: GeomKnobVector {
                window_kind: WindowKind::SmoothGaussian,
                w0: 0.70,
                sigma_w: 0.20,
                ..base
            },
        },
        DsiCandidate {
            id: CandidateId(2),
            knobs: GeomKnobVector {
                window_kind: WindowKind::SmoothGaussian,
                w0: 0.80,
                sigma_w: 0.20,
                ..base
            },
        },
        DsiCandidate {
            id: CandidateId(3),
            knobs: GeomKnobVector {
                window_kind: WindowKind::SmoothCos4,
                ..base
            },
        },
    ];

    // ---- 1) 批次：同 group（w_cut = 0.80）逐 record 與單點路徑逐位元一致 ----
    let path = temp_path("multi-window-batch.e8bin");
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
            "batched dsi_amp must be bitwise equal at candidate {}",
            candidate.id.0
        );
        assert_eq!(
            batched.voronoi_div_err.to_bits(),
            single.record.voronoi_div_err.to_bits()
        );
        assert_eq!(batched.stage_reached, single.record.stage_reached);
        assert_eq!(batched.verdict, single.record.verdict);
    }
    let _ = std::fs::remove_file(&path);

    // ---- 2) 直接多視窗：確認 windows.len() == 2 的共用分支被走到，且逐位元等價 ----
    let windows = [
        WindowSpec {
            kind: WindowKind::HardStep,
            w0: 0.80,
            sigma_w: 0.0,
        },
        WindowSpec {
            kind: WindowKind::SmoothGaussian,
            w0: 0.70,
            sigma_w: 0.20,
        },
    ];
    let shared = dsi::scan_ln_phi_dsi_shared(&base, &windows, &config)
        .expect("two-window shared scan must succeed");
    assert_eq!(
        shared.len(),
        windows.len(),
        "shared scan must return one row per window"
    );
    let singles = [
        scan_ln_phi_dsi_bundle(&candidates[0].knobs, &config).expect("hardstep bundle"),
        scan_ln_phi_dsi_bundle(&candidates[1].knobs, &config).expect("gaussian bundle"),
    ];
    let bits = |values: &[f64]| values.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    for index in 0..windows.len() {
        assert_eq!(
            bits(&shared[index].0),
            bits(&singles[index].weighted.samples),
            "multi-window Q_geom samples drift at window {index}"
        );
        assert_eq!(
            bits(&shared[index].1),
            bits(&singles[index].mean_diag_over_vol.samples),
            "multi-window <diag/vol> samples drift at window {index}"
        );
    }
}
