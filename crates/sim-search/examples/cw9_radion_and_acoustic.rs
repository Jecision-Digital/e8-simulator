//! v0.9：高維重力影子（Radion）跡反常光譜刀 × 幾何頻率聲學宇宙四張實測表。
//!
//! 執行：`cargo run --release -p sim-search --example cw9_radion_and_acoustic`
//! 輸出：`results/w9_1_radion_and_acoustic/tables.txt`
//! Tier A（精確算式與 Lean 4 錨點）／Tier B（2026 LHC 與可證偽預言）／Tier C（翹曲能標鴻溝）。

use sim_search::suites::cw9_acoustic_universe::*;
use sim_search::suites::cw9_radion_spectrum::*;
use std::fmt::Write as _;
use std::fs;

fn fmt(x: f64) -> String {
    if x.is_nan() {
        "n/a".to_string()
    } else if x.is_infinite() {
        if x > 0.0 {
            "inf".to_string()
        } else {
            "-inf".to_string()
        }
    } else {
        format!("{x:.6e}")
    }
}

fn build_table1(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let rows = radion_playground_rows()?;
    writeln!(
        out,
        "\n=== TABLE 1a: trace-anomaly spectrum knife — 125 GeV Higgs sector (m_phi = 1000 GeV, Lambda_phi = 5 TeV) ==="
    )?;
    writeln!(
        out,
        "| model | xi | gamma | Z^2 | sin_theta | kappa_V^h | kappa_f^h | kappa_g^h | kappa_gamma^h | kappa_anom^h | chi2_H125 | h125_pass |"
    )?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    )?;
    for r in &rows {
        writeln!(
            out,
            "| {} | {} | {} | {} | {:+.6e} | {:.6} | {:.6} | {:.6} | {:.6} | {:+.6e} | {:.4} | {} |",
            r.model,
            fmt(r.xi),
            fmt(r.gamma),
            fmt(r.z2),
            r.sin_theta,
            r.kappa_v_h,
            r.kappa_f_h,
            r.kappa_g_h,
            r.kappa_gamma_h,
            r.kappa_anom_h,
            r.chi2_h125,
            r.h125_pass
        )?;
    }
    writeln!(
        out,
        "\n=== TABLE 1b: heavy phi four-channel direct LHC verdict (m_phi = 1000 GeV, Lambda_phi = 5 TeV) ==="
    )?;
    writeln!(
        out,
        "| model | kappa_V^phi | kappa_g^phi | kappa_gamma^phi | kappa_anom^phi | sigma(gg->phi) fb | BR(jj) | BR(gamma gamma) | BR(ZZ) | BR(hh) | Gamma_tot/m_phi | direct_jj | direct_gg | direct_zz | direct_hh | dominant | all_green |"
    )?;
    writeln!(
        out,
        "| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- | :--- | :--- | :--- | :--- | :--- |"
    )?;
    for r in &rows {
        writeln!(
            out,
            "| {} | {:+.6e} | {:.6} | {:.6} | {:+.6e} | {:.4} | {:.6} | {:.6e} | {:.6e} | {:.6e} | {:.6e} | {} | {} | {} | {} | {} | {} |",
            r.model,
            r.kappa_v_phi,
            r.kappa_g_phi,
            r.kappa_gamma_phi,
            r.kappa_anom_phi,
            r.sigma_gg_phi_fb,
            r.br_jj,
            r.br_gamma_gamma,
            r.br_zz,
            r.br_hh,
            r.width_ratio,
            r.direct_jj_pass,
            r.direct_gg_pass,
            r.direct_zz_pass,
            r.direct_hh_pass,
            r.dominant_channel,
            r.all_green
        )?;
    }
    writeln!(
        out,
        "\n# Pure Singlet (v0.8) benchmark: m_sigma = 1000 GeV, sin(theta) = 0.11, lambda_s = 0.18 (Convention I inversion); kappa_anom = 0. Radion rows use GRW exact mixing with gamma = v_EW/Lambda_phi."
    )?;
    writeln!(
        out,
        "# 2026-12 ATLAS+CMS Run-3 125 GeV measurements: kappa_g = 1.00 +/- 0.05, kappa_gamma = 1.01 +/- 0.05, kappa_V = 1.01 +/- 0.03; 95% CL chi2 <= 7.815 (3 dof)."
    )?;
    Ok(())
}

fn build_table2(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let rows = radion_table2_rows()?;
    writeln!(
        out,
        "\n=== TABLE 2a: minimal surviving scale Lambda_phi^min(m_phi, xi) (exact bisection, all five gates) ==="
    )?;
    writeln!(
        out,
        "| xi | m_phi GeV | Lambda_phi^min TeV | dominant_channel | BR(jj) | BR(gamma gamma) | BR(ZZ) | BR(hh) | width_ratio | sigma(gg->phi) fb | kappa_g^phi | kappa_V^phi | h125_pass |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |"
    )?;
    for r in &rows {
        writeln!(
            out,
            "| {:.4} | {:.0} | {:.6} | {} | {:.6} | {:.6e} | {:.6e} | {:.6e} | {:.6e} | {:.4} | {:.4} | {:+.6e} | {} |",
            r.xi,
            r.m_phi_gev,
            r.lambda_phi_min_tev,
            r.dominant_channel,
            r.row.br_jj,
            r.row.br_gamma_gamma,
            r.row.br_zz,
            r.row.br_hh,
            r.row.width_ratio,
            r.row.sigma_gg_phi_fb,
            r.row.kappa_g_phi,
            r.row.kappa_v_phi,
            r.row.h125_pass
        )?;
    }
    writeln!(
        out,
        "# Gate: h125_pass && direct_jj && direct_gg (gamma gamma) && direct_zz && direct_hh. Gamma(gamma gamma) uses the spec prefactor alpha_em^2 m^3 |c|^2/(64 pi^3 v^2)."
    )?;
    writeln!(
        out,
        "# BR(ZZ) uses the CERN YR4 SM BR_ZZ table; Gamma(hh) uses the full on-shell linear-GRW g_phi_hh (v0.9.3 audit fix; O(gamma^2) EFT ambiguity above gamma~0.2)."
    )?;
    let dperp = radion_dperp_rows()?;
    writeln!(
        out,
        "\n=== TABLE 2b: extra-dimension comparison d_perp in {{1,3,6,7}} via whole-coupling scaling |alpha(d)|/|alpha(1)| ==="
    )?;
    writeln!(
        out,
        "| d_perp | |alpha(d)| | coupling_scale | xi | m_phi GeV | Lambda_phi^min TeV | dominant_channel | BR(jj) | BR(gamma gamma) | BR(ZZ) | BR(hh) | width_ratio |"
    )?;
    writeln!(
        out,
        "| ---: | ---: | ---: | ---: | ---: | ---: | :--- | ---: | ---: | ---: | ---: | ---: |"
    )?;
    for r in &dperp {
        writeln!(
            out,
            "| {:.0} | {:.6} | {:.6} | {:.4} | {:.0} | {:.6} | {} | {:.6} | {:.6e} | {:.6e} | {:.6e} | {:.6e} |",
            r.d_perp,
            r.alpha_abs,
            r.coupling_scale,
            r.xi,
            r.m_phi_gev,
            r.lambda_phi_min_gev / 1000.0,
            r.dominant_channel,
            r.br_jj,
            r.br_gamma_gamma,
            r.br_zz,
            r.br_hh,
            r.width_ratio
        )?;
    }
    writeln!(
        out,
        "# Convention: alpha(d_perp) = sqrt(d_perp/(2(d_perp+2))); 1/Lambda_eff = |alpha(d)|/|alpha(1)| / Lambda_phi (uniform scaling of mixing and trace anomaly; d=1 reproduces Table 2a)."
    )?;
    Ok(())
}

fn build_table3(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let rows = spectral_dimension_table()?;
    writeln!(
        out,
        "\n=== TABLE 3: full spectral dimension flow d_s(Lambda) = d_4D + d_perp (16-point log grid, Lambda in [1e15, 1e20] GeV) ==="
    )?;
    writeln!(
        out,
        "| Lambda GeV | d_4D | d_perp island1 | d_s island1 | d_perp island2 | d_s island2 |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: | ---: |")?;
    for r in &rows {
        writeln!(
            out,
            "| {:.4e} | {:.6} | {:.6} | {:.6} | {:.6} | {:.6} |",
            r.lambda_gev, r.d_4d, r.d_kk_island1, r.d_s_island1, r.d_kk_island2, r.d_s_island2
        )?;
    }
    writeln!(
        out,
        "# Z_4D(Lambda) = [sqrt(pi) Lambda erf(pi M_lat/Lambda)]^4 (4D hypercubic BZ heat kernel, M_lat = 2.255e18 GeV), analytic d_4D; Z_KK uses 3D degeneracy (n+1)(n+2)/2, M_KK island1 = 1.9166e17, island2 = 3.576e17 GeV, n_max = floor(M_lat/M_KK) = 11/6; d_perp by central log difference eps=1e-5."
    )?;
    let alpha = dperp_alpha_table();
    writeln!(
        out,
        "\n=== TABLE 3b: higher-dimensional gravity-shadow normalisation alpha(d_perp) ==="
    )?;
    writeln!(out, "| d_perp | |alpha(d_perp)| | alpha^2 |")?;
    writeln!(out, "| ---: | ---: | ---: |")?;
    for a in &alpha {
        writeln!(
            out,
            "| {:.0} | {:.9} | {:.9} |",
            a.d_perp, a.alpha_abs, a.alpha_sq
        )?;
    }
    Ok(())
}

fn build_table4(out: &mut String) -> Result<(), Box<dyn std::error::Error>> {
    let fermions = fermion_distance_rows();
    writeln!(
        out,
        "\n=== TABLE 4 Part A: SM charged-fermion interface-distance spectrum Delta y_f / sigma_w = sqrt(2 ln(y_t/y_f)) at mu = m_t ==="
    )?;
    writeln!(
        out,
        "| fermion | y_f(m_t) | Delta y_f / sigma_w | generation |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: |")?;
    for r in &fermions {
        writeln!(
            out,
            "| {} | {:.6e} | {:.6} | {} |",
            r.fermion, r.yukawa_mt, r.delta_y_over_sigma_w, r.generation
        )?;
    }
    writeln!(
        out,
        "# y_t, y_b, y_tau from Buttazzo two-loop MS-bar matching at mu = m_t (cw8_higgs_inputs); y_c = 3.20e-3, y_mu = 5.48e-4, y_s = 2.85e-4, y_d = 1.50e-5, y_u = 7.55e-6, y_e = 2.991e-6 (documented mu = m_t values)."
    )?;
    writeln!(
        out,
        "# nu_eff uses the 0.05 eV Dirac neutrino effective Yukawa y_nu^eff = 2.87e-13 (v0.9.1) giving Delta y / sigma_w = 7.5908, outside the charged-fermion shell [0, 5.03]."
    )?;
    let stats = generation_shell_stats(&fermions);
    writeln!(
        out,
        "\n=== TABLE 4 Part A(ii): generation shell grouping statistics (charged fermions) ==="
    )?;
    writeln!(
        out,
        "| generation | count | Delta y_min | Delta y_max | Delta y_mean |"
    )?;
    writeln!(out, "| ---: | ---: | ---: | ---: | ---: |")?;
    for s in &stats {
        writeln!(
            out,
            "| {} | {} | {:.6} | {:.6} | {:.6} |",
            s.generation, s.count, s.delta_y_min, s.delta_y_max, s.delta_y_mean
        )?;
    }
    let filter = d6_double_wall_filter_rows()?;
    writeln!(
        out,
        "\n=== TABLE 4 Part B: real 3D D6 double-wall cavity Gaussian filter Y_ov = sum V_u Psi_H |psi|^2 / sum V_u |psi|^2 ==="
    )?;
    writeln!(
        out,
        "| mode | parameter | Y_ov | suppression | weight_L | weight_R |"
    )?;
    writeln!(out, "| :--- | ---: | ---: | ---: | ---: | ---: |")?;
    for r in &filter {
        writeln!(
            out,
            "| {} | {:.6} | {:.6e} | {} | {:.6e} | {:.6e} |",
            r.mode,
            r.parameter,
            r.overlap,
            fmt(r.suppression),
            r.weight_l,
            r.weight_r
        )?;
    }
    writeln!(
        out,
        "# Geometry: common::d6_geometry(7.5) = Geo::d6(7.5), R_int = 4.5, V = 303 (same as cw3_double_wall). w_H = 1.0, sigma_f = 0.30, L-wall offset Delta = 1.0 for the 606-dim double-wall Hamiltonian; r0 along +z; cross-wall eigenstate is the lowest state of the double-wall Hamiltonian with tunneling -gamma at the central vertex."
    )?;
    writeln!(
        out,
        "# same_wall suppression = Y(r0=0)/Y(r0); cross_wall suppression = 1/Y; R_wall_pure is the gamma = 0 single-wall ground state embedded on the R copy (exact zero overlap with the L-wall Higgs packet)."
    )?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = String::new();
    writeln!(
        out,
        "# v0.9: high-dimensional gravity shadow (radion) trace-anomaly spectrum knife x geometric-frequency acoustic universe"
    )?;
    writeln!(
        out,
        "# Units: masses/scales in GeV (Lambda_phi^min columns also in TeV); cross sections in fb; widths in GeV."
    )?;
    build_table1(&mut out)?;
    build_table2(&mut out)?;
    build_table3(&mut out)?;
    build_table4(&mut out)?;
    fs::create_dir_all("results/w9_1_radion_and_acoustic")?;
    fs::write("results/w9_1_radion_and_acoustic/tables.txt", &out)?;
    print!("{out}");
    Ok(())
}
