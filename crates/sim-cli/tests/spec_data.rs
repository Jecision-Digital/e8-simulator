//! E8SIM-10B：`sim-cli run --spec` 的整合測試（實驗即資料）。
//!
//! - dry_run_plan_responds_to_spec_only：同一支 binary、只改 .toml（w0_steps 101 -> 50），
//!   輸出的候選數與幾何分組數跟著變；證明掃描盒是資料、不是程式碼。
//! - stage1_meta_records_spec_fingerprint：.e8meta.json 必須記 spec_path / spec_sha256 /
//!   pruning_mode / dsi_definition / N_s / M_ph / r_par_cut / HardStep 基準。

use std::path::PathBuf;
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_sim-cli")
}

fn run(args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .output()
        .expect("sim-cli must spawn")
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("e8sim10b-cli-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn parse_count(stdout: &str, key: &str) -> usize {
    let line = stdout
        .lines()
        .find(|line| line.contains(key))
        .unwrap_or_else(|| panic!("missing line '{key}' in:\n{stdout}"));
    line.rsplit('=')
        .next()
        .expect("count")
        .trim()
        .parse::<usize>()
        .expect("numeric count")
}

#[test]
fn dry_run_plan_responds_to_spec_only() {
    let official = repo_root().join("experiments/c1_smooth_window_v1_1.toml");
    let text = std::fs::read_to_string(&official).expect("official spec");
    let dir = temp_dir("dry-run");
    let modified_path = dir.join("c1_w0_steps_50.toml");
    assert!(
        text.contains("w0_steps = 101"),
        "official spec must carry the protocol w0_steps"
    );
    std::fs::write(
        &modified_path,
        text.replace("w0_steps = 101", "w0_steps = 50"),
    )
    .expect("write modified spec");

    let out_dir = dir.join("out");
    let out_a = run(&[
        "run",
        "--spec",
        official.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
        "--dry-run",
    ]);
    assert!(
        out_a.status.success(),
        "official dry run failed: {}",
        String::from_utf8_lossy(&out_a.stderr)
    );
    let stdout_a = String::from_utf8_lossy(&out_a.stdout).to_string();
    let out_b = run(&[
        "run",
        "--spec",
        modified_path.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
        "--dry-run",
    ]);
    assert!(
        out_b.status.success(),
        "modified dry run failed: {}",
        String::from_utf8_lossy(&out_b.stderr)
    );
    let stdout_b = String::from_utf8_lossy(&out_b.stdout).to_string();

    let candidates_a = parse_count(&stdout_a, "stage1_candidates");
    let candidates_b = parse_count(&stdout_b, "stage1_candidates");
    let groups_a = parse_count(&stdout_a, "stage1_geometry_groups");
    let groups_b = parse_count(&stdout_b, "stage1_geometry_groups");
    assert!(
        candidates_a > candidates_b,
        "w0_steps 50 must reduce candidates"
    );
    assert!(
        groups_a > groups_b,
        "w0_steps 50 must reduce geometry groups"
    );
    // 同一支 binary、零重編：兩份 spec 的指紋不同，代表結果由資料驅動。
    let sha_a = stdout_a
        .lines()
        .find(|line| line.contains("spec_sha256"))
        .expect("sha line");
    let sha_b = stdout_b
        .lines()
        .find(|line| line.contains("spec_sha256"))
        .expect("sha line");
    assert_ne!(sha_a, sha_b);
    let _ = std::fs::remove_dir_all(dir);
}

fn stage2_spec() -> String {
    let mut spec = String::new();
    spec.push_str("[experiment]\n");
    spec.push_str("name = \"stage2-cli\"\n");
    spec.push_str("seed = 0\n\n");
    spec.push_str("[geometry]\n");
    spec.push_str("r_par_cut = 5.0\n");
    spec.push_str("a_tau = 1.2591\n");
    spec.push_str("window_kinds = [\"HardStep\"]\n");
    spec.push_str("w0_min = 0.6\n");
    spec.push_str("w0_max = 0.8\n");
    spec.push_str("w0_steps = 3\n");
    spec.push_str("sigma_w_values = []\n\n");
    spec.push_str("[stage1_geom_dsi]\n");
    spec.push_str("enabled = true\n");
    spec.push_str("n_scales = 1\n");
    spec.push_str("m_phason = 1\n");
    spec.push_str("phason_radius = 1.2\n");
    spec.push_str("pruning_mode = \"unpruned_sweep\"\n\n");
    spec.push_str("[stage2_spectrum]\n");
    spec.push_str("enabled = true\n");
    spec.push_str("schemes = [\"SchemeB\", \"SchemeA\"]\n");
    spec.push_str("kappa_perp_values = [0.0, 0.1]\n");
    spec.push_str("lambda = 1.2\n");
    spec.push_str("n_scales_2a = 2\n");
    spec.push_str("m_phason_2a = 2\n");
    spec.push_str("top_k_window_kinds = [\"HardStep\"]\n");
    spec.push_str("top_k_per_window = 1\n");
    spec.push_str("canonical_w0 = 0.8\n");
    spec.push_str("canonical_controls = [\"HardStep\"]\n");
    spec.push_str("stratified_slices = 1\n");
    spec.push_str("stratified_per_slice = 2\n");
    spec.push_str("refined_top_n = 1\n");
    spec.push_str("refined_m_phason = 4\n");
    spec.push_str("refine_a1_over_mean_below = 0.0\n");
    spec.push_str("pruning_mode = \"explicit_bounds\"\n\n");
    spec.push_str("[stage2_photon]\n");
    spec.push_str("enable_g5 = true\n");
    spec.push_str("g5_a1_over_mean_below = 0.0\n");
    spec.push_str("g5_top_n = 1\n");
    spec.push_str("g5_max_candidates = 1\n");
    spec.push_str("g5_seed = 7\n");
    spec.push_str("enable_caliper = true\n");
    spec.push_str("caliper_r_win = 1.5\n");
    spec.push_str("caliper_n_half = 1\n");
    spec.push_str("caliper_max_candidates = 1\n");
    spec.push_str("caliper_m_gamma_below = 1.0\n");
    spec.push_str("caliper_control_kappa = 0.0\n");
    spec
}

#[test]
fn full_run_writes_three_bins_with_matching_spec_fingerprint() {
    use sim_search::io::E8BinReader;

    let dir = temp_dir("full-run");
    let spec_path = dir.join("stage2.toml");
    std::fs::write(&spec_path, stage2_spec()).expect("write stage2 spec");
    let out_dir = dir.join("out");
    let output = run(&[
        "run",
        "--spec",
        spec_path.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
        // debug 測試 binary 未開 accel-accelerate：顯式允許純 Rust 參考核。
        "--allow-slow-reference",
    ]);
    assert!(
        output.status.success(),
        "full run failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let mut shas = Vec::new();
    for (stage, expected_pruning) in [
        ("stage1_geom", "unpruned_sweep"),
        ("stage2_scheme_b", "explicit_bounds"),
        ("stage2_scheme_a", "explicit_bounds"),
    ] {
        let bin_path = out_dir.join(format!("{stage}.e8bin"));
        let meta_path = out_dir.join(format!("{stage}.e8meta.json"));
        let reader = E8BinReader::open(&bin_path).expect("read .e8bin");
        let records = reader.records.clone();
        assert!(!records.is_empty(), "{stage} must contain records");
        assert_eq!(
            std::fs::metadata(&bin_path).unwrap().len() as usize,
            32 + 104 * records.len()
        );
        for (index, record) in records.iter().enumerate() {
            assert_eq!(record.id, index as u64, "{stage} ids must be contiguous");
        }
        let meta = std::fs::read_to_string(&meta_path).expect("meta file");
        assert!(
            meta.contains(&format!("\"pruning_mode\": \"{expected_pruning}\"")),
            "{stage} pruning_mode mismatch: {meta}"
        );
        assert!(meta.contains("\"spec_path\":"));
        // v1.3 meta：精度、取樣版本與取樣參數皆須明載。
        for required in [
            "\"stage2a_precision\": \"fp64_strict\"",
            "\"refined_precision\": \"fp64_strict\"",
            "\"sampling_version\": \"v1.3\"",
            "\"n_s_2a\": 2",
            "\"m_ph_2a\": 2",
            "\"kappa_values\": [0.0, 0.1]",
        ] {
            assert!(
                meta.contains(required),
                "{stage} meta missing {required}: {meta}"
            );
        }
        let sha_line = meta
            .lines()
            .find(|line| line.contains("\"spec_sha256\":"))
            .expect("spec_sha256 line")
            .trim()
            .to_string();
        // sha 必為 64 位小寫十六進位。
        let hex = sha_line
            .split(':')
            .nth(1)
            .unwrap()
            .trim()
            .trim_matches(',')
            .trim_matches('"');
        assert_eq!(hex.len(), 64, "spec_sha256 must be a SHA-256 hex: {hex}");
        assert!(hex
            .chars()
            .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase()));
        shas.push(sha_line);
    }
    assert_eq!(
        shas[0], shas[1],
        "spec_sha256 must match across stage files"
    );
    assert_eq!(
        shas[1], shas[2],
        "spec_sha256 must match across stage files"
    );

    // 決定性抽樣入口：4 個代表點（方案 B 2A / 方案 A 2A / G5 / 卡尺）。
    let sample_dir = dir.join("det");
    let output = run(&[
        "run",
        "--spec",
        spec_path.to_str().unwrap(),
        "--out-dir",
        sample_dir.to_str().unwrap(),
        "--stage",
        "det-sample",
        "--allow-slow-reference",
    ]);
    assert!(
        output.status.success(),
        "det-sample failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let reader = E8BinReader::open(sample_dir.join("det_sample.e8bin")).expect("det sample");
    let records = reader.records.clone();
    assert_eq!(records.len(), 4);
    assert!(records[0].dsi_amp.is_finite(), "scheme-B A1/mean");
    assert!(records[1].dsi_amp.is_finite(), "scheme-A A1/mean");
    assert!(records[2].m_gamma.is_finite(), "G5 m_gamma");
    assert!(records[3].c_em_sq.is_finite(), "caliper c_EM^2");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn stage2a_fp64_flag_selects_strict_fp64_path() {
    let dir = temp_dir("fp64-flag");
    let spec_path = dir.join("stage2.toml");
    std::fs::write(&spec_path, stage2_spec()).expect("write stage2 spec");
    let out_dir = dir.join("out");
    let output = run(&[
        "run",
        "--spec",
        spec_path.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
        "--allow-slow-reference",
        "--stage2a-fp64",
    ]);
    assert!(
        output.status.success(),
        "--stage2a-fp64 run failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("stage2a_precision = fp64_strict"),
        "run must report strict FP64 path: {stdout}"
    );
    let meta =
        std::fs::read_to_string(out_dir.join("stage2_scheme_b.e8meta.json")).expect("stage2 meta");
    assert!(meta.contains("\"stage2a_precision\": \"fp64_strict\""));
    assert!(meta.contains("\"refined_precision\": \"fp64_strict\""));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn stage2_run_requires_accelerate_backend_on_macos() {
    if !cfg!(target_os = "macos") {
        return;
    }
    let dir = temp_dir("backend-guard");
    let spec_path = dir.join("stage2.toml");
    std::fs::write(&spec_path, stage2_spec()).expect("write stage2 spec");
    let out_dir = dir.join("out");
    let output = run(&[
        "run",
        "--spec",
        spec_path.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
    ]);
    assert!(
        !output.status.success(),
        "Stage 2 without accel-accelerate must be refused on macOS"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("accel-accelerate") || stderr.contains("--allow-slow-reference"),
        "guard message must explain the backend requirement: {stderr}"
    );
    let _ = std::fs::remove_dir_all(dir);
}

fn tiny_spec() -> String {
    let mut spec = String::new();
    spec.push_str("[experiment]\n");
    spec.push_str("name = \"tiny\"\n");
    spec.push_str("seed = 0\n\n");
    spec.push_str("[geometry]\n");
    spec.push_str("r_par_cut = 5.0\n");
    spec.push_str("a_tau = 1.2591\n");
    spec.push_str("window_kinds = [\"HardStep\"]\n");
    spec.push_str("w0_min = 0.4\n");
    spec.push_str("w0_max = 0.8\n");
    spec.push_str("w0_steps = 3\n");
    spec.push_str("sigma_w_values = []\n\n");
    spec.push_str("[stage1_geom_dsi]\n");
    spec.push_str("enabled = true\n");
    spec.push_str("n_scales = 1\n");
    spec.push_str("m_phason = 1\n");
    spec.push_str("phason_radius = 1.2\n");
    spec.push_str("pruning_mode = \"unpruned_sweep\"\n\n");
    spec.push_str("[stage2_spectrum]\n");
    spec.push_str("enabled = false\n");
    spec.push_str("schemes = [\"SchemeB\"]\n");
    spec.push_str("kappa_perp_values = [0.0]\n");
    spec.push_str("lambda = 1.2\n");
    spec.push_str("n_scales_2a = 2\n");
    spec.push_str("m_phason_2a = 2\n");
    spec.push_str("top_k_window_kinds = []\n");
    spec.push_str("top_k_per_window = 0\n");
    spec.push_str("canonical_w0 = 0.8\n");
    spec.push_str("canonical_controls = [\"HardStep\"]\n");
    spec.push_str("stratified_slices = 1\n");
    spec.push_str("stratified_per_slice = 1\n");
    spec.push_str("refined_top_n = 0\n");
    spec.push_str("refined_m_phason = 2\n");
    spec.push_str("refine_a1_over_mean_below = 0.005\n");
    spec.push_str("pruning_mode = \"unpruned_sweep\"\n\n");
    spec.push_str("[stage2_photon]\n");
    spec.push_str("enable_g5 = false\n");
    spec.push_str("g5_a1_over_mean_below = 0.005\n");
    spec.push_str("g5_top_n = 0\n");
    spec.push_str("g5_max_candidates = 1\n");
    spec.push_str("g5_seed = 1\n");
    spec.push_str("enable_caliper = false\n");
    spec.push_str("caliper_r_win = 1.5\n");
    spec.push_str("caliper_n_half = 1\n");
    spec.push_str("caliper_max_candidates = 1\n");
    spec.push_str("caliper_m_gamma_below = 1e-12\n");
    spec.push_str("caliper_control_kappa = 0.0\n");
    spec
}

#[test]
fn stage1_meta_records_spec_fingerprint() {
    let dir = temp_dir("meta");
    let spec_path = dir.join("tiny.toml");
    std::fs::write(&spec_path, tiny_spec()).expect("write tiny spec");
    let out_dir = dir.join("out");
    let output = run(&[
        "run",
        "--spec",
        spec_path.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
        "--stage",
        "stage1",
    ]);
    assert!(
        output.status.success(),
        "tiny stage1 run failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let meta_path = out_dir.join("stage1_geom.e8meta.json");
    let meta = std::fs::read_to_string(&meta_path).expect("meta file");
    for required in [
        "\"pruning_mode\": \"unpruned_sweep\"",
        "\"spec_path\":",
        "\"spec_sha256\":",
        "\"definition\":",
        "\"n_s\": 1",
        "\"m_ph\": 1",
        "\"r_par_cut\": 5.0",
        "\"hardstep_baseline_dsi_amp\":",
        "\"campaign\":",
    ] {
        assert!(meta.contains(required), "meta missing {required}:\n{meta}");
    }
    let spec_path_text = spec_path.to_string_lossy();
    assert!(
        meta.contains(spec_path_text.as_ref()),
        "meta must record spec_path"
    );
    // spec_sha256 必須恰為該份 .toml 原文的 SHA-256（此處為固定 tiny spec 的鎖）。
    assert!(
        meta.contains(
            "\"spec_sha256\": \"e320106e89553c32883bd7a820528c242810a6b36ee4abd0c59db219148a8bf7\""
        ),
        "meta spec_sha256 mismatch: {meta}"
    );
    let bin_path = out_dir.join("stage1_geom.e8bin");
    let bytes = std::fs::read(&bin_path).expect("bin");
    assert_eq!(&bytes[..8], b"E8SIM001");
    assert_eq!(bytes.len(), 32 + 3 * 104);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn invalid_spec_reports_line_number() {
    let dir = temp_dir("invalid");
    let spec_path = dir.join("broken.toml");
    std::fs::write(&spec_path, "[experiment]\nname = \"x\"\nnot a toml line\n").expect("write");
    let output = run(&[
        "run",
        "--spec",
        spec_path.to_str().unwrap(),
        "--out-dir",
        dir.join("out").to_str().unwrap(),
        "--dry-run",
    ]);
    assert!(!output.status.success(), "invalid toml must fail");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("line 3"),
        "stderr missing line number: {stderr}"
    );
    let _ = std::fs::remove_dir_all(dir);
}
/// E8SIM-12（D7 裁決 b）：--resume 前比對 out-dir 既有 .e8meta.json 的 backend。
///
/// 1. 既有 meta 記錄不同 backend → 必須 exit 3 並提示換 out-dir／刪 .e8ckpt；
/// 2. 同 backend 的 meta → guard 放行並完成 stage1（同後端 resume 回歸）。
#[test]
fn resume_with_mismatched_backend_is_rejected() {
    use sim_search::pipeline::C1EigenBackend;

    let dir = temp_dir("resume-backend");
    let spec_path = dir.join("stage2.toml");
    std::fs::write(&spec_path, stage2_spec()).expect("write stage2 spec");
    let out_dir = dir.join("out");
    std::fs::create_dir_all(&out_dir).expect("out dir");

    // 偽造既有 meta：backend 記錄 MRRR + Accelerate GEMM（本 binary 預設不是這個組合）。
    let stale_meta = concat!(
        "{\n",
        "  \"schema_version\": \"e8meta/v1\",\n",
        "  \"backend\": {\n",
        "    \"gemm\": \"apple-accelerate-cblas-zgemm-fp64\",\n",
        "    \"solver\": \"apple-accelerate-zheevr-newlapack-fp64\",\n",
        "    \"solver_fallbacks\": 0\n",
        "  }\n",
        "}\n"
    );
    std::fs::write(out_dir.join("stage1_geom.e8meta.json"), stale_meta).expect("stale meta");

    let rejected = run(&[
        "run",
        "--spec",
        spec_path.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
        "--stage",
        "stage1",
        "--resume",
        "--allow-slow-reference",
    ]);
    let stderr = String::from_utf8_lossy(&rejected.stderr).to_string();
    assert_eq!(
        rejected.status.code(),
        Some(3),
        "mismatched backend must exit 3; stderr: {stderr}"
    );
    assert!(stderr.contains("backend 不一致"), "stderr: {stderr}");
    assert!(
        stderr.contains("請換 out-dir 或刪 .e8ckpt"),
        "stderr: {stderr}"
    );

    // 同 backend 的 meta：guard 放行，stage1 正常完成。
    let backend = C1EigenBackend::select();
    let matching_meta = format!(
        concat!(
            "{{\n",
            "  \"schema_version\": \"e8meta/v1\",\n",
            "  \"backend\": {{\n",
            "    \"gemm\": \"{}\",\n",
            "    \"solver\": \"{}\",\n",
            "    \"solver_fallbacks\": 0\n",
            "  }}\n",
            "}}\n"
        ),
        backend.gemm_descriptor().name,
        backend.descriptor().name
    );
    std::fs::write(out_dir.join("stage1_geom.e8meta.json"), matching_meta).expect("matching meta");
    let accepted = run(&[
        "run",
        "--spec",
        spec_path.to_str().unwrap(),
        "--out-dir",
        out_dir.to_str().unwrap(),
        "--stage",
        "stage1",
        "--resume",
        "--allow-slow-reference",
    ]);
    assert!(
        accepted.status.success(),
        "same-backend resume must proceed; stderr: {}",
        String::from_utf8_lossy(&accepted.stderr)
    );
    let _ = std::fs::remove_dir_all(dir);
}
