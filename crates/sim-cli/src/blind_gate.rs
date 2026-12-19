//! Zone B 盲測金鑰指紋驗校（純 std、FIPS 180-4 SHA-256）。
//!
//! 介面契約：
//! - 只比對 SHA-256 指紋；金鑰原文只存在於環境變數，絕不寫入 stdout/stderr/日誌/測試資料；
//! - 錯誤訊息一律只帶環境變數名稱、檔案路徑與失敗原因，絕不含金鑰；
//! - 只有驗校通過才能取得 BlindUnsealToken；blind-eval 保險箱的唯一呼叫入口
//!   guarded_audit 需要該 token。
//!
//! 測試一律使用 MOCK_SYNTHETIC_ONLY 合成金鑰。

use std::path::Path;

use sim_core::traits::OracleReport;
use sim_oracle::blind::{BlindHoldoutVault, BlindPredictions};

/// 指紋檔中 sha256 行的前綴（比對時大小寫不敏感）。
pub const FINGERPRINT_PREFIX: &str = "sha256:";
/// SHA-256 十六進位字串長度。
pub const FINGERPRINT_HEX_LEN: usize = sim_search::hash::SHA256_HEX_LEN;

pub use sim_search::hash::sha256_hex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlindGateError {
    /// 指紋檔讀取失敗。
    Io {
        /// 檔案路徑（僅路徑，非金鑰）。
        path: String,
        /// 作業系統錯誤訊息。
        message: String,
    },
    /// 指紋檔存在但找不到 sha256 行。
    MissingFingerprint {
        /// 檔案路徑。
        path: String,
    },
    /// 指紋行格式錯誤（非 64 個十六進位字元）。
    MalformedFingerprint {
        /// 檔案路徑。
        path: String,
        /// 失敗原因。
        reason: &'static str,
    },
    /// 環境變數不存在或為空。
    MissingKeyEnv {
        /// 環境變數名稱（非金鑰）。
        env: String,
    },
    /// 指紋與金鑰雜湊不一致。
    FingerprintMismatch,
}

impl std::fmt::Display for BlindGateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { path, message } => {
                write!(formatter, "cannot read fingerprint {path}: {message}")
            }
            Self::MissingFingerprint { path } => {
                write!(formatter, "no sha256 fingerprint line in {path}")
            }
            Self::MalformedFingerprint { path, reason } => {
                write!(formatter, "malformed fingerprint in {path}: {reason}")
            }
            Self::MissingKeyEnv { env } => {
                write!(formatter, "environment variable {env} is missing or empty")
            }
            Self::FingerprintMismatch => {
                write!(formatter, "fingerprint mismatch (key not displayed)")
            }
        }
    }
}

impl std::error::Error for BlindGateError {}

fn is_hex_digit(byte: u8) -> bool {
    byte.is_ascii_hexdigit()
}

/// 從指紋檔內容解析 64-hex digest（忽略空行與 # 註解；prefix 大小寫不敏感）。
pub fn parse_fingerprint(text: &str) -> Result<String, &'static str> {
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let candidate = match lower.strip_prefix(FINGERPRINT_PREFIX) {
            Some(rest) => rest.trim(),
            None => lower.as_str(),
        };
        if candidate.len() == FINGERPRINT_HEX_LEN && candidate.bytes().all(is_hex_digit) {
            return Ok(candidate.to_string());
        }
    }
    Err("no 64-hex sha256 fingerprint line")
}

/// 讀取指紋檔並解析 digest。
pub fn read_fingerprint(path: &Path) -> Result<String, BlindGateError> {
    let path_text = path.display().to_string();
    let text = std::fs::read_to_string(path).map_err(|error| BlindGateError::Io {
        path: path_text.clone(),
        message: error.to_string(),
    })?;
    match parse_fingerprint(&text) {
        Ok(fingerprint) => Ok(fingerprint),
        Err(reason) => {
            if text.to_ascii_lowercase().contains(FINGERPRINT_PREFIX) {
                Err(BlindGateError::MalformedFingerprint {
                    path: path_text,
                    reason,
                })
            } else {
                Err(BlindGateError::MissingFingerprint { path: path_text })
            }
        }
    }
}

/// 定時比較（避免提前返回洩漏前綴比對進度）。
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (first, second) in left.iter().zip(right.iter()) {
        difference |= first ^ second;
    }
    difference == 0
}

/// 比對指紋 digest 與金鑰字串的 SHA-256。
pub fn verify_key(fingerprint_hex: &str, key: &str) -> bool {
    let expected = fingerprint_hex.trim().to_ascii_lowercase();
    let actual = sha256_hex(key.as_bytes());
    constant_time_eq(expected.as_bytes(), actual.as_bytes())
}

/// 從環境變數讀取金鑰（錯誤訊息絕不含金鑰內容）。
pub fn key_from_lookup<F>(env_name: &str, lookup: F) -> Result<String, BlindGateError>
where
    F: FnOnce(&str) -> Option<String>,
{
    match lookup(env_name) {
        Some(value) if !value.is_empty() => Ok(value),
        _ => Err(BlindGateError::MissingKeyEnv {
            env: env_name.to_string(),
        }),
    }
}

/// 以注入式 key lookup 讀指紋並驗校（單元測試免 `std::env::set_var`，避免並行競態）。
pub fn verify_fingerprint_with<F>(
    fingerprint_path: &Path,
    key_env: &str,
    lookup: F,
) -> Result<(), BlindGateError>
where
    F: FnOnce(&str) -> Option<String>,
{
    let fingerprint = read_fingerprint(fingerprint_path)?;
    let key = key_from_lookup(key_env, lookup)?;
    if verify_key(&fingerprint, &key) {
        Ok(())
    } else {
        Err(BlindGateError::FingerprintMismatch)
    }
}

/// 讀指紋檔 + 讀環境變數金鑰 + 驗校（不印出任何金鑰）。
pub fn verify_fingerprint(fingerprint_path: &Path, key_env: &str) -> Result<(), BlindGateError> {
    verify_fingerprint_with(fingerprint_path, key_env, |name| std::env::var(name).ok())
}

/// 盲測解封權杖：只有指紋驗校通過才可取得。
#[derive(Debug)]
pub struct BlindUnsealToken {
    _sealed: (),
}

impl BlindUnsealToken {
    /// 唯一取得入口：先驗校指紋，通過才回傳權杖。
    pub fn acquire(fingerprint_path: &Path, key_env: &str) -> Result<Self, BlindGateError> {
        verify_fingerprint(fingerprint_path, key_env)?;
        Ok(Self { _sealed: () })
    }
}

/// blind-eval 保險箱的唯一呼叫入口：必須持有已驗校的 BlindUnsealToken。
///
/// 真實 BlindHoldoutVault 由 PO 於解封後注入；本票僅提供受控接線，
/// 測試一律使用 MOCK_SYNTHETIC_ONLY 合成保險箱。
#[allow(dead_code)]
pub fn guarded_audit(
    _token: &BlindUnsealToken,
    vault: &dyn BlindHoldoutVault,
    predictions: &BlindPredictions,
) -> OracleReport {
    vault.audit_blind_predictions(predictions)
}

#[cfg(test)]
mod tests {
    //! MOCK_SYNTHETIC_ONLY：本模組測試只使用合成金鑰，絕不含任何真實盲測值。

    use super::{
        parse_fingerprint, read_fingerprint, sha256_hex, verify_fingerprint_with, verify_key,
        BlindGateError, FINGERPRINT_HEX_LEN,
    };
    use std::path::PathBuf;

    const MOCK_SYNTHETIC_ONLY_KEY: &str = "MOCK_SYNTHETIC_ONLY_e8sim6_synthetic_key_v1";
    const MOCK_SYNTHETIC_ONLY_WRONG_KEY: &str = "MOCK_SYNTHETIC_ONLY_e8sim6_wrong_key_v1";

    fn temp_fingerprint_path(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!("e8sim6-blind-{}-{label}.txt", std::process::id()))
    }

    #[test]
    fn sha256_matches_nist_fips_180_4_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(sha256_hex(b"abc").len(), FINGERPRINT_HEX_LEN);
    }

    #[test]
    fn parse_fingerprint_accepts_po_format_and_raw_hex() {
        let hex = sha256_hex(MOCK_SYNTHETIC_ONLY_KEY.as_bytes());
        let text = format!(
            "# MOCK_SYNTHETIC_ONLY synthetic fingerprint\n# Holder: synthetic test\nsha256: {hex}\n"
        );
        assert_eq!(parse_fingerprint(&text).unwrap(), hex);

        let raw = format!("\n\n{hex}\n");
        assert_eq!(parse_fingerprint(&raw).unwrap(), hex);

        assert!(parse_fingerprint("# only comments\n").is_err());
        assert!(parse_fingerprint("sha256: deadbeef\n").is_err());
    }

    #[test]
    fn verify_key_accepts_only_the_matching_synthetic_key() {
        let hex = sha256_hex(MOCK_SYNTHETIC_ONLY_KEY.as_bytes());
        assert!(verify_key(&hex, MOCK_SYNTHETIC_ONLY_KEY));
        assert!(!verify_key(&hex, MOCK_SYNTHETIC_ONLY_WRONG_KEY));
        assert!(!verify_key("not-a-digest", MOCK_SYNTHETIC_ONLY_KEY));
    }

    #[test]
    fn fingerprint_file_gate_returns_specific_errors_without_leaking_key() {
        let path = temp_fingerprint_path("gate");
        let hex = sha256_hex(MOCK_SYNTHETIC_ONLY_KEY.as_bytes());
        std::fs::write(&path, format!("sha256: {hex}\n")).unwrap();
        let env_name = "E8SIM6_MOCK_SYNTHETIC_ONLY_GATE_KEY";

        let with_key = |key: Option<&'static str>| {
            verify_fingerprint_with(&path, env_name, move |name| {
                assert_eq!(name, env_name);
                key.map(str::to_string)
            })
        };

        // 正確合成金鑰 -> Ok。
        assert_eq!(with_key(Some(MOCK_SYNTHETIC_ONLY_KEY)), Ok(()));

        // 錯誤合成金鑰 -> FingerprintMismatch，且訊息不含金鑰。
        let mismatch = with_key(Some(MOCK_SYNTHETIC_ONLY_WRONG_KEY)).unwrap_err();
        assert_eq!(mismatch, BlindGateError::FingerprintMismatch);
        let rendered = format!("{mismatch}");
        assert!(!rendered.contains(MOCK_SYNTHETIC_ONLY_KEY));
        assert!(!rendered.contains(MOCK_SYNTHETIC_ONLY_WRONG_KEY));

        // 缺環境變數 -> MissingKeyEnv（只帶變數名）。
        let missing = with_key(None).unwrap_err();
        match &missing {
            BlindGateError::MissingKeyEnv { env } => assert_eq!(env, env_name),
            other => panic!("unexpected error: {other:?}"),
        }
        assert!(!format!("{missing}").contains(MOCK_SYNTHETIC_ONLY_KEY));

        // 讀檔錯誤不解讀金鑰。
        let absent = temp_fingerprint_path("absent");
        let io_error = read_fingerprint(&absent).unwrap_err();
        assert!(matches!(io_error, BlindGateError::Io { .. }));

        let _ = std::fs::remove_file(path);
    }
}
