//! 相圖二進位落盤紀錄（.e8bin 定長 104-byte DOD 佈局）。

use crate::units::CandidateId;

/// 四階段早停剪枝漏斗階段
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EvalStage {
    Stage0Topo = 0,
    Stage1Fast = 1,
    Stage2Spectrum = 2,
    Stage3StrongField = 3,
}

/// 裁判裁決
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Verdict {
    Pass = 0,
    Pruned = 1,
    HardFail = 2,
    /// 數值閘門未過（代表程式碼 Bug 或幾何退化，絕不與物理排除混為一談）
    NumericalSanityFail = 3,
}

/// 固定佈局 DOD 相圖紀錄（供 .e8bin 零依賴分塊序列化，每筆嚴格 104 bytes）
///
/// **嚴格缺值契約（Sentinel Rule）**：
/// 任何因早停剪枝而「尚未評估」之物理觀測量欄位，一律必須填入 `f64::NAN`（嚴禁填 `0.0`），
/// 確保下游 Python `numpy.memmap` 繪圖與統計不會將被剪枝點誤判為 `c_em_sq == 0.0` 等物理值。
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct CandidateRecord {
    pub id: u64,                // 8
    pub stage_reached: u8,      // 1
    pub verdict: u8,            // 1
    pub window_kind: u8,        // 1
    pub _pad: [u8; 5],          // 5  (header = 16)
    pub w0: f64,                // 8
    pub sigma_w: f64,           // 8
    pub kappa_perp: f64,        // 8
    pub a_tau: f64,             // 8  (補齊時間鏈旋鈕，確保相圖輸入座標無損還原)
    pub dsi_amp: f64,           // 8  (ln(phi)-DSI 振幅；未評填 NaN)
    pub m_gamma: f64,           // 8  (光子質量數值閘門殘差；未評填 NaN)
    pub c_em_sq: f64,           // 8  (Z_B / Z_E；未評填 NaN)
    pub z_harm: f64,            // 8  (內空間諧振塔配分和；未評填 NaN)
    pub max_norm_residual: f64, // 8  (訓練組物理觀測量最大正規化殘差；未評填 NaN)
    pub total_chi2: f64,        // 8  (訓練組物理卡方和，絕不含數值閘門；未評填 NaN)
    pub voronoi_div_err: f64,   // 8  (DEC 散度數值閘門誤差；未評填 NaN)
} // Total = 16 + 11 * 8 = 104 bytes exact

impl CandidateRecord {
    pub const BYTE_SIZE: usize = 104;

    /// 建立預設全觀測量為 `f64::NAN` 的初始紀錄，杜絕早停欄位誤填 0.0
    ///
    /// 參數個數依 ARCHITECTURE v1.2.1 合約固定（對齊 .e8bin 標頭與旋鈕欄位），故顯式允許 clippy。
    #[allow(clippy::too_many_arguments)]
    pub fn new_unevaluated(
        id: CandidateId,
        stage_reached: EvalStage,
        verdict: Verdict,
        window_kind: u8,
        w0: f64,
        sigma_w: f64,
        kappa_perp: f64,
        a_tau: f64,
    ) -> Self {
        Self {
            id: id.0,
            stage_reached: stage_reached as u8,
            verdict: verdict as u8,
            window_kind,
            _pad: [0u8; 5],
            w0,
            sigma_w,
            kappa_perp,
            a_tau,
            dsi_amp: f64::NAN,
            m_gamma: f64::NAN,
            c_em_sq: f64::NAN,
            z_harm: f64::NAN,
            max_norm_residual: f64::NAN,
            total_chi2: f64::NAN,
            voronoi_div_err: f64::NAN,
        }
    }

    /// 確定性 Little-Endian 編碼（零外部依賴，跨平台位元一致）
    pub fn to_le_bytes(&self) -> [u8; Self::BYTE_SIZE] {
        let mut buf = [0u8; Self::BYTE_SIZE];
        buf[0..8].copy_from_slice(&self.id.to_le_bytes());
        buf[8] = self.stage_reached;
        buf[9] = self.verdict;
        buf[10] = self.window_kind;
        buf[11..16].copy_from_slice(&self._pad);
        let floats = [
            self.w0,
            self.sigma_w,
            self.kappa_perp,
            self.a_tau,
            self.dsi_amp,
            self.m_gamma,
            self.c_em_sq,
            self.z_harm,
            self.max_norm_residual,
            self.total_chi2,
            self.voronoi_div_err,
        ];
        for (i, &val) in floats.iter().enumerate() {
            let start = 16 + i * 8;
            buf[start..start + 8].copy_from_slice(&val.to_le_bytes());
        }
        buf
    }

    pub fn from_le_bytes(buf: &[u8; Self::BYTE_SIZE]) -> Self {
        let read_f64 = |idx: usize| -> f64 {
            let start = 16 + idx * 8;
            let mut arr = [0u8; 8];
            arr.copy_from_slice(&buf[start..start + 8]);
            f64::from_le_bytes(arr)
        };
        let mut id_arr = [0u8; 8];
        id_arr.copy_from_slice(&buf[0..8]);
        let mut pad = [0u8; 5];
        pad.copy_from_slice(&buf[11..16]);
        Self {
            id: u64::from_le_bytes(id_arr),
            stage_reached: buf[8],
            verdict: buf[9],
            window_kind: buf[10],
            _pad: pad,
            w0: read_f64(0),
            sigma_w: read_f64(1),
            kappa_perp: read_f64(2),
            a_tau: read_f64(3),
            dsi_amp: read_f64(4),
            m_gamma: read_f64(5),
            c_em_sq: read_f64(6),
            z_harm: read_f64(7),
            max_norm_residual: read_f64(8),
            total_chi2: read_f64(9),
            voronoi_div_err: read_f64(10),
        }
    }

    pub fn candidate_id(&self) -> CandidateId {
        CandidateId(self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::{CandidateRecord, EvalStage, Verdict};
    use crate::units::CandidateId;
    use std::mem::size_of;

    /// 一般值樣本（非 NaN）供往返位元比對使用。
    fn evaluated_sample() -> CandidateRecord {
        let mut record = CandidateRecord::new_unevaluated(
            CandidateId(0xDEAD_BEEF_CAFE_F00D),
            EvalStage::Stage2Spectrum,
            Verdict::Pass,
            2,
            0.80,
            0.25,
            1.5,
            1.2591,
        );
        record.dsi_amp = 0.031_25;
        record.m_gamma = 4.5e-13;
        record.c_em_sq = 1.000_000_2;
        record.z_harm = 43.36;
        record.max_norm_residual = 0.5;
        record.total_chi2 = 2.25;
        record.voronoi_div_err = 1.0e-15;
        record
    }

    #[test]
    fn record_is_exactly_104_bytes() {
        assert_eq!(CandidateRecord::BYTE_SIZE, 104);
        assert_eq!(size_of::<CandidateRecord>(), 104);
    }

    #[test]
    fn new_unevaluated_marks_every_observable_nan() {
        let record = CandidateRecord::new_unevaluated(
            CandidateId(7),
            EvalStage::Stage0Topo,
            Verdict::Pruned,
            1,
            0.80,
            0.0,
            0.0,
            1.2591,
        );
        assert_eq!(record.id, 7);
        assert_eq!(record.candidate_id(), CandidateId(7));
        assert_eq!(record.stage_reached, EvalStage::Stage0Topo as u8);
        assert_eq!(record.verdict, Verdict::Pruned as u8);
        assert_eq!(record.window_kind, 1);

        assert!(record.dsi_amp.is_nan());
        assert!(record.m_gamma.is_nan());
        assert!(record.c_em_sq.is_nan());
        assert!(record.z_harm.is_nan());
        assert!(record.max_norm_residual.is_nan());
        assert!(record.total_chi2.is_nan());
        assert!(record.voronoi_div_err.is_nan());

        // 已評估之旋鈕不可被 Sentinel Rule 波及。
        assert_eq!(record.w0, 0.80);
        assert_eq!(record.sigma_w, 0.0);
        assert_eq!(record.kappa_perp, 0.0);
        assert_eq!(record.a_tau, 1.2591);
        assert_eq!(record._pad, [0u8; 5]);
    }

    #[test]
    fn le_bytes_round_trip_is_bitwise_identical_for_general_values() {
        let mut record = evaluated_sample();
        record._pad = [0xDE, 0xAD, 0xBE, 0xEF, 0x5A];

        let bytes = record.to_le_bytes();
        assert_eq!(&bytes[11..16], &[0xDE, 0xAD, 0xBE, 0xEF, 0x5A]);

        let decoded = CandidateRecord::from_le_bytes(&bytes);
        assert_eq!(decoded.id, record.id);
        assert_eq!(decoded.stage_reached, record.stage_reached);
        assert_eq!(decoded.verdict, record.verdict);
        assert_eq!(decoded.window_kind, record.window_kind);
        assert_eq!(decoded._pad, record._pad);

        let pairs = [
            ("w0", decoded.w0, record.w0),
            ("sigma_w", decoded.sigma_w, record.sigma_w),
            ("kappa_perp", decoded.kappa_perp, record.kappa_perp),
            ("a_tau", decoded.a_tau, record.a_tau),
            ("dsi_amp", decoded.dsi_amp, record.dsi_amp),
            ("m_gamma", decoded.m_gamma, record.m_gamma),
            ("c_em_sq", decoded.c_em_sq, record.c_em_sq),
            ("z_harm", decoded.z_harm, record.z_harm),
            (
                "max_norm_residual",
                decoded.max_norm_residual,
                record.max_norm_residual,
            ),
            ("total_chi2", decoded.total_chi2, record.total_chi2),
            (
                "voronoi_div_err",
                decoded.voronoi_div_err,
                record.voronoi_div_err,
            ),
        ];
        for (name, left, right) in pairs {
            assert_eq!(left.to_bits(), right.to_bits(), "field {name} lost bits");
        }
    }

    #[test]
    fn le_bytes_round_trip_preserves_nan_sentinels() {
        let record = CandidateRecord::new_unevaluated(
            CandidateId(11),
            EvalStage::Stage1Fast,
            Verdict::Pruned,
            3,
            1.25,
            0.30,
            0.0,
            1.2591,
        );
        let bytes = record.to_le_bytes();
        let decoded = CandidateRecord::from_le_bytes(&bytes);
        assert!(decoded.dsi_amp.is_nan());
        assert!(decoded.m_gamma.is_nan());
        assert!(decoded.c_em_sq.is_nan());
        assert!(decoded.z_harm.is_nan());
        assert!(decoded.max_norm_residual.is_nan());
        assert!(decoded.total_chi2.is_nan());
        assert!(decoded.voronoi_div_err.is_nan());
        // NaN 回寫後位元樣式不可被正規化。
        assert_eq!(decoded.w0.to_bits(), record.w0.to_bits());
    }

    #[test]
    fn from_le_bytes_restores_pad_verbatim_instead_of_zeroing_it() {
        let mut bytes = evaluated_sample().to_le_bytes();
        bytes[11..16].copy_from_slice(&[1, 2, 3, 4, 5]);
        let decoded = CandidateRecord::from_le_bytes(&bytes);
        assert_eq!(decoded._pad, [1, 2, 3, 4, 5]);
    }
}
