//! E8SIM-6：Zone B 高吞吐二進位 I/O 層（.e8bin / .e8meta.json / .e8mesh）。
//!
//! 本模組嚴格對齊 ARCHITECTURE v1.2.1 4.8 與 E8SIM-6 開工膠囊：
//! - .e8bin：32-byte 定長 header + 連續 N x 104 bytes CandidateRecord；
//! - 寫入前強制把 _pad 正規化為 [0u8; 5]（跨機位元雜湊一致）；
//! - CandidateSink 以 Mutex+BufWriter 整塊批次寫入，flush 回寫 record_count；
//! - .e8mesh：確定性 Little-Endian header + SoA 區塊；
//! - .e8meta.json：純 std 確定性 JSON（零 serde），必含 pruning_mode。
//!
//! 零外部依賴、零 unsafe。

use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use sim_core::io::{CandidateSink, IoError, MeshFrameSink, MeshView};
use sim_core::records::CandidateRecord;

/// .e8bin magic（8 bytes）。
pub const E8BIN_MAGIC: [u8; 8] = *b"E8SIM001";
/// .e8bin 固定 header 長度（bytes）。
pub const E8BIN_HEADER_SIZE: usize = 32;
/// .e8bin 單筆紀錄長度（bytes）；CandidateRecord::BYTE_SIZE = 104。
pub const E8BIN_RECORD_SIZE: u32 = CandidateRecord::BYTE_SIZE as u32;
/// .e8bin 唯一合法 flags（保留給未來版本）。
pub const E8BIN_FLAGS: u32 = 0;
/// .e8bin header 內 record_count 的位移。
const E8BIN_RECORD_COUNT_OFFSET: u64 = 16;

/// .e8meta.json schema 版本。
pub const E8META_SCHEMA_VERSION: &str = "e8meta/v1";
/// Super-K 單邊下界政策鎖定字串（E8SIM-5 G4 拍板；嚴禁 Hyper-K 進訓練剪枝）。
pub const SUPER_K_LOWER_BOUND_POLICY: &str = "one_sided_hard_fail_below_2.4e34";
/// 未評欄位的 Sentinel 規則字串。
pub const NAN_SENTINEL_RULE: &str = "unevaluated_fields_are_ieee754_nan";
/// 固定 Little-Endian。
pub const ENDIANNESS: &str = "little";

/// .e8mesh magic（8 bytes）。
pub const E8MESH_MAGIC: [u8; 8] = *b"E8MESH01";
/// .e8mesh 固定 header 長度（bytes）。
pub const E8MESH_HEADER_SIZE: usize = 32;

fn poisoned(what: &'static str) -> IoError {
    IoError::Os(std::io::Error::other(what))
}

/// .e8bin 32-byte header。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct E8BinHeader {
    /// 保留旗標（本版固定 0）。
    pub flags: u32,
    /// 已寫入紀錄筆數（flush 時回寫）。
    pub record_count: u64,
    /// 保留 8 bytes（本版固定 0）。
    pub reserved: [u8; 8],
}

impl E8BinHeader {
    /// 建立全零保留區的 header。
    pub const fn new(record_count: u64) -> Self {
        Self {
            flags: E8BIN_FLAGS,
            record_count,
            reserved: [0u8; 8],
        }
    }

    /// Deterministic Little-Endian 編碼。
    pub fn to_bytes(&self) -> [u8; E8BIN_HEADER_SIZE] {
        let mut buf = [0u8; E8BIN_HEADER_SIZE];
        buf[0..8].copy_from_slice(&E8BIN_MAGIC);
        buf[8..12].copy_from_slice(&E8BIN_RECORD_SIZE.to_le_bytes());
        buf[12..16].copy_from_slice(&self.flags.to_le_bytes());
        buf[16..24].copy_from_slice(&self.record_count.to_le_bytes());
        buf[24..32].copy_from_slice(&self.reserved);
        buf
    }

    /// 解析並驗證 header（magic / record_size / flags）。
    pub fn parse(bytes: &[u8; E8BIN_HEADER_SIZE]) -> Result<Self, IoError> {
        if bytes[0..8] != E8BIN_MAGIC {
            return Err(IoError::InvalidHeader(
                "bad .e8bin magic (expected E8SIM001)",
            ));
        }
        let record_size = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
        if record_size != E8BIN_RECORD_SIZE {
            return Err(IoError::InvalidHeader(
                ".e8bin record_size must be 104 bytes",
            ));
        }
        let flags = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
        if flags != E8BIN_FLAGS {
            return Err(IoError::InvalidHeader(".e8bin flags must be 0"));
        }
        let record_count = u64::from_le_bytes([
            bytes[16], bytes[17], bytes[18], bytes[19], bytes[20], bytes[21], bytes[22], bytes[23],
        ]);
        let mut reserved = [0u8; 8];
        reserved.copy_from_slice(&bytes[24..32]);
        Ok(Self {
            flags,
            record_count,
            reserved,
        })
    }
}

/// 以 CandidateRecord::to_le_bytes() 編碼，並把 _pad 強制歸零。
///
/// 這是 .e8bin 落盤的唯一正規化入口（E8SIM-2 G4 承接規定）。
pub fn normalized_le_bytes(record: &CandidateRecord) -> [u8; CandidateRecord::BYTE_SIZE] {
    let mut buf = record.to_le_bytes();
    buf[11..16].fill(0);
    buf
}

/// 以 Mutex<BufWriter\<File>> 批次寫入的 .e8bin 接收器。
#[derive(Debug)]
pub struct E8BinWriter {
    path: PathBuf,
    inner: Mutex<BufWriter<File>>,
    records_written: AtomicU64,
}

impl E8BinWriter {
    /// 建立檔案並先寫入 record_count = 0 的 header。
    pub fn create(path: impl AsRef<Path>) -> Result<Self, IoError> {
        let path = path.as_ref().to_path_buf();
        let file = File::create(&path)?;
        let mut writer = BufWriter::new(file);
        writer.write_all(&E8BinHeader::new(0).to_bytes())?;
        Ok(Self {
            path,
            inner: Mutex::new(writer),
            records_written: AtomicU64::new(0),
        })
    }

    /// 檔案路徑。
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 目前累計寫入筆數。
    pub fn record_count(&self) -> u64 {
        self.records_written.load(Ordering::SeqCst)
    }
}

impl CandidateSink for E8BinWriter {
    fn write_batch(&self, batch: &[CandidateRecord]) -> Result<(), IoError> {
        if batch.is_empty() {
            return Ok(());
        }
        let mut bytes = Vec::with_capacity(batch.len() * CandidateRecord::BYTE_SIZE);
        for record in batch {
            bytes.extend_from_slice(&normalized_le_bytes(record));
        }
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| poisoned("e8bin writer mutex poisoned"))?;
        guard.write_all(&bytes)?;
        self.records_written
            .fetch_add(batch.len() as u64, Ordering::SeqCst);
        Ok(())
    }

    fn flush(&self) -> Result<(), IoError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| poisoned("e8bin writer mutex poisoned"))?;
        guard.flush()?;
        let count = self.records_written.load(Ordering::SeqCst);
        let file = guard.get_mut();
        file.seek(SeekFrom::Start(E8BIN_RECORD_COUNT_OFFSET))?;
        file.write_all(&count.to_le_bytes())?;
        file.seek(SeekFrom::End(0))?;
        file.flush()?;
        Ok(())
    }
}

/// .e8bin 讀回結果（含已驗證 header）。
#[derive(Debug, Clone)]
pub struct E8BinReader {
    /// 已驗證之 header。
    pub header: E8BinHeader,
    /// 逐筆還原的紀錄（順序與檔內一致）。
    pub records: Vec<CandidateRecord>,
}

impl E8BinReader {
    /// 開啟 .e8bin，驗證 magic / record_size / flags / 檔案長度後逐筆還原。
    pub fn open(path: impl AsRef<Path>) -> Result<Self, IoError> {
        let mut file = File::open(path)?;
        let mut header_bytes = [0u8; E8BIN_HEADER_SIZE];
        let mut filled = 0usize;
        while filled < E8BIN_HEADER_SIZE {
            let read = file.read(&mut header_bytes[filled..])?;
            if read == 0 {
                return Err(IoError::InvalidHeader("truncated .e8bin header"));
            }
            filled += read;
        }
        let header = E8BinHeader::parse(&header_bytes)?;

        let actual_len = file.metadata()?.len();
        let expected_len = header
            .record_count
            .checked_mul(u64::from(E8BIN_RECORD_SIZE))
            .and_then(|body| body.checked_add(E8BIN_HEADER_SIZE as u64))
            .ok_or(IoError::InvalidHeader(".e8bin record_count overflows u64"))?;
        if actual_len != expected_len {
            return Err(IoError::LengthMismatch {
                expected: expected_len as usize,
                actual: actual_len as usize,
            });
        }

        let mut records = Vec::with_capacity(header.record_count as usize);
        let mut buf = [0u8; CandidateRecord::BYTE_SIZE];
        for index in 0..header.record_count {
            if let Err(err) = file.read_exact(&mut buf) {
                return Err(match err.kind() {
                    std::io::ErrorKind::UnexpectedEof => IoError::LengthMismatch {
                        expected: expected_len as usize,
                        actual: (E8BIN_HEADER_SIZE as u64 + index * u64::from(E8BIN_RECORD_SIZE))
                            as usize,
                    },
                    _ => IoError::Os(err),
                });
            }
            records.push(CandidateRecord::from_le_bytes(&buf));
        }
        Ok(Self { header, records })
    }
}

/// .e8meta.json 的剪枝模式宣告（E8SIM-5 G4 強制要求）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PruningMode {
    /// 呼叫端已顯式注入 DSI 接受帶或 chi^2 門檻。
    ExplicitBounds,
    /// 中性預設（None / INFINITY）：未經任何剪枝篩選，絕不可宣稱通過。
    UnprunedSweep,
}

impl PruningMode {
    /// 穩定字串（JSON 值）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ExplicitBounds => "explicit_bounds",
            Self::UnprunedSweep => "unpruned_sweep",
        }
    }
}

/// E8SIM-10A：Stage 1 幾何 DSI 掃描的強制揭露區塊。
///
/// 以下欄位 **不得省略**（無論跑 `unpruned_sweep` 或 `explicit_bounds`）：
/// - 剪枝模式（上層 `E8Meta::pruning_mode`）；
/// - DSI 定義式全文（本結構 `definition`）；
/// - 縮放取樣數 `N_s`；
/// - 相子取樣數 `M_ph`；
/// - `w0` 與 `window_kind` 掃描範圍（本結構 `w0_range` / `window_kind_range`）。
///
/// 其餘參數（sigma_w / kappa_perp / 相子球半徑 / 腔體半徑 / window_kind 指派規則）
/// 一併寫入以保證產物可重建。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DsiMeta {
    /// Q_geom 與 dsi_amp 的完整定義式（文字，必填）。
    pub definition: &'static str,
    /// 一個 Pisot 週期內的縮放取樣數 N_s（必填）。
    pub n_s: usize,
    /// 每個縮放點的相子取樣數 M_ph（必填）。
    pub m_ph: usize,
    /// 相子球半徑（proper 內空間單位）。
    pub phason_radius: f64,
    /// 平行空間截斷半徑（腔體大小）。
    pub r_par_cut: f64,
    /// w0 掃描範圍 [min, max]（必填）。
    pub w0_range: (f64, f64),
    /// sigma_w 掃描範圍 [min, max]。
    pub sigma_w_range: (f64, f64),
    /// kappa_perp 掃描範圍 [min, max]。
    pub kappa_perp_range: (f64, f64),
    /// window_kind 掃描範圍 [min, max]（discriminant，必填）。
    pub window_kind_range: (u8, u8),
    /// window_kind 指派規則（文字）。
    pub window_kind_rule: &'static str,
}

impl DsiMeta {
    /// w0 與 window_kind 掃描範圍均為單一值時（黃金校準等固定旋鈕掃描）。
    #[allow(clippy::too_many_arguments)]
    pub const fn fixed(
        definition: &'static str,
        n_s: usize,
        m_ph: usize,
        phason_radius: f64,
        r_par_cut: f64,
        w0: f64,
        sigma_w: f64,
        kappa_perp: f64,
        window_kind: u8,
    ) -> Self {
        Self {
            definition,
            n_s,
            m_ph,
            phason_radius,
            r_par_cut,
            w0_range: (w0, w0),
            sigma_w_range: (sigma_w, sigma_w),
            kappa_perp_range: (kappa_perp, kappa_perp),
            window_kind_range: (window_kind, window_kind),
            window_kind_rule: "fixed",
        }
    }
}

/// .e8meta.json 的實驗規格指紋（E8SIM-10B「實驗即資料」）。
///
/// 任何由 `.toml` 實驗設定檔驅動的產物都必須記錄這兩欄，確保論文級重現
/// （任何人拿同一份 spec 檔即可逐位元重跑）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecMeta {
    /// 實驗設定檔路徑（原樣記錄，不做絕對路徑正規化）。
    pub path: String,
    /// 實驗設定檔內容的 SHA-256（小寫十六進位）。
    pub sha256: String,
}

/// 通用掃描實驗的物理揭露區塊（由實驗 spec 驅動，不含任何單一實驗魔數）。
#[derive(Debug, Clone, PartialEq)]
pub struct CampaignMeta {
    /// 產物階段名稱（stage1_geom / stage2_scheme_b / stage2_scheme_a / det_sample）。
    pub stage: String,
    /// DSI 定義式全文。
    pub dsi_definition: String,
    /// 選點規則（分窗配額、canonical 對照、分層方向等）。
    pub selection_rule: String,
    /// 同 spec 的 HardStep canonical 基準 dsi_amp（僅 stage1 有值，其餘沿用 stage1 量測）。
    pub hardstep_baseline_dsi_amp: f64,
    /// Stage 1 縮放取樣數 N_s。
    pub stage1_n_s: usize,
    /// Stage 1 相子取樣數 M_ph。
    pub stage1_m_ph: usize,
    /// Stage 1 腔體半徑 r_par_cut。
    pub stage1_r_par_cut: f64,
    /// Stage 2A 縮放取樣數 N_s_2a。
    pub stage2_n_s: usize,
    /// Stage 2A 相子取樣數 M_ph_2a。
    pub stage2_m_ph: usize,
    /// Stage 2A 譜尺度 Λ。
    pub stage2_lambda: f64,
    /// Stage 2A 逐點 κ_perp 清單（方案 B；方案 A 為對照）。
    pub kappa_perp_values: Vec<f64>,
    /// Top-N 高解析複核數。
    pub refined_top_n: usize,
    /// 高解析複核的相子取樣數。
    pub refined_m_phason: usize,
    /// G5 純規範二階變分固定種子。
    pub g5_seed: u64,
    /// Stage 2C 場窗半徑 r_win（active_rows 嚴格跟隨）。
    pub caliper_r_win: f64,
    /// Stage 2C Matsubara 半頻數 n_half。
    pub caliper_n_half: usize,
    /// 特徵值求解器描述子名稱。
    pub solver: String,
    /// 執行環境指紋（平台／執行緒紀律）。
    pub environment: String,
    /// Stage 2A 粗篩精度（fp32_coarse 或 fp64_strict）。
    pub stage2a_precision: String,
    /// Top-N 複核精度（一律 fp64_strict）。
    pub refined_precision: String,
    /// Stage 2A 取樣版本（協議 sampling revision，v1.3）。
    pub sampling_version: String,
}
/// `.e8meta.json` 的去重揭露區塊（E8SIM-11）。
///
/// 以結構化欄位寫入（`meta_json_with_run_report`）；只描述「本階段有多少
/// 唯一算子／命中」，不是逐次計算的 profiler。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DedupMeta {
    /// 唯一鍵數。
    pub unique: u64,
    /// 被視為完成的唯一算子數（含由 `.e8ckpt` 重放者）。
    pub executed: u64,
    /// 快取命中次數。
    pub hits: u64,
}

/// `.e8meta.json` 的加速後端揭露區塊（E8SIM-12）。
///
/// 只記錄「這次跑用的是哪個 GEMM 引擎與全譜求解器」；求解器回退次數供
/// MRRR（`zheevr$NEWLAPACK`）的 D6 記錄使用，非 MRRR 路徑恆為 0。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BackendMeta {
    /// GEMM 引擎名稱（`GemmDescriptor.name`）。
    pub gemm: String,
    /// 全譜求解器名稱（`SolverDescriptor.name`）。
    pub solver: String,
    /// 求解器回退次數（`zheevr` → `zheevd_`；其他路徑為 0）。
    pub solver_fallbacks: u64,
    /// 顯式求解模式（`chiral_2v` / `legacy_4v`；納入 `.e8ckpt` 指紋）。
    pub solver_mode: String,
}

/// .e8meta.json 的確定性內容（零 serde）。
#[derive(Debug, Clone, PartialEq)]
pub struct E8Meta {
    /// 實際寫入之紀錄筆數。
    pub record_count: u64,
    /// 剪枝模式宣告。
    pub pruning_mode: PruningMode,
    /// ln(phi)-DSI 接受帶 (centre, half_width)；未配置為 None。
    pub dsi_band: Option<(f64, f64)>,
    /// 物理 chi^2 剪枝門檻；未配置（中性 INFINITY）為 None。
    pub chi2_threshold: Option<f64>,
    /// E8SIM-10A Stage 1 幾何 DSI 掃描揭露區塊；非 DSI 掃描產物為 None。
    pub dsi_scan: Option<DsiMeta>,
    /// 實驗設定檔指紋（路徑＋SHA-256）；非 spec 驅動產物為 None。
    pub spec: Option<SpecMeta>,
    /// 通用掃描物理揭露區塊；非掃描產物為 None。
    pub campaign: Option<CampaignMeta>,
    /// E8SIM-11 執行狀態（`complete`／`timed_out_partial`）；非 runtime 產物為 None。
    pub run_status: Option<String>,
    /// E8SIM-11 已完成任務數（runtime 進度契約）。
    pub completed_tasks: Option<u64>,
    /// E8SIM-11 已執行階段宣告的任務總數。
    pub total_tasks: Option<u64>,
    /// E8SIM-11 去重總帳。
    pub dedup: Option<DedupMeta>,
    /// E8SIM-12 加速後端（GEMM 引擎／全譜求解器）；非 run/campaign 產物為 None。
    pub backend: Option<BackendMeta>,
}

impl E8Meta {
    /// 建立 meta 內容（不含 Stage 1 幾何 DSI 揭露區塊與 spec 指紋）。
    pub const fn new(
        record_count: u64,
        pruning_mode: PruningMode,
        dsi_band: Option<(f64, f64)>,
        chi2_threshold: Option<f64>,
    ) -> Self {
        Self {
            record_count,
            pruning_mode,
            dsi_band,
            chi2_threshold,
            dsi_scan: None,
            spec: None,
            campaign: None,
            run_status: None,
            completed_tasks: None,
            total_tasks: None,
            dedup: None,
            backend: None,
        }
    }

    /// 掛上 E8SIM-10A Stage 1 幾何 DSI 的強制揭露區塊。
    pub const fn with_dsi_scan(mut self, dsi_scan: DsiMeta) -> Self {
        self.dsi_scan = Some(dsi_scan);
        self
    }

    /// 掛上實驗設定檔指紋（E8SIM-10B 實驗即資料）。
    pub fn with_spec(mut self, spec: SpecMeta) -> Self {
        self.spec = Some(spec);
        self
    }

    /// 掛上通用掃描物理揭露區塊。
    pub fn with_campaign(mut self, campaign: CampaignMeta) -> Self {
        self.campaign = Some(campaign);
        self
    }

    /// 掛上 E8SIM-12 加速後端揭露區塊（GEMM 引擎＋全譜求解器）。
    pub fn with_backend(mut self, backend: BackendMeta) -> Self {
        self.backend = Some(backend);
        self
    }

    /// 確定性 JSON 字串（固定欄位順序、固定兩空格縮排）。
    pub fn to_json(&self) -> String {
        let dsi_band = match self.dsi_band {
            Some((lo, hi)) if lo.is_finite() && hi.is_finite() => {
                format!("[{}, {}]", json_number(lo), json_number(hi))
            }
            _ => "null".to_string(),
        };
        let chi2 = match self.chi2_threshold {
            Some(value) if value.is_finite() => json_number(value),
            _ => "null".to_string(),
        };
        let dsi_scan = dsi_scan_json(self.dsi_scan.as_ref());
        let spec_json = spec_json(self.spec.as_ref());
        let campaign_json = campaign_json(self.campaign.as_ref());
        let run_status = match &self.run_status {
            Some(status) if !status.is_empty() => json_string(status),
            _ => "null".to_string(),
        };
        let completed_tasks = match self.completed_tasks {
            Some(value) => value.to_string(),
            None => "null".to_string(),
        };
        let total_tasks = match self.total_tasks {
            Some(value) => value.to_string(),
            None => "null".to_string(),
        };
        let dedup = match self.dedup {
            Some(dedup) => format!(
                "{{\n    \"unique\": {},\n    \"executed\": {},\n    \"hits\": {}\n  }}",
                dedup.unique, dedup.executed, dedup.hits
            ),
            None => "null".to_string(),
        };
        let backend = match &self.backend {
            Some(backend) => format!(
                "{{\n    \"gemm\": {},\n    \"solver\": {},\n    \"solver_mode\": {},\n    \"solver_fallbacks\": {}\n  }}",
                json_string(&backend.gemm),
                json_string(&backend.solver),
                json_string(&backend.solver_mode),
                backend.solver_fallbacks
            ),
            None => "null".to_string(),
        };
        format!(
            concat!(
                "{{\n",
                "  \"schema_version\": \"{}\",\n",
                "  \"record_size\": {},\n",
                "  \"record_count\": {},\n",
                "  \"pruning_mode\": \"{}\",\n",
                "  \"dsi_band\": {},\n",
                "  \"chi2_threshold\": {},\n",
                "  \"super_k_lower_bound_policy\": \"{}\",\n",
                "  \"endianness\": \"{}\",\n",
                "  \"nan_sentinel_rule\": \"{}\",\n",
                "  \"dsi_scan\": {},\n",
                "  \"spec_path\": {},\n",
                "  \"spec_sha256\": {},\n",
                "  \"run_status\": {},\n",
                "  \"completed_tasks\": {},\n",
                "  \"total_tasks\": {},\n",
                "  \"dedup\": {},\n",
                "  \"campaign\": {},\n",
                "  \"backend\": {}\n",
                "}}\n"
            ),
            E8META_SCHEMA_VERSION,
            E8BIN_RECORD_SIZE,
            self.record_count,
            self.pruning_mode.as_str(),
            dsi_band,
            chi2,
            SUPER_K_LOWER_BOUND_POLICY,
            ENDIANNESS,
            NAN_SENTINEL_RULE,
            dsi_scan,
            spec_json.0,
            spec_json.1,
            run_status,
            completed_tasks,
            total_tasks,
            dedup,
            campaign_json,
            backend,
        )
    }

    /// 寫入 .e8meta.json。
    pub fn write_to(&self, path: impl AsRef<Path>) -> Result<(), IoError> {
        atomic_write(path.as_ref(), self.to_json().as_bytes())
    }
}

fn json_range(range: (f64, f64)) -> String {
    if range.0.is_finite() && range.1.is_finite() {
        format!("[{}, {}]", json_number(range.0), json_number(range.1))
    } else {
        "null".to_string()
    }
}

/// Stage 1 幾何 DSI 揭露區塊的確定性 JSON（固定欄位順序）；未配置寫 null。
fn dsi_scan_json(dsi: Option<&DsiMeta>) -> String {
    let Some(dsi) = dsi else {
        return "null".to_string();
    };
    format!(
        concat!(
            "{{\n",
            "    \"definition\": {},\n",
            "    \"n_s\": {},\n",
            "    \"m_ph\": {},\n",
            "    \"phason_radius\": {},\n",
            "    \"r_par_cut\": {},\n",
            "    \"w0_range\": {},\n",
            "    \"sigma_w_range\": {},\n",
            "    \"kappa_perp_range\": {},\n",
            "    \"window_kind_range\": [{}, {}],\n",
            "    \"window_kind_rule\": {}\n",
            "  }}"
        ),
        json_string(dsi.definition),
        dsi.n_s,
        dsi.m_ph,
        json_number(dsi.phason_radius),
        json_number(dsi.r_par_cut),
        json_range(dsi.w0_range),
        json_range(dsi.sigma_w_range),
        json_range(dsi.kappa_perp_range),
        dsi.window_kind_range.0,
        dsi.window_kind_range.1,
        json_string(dsi.window_kind_rule),
    )
}

/// JSON 字串（含最小必要轉義）。
pub(crate) fn json_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// spec 指紋（path, sha256）的確定性 JSON；未配置時兩欄皆 null。
fn spec_json(spec: Option<&SpecMeta>) -> (String, String) {
    match spec {
        Some(spec) => (json_string(&spec.path), json_string(&spec.sha256)),
        None => ("null".to_string(), "null".to_string()),
    }
}

/// 通用掃描物理揭露區塊的確定性 JSON（固定欄位順序）。
fn campaign_json(campaign: Option<&CampaignMeta>) -> String {
    let Some(campaign) = campaign else {
        return "null".to_string();
    };
    let kappas: Vec<String> = campaign
        .kappa_perp_values
        .iter()
        .map(|&value| json_number(value))
        .collect();
    format!(
        concat!(
            "{{\n",
            "    \"stage\": {},\n",
            "    \"dsi_definition\": {},\n",
            "    \"selection_rule\": {},\n",
            "    \"hardstep_baseline_dsi_amp\": {},\n",
            "    \"stage1_n_s\": {},\n",
            "    \"stage1_m_ph\": {},\n",
            "    \"stage1_r_par_cut\": {},\n",
            "    \"stage2_n_s\": {},\n",
            "    \"stage2_m_ph\": {},\n",
            "    \"stage2_lambda\": {},\n",
            "    \"kappa_perp_values\": [{}],\n",
            "    \"refined_top_n\": {},\n",
            "    \"refined_m_phason\": {},\n",
            "    \"g5_seed\": {},\n",
            "    \"caliper_r_win\": {},\n",
            "    \"caliper_n_half\": {},\n",
            "    \"solver\": {},\n",
            "    \"environment\": {},\n",
            "    \"stage2a_precision\": {},\n",
            "    \"refined_precision\": {},\n",
            "    \"sampling_version\": {},\n",
            "    \"n_s_2a\": {},\n",
            "    \"m_ph_2a\": {},\n",
            "    \"kappa_values\": [{}]\n",
            "  }}"
        ),
        json_string(&campaign.stage),
        json_string(&campaign.dsi_definition),
        json_string(&campaign.selection_rule),
        json_number(campaign.hardstep_baseline_dsi_amp),
        campaign.stage1_n_s,
        campaign.stage1_m_ph,
        json_number(campaign.stage1_r_par_cut),
        campaign.stage2_n_s,
        campaign.stage2_m_ph,
        json_number(campaign.stage2_lambda),
        kappas.join(", "),
        campaign.refined_top_n,
        campaign.refined_m_phason,
        campaign.g5_seed,
        json_number(campaign.caliper_r_win),
        campaign.caliper_n_half,
        json_string(&campaign.solver),
        json_string(&campaign.environment),
        json_string(&campaign.stage2a_precision),
        json_string(&campaign.refined_precision),
        json_string(&campaign.sampling_version),
        campaign.stage2_n_s,
        campaign.stage2_m_ph,
        kappas.join(", "),
    )
}

/// JSON 數值：有限值用 f64 的 shortest round-trip 表示；非有限值寫 null。
fn json_number(value: f64) -> String {
    if value.is_finite() {
        format!("{value:?}")
    } else {
        "null".to_string()
    }
}

/// .e8mesh 單一 frame 的 SoA 內容。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshFrame {
    /// 來源快照之 frame 編號。
    pub frame_id: u64,
    /// 內域頂點平行座標。
    pub coords_par: Vec<[f64; 3]>,
    /// 內域頂點內空間座標。
    pub coords_perp: Vec<[f64; 3]>,
    /// 視窗權重 W_u。
    pub window_weight: Vec<f64>,
    /// 原始 star0。
    pub star0: Vec<f64>,
    /// 邊起點。
    pub edge_u: Vec<u32>,
    /// 邊終點。
    pub edge_v: Vec<u32>,
    /// 原始 star1。
    pub star1: Vec<f64>,
}

impl MeshFrame {
    /// 以 checked 算術回傳檔案總長度；溢位回 `None`（反序列化零信任入口）。
    pub fn checked_file_len(num_verts: usize, num_edges: usize) -> Option<usize> {
        let verts = num_verts.checked_mul(64)?;
        let edges = num_edges.checked_mul(16)?;
        E8MESH_HEADER_SIZE.checked_add(verts)?.checked_add(edges)
    }

    /// 檔案總長度（header + SoA）；溢位時飽和為 `usize::MAX`。
    ///
    /// 讀取器一律改用 [`Self::checked_file_len`]，避免惡意 header 觸發 OOM／panic。
    pub fn file_len(num_verts: usize, num_edges: usize) -> usize {
        Self::checked_file_len(num_verts, num_edges).unwrap_or(usize::MAX)
    }

    /// 唯讀零拷貝視圖。
    pub fn as_view(&self) -> MeshView<'_> {
        MeshView {
            coords_par: &self.coords_par,
            coords_perp: &self.coords_perp,
            window_weight: &self.window_weight,
            star0: &self.star0,
            edge_u: &self.edge_u,
            edge_v: &self.edge_v,
            star1: &self.star1,
        }
    }
}

fn mesh_lengths(mesh: &MeshView<'_>) -> Result<(usize, usize), IoError> {
    let num_verts = mesh.coords_par.len();
    let num_edges = mesh.edge_u.len();
    let verts_ok = mesh.coords_perp.len() == num_verts
        && mesh.window_weight.len() == num_verts
        && mesh.star0.len() == num_verts;
    let edges_ok = mesh.edge_v.len() == num_edges && mesh.star1.len() == num_edges;
    if !verts_ok || !edges_ok {
        return Err(IoError::LengthMismatch {
            expected: num_verts + num_edges,
            actual: mesh.coords_perp.len()
                + mesh.window_weight.len()
                + mesh.star0.len()
                + mesh.edge_v.len()
                + mesh.star1.len(),
        });
    }
    Ok((num_verts, num_edges))
}

/// 確定性 Little-Endian .e8mesh 編碼（單一 frame）。
pub fn encode_mesh_frame(frame_id: u64, mesh: &MeshView<'_>) -> Result<Vec<u8>, IoError> {
    let (num_verts, num_edges) = mesh_lengths(mesh)?;
    let expected = MeshFrame::checked_file_len(num_verts, num_edges)
        .ok_or(IoError::InvalidHeader(".e8mesh size overflows usize"))?;
    let mut bytes = Vec::with_capacity(expected);
    bytes.extend_from_slice(&E8MESH_MAGIC);
    bytes.extend_from_slice(&frame_id.to_le_bytes());
    bytes.extend_from_slice(&(num_verts as u64).to_le_bytes());
    bytes.extend_from_slice(&(num_edges as u64).to_le_bytes());
    for coord in mesh.coords_par {
        for component in coord {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    for coord in mesh.coords_perp {
        for component in coord {
            bytes.extend_from_slice(&component.to_le_bytes());
        }
    }
    for value in mesh.window_weight {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for value in mesh.star0 {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for value in mesh.edge_u {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for value in mesh.edge_v {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for value in mesh.star1 {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    Ok(bytes)
}

/// 同目錄暫存檔路徑（原子落盤用）。
fn temp_sibling(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("e8sim");
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

/// 同目錄 `.tmp` + `fs::rename` 原子落盤。
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), IoError> {
    let tmp = temp_sibling(path);
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// .e8mesh 接收器（單檔單 frame；寫入時整檔覆寫、原子落盤）。
#[derive(Debug)]
pub struct MeshBinWriter {
    path: PathBuf,
}

impl MeshBinWriter {
    /// 建立 .e8mesh 接收器（實際檔案於第一次寫入時原子產生）。
    pub fn create(path: impl AsRef<Path>) -> Result<Self, IoError> {
        Ok(Self {
            path: path.as_ref().to_path_buf(),
        })
    }

    /// 檔案路徑。
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl MeshFrameSink for MeshBinWriter {
    fn write_mesh_frame(&self, frame_id: u64, mesh: &MeshView<'_>) -> Result<(), IoError> {
        let bytes = encode_mesh_frame(frame_id, mesh)?;
        atomic_write(&self.path, &bytes)
    }
}

/// .e8mesh 讀回器。
#[derive(Debug, Clone, Copy)]
pub struct MeshBinReader;

impl MeshBinReader {
    /// 讀回單一 frame：先讀 32B header 驗 magic／checked 長度，再配置主體。
    pub fn open(path: impl AsRef<Path>) -> Result<MeshFrame, IoError> {
        let mut file = File::open(path)?;
        let metadata = file.metadata()?;
        let mut header = [0u8; E8MESH_HEADER_SIZE];
        if let Err(error) = file.read_exact(&mut header) {
            return Err(if error.kind() == std::io::ErrorKind::UnexpectedEof {
                IoError::InvalidHeader("truncated .e8mesh header")
            } else {
                IoError::Os(error)
            });
        }
        if header[0..8] != E8MESH_MAGIC {
            return Err(IoError::InvalidHeader(
                "bad .e8mesh magic (expected E8MESH01)",
            ));
        }
        let frame_id = le_u64(&header, 8);
        let num_verts_u64 = le_u64(&header, 16);
        let num_edges_u64 = le_u64(&header, 24);
        let num_verts = usize::try_from(num_verts_u64)
            .map_err(|_| IoError::InvalidHeader(".e8mesh num_verts overflows usize"))?;
        let num_edges = usize::try_from(num_edges_u64)
            .map_err(|_| IoError::InvalidHeader(".e8mesh num_edges overflows usize"))?;
        let expected = MeshFrame::checked_file_len(num_verts, num_edges)
            .ok_or(IoError::InvalidHeader(".e8mesh size overflows usize"))?;
        let actual = usize::try_from(metadata.len()).unwrap_or(usize::MAX);
        if actual != expected {
            return Err(IoError::LengthMismatch { expected, actual });
        }
        let mut bytes = vec![0u8; expected];
        bytes[..E8MESH_HEADER_SIZE].copy_from_slice(&header);
        file.read_exact(&mut bytes[E8MESH_HEADER_SIZE..])?;

        let mut cursor = E8MESH_HEADER_SIZE;
        let mut coords_par = Vec::with_capacity(num_verts);
        for _ in 0..num_verts {
            coords_par.push([
                le_f64(&bytes, cursor),
                le_f64(&bytes, cursor + 8),
                le_f64(&bytes, cursor + 16),
            ]);
            cursor += 24;
        }
        let mut coords_perp = Vec::with_capacity(num_verts);
        for _ in 0..num_verts {
            coords_perp.push([
                le_f64(&bytes, cursor),
                le_f64(&bytes, cursor + 8),
                le_f64(&bytes, cursor + 16),
            ]);
            cursor += 24;
        }
        let mut window_weight = Vec::with_capacity(num_verts);
        for _ in 0..num_verts {
            window_weight.push(le_f64(&bytes, cursor));
            cursor += 8;
        }
        let mut star0 = Vec::with_capacity(num_verts);
        for _ in 0..num_verts {
            star0.push(le_f64(&bytes, cursor));
            cursor += 8;
        }
        let mut edge_u = Vec::with_capacity(num_edges);
        for _ in 0..num_edges {
            edge_u.push(le_u32(&bytes, cursor));
            cursor += 4;
        }
        let mut edge_v = Vec::with_capacity(num_edges);
        for _ in 0..num_edges {
            edge_v.push(le_u32(&bytes, cursor));
            cursor += 4;
        }
        let mut star1 = Vec::with_capacity(num_edges);
        for _ in 0..num_edges {
            star1.push(le_f64(&bytes, cursor));
            cursor += 8;
        }
        Ok(MeshFrame {
            frame_id,
            coords_par,
            coords_perp,
            window_weight,
            star0,
            edge_u,
            edge_v,
            star1,
        })
    }
}

fn le_u64(bytes: &[u8], offset: usize) -> u64 {
    let mut buf = [0u8; 8];
    buf.copy_from_slice(&bytes[offset..offset + 8]);
    u64::from_le_bytes(buf)
}

fn le_u32(bytes: &[u8], offset: usize) -> u32 {
    let mut buf = [0u8; 4];
    buf.copy_from_slice(&bytes[offset..offset + 4]);
    u32::from_le_bytes(buf)
}

fn le_f64(bytes: &[u8], offset: usize) -> f64 {
    let mut buf = [0u8; 8];
    buf.copy_from_slice(&bytes[offset..offset + 8]);
    f64::from_le_bytes(buf)
}

/// CSV 摘要接收器（文字串流，供人工檢視；不參與相圖主檔）。
#[derive(Debug)]
pub struct CsvSummarySink {
    path: PathBuf,
    inner: Mutex<BufWriter<File>>,
    records_written: AtomicU64,
}

impl CsvSummarySink {
    /// 建立 CSV 並寫入固定表頭。
    pub fn create(path: impl AsRef<Path>) -> Result<Self, IoError> {
        let path = path.as_ref().to_path_buf();
        let file = File::create(&path)?;
        let mut writer = BufWriter::new(file);
        writer.write_all(csv_header().as_bytes())?;
        Ok(Self {
            path,
            inner: Mutex::new(writer),
            records_written: AtomicU64::new(0),
        })
    }

    /// 檔案路徑。
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 目前累計寫入筆數。
    pub fn record_count(&self) -> u64 {
        self.records_written.load(Ordering::SeqCst)
    }
}

fn csv_header() -> String {
    "id,stage_reached,verdict,window_kind,w0,sigma_w,kappa_perp,a_tau,dsi_amp,m_gamma,c_em_sq,z_harm,max_norm_residual,total_chi2,voronoi_div_err\n".to_string()
}

fn csv_float(value: f64) -> String {
    format!("{value:?}")
}

impl CandidateSink for CsvSummarySink {
    fn write_batch(&self, batch: &[CandidateRecord]) -> Result<(), IoError> {
        if batch.is_empty() {
            return Ok(());
        }
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| poisoned("csv sink mutex poisoned"))?;
        for record in batch {
            writeln!(
                guard,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                record.id,
                record.stage_reached,
                record.verdict,
                record.window_kind,
                csv_float(record.w0),
                csv_float(record.sigma_w),
                csv_float(record.kappa_perp),
                csv_float(record.a_tau),
                csv_float(record.dsi_amp),
                csv_float(record.m_gamma),
                csv_float(record.c_em_sq),
                csv_float(record.z_harm),
                csv_float(record.max_norm_residual),
                csv_float(record.total_chi2),
                csv_float(record.voronoi_div_err),
            )?;
        }
        self.records_written
            .fetch_add(batch.len() as u64, Ordering::SeqCst);
        Ok(())
    }

    fn flush(&self) -> Result<(), IoError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| poisoned("csv sink mutex poisoned"))?;
        guard.flush()?;
        Ok(())
    }
}

/// 純記憶體接收器（測試與互動式檢視用）。
#[derive(Debug, Default)]
pub struct MemorySink {
    records: Mutex<Vec<CandidateRecord>>,
}

impl MemorySink {
    /// 建立空接收器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 目前累計筆數。
    pub fn len(&self) -> usize {
        self.records.lock().map(|guard| guard.len()).unwrap_or(0)
    }

    /// 是否為空。
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 取出全部紀錄（複製）。
    pub fn records(&self) -> Vec<CandidateRecord> {
        self.records
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }
}

impl CandidateSink for MemorySink {
    fn write_batch(&self, batch: &[CandidateRecord]) -> Result<(), IoError> {
        let mut guard = self
            .records
            .lock()
            .map_err(|_| poisoned("memory sink mutex poisoned"))?;
        guard.extend_from_slice(batch);
        Ok(())
    }

    fn flush(&self) -> Result<(), IoError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        encode_mesh_frame, normalized_le_bytes, E8BinHeader, E8BinReader, E8BinWriter, E8Meta,
        MeshBinReader, MeshBinWriter, MeshFrame, PruningMode, E8BIN_HEADER_SIZE, E8BIN_MAGIC,
        E8BIN_RECORD_SIZE, E8MESH_HEADER_SIZE, E8MESH_MAGIC,
    };
    use sim_core::io::{CandidateSink, IoError, MeshFrameSink};
    use sim_core::records::{CandidateRecord, EvalStage, Verdict};
    use sim_core::units::CandidateId;
    use std::path::PathBuf;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("e8sim6-io-{}-{name}", std::process::id()))
    }

    fn sample_record(id: u64) -> CandidateRecord {
        let mut record = CandidateRecord::new_unevaluated(
            CandidateId(id),
            EvalStage::Stage3StrongField,
            Verdict::Pass,
            1,
            0.80,
            0.0,
            0.0,
            1.2591,
        );
        record._pad = [9, 8, 7, 6, 5];
        record.dsi_amp = 0.125;
        record.m_gamma = 1.0e-13;
        record.c_em_sq = 1.0;
        record.z_harm = 43.36;
        record.max_norm_residual = 0.5;
        record.total_chi2 = 0.25;
        record.voronoi_div_err = 1.0e-16;
        record
    }

    #[test]
    fn header_round_trips_and_rejects_corruption() {
        let header = E8BinHeader::new(7);
        let bytes = header.to_bytes();
        assert_eq!(&bytes[0..8], &E8BIN_MAGIC);
        assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 104);
        assert_eq!(u32::from_le_bytes(bytes[12..16].try_into().unwrap()), 0);
        assert_eq!(header, E8BinHeader::parse(&bytes).unwrap());

        let mut bad_magic = bytes;
        bad_magic[0] = b'X';
        assert!(matches!(
            E8BinHeader::parse(&bad_magic),
            Err(IoError::InvalidHeader(_))
        ));

        let mut bad_size = bytes;
        bad_size[8] = 96;
        assert!(matches!(
            E8BinHeader::parse(&bad_size),
            Err(IoError::InvalidHeader(_))
        ));
    }

    #[test]
    fn writer_normalizes_pad_and_round_trips_bits() {
        let path = temp_path("pad");
        let record = sample_record(42);
        {
            let writer = E8BinWriter::create(&path).unwrap();
            writer.write_batch(std::slice::from_ref(&record)).unwrap();
            writer.flush().unwrap();
            assert_eq!(writer.record_count(), 1);
        }
        let reader = E8BinReader::open(&path).unwrap();
        assert_eq!(reader.header.record_count, 1);
        assert_eq!(reader.records.len(), 1);
        let decoded = reader.records[0];
        assert_eq!(decoded._pad, [0u8; 5]);
        assert_eq!(decoded.dsi_amp.to_bits(), record.dsi_amp.to_bits());
        assert_eq!(decoded.total_chi2.to_bits(), record.total_chi2.to_bits());
        let bytes = normalized_le_bytes(&record);
        assert_eq!(&bytes[11..16], &[0u8; 5]);
        assert_eq!(
            std::fs::metadata(&path).unwrap().len(),
            (E8BIN_HEADER_SIZE as u64) + u64::from(E8BIN_RECORD_SIZE)
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn reader_rejects_truncated_and_bad_magic_files() {
        let path = temp_path("corrupt");
        {
            let writer = E8BinWriter::create(&path).unwrap();
            writer.write_batch(&[sample_record(1)]).unwrap();
            writer.flush().unwrap();
        }
        let original = std::fs::read(&path).unwrap();

        let mut bad_magic = original.clone();
        bad_magic[0] = b'Z';
        std::fs::write(&path, &bad_magic).unwrap();
        assert!(matches!(
            E8BinReader::open(&path),
            Err(IoError::InvalidHeader(_))
        ));

        let truncated = &original[..original.len() - 1];
        std::fs::write(&path, truncated).unwrap();
        assert!(matches!(
            E8BinReader::open(&path),
            Err(IoError::LengthMismatch { .. })
        ));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn meta_json_is_deterministic_and_declares_pruning_mode() {
        let meta = E8Meta::new(3, PruningMode::UnprunedSweep, None, None);
        let json = meta.to_json();
        assert!(json.contains("\"schema_version\": \"e8meta/v1\""));
        assert!(json.contains("\"record_size\": 104"));
        assert!(json.contains("\"record_count\": 3"));
        assert!(json.contains("\"pruning_mode\": \"unpruned_sweep\""));
        assert!(json.contains("\"super_k_lower_bound_policy\""));
        assert!(json.contains("\"endianness\": \"little\""));
        assert!(json.contains("\"nan_sentinel_rule\""));
        assert!(json.contains("\"dsi_band\": null"));
        assert!(json.contains("\"chi2_threshold\": null"));
        assert_eq!(json, meta.to_json());

        let explicit = E8Meta::new(0, PruningMode::ExplicitBounds, Some((0.0, 0.05)), Some(9.0));
        let explicit_json = explicit.to_json();
        assert!(explicit_json.contains("\"pruning_mode\": \"explicit_bounds\""));
        assert!(explicit_json.contains("\"dsi_band\": [0.0, 0.05]"));
        assert!(explicit_json.contains("\"chi2_threshold\": 9.0"));
    }

    #[test]
    fn dsi_scan_block_exposes_mandatory_fields() {
        use super::DsiMeta;

        let dsi = DsiMeta::fixed(
            "Q_geom = sum(diag)/sum(star0)",
            12,
            32,
            1.2,
            7.5,
            0.80,
            0.0,
            0.0,
            0,
        );
        let meta = E8Meta::new(1, PruningMode::UnprunedSweep, None, None).with_dsi_scan(dsi);
        let json = meta.to_json();
        for required in [
            "\"pruning_mode\": \"unpruned_sweep\"",
            "\"definition\": \"Q_geom = sum(diag)/sum(star0)\"",
            "\"n_s\": 12",
            "\"m_ph\": 32",
            "\"w0_range\": [0.8, 0.8]",
            "\"window_kind_range\": [0, 0]",
        ] {
            assert!(json.contains(required), "missing {required} in {json}");
        }
        // 未配置 DSI 揭露時必須是明確 null，不得整個欄位消失。
        let plain = E8Meta::new(0, PruningMode::UnprunedSweep, None, None).to_json();
        assert!(plain.contains("\"dsi_scan\": null"));
        // 既有欄位合約不變。
        assert!(json.contains("\"schema_version\": \"e8meta/v1\""));
        assert!(json.contains("\"record_size\": 104"));
        assert_eq!(json, meta.to_json(), "dsi meta JSON must be deterministic");
    }

    #[test]
    fn memory_and_csv_sinks_accept_batches() {
        use super::{CsvSummarySink, MemorySink};

        let memory = MemorySink::new();
        assert!(memory.is_empty());
        let records = [sample_record(1), sample_record(2)];
        memory.write_batch(&records).unwrap();
        memory.flush().unwrap();
        assert_eq!(memory.len(), 2);
        assert_eq!(memory.records().len(), 2);

        let path = temp_path("summary.csv");
        {
            let csv = CsvSummarySink::create(&path).unwrap();
            csv.write_batch(&records).unwrap();
            csv.flush().unwrap();
            assert_eq!(csv.record_count(), 2);
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let mut lines = text.lines();
        assert!(lines
            .next()
            .unwrap()
            .starts_with("id,stage_reached,verdict,window_kind,w0"));
        assert_eq!(lines.count(), 2, "one CSV row per record");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn mesh_round_trips_synthetic_soa() {
        let path = temp_path("mesh");
        let frame = MeshFrame {
            frame_id: 11,
            coords_par: vec![[0.0, 0.0, 0.0], [1.0, 2.0, 3.0]],
            coords_perp: vec![[0.5, 0.25, 0.125], [-0.0, 0.0, 1.0]],
            window_weight: vec![1.0, 0.75],
            star0: vec![0.125, 0.25],
            edge_u: vec![0u32],
            edge_v: vec![1u32],
            star1: vec![0.5],
        };
        {
            let writer = MeshBinWriter::create(&path).unwrap();
            writer.write_mesh_frame(11, &frame.as_view()).unwrap();
        }
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[0..8], &E8MESH_MAGIC);
        let decoded = MeshBinReader::open(&path).unwrap();
        assert_eq!(decoded.frame_id, 11);
        assert_eq!(decoded.coords_par.len(), 2);
        assert_eq!(decoded.edge_u.len(), 1);
        assert_eq!(
            MeshFrame::file_len(frame.coords_par.len(), frame.edge_u.len()),
            bytes.len()
        );
        let reencoded = encode_mesh_frame(11, &frame.as_view()).unwrap();
        assert_eq!(reencoded, bytes);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn mesh_reader_rejects_overflowing_header_without_panic() {
        let path = temp_path("mesh-overflow");
        let mut bytes = vec![0u8; E8MESH_HEADER_SIZE];
        bytes[0..8].copy_from_slice(&E8MESH_MAGIC);
        bytes[8..16].copy_from_slice(&7u64.to_le_bytes());
        bytes[16..24].copy_from_slice(&(u64::MAX / 8).to_le_bytes());
        bytes[24..32].copy_from_slice(&0u64.to_le_bytes());
        std::fs::write(&path, &bytes).unwrap();
        let error = MeshBinReader::open(&path).unwrap_err();
        assert!(matches!(error, IoError::InvalidHeader(_)), "{error:?}");
        let _ = std::fs::remove_file(path);
    }
}
