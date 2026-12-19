//! Exact first-principles \`(pi/4)\` d=6 proton-decay width with the Aoki et al.
//! (2017) lattice hadronic matrix element \`W0 = -0.131 GeV^2\`.
//!
//! Extracted from phase13 \`e8_paper4_t5_dual_referee_audits.rs\`:
//! - constants: lines 76-88
//! - \`w0_from_alpha_h\` / \`decay_bracket\` / \`gamma_proton_gev\` / \`tau_proton_yr\`:
//!   lines 765-791
//! - \`xi_minimal\` / \`xi_so10\`: lines 913-918
//! - prefactor factor-2 check and central values: lines 1235-1332
//!
//! \`M_GUT\`, \`ALPHA_GUT_INV\`, \`AOKI_2017_W0_GEV2\`, \`SUPER_K_TAU_P_LOWER\` and
//! \`HYPER_K_TAU_P_TARGET\` come from \`sim_core::constants::ssot_papers\`; they
//! are not redefined here. No I/O and no external dependency.

use core::f64::consts::PI;
use sim_core::constants::ssot_papers::{
    ALPHA_GUT_INV, AOKI_2017_W0_GEV2, HYPER_K_TAU_P_TARGET, M_GUT, SUPER_K_TAU_P_LOWER,
};

/// Proton mass prefactor, GeV (t5:77).
pub const PROTON_MASS_GEV: f64 = 0.938272;
/// Neutral pion mass, GeV (t5:78).
pub const PION_MASS_GEV: f64 = 0.134977;
/// Pion decay constant, GeV (t5:79).
pub const PION_DECAY_CONSTANT_GEV: f64 = 0.1304;
/// Long-distance QCD renormalisation (t5:80).
pub const A_L: f64 = 1.25;
/// SU(6) axial-vector D + F (t5:81).
pub const D_PLUS_F: f64 = 1.267;
/// |V_ud| (t5:82).
pub const V_UD: f64 = 0.97420;
/// BChPT hadronic matrix element, GeV^3 (t5:84).
pub const ALPHA_H_BCHPT_GEV3: f64 = 0.012;
/// Aoki et al. BChPT cross-check, GeV^3 (t5:85).
pub const ALPHA_H_AOKI_BCHPT_GEV3: f64 = 0.0144;
/// hbar per year, GeV yr (t5:88).
pub const HBAR_YR_GEV: f64 = 2.0857478e-32;

/// Signed Aoki et al. (2017) lattice matrix element, GeV^2 (t5:83 / SSOT).
#[inline]
pub fn aoki_2017_w0_gev2() -> f64 {
    AOKI_2017_W0_GEV2
}

/// BChPT hadronic matrix element \`|W0| = (1 + D + F)/(sqrt2 f_pi) |alpha_H|\`
/// (t5:765-768).
#[inline]
pub fn w0_from_alpha_h(alpha_h_gev3: f64) -> f64 {
    (1.0 + D_PLUS_F) / (2.0_f64.sqrt() * PION_DECAY_CONSTANT_GEV) * alpha_h_gev3
}

/// Exact bracket \`[A_SR^2 (1 + |V_ud|^2)^2 + xi_L A_SL^2]\` with
/// \`A_SR = A_SL = 2\` (t5:770-773).
#[inline]
pub fn decay_bracket(xi_l: f64) -> f64 {
    4.0 * (1.0 + V_UD * V_UD).powi(2) + 4.0 * xi_l
}

/// Exact d=6 width in GeV, Eq. (24) of Hisano-Kobayashi-Nagata (2012)
/// (t5:775-787).
pub fn gamma_proton_gev(m_gut_gev: f64, alpha_gut: f64, w0_gev2: f64, xi_l: f64) -> f64 {
    let ratio = PION_MASS_GEV * PION_MASS_GEV / (PROTON_MASS_GEV * PROTON_MASS_GEV);
    (PROTON_MASS_GEV / (32.0 * PI))
        * (1.0 - ratio).powi(2)
        * w0_gev2
        * w0_gev2
        * A_L
        * A_L
        * (16.0 * PI * PI * alpha_gut * alpha_gut / m_gut_gev.powi(4))
        * decay_bracket(xi_l)
}

/// Proton lifetime in years (t5:789-791).
#[inline]
pub fn tau_proton_yr(m_gut_gev: f64, alpha_gut: f64, w0_gev2: f64, xi_l: f64) -> f64 {
    HBAR_YR_GEV / gamma_proton_gev(m_gut_gev, alpha_gut, w0_gev2, xi_l).max(1e-300)
}

/// Total exact prefactor \`(m_p/(32 pi))(16 pi^2)/(2 f_pi^2) = (pi/4) m_p/f_pi^2\`,
/// GeV^-1 (t5:1235-1237).
#[inline]
pub fn exact_prefactor_gev_inv() -> f64 {
    (PROTON_MASS_GEV / (32.0 * PI)) * (16.0 * PI * PI)
        / (2.0 * PION_DECAY_CONSTANT_GEV * PION_DECAY_CONSTANT_GEV)
}

/// The old P4-T4 Eq. (12) prefactor \`(pi/8) m_p/f_pi^2\`, GeV^-1 (t5:1237).
#[inline]
pub fn p4_t4_prefactor_gev_inv() -> f64 {
    (PI / 8.0) * PROTON_MASS_GEV / (PION_DECAY_CONSTANT_GEV * PION_DECAY_CONSTANT_GEV)
}

/// Minimal SU(5)-like short-distance factor \`xi_L = 1\` (t5:913).
#[inline]
pub fn xi_minimal() -> f64 {
    1.0
}

/// Degenerate SO(10)-like short-distance factor \`xi_L = (1+|V_ud|^2)^2\`
/// (t5:917).
#[inline]
pub fn xi_so10() -> f64 {
    (1.0 + V_UD * V_UD).powi(2)
}

/// Exact pi/4 lifetime at the PS-3 two-loop baseline, using the SSOT
/// \`M_GUT\` and \`ALPHA_GUT^-1\` (t5:1251, 1296).
#[inline]
pub fn ps3_baseline_tau_yr(w0_gev2: f64, xi_l: f64) -> f64 {
    tau_proton_yr(M_GUT.0, 1.0 / ALPHA_GUT_INV.0, w0_gev2, xi_l)
}

/// Whether a lifetime exceeds the Hyper-K 20-year sensitivity
/// \`HYPER_K_TAU_P_TARGET\` (t5:92).
#[inline]
pub fn exceeds_hyper_k_sensitivity(tau_p_yr: f64) -> bool {
    tau_p_yr > HYPER_K_TAU_P_TARGET.0
}

/// Whether a lifetime is already below the Super-K d=6 lower limit
/// \`SUPER_K_TAU_P_LOWER\` (t5:91).
#[inline]
pub fn below_super_k_limit(tau_p_yr: f64) -> bool {
    tau_p_yr < SUPER_K_TAU_P_LOWER.0
}
