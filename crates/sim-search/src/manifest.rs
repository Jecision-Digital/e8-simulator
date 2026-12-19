//! `run_manifest.json`：每次 run 的完整產物清單與後端指紋（純 std、原子落盤）。

use std::fs;
use std::path::{Path, PathBuf};

use sim_core::io::IoError;

use crate::hash::sha256_hex;
use crate::io::{json_string, BackendMeta};

/// 單一輸出檔的雜湊與大小。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    /// 相對／絕對路徑字串。
    pub path: String,
    /// 檔案位元組數。
    pub bytes: u64,
    /// SHA-256 十六進位。
    pub sha256: String,
}

/// `e8manifest/v1` 執行清單。
#[derive(Debug, Clone, PartialEq)]
pub struct RunManifest {
    /// 清單 schema。
    pub schema_version: String,
    /// 實驗名稱。
    pub experiment_name: String,
    /// 套件種類（`c1` / `c2` / ...）。
    pub kind: String,
    /// spec 路徑。
    pub spec_path: String,
    /// spec SHA-256。
    pub spec_sha256: String,
    /// git commit（未知時 `unknown`）。
    pub git_commit: String,
    /// OS。
    pub os: String,
    /// 架構。
    pub arch: String,
    /// 後端揭露（gemm / solver / solver_mode）。
    pub backend: BackendMeta,
    /// 執行緒數。
    pub threads: usize,
    /// wall clock 秒數。
    pub wall_seconds: f64,
    /// run 狀態。
    pub run_status: String,
    /// 輸出檔清單。
    pub artifacts: Vec<Artifact>,
}

impl RunManifest {
    /// 建立空清單（`e8manifest/v1`）。
    pub fn new(
        experiment_name: impl Into<String>,
        kind: impl Into<String>,
        spec_path: impl Into<String>,
        spec_sha256: impl Into<String>,
        backend: BackendMeta,
    ) -> Self {
        Self {
            schema_version: "e8manifest/v1".to_string(),
            experiment_name: experiment_name.into(),
            kind: kind.into(),
            spec_path: spec_path.into(),
            spec_sha256: spec_sha256.into(),
            git_commit: "unknown".to_string(),
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            backend,
            threads: std::thread::available_parallelism()
                .map(|value| value.get())
                .unwrap_or(1),
            wall_seconds: 0.0,
            run_status: "complete".to_string(),
            artifacts: Vec::new(),
        }
    }

    /// 加入一個實際存在的輸出檔（自動算 bytes／SHA-256）。
    pub fn push_artifact(&mut self, path: &Path) -> Result<(), IoError> {
        let bytes = fs::read(path)?;
        self.artifacts.push(Artifact {
            path: path.display().to_string(),
            bytes: bytes.len() as u64,
            sha256: sha256_hex(&bytes),
        });
        Ok(())
    }

    /// 確定性 JSON。
    pub fn to_json(&self) -> String {
        let mut artifacts = Vec::with_capacity(self.artifacts.len());
        for artifact in &self.artifacts {
            artifacts.push(format!(
                "    {{\"path\": {}, \"bytes\": {}, \"sha256\": {}}}",
                json_string(&artifact.path),
                artifact.bytes,
                json_string(&artifact.sha256)
            ));
        }
        format!(
            concat!(
                "{{\n",
                "  \"schema_version\": {},\n",
                "  \"experiment_name\": {},\n",
                "  \"kind\": {},\n",
                "  \"spec_path\": {},\n",
                "  \"spec_sha256\": {},\n",
                "  \"git_commit\": {},\n",
                "  \"os\": {},\n",
                "  \"arch\": {},\n",
                "  \"backend\": {{\"gemm\": {}, \"solver\": {}, \"solver_mode\": {}}},\n",
                "  \"threads\": {},\n",
                "  \"wall_seconds\": {},\n",
                "  \"run_status\": {},\n",
                "  \"artifacts\": [\n{}\n  ]\n",
                "}}\n"
            ),
            json_string(&self.schema_version),
            json_string(&self.experiment_name),
            json_string(&self.kind),
            json_string(&self.spec_path),
            json_string(&self.spec_sha256),
            json_string(&self.git_commit),
            json_string(&self.os),
            json_string(&self.arch),
            json_string(&self.backend.gemm),
            json_string(&self.backend.solver),
            json_string(&self.backend.solver_mode),
            self.threads,
            self.wall_seconds,
            json_string(&self.run_status),
            artifacts.join(",\n")
        )
    }

    /// 原子寫入 `run_manifest.json`。
    pub fn write_to(&self, path: impl AsRef<Path>) -> Result<(), IoError> {
        let path = path.as_ref();
        let tmp = temp_sibling(path);
        fs::write(&tmp, self.to_json())?;
        fs::rename(&tmp, path)?;
        Ok(())
    }
}

fn temp_sibling(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("manifest");
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_serializes_and_escapes() {
        let backend = BackendMeta {
            gemm: "g\"emm".to_string(),
            solver: "solver".to_string(),
            solver_mode: "chiral_2v".to_string(),
            ..BackendMeta::default()
        };
        let mut manifest = RunManifest::new("name\"x", "c1", "spec.toml", "abc", backend);
        let path = std::env::temp_dir().join(format!("e8sim-manifest-{}.json", std::process::id()));
        std::fs::write(&path, b"artifact").unwrap();
        manifest.push_artifact(&path).unwrap();
        let json = manifest.to_json();
        assert!(json.contains("e8manifest/v1"));
        assert!(json.contains("\\\"x"));
        assert!(json.contains("chiral_2v"));
        assert!(json.contains("sha256"));
        manifest
            .write_to(std::env::temp_dir().join("e8sim-manifest-test.json"))
            .unwrap();
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(std::env::temp_dir().join("e8sim-manifest-test.json"));
    }
}
