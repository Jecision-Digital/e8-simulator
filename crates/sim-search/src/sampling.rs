//! E8SIM-10A：零外部依賴的確定性低差異取樣（Halton，質數底 2/3/5）。
//!
//! 目的：讓每個 `sim_core::units::CandidateId` 對應唯一、同機逐位元可重現的
//! `sim_core::params::GeomKnobVector`，供 Stage 1 幾何 DSI 掃描批次使用。
//! 序列本身為純算術（radical inverse），不引入任何隨機數、平台時鐘或外部 crate，
//! 因此同一 CandidateId 在任何執行緒數、任何執行順序下都得到相同旋鈕。
//!
//! 掃描盒的所有範圍（w0 / sigma_w / kappa_perp / window_kind / r_par_cut / a_tau）
//! 必須完整寫入 .e8bin 同目錄的 .e8meta.json（見 `sim_search::io::DsiMeta`），
//! 嚴禁只留程式碼預設值而讓產物無法追溯。

use sim_core::params::{GeomKnobVector, WindowKind};
use sim_core::units::CandidateId;

/// Halton 序列第 `index` 項（`index >= 1`）在給定質數底下的 radical inverse。
///
/// 回傳值域為 `[0, 1)`；`index == 0` 回傳 `0.0`（0 不是合法序列項，僅作防禦）。
pub fn halton(index: u64, base: u32) -> f64 {
    debug_assert!(base >= 2, "Halton base must be prime >= 2");
    let mut i = index;
    let mut f = 1.0 / base as f64;
    let mut r = 0.0;
    while i > 0 {
        r += f * (i % base as u64) as f64;
        i /= base as u64;
        f /= base as f64;
    }
    r
}

/// 三維 Halton 點（質數底 2/3/5），`index` 從 1 起算，值域 `(0, 1)^3`。
pub fn halton3(index: u64) -> [f64; 3] {
    let i = index.max(1);
    [halton(i, 2), halton(i, 3), halton(i, 5)]
}

/// 將 `unit in [0, 1]` 線性映射到 `[lo, hi]`。
pub fn lerp_range(range: (f64, f64), unit: f64) -> f64 {
    range.0 + (range.1 - range.0) * unit
}

/// 幾何旋鈕掃描盒：E8SIM-10A Stage 1 掃描的參數範圍宣告。
///
/// 每個欄位都是 `.e8meta.json` 的強制揭露項；改動任何範圍都必須同步更新
/// 掃描產物，否則無法重建同一批候選。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeomScanBox {
    /// w0 掃描範圍（Paper 6 健康區間；> 1.0 會使頂點數膨脹）。
    pub w0: (f64, f64),
    /// sigma_w 掃描範圍（僅 SmoothGaussian 使用；必須 <= SMOOTH_GAUSSIAN_MAX_SIGMA）。
    pub sigma_w: (f64, f64),
    /// kappa_perp 掃描範圍（C-1 / C-2 內空間諧振塔曲率）。
    pub kappa_perp: (f64, f64),
    /// window_kind 掃描集合（依 CandidateId 循環指派，順序固定）。
    pub window_kinds: [WindowKind; 4],
    /// 離散時間鏈間距（正典 A_TAU_STAR_D6）。
    pub a_tau: f64,
    /// 平行空間截斷半徑（正典 D6 腔體 7.50；決定掃描成本）。
    pub r_par_cut: f64,
}

impl GeomScanBox {
    /// 正典掃描盒（TA 防雷指引）：w0 in [0.65, 0.95]、sigma_w in [0, 0.30]、
    /// kappa_perp in [0, 2.0]、四種視窗全掃、r_par_cut = 7.50（正典 D6 腔體）。
    pub const fn canonical() -> Self {
        Self {
            w0: (0.65, 0.95),
            sigma_w: (0.0, 0.30),
            kappa_perp: (0.0, 2.0),
            window_kinds: [
                WindowKind::HardStep,
                WindowKind::SmoothCos2,
                WindowKind::SmoothCos4,
                WindowKind::SmoothGaussian,
            ],
            a_tau: 1.2591,
            r_par_cut: 7.50,
        }
    }

    /// 小腔體快速掃描盒（r_par_cut = 5.00，r_int = 2.00；供單元測試與粗篩）。
    pub const fn fast() -> Self {
        Self {
            r_par_cut: 5.00,
            ..Self::canonical()
        }
    }

    /// 固定視窗形態的掃描盒（黃金校準用；其餘範圍維持正典）。
    pub const fn with_single_window(mut self, kind: WindowKind) -> Self {
        self.window_kinds = [kind; 4];
        self
    }

    /// 依 CandidateId 產生唯一且逐位元可重現的幾何旋鈕。
    ///
    /// 映射（固定順序，不得重排）：
    /// - `u = halton3(id + 1)`（質數底 2/3/5）
    /// - `w0 = lerp(w0.0, w0.1, u[0])`
    /// - `sigma_w = lerp(sigma_w.0, sigma_w.1, u[1])`
    /// - `kappa_perp = lerp(kappa_perp.0, kappa_perp.1, u[2])`
    /// - `window_kind = window_kinds[id % 4]`
    /// - `a_tau`、`r_par_cut` 取掃描盒固定值
    pub fn candidate(&self, id: CandidateId) -> GeomKnobVector {
        let u = halton3(id.0 + 1);
        GeomKnobVector {
            w0: lerp_range(self.w0, u[0]),
            sigma_w: lerp_range(self.sigma_w, u[1]),
            kappa_perp: lerp_range(self.kappa_perp, u[2]),
            window_kind: self.window_kinds[(id.0 % 4) as usize],
            a_tau: self.a_tau,
            r_par_cut: self.r_par_cut,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{halton, halton3, GeomScanBox};
    use sim_core::units::CandidateId;

    #[test]
    fn halton_radical_inverse_matches_known_values() {
        assert_eq!(halton(1, 2), 0.5);
        assert_eq!(halton(2, 2), 0.25);
        assert_eq!(halton(3, 2), 0.75);
        assert_eq!(halton(1, 3), 1.0 / 3.0);
        assert_eq!(halton(2, 3), 2.0 / 3.0);
        assert_eq!(halton(1, 5), 0.2);
        assert_eq!(halton(0, 2), 0.0);
        for i in 1..=64 {
            let p = halton3(i);
            for v in p {
                assert!(v > 0.0 && v < 1.0, "halton3 out of (0,1): {v}");
            }
        }
    }

    #[test]
    fn candidate_generation_is_deterministic_and_unique() {
        let scan = GeomScanBox::canonical();
        let first: Vec<_> = (0..32).map(|id| scan.candidate(CandidateId(id))).collect();
        let second: Vec<_> = (0..32).map(|id| scan.candidate(CandidateId(id))).collect();
        assert_eq!(first, second);
        for id in 0..32u64 {
            assert_eq!(first[id as usize].window_kind as u8, (id % 4) as u8);
            let k = first[id as usize];
            assert!(k.w0 >= 0.65 && k.w0 < 0.95);
            assert!(k.sigma_w > 0.0 && k.sigma_w < 0.30);
            assert!(k.kappa_perp >= 0.0 && k.kappa_perp < 2.0);
            assert_eq!(k.r_par_cut, 7.50);
        }
        // 不同 CandidateId 不共用同一旋鈕（Halton 序列無重複前 32 項）。
        for i in 0..32usize {
            for j in (i + 1)..32usize {
                assert_ne!(first[i], first[j], "duplicate knobs at {i}/{j}");
            }
        }
    }
}
