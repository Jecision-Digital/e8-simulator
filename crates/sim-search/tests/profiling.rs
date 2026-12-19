//! E8SIM-7A：正典 D6 管線與特徵分解 profiling（純量測，不改核心邏輯）。
//!
//! 本檔案所有計時測試皆標記 `#[ignore]`，常態 `cargo test --workspace` 不會執行，
//! 因此不影響六道門禁與既有回歸鎖。量測必須在 release 模式、單執行緒、無其他
//! 重負載時執行：
//!
//! ```text
//! export CARGO_HOME=/tmp/e8sim-cargo-home
//! cargo test --release -p sim-search --test profiling -- --ignored --nocapture --test-threads=1
//! ```
//!
//! 可用環境變數（僅供快速校正；正式證據請用預設值）：
//! - `E8SIM7A_SAMPLES`：每個階段的實測樣本數（預設 3，下限 1）。
//! - `E8SIM7A_WARMUP`：暖機次數（預設 1，下限 0）。
//!
//! 量測對象一律為既有公開 API，不重寫任何核心演算法：
//! - 幾何：`sim_geom::D6LatticeEngine::build_geometry`（`canonical_hard(7.50)`）。
//! - 場論：`sim_fields::assemble_wilson_dirac`（4V = 1212，帶 U(1) 相位與 H_W[1] 各量一次）。
//! - 全譜：`sim_fields::PureRustHermitianEigensolver`（1212x1212 H_W[1]，Householder+QL）。
//!
//! 正典單點採現行管線的物理配置：G2/G3/G5 的權威矩陣是 H_W[1]（無連桿相位），
//! 且 G5 的 Duhamel 場必須搭配 H_W[1] 的純規範 1-form；帶相位 H_W[U] 僅用於
//! 規格指定的「Dirac 組裝」成本量測（組裝成本與相位無關，約 2 ms）。
//! - 閘門：`hermiticity_error`（G2 算術）、`gauge_covariance_error_seeded`（G3 全項）、
//!   `duhamel_second_variation` + `m_gamma_from_duhamel`（G5）。
//! - 現行單點管線端到端：`sim_search::pipeline::measure_canonical_point`。
//!
//! 本檔只做量測與印出，不宣告任何閘門通過與否（G2/G3/G5 驗收屬 Tester/TA）。

use std::time::Instant;

use sim_core::params::{EvalContext, GeomKnobVector};
use sim_core::traits::{GeometryEngine, HermitianEigensolver};
use sim_fields::dirac::SPECTRAL_LAMBDA_MAIN;
use sim_fields::{
    assemble_wilson_dirac, duhamel_second_variation, gauge_covariance_error_seeded,
    hermiticity_error, m_gamma_from_duhamel, pure_gauge_phases, u1_phases,
    PureRustHermitianEigensolver, SplitMix64,
};
use sim_geom::{D6LatticeEngine, DecMeshSnapshot};
use sim_search::pipeline::{measure_canonical_point, STAGE0A_G5_SEED, STAGE0A_GAUGE_SEED};

/// 正典平行截斷半徑（Paper 5）：V = 303、E = 1290、4V = 1212。
const CANONICAL_R_PAR_CUT: f64 = 7.50;
const CANONICAL_V: usize = 303;
const CANONICAL_E: usize = 1290;
const CANONICAL_4V: usize = 1212;

/// 場論組裝量測用的固定 U(1) 連桿相位種子（非物理驗收；僅供可重現）。
const U1_LINK_SEED: u64 = 0xE85_1A7A_0000_0001;

/// 特徵分解 scaling 用的確定性稠密厄米矩陣種子基底。
const SCALING_SEED_BASE: u64 = 0xE85_1A7A_5CA1_0000;

/// C-1 規模推估的掃描點數。
const C1_POINTS: f64 = 10_000.0;

/// 特徵分解 scaling 的矩陣維度（複數厄米，n x n）。
const SCALING_SIZES: [usize; 5] = [64, 128, 256, 512, 1212];

/// 量測統計：樣本、中位數、min/max（毫秒）。
#[derive(Debug, Clone)]
struct Stats {
    samples_ms: Vec<f64>,
    median_ms: f64,
    min_ms: f64,
    max_ms: f64,
}

impl Stats {
    fn new(mut samples_ms: Vec<f64>) -> Self {
        assert!(!samples_ms.is_empty(), "stats require at least one sample");
        samples_ms.sort_by(f64::total_cmp);
        let count = samples_ms.len();
        let median_ms = if count % 2 == 1 {
            samples_ms[count / 2]
        } else {
            0.5 * (samples_ms[count / 2 - 1] + samples_ms[count / 2])
        };
        Self {
            min_ms: samples_ms[0],
            max_ms: samples_ms[count - 1],
            median_ms,
            samples_ms,
        }
    }

    fn print(&self, label: &str) {
        let samples = self
            .samples_ms
            .iter()
            .map(|value| format!("{value:.3}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "[E8SIM-7A][stage] {label}: median_ms={:.3} min_ms={:.3} max_ms={:.3} n={} samples_ms=[{}]",
            self.median_ms,
            self.min_ms,
            self.max_ms,
            self.samples_ms.len(),
            samples
        );
    }
}

/// 單一正典點的分解量測（同一輪內依序量測；total 為整輪 wall time）。
#[derive(Debug, Clone, Copy)]
struct RoundTimes {
    geometry_ms: f64,
    assembly_ms: f64,
    eigensolve_ms: f64,
    g2_ms: f64,
    g3_ms: f64,
    g5_ms: f64,
    total_ms: f64,
}

/// 讀取整數環境變數（缺省或解析失敗用 default，並套用下限）。
fn env_usize(name: &str, default: usize, minimum: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|raw| raw.parse::<usize>().ok())
        .map_or(default, |value| value.max(minimum))
}

/// 量一次並回傳輸出與毫秒。
fn timed_ms<T>(op: impl FnOnce() -> T) -> (T, f64) {
    let start = Instant::now();
    let value = op();
    (value, start.elapsed().as_secs_f64() * 1.0e3)
}

/// 先暖機 `warmup` 次（不計時），再量 `samples` 次；保留最後一次的輸出。
fn measure_runs<T>(warmup: usize, samples: usize, mut op: impl FnMut() -> T) -> (T, Stats) {
    for _ in 0..warmup {
        let _ = op();
    }
    let mut samples_ms = Vec::with_capacity(samples);
    let mut last = None;
    for _ in 0..samples {
        let (value, elapsed_ms) = timed_ms(&mut op);
        samples_ms.push(elapsed_ms);
        last = Some(value);
    }
    (
        last.expect("measure_runs requires at least one sample"),
        Stats::new(samples_ms),
    )
}

/// 以標準 SplitMix64 產生確定性稠密複數厄米矩陣（row-major，對角實數）。
fn deterministic_hermitian(n: usize, seed: u64) -> Vec<[f64; 2]> {
    let mut rng = SplitMix64::new(seed);
    let mut matrix = vec![[0.0_f64, 0.0_f64]; n * n];
    for row in 0..n {
        matrix[row * n + row] = [2.0 * rng.next_f64() - 1.0, 0.0];
        for col in 0..row {
            let re = 2.0 * rng.next_f64() - 1.0;
            let im = 2.0 * rng.next_f64() - 1.0;
            matrix[row * n + col] = [re, im];
            matrix[col * n + row] = [re, -im];
        }
    }
    matrix
}

/// 正典 7.50 幾何快照（量測前置檢查與暖機用）。
fn build_canonical_snapshot() -> DecMeshSnapshot {
    D6LatticeEngine::new()
        .build_geometry(
            &GeomKnobVector::canonical_hard(CANONICAL_R_PAR_CUT),
            &EvalContext::canonical(),
        )
        .expect("canonical 7.50 geometry must build")
}

/// log-log 最小平方擬合：回傳 (斜率, R^2)。
fn loglog_fit(points: &[(usize, f64)]) -> (f64, f64) {
    let xs: Vec<f64> = points.iter().map(|(n, _)| (*n as f64).ln()).collect();
    let ys: Vec<f64> = points
        .iter()
        .map(|(_, ms)| ms.max(f64::MIN_POSITIVE).ln())
        .collect();
    let count = xs.len() as f64;
    let x_mean = xs.iter().sum::<f64>() / count;
    let y_mean = ys.iter().sum::<f64>() / count;
    let mut sxx = 0.0_f64;
    let mut sxy = 0.0_f64;
    for (&x, &y) in xs.iter().zip(&ys) {
        sxx += (x - x_mean) * (x - x_mean);
        sxy += (x - x_mean) * (y - y_mean);
    }
    let slope = sxy / sxx;
    let intercept = y_mean - slope * x_mean;
    let mut ss_res = 0.0_f64;
    let mut ss_tot = 0.0_f64;
    for (&x, &y) in xs.iter().zip(&ys) {
        let fitted = intercept + slope * x;
        ss_res += (y - fitted) * (y - fitted);
        ss_tot += (y - y_mean) * (y - y_mean);
    }
    let r_squared = if ss_tot > 0.0 {
        1.0 - ss_res / ss_tot
    } else {
        1.0
    };
    (slope, r_squared)
}

/// E8SIM-7A 主量測：正典單點分解、現行管線端到端、特徵分解 scaling、C-1 推估。
#[test]
#[ignore = "release-only profiling: canonical D6 pipeline + 1212 eigensolver + scaling (minutes)"]
fn e8sim7a_profile_canonical_pipeline_and_eigensolver_scaling() {
    if cfg!(debug_assertions) {
        panic!(
            "profiling must run in release: cargo test --release -p sim-search --test profiling -- --ignored --nocapture --test-threads=1"
        );
    }
    let samples = env_usize("E8SIM7A_SAMPLES", 3, 1);
    let warmup = env_usize("E8SIM7A_WARMUP", 1, 0);
    println!(
        "[E8SIM-7A][env] os={} arch={} available_parallelism={} debug_assertions={} samples={samples} warmup={warmup}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism().map_or(1, |value| value.get()),
        cfg!(debug_assertions)
    );

    let engine = D6LatticeEngine::new();
    let knobs = GeomKnobVector::canonical_hard(CANONICAL_R_PAR_CUT);
    let ctx = EvalContext::canonical();
    let solver = PureRustHermitianEigensolver::new();

    // 暖機：先完整跑一次現行管線（水平 1212 全譜兩次 + Duhamel + 全數閘門），
    // 讓配置、頁面快取與 CPU 頻率進入穩態；暖機樣本不列入統計。
    for round in 0..warmup {
        let start = Instant::now();
        let warm = measure_canonical_point(&knobs, &ctx);
        assert!(
            warm.failure.is_none(),
            "warm-up pipeline failed: {:?}",
            warm.failure
        );
        println!(
            "[E8SIM-7A][warmup {}/{}] measure_canonical_point_ms={:.3}",
            round + 1,
            warmup,
            start.elapsed().as_secs_f64() * 1.0e3
        );
    }

    // 正典錨點：幾何維度、相位數、全譜維度必須與任務規格一致。
    let anchor = build_canonical_snapshot();
    assert_eq!(anchor.vertex_count(), CANONICAL_V, "canonical V anchor");
    assert_eq!(anchor.edge_count(), CANONICAL_E, "canonical E anchor");
    assert_eq!(
        4 * anchor.vertex_count(),
        CANONICAL_4V,
        "canonical 4V anchor"
    );
    println!(
        "[E8SIM-7A][canonical] V={} E={} 4V={} voronoi_div_err={:.6e}",
        anchor.vertex_count(),
        anchor.edge_count(),
        4 * anchor.vertex_count(),
        anchor.voronoi_divergence_error()
    );

    // 分解單點量測：同一輪固定順序 幾何 -> 組裝(H_W[1]) -> 全譜 -> G2 -> G3 -> G5。
    // 各階段時間皆為即時 wall time；total 為整輪。
    let mut rounds: Vec<RoundTimes> = Vec::with_capacity(samples);
    let mut last_g2_rel = f64::NAN;
    let mut last_g3_rel = f64::NAN;
    let mut last_m_gamma = f64::NAN;
    let mut last_duhamel = (f64::NAN, f64::NAN, f64::NAN);
    for round in 1..=samples {
        let total_start = Instant::now();

        let (snapshot, geometry_ms) = timed_ms(|| {
            engine
                .build_geometry(&knobs, &ctx)
                .expect("canonical geometry must build")
        });

        // 現行管線的權威矩陣 H_W[1]（G2/G3/G5 與 C-1 實際支付的路徑）。
        let (h, assembly_ms) = timed_ms(|| {
            assemble_wilson_dirac(&snapshot, None).expect("canonical Dirac must assemble")
        });
        let n = 4 * snapshot.vertex_count();
        assert_eq!(n, CANONICAL_4V, "measurement must use 4V = 1212");

        let ((evals, evecs), eigensolve_ms) = timed_ms(|| {
            solver
                .solve_complex_hermitian(n, &h)
                .expect("canonical 1212x1212 eigensolve must succeed")
        });
        assert_eq!(evals.len(), n, "spectrum length must equal 4V");
        assert!(
            evals.windows(2).all(|pair| pair[0] <= pair[1]),
            "eigenvalues must be ascending"
        );

        let ((g2_err, g2_abs), g2_ms) = timed_ms(|| hermiticity_error(&h, n));
        let ((g3_err, g3_abs), g3_ms) = timed_ms(|| {
            gauge_covariance_error_seeded(&snapshot, STAGE0A_GAUGE_SEED)
                .expect("canonical gauge covariance must succeed")
        });
        let field = pure_gauge_phases(&snapshot, STAGE0A_G5_SEED);
        let ((term_h2, term_h1, s_second), g5_ms) = timed_ms(|| {
            duhamel_second_variation(&snapshot, &evals, &evecs, &field, SPECTRAL_LAMBDA_MAIN)
                .expect("canonical Duhamel must succeed")
        });
        let total_ms = total_start.elapsed().as_secs_f64() * 1.0e3;

        last_g2_rel = g2_err / g2_abs.max(f64::MIN_POSITIVE);
        last_g3_rel = g3_err / g3_abs.max(f64::MIN_POSITIVE);
        last_m_gamma = m_gamma_from_duhamel(term_h2, term_h1);
        last_duhamel = (term_h2, term_h1, s_second);

        println!(
            "[E8SIM-7A][round {round}/{samples}] geom_ms={geometry_ms:.3} asm_ms={assembly_ms:.3} eig_ms={eigensolve_ms:.3} g2_ms={g2_ms:.3} g3_ms={g3_ms:.3} g5_ms={g5_ms:.3} total_ms={total_ms:.3} | g2_rel={last_g2_rel:.6e} g3_rel={last_g3_rel:.6e} m_gamma={last_m_gamma:.6e}"
        );

        rounds.push(RoundTimes {
            geometry_ms,
            assembly_ms,
            eigensolve_ms,
            g2_ms,
            g3_ms,
            g5_ms,
            total_ms,
        });
    }

    let collect = |pick: fn(&RoundTimes) -> f64| Stats::new(rounds.iter().map(pick).collect());
    let geometry = collect(|round| round.geometry_ms);
    let assembly = collect(|round| round.assembly_ms);
    let eigensolve = collect(|round| round.eigensolve_ms);
    let g2 = collect(|round| round.g2_ms);
    let g3 = collect(|round| round.g3_ms);
    let g5 = collect(|round| round.g5_ms);
    let total = collect(|round| round.total_ms);

    geometry.print("build_geometry (canonical 7.50)");
    assembly.print("assemble_wilson_dirac (4V=1212, H_W[1])");
    eigensolve.print("PureRustHermitianEigensolver (1212x1212 H_W[1] full spectrum)");
    g2.print("G2 hermiticity_error arithmetic (preassembled H)");
    g3.print("G3 gauge_covariance_error_seeded (includes 2 assemblies + compare)");
    g5.print("G5 duhamel_second_variation (precomputed spectrum)");
    total.print("decomposed single point (geom+asm+eig+g2+g3+g5)");

    // 規格指定：以固定 U(1) 相位組裝 H_W[U] 的成本；與 H_W[1] 同量級。
    let u1_link_phases = u1_phases(anchor.edge_count(), U1_LINK_SEED);
    let (_, phase_assembly) = measure_runs(warmup, samples, || {
        assemble_wilson_dirac(&anchor, Some(&u1_link_phases)).expect("phase assembly must succeed")
    });
    phase_assembly.print("assemble_wilson_dirac (4V=1212, u1_phases)");

    let stage_sum_ms = geometry.median_ms
        + assembly.median_ms
        + eigensolve.median_ms
        + g2.median_ms
        + g3.median_ms
        + g5.median_ms;
    println!(
        "[E8SIM-7A][end-to-end] decomposed_total_median_ms={:.3} stage_sum_median_ms={stage_sum_ms:.3}",
        total.median_ms
    );
    let stages = [
        ("build_geometry", geometry.median_ms),
        ("assemble_wilson_dirac_h1", assembly.median_ms),
        ("eigensolve_full_spectrum_h1", eigensolve.median_ms),
        ("g2_hermiticity_arithmetic", g2.median_ms),
        ("g3_gauge_covariance_full", g3.median_ms),
        ("g5_duhamel", g5.median_ms),
    ];
    for (name, median_ms) in stages {
        println!(
            "[E8SIM-7A][share] {name}: median_ms={median_ms:.3} share_of_total={:.4}%",
            100.0 * median_ms / total.median_ms
        );
    }
    let spectral_ms = eigensolve.median_ms + g5.median_ms;
    println!(
        "[E8SIM-7A][share] spectral_path(eigensolve+g5_duhamel): median_ms={spectral_ms:.3} share_of_total={:.4}%",
        100.0 * spectral_ms / total.median_ms
    );
    println!(
        "[E8SIM-7A][checks] g2_rel={last_g2_rel:.6e} g3_rel={last_g3_rel:.6e} m_gamma={last_m_gamma:.6e} term_h2={:+.6e} term_h1={:+.6e} s_second={:+.6e}",
        last_duhamel.0, last_duhamel.1, last_duhamel.2
    );

    // 現行管線端到端（as-shipped）：measure_canonical_point 內含 4 次 H_W[1] 組裝、
    // 1 次 1212 全譜（G5 的 measure_g5_detailed）與 1 次 Duhamel。
    let mut shipped_times = Vec::with_capacity(samples);
    for round in 1..=samples {
        let (measurement, elapsed_ms) = timed_ms(|| measure_canonical_point(&knobs, &ctx));
        assert!(
            measurement.failure.is_none(),
            "shipped pipeline failed: {:?}",
            measurement.failure
        );
        assert_eq!(
            measurement.diagnostics.vertex_count, CANONICAL_V,
            "shipped pipeline V anchor"
        );
        assert_eq!(
            measurement.diagnostics.edge_count, CANONICAL_E,
            "shipped pipeline E anchor"
        );
        println!(
            "[E8SIM-7A][shipped round {round}/{samples}] measure_canonical_point_ms={elapsed_ms:.3} | m_gamma={:.6e}",
            measurement.diagnostics.m_gamma
        );
        shipped_times.push(elapsed_ms);
    }
    let shipped = Stats::new(shipped_times);
    shipped.print("as-shipped measure_canonical_point (4 assemblies + 1 full spectrum + Duhamel)");
    let shipped_eigen_total_ms = eigensolve.median_ms;
    println!(
        "[E8SIM-7A][shipped] eigensolver_share={:.4}% (1 spectrum x {:.3} ms / {:.3} ms)",
        100.0 * shipped_eigen_total_ms / shipped.median_ms,
        eigensolve.median_ms,
        shipped.median_ms
    );
    println!(
        "[E8SIM-7A][consistency] decomposed_total_median_ms={:.3} shipped_total_median_ms={:.3} shipped_over_decomposed={:.4}",
        total.median_ms,
        shipped.median_ms,
        shipped.median_ms / total.median_ms
    );

    // 特徵分解 scaling：確定性稠密厄米矩陣（與物理矩陣資料無關的演算法成本）。
    println!(
        "[E8SIM-7A][scaling] sizes={SCALING_SIZES:?} matrix=dense deterministic complex Hermitian"
    );
    let mut scaling: Vec<(usize, Stats)> = Vec::with_capacity(SCALING_SIZES.len());
    for &n in &SCALING_SIZES {
        let matrix = deterministic_hermitian(n, SCALING_SEED_BASE ^ n as u64);
        let (_, stats) = measure_runs(warmup, samples, || {
            solver
                .solve_complex_hermitian(n, &matrix)
                .expect("scaling eigensolve must succeed")
                .0
        });
        println!(
            "[E8SIM-7A][scaling] n={n} median_ms={:.3} min_ms={:.3} max_ms={:.3} samples_ms=[{}]",
            stats.median_ms,
            stats.min_ms,
            stats.max_ms,
            stats
                .samples_ms
                .iter()
                .map(|value| format!("{value:.3}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        scaling.push((n, stats));
    }
    let points: Vec<(usize, f64)> = scaling
        .iter()
        .map(|(n, stats)| (*n, stats.median_ms))
        .collect();
    let (slope_all, r2_all) = loglog_fit(&points);
    let large_points: Vec<(usize, f64)> =
        points.iter().copied().filter(|(n, _)| *n >= 256).collect();
    let (slope_large, r2_large) = loglog_fit(&large_points);
    println!(
        "[E8SIM-7A][scaling-fit] loglog_slope_all={slope_all:.4} r2_all={r2_all:.6} loglog_slope_n_ge_256={slope_large:.4} r2_large={r2_large:.6}"
    );

    // C-1 規模推估：10,000 點、每點全譜；加速只作用在特徵分解（30x / 80x 情境）。
    let hours_for = |per_point_ms: f64| per_point_ms * C1_POINTS / 3_600_000.0;
    let accel_total = |total_ms: f64, eigen_total_ms: f64, factor: f64| {
        total_ms - eigen_total_ms + eigen_total_ms / factor
    };
    println!(
        "[E8SIM-7A][c1] assumption_A_shipped(1_spectrum_per_point): per_point_ms={:.3} pure_rs={:.2} h | 30x={:.2} h | 80x={:.2} h",
        shipped.median_ms,
        hours_for(shipped.median_ms),
        hours_for(accel_total(
            shipped.median_ms,
            shipped_eigen_total_ms,
            30.0
        )),
        hours_for(accel_total(
            shipped.median_ms,
            shipped_eigen_total_ms,
            80.0
        ))
    );
    let decomposed_eigen_total_ms = eigensolve.median_ms;
    println!(
        "[E8SIM-7A][c1] assumption_B_decomposed(1_spectrum_per_point): per_point_ms={:.3} pure_rs={:.2} h | 30x={:.2} h | 80x={:.2} h",
        total.median_ms,
        hours_for(total.median_ms),
        hours_for(accel_total(
            total.median_ms,
            decomposed_eigen_total_ms,
            30.0
        )),
        hours_for(accel_total(
            total.median_ms,
            decomposed_eigen_total_ms,
            80.0
        ))
    );
    println!(
        "[E8SIM-7A][c1] spectrum_only_10k: pure_rs_one_spectrum_per_point={:.2} h",
        hours_for(eigensolve.median_ms)
    );
    println!(
        "[E8SIM-7A][summary] geom_ms={:.3} asm_h1_ms={:.3} asm_u1_phases_ms={:.3} eig_h1_ms={:.3} g2_ms={:.3} g3_ms={:.3} duhamel_ms={:.3} decomposed_total_ms={:.3} shipped_total_ms={:.3} eig_share={:.4}% spectral_share={:.4}% slope_all={slope_all:.4} slope_n_ge_256={slope_large:.4}",
        geometry.median_ms,
        assembly.median_ms,
        phase_assembly.median_ms,
        eigensolve.median_ms,
        g2.median_ms,
        g3.median_ms,
        g5.median_ms,
        total.median_ms,
        shipped.median_ms,
        100.0 * eigensolve.median_ms / total.median_ms,
        100.0 * spectral_ms / total.median_ms,
    );
}
