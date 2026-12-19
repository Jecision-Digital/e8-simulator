//! sim-cli：Zone B 解耦薄殼入口（唯一允許開啟 sim-oracle/blind-eval 之處）。
//!
//! E8SIM-6 子命令：
//! - smoke --out-dir \<DIR> [--r-par-cut \<F>]：跑正典 D6 單點端對端
//!   （幾何 -> Wilson-Dirac/光子卡尺 -> 訓練裁判），輸出 smoke.e8bin、
//!   smoke.e8meta.json、smoke.e8mesh 並列印精簡摘要。
//! - verify-blind-fingerprint --fingerprint \<PATH> --key-env \<ENV>：
//!   Zone B 盲測金鑰指紋驗校；只印驗校結果，絕不印出金鑰。
//!
//! 預設 r_par_cut = 7.50 為正典 D6（V = 303、E = 1290、4V = 1212；需 release
//! 全譜才實用）；整合測試以 --r-par-cut 5.0 覆寫保持快跑。
//! debug build 使用預設 7.50 時會印出一行「建議改用 release」提示。

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sim_core::io::{CandidateSink, MeshFrameSink};
use sim_core::params::{EvalContext, GeomKnobVector, WindowKind};
use sim_core::records::{CandidateRecord, EvalStage, Verdict};
use sim_core::traits::PhysicalObservables;
use sim_core::units::CandidateId;
use sim_oracle::{OracleTargets, Paper4TrainingOracle, TrainingOracleConfig};
use sim_search::dsi::Q_GEOM_DEFINITION;
use sim_search::io::{BackendMeta, DsiMeta, E8BinWriter, E8Meta, MeshBinWriter, PruningMode};
use sim_search::pipeline::{
    campaign_meta, evaluate_canonical_point_detailed, evaluate_spectral_action_point,
    meta_json_with_run_report, pruning_mode_for, run_stage1_campaign_with_runtime,
    run_stage2_caliper, run_stage2_campaign_with_runtime, run_stage2_g5, spec_meta, stage2_records,
    C1EigenBackend, CampaignError, PointEvaluation, RunReport, RunStatus, SolverMode,
    SpectralActionPoint, Stage1Campaign, Stage2APrecision, StageRuntime,
};
use sim_search::runtime::{
    Checkpoint, DedupStats, PoolConfig, RuntimeConfig, RuntimePools, StageStatus, StderrProgress,
};
use sim_search::spec::SuiteSpec;
use sim_search::spec::{ExperimentSpec, SchemeKind};
use spec::{ExperimentSpecLoader, TomlSubsetLoader};

mod blind_gate;
mod playground;
mod spec;
mod suites_run;
mod tools;

/// smoke 預設腔體半徑：正典 D6 r_par_cut = 7.50（V = 303 / E = 1290 / 4V = 1212）。
///
/// 7.50 需要 1212x1212 全譜特徵解，實務上請用 release；整合測試以
/// --r-par-cut 5.0 覆寫以保持快速。
const DEFAULT_R_PAR_CUT: f64 = 7.5;
/// 幾何內域緩衝下限（sim-geom CANONICAL_INTERIOR_BUFFER = 3.0）。
const MIN_R_PAR_CUT: f64 = 3.0;
/// smoke 單點紀錄編號。
const SMOKE_RECORD_ID: u64 = 0;

/// debug build 跑正典尺寸腔體（> 6.0，含預設 7.50）時是否需要提示改用 release。
fn slow_debug_smoke(r_par_cut: f64) -> bool {
    cfg!(debug_assertions) && r_par_cut > 6.0
}

/// 確定性鎖：vecLib／Accelerate 的內部多執行緒會改變 zheevd 的捨入順序。
///
/// C-1 全線要求逐位元可重現，故在程序啟動最早期把 vecLib 執行緒數釘在 1
/// （若使用者已顯式設定則尊重其設定）。
fn lock_deterministic_veclib() {
    if std::env::var_os("VECLIB_MAXIMUM_THREADS").is_none() {
        std::env::set_var("VECLIB_MAXIMUM_THREADS", "1");
    }
}

fn main() -> ExitCode {
    lock_deterministic_veclib();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("smoke") => run_smoke(&args[1..]),
        Some("run") => run_experiment(&args[1..]),
        Some("verify-blind-fingerprint") => run_verify_blind(&args[1..]),
        Some("list") => tools::run_list(&args[1..]),
        Some("doctor") => tools::run_doctor(),
        Some("inspect") => tools::run_inspect(&args[1..]),
        Some("export") => tools::run_export(&args[1..]),
        Some("help" | "--help" | "-h") | None => {
            print_usage();
            0
        }
        Some(other) => {
            eprintln!("sim-cli: unknown subcommand '{other}'");
            print_usage();
            2
        }
    };
    ExitCode::from(code)
}

fn print_usage() {
    println!("e8-simulator sim-cli (Zone B shell)");
    println!("usage:");
    println!("  sim-cli smoke --out-dir <DIR> [--r-par-cut <F>]   (default r_par_cut = 7.50, canonical D6; use 5.0 for fast runs)");
    println!(
        "  sim-cli run --spec <PATH> --out-dir <DIR> [--stage all|stage1|det-sample] [--dry-run]"
    );
    println!("               [--resume] [--max-stage-seconds <F>] [--geom-threads <N>] [--sparse-threads <N>] [--dense-threads <N>]");
    println!("               [--solver-mrrr]   (opt-in: zheevr$NEWLAPACK MRRR full spectrum; default zheevd_)
               [--legacy-4v]    (explicit 4V Wilson-Dirac comparison path; default chiral 2V)");
    println!("  sim-cli verify-blind-fingerprint --fingerprint <PATH> --key-env <ENV_NAME>");
    println!("  sim-cli list [--dir <DIR>] [--all]");
    println!("  sim-cli doctor");
    println!("  sim-cli inspect <FILE>");
    println!("  sim-cli export --input <FILE> --format <csv|vtu> --out <PATH>");
    println!("  sim-cli help");
}

fn print_smoke_usage() {
    println!("usage: sim-cli smoke --out-dir <DIR> [--r-par-cut <F>]");
    println!(
        "  --r-par-cut defaults to {DEFAULT_R_PAR_CUT:.2} (canonical D6: V = 303 / E = 1290 / 4V = 1212);"
    );
    println!("  use --r-par-cut 5.0 for fast integration runs (small cavity, V = 31 / E = 90)");
}

/// 解析 --name value 形式選項；未知選項、缺值與缺必填皆回 Err。
fn parse_options(
    args: &[String],
    allowed: &[&str],
    required: &[&str],
) -> Result<HashMap<String, String>, String> {
    let mut options = HashMap::new();
    let mut index = 0;
    while index < args.len() {
        let flag = &args[index];
        let Some(name) = flag.strip_prefix("--") else {
            return Err(format!("unexpected positional argument '{flag}'"));
        };
        if !allowed.contains(&name) {
            return Err(format!("unknown option '--{name}'"));
        }
        let Some(value) = args.get(index + 1) else {
            return Err(format!("option '--{name}' requires a value"));
        };
        options.insert(name.to_string(), value.clone());
        index += 2;
    }
    for name in required {
        if !options.contains_key(*name) {
            return Err(format!("missing required option '--{name}'"));
        }
    }
    Ok(options)
}

fn run_smoke(args: &[String]) -> u8 {
    let options = match parse_options(args, &["out-dir", "r-par-cut"], &["out-dir"]) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("sim-cli smoke: {message}");
            print_smoke_usage();
            return 2;
        }
    };

    let r_par_cut = match options.get("r-par-cut") {
        None => DEFAULT_R_PAR_CUT,
        Some(raw) => match raw.parse::<f64>() {
            Ok(value) if value.is_finite() => value,
            _ => {
                eprintln!("sim-cli smoke: --r-par-cut must be a finite number, got '{raw}'");
                return 2;
            }
        },
    };
    if r_par_cut <= MIN_R_PAR_CUT {
        eprintln!(
            "sim-cli smoke: --r-par-cut must be > {MIN_R_PAR_CUT} (r_int = r_par_cut - 3.0), got {r_par_cut}"
        );
        return 2;
    }

    let out_dir = PathBuf::from(
        options
            .get("out-dir")
            .expect("required option checked by parse_options"),
    );
    if let Err(error) = fs::create_dir_all(&out_dir) {
        eprintln!(
            "sim-cli smoke: cannot create {}: {error}",
            out_dir.display()
        );
        return 3;
    }

    if slow_debug_smoke(r_par_cut) {
        eprintln!(
            "sim-cli smoke: note: r_par_cut = {r_par_cut} performs a full 4V eigen-solve in a debug build; 建議改用 release，例如 cargo run --release -p sim-cli -- smoke --out-dir <DIR>"
        );
    }

    let knobs = GeomKnobVector::canonical_hard(r_par_cut);
    let ctx = EvalContext::canonical();
    // 中性預設：未注入 DSI 接受帶與 chi^2 門檻 => .e8meta.json 必須標 unpruned_sweep。
    let config = TrainingOracleConfig::new(OracleTargets::none(), None, f64::INFINITY);
    let oracle = Paper4TrainingOracle::new(config);
    let physics = PhysicalObservables::default();
    let evaluation = evaluate_canonical_point_detailed(
        CandidateId(SMOKE_RECORD_ID),
        &knobs,
        &ctx,
        &physics,
        &oracle,
    );

    let bin_path = out_dir.join("smoke.e8bin");
    let meta_path = out_dir.join("smoke.e8meta.json");
    let mesh_path = out_dir.join("smoke.e8mesh");
    if let Err(message) =
        write_smoke_outputs(&bin_path, &meta_path, &mesh_path, &config, &evaluation)
    {
        eprintln!("sim-cli smoke: write failed: {message}");
        return 3;
    }

    let record = evaluation.record;
    let diagnostics = evaluation.diagnostics;
    println!("e8sim-6 smoke :: canonical D6 single point");
    println!("  r_par_cut        = {r_par_cut:.4}");
    println!(
        "  V / E / 4V       = {} / {} / {}",
        diagnostics.vertex_count,
        diagnostics.edge_count,
        diagnostics.vertex_count * 4,
    );
    println!("  voronoi_div_err  = {:.6e}", diagnostics.voronoi_div_err);
    println!("  hermiticity_err  = {:.6e}", diagnostics.hermiticity_err);
    println!("  gauge_cov_err    = {:.6e}", diagnostics.gauge_cov_err);
    println!("  m_gamma          = {:.6e}", diagnostics.m_gamma);
    println!("  verdict          = {}", verdict_name(record.verdict));
    println!("  stage            = {}", record.stage_reached);
    println!("  total_chi2       = {:?}", record.total_chi2);
    println!(
        "  pruning_mode     = {}",
        pruning_mode_for(&config).as_str()
    );
    for (label, path) in [
        ("smoke.e8bin", &bin_path),
        ("smoke.e8meta.json", &meta_path),
        ("smoke.e8mesh", &mesh_path),
    ] {
        match fs::metadata(path) {
            Ok(metadata) => println!(
                "  {label:<16} = {} ({} bytes)",
                path.display(),
                metadata.len()
            ),
            Err(error) => println!("  {label:<16} = {} (stat failed: {error})", path.display()),
        }
    }

    if record.verdict == Verdict::NumericalSanityFail as u8 {
        eprintln!("sim-cli smoke: numerical sanity gate did not pass");
        return 3;
    }
    0
}

fn write_smoke_outputs(
    bin_path: &Path,
    meta_path: &Path,
    mesh_path: &Path,
    config: &TrainingOracleConfig,
    evaluation: &PointEvaluation,
) -> Result<(), String> {
    let writer = E8BinWriter::create(bin_path).map_err(|error| format!("{error:?}"))?;
    writer
        .write_batch(std::slice::from_ref(&evaluation.record))
        .map_err(|error| format!("{error:?}"))?;
    writer.flush().map_err(|error| format!("{error:?}"))?;

    let chi2_threshold = if config.chi2_prune_threshold.is_finite() {
        Some(config.chi2_prune_threshold)
    } else {
        None
    };
    let meta = E8Meta::new(
        1,
        pruning_mode_for(config),
        config.dsi_acceptance_band,
        chi2_threshold,
    );
    meta.write_to(meta_path)
        .map_err(|error| format!("{error:?}"))?;

    let snapshot = evaluation
        .snapshot
        .as_ref()
        .ok_or_else(|| "geometry did not produce a mesh snapshot to export".to_string())?;
    let mesh_writer = MeshBinWriter::create(mesh_path).map_err(|error| format!("{error:?}"))?;
    mesh_writer
        .write_mesh_frame(0, &snapshot.as_view())
        .map_err(|error| format!("{error:?}"))?;
    Ok(())
}

fn verdict_name(verdict: u8) -> &'static str {
    if verdict == Verdict::Pass as u8 {
        "Pass"
    } else if verdict == Verdict::Pruned as u8 {
        "Pruned"
    } else if verdict == Verdict::HardFail as u8 {
        "HardFail"
    } else if verdict == Verdict::NumericalSanityFail as u8 {
        "NumericalSanityFail"
    } else {
        "Unknown"
    }
}

fn run_verify_blind(args: &[String]) -> u8 {
    let options = match parse_options(
        args,
        &["fingerprint", "key-env"],
        &["fingerprint", "key-env"],
    ) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("sim-cli verify-blind-fingerprint: {message}");
            println!(
                "usage: sim-cli verify-blind-fingerprint --fingerprint <PATH> --key-env <ENV_NAME>"
            );
            return 2;
        }
    };
    let fingerprint = PathBuf::from(
        options
            .get("fingerprint")
            .expect("required option checked by parse_options"),
    );
    let key_env = options
        .get("key-env")
        .expect("required option checked by parse_options");

    match blind_gate::BlindUnsealToken::acquire(&fingerprint, key_env) {
        Ok(_token) => {
            println!("blind fingerprint gate: PASS");
            println!("  fingerprint file = {}", fingerprint.display());
            println!("  key env          = {key_env} (key value never displayed)");
            println!("  unseal token     = acquired (BlindHoldoutVault access permitted)");
            0
        }
        Err(error) => {
            eprintln!("blind fingerprint gate: FAIL");
            eprintln!("  reason = {error}");
            eprintln!(
                "  hint   = key values are never printed; check {key_env} and the fingerprint file"
            );
            2
        }
    }
}

// =============================================================================
// E8SIM-10B：通用「實驗即資料」入口 sim-cli run --spec <PATH> --out-dir <DIR>
// =============================================================================
//
// 本入口不含任何單一實驗參數：掃描盒、取樣數、選點配額全部來自 .toml 規格檔
// （sim_search::spec::ExperimentSpec）。副檔名固定 .e8bin / .e8meta.json。

/// Stage 2A 譜作用量密度的明文定義（寫入 .e8meta.json 的 dsi_definition）。
const SPECTRAL_ACTION_DEFINITION: &str = concat!(
    "s_spec(j) = Tr exp(-H_W^2/Lambda^2) / sum(star0_proper); ",
    "s_j = exp(j*ln(phi)/N_s_2a), j = 0..N_s_2a-1 (half-open); ",
    "c_perp = s_j * c0 over the first M_ph_2a non-origin inversion-symmetric Halton(2,3,5) shifts; ",
    "A1/mean = 2*|mean_j s_spec(j) exp(-2*pi*i*j/N)| / mean_j s_spec(j); ",
    "ptp/mean = (max_j s_spec - min_j s_spec) / mean_j s_spec."
);

/// 通用 run 子命令選項。
struct RunOptions {
    spec_path: PathBuf,
    out_dir: PathBuf,
    stage: String,
    dry_run: bool,
    allow_slow_reference: bool,
    stage2a_fp64: bool,
    /// E8SIM-11 執行期設定（三池／每階段預算／續跑）。
    runtime: RuntimeConfig,
    /// E8SIM-12：G5／卡尺全譜求解器改用 `zheevr$NEWLAPACK`（MRRR）。
    solver_mrrr: bool,
    /// 舊 4V Wilson–Dirac 對照路徑（顯式 SolverMode；環境變數僅入口層相容）。
    legacy_4v: bool,
    /// 多套件 3D 網格匯出 `.vtu`。
    export_vtu: bool,
}

fn parse_thread_count(raw: &str, flag: &str) -> Result<usize, String> {
    match raw.parse::<usize>() {
        Ok(value) if value >= 1 => Ok(value),
        _ => Err(format!(
            "option '{flag}' must be a positive integer, got '{raw}'"
        )),
    }
}

fn parse_run_options(args: &[String]) -> Result<RunOptions, String> {
    let mut spec_path: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut stage = "all".to_string();
    let mut dry_run = false;
    let mut allow_slow_reference = false;
    let mut stage2a_fp64 = false;
    let mut resume = false;
    let mut max_stage_seconds: Option<f64> = None;
    let mut geom_threads: Option<usize> = None;
    let mut sparse_threads: Option<usize> = None;
    let mut dense_threads: Option<usize> = None;
    let mut solver_mrrr = false;
    let mut legacy_4v = false;
    let mut export_vtu = false;
    let mut index = 0;
    while index < args.len() {
        let flag = &args[index];
        match flag.as_str() {
            "--dry-run" => {
                dry_run = true;
                index += 1;
            }
            "--resume" => {
                resume = true;
                index += 1;
            }
            "--allow-slow-reference" => {
                allow_slow_reference = true;
                index += 1;
            }
            "--stage2a-fp64" => {
                stage2a_fp64 = true;
                index += 1;
            }
            "--solver-mrrr" => {
                solver_mrrr = true;
                index += 1;
            }
            "--legacy-4v" => {
                legacy_4v = true;
                index += 1;
            }
            "--export-vtu" => {
                export_vtu = true;
                index += 1;
            }
            "--spec"
            | "--out-dir"
            | "--stage"
            | "--max-stage-seconds"
            | "--geom-threads"
            | "--sparse-threads"
            | "--dense-threads" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(format!("option '{flag}' requires a value"));
                };
                match flag.as_str() {
                    "--spec" => spec_path = Some(PathBuf::from(value)),
                    "--out-dir" => out_dir = Some(PathBuf::from(value)),
                    "--stage" => stage = value.clone(),
                    "--max-stage-seconds" => {
                        match value.parse::<f64>() {
                            Ok(seconds) if seconds.is_finite() && seconds >= 0.0 => {
                                max_stage_seconds = Some(seconds);
                            }
                            _ => {
                                return Err(format!(
                                    "option '--max-stage-seconds' must be a finite number >= 0.0, got '{value}'"
                                ))
                            }
                        }
                    }
                    "--geom-threads" => geom_threads = Some(parse_thread_count(value, flag)?),
                    "--sparse-threads" => sparse_threads = Some(parse_thread_count(value, flag)?),
                    _ => dense_threads = Some(parse_thread_count(value, flag)?),
                }
                index += 2;
            }
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    let spec_path = spec_path.ok_or_else(|| "missing required option '--spec'".to_string())?;
    let out_dir = out_dir.ok_or_else(|| "missing required option '--out-dir'".to_string())?;
    match stage.as_str() {
        "all" | "stage1" | "det-sample" => {}
        other => {
            return Err(format!(
                "unknown --stage '{other}' (allowed: all, stage1, det-sample)"
            ))
        }
    }
    let defaults = PoolConfig::detect();
    let requested = PoolConfig {
        geom: geom_threads.unwrap_or(defaults.geom),
        sparse: sparse_threads.unwrap_or(defaults.sparse),
        dense: dense_threads.unwrap_or(defaults.dense),
    };
    let runtime = RuntimeConfig {
        pools: requested.sanitized(),
        max_stage_seconds,
        resume,
    };
    runtime.validate().map_err(|error| format!("{error}"))?;
    Ok(RunOptions {
        spec_path,
        out_dir,
        stage,
        dry_run,
        allow_slow_reference,
        stage2a_fp64,
        runtime,
        solver_mrrr,
        legacy_4v,
        export_vtu,
    })
}

fn pruning_mode_from_spec(value: &str) -> PruningMode {
    if value == "explicit_bounds" {
        PruningMode::ExplicitBounds
    } else {
        PruningMode::UnprunedSweep
    }
}

fn window_kind_name(kind: u8) -> &'static str {
    match kind {
        0 => "HardStep",
        1 => "SmoothCos2",
        2 => "SmoothCos4",
        3 => "SmoothGaussian",
        _ => "Unknown",
    }
}

fn environment_fingerprint() -> String {
    let veclib = std::env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset".to_string());
    format!(
        "os={}; arch={}; vecLib_max_threads={}; available_parallelism={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        veclib,
        std::thread::available_parallelism()
            .map(|value| value.get())
            .unwrap_or(0)
    )
}

fn write_error(stage: &str, error: &CampaignError) -> u8 {
    eprintln!("sim-cli run ({stage}): {error}");
    3
}

/// 解析 spec 檔並回報 (原文, SHA-256, ExperimentSpec)。
fn load_spec(path: &Path) -> Result<(String, String, ExperimentSpec), String> {
    let loader = TomlSubsetLoader::new();
    let (experiment, text) = loader.load_file(path).map_err(|error| format!("{error}"))?;
    let sha256 = blind_gate::sha256_hex(text.as_bytes());
    Ok((text, sha256, experiment))
}

/// E8SIM-12（D7 裁決 b）：從既有 `.e8meta.json` 文字抽出 `backend` 區塊的 (gemm, solver)。
///
/// 只做本專案確定性 JSON 的定點掃描（`backend` 是固定欄位順序的最後一個區塊）；
/// 區塊為 `null`／不存在時回 None（舊產物或非 run 產物）。
fn parse_meta_backend(text: &str) -> Option<(String, String, Option<String>)> {
    let anchor = text.rfind("\"backend\":")?;
    let rest = text[anchor + "\"backend\":".len()..].trim_start();
    if rest.starts_with("null") {
        return None;
    }
    let gemm = json_string_field(rest, "gemm")?;
    let solver = json_string_field(rest, "solver")?;
    let solver_mode = json_string_field(rest, "solver_mode");
    Some((gemm, solver, solver_mode))
}

/// 在 JSON 片段抽出第一個 `"key": "value"` 字串欄位。
fn json_string_field(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":");
    let start = text.find(&needle)? + needle.len();
    let rest = text[start..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

/// E8SIM-12（D7 裁決 b）：`--resume` 前比對 out-dir 既有 `.e8meta.json` 的 backend。
///
/// 任一既有 meta 記錄的 `(gemm, solver)` 與本次選擇不同即拒絕（呼叫端 exit 3），
/// 避免同一 out-dir 的 `.e8ckpt` 混用不同加速後端的數值。
fn verify_resume_backend_matches(out_dir: &Path, backend: &C1EigenBackend) -> Result<(), String> {
    let expected_gemm = backend.gemm_descriptor().name;
    let expected_solver = backend.descriptor().name;
    let expected_mode = backend.solver_mode().as_str();
    let entries = match fs::read_dir(out_dir) {
        Ok(entries) => entries,
        Err(_) => return Ok(()),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let is_meta = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.ends_with(".e8meta.json"))
            .unwrap_or(false);
        if !is_meta {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Some((gemm, solver, solver_mode)) = parse_meta_backend(&text) else {
            continue;
        };
        let mode_mismatch = solver_mode
            .as_deref()
            .is_some_and(|mode| mode != expected_mode);
        if gemm != expected_gemm || solver != expected_solver || mode_mismatch {
            return Err(format!(
                "backend 不一致：{} 記錄 gemm='{}' solver='{}' mode='{}'，本次選擇 gemm='{}' solver='{}' mode='{}'；請換 out-dir 或刪 .e8ckpt（拒絕混用不同求解模式／加速後端的檢查點）",
                path.display(),
                gemm,
                solver,
                solver_mode.as_deref().unwrap_or("missing"),
                expected_gemm,
                expected_solver,
                expected_mode
            ));
        }
    }
    Ok(())
}

fn legacy_4v_requested(flag: bool) -> bool {
    flag || matches!(
        std::env::var("E8SIM_LEGACY_4V").ok().as_deref(),
        Some("1") | Some("true")
    )
}

fn solver_mode_from_cli(flag: bool) -> SolverMode {
    if legacy_4v_requested(flag) {
        SolverMode::Legacy4V
    } else {
        SolverMode::Chiral2V
    }
}

fn atomic_write(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_file_name(format!(
        ".{}.{}.tmp",
        path.file_name().and_then(|v| v.to_str()).unwrap_or("out"),
        std::process::id()
    ));
    std::fs::write(&tmp, bytes).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("rename {}: {e}", path.display()))?;
    Ok(())
}

fn write_c1_run_artifacts(
    experiment: &ExperimentSpec,
    options: &RunOptions,
    spec_text: &str,
    sha256: &str,
    backend: &C1EigenBackend,
    wall_seconds: f64,
    status: &str,
) -> Result<(), String> {
    atomic_write(
        &options.out_dir.join("spec.snapshot.toml"),
        spec_text.as_bytes(),
    )?;
    let mut manifest = sim_search::manifest::RunManifest::new(
        experiment.name.clone(),
        "c1",
        options.spec_path.display().to_string(),
        sha256,
        backend.backend_meta(),
    );
    manifest.wall_seconds = wall_seconds;
    manifest.run_status = status.to_string();
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&options.out_dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    for file in files {
        manifest
            .push_artifact(&file)
            .map_err(|e| format!("{e:?}"))?;
    }
    manifest
        .write_to(options.out_dir.join("run_manifest.json"))
        .map_err(|e| format!("{e:?}"))
}

fn run_experiment(args: &[String]) -> u8 {
    let options = match parse_run_options(args) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("sim-cli run: {message}");
            println!("usage: sim-cli run --spec <PATH> --out-dir <DIR> [--stage all|stage1|det-sample] [--dry-run] [--solver-mrrr] [--legacy-4v] [--export-vtu]");
            return 2;
        }
    };
    match TomlSubsetLoader::new().load_suite_file(&options.spec_path) {
        Ok((SuiteSpec::C1(_), _)) => {}
        Ok((_suite, _)) => {
            return match suites_run::run_suite_file(
                &options.spec_path,
                &options.out_dir,
                options.export_vtu,
            ) {
                Ok(()) => 0,
                Err(error) => {
                    eprintln!("sim-cli run: {error}");
                    3
                }
            };
        }
        Err(_) => {}
    }
    let (spec_text, sha256, experiment) = match load_spec(&options.spec_path) {
        Ok(loaded) => loaded,
        Err(message) => {
            eprintln!("sim-cli run: {message}");
            return 2;
        }
    };
    let spec_path_text = options.spec_path.display().to_string();
    let mode = solver_mode_from_cli(options.legacy_4v);
    let backend = (if options.solver_mrrr {
        C1EigenBackend::select_mrrr()
    } else {
        C1EigenBackend::select()
    })
    .with_solver_mode(mode);
    let solver = backend.descriptor();
    let environment = environment_fingerprint();
    println!("e8sim-10b experiment :: {}", experiment.name);
    println!("  spec           = {spec_path_text}");
    println!("  spec_sha256    = {sha256}");
    println!("  schema         = {}", experiment.schema_version);
    println!(
        "  solver         = {} (accelerated = {})",
        solver.name,
        backend.is_accelerated()
    );
    println!("  environment    = {environment}");
    let veclib = std::env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset".to_string());
    println!("  backend        = {}", solver.name);
    println!("  VECLIB_MAXIMUM_THREADS = {veclib}");
    let precision = if options.stage2a_fp64 {
        Stage2APrecision::Fp64
    } else {
        backend.default_stage2a_precision()
    };
    println!("  stage2a_precision = {}", precision.as_str());
    print_runtime_config(&options.runtime, None);

    if options.dry_run {
        return run_dry(&experiment, &options);
    }

    // 協議 v1.2 後端鎖：macOS 上跑 Stage 2 卻拿到 CpuReference（未開 accel-accelerate）
    // 會在 8 核上慢 5–15 倍，必須顯式確認（--allow-slow-reference）才放行。
    if experiment.stage2.enabled
        && cfg!(target_os = "macos")
        && !backend.is_accelerated()
        && !options.allow_slow_reference
    {
        eprintln!(
            "sim-cli run: Stage 2 requires the Apple Accelerate backend on macOS, but the selected backend is '{}'. Rebuild with --features sim-search/accel-accelerate, or pass --allow-slow-reference to run the pure-Rust reference solver.",
            solver.name
        );
        return 4;
    }
    if let Err(error) = fs::create_dir_all(&options.out_dir) {
        eprintln!(
            "sim-cli run: cannot create {}: {error}",
            options.out_dir.display()
        );
        return 3;
    }

    // E8SIM-12（D7 裁決 b）：--resume 前比對既有產物的 backend；不一致即拒絕。
    if options.runtime.resume {
        if let Err(message) = verify_resume_backend_matches(&options.out_dir, &backend) {
            eprintln!("sim-cli run: {message}");
            return 3;
        }
    }

    // ---- E8SIM-11：建立三池（程式內 ThreadPoolBuilder）＋檢查點＋進度接收器 ----
    let pools = match RuntimePools::build(options.runtime.pools) {
        Ok(pools) => pools,
        Err(error) => {
            eprintln!("sim-cli run: cannot build runtime pools: {error}");
            return 3;
        }
    };
    let checkpoint_path = options.out_dir.join(".e8ckpt");
    let checkpoint = match Checkpoint::open_or_create(&checkpoint_path, options.runtime.resume) {
        Ok(checkpoint) => checkpoint,
        Err(error) => {
            eprintln!("sim-cli run: checkpoint error: {error}");
            return 3;
        }
    };
    print_runtime_config(&options.runtime, Some(&pools));
    println!(
        "[runtime] checkpoint = {} ({} completed record(s) loaded, resume = {})",
        checkpoint.path().display(),
        checkpoint.len(),
        options.runtime.resume
    );
    let progress = StderrProgress;
    let stage_runtime = StageRuntime {
        config: &options.runtime,
        pools: &pools,
        progress: &progress,
        checkpoint: Some(&checkpoint),
    };
    let mut run_report = RunReport::default();

    // ---- Stage 1：幾何 DSI 全量掃描（所有 stage 模式都需要，供選點與基準）----
    let (campaign, stage1_report) =
        match run_stage1_campaign_with_runtime(&experiment, &stage_runtime) {
            Ok(result) => result,
            Err(error) => return write_error("stage1", &error),
        };
    let stage1_ms = stage1_report.elapsed_ms();
    let stage1_complete = stage1_report.status == StageStatus::Complete;
    run_report.push_stage(stage1_report);
    println!(
        "[stage1] candidates = {}, geometry_groups = {}, hardstep_baseline = {:.9e}",
        campaign.candidates.len(),
        campaign.geometry_groups,
        campaign.hardstep_baseline
    );
    let stage1_meta = build_stage1_meta(
        &experiment,
        &spec_path_text,
        &sha256,
        &solver,
        &environment,
        campaign.records.len(),
        campaign.hardstep_baseline,
        precision,
        &backend.backend_meta(),
    );
    if let Err(message) = write_bin(
        &options.out_dir.join("stage1_geom.e8bin"),
        &campaign.records,
    ) {
        eprintln!("sim-cli run: stage1 write failed: {message}");
        return 3;
    }
    if let Err(message) = write_meta_with_report(
        &stage1_meta,
        options.out_dir.join("stage1_geom.e8meta.json"),
        &run_report,
    ) {
        eprintln!("sim-cli run: stage1 meta write failed: {message}");
        return 3;
    }
    if let Err(message) = fs::write(
        options.out_dir.join("stage1_summary.txt"),
        stage1_summary(&experiment, &campaign),
    ) {
        eprintln!("sim-cli run: stage1 summary write failed: {message}");
        return 3;
    }
    report_stage1(&experiment, &campaign);

    // A5：`[timing] stage1` 必須是實測毫秒，且與 `[stage] stage1 end` 同來源。
    println!("[timing] stage1 = {stage1_ms} ms");
    if !stage1_complete {
        warn_timed_out(&run_report);
        return 0;
    }
    if options.stage == "stage1" {
        println!(
            "[done] stage1 only; outputs in {}",
            options.out_dir.display()
        );
        return 0;
    }
    if options.stage == "det-sample" {
        return run_det_sample(
            &experiment,
            &options,
            &spec_path_text,
            &sha256,
            &campaign,
            &run_report,
            stage1_ms,
        );
    }

    // ---- Stage 2：通用引擎跑完整漏斗（選點 -> 2A -> 高解析複核 -> 2B -> 2C）----
    let (mut result, stage2_report) = match run_stage2_campaign_with_runtime(
        &experiment,
        &campaign,
        &backend,
        precision,
        &stage_runtime,
    ) {
        Ok(result) => result,
        Err(error) => return write_error("stage2", &error),
    };
    for stage in stage2_report.stages {
        run_report.push_stage(stage);
    }
    run_report.checkpoint_replays = stage2_report.checkpoint_replays;
    result.timings.stage1_ms = stage1_ms;
    println!("[stage2] plan_configs = {}", result.plan.len());
    println!(
        "[stage2a] scheme_b_points = {}, scheme_a_points = {} (M_ph = {})",
        result.scheme_b.len(),
        result.scheme_a.len(),
        experiment.stage2.m_phason_2a
    );
    println!(
        "[refine] refined_points = {} (M_ph = {})",
        result.refined_points, experiment.stage2.refined_m_phason
    );
    if experiment.stage2.g5_enabled {
        let finite = result
            .g5
            .iter()
            .filter(|point| point.m_gamma.is_finite())
            .count();
        let best = result
            .g5
            .iter()
            .filter(|point| point.m_gamma.is_finite())
            .map(|point| point.m_gamma)
            .fold(f64::INFINITY, f64::min);
        println!(
            "[stage2b] g5_candidates = {}, finite = {finite}, min_m_gamma = {best:.6e}",
            result.g5.len()
        );
    }
    if experiment.stage2.caliper_enabled {
        let survivors = result
            .caliper
            .iter()
            .filter(|point| point.c_em_sq.is_finite() && (point.c_em_sq - 1.0).abs() < 0.01)
            .count();
        println!(
            "[stage2c] caliper_done = {}, c_EM^2 within 1 percent = {survivors}",
            result.caliper.len()
        );
    }
    let timings = result.timings;
    println!(
        "[timing] stage1 = {} ms, selection = {} ms, stage2a = {} ms, refine = {} ms, g5 = {} ms, caliper = {} ms, stage2_total = {} ms",
        timings.stage1_ms,
        timings.selection_ms,
        timings.stage2a_ms,
        timings.refine_ms,
        timings.g5_ms,
        timings.caliper_ms,
        timings.stage2_total_ms
    );
    print_dedup_summary(&run_report);
    println!("{}", backend.summary_line());
    let plan = result.plan;
    let scheme_b = result.scheme_b;
    let scheme_a = result.scheme_a;
    let g5_points = result.g5;
    let caliper_points = result.caliper;

    // ---- 分檔落盤（方案 B / 方案 A）----
    let selection_rule = selection_rule_text(&experiment);
    for (stage, points, pruning) in [
        (
            "stage2_scheme_b",
            &scheme_b,
            pruning_mode_from_spec(&experiment.stage2.pruning_mode),
        ),
        (
            "stage2_scheme_a",
            &scheme_a,
            pruning_mode_from_spec(&experiment.stage2.pruning_mode),
        ),
    ] {
        let records = stage2_records(points, &g5_points, &caliper_points);
        let meta = build_stage2_meta(
            &experiment,
            &spec_path_text,
            &sha256,
            &solver,
            &environment,
            stage,
            records.len(),
            campaign.hardstep_baseline,
            &selection_rule,
            pruning,
            precision,
            &backend.backend_meta(),
        );
        if let Err(message) = write_bin(&options.out_dir.join(format!("{stage}.e8bin")), &records) {
            eprintln!("sim-cli run: {stage} write failed: {message}");
            return 3;
        }
        if let Err(message) = write_meta_with_report(
            &meta,
            options.out_dir.join(format!("{stage}.e8meta.json")),
            &run_report,
        ) {
            eprintln!("sim-cli run: {stage} meta write failed: {message}");
            return 3;
        }
    }
    let summary = stage2_summary(
        &experiment,
        &plan,
        &scheme_b,
        &scheme_a,
        &g5_points,
        &caliper_points,
    );
    if let Err(message) = fs::write(options.out_dir.join("stage2_summary.tsv"), &summary) {
        eprintln!("sim-cli run: stage2 summary write failed: {message}");
        return 3;
    }
    report_stage2(
        &experiment,
        &scheme_b,
        &scheme_a,
        &g5_points,
        &caliper_points,
    );
    if run_report.status() == RunStatus::TimedOutPartial {
        let wall_seconds = (stage1_ms + timings.stage2_total_ms) as f64 / 1000.0;
        if let Err(message) = write_c1_run_artifacts(
            &experiment,
            &options,
            &spec_text,
            &sha256,
            &backend,
            wall_seconds,
            run_report.status().as_str(),
        ) {
            eprintln!("sim-cli run: manifest write failed: {message}");
            return 3;
        }
        warn_timed_out(&run_report);
        println!(
            "[done] partial outputs in {} (run_status = timed_out_partial)",
            options.out_dir.display()
        );
        return 0;
    }
    let wall_seconds = (stage1_ms + timings.stage2_total_ms) as f64 / 1000.0;
    if let Err(message) = write_c1_run_artifacts(
        &experiment,
        &options,
        &spec_text,
        &sha256,
        &backend,
        wall_seconds,
        run_report.status().as_str(),
    ) {
        eprintln!("sim-cli run: manifest write failed: {message}");
        return 3;
    }
    println!("[done] outputs in {}", options.out_dir.display());
    0
}

fn run_dry(experiment: &ExperimentSpec, options: &RunOptions) -> u8 {
    let candidates = match experiment.stage1_candidates() {
        Ok(candidates) => candidates,
        Err(error) => {
            eprintln!("sim-cli run: {error}");
            return 2;
        }
    };
    let groups = match experiment.geometry_group_count(&candidates) {
        Ok(groups) => groups,
        Err(error) => {
            eprintln!("sim-cli run: {error}");
            return 2;
        }
    };
    println!("[dry-run] stage1_candidates = {}", candidates.len());
    println!("[dry-run] stage1_geometry_groups = {groups}");
    println!(
        "[dry-run] stage1_voronoi_builds = {}",
        groups * (experiment.stage1.n_scales + 1) * experiment.stage1.m_phason
    );
    if experiment.stage2.enabled {
        let kappa_count = experiment.stage2.kappa_perp_values.len();
        println!("[dry-run] stage2_kappa_per_window_kind = {}", kappa_count);
        println!(
            "[dry-run] stage2_top_k_per_window = {} over {:?}",
            experiment.stage2.top_k_per_window,
            experiment
                .stage2
                .top_k_window_kinds
                .iter()
                .map(|kind| *kind as u8)
                .collect::<Vec<_>>()
        );
        let per_config_solves_2a =
            experiment.stage2.n_scales_2a * experiment.stage2.m_phason_2a * (kappa_count + 1);
        println!("[dry-run] stage2a_solves_per_config = {per_config_solves_2a}");
        println!(
            "[dry-run] stage2a_refined_m_phason = {} (top {})",
            experiment.stage2.refined_m_phason, experiment.stage2.refined_top_n
        );
        println!(
            "[dry-run] stage2 quota: top_k_per_window={}, canonical_controls={:?}, stratified_slices={} x per_slice={}",
            experiment.stage2.top_k_per_window,
            experiment
                .stage2
                .canonical_controls
                .iter()
                .map(|kind| *kind as u8)
                .collect::<Vec<_>>(),
            experiment.stage2.stratified_slices,
            experiment.stage2.stratified_per_slice
        );
    }
    println!(
        "[dry-run] stage = {} (out-dir would be {})",
        options.stage,
        options.out_dir.display()
    );
    0
}

fn write_bin(path: &Path, records: &[CandidateRecord]) -> Result<(), String> {
    let writer = E8BinWriter::create(path).map_err(|error| format!("{error:?}"))?;
    writer
        .write_batch(records)
        .map_err(|error| format!("{error:?}"))?;
    writer.flush().map_err(|error| format!("{error:?}"))
}

/// 寫入 `.e8meta.json` 並注入 runtime 欄位（run_status／completed_tasks／total_tasks／dedup／checkpoint_replays）。
fn write_meta_with_report(
    meta: &E8Meta,
    path: impl AsRef<Path>,
    report: &RunReport,
) -> Result<(), String> {
    fs::write(path.as_ref(), meta_json_with_run_report(meta, report))
        .map_err(|error| error.to_string())
}

/// 印出去重總帳（PO 清單「6 唯一／12 命中」可直接從 log 驗證）。
fn print_dedup_summary(report: &RunReport) {
    let mut stage_stats: Vec<(&str, DedupStats)> = Vec::new();
    for stage in &report.stages {
        if stage.dedup.unique > 0 || stage.dedup.hits > 0 {
            stage_stats.push((stage.stage.as_str(), stage.dedup));
        }
    }
    if stage_stats.is_empty() {
        return;
    }
    let mut parts: Vec<String> = Vec::with_capacity(stage_stats.len());
    for (stage, stats) in &stage_stats {
        parts.push(format!(
            "{stage}: unique={} executed={} hits={}",
            stats.unique, stats.executed, stats.hits
        ));
    }
    let total = report.dedup();
    println!(
        "[dedup] {} | total: unique={} executed={} hits={} | checkpoint_replays={}",
        parts.join(" | "),
        total.unique,
        total.executed,
        total.hits,
        report.checkpoint_replays
    );
}

/// 逾時警告（stderr；依 DoR D5，exit code 仍為 0）。
fn warn_timed_out(report: &RunReport) {
    let stage = report
        .timed_out_stage()
        .map(|stage| stage.stage.as_str())
        .unwrap_or("unknown");
    eprintln!(
        "sim-cli run: WARNING: stage '{stage}' hit --max-stage-seconds; run_status = \"timed_out_partial\" (completed {} / {} tasks). Partial outputs were written; re-run with --resume to continue from the checkpoint.",
        report.completed_tasks(),
        report.total_tasks()
    );
}

/// 印出 runtime 設定（三池、預算、resume；`pools` 存在時印實際建置結果）。
fn print_runtime_config(config: &RuntimeConfig, pools: Option<&RuntimePools>) {
    let effective = pools.map(RuntimePools::config).unwrap_or(config.pools);
    println!(
        "[runtime] pools: geom = {}, sparse = {}, dense = {} (in-process ThreadPoolBuilder; dense hard cap = 2)",
        effective.geom, effective.sparse, effective.dense
    );
    if pools.is_some() {
        println!(
            "[runtime] available_parallelism = {}",
            std::thread::available_parallelism()
                .map(|value| value.get())
                .unwrap_or(0)
        );
    }
    let max_stage = match config.max_stage_seconds {
        Some(seconds) => format!("{seconds:.3}s"),
        None => "none".to_string(),
    };
    println!(
        "[runtime] max_stage_seconds = {max_stage}, resume = {}",
        config.resume
    );
}

fn stage1_dsi_meta(experiment: &ExperimentSpec) -> DsiMeta {
    let geometry = &experiment.geometry;
    let mut min_kind = u8::MAX;
    let mut max_kind = 0u8;
    for kind in &geometry.window_kinds {
        min_kind = min_kind.min(*kind as u8);
        max_kind = max_kind.max(*kind as u8);
    }
    DsiMeta {
        definition: Q_GEOM_DEFINITION,
        n_s: experiment.stage1.n_scales,
        m_ph: experiment.stage1.m_phason,
        phason_radius: experiment.stage1.phason_radius,
        r_par_cut: geometry.r_par_cut,
        w0_range: (geometry.w0_min, geometry.w0_max),
        sigma_w_range: sigma_w_range(experiment),
        kappa_perp_range: (0.0, 0.0),
        window_kind_range: (min_kind, max_kind),
        window_kind_rule: "spec_list_order",
    }
}

fn sigma_w_range(experiment: &ExperimentSpec) -> (f64, f64) {
    let values = &experiment.geometry.sigma_w_values;
    if values.is_empty() {
        return (0.0, 0.0);
    }
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for &value in values {
        min = min.min(value);
        max = max.max(value);
    }
    (min, max)
}

fn kappa_range(experiment: &ExperimentSpec) -> (f64, f64) {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for &value in &experiment.stage2.kappa_perp_values {
        min = min.min(value);
        max = max.max(value);
    }
    (min, max)
}

#[allow(clippy::too_many_arguments)]
fn build_stage1_meta(
    experiment: &ExperimentSpec,
    spec_path: &str,
    sha256: &str,
    solver: &sim_core::traits::SolverDescriptor,
    environment: &str,
    record_count: usize,
    hardstep_baseline: f64,
    precision: Stage2APrecision,
    backend_meta: &BackendMeta,
) -> E8Meta {
    E8Meta::new(
        record_count as u64,
        pruning_mode_from_spec(&experiment.stage1.pruning_mode),
        None,
        None,
    )
    .with_dsi_scan(stage1_dsi_meta(experiment))
    .with_spec(spec_meta(spec_path, sha256))
    .with_campaign(campaign_meta(
        "stage1_geom",
        experiment,
        hardstep_baseline,
        Q_GEOM_DEFINITION,
        "full_spec_sweep_dedup_by_window_kind_wcut_sigma",
        solver,
        environment,
        precision.as_str(),
    ))
    .with_backend(backend_meta.clone())
}

fn selection_rule_text(experiment: &ExperimentSpec) -> String {
    let stage2 = &experiment.stage2;
    let kinds: Vec<&str> = stage2
        .top_k_window_kinds
        .iter()
        .map(|kind| window_kind_name(*kind as u8))
        .collect();
    let controls: Vec<&str> = stage2
        .canonical_controls
        .iter()
        .map(|kind| window_kind_name(*kind as u8))
        .collect();
    format!(
        "spec quota: top_k_per_window={} over [{}], spread across w0 slices (>=1 per slice); canonical_controls=[{}] at w0={}; stratified_slices={} x per_slice={}; refined_top_n={} at M_ph={}",
        stage2.top_k_per_window,
        kinds.join(", "),
        controls.join(", "),
        stage2.canonical_w0,
        stage2.stratified_slices,
        stage2.stratified_per_slice,
        stage2.refined_top_n,
        stage2.refined_m_phason
    )
}

#[allow(clippy::too_many_arguments)]
fn build_stage2_meta(
    experiment: &ExperimentSpec,
    spec_path: &str,
    sha256: &str,
    solver: &sim_core::traits::SolverDescriptor,
    environment: &str,
    stage: &str,
    record_count: usize,
    hardstep_baseline: f64,
    selection_rule: &str,
    pruning: PruningMode,
    precision: Stage2APrecision,
    backend_meta: &BackendMeta,
) -> E8Meta {
    let geometry = &experiment.geometry;
    let mut min_kind = u8::MAX;
    let mut max_kind = 0u8;
    for kind in &geometry.window_kinds {
        min_kind = min_kind.min(*kind as u8);
        max_kind = max_kind.max(*kind as u8);
    }
    let dsi_meta = DsiMeta {
        definition: SPECTRAL_ACTION_DEFINITION,
        n_s: experiment.stage2.n_scales_2a,
        m_ph: experiment.stage2.m_phason_2a,
        phason_radius: experiment.stage1.phason_radius,
        r_par_cut: geometry.r_par_cut,
        w0_range: (geometry.w0_min, geometry.w0_max),
        sigma_w_range: sigma_w_range(experiment),
        kappa_perp_range: kappa_range(experiment),
        window_kind_range: (min_kind, max_kind),
        window_kind_rule: "spec_quota_selection",
    };
    E8Meta::new(record_count as u64, pruning, None, None)
        .with_dsi_scan(dsi_meta)
        .with_spec(spec_meta(spec_path, sha256))
        .with_campaign(campaign_meta(
            stage,
            experiment,
            hardstep_baseline,
            SPECTRAL_ACTION_DEFINITION,
            selection_rule,
            solver,
            environment,
            precision.as_str(),
        ))
        .with_backend(backend_meta.clone())
}

fn stage1_summary(experiment: &ExperimentSpec, campaign: &Stage1Campaign) -> String {
    let mut lines = Vec::new();
    lines.push(format!("spec = {}", experiment.name));
    lines.push(format!("candidates = {}", campaign.candidates.len()));
    lines.push(format!("geometry_groups = {}", campaign.geometry_groups));
    lines.push(format!(
        "hardstep_baseline_dsi_amp = {:.17e}",
        campaign.hardstep_baseline
    ));
    lines.push("kind	w0	sigma_w	dsi_amp	voronoi_div_err".to_string());
    for (candidate, record) in campaign.candidates.iter().zip(campaign.records.iter()) {
        lines.push(format!(
            "{}	{:.17e}	{:.17e}	{:.17e}	{:.3e}",
            window_kind_name(candidate.knobs.window_kind as u8),
            candidate.knobs.w0,
            candidate.knobs.sigma_w,
            record.dsi_amp,
            record.voronoi_div_err
        ));
    }
    lines.join("\n") + "\n"
}

fn report_stage1(experiment: &ExperimentSpec, campaign: &Stage1Campaign) {
    for kind in &experiment.geometry.window_kinds {
        let mut values = Vec::new();
        for (candidate, record) in campaign.candidates.iter().zip(campaign.records.iter()) {
            if candidate.knobs.window_kind == *kind && record.dsi_amp.is_finite() {
                values.push(record.dsi_amp);
            }
        }
        if values.is_empty() {
            continue;
        }
        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        println!(
            "[stage1] {}: n = {} min = {min:.9e} max = {max:.9e} mean = {mean:.9e}",
            window_kind_name(*kind as u8),
            values.len()
        );
    }
    let mut ranked: Vec<(f64, usize)> = campaign
        .records
        .iter()
        .enumerate()
        .filter(|(_, record)| record.dsi_amp.is_finite())
        .map(|(index, record)| (record.dsi_amp, index))
        .collect();
    ranked.sort_by(|left, right| {
        left.0
            .partial_cmp(&right.0)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for (rank, (value, index)) in ranked.iter().take(5).enumerate() {
        let knobs = campaign.candidates[*index].knobs;
        println!(
            "[stage1] top{} dsi = {value:.9e} ({} w0 = {:.6}, sigma = {:.3})",
            rank + 1,
            window_kind_name(knobs.window_kind as u8),
            knobs.w0,
            knobs.sigma_w
        );
    }
}

fn stage2_summary(
    experiment: &ExperimentSpec,
    plan: &[sim_search::pipeline::Stage2PlanEntry],
    scheme_b: &[SpectralActionPoint],
    scheme_a: &[SpectralActionPoint],
    g5: &[sim_search::pipeline::G5Point],
    caliper: &[sim_search::pipeline::CaliperPoint],
) -> String {
    let mut lines = Vec::new();
    lines.push("scheme	role	kind	w0	sigma_w	kappa_perp	m_phason	a1_over_mean	ptp_over_mean	mean	m_gamma	c_em_sq".to_string());
    for (label, points) in [("SchemeB", scheme_b), ("SchemeA", scheme_a)] {
        for point in points {
            let role = plan
                .iter()
                .find(|entry| entry.knobs == point.knobs)
                .map(|entry| entry.role)
                .unwrap_or("extra");
            let g5_value = g5
                .iter()
                .find(|candidate| candidate.scheme == point.scheme && candidate.id == point.id)
                .map(|candidate| candidate.m_gamma)
                .unwrap_or(f64::NAN);
            let c_em_sq = caliper
                .iter()
                .find(|candidate| candidate.scheme == point.scheme && candidate.id == point.id)
                .map(|candidate| candidate.c_em_sq)
                .unwrap_or(f64::NAN);
            lines.push(format!(
                "{label}	{}	{}	{:.17e}	{:.17e}	{:.17e}	{}	{:.17e}	{:.17e}	{:.17e}	{:.6e}	{:.6e}",
                role,
                window_kind_name(point.knobs.window_kind as u8),
                point.knobs.w0,
                point.knobs.sigma_w,
                point.kappa_perp,
                point.m_phason,
                point.a1_over_mean,
                point.ptp_over_mean,
                point.mean,
                g5_value,
                c_em_sq,
            ));
        }
    }
    let _ = experiment;
    lines.join("\n") + "\n"
}

fn report_stage2(
    experiment: &ExperimentSpec,
    scheme_b: &[SpectralActionPoint],
    scheme_a: &[SpectralActionPoint],
    g5: &[sim_search::pipeline::G5Point],
    caliper: &[sim_search::pipeline::CaliperPoint],
) {
    for (label, points) in [("SchemeB", scheme_b), ("SchemeA", scheme_a)] {
        let mut ranked: Vec<&SpectralActionPoint> = points
            .iter()
            .filter(|point| point.a1_over_mean.is_finite())
            .collect();
        ranked.sort_by(|left, right| {
            left.a1_over_mean
                .partial_cmp(&right.a1_over_mean)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some(best) = ranked.first() {
            println!(
                "[stage2a] {label} best A1/mean = {:.6e}, ptp/mean = {:.6e} ({} w0 = {:.6}, sigma = {:.3}, kappa = {:.3})",
                best.a1_over_mean,
                best.ptp_over_mean,
                window_kind_name(best.knobs.window_kind as u8),
                best.knobs.w0,
                best.knobs.sigma_w,
                best.kappa_perp
            );
        }
        let below = ranked
            .iter()
            .filter(|point| point.a1_over_mean < experiment.stage2.refine_a1_over_mean_below)
            .count();
        println!(
            "[stage2a] {label}: {} points, A1/mean < {:.4}% = {}",
            points.len(),
            experiment.stage2.refine_a1_over_mean_below * 100.0,
            below
        );
    }
    for point in g5 {
        if point.m_gamma.is_finite() && point.m_gamma < experiment.stage2.caliper_m_gamma_below {
            println!(
                "[stage2b] m_gamma below threshold: {:.6e} ({} scheme, id {})",
                point.m_gamma,
                point.scheme.as_str(),
                point.id
            );
        }
    }
    for point in caliper {
        println!(
            "[stage2c] c_EM^2 = {:.9e} (dev {:.3e}) {} id {}",
            point.c_em_sq,
            (point.c_em_sq - 1.0).abs(),
            point.scheme.as_str(),
            point.id
        );
    }
}

fn run_det_sample(
    experiment: &ExperimentSpec,
    options: &RunOptions,
    spec_path: &str,
    sha256: &str,
    campaign: &Stage1Campaign,
    report: &RunReport,
    stage1_ms: u128,
) -> u8 {
    let knobs = match experiment.canonical_knobs(WindowKind::HardStep) {
        Some(knobs) => knobs,
        None => {
            eprintln!("sim-cli run: canonical HardStep knobs unavailable");
            return 3;
        }
    };
    let kappa = experiment.stage2.kappa_perp_values[experiment.stage2.kappa_perp_values.len() / 2];
    let backend = (if options.solver_mrrr {
        C1EigenBackend::select_mrrr()
    } else {
        C1EigenBackend::select()
    })
    .with_solver_mode(solver_mode_from_cli(options.legacy_4v));
    let solver = backend.descriptor();
    let environment = environment_fingerprint();
    let precision = if options.stage2a_fp64 {
        Stage2APrecision::Fp64
    } else {
        backend.default_stage2a_precision()
    };

    let scheme_b = match evaluate_spectral_action_point(
        experiment,
        &knobs,
        kappa,
        SchemeKind::SchemeB,
        experiment.stage2.m_phason_2a,
        &backend,
        precision,
        true,
    ) {
        Ok(point) => point,
        Err(error) => return write_error("det-sample-2a-b", &error),
    };
    let scheme_a = match evaluate_spectral_action_point(
        experiment,
        &knobs,
        0.0,
        SchemeKind::SchemeA,
        experiment.stage2.m_phason_2a,
        &backend,
        precision,
        true,
    ) {
        Ok(point) => point,
        Err(error) => return write_error("det-sample-2a-a", &error),
    };
    let g5 = match run_stage2_g5(experiment, std::slice::from_ref(&scheme_b), &backend) {
        Ok(points) => points,
        Err(error) => return write_error("det-sample-g5", &error),
    };
    let caliper = match run_stage2_caliper(experiment, std::slice::from_ref(&scheme_b), &backend) {
        Ok(points) => points,
        Err(error) => return write_error("det-sample-caliper", &error),
    };
    println!(
        "[det-sample] scheme_b A1/mean = {:.17e} ptp/mean = {:.17e}",
        scheme_b.a1_over_mean, scheme_b.ptp_over_mean
    );
    println!(
        "[det-sample] scheme_a A1/mean = {:.17e} ptp/mean = {:.17e}",
        scheme_a.a1_over_mean, scheme_a.ptp_over_mean
    );
    println!(
        "[det-sample] m_gamma = {:.17e}, c_EM^2 = {:.17e}",
        g5[0].m_gamma, caliper[0].c_em_sq
    );
    println!("{}", backend.summary_line());

    let mut records = Vec::new();
    for (id, role) in [
        (0u64, "scheme_b_2a"),
        (1, "scheme_a_2a"),
        (2, "g5_m_gamma"),
        (3, "caliper_c_em_sq"),
    ] {
        let mut record = CandidateRecord::new_unevaluated(
            CandidateId(id),
            EvalStage::Stage2Spectrum,
            Verdict::Pass,
            knobs.window_kind as u8,
            knobs.w0,
            knobs.sigma_w,
            kappa,
            knobs.a_tau,
        );
        match id {
            0 => record.dsi_amp = scheme_b.a1_over_mean,
            1 => {
                record.kappa_perp = 0.0;
                record.dsi_amp = scheme_a.a1_over_mean;
            }
            2 => record.m_gamma = g5[0].m_gamma,
            _ => record.c_em_sq = caliper[0].c_em_sq,
        }
        println!("[det-sample] record {id} = {role}");
        records.push(record);
    }
    let selection_rule =
        "determinism sample: canonical config; scheme B/A 2A, G5, caliper".to_string();
    let meta = build_stage2_meta(
        experiment,
        spec_path,
        sha256,
        &solver,
        &environment,
        "det_sample",
        records.len(),
        campaign.hardstep_baseline,
        &selection_rule,
        pruning_mode_from_spec(&experiment.stage2.pruning_mode),
        precision,
        &backend.backend_meta(),
    );
    if let Err(message) = write_bin(&options.out_dir.join("det_sample.e8bin"), &records) {
        eprintln!("sim-cli run: det-sample write failed: {message}");
        return 3;
    }
    if let Err(message) = write_meta_with_report(
        &meta,
        options.out_dir.join("det_sample.e8meta.json"),
        report,
    ) {
        eprintln!("sim-cli run: det-sample meta write failed: {message}");
        return 3;
    }
    println!("[timing] stage1 = {stage1_ms} ms");
    println!("[done] det-sample output in {}", options.out_dir.display());
    0
}

#[cfg(test)]
mod tests {
    use super::{slow_debug_smoke, DEFAULT_R_PAR_CUT};

    #[test]
    fn smoke_default_is_canonical_r_par_cut() {
        // 正典 D6 預設；整合測試以 --r-par-cut 5.0 覆寫。
        assert_eq!(DEFAULT_R_PAR_CUT, 7.5);
    }

    #[test]
    fn slow_debug_smoke_warns_only_for_canonical_sized_cavities() {
        // 小腔體 5.0 不提示；正典 7.50 在 debug build 提示改用 release。
        assert!(!slow_debug_smoke(5.0));
        if cfg!(debug_assertions) {
            assert!(slow_debug_smoke(DEFAULT_R_PAR_CUT));
            assert!(slow_debug_smoke(7.5));
        }
    }
}
