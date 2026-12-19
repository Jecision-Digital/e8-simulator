#![cfg(feature = "blind-eval")]
//! sim-oracle 盲測模組：僅在 blind-eval feature 開啟時編譯。
//!
//! 本模組只放介面型別與 trait；真實盲測數值絕不隨原始碼入庫，
//! CI 僅以 `MOCK_SYNTHETIC_ONLY` 合成假表驗證評分介面。

use sim_core::traits::OracleReport;
use sim_core::units::{Dimensionless, ElectronVolt, Years};

/// 編譯期煙霧常數：本模組確實隨 blind-eval feature 一同被編譯。
pub const BLIND_FEATURE_ENABLED: bool = true;

/// 盲測組物理預測（JUNO / DUNE / Hyper-K / `sum_m_nu[eV]` / 視界 gamma_J）
#[derive(Debug, Clone, Copy)]
pub struct BlindPredictions {
    pub juno_sin2_theta12: Dimensionless,
    pub dune_delta_cp_rad: Dimensionless,
    pub hyper_k_tau_p: Years,
    pub sum_m_nu: ElectronVolt,
    pub horizon_gamma_j: Dimensionless,
}

/// 盲測保險箱介面（僅供 sim-cli 於搜尋凍結後進行最終盲測審計）
pub trait BlindHoldoutVault: Send + Sync {
    fn audit_blind_predictions(&self, preds: &BlindPredictions) -> OracleReport;
}

#[cfg(test)]
mod tests {
    //! **MOCK_SYNTHETIC_ONLY**：本模組所有數值皆為合成假資料，絕非任何真實實驗盲測值；
    //! 合成假保險箱只驗證介面契約與單位型別，不做任何物理評分。

    use super::{BlindHoldoutVault, BlindPredictions, BLIND_FEATURE_ENABLED};
    use sim_core::records::Verdict;
    use sim_core::traits::OracleReport;
    use sim_core::units::{Dimensionless, ElectronVolt, Years};

    /// MOCK_SYNTHETIC_ONLY：合成假預測（數值僅供介面煙霧測試，與真實實驗無關）。
    fn mock_synthetic_only_predictions() -> BlindPredictions {
        BlindPredictions {
            juno_sin2_theta12: Dimensionless(0.111_222),
            dune_delta_cp_rad: Dimensionless(1.234),
            hyper_k_tau_p: Years(4.5e34),
            sum_m_nu: ElectronVolt(0.05),
            horizon_gamma_j: Dimensionless(2.0),
        }
    }

    /// MOCK_SYNTHETIC_ONLY：合成假盲測保險箱（不評分真實物理，只回報固定假評分）。
    struct MockSyntheticOnlyVault {
        verdict: Verdict,
        max_norm_residual: f64,
        total_chi2: f64,
    }

    impl MockSyntheticOnlyVault {
        /// MOCK_SYNTHETIC_ONLY：固定假評分樣本。
        fn mock_synthetic_only() -> Self {
            Self {
                verdict: Verdict::Pass,
                max_norm_residual: 0.0,
                total_chi2: 0.0,
            }
        }
    }

    impl BlindHoldoutVault for MockSyntheticOnlyVault {
        fn audit_blind_predictions(&self, preds: &BlindPredictions) -> OracleReport {
            // MOCK_SYNTHETIC_ONLY：僅以「輸入是否全為有限值」作為佔位判準，
            // 不實作任何真實盲測評分邏輯（該邏輯屬 E8SIM-5）。
            let finite = preds.juno_sin2_theta12.0.is_finite()
                && preds.dune_delta_cp_rad.0.is_finite()
                && preds.hyper_k_tau_p.0.is_finite()
                && preds.sum_m_nu.0.is_finite()
                && preds.horizon_gamma_j.0.is_finite();
            OracleReport {
                verdict: if finite {
                    self.verdict
                } else {
                    Verdict::NumericalSanityFail
                },
                max_norm_residual: self.max_norm_residual,
                total_chi2: self.total_chi2,
            }
        }
    }

    fn assert_electron_volt(_value: ElectronVolt) {}
    fn assert_years(_value: Years) {}
    fn assert_dimensionless(_value: Dimensionless) {}

    #[test]
    fn blind_feature_module_is_active() {
        let enabled: bool = BLIND_FEATURE_ENABLED;
        assert!(enabled);
    }

    #[test]
    fn mock_synthetic_only_predictions_use_distinct_units() {
        let preds = mock_synthetic_only_predictions();
        assert_dimensionless(preds.juno_sin2_theta12);
        assert_dimensionless(preds.dune_delta_cp_rad);
        assert_dimensionless(preds.horizon_gamma_j);
        assert_years(preds.hyper_k_tau_p);
        assert_electron_volt(preds.sum_m_nu);

        // sum_m_nu 以 eV 表達：0.05 eV = 5.0e-11 GeV（編譯期不可與 GeV 互換）。
        assert_eq!(preds.sum_m_nu, ElectronVolt(0.05));
        let sum_m_nu_gev = preds.sum_m_nu.0 * 1.0e-9;
        assert!(sum_m_nu_gev > 0.0 && sum_m_nu_gev < 1.0e-9);
    }

    #[test]
    fn mock_synthetic_only_vault_returns_synthetic_report() {
        let vault = MockSyntheticOnlyVault::mock_synthetic_only();
        let report = vault.audit_blind_predictions(&mock_synthetic_only_predictions());
        assert_eq!(report.verdict, Verdict::Pass);
        assert_eq!(report.max_norm_residual, 0.0);
        assert_eq!(report.total_chi2, 0.0);
    }

    #[test]
    fn mock_synthetic_only_vault_flags_non_finite_predictions() {
        let vault = MockSyntheticOnlyVault::mock_synthetic_only();
        let mut preds = mock_synthetic_only_predictions();
        preds.sum_m_nu = ElectronVolt(f64::NAN);
        let report = vault.audit_blind_predictions(&preds);
        assert_eq!(report.verdict, Verdict::NumericalSanityFail);
    }
}
