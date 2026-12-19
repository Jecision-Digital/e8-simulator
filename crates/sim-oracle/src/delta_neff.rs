//! Exact Fermi-Dirac thermodynamics of the mirror plasma and the exact mirror
//! \`Delta N_eff(T_vis, x)\` curve across e+e- annihilation.
//!
//! Extracted from phase13 \`e8_paper4_t2_referee_audits.rs\`:
//! - constants and Simpson/FD integrals: lines 1176-1222
//! - mirror g'_*(T'_gamma) and delta_neff_exact: lines 1224-1270
//! - solve_dn_bound: lines 2299-2310
//! - audit anchors (CMB/high-T/low-T limits and x bounds): lines 2439-2488
//!
//! No I/O and no external dependency.

use core::f64::consts::PI;
use sim_core::units::Dimensionless;

/// Fermi-Dirac energy-density normalisation \`7 pi^4/120\` (t2:1180).
pub const FD_NORM_E: f64 = 7.0 * PI * PI * PI * PI / 120.0;
/// Fermi-Dirac entropy-density normalisation \`7 pi^4/90\` (t2:1181).
pub const FD_NORM_S: f64 = 7.0 * PI * PI * PI * PI / 90.0;
/// Electron mass, MeV (t2:1182).
pub const M_ELECTRON_MEV: f64 = 0.511;

fn simpson<F: Fn(f64) -> f64>(f: F, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / (n as f64);
    let mut s = f(a) + f(b);
    for i in 1..n {
        let w = if i % 2 == 0 { 2.0 } else { 4.0 };
        s += w * f(a + h * (i as f64));
    }
    s * h / 3.0
}

/// Energy-density integral \`I_FD(y)\` normalised to 1 at \`y = 0\`
/// (t2:1194-1207).
pub fn fd_energy_integral(y: f64) -> f64 {
    if y <= 1e-8 {
        return 1.0;
    }
    if y > 60.0 {
        return 0.0;
    }
    let f = |u: f64| {
        let q = (u * u - y * y).max(0.0);
        u * u * q.sqrt() / (u.exp() + 1.0)
    };
    simpson(f, y, y + 40.0, 1200) / FD_NORM_E
}

/// Entropy-density integral \`I_s(y)\` normalised to 1 at \`y = 0\`
/// (t2:1209-1222).
pub fn fd_entropy_integral(y: f64) -> f64 {
    if y <= 1e-8 {
        return 1.0;
    }
    if y > 60.0 {
        return 0.0;
    }
    let f = |u: f64| {
        let q = (u * u - y * y).max(0.0);
        (u * u * q.sqrt() + q.powf(1.5) / 3.0) / (u.exp() + 1.0)
    };
    simpson(f, y, y + 40.0, 1200) / FD_NORM_S
}

/// Mirror-plasma \`g'_*(T'_gamma)\` in units of the mirror photon temperature,
/// with the entropy-conservation rescaling of the decoupled mirror neutrinos
/// (t2:1224-1236). Returns \`(g, g_s,em, r)\`.
pub fn mirror_gstar(t_gamma_mev: f64) -> (f64, f64, f64) {
    if t_gamma_mev < 1e-6 {
        let r = (4.0_f64 / 11.0).powf(1.0 / 3.0);
        return (2.0 + 5.25 * r.powi(4), 2.0, r);
    }
    let y = M_ELECTRON_MEV / t_gamma_mev;
    let g_s_em = 2.0 + 3.5 * fd_entropy_integral(y);
    let r = (g_s_em / 5.5).powf(1.0 / 3.0);
    let g = 2.0 + 5.25 * r.powi(4) + 3.5 * fd_energy_integral(y);
    (g, g_s_em, r)
}

/// Exact mirror \`Delta N_eff\` at visible temperature \`t_vis\` \[MeV] and entropy
/// ratio \`x = (s'/s)^(1/3) = T'_nu/T_nu\` (t2:1242-1270).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeltaNeff {
    pub delta_neff: Dimensionless,
    pub t_gamma_prime_mev: f64,
    pub g_s_prime_em: f64,
}

/// Exact mirror \`Delta N_eff\` (t2:1242-1270).
pub fn delta_neff_exact(t_vis_mev: f64, x: f64) -> DeltaNeff {
    let dn_cmb = 3.0 + (8.0 / 7.0) * (11.0_f64 / 4.0).powf(4.0 / 3.0);
    if t_vis_mev < 1e-6 {
        return DeltaNeff {
            delta_neff: Dimensionless(dn_cmb * x.powi(4)),
            t_gamma_prime_mev: 0.0,
            g_s_prime_em: 3.36264,
        };
    }
    let g_s_vis = 2.0 + 3.5 * fd_entropy_integral(M_ELECTRON_MEV / t_vis_mev);
    let t_nu_vis = (g_s_vis / 5.5).powf(1.0 / 3.0) * t_vis_mev;
    let t_nu_p = x * t_nu_vis;
    // Mirror electromagnetic entropy conservation:
    // (2 + 3.5 I_s(m/T'_gamma)) T'_gamma^3 = 5.5 T'_nu^3.
    let target = 5.5 * t_nu_p.powi(3);
    let (mut lo, mut hi) = (t_nu_p * 0.99, t_nu_p * 1.45);
    for _ in 0..45 {
        let mid = 0.5 * (lo + hi);
        let f = (2.0 + 3.5 * fd_entropy_integral(M_ELECTRON_MEV / mid)) * mid.powi(3);
        if f < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let t_gam_p = 0.5 * (lo + hi);
    let g_e_p = 2.0 + 3.5 * fd_energy_integral(M_ELECTRON_MEV / t_gam_p);
    let g_s_p = 2.0 + 3.5 * fd_entropy_integral(M_ELECTRON_MEV / t_gam_p);
    let dn = (3.0 + (4.0 / 7.0) * g_e_p * (5.5 / g_s_p).powf(4.0 / 3.0)) * x.powi(4);
    DeltaNeff {
        delta_neff: Dimensionless(dn),
        t_gamma_prime_mev: t_gam_p,
        g_s_prime_em: g_s_p,
    }
}

/// Exact \`x\` upper bound for \`Delta N_eff < lim\` at visible temperature
/// \`t_vis\` \[MeV] (t2:2299-2310).
pub fn solve_dn_bound(t_vis_mev: f64, lim: f64) -> f64 {
    let (mut lo, mut hi) = (1.0e-4, 3.0);
    for _ in 0..50 {
        let mid = 0.5 * (lo + hi);
        if delta_neff_exact(t_vis_mev, mid).delta_neff.0 > lim {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    0.5 * (lo + hi)
}
