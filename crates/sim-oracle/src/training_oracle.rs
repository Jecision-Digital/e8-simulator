//! Training-set oracle: strict separation of the numerical sanity gate from the
//! physical experimental chi^2.
//!
//! Contract (E8SIM-5):
//! - \`evaluate_training\` checks \`NumericalSanityGate::stage1_passed()\` first.
//!   If it fails, the report is \`Verdict::NumericalSanityFail\` with
//!   \`total_chi2 = f64::NAN\` and \`max_norm_residual = f64::NAN\`; no physical
//!   observable is read and no numerical error enters the experimental chi^2.
//! - After the gate passes, only observables that are \`Some(_)\` **and** have a
//!   configured \`ObservableTarget\` contribute. \`None\` is skipped and is never
//!   treated as zero.
//! - A non-finite observable or target is a numerical failure, not a physical
//!   fail: it returns \`Verdict::NumericalSanityFail\` with NaN chi^2.
//!
//! The asymmetric pull is the referee rule of phase13 \`t2:434-441\`:
//! \`(prediction - observed)/sigma_hi\` when above, \`/sigma_lo\` when below.
//!
//! ## MISSING-OR-AMBIGUOUS (no values invented)
//! The four allowed phase13 files contain no ln(phi)-DSI amplitude target or
//! tolerance, and no training targets/sigmas for \`c_em_sq\`, \`z_harm\` or
//! \`super_k_tau_p\`. The DSI acceptance band and every observable target are
//! therefore injected by the caller. \`paper4_baseline_regression()\` exposes only
//! the two Paper-4 anchors that phase13 actually fixes (M_GUT and
//! alpha_GUT^-1 at the 0.5% regression tolerance, \`t2:1669-1675\`); these are
//! regression anchors, not experimental sigmas.

use sim_core::constants::ssot_papers::{ALPHA_GUT_INV, M_GUT};
use sim_core::records::Verdict;
use sim_core::traits::{NumericalSanityGate, OracleReport, PhysicalObservables, TrainingOracle};
use sim_core::units::Dimensionless;

/// One physical target with asymmetric 1-sigma scales.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObservableTarget {
    pub target: f64,
    pub sigma_lo: f64,
    pub sigma_hi: f64,
}

impl ObservableTarget {
    pub const fn new(target: f64, sigma_lo: f64, sigma_hi: f64) -> Self {
        Self {
            target,
            sigma_lo,
            sigma_hi,
        }
    }

    pub const fn symmetric(target: f64, sigma: f64) -> Self {
        Self::new(target, sigma, sigma)
    }

    /// Normalised residual using the phase13 asymmetric referee rule
    /// (\`t2:434-441\`).
    pub fn normalized_residual(&self, value: f64) -> f64 {
        if self.sigma_lo <= 0.0 || self.sigma_hi <= 0.0 {
            return f64::NAN;
        }
        if value >= self.target {
            (value - self.target) / self.sigma_hi
        } else {
            (value - self.target) / self.sigma_lo
        }
    }
}

/// Per-observable targets. \`None\` means "no prior configured": the observable
/// is skipped even when \`PhysicalObservables\` provides it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OracleTargets {
    pub dsi_amp: Option<ObservableTarget>,
    pub c_em_sq: Option<ObservableTarget>,
    pub z_harm: Option<ObservableTarget>,
    pub alpha_gut_inv: Option<ObservableTarget>,
    pub m_gut: Option<ObservableTarget>,
    pub super_k_tau_p: Option<ObservableTarget>,
}

impl OracleTargets {
    pub const fn none() -> Self {
        Self {
            dsi_amp: None,
            c_em_sq: None,
            z_harm: None,
            alpha_gut_inv: None,
            m_gut: None,
            super_k_tau_p: None,
        }
    }

    /// Only the two Paper-4 anchors fixed by phase13 (\`t2:1669-1675\`):
    /// \`M_GUT\` and \`alpha_GUT^-1\` with the 0.5% regression tolerance. This is a
    /// regression configuration, not an experimental chi^2 policy.
    pub fn paper4_baseline_regression() -> Self {
        Self {
            m_gut: Some(ObservableTarget::symmetric(M_GUT.0, 0.005 * M_GUT.0)),
            alpha_gut_inv: Some(ObservableTarget::symmetric(
                ALPHA_GUT_INV.0,
                0.005 * ALPHA_GUT_INV.0,
            )),
            ..Self::none()
        }
    }
}

/// Full oracle configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainingOracleConfig {
    pub targets: OracleTargets,
    /// ln(phi)-DSI acceptance band \`(centre, half_width)\`. \`None\` = no DSI prior
    /// configured, so Stage 1 cannot prune (documented neutral behaviour).
    pub dsi_acceptance_band: Option<(f64, f64)>,
    /// Policy threshold on the physical chi^2. \`f64::INFINITY\` never prunes.
    /// This is a caller policy, not a phase13 physics constant.
    pub chi2_prune_threshold: f64,
}

impl TrainingOracleConfig {
    pub const fn new(
        targets: OracleTargets,
        dsi_acceptance_band: Option<(f64, f64)>,
        chi2_prune_threshold: f64,
    ) -> Self {
        Self {
            targets,
            dsi_acceptance_band,
            chi2_prune_threshold,
        }
    }
}

/// Zone A training oracle implementation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paper4TrainingOracle {
    config: TrainingOracleConfig,
}

impl Paper4TrainingOracle {
    pub const fn new(config: TrainingOracleConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &TrainingOracleConfig {
        &self.config
    }

    fn numerical_sanity_fail() -> OracleReport {
        OracleReport {
            verdict: Verdict::NumericalSanityFail,
            max_norm_residual: f64::NAN,
            total_chi2: f64::NAN,
        }
    }

    fn accumulate(
        target: Option<ObservableTarget>,
        value: Option<f64>,
        total_chi2: &mut f64,
        max_norm_residual: &mut f64,
    ) -> bool {
        let (Some(target), Some(value)) = (target, value) else {
            return true;
        };
        if !value.is_finite() {
            return false;
        }
        let residual = target.normalized_residual(value);
        if !residual.is_finite() {
            return false;
        }
        *total_chi2 += residual * residual;
        *max_norm_residual = max_norm_residual.max(residual.abs());
        true
    }
}

impl TrainingOracle for Paper4TrainingOracle {
    fn eval_stage1_dsi(&self, dsi_amp: Dimensionless) -> Verdict {
        if !dsi_amp.0.is_finite() {
            return Verdict::NumericalSanityFail;
        }
        match self.config.dsi_acceptance_band {
            Some((centre, half_width)) if half_width.is_finite() && half_width >= 0.0 => {
                if (dsi_amp.0 - centre).abs() <= half_width {
                    Verdict::Pass
                } else {
                    Verdict::Pruned
                }
            }
            // No DSI prior configured: Stage 1 cannot prune.
            _ => Verdict::Pass,
        }
    }

    fn evaluate_training(
        &self,
        sanity: &NumericalSanityGate,
        phys: &PhysicalObservables,
    ) -> OracleReport {
        // Hard separation: the numerical gate is checked first and short-circuits
        // before any physical observable is inspected.
        if !sanity.stage1_passed() {
            return Self::numerical_sanity_fail();
        }

        let mut total_chi2 = 0.0_f64;
        let mut max_norm_residual = 0.0_f64;
        let targets = &self.config.targets;

        let checks = [
            Self::accumulate(
                targets.dsi_amp,
                phys.dsi_amp.map(|v| v.0),
                &mut total_chi2,
                &mut max_norm_residual,
            ),
            Self::accumulate(
                targets.c_em_sq,
                phys.c_em_sq.map(|v| v.0),
                &mut total_chi2,
                &mut max_norm_residual,
            ),
            Self::accumulate(
                targets.z_harm,
                phys.z_harm.map(|v| v.0),
                &mut total_chi2,
                &mut max_norm_residual,
            ),
            Self::accumulate(
                targets.alpha_gut_inv,
                phys.alpha_gut_inv.map(|v| v.0),
                &mut total_chi2,
                &mut max_norm_residual,
            ),
            Self::accumulate(
                targets.m_gut,
                phys.m_gut.map(|v| v.0),
                &mut total_chi2,
                &mut max_norm_residual,
            ),
            Self::accumulate(
                targets.super_k_tau_p,
                phys.super_k_tau_p.map(|v| v.0),
                &mut total_chi2,
                &mut max_norm_residual,
            ),
        ];

        if !checks.iter().all(|ok| *ok) {
            return Self::numerical_sanity_fail();
        }

        let verdict = if total_chi2 > self.config.chi2_prune_threshold {
            Verdict::Pruned
        } else {
            Verdict::Pass
        };
        OracleReport {
            verdict,
            max_norm_residual,
            total_chi2,
        }
    }
}
