//! 去重與檢查點脈絡：EffectiveScheme／OperatorDedupKey／checkpoint_context。

use super::*;

/// Super-K 質子壽命單邊下界（yr）；低於此值直接 HardFail，高於零懲罰。
pub const SUPER_K_TAU_P_LOWER_BOUND_YEARS: f64 = 2.4e34;

/// G3 規範協變量測的 stage0a 固定種子。
pub const STAGE0A_GAUGE_SEED: u64 = 0x0A11_CE55_1234_5678;

/// G5 純規範二階變分量測的 stage0a 固定種子。
pub const STAGE0A_G5_SEED: u64 = 0x5EED_0A5A_0000_0002;

/// 批次寫入 sink 的固定 chunk 大小（確定性歸約後整塊落盤）。
pub const BATCH_WRITE_CHUNK: usize = 1024;
// ---------------------------------------------------------------------------
// E8SIM-11：執行期護欄接線（分池／去重／進度／預算／檢查點）
// ---------------------------------------------------------------------------
//
// 本節只做「排程與可觀測性」：不改變任何物理公式、取樣參數或精度。
// 三個靈魂契約：
// 1. Stage 1 只換執行器（geom 池），每個候選仍是單一序列計算，逐位元不變；
// 2. G5／Caliper 走 dense 池（併發上限 2）＋精確去重鍵（HardStep 正規化）；
// 3. 任何 > 10 s 階段都有 start／done+ETA／end，且可依 .e8ckpt 續跑。

/// 加權方案的有效去重身份（E8SIM-11 去重鍵正規化）。
///
/// 物理事實（E8SIM-8B／8C 逐位元鎖）：`WindowKind::HardStep`（W_u ≡ 1）時，
/// 方案 B（任意 κ）與方案 A 組裝出的 H_W 逐位元相同；`SchemeB` 且
/// `kappa_perp == 0.0` 亦同。三者一律正規化為 `Unweighted`。
///
/// 未正規化的平滑窗仍保留方案身份：方案 A（共形加權）與方案 B（κ > 0 勢牆）
/// 組裝出的算子不同，不得互相合併。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EffectiveScheme {
    /// HardStep 或 SchemeB κ=0：與未加權組裝逐位元相同。
    Unweighted,
    /// 方案 A（平滑窗共形加權；與未加權組裝不同）。
    SchemeA,
    /// 方案 B 且 κ > 0（帶內空間束縛勢牆）。
    SchemeB,
}

impl EffectiveScheme {
    /// 穩定字串（檢查點鍵與報表用）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unweighted => "unweighted",
            Self::SchemeA => "scheme_a",
            Self::SchemeB => "scheme_b",
        }
    }
}

/// 精確算子去重鍵：`(window_kind, w0 bits, sigma_w bits, effective_scheme,
/// effective_kappa bits)`（DoR §2.4；禁止估算相似）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OperatorDedupKey {
    /// 視窗形態 discriminant（`WindowKind as u8`）。
    pub window_kind: u8,
    /// `w0` 的 IEEE-754 位元。
    pub w0_bits: u64,
    /// `sigma_w` 的 IEEE-754 位元。
    pub sigma_w_bits: u64,
    /// 正規化後的有效加權方案。
    pub effective_scheme: EffectiveScheme,
    /// 正規化後的有效 `kappa_perp` 位元（Unweighted／SchemeA 恆為 +0.0）。
    pub effective_kappa_bits: u64,
    /// 離散時間鏈間距 `a_tau` 的 IEEE-754 位元（算子數值的一部分）。
    pub a_tau_bits: u64,
    /// 平行截斷半徑 `r_par_cut` 的 IEEE-754 位元（幾何／算子數值的一部分）。
    pub r_par_cut_bits: u64,
}

impl OperatorDedupKey {
    /// 由候選旋鈕、方案與 κ 建立正規化去重鍵（唯一計算點）。
    pub fn for_point(knobs: &GeomKnobVector, scheme: SchemeKind, kappa_perp: f64) -> Self {
        let hardstep = knobs.window_kind == WindowKind::HardStep;
        let unweighted = hardstep || (scheme == SchemeKind::SchemeB && kappa_perp == 0.0);
        let (effective_scheme, effective_kappa) = if unweighted {
            (EffectiveScheme::Unweighted, 0.0)
        } else {
            match scheme {
                SchemeKind::SchemeA => (EffectiveScheme::SchemeA, 0.0),
                SchemeKind::SchemeB => (EffectiveScheme::SchemeB, kappa_perp),
            }
        };
        Self {
            window_kind: knobs.window_kind as u8,
            w0_bits: knobs.w0.to_bits(),
            sigma_w_bits: knobs.sigma_w.to_bits(),
            effective_scheme,
            effective_kappa_bits: effective_kappa.to_bits(),
            a_tau_bits: knobs.a_tau.to_bits(),
            r_par_cut_bits: knobs.r_par_cut.to_bits(),
        }
    }

    /// `.e8ckpt` 項鍵（固定 stage 前綴 + 全部精確位元；長度 < 128 bytes）。
    pub fn checkpoint_key(&self, stage: &str) -> String {
        format!(
            "{stage}|{}|{:016x}|{:016x}|{}|{:016x}|{:016x}|{:016x}",
            self.window_kind,
            self.w0_bits,
            self.sigma_w_bits,
            self.effective_scheme.as_str(),
            self.effective_kappa_bits,
            self.a_tau_bits,
            self.r_par_cut_bits
        )
    }

    /// 帶「規格情境指紋」的檢查點鍵。
    ///
    /// 去重鍵本身只描述算子（同一次執行內物理常數固定）；跨次 `--resume`
    /// 時 `r_par_cut／a_tau／lambda／r_win／n_half／seed` 等規格若被改動，
    /// 同一個算子鍵可能對應不同數值。因此檢查點鍵額外混入
    /// `checkpoint_context` 的 64-bit 指紋，確保不同規格不會互相重放。
    pub fn checkpoint_key_scoped(&self, stage: &str, context: u64) -> String {
        format!(
            "{stage}|{context:016x}|{}|{:016x}|{:016x}|{}|{:016x}|{:016x}|{:016x}",
            self.window_kind,
            self.w0_bits,
            self.sigma_w_bits,
            self.effective_scheme.as_str(),
            self.effective_kappa_bits,
            self.a_tau_bits,
            self.r_par_cut_bits
        )
    }
}

/// 檢查點情境版本（本模組語意改動時遞增，避免舊 `.e8ckpt` 被誤重放）。
///
/// v2（E8SIM-12 D7 裁決 a）：情境指紋追加 backend（GEMM／全譜求解器）指紋；
/// 既有 v1 的 `.e8ckpt` 因此失效一次（可接受，`.e8ckpt` 不進 repo）。
pub const CHECKPOINT_CONTEXT_VERSION: u64 = 2;

/// E8SIM-12（D7 裁決 a）：把 GEMM／全譜求解器模式壓成 64-bit FNV-1a 指紋。
///
/// 跨次 `--resume` 若切換後端（zheevd_ ↔ zheevr$NEWLAPACK、PureRust ↔ Accelerate
/// GEMM），舊 `.e8ckpt` 的鍵不會命中，必須重算；避免新舊後端數值被混寫。
pub fn backend_context_fingerprint(backend: &C1EigenBackend) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut feed = |byte: u8| {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for byte in format!(
        "gemm={};solver={};mode={}",
        backend.gemm_descriptor().name,
        backend.descriptor().name,
        backend.solver_mode().as_str()
    )
    .bytes()
    {
        feed(byte);
    }
    hash
}

/// 把決定算子／量測數值的規格參數壓成 64-bit FNV-1a 指紋（跨次續跑隔離用）。
pub fn checkpoint_context(components: &[u64]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut feed = |value: u64| {
        for byte in value.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    feed(CHECKPOINT_CONTEXT_VERSION);
    for &component in components {
        feed(component);
    }
    hash
}
