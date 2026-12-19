//! E8SIM-11：執行期護欄（分池排程、算子去重、進度／預算／檢查點）。
//!
//! 本模組全部位於 Zone B（`sim-search`），**零物理語意**：
//! - [`PoolConfig`]／[`RuntimeConfig`]／[`RuntimePools`]：三個程式內建的 rayon 池
//!   （geom／sparse／dense），以 `ThreadPoolBuilder` 建立；**禁止**以全域
//!   `RAYON_NUM_THREADS` 環境變數取代（DoR §2.7-3）；
//! - [`DedupCache`]／[`DedupStats`]：精確鍵去重快取；命中值一律回傳來源計算結果
//!   的複本，故與來源逐位元相同；
//! - [`StageBudget`]：階段預算；到期後不再開新任務，手上任務照常收尾；
//! - [`ProgressSink`]／[`StageStatus`]／[`run_budgeted_stage`]：> 10 s 階段的
//!   `start`／`done + ETA`／`end` 契約；
//! - [`Checkpoint`]：`.e8ckpt`（標頭 `E8CKPT02` ＋追加式定長紀錄；只存已完成項
//!   的鍵與 f64 結果）。
//!
//! 確定性宣告：本模組不改變任何物理公式、取樣參數或精度；池只換執行器，
//! 去重鍵必須是精確物理鍵（不得以估算相似替代）。

use std::collections::HashMap;
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use rayon::prelude::*;
use rayon::ThreadPool;

/// `.e8ckpt` 檔頭魔數（8 bytes，ASCII）。
///
/// 格式版本：2026-12-09 E8SIM-11 由 `E8CKPT01`（key 96 / record 164）升級為
/// `E8CKPT02`（key 128 / record 196，加入 a_tau／r_par_cut 位元與 spec context）。
/// 舊檔一律明確拒絕，不猜測相容性。
pub const CHECKPOINT_MAGIC: [u8; 8] = *b"E8CKPT02";

/// `.e8ckpt` 單筆紀錄的鍵欄位固定長度（bytes，UTF-8 補零）。
pub const CHECKPOINT_KEY_BYTES: usize = 128;

/// `.e8ckpt` 單筆紀錄可攜帶的 f64 結果上限。
pub const CHECKPOINT_MAX_VALUES: usize = 8;

/// `.e8ckpt` 單筆定長紀錄大小：key\[128] + count(u32 LE) + 8 × f64 LE = 196 bytes。
pub const CHECKPOINT_RECORD_BYTES: usize = CHECKPOINT_KEY_BYTES + 4 + CHECKPOINT_MAX_VALUES * 8;

/// 執行期設定錯誤（池／預算／檢查點）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeError {
    /// 池設定非法（0 或 dense 超出硬上限）。
    InvalidPoolConfig(String),
    /// 階段預算非法（非有限或負值）。
    InvalidBudget(String),
    /// 檢查點 I/O 失敗。
    CheckpointIo(String),
    /// 檢查點內容損毀（魔數／長度／鍵）。
    CheckpointCorrupt(String),
    /// 檢查點鍵超過固定欄位長度。
    CheckpointKeyTooLong {
        /// 實際位元組長度。
        len: usize,
    },
    /// 檢查點單筆結果數超過上限。
    CheckpointTooManyValues {
        /// 實際結果個數。
        count: usize,
    },
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPoolConfig(message) => write!(f, "invalid pool config: {message}"),
            Self::InvalidBudget(message) => write!(f, "invalid stage budget: {message}"),
            Self::CheckpointIo(message) => write!(f, "checkpoint I/O error: {message}"),
            Self::CheckpointCorrupt(message) => write!(f, "checkpoint corrupt: {message}"),
            Self::CheckpointKeyTooLong { len } => write!(
                f,
                "checkpoint key is {len} bytes; the fixed record supports at most {CHECKPOINT_KEY_BYTES}"
            ),
            Self::CheckpointTooManyValues { count } => write!(
                f,
                "checkpoint entry carries {count} f64 values; the fixed record supports at most {CHECKPOINT_MAX_VALUES}"
            ),
        }
    }
}

impl std::error::Error for RuntimeError {}
// ---------------------------------------------------------------------------
// 一、分池設定（PoolConfig／RuntimeConfig／RuntimePools）
// ---------------------------------------------------------------------------

/// 三池執行緒設定（DoR §2.4 合約）。
///
/// 預設：`geom = available_parallelism`、`sparse = max(1, n/2)`、`dense = 2`。
/// `dense` 為硬性併發上限 `1..=2`（根治 FP64 稠密解 L2 互洗；見 OPERATOR_ARCH §四）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolConfig {
    /// Stage 1 幾何池。
    pub geom: usize,
    /// Stage 2A／refine 稀疏池（預設實體核一半）。
    pub sparse: usize,
    /// G5／Caliper 稠密池（硬上限 2）。
    pub dense: usize,
}

impl PoolConfig {
    /// 由本機 `available_parallelism` 推導預設三池。
    pub fn detect() -> Self {
        let available = std::thread::available_parallelism()
            .map(|value| value.get())
            .unwrap_or(1);
        Self {
            geom: available,
            sparse: (available / 2).max(1),
            dense: 2.min(available).max(1),
        }
    }

    /// 套用硬護欄：每池至少 1；dense 夾在 `1..=2`。
    pub fn sanitized(self) -> Self {
        Self {
            geom: self.geom.max(1),
            sparse: self.sparse.max(1),
            dense: self.dense.clamp(1, 2),
        }
    }

    /// 是否已滿足硬護欄（CLI 可用來明確告知使用者夾緊）。
    pub fn is_sanitized(self) -> bool {
        self == self.sanitized()
    }

    /// 驗證池設定（sanitize 後必綠）。
    pub fn validate(self) -> Result<(), RuntimeError> {
        if self.geom == 0 {
            return Err(RuntimeError::InvalidPoolConfig(
                "geom threads must be >= 1".to_string(),
            ));
        }
        if self.sparse == 0 {
            return Err(RuntimeError::InvalidPoolConfig(
                "sparse threads must be >= 1".to_string(),
            ));
        }
        if !(1..=2).contains(&self.dense) {
            return Err(RuntimeError::InvalidPoolConfig(format!(
                "dense threads must be in 1..=2 (hard L2 guardrail), got {}",
                self.dense
            )));
        }
        Ok(())
    }
}

impl Default for PoolConfig {
    fn default() -> Self {
        Self::detect()
    }
}

/// 執行期設定（DoR §2.4 合約：pools／max_stage_seconds／resume）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RuntimeConfig {
    /// 三池執行緒數。
    pub pools: PoolConfig,
    /// 每階段預算（秒）；`None` 表示不限。
    pub max_stage_seconds: Option<f64>,
    /// 是否由 `.e8ckpt` 續跑。
    pub resume: bool,
}

impl RuntimeConfig {
    /// 驗證池護欄與預算語意。
    pub fn validate(&self) -> Result<(), RuntimeError> {
        self.pools.validate()?;
        if let Some(seconds) = self.max_stage_seconds {
            if !(seconds.is_finite() && seconds >= 0.0) {
                return Err(RuntimeError::InvalidBudget(format!(
                    "max_stage_seconds must be finite and >= 0.0, got {seconds}"
                )));
            }
        }
        Ok(())
    }
}

/// 三個程式內建 rayon 池（建構後不再改大小）。
pub struct RuntimePools {
    config: PoolConfig,
    geom: ThreadPool,
    sparse: ThreadPool,
    dense: ThreadPool,
}

impl RuntimePools {
    /// 依設定建立三池；dense 先夾到 `1..=2` 再建置。
    pub fn build(config: PoolConfig) -> Result<Self, RuntimeError> {
        let config = config.sanitized();
        config.validate()?;
        let geom = build_pool("e8-geom", config.geom)?;
        let sparse = build_pool("e8-sparse", config.sparse)?;
        let dense = build_pool("e8-dense", config.dense)?;
        Ok(Self {
            config,
            geom,
            sparse,
            dense,
        })
    }

    /// 實際生效的三池大小（已 sanitize）。
    pub fn config(&self) -> PoolConfig {
        self.config
    }

    /// Stage 1 幾何池。
    pub fn geom(&self) -> &ThreadPool {
        &self.geom
    }

    /// Stage 2A／refine 稀疏池。
    pub fn sparse(&self) -> &ThreadPool {
        &self.sparse
    }

    /// G5／Caliper 稠密池（併發上限 2）。
    pub fn dense(&self) -> &ThreadPool {
        &self.dense
    }
}

fn build_pool(name: &str, threads: usize) -> Result<ThreadPool, RuntimeError> {
    let prefix = name.to_string();
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(move |index| format!("{prefix}-{index}"))
        .build()
        .map_err(|error| RuntimeError::InvalidPoolConfig(format!("{name} pool: {error}")))
}
// ---------------------------------------------------------------------------
// 二、精確算子去重（DedupCache／DedupStats）
// ---------------------------------------------------------------------------

/// 去重快取統計（唯一鍵／被視為完成的唯一算子數／命中次數）。
///
/// **語意注意**：`executed` 是「這個階段有多少個唯一算子被視為完成」，
/// **不是**「真的重算了幾次」。在 `--resume` 且全部由 `.e8ckpt` 重放的情境下，
/// `executed` 仍等於唯一算子數（例如 6），因為重放也是「完成該唯一算子」；
/// 真正的重算次數可由 `Checkpoint::replay_count`／實際耗時觀測，不混入此欄位。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DedupStats {
    /// 唯一鍵數（首次看到）。
    pub unique: usize,
    /// 被視為完成的唯一算子數（含由 `.e8ckpt` 重放者；不是實際重算次數）。
    pub executed: usize,
    /// 快取命中次數（回傳已有結果）。
    pub hits: usize,
}

impl DedupStats {
    /// 合計兩份統計（跨階段彙總用）。
    pub fn merge(self, other: Self) -> Self {
        Self {
            unique: self.unique + other.unique,
            executed: self.executed + other.executed,
            hits: self.hits + other.hits,
        }
    }
}

/// 單鍵的等待狀態：要么已完成，要么有別的執行緒正在算。
enum Slot<V> {
    Ready(V),
    Pending(Arc<InFlight<V>>),
}

struct InFlight<V> {
    value: Mutex<Option<V>>,
    ready: Condvar,
}

impl<V> InFlight<V> {
    fn new() -> Self {
        Self {
            value: Mutex::new(None),
            ready: Condvar::new(),
        }
    }
}

/// 確定性去重快取：只快取純函式結果；命中值必須與來源逐位元相同。
///
/// 併發語意：同鍵的並行呼叫只執行一次計算；其餘呼叫在 `Condvar` 上等待
/// 同一個結果複本。統計語意：`unique` = 首次看到的鍵數、`executed` =
/// 實際計算次數、`hits` = 由快取（含等待中的同鍵呼叫）取回的次數。
pub struct DedupCache<K, V> {
    entries: Mutex<HashMap<K, Slot<V>>>,
    stats: Mutex<DedupStats>,
}

impl<K, V> Default for DedupCache<K, V>
where
    K: Eq + core::hash::Hash + Clone,
    V: Clone,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> DedupCache<K, V>
where
    K: Eq + core::hash::Hash + Clone,
    V: Clone,
{
    /// 建立空快取。
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            stats: Mutex::new(DedupStats::default()),
        }
    }

    /// 命中即回傳複本；未命中則執行 `compute` 一次並快取結果。
    ///
    /// 同鍵的並行呼叫只會執行一次 `compute`；其餘等待並取得同一結果複本。
    pub fn get_or_compute<F>(&self, key: K, compute: F) -> V
    where
        F: FnOnce() -> V,
    {
        let (owner, in_flight) = {
            let mut entries = lock(&self.entries);
            match entries.get(&key) {
                Some(Slot::Ready(value)) => {
                    let cached = value.clone();
                    drop(entries);
                    lock(&self.stats).hits += 1;
                    return cached;
                }
                Some(Slot::Pending(in_flight)) => (false, Arc::clone(in_flight)),
                None => {
                    let in_flight = Arc::new(InFlight::new());
                    entries.insert(key.clone(), Slot::Pending(Arc::clone(&in_flight)));
                    (true, in_flight)
                }
            }
        };

        if owner {
            let value = compute();
            *lock(&in_flight.value) = Some(value.clone());
            in_flight.ready.notify_all();
            lock(&self.entries).insert(key, Slot::Ready(value.clone()));
            let mut stats = lock(&self.stats);
            stats.unique += 1;
            stats.executed += 1;
            return value;
        }

        let mut slot = lock(&in_flight.value);
        while slot.is_none() {
            slot = in_flight
                .ready
                .wait(slot)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        let value = slot.clone().expect("in-flight slot holds a value");
        drop(slot);
        lock(&self.stats).hits += 1;
        value
    }

    /// 讀取既有結果；命中時累計 `hits`（分組執行時把重複成員計為命中）。
    ///
    /// 僅在鍵已計算完成時回傳 `Some`；仍在計算中的鍵回 `None`。
    pub fn get(&self, key: &K) -> Option<V> {
        let value = {
            let entries = lock(&self.entries);
            match entries.get(key) {
                Some(Slot::Ready(value)) => Some(value.clone()),
                _ => None,
            }
        };
        if value.is_some() {
            lock(&self.stats).hits += 1;
        }
        value
    }

    /// 目前統計快照。
    pub fn stats(&self) -> DedupStats {
        *lock(&self.stats)
    }

    /// 已快取的鍵數。
    pub fn len(&self) -> usize {
        lock(&self.entries).len()
    }

    /// 快取是否為空。
    pub fn is_empty(&self) -> bool {
        lock(&self.entries).is_empty()
    }

    /// 鍵是否已在快取中（不改變統計）。
    pub fn contains_key(&self, key: &K) -> bool {
        lock(&self.entries).contains_key(key)
    }
}

/// 取鎖；被 panic 毒化時直接取回內部值（去重是純函式，毒化不影響語意）。
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
// ---------------------------------------------------------------------------
// 三、階段預算（StageBudget）
// ---------------------------------------------------------------------------

/// 階段預算：到期後不再開新任務，等手上任務收尾（DoR §2.4）。
#[derive(Debug, Clone, Copy)]
pub struct StageBudget {
    started: Instant,
    max_seconds: Option<f64>,
}

impl StageBudget {
    /// 以「本階段起點 + 上限秒數」建立預算；`None` 表示不限。
    ///
    /// 非法值（NaN／負值）採 fail-closed：視為**立即到期**，避免靜默關掉護欄。
    pub fn new(max_seconds: Option<f64>) -> Self {
        Self {
            started: Instant::now(),
            max_seconds,
        }
    }

    /// 是否已到期（不再開新任務）。
    pub fn is_expired(&self) -> bool {
        match self.max_seconds {
            None => false,
            Some(seconds) if seconds.is_finite() && seconds >= 0.0 => {
                self.started.elapsed().as_secs_f64() >= seconds
            }
            Some(_) => true,
        }
    }

    /// 剩餘秒數；不限預算回 None；到期回 `Some(0.0)`。
    pub fn remaining_seconds(&self) -> Option<f64> {
        match self.max_seconds {
            None => None,
            Some(seconds) if seconds.is_finite() && seconds >= 0.0 => {
                Some((seconds - self.started.elapsed().as_secs_f64()).max(0.0))
            }
            Some(_) => Some(0.0),
        }
    }

    /// 建立時的上限秒數（寫入進度事件）。
    pub fn max_seconds(&self) -> Option<f64> {
        self.max_seconds
    }

    /// 自建立以來的秒數。
    pub fn elapsed_seconds(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }
}

/// 線性 ETA：`elapsed / done × (total - done)`；首項／末項無法估計時回 None。
pub fn eta_seconds(elapsed_s: f64, done: usize, total: usize) -> Option<f64> {
    if done == 0 || total == 0 || done >= total || !(elapsed_s.is_finite() && elapsed_s >= 0.0) {
        return None;
    }
    Some(elapsed_s / done as f64 * (total - done) as f64)
}

// ---------------------------------------------------------------------------
// 四、進度契約（ProgressSink／StageStatus／run_budgeted_stage）
// ---------------------------------------------------------------------------

/// 階段結束狀態（DoR §2.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageStatus {
    /// 全部任務完成。
    Complete,
    /// 預算到期；未開新任務，手上任務已收尾。
    TimedOut,
    /// 外部中斷（保留給訊號／上層取消；本票不主動產生）。
    Interrupted,
}

impl StageStatus {
    /// 穩定字串（寫入 log／meta）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::TimedOut => "timed_out",
            Self::Interrupted => "interrupted",
        }
    }
}

/// 進度接收器：任何 > 10 s 的階段都必須先收到 `stage_start`、每項
/// `item_done`（含 ETA）、最後 `stage_end`。
pub trait ProgressSink: Send + Sync {
    /// 階段開始。
    fn stage_start(
        &self,
        stage: &str,
        tasks: usize,
        backend: &str,
        concurrency: usize,
        budget_s: Option<f64>,
    );
    /// 單項完成（`done` 為 1-based 累計數）。
    fn item_done(&self, stage: &str, done: usize, total: usize, elapsed_s: f64, eta_s: Option<f64>);
    /// 階段結束。
    fn stage_end(&self, stage: &str, elapsed_s: f64, status: StageStatus);
}

/// 靜默進度（不輸出；舊 API 與單元測試用）。
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProgress;

impl ProgressSink for NoProgress {
    fn stage_start(&self, _: &str, _: usize, _: &str, _: usize, _: Option<f64>) {}
    fn item_done(&self, _: &str, _: usize, _: usize, _: f64, _: Option<f64>) {}
    fn stage_end(&self, _: &str, _: f64, _: StageStatus) {}
}

/// 標準錯誤輸出進度（CLI 預設）：每項一行 `done + ETA`。
#[derive(Debug, Clone, Copy, Default)]
pub struct StderrProgress;

impl ProgressSink for StderrProgress {
    fn stage_start(
        &self,
        stage: &str,
        tasks: usize,
        backend: &str,
        concurrency: usize,
        budget_s: Option<f64>,
    ) {
        let budget = match budget_s {
            Some(seconds) => format!("{seconds:.3}s"),
            None => "unbounded".to_string(),
        };
        eprintln!(
            "[stage] {stage} start: tasks = {tasks}, backend = {backend}, concurrency = {concurrency}, budget = {budget}"
        );
    }

    fn item_done(
        &self,
        stage: &str,
        done: usize,
        total: usize,
        elapsed_s: f64,
        eta_s: Option<f64>,
    ) {
        match eta_s {
            Some(eta) => eprintln!(
                "[stage] {stage} {done}/{total} done: elapsed = {elapsed_s:.1}s, eta = {eta:.1}s"
            ),
            None => eprintln!(
                "[stage] {stage} {done}/{total} done: elapsed = {elapsed_s:.1}s, eta = n/a"
            ),
        }
    }

    fn stage_end(&self, stage: &str, elapsed_s: f64, status: StageStatus) {
        eprintln!(
            "[stage] {stage} end: elapsed = {elapsed_s:.1}s, status = {}",
            status.as_str()
        );
    }
}

/// 單一階段的執行結果（預算／進度語意）。
#[derive(Debug, Clone)]
pub struct StageOutcome<R> {
    /// 與輸入同序；`None` = 預算到期未開新任務。
    pub items: Vec<Option<R>>,
    /// 階段狀態。
    pub status: StageStatus,
    /// 已完成任務數。
    pub completed: usize,
    /// 總任務數。
    pub total: usize,
    /// 階段 wall clock（秒）。
    pub elapsed_s: f64,
}

/// 以指定池執行一階段任務：到期不再開新任務、手上任務收尾、逐項回報 ETA。
///
/// `compute(index)` 只對未到期且未跳過的任務呼叫；結果順序與輸入索引一致。
#[allow(clippy::too_many_arguments)]
pub fn run_budgeted_stage<R, F>(
    stage: &str,
    total: usize,
    backend: &str,
    concurrency: usize,
    budget: &StageBudget,
    pool: &ThreadPool,
    progress: &dyn ProgressSink,
    compute: F,
) -> StageOutcome<R>
where
    R: Send,
    F: Fn(usize) -> R + Sync,
{
    let started = Instant::now();
    progress.stage_start(stage, total, backend, concurrency, budget.max_seconds());
    let done = AtomicUsize::new(0);
    let items: Vec<Option<R>> = pool.install(|| {
        (0..total)
            .into_par_iter()
            .map(|index| {
                if budget.is_expired() {
                    return None;
                }
                let value = compute(index);
                let count = done.fetch_add(1, Ordering::SeqCst) + 1;
                let elapsed = started.elapsed().as_secs_f64();
                let eta = eta_seconds(elapsed, count, total);
                progress.item_done(stage, count, total, elapsed, eta);
                Some(value)
            })
            .collect()
    });
    let elapsed_s = started.elapsed().as_secs_f64();
    let completed = items.iter().filter(|item| item.is_some()).count();
    let status = if completed == total {
        StageStatus::Complete
    } else {
        StageStatus::TimedOut
    };
    progress.stage_end(stage, elapsed_s, status);
    StageOutcome {
        items,
        status,
        completed,
        total,
        elapsed_s,
    }
}
/// 依精確鍵分組（保持首次出現順序；組內成員維持輸入索引順序）。
///
/// Stage 2B／2C 的去重執行以此為排程單位：同一鍵只計算一次，其餘成員計為
/// 快取命中（`DedupStats::hits`），避免「同鍵等待者佔住 dense 池執行緒」。
pub fn dedup_groups<K>(keys: &[K]) -> Vec<Vec<usize>>
where
    K: Eq + core::hash::Hash + Clone,
{
    let mut lookup: HashMap<K, usize> = HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (index, key) in keys.iter().enumerate() {
        match lookup.get(key) {
            Some(&group) => groups[group].push(index),
            None => {
                lookup.insert(key.clone(), groups.len());
                groups.push(vec![index]);
            }
        }
    }
    groups
}

/// 單一去重階段的執行結果（候選順序、狀態、統計）。
#[derive(Debug, Clone)]
pub struct DedupStageOutcome<V> {
    /// 與輸入同序；`None` = 預算到期未開新任務。
    pub items: Vec<Option<V>>,
    /// 階段狀態。
    pub status: StageStatus,
    /// 已完成候選數。
    pub completed: usize,
    /// 候選總數。
    pub total: usize,
    /// 階段 wall clock（秒）。
    pub elapsed_s: f64,
    /// 去重統計（unique／executed／hits）。
    pub stats: DedupStats,
}

/// 以精確鍵去重執行一階段：每組只算一次、組內成員計為命中、逐候選回報 ETA。
///
/// `compute(first_index)` 每組恰好呼叫一次（`first_index` 為該組第一個候選索引）。
/// 與 [`run_budgeted_stage`] 相同：到期不再開新任務，手上任務收尾。
#[allow(clippy::too_many_arguments)]
pub fn run_dedup_stage<K, V, F>(
    stage: &str,
    keys: &[K],
    backend: &str,
    concurrency: usize,
    budget: &StageBudget,
    pool: &ThreadPool,
    progress: &dyn ProgressSink,
    compute: F,
) -> DedupStageOutcome<V>
where
    K: Eq + core::hash::Hash + Clone + Send + Sync,
    V: Clone + Send + Sync,
    F: Fn(usize) -> V + Sync,
{
    let total = keys.len();
    let groups = dedup_groups(keys);
    let cache: DedupCache<K, V> = DedupCache::new();
    let started = Instant::now();
    progress.stage_start(stage, total, backend, concurrency, budget.max_seconds());
    let done = AtomicUsize::new(0);
    let group_values: Vec<Option<V>> = pool.install(|| {
        groups
            .par_iter()
            .map(|members| {
                if budget.is_expired() {
                    return None;
                }
                let first = members[0];
                let value = cache.get_or_compute(keys[first].clone(), || compute(first));
                for &index in members.iter().skip(1) {
                    // 同組成員共用同一份結果；以命中計數證明沒有重算。
                    // 注意：不可放進 debug_assert（release 會被編掉，hits 會變 0）。
                    if cache.get(&keys[index]).is_none() {
                        unreachable!("group members share one computed key");
                    }
                    let count = done.fetch_add(1, Ordering::SeqCst) + 1;
                    let elapsed = started.elapsed().as_secs_f64();
                    let eta = eta_seconds(elapsed, count, total);
                    progress.item_done(stage, count, total, elapsed, eta);
                }
                let count = done.fetch_add(1, Ordering::SeqCst) + 1;
                let elapsed = started.elapsed().as_secs_f64();
                let eta = eta_seconds(elapsed, count, total);
                progress.item_done(stage, count, total, elapsed, eta);
                Some(value)
            })
            .collect()
    });
    let elapsed_s = started.elapsed().as_secs_f64();
    let mut items: Vec<Option<V>> = (0..total).map(|_| None).collect();
    for (group_index, members) in groups.iter().enumerate() {
        if let Some(value) = group_values[group_index].as_ref() {
            for &index in members {
                items[index] = Some(value.clone());
            }
        }
    }
    let completed = items.iter().filter(|item| item.is_some()).count();
    let status = if completed == total {
        StageStatus::Complete
    } else {
        StageStatus::TimedOut
    };
    progress.stage_end(stage, elapsed_s, status);
    DedupStageOutcome {
        items,
        status,
        completed,
        total,
        elapsed_s,
        stats: cache.stats(),
    }
}
// ---------------------------------------------------------------------------
// 五、檢查點（Checkpoint／.e8ckpt）
// ---------------------------------------------------------------------------

/// `.e8ckpt`：固定標頭 ＋ 追加式定長紀錄；只存已完成項的鍵與 f64 結果。
///
/// 檔案格式（little-endian）：
/// ~~~text
/// offset 0   : magic "E8CKPT02" (8 bytes)
/// offset 8+n : record (196 bytes) = key[128] (UTF-8, NUL padded)
///                                  + count u32 LE (<= 8)
///                                  + values[8] f64 LE
/// ~~~
/// 鍵與結果皆為確定性位元編碼；不含時間戳或執行緒資訊，故跨次執行可續跑。
pub struct Checkpoint {
    path: PathBuf,
    file: Mutex<File>,
    entries: Mutex<HashMap<String, Vec<f64>>>,
    replay_hits: AtomicUsize,
}

impl Checkpoint {
    /// 建立新檢查點（截斷既有檔案並寫入標頭）。
    pub fn create(path: impl Into<PathBuf>) -> Result<Self, RuntimeError> {
        let path = path.into();
        let mut file = File::create(&path).map_err(checkpoint_io)?;
        file.write_all(&CHECKPOINT_MAGIC).map_err(checkpoint_io)?;
        file.flush().map_err(checkpoint_io)?;
        Ok(Self {
            path,
            file: Mutex::new(file),
            entries: Mutex::new(HashMap::new()),
            replay_hits: AtomicUsize::new(0),
        })
    }

    /// `resume=true` 且檔案存在時載入既有檢查點；否則建立新的。
    pub fn open_or_create(path: impl Into<PathBuf>, resume: bool) -> Result<Self, RuntimeError> {
        let path = path.into();
        if resume && path.exists() {
            Self::open(path)
        } else {
            Self::create(path)
        }
    }

    /// 載入既有檢查點（驗證標頭與每筆定長紀錄）。
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, RuntimeError> {
        let path = path.into();
        let mut bytes = Vec::new();
        File::open(&path)
            .map_err(checkpoint_io)?
            .read_to_end(&mut bytes)
            .map_err(checkpoint_io)?;
        if bytes.len() < CHECKPOINT_MAGIC.len() {
            return Err(RuntimeError::CheckpointCorrupt(format!(
                "file is shorter than the {} header",
                String::from_utf8_lossy(&CHECKPOINT_MAGIC)
            )));
        }
        if bytes[..CHECKPOINT_MAGIC.len()] != CHECKPOINT_MAGIC {
            return Err(RuntimeError::CheckpointCorrupt(format!(
                "missing {} header (got {:?}); legacy E8CKPT01 checkpoints must be rebuilt — delete the .e8ckpt and re-run without --resume",
                String::from_utf8_lossy(&CHECKPOINT_MAGIC),
                String::from_utf8_lossy(&bytes[..CHECKPOINT_MAGIC.len()])
            )));
        }
        let body = &bytes[CHECKPOINT_MAGIC.len()..];
        if body.len() % CHECKPOINT_RECORD_BYTES != 0 {
            return Err(RuntimeError::CheckpointCorrupt(format!(
                "body length {} is not a multiple of the fixed record size {CHECKPOINT_RECORD_BYTES} (file is truncated or corrupt); delete the .e8ckpt and re-run without --resume to rebuild it",
                body.len()
            )));
        }
        let mut entries = HashMap::new();
        for chunk in body.chunks_exact(CHECKPOINT_RECORD_BYTES) {
            let (key, values) = decode_record(chunk)?;
            entries.insert(key, values);
        }
        let file = OpenOptions::new()
            .append(true)
            .open(&path)
            .map_err(checkpoint_io)?;
        Ok(Self {
            path,
            file: Mutex::new(file),
            entries: Mutex::new(entries),
            replay_hits: AtomicUsize::new(0),
        })
    }

    /// 讀取已完成項結果（命中時累計 replay 次數）。
    pub fn get(&self, key: &str) -> Option<Vec<f64>> {
        let value = lock(&self.entries).get(key).cloned();
        if value.is_some() {
            self.replay_hits.fetch_add(1, Ordering::SeqCst);
        }
        value
    }

    /// 是否已有該鍵（不改變 replay 統計）。
    pub fn contains(&self, key: &str) -> bool {
        lock(&self.entries).contains_key(key)
    }

    /// 追加一筆已完成項（鍵＋f64 結果），並同步更新記憶體索引。
    pub fn append(&self, key: &str, values: &[f64]) -> Result<(), RuntimeError> {
        if key.len() > CHECKPOINT_KEY_BYTES {
            return Err(RuntimeError::CheckpointKeyTooLong { len: key.len() });
        }
        if values.len() > CHECKPOINT_MAX_VALUES {
            return Err(RuntimeError::CheckpointTooManyValues {
                count: values.len(),
            });
        }
        let record = encode_record(key, values);
        {
            let mut file = lock(&self.file);
            file.write_all(&record).map_err(checkpoint_io)?;
            file.flush().map_err(checkpoint_io)?;
        }
        lock(&self.entries).insert(key.to_string(), values.to_vec());
        Ok(())
    }

    /// 已載入／已完成的鍵數。
    pub fn len(&self) -> usize {
        lock(&self.entries).len()
    }

    /// 是否沒有任何已完成項。
    pub fn is_empty(&self) -> bool {
        lock(&self.entries).is_empty()
    }

    /// 自檔案載入後由 `get` 命中的次數（續跑證據）。
    pub fn replay_count(&self) -> usize {
        self.replay_hits.load(Ordering::SeqCst)
    }

    /// 檔案路徑。
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// 已完成項索引快照（測試／證據用）。
    pub fn entries_snapshot(&self) -> HashMap<String, Vec<f64>> {
        lock(&self.entries).clone()
    }
}

fn checkpoint_io(error: std::io::Error) -> RuntimeError {
    RuntimeError::CheckpointIo(error.to_string())
}

fn encode_record(key: &str, values: &[f64]) -> [u8; CHECKPOINT_RECORD_BYTES] {
    let mut record = [0u8; CHECKPOINT_RECORD_BYTES];
    let key_bytes = key.as_bytes();
    record[..key_bytes.len()].copy_from_slice(key_bytes);
    record[CHECKPOINT_KEY_BYTES..CHECKPOINT_KEY_BYTES + 4]
        .copy_from_slice(&(values.len() as u32).to_le_bytes());
    for (index, value) in values.iter().enumerate() {
        let start = CHECKPOINT_KEY_BYTES + 4 + index * 8;
        record[start..start + 8].copy_from_slice(&value.to_le_bytes());
    }
    record
}

fn decode_record(chunk: &[u8]) -> Result<(String, Vec<f64>), RuntimeError> {
    let key_end = chunk[..CHECKPOINT_KEY_BYTES]
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(CHECKPOINT_KEY_BYTES);
    let key = std::str::from_utf8(&chunk[..key_end])
        .map_err(|error| RuntimeError::CheckpointCorrupt(format!("non-UTF-8 key: {error}")))?
        .to_string();
    let count = u32::from_le_bytes(
        chunk[CHECKPOINT_KEY_BYTES..CHECKPOINT_KEY_BYTES + 4]
            .try_into()
            .expect("fixed-width count field"),
    ) as usize;
    if count > CHECKPOINT_MAX_VALUES {
        return Err(RuntimeError::CheckpointCorrupt(format!(
            "record '{key}' declares {count} values (max {CHECKPOINT_MAX_VALUES})"
        )));
    }
    let mut values = Vec::with_capacity(count);
    for index in 0..count {
        let start = CHECKPOINT_KEY_BYTES + 4 + index * 8;
        values.push(f64::from_le_bytes(
            chunk[start..start + 8]
                .try_into()
                .expect("fixed-width value field"),
        ));
    }
    Ok((key, values))
}
