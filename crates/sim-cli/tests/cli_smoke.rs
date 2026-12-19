//! E8SIM-6 sim-cli 端對端煙霧與 Zone B 盲測指紋 gate 整合測試。
//!
//! 盲測測試一律使用 MOCK_SYNTHETIC_ONLY 合成金鑰與臨時指紋檔；
//! 任何 stdout/stderr 都不得出現金鑰字串。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

// 直接使用 sim-search 共用的 SHA-256 實作（不跨目錄硬引入原始碼）。
use sim_search::hash::sha256_hex;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// MOCK_SYNTHETIC_ONLY：合成假金鑰（與任何真實 PO 金鑰無關）。
const MOCK_SYNTHETIC_ONLY_KEY: &str = "MOCK_SYNTHETIC_ONLY_e8sim6_cli_key_v1";
/// MOCK_SYNTHETIC_ONLY：刻意錯誤的合成假金鑰。
const MOCK_SYNTHETIC_ONLY_WRONG_KEY: &str = "MOCK_SYNTHETIC_ONLY_e8sim6_cli_wrong_key_v1";
/// 測試用環境變數名稱（不是金鑰）。
const MOCK_SYNTHETIC_ONLY_KEY_ENV: &str = "E8SIM6_MOCK_SYNTHETIC_ONLY_CLI_KEY";

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let unique = TEMP_COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "e8sim6-cli-{}-{unique}-{label}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn cli_command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sim-cli"))
}

fn assert_header_and_lengths(bin_path: &Path) {
    let raw = fs::read(bin_path).expect("read smoke.e8bin");
    assert_eq!(&raw[0..8], b"E8SIM001", "e8bin magic");
    assert_eq!(
        u32::from_le_bytes(raw[8..12].try_into().unwrap()),
        104,
        "record_size must be 104 LE"
    );
    assert_eq!(
        u32::from_le_bytes(raw[12..16].try_into().unwrap()),
        0,
        "flags must be 0"
    );
    assert_eq!(
        u64::from_le_bytes(raw[16..24].try_into().unwrap()),
        1,
        "record_count must be 1"
    );
    assert_eq!(&raw[24..32], &[0u8; 8], "reserved must be zero");
    assert_eq!(raw.len(), 32 + 104, "smoke.e8bin total size");
}

#[test]
fn test_cli_smoke_end_to_end() {
    let dir = TempDir::new("smoke");
    let output = cli_command()
        .arg("smoke")
        .arg("--out-dir")
        .arg(dir.path())
        .arg("--r-par-cut")
        .arg("5.0")
        .output()
        .expect("run sim-cli smoke");
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(
        output.status.success(),
        "sim-cli smoke failed (status {:?})\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status.code()
    );
    assert!(stdout.contains("verdict"), "summary must print verdict");
    assert!(
        stdout.contains("voronoi_div_err"),
        "summary must print voronoi_div_err"
    );
    assert!(
        stdout.contains("hermiticity_err"),
        "summary must print hermiticity_err"
    );
    assert!(
        stdout.contains("gauge_cov_err"),
        "summary must print gauge_cov_err"
    );
    assert!(stdout.contains("m_gamma"), "summary must print m_gamma");
    assert!(
        stdout.contains("pruning_mode"),
        "summary must print pruning_mode"
    );

    let bin_path = dir.path().join("smoke.e8bin");
    let meta_path = dir.path().join("smoke.e8meta.json");
    let mesh_path = dir.path().join("smoke.e8mesh");
    assert!(bin_path.is_file(), "smoke.e8bin must exist");
    assert!(meta_path.is_file(), "smoke.e8meta.json must exist");
    assert!(mesh_path.is_file(), "smoke.e8mesh must exist");

    assert_header_and_lengths(&bin_path);

    let meta = fs::read_to_string(&meta_path).expect("read smoke.e8meta.json");
    assert!(
        meta.contains("\"pruning_mode\""),
        "meta must declare pruning_mode"
    );
    assert!(
        meta.contains("\"unpruned_sweep\"") || meta.contains("\"explicit_bounds\""),
        "meta pruning_mode must be one of the two declared values; got:\n{meta}"
    );
    assert!(meta.contains("\"schema_version\": \"e8meta/v1\""));
    assert!(meta.contains("\"record_size\": 104"));
    assert!(meta.contains("\"record_count\": 1"));

    let mesh = fs::read(&mesh_path).expect("read smoke.e8mesh");
    assert_eq!(&mesh[0..8], b"E8MESH01", "e8mesh magic");
    let num_verts = u64::from_le_bytes(mesh[16..24].try_into().unwrap());
    let num_edges = u64::from_le_bytes(mesh[24..32].try_into().unwrap());
    assert!(num_verts > 0, "e8mesh must contain vertices");
    assert!(num_edges > 0, "e8mesh must contain edges");
    assert_eq!(
        mesh.len() as u64,
        32 + num_verts * 64 + num_edges * 16,
        "e8mesh SoA length must match header"
    );

    // 正向煙霧必須真的印出 Pass（5.0 小腔體 G1–G5 全過）。
    assert!(
        stdout.contains("verdict          = Pass"),
        "small-cavity smoke should pass the numerical gates; stdout:\n{stdout}"
    );
}

#[test]
fn test_blind_fingerprint_gate_synthetic_only() {
    let dir = TempDir::new("blind");
    let fingerprint_path = dir.path().join("synthetic_fingerprint.txt");
    let fingerprint_hex = sha256_hex(MOCK_SYNTHETIC_ONLY_KEY.as_bytes());
    fs::write(
        &fingerprint_path,
        format!(
            "# MOCK_SYNTHETIC_ONLY synthetic fingerprint (not a real PO key)\nsha256: {fingerprint_hex}\n"
        ),
    )
    .expect("write synthetic fingerprint file");

    let run = |key: Option<&str>| {
        let mut command = cli_command();
        command
            .arg("verify-blind-fingerprint")
            .arg("--fingerprint")
            .arg(&fingerprint_path)
            .arg("--key-env")
            .arg(MOCK_SYNTHETIC_ONLY_KEY_ENV);
        match key {
            Some(value) => {
                command.env(MOCK_SYNTHETIC_ONLY_KEY_ENV, value);
            }
            None => {
                command.env_remove(MOCK_SYNTHETIC_ONLY_KEY_ENV);
            }
        }
        command.output().expect("run verify-blind-fingerprint")
    };

    // 正確合成金鑰 -> exit 0，輸出含 PASS，且不含任何金鑰。
    let good = run(Some(MOCK_SYNTHETIC_ONLY_KEY));
    let good_stdout = String::from_utf8_lossy(&good.stdout).to_string();
    let good_stderr = String::from_utf8_lossy(&good.stderr).to_string();
    assert!(
        good.status.success(),
        "correct synthetic key must pass (stderr: {good_stderr})"
    );
    assert!(good_stdout.contains("PASS"));
    for stream in [&good_stdout, &good_stderr] {
        assert!(
            !stream.contains(MOCK_SYNTHETIC_ONLY_KEY),
            "stdout/stderr leaked key"
        );
        assert!(!stream.contains(MOCK_SYNTHETIC_ONLY_WRONG_KEY));
    }

    // 錯誤合成金鑰 -> 非 0，輸出含 FAIL，且不含任何金鑰。
    let bad = run(Some(MOCK_SYNTHETIC_ONLY_WRONG_KEY));
    let bad_stdout = String::from_utf8_lossy(&bad.stdout).to_string();
    let bad_stderr = String::from_utf8_lossy(&bad.stderr).to_string();
    assert!(
        !bad.status.success(),
        "wrong synthetic key must fail (stdout: {bad_stdout})"
    );
    assert!(bad_stderr.contains("FAIL"));
    for stream in [&bad_stdout, &bad_stderr] {
        assert!(
            !stream.contains(MOCK_SYNTHETIC_ONLY_KEY),
            "wrong-key output leaked the correct key"
        );
        assert!(
            !stream.contains(MOCK_SYNTHETIC_ONLY_WRONG_KEY),
            "wrong-key output leaked the supplied key"
        );
    }

    // 缺環境變數 -> 非 0，且不洩漏任何金鑰。
    let missing = run(None);
    let missing_stdout = String::from_utf8_lossy(&missing.stdout).to_string();
    let missing_stderr = String::from_utf8_lossy(&missing.stderr).to_string();
    assert!(!missing.status.success(), "missing key env must fail");
    assert!(missing_stderr.contains("FAIL"));
    assert!(!missing_stdout.contains(MOCK_SYNTHETIC_ONLY_KEY));
    assert!(!missing_stderr.contains(MOCK_SYNTHETIC_ONLY_KEY));
}
