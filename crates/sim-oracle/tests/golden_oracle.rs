//! E8SIM-5 golden oracle tests.
//!
//! Every expected number is taken from
//! \`docs/sim/evidence/E8SIM-5/source_inventory.md\` (phase13 T2-T5, file:line
//! recorded there). No fabricated physics values.

use core::f64::consts::PI;

use sim_core::constants::ssot_papers;
use sim_core::records::Verdict;
use sim_core::traits::{NumericalSanityGate, PhysicalObservables, TrainingOracle};
use sim_core::units::{Dimensionless, GeV, Years};
use sim_oracle::delta_neff::{
    delta_neff_exact, solve_dn_bound, FD_NORM_E, FD_NORM_S, M_ELECTRON_MEV,
};
use sim_oracle::nufit::{
    gr1_tm2_point, signed_dcp, two_dof_p_value, NufitPoint, NufitProfile, GR1_TM2_S1SQ,
    GR1_TM2_S23_SQ, NUFIT_S12_SQ, NUFIT_S13_SQ, S13_CABIBBO_SQ,
};
use sim_oracle::proton_decay::{
    aoki_2017_w0_gev2, below_super_k_limit, exact_prefactor_gev_inv, exceeds_hyper_k_sensitivity,
    p4_t4_prefactor_gev_inv, ps3_baseline_tau_yr, w0_from_alpha_h, xi_minimal, xi_so10,
    ALPHA_H_BCHPT_GEV3,
};
use sim_oracle::rge::{self, ps3_gauge_beta, sm_gauge_beta, Ps3Baseline};
use sim_oracle::training_oracle::{
    ObservableTarget, OracleTargets, Paper4TrainingOracle, TrainingOracleConfig,
};

fn passing_gate() -> NumericalSanityGate {
    NumericalSanityGate {
        voronoi_div_err: 1.0e-15,
        hermiticity_err: 1.0e-15,
        gauge_cov_err: 1.0e-15,
        m_gamma: 1.0e-13,
    }
}

fn failing_stage1_gate() -> NumericalSanityGate {
    // m_gamma above the 1e-12 tolerance: the Stage 1 gate must fail even though
    // every other metric is fine.
    NumericalSanityGate {
        voronoi_div_err: 0.0,
        hermiticity_err: 0.0,
        gauge_cov_err: 0.0,
        m_gamma: 1.0e-5,
    }
}

// ---------------------------------------------------------------------------
// SSOT constants
// ---------------------------------------------------------------------------

#[test]
fn test_ssot_constants_consistency() {
    // RGE / proton-decay constants used by this crate must be the SSOT values,
    // compared as f64 literals with == (inventory section 1 and 2).
    assert_eq!(ssot_papers::M_PS.0, 1.112e11); // t2:1669
    assert_eq!(ssot_papers::M_GUT.0, 9.394e15); // t5:86
    assert_eq!(ssot_papers::ALPHA_GUT_INV.0, 41.406); // t5:87
    assert_eq!(ssot_papers::AOKI_2017_W0_GEV2, -0.131); // t5:83
    assert_eq!(ssot_papers::SUPER_K_TAU_P_LOWER.0, 2.4e34); // t5:91
    assert_eq!(ssot_papers::HYPER_K_TAU_P_TARGET.0, 1.3e35); // t5:92
    assert_eq!(ssot_papers::GR1_TM2_S12_SQ.0, 0.282654); // t2:2051

    // The physics modules consume those SSOT constants instead of redefining them.
    assert_eq!(rge::M_PS, ssot_papers::M_PS);
    assert_eq!(rge::M_GUT, ssot_papers::M_GUT);
    assert_eq!(rge::ALPHA_GUT_INV, ssot_papers::ALPHA_GUT_INV);
    assert_eq!(aoki_2017_w0_gev2(), ssot_papers::AOKI_2017_W0_GEV2);
}

// ---------------------------------------------------------------------------
// Two-loop RGE
// ---------------------------------------------------------------------------

#[test]
fn test_two_loop_rge_sm_beta_matches_exact_fractions() {
    // t2:536-554: exact SM 1-loop/2-loop coefficients and n_f = 90, n_s = 4.
    let sm = sm_gauge_beta(3);
    let ex_b1 = [41.0 / 10.0, -19.0 / 6.0, -7.0];
    let ex_b2 = [
        [199.0 / 50.0, 27.0 / 10.0, 44.0 / 5.0],
        [9.0 / 10.0, 35.0 / 6.0, 12.0],
        [11.0 / 10.0, 9.0 / 2.0, -26.0],
    ];
    for i in 0..3 {
        assert!((sm.b1[i] - ex_b1[i]).abs() < 1e-13, "b1[{i}]");
        for j in 0..3 {
            assert!((sm.b2[i][j] - ex_b2[i][j]).abs() < 1e-13, "b2[{i}][{j}]");
        }
    }
    assert!((sm.n_f - 90.0).abs() < 1e-12, "n_f");
    assert!((sm.n_s - 4.0).abs() < 1e-12, "n_s");
}

#[test]
fn test_two_loop_rge_ps3_model_content() {
    // t5:1351: PS-3 matter content n_f = 162, n_b = 110.
    let model = rge::build_ps3_model(3);
    assert!((model.n_f - 162.0).abs() < 1e-9, "n_f = {}", model.n_f);
    assert!((model.n_b - 110.0).abs() < 1e-9, "n_b = {}", model.n_b);
    let beta = ps3_gauge_beta(3);
    assert!((beta.n_f - 162.0).abs() < 1e-9);
    assert!(beta.b1.iter().all(|v| v.is_finite()));
    assert!(beta.b2.iter().flatten().all(|v| v.is_finite()));
}

#[test]
fn test_two_loop_rge_ps3_baseline_regression() {
    // t2:1658-1691: the no-threshold PS-3 two-loop baseline must land on
    // [1.11e11 GeV, 9.39e15 GeV, 41.41] within 0.5%, with closure mismatch < 0.05.
    let base: Ps3Baseline = rge::run_ps3_baseline().expect("PS-3 baseline must exist");
    let got = [base.m_ps_gev, base.m_gut_gev, base.alpha_gut_inv];
    let reference = [1.11e11_f64, 9.39e15, 41.41];
    let labels = ["M_PS", "M_GUT", "alpha_GUT^-1"];
    for i in 0..3 {
        let dev = (got[i] / reference[i] - 1.0).abs();
        assert!(dev < 0.005, "{} deviation {:.3e}", labels[i], dev);
        assert!(
            got[i].is_finite() && got[i] > 0.0,
            "{} finite positive",
            labels[i]
        );
    }
    assert!(base.mismatch < 0.05, "closure mismatch {}", base.mismatch);
    assert!((base.n_f - 162.0).abs() < 1e-9);
    assert!((base.n_b - 110.0).abs() < 1e-9);
}

// ---------------------------------------------------------------------------
// Exact (pi/4) proton decay
// ---------------------------------------------------------------------------

#[test]
fn test_proton_decay_pi4_prefactor() {
    // t5:1235-1249: the exact prefactor equals (pi/4) m_p/f_pi^2 and is exactly
    // twice the old P4-T4 (pi/8) value.
    let exact = exact_prefactor_gev_inv();
    let pi4 = PI / 4.0 * 0.938272_f64 / (0.1304_f64 * 0.1304_f64);
    let pi8 = p4_t4_prefactor_gev_inv();
    assert!(
        (exact / pi4 - 1.0).abs() < 1e-14,
        "exact/pi4 {:.3e}",
        exact / pi4 - 1.0
    );
    assert!(
        (pi4 / pi8 - 2.0).abs() < 1e-14,
        "pi4/pi8 {:.3e}",
        pi4 / pi8 - 2.0
    );
}

#[test]
fn test_proton_decay_bchpt_w0_relation() {
    // t5:765-768: |W0| = (1 + D + F)/(sqrt2 f_pi) |alpha_H|.
    let expected = (1.0 + 1.267) / (2.0_f64.sqrt() * 0.1304) * ALPHA_H_BCHPT_GEV3;
    assert!((w0_from_alpha_h(ALPHA_H_BCHPT_GEV3) - expected).abs() < 1e-15);
}

#[test]
fn test_proton_decay_aoki_w0_central_values() {
    // t5:1264-1275, 1329-1332: Aoki 2017 W0 = -0.131 GeV^2 at the PS-3 baseline
    // (M_GUT = 9.394e15 GeV, alpha_GUT^-1 = 41.406), relative tolerance 1e-6.
    let tau_su5 = ps3_baseline_tau_yr(aoki_2017_w0_gev2(), xi_minimal());
    let tau_so10 = ps3_baseline_tau_yr(aoki_2017_w0_gev2(), xi_so10());
    assert!(
        (tau_su5 / 3.827766584985213e35 - 1.0).abs() < 1e-6,
        "Aoki SU(5) tau_p = {:.9e}",
        tau_su5
    );
    assert!(
        (tau_so10 / 2.4176883471384265e35 - 1.0).abs() < 1e-6,
        "Aoki SO(10) tau_p = {:.9e}",
        tau_so10
    );
    // t5:91-92: the exact central values sit above the Hyper-K sensitivity.
    assert!(exceeds_hyper_k_sensitivity(tau_su5));
    assert!(exceeds_hyper_k_sensitivity(tau_so10));
    assert!(!below_super_k_limit(tau_su5));
}

#[test]
fn test_proton_decay_bchpt_central_values() {
    // t5:1278-1288, 1331-1332: BChPT alpha_H = 0.012 GeV^3 central values.
    let w0_bc = w0_from_alpha_h(ALPHA_H_BCHPT_GEV3);
    let tau_su5 = ps3_baseline_tau_yr(w0_bc, xi_minimal());
    let tau_so10 = ps3_baseline_tau_yr(w0_bc, xi_so10());
    assert!(
        (tau_su5 / 3.0186147115920476e35 - 1.0).abs() < 1e-6,
        "BChPT SU(5) tau_p = {:.9e}",
        tau_su5
    );
    assert!(
        (tau_so10 / 1.9066130211136966e35 - 1.0).abs() < 1e-6,
        "BChPT SO(10) tau_p = {:.9e}",
        tau_so10
    );
}

// ---------------------------------------------------------------------------
// NuFIT 6.0 max-of-marginals
// ---------------------------------------------------------------------------

#[test]
fn test_nufit_profiles_parse_official_grids() {
    // t4:782-788, 790-1787, 2850-2857: table lengths and chi^2 offsets.
    let sk = NufitProfile::no_sk();
    assert_eq!(sk.table_lengths(), [133, 102, 101, 73, 7373]);
    assert!(sk.offset().abs() < 1e-4, "NO +SK offset {}", sk.offset());

    let nosk = NufitProfile::no_sk_no_atmospheric();
    assert_eq!(nosk.table_lengths(), [133, 102, 101, 73, 7373]);
    assert!(
        (nosk.offset() - 0.5912553).abs() < 1e-5,
        "NO no-SK offset {}",
        nosk.offset()
    );
}

#[test]
fn test_nufit_official_projection_anchors() {
    // t4:2862-2888: exact 1D s13^2 projection anchors.
    let sk = NufitProfile::no_sk();
    let nosk = NufitProfile::no_sk_no_atmospheric();
    assert!((sk.d13(0.0) - 1774.37).abs() < 1e-2);
    assert!((nosk.d13(0.0) - 1768.9387).abs() < 1e-2);
    assert!((sk.d13(S13_CABIBBO_SQ) - 29.8617).abs() < 1e-3);
    assert!((nosk.d13(S13_CABIBBO_SQ) - 31.1403).abs() < 1e-3);
}

#[test]
fn test_nufit_max_of_marginals_relation() {
    // t4:2506-2512: the strict bound is exactly the maximum of the three pieces
    // from the same official file and is never below any of them.
    let sk = NufitProfile::no_sk();
    let points = [
        NufitPoint::new(
            Dimensionless(NUFIT_S12_SQ),
            Dimensionless(NUFIT_S13_SQ),
            Dimensionless(0.488674),
            276.91,
        ),
        NufitPoint::new(
            Dimensionless(0.308),
            Dimensionless(0.02215),
            Dimensionless(0.488674),
            72.94,
        ),
    ];
    for point in points {
        let m = sk.max_of_marginals(&point);
        assert_eq!(m.bound, m.d12.max(m.d13).max(m.d2d));
        assert!(m.bound >= m.d12 && m.bound >= m.d13 && m.bound >= m.d2d);
        assert!(m.bound.is_finite());
    }
}

#[test]
fn test_nufit_gr1_tm2_strict_bound() {
    // t4:64, 68, 2806-2812, 2899, 2964; t2:2051.
    let point = gr1_tm2_point(NUFIT_S13_SQ, GR1_TM2_S23_SQ);
    assert!(
        (point.delta_cp_deg - 276.91).abs() < 0.02,
        "TM2 delta_CP = {}",
        point.delta_cp_deg
    );
    // s12^2 = TM2_S1SQ/(1-s13^2) must reproduce the SSOT rounded value.
    assert!((point.s12_sq.0 - ssot_papers::GR1_TM2_S12_SQ.0).abs() < 1e-6);
    // The GR1-TM2 invariant must be consistent with 1/(1+phi^2).
    assert!((1.0 / (1.0 + ssot_papers::PHI * ssot_papers::PHI) - GR1_TM2_S1SQ).abs() < 1e-15);

    let sk = NufitProfile::no_sk();
    let m = sk.max_of_marginals(&point);
    assert!(
        (m.bound - 5.1314).abs() < 1e-3 && m.bound > 5.13,
        "TM2 strict bound = {}",
        m.bound
    );
}

#[test]
fn test_nufit_gr1_upper_and_sums() {
    // t4:2898, 2943-2964; t5:4106: GR1 upper branch anchor (delta = 72.94 deg).
    let sk = NufitProfile::no_sk();
    let point = NufitPoint::new(
        Dimensionless(0.308),
        Dimensionless(0.02215),
        Dimensionless(0.488674),
        72.94,
    );
    let m = sk.max_of_marginals(&point);
    assert!(
        m.bound > 24.19 && m.bound < 24.21,
        "GR1 upper strict bound = {}",
        m.bound
    );
    let sum_1d = sk.d12(0.308) + sk.d13(0.02215) + sk.d23(0.488674) + sk.dcp(signed_dcp(72.94));
    assert!(
        (sum_1d - 16.225).abs() < 5e-3,
        "sum of 1D marginals = {}",
        sum_1d
    );
    let p = two_dof_p_value(m.bound);
    assert!(
        (p / 5.5596e-6 - 1.0).abs() < 5e-4,
        "2-dof p-value = {:.6e}",
        p
    );
}

// ---------------------------------------------------------------------------
// Exact Fermi-Dirac Delta N_eff
// ---------------------------------------------------------------------------

#[test]
fn test_delta_neff_fd_normalisations() {
    // t2:1180-1182.
    assert!((FD_NORM_E - 7.0 * PI * PI * PI * PI / 120.0).abs() < 1e-15);
    assert!((FD_NORM_S - 7.0 * PI * PI * PI * PI / 90.0).abs() < 1e-15);
    assert!((M_ELECTRON_MEV - 0.511).abs() < 1e-15);
}

#[test]
fn test_delta_neff_exact_limits() {
    // t2:2439-2451: the four exact mirror Delta N_eff audit anchors.
    let cmb = delta_neff_exact(1e-7, 1.0).delta_neff.0;
    assert!((cmb - 7.40320).abs() < 1e-4, "CMB Delta N_eff = {:.7}", cmb);

    let high_t = delta_neff_exact(10.0, 1.0).delta_neff.0;
    assert!(
        (high_t - 6.14286).abs() < 1e-2,
        "high-T Delta N_eff = {:.6}",
        high_t
    );

    let freeze_out = delta_neff_exact(0.7, 1.0).delta_neff.0;
    assert!(
        (freeze_out - 6.16).abs() < 1e-1,
        "0.7 MeV Delta N_eff = {:.6}",
        freeze_out
    );

    let low_x = delta_neff_exact(0.7, 0.10).delta_neff.0;
    assert!(
        (low_x / 7.40320e-4 - 1.0).abs() < 0.05,
        "x = 0.10 Delta N_eff = {:.6e}",
        low_x
    );
}

#[test]
fn test_delta_neff_exact_x_bounds() {
    // t2:2475-2488: exact x upper bounds.
    assert!((solve_dn_bound(0.1, 0.30) - 0.4487).abs() < 3e-3);
    assert!((solve_dn_bound(1e-7, 0.30) - 0.4487).abs() < 3e-3);
    assert!((solve_dn_bound(1e-7, 0.06) - 0.3000).abs() < 2e-3);
    assert!((solve_dn_bound(0.7, 0.30) - 0.4654).abs() < 5e-3);
}

// ---------------------------------------------------------------------------
// TrainingOracle: numerical gate vs physical chi^2
// ---------------------------------------------------------------------------

fn m_gut_oracle() -> Paper4TrainingOracle {
    let targets = OracleTargets {
        m_gut: Some(ObservableTarget::symmetric(
            ssot_papers::M_GUT.0,
            0.01 * ssot_papers::M_GUT.0,
        )),
        ..OracleTargets::none()
    };
    Paper4TrainingOracle::new(TrainingOracleConfig::new(targets, None, f64::INFINITY))
}

#[test]
fn test_sanity_gate_short_circuits_chi2() {
    let oracle = m_gut_oracle();
    let failing = failing_stage1_gate();
    assert!(!failing.stage1_passed());

    // A wildly off physical value must not leak into chi^2 when the numerical
    // gate has already failed (red line (c)).
    let phys = PhysicalObservables {
        m_gut: Some(GeV(2.0e16)),
        ..PhysicalObservables::default()
    };
    let report = oracle.evaluate_training(&failing, &phys);
    assert_eq!(report.verdict, Verdict::NumericalSanityFail);
    assert!(report.total_chi2.is_nan(), "total_chi2 must be NaN");
    assert!(
        report.max_norm_residual.is_nan(),
        "max_norm_residual must be NaN"
    );

    // Control: with the gate passing, the same point must yield a finite chi^2.
    let report_ok = oracle.evaluate_training(&passing_gate(), &phys);
    assert_eq!(report_ok.verdict, Verdict::Pass);
    assert!(report_ok.total_chi2.is_finite() && report_ok.total_chi2 > 0.0);
}

#[test]
fn test_stage1_dsi_pruning() {
    // MOCK_SYNTHETIC_ONLY: the acceptance band below is a synthetic test
    // configuration; phase13 T2-T5 contain no ln(phi)-DSI amplitude target or
    // tolerance, so no physical DSI number is claimed here.
    let config = TrainingOracleConfig::new(OracleTargets::none(), Some((0.0, 0.1)), f64::INFINITY);
    let oracle = Paper4TrainingOracle::new(config);

    assert_eq!(oracle.eval_stage1_dsi(Dimensionless(0.0)), Verdict::Pass);
    assert_eq!(
        oracle.eval_stage1_dsi(Dimensionless(-0.1)),
        Verdict::Pass,
        "band boundary is inclusive"
    );
    assert_eq!(
        oracle.eval_stage1_dsi(Dimensionless(0.35)),
        Verdict::Pruned,
        "an obviously deviating DSI amplitude must be pruned"
    );
    assert_eq!(
        oracle.eval_stage1_dsi(Dimensionless(f64::NAN)),
        Verdict::NumericalSanityFail
    );

    // No DSI prior configured: Stage 1 cannot prune.
    let no_band = Paper4TrainingOracle::new(TrainingOracleConfig::new(
        OracleTargets::none(),
        None,
        f64::INFINITY,
    ));
    assert_eq!(no_band.eval_stage1_dsi(Dimensionless(1.0)), Verdict::Pass);
}

#[test]
fn test_training_oracle_skips_uncomputed_options() {
    let oracle = m_gut_oracle();
    let gate = passing_gate();

    // Only m_gut is computed: total chi^2 must be exactly 0 (not a huge term
    // produced by treating every None as zero).
    let on_target = PhysicalObservables {
        m_gut: Some(ssot_papers::M_GUT),
        ..PhysicalObservables::default()
    };
    let report = oracle.evaluate_training(&gate, &on_target);
    assert_eq!(report.verdict, Verdict::Pass);
    assert_eq!(report.total_chi2, 0.0);
    assert_eq!(report.max_norm_residual, 0.0);

    // One sigma high: chi^2 = 1 exactly, with asymmetric/symmetric pull.
    let shifted = PhysicalObservables {
        m_gut: Some(GeV(ssot_papers::M_GUT.0 * 1.01)),
        ..PhysicalObservables::default()
    };
    let report = oracle.evaluate_training(&gate, &shifted);
    assert_eq!(report.verdict, Verdict::Pass);
    assert!((report.total_chi2 - 1.0).abs() < 1e-12);
    assert!((report.max_norm_residual - 1.0).abs() < 1e-12);

    // Other observables are present but have no configured target: skipped.
    let with_extra = PhysicalObservables {
        m_gut: Some(ssot_papers::M_GUT),
        c_em_sq: Some(Dimensionless(1.0e9)),
        z_harm: Some(Dimensionless(-1.0e9)),
        super_k_tau_p: Some(Years(1.0e99)),
        ..PhysicalObservables::default()
    };
    let report = oracle.evaluate_training(&gate, &with_extra);
    assert_eq!(report.total_chi2, 0.0);
}

#[test]
fn test_training_oracle_rejects_non_finite_observable() {
    // A NaN observable is a numerical failure, never a physical chi^2 term.
    let oracle = m_gut_oracle();
    let phys = PhysicalObservables {
        m_gut: Some(GeV(f64::NAN)),
        ..PhysicalObservables::default()
    };
    let report = oracle.evaluate_training(&passing_gate(), &phys);
    assert_eq!(report.verdict, Verdict::NumericalSanityFail);
    assert!(report.total_chi2.is_nan());
    assert!(report.max_norm_residual.is_nan());
}

#[test]
fn test_training_oracle_prunes_above_configured_threshold() {
    let targets = OracleTargets {
        m_gut: Some(ObservableTarget::symmetric(
            ssot_papers::M_GUT.0,
            0.01 * ssot_papers::M_GUT.0,
        )),
        ..OracleTargets::none()
    };
    let oracle = Paper4TrainingOracle::new(TrainingOracleConfig::new(targets, None, 1.0));
    let phys = PhysicalObservables {
        // 2 sigma high -> chi^2 = 4 > threshold 1.
        m_gut: Some(GeV(ssot_papers::M_GUT.0 * 1.02)),
        ..PhysicalObservables::default()
    };
    let report = oracle.evaluate_training(&passing_gate(), &phys);
    assert_eq!(report.verdict, Verdict::Pruned);
    assert!((report.total_chi2 - 4.0).abs() < 1e-9);
}

// ---------------------------------------------------------------------------
// Blind-eval feature: synthetic-only smoke test (MOCK_SYNTHETIC_ONLY)
// ---------------------------------------------------------------------------

#[cfg(feature = "blind-eval")]
#[test]
fn test_blind_eval_training_oracle_uses_mock_synthetic_only_inputs() {
    // MOCK_SYNTHETIC_ONLY: all numbers here are synthetic test values. This test
    // only proves that the blind-eval feature build keeps the training oracle
    // behind the same interface; it does not read or score any real holdout data.
    let blind_enabled: bool = sim_oracle::blind::BLIND_FEATURE_ENABLED;
    assert!(blind_enabled);
    let oracle = m_gut_oracle();
    let phys = PhysicalObservables {
        m_gut: Some(ssot_papers::M_GUT),
        ..PhysicalObservables::default()
    };
    let report = oracle.evaluate_training(&passing_gate(), &phys);
    assert_eq!(report.verdict, Verdict::Pass);
    assert_eq!(report.total_chi2, 0.0);
}
