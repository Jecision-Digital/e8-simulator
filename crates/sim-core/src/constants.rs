//! 物理常數分區表：
//! - `ssot_papers`: 嚴格對應已封卷六部曲（Papers 2–6，絕對隔離 Paper 1；Paper 5 鎖定 v2.0.1 / 24791749）。
//! - `phase14_targets`: Phase 14 探索假說目標（非已封卷論文主張，僅供 C-1 / C-2 實驗比對）。

pub mod ssot_papers {
    use crate::units::{Dimensionless, GeV, PlanckLen, Years};

    /// 黃金比例 phi = (1 + sqrt(5)) / 2
    pub const PHI: f64 = 1.618_033_988_749_895;

    /// 正典 D6 -> H3 球形視窗半徑（2 * w0 = 1.600 < phi；Paper 2/3B/5/6）
    pub const CANONICAL_W0: f64 = 0.80;

    /// D6 糾纏面積律係數（Paper 3B；SD = 0.00092）
    pub const ALPHA_E8_D6: Dimensionless = Dimensionless(0.026_94);
    pub const ALPHA_E8_D6_SD: Dimensionless = Dimensionless(0.000_92);

    /// 純 SM（N_eff = 118）無量綱格距比 kappa_SM = a_eff / ell_P（Paper 3B）
    pub const KAPPA_SM: Dimensionless = Dimensionless(3.566);
    pub const M_LAT_D6: GeV = GeV(3.424e18);

    /// PS-3（N_eff = 272）格距比與截斷能標（Paper 4 v1.0.0）
    pub const KAPPA_PS3: Dimensionless = Dimensionless(5.414);
    pub const M_LAT_UV: GeV = GeV(2.255e18);

    /// 色散與離散時間基準（Paper 3A / Paper 5 v2.0.1 / Paper 6）
    pub const ETA2_SCALAR_D6: f64 = -0.0517;
    pub const ETA2_SPIN2_D6: f64 = -0.0815;
    pub const A_TAU_STAR_D6: f64 = 1.2591;

    /// PS-3 兩圈大統一與質子衰變基準（Paper 4 v1.0.0 P4-T1/T2/T5 精確值）
    pub const M_PS: GeV = GeV(1.112e11);
    pub const M_GUT: GeV = GeV(9.394e15);
    pub const ALPHA_GUT_INV: Dimensionless = Dimensionless(41.406);
    pub const AOKI_2017_W0_GEV2: f64 = -0.131;
    pub const SUPER_K_TAU_P_LOWER: Years = Years(2.4e34);
    pub const HYPER_K_TAU_P_TARGET: Years = Years(1.3e35);

    /// PSI/ILL 平滑雙牆下界（Paper 4 §6）
    pub const PSI_ILL_SMOOTH_WALL_LOWER: PlanckLen = PlanckLen(80.9);

    /// NuFIT 6.0 / GR1-TM2 基準（arXiv:2410.05380；Paper 4 v1.0.0）
    pub const GR1_TM2_S12_SQ: Dimensionless = Dimensionless(0.282_654);
}

pub mod phase14_targets {
    //! Phase 14 探索性反推目標（來自封卷後諧振塔反推筆記，嚴禁誤標為已封卷論文 SSOT）。
    use crate::units::{Dimensionless, PlanckLen};

    /// 諧振頻率塔配分和目標 Z_harm(Lambda) ≈ 43.36（C-2 實驗假說目標）
    pub const Z_HARM_TARGET: Dimensionless = Dimensionless(43.36);

    /// 由 Z_harm 反推之內空間尺度目標 R_perp ≈ 83 ell_P（C-2 實驗假說目標）
    pub const R_PERP_HARMONIC_TARGET: PlanckLen = PlanckLen(83.0);
}

#[cfg(test)]
mod tests {
    use super::{phase14_targets, ssot_papers};

    #[test]
    fn canonical_window_diameter_stays_below_phi() {
        let diameter = 2.0 * ssot_papers::CANONICAL_W0;
        assert!(diameter < ssot_papers::PHI);
    }

    #[test]
    fn ssot_paper_constants_are_locked_to_frozen_values() {
        assert_eq!(ssot_papers::M_PS.0, 1.112e11);
        assert_eq!(ssot_papers::M_GUT.0, 9.394e15);
        assert_eq!(ssot_papers::ALPHA_GUT_INV.0, 41.406);
        assert_eq!(ssot_papers::SUPER_K_TAU_P_LOWER.0, 2.4e34);
        assert_eq!(ssot_papers::HYPER_K_TAU_P_TARGET.0, 1.3e35);
        assert_eq!(ssot_papers::PSI_ILL_SMOOTH_WALL_LOWER.0, 80.9);
        assert_eq!(ssot_papers::GR1_TM2_S12_SQ.0, 0.282_654);
        assert_eq!(ssot_papers::ALPHA_E8_D6.0, 0.026_94);
        assert_eq!(ssot_papers::ALPHA_E8_D6_SD.0, 0.000_92);
        assert_eq!(ssot_papers::A_TAU_STAR_D6, 1.2591);
        assert_eq!(ssot_papers::CANONICAL_W0, 0.80);
    }

    #[test]
    fn phase14_hypothesis_targets_live_only_in_their_own_module() {
        assert_eq!(phase14_targets::Z_HARM_TARGET.0, 43.36);
        assert_eq!(phase14_targets::R_PERP_HARMONIC_TARGET.0, 83.0);
    }
}
