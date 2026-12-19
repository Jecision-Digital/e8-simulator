//! v0.9.2 Path I (QG-4A): symmetry-reduced 4D Lorentzian Mixmaster WDW coupled-chord sector.
//! V_BIX = sum_i (e^{4 beta_i} - 2 e^{-2 beta_i}) + 3 >= 0 (beta_1,2 = beta_+ +/- sqrt(3) beta_x, beta_3 = -2 beta_+); 15x15 Dirichlet lattice on [-1.6, 1.6]^2 (225 points, h = 0.2, hbar = 1), H_beta^ref = -nabla^2 + (2/3) V_BIX, chord basis M = 1, 2, 4, 8, H_beta(alpha) = T + (2/3) e^{4 alpha} W > 0 for all alpha.
//! Honest lattice caveat: the square stencil keeps only beta_x reflection, not continuum D3; the m = 1, 2 doublet splitting is 0.34162 (1.265% of E_1) at h = 0.2, 0.15378 at h = 0.1455, 0.07060 at h = 0.10 (O(h^2) -> 0); the m = 0 ground state is non-degenerate.
//! Solver 1A: Stormer-Verlet (alpha in [-1, 1], N_alpha = 200, M = 4, P_chi = 1, Re Psi(0) = e_0, Im Psi'(0) = e_0). Solver 1B: Page-Wootters D2 clock (alpha in [-2.5, 1.2], N_alpha = 64, M = 4, k = 1, Lambda_0 = 0.05, c_uv = 0.5, chi in [0, 8], 400 samples); hybrid Q3 adds kappa_Q3 alpha_E8^(D6) e^{2 alpha} with alpha_E8^(D6) = 0.02694 from sim-core SSOT ssot_papers::ALPHA_E8_D6 (Paper 3B area-law coefficient, used by B-4 adaptive Planck density).
//! Physical states are the normalized theta_n > 0 projection of a sigma = 0.2 squeezed Gaussian in m = 0, calibrated by 2D Newton to `<alpha>_0 = 0.20` and `<P_alpha>_0 = -6.0` (~67% positive-frequency, ~96.9% stays in m = 0). Five-scale pluck: Lambda_eff(E) = Lambda_0 + (E/M_Pl,red)^4, M_Pl,red = M_PL_GEV/sqrt(8 pi); d ln a_bounce/d ln Lambda and d Phi_chord/d ln Lambda are central differences at Lambda_0 (step 0.01), Phi_chord = int_0^{chi_max} <H_beta> d chi, delta_phi_chord(E) = (dPhi/dlnLambda) ln(1 + x/Lambda_0). Only M_KK (shift 7.67e-4) is resolved directly in f64; EW/TeV/PS-3/R^2 shifts use the linear-response phase estimate (honest double-precision limit).
use crate::backend::ComputeBackend;
use crate::suites::c2_harmonic_rge::M_PL_GEV;
use crate::suites::common::{SuiteError, SuiteResult};
use sim_core::constants::ssot_papers;
use sim_core::traits::SymmetricEigensolver;
use std::f64::consts::PI;

/// Hybrid Q3 SSOT coefficient alpha_E8^(D6) (Paper 3B / B-4 adaptive Planck density).
pub const ALPHA_E8_D6: f64 = ssot_papers::ALPHA_E8_D6.0;
pub const LAMBDA0: f64 = 0.05;
pub const L_BETA: f64 = 1.6;
pub const N_BETA_GRID: usize = 15;
pub const CHORD_M_VALUES: [usize; 4] = [1, 2, 4, 8];
pub const PROBE_ALPHA: f64 = 0.2;
pub const PW_GRID: (usize, usize, usize) = (64, 4, 400);
pub const SCALE_NAMES: [&str; 5] = ["EW", "TeV", "PS-3", "R^2 inflation", "M_KK"];
pub const SCALE_ENERGIES_GEV: [f64; 5] = [246.22, 1000.0, 1.11e11, 3.0e13, 1.9166e17];
const PW_ALPHA_MIN: f64 = -2.5;
const PW_ALPHA_MAX: f64 = 1.2;
const PW_CHI_MAX: f64 = 8.0;
const PW_SIGMA: f64 = 0.2;
const PW_TARGET_ALPHA: f64 = 0.20;
const PW_TARGET_P: f64 = -6.0;
const DERIV_DLN_LAMBDA: f64 = 0.01;

/// Table 1 row ("spectrum" or "symplectic"); unused fields are f64::NAN.
#[derive(Debug, Clone)]
pub struct WdwTable1Row {
    pub kind: &'static str,
    pub label: String,
    pub m_chords: usize,
    pub n_alpha: usize,
    pub e0: f64,
    pub e1: f64,
    pub e2: f64,
    pub degeneracy_split: f64,
    pub lambda_min_hbeta: f64,
    pub lambda_min_probe: f64,
    pub lambda_min_probe_full: f64,
    pub probe_rel_change: f64,
    pub spectrum_residual: f64,
    pub dewitt_q_mean: f64,
    pub dewitt_q_drift: f64,
}

/// Table 2 row ("bounce", "q3" or "scale"); see the module docs for definitions.
#[derive(Debug, Clone)]
pub struct WdwTable2Row {
    pub kind: &'static str,
    pub label: String,
    pub kappa_q3: f64,
    pub lambda_eff: f64,
    pub energy_gev: f64,
    pub energy_over_mpl4: f64,
    pub lambda_rel_shift: f64,
    pub n_alpha: usize,
    pub m_chords: usize,
    pub a_bounce: f64,
    pub min_alpha: f64,
    pub alpha_initial: f64,
    pub p_alpha_initial: f64,
    pub positive_fraction: f64,
    pub m0_initial_fraction: f64,
    pub hbeta_initial: f64,
    pub hbeta_post_bounce_max: f64,
    pub hbeta_post_bounce_mean: f64,
    pub norm_drift: f64,
    pub time_reversal_error: f64,
    pub positive_modes: usize,
    pub theta_min_positive: f64,
    pub dln_abounce_dln_lambda: f64,
    pub delta_phi_chord: f64,
    pub chi_max: f64,
    pub phi_chord: f64,
}

type T1Rows = SuiteResult<Vec<WdwTable1Row>>;
type T2Rows = SuiteResult<Vec<WdwTable2Row>>;

fn sym_solve(
    solver: &dyn SymmetricEigensolver,
    n: usize,
    matrix: &[f64],
) -> SuiteResult<(Vec<f64>, Vec<f64>)> {
    solver
        .solve_real_symmetric(n, matrix)
        .map_err(|message| SuiteError::Eigensolver(message.to_string()))
}

// Lean4-Anchor: E8Simulator.LorentzianChord.bianchi_ix_taub_potential_nonneg
/// Bianchi IX anisotropy potential (non-negative, unique zero at the origin).
pub fn vbix(beta_plus: f64, beta_cross: f64) -> f64 {
    let s3 = 3.0_f64.sqrt();
    let term = |b: f64| (4.0 * b).exp() - 2.0 * (-2.0 * b).exp();
    term(beta_plus + s3 * beta_cross)
        + term(beta_plus - s3 * beta_cross)
        + term(-2.0 * beta_plus)
        + 3.0
}

struct Basis {
    ev: Vec<f64>,
    t: Vec<f64>,
    w: Vec<f64>,
    full_probe_min: f64,
}

fn build_basis(backend: &ComputeBackend) -> SuiteResult<Basis> {
    let solver = backend.symmetric();
    let (ng, n) = (N_BETA_GRID, N_BETA_GRID * N_BETA_GRID);
    let h = 2.0 * L_BETA / (ng as f64 + 1.0);
    let ih2 = 1.0 / (h * h);
    let mut v = Vec::with_capacity(n);
    for i in 0..ng {
        for j in 0..ng {
            v.push(vbix(
                -L_BETA + (i as f64 + 1.0) * h,
                -L_BETA + (j as f64 + 1.0) * h,
            ));
        }
    }
    let mut href = vec![0.0_f64; n * n];
    for i in 0..ng {
        for j in 0..ng {
            let p = i * ng + j;
            href[p * n + p] = 4.0 * ih2 + (2.0 / 3.0) * v[p];
            if i + 1 < ng {
                let q = p + ng;
                href[p * n + q] = -ih2;
                href[q * n + p] = -ih2;
            }
            if j + 1 < ng {
                let q = p + 1;
                href[p * n + q] = -ih2;
                href[q * n + p] = -ih2;
            }
        }
    }
    let (ev_all, vecs) = sym_solve(solver.as_ref(), n, &href)?;
    let m = CHORD_M_VALUES[CHORD_M_VALUES.len() - 1];
    let mut kin = vec![0.0_f64; m * n];
    for a in 0..m {
        for i in 0..ng {
            for j in 0..ng {
                let at = |ii: usize, jj: usize| -> f64 {
                    if ii < ng && jj < ng {
                        vecs[a * n + ii * ng + jj]
                    } else {
                        0.0
                    }
                };
                let p = i * ng + j;
                let s = 4.0 * at(i, j)
                    - at(i.wrapping_sub(1), j)
                    - at(i + 1, j)
                    - at(i, j.wrapping_sub(1))
                    - at(i, j + 1);
                kin[a * n + p] = s * ih2;
            }
        }
    }
    let (mut w, mut t) = (vec![0.0_f64; m * m], vec![0.0_f64; m * m]);
    for a in 0..m {
        for b in 0..m {
            let (mut sw, mut st) = (0.0, 0.0);
            for p in 0..n {
                sw += vecs[a * n + p] * v[p] * vecs[b * n + p];
                st += vecs[a * n + p] * kin[b * n + p];
            }
            w[a * m + b] = sw;
            t[a * m + b] = st;
        }
    }
    let sym = |x: &[f64]| -> Vec<f64> {
        (0..m * m)
            .map(|i| 0.5 * (x[i] + x[(i % m) * m + i / m]))
            .collect()
    };
    let (w, t) = (sym(&w), sym(&t));
    let fac = (2.0 / 3.0) * ((4.0 * PROBE_ALPHA).exp() - 1.0);
    for p in 0..n {
        href[p * n + p] += fac * v[p];
    }
    let (evp, _) = sym_solve(solver.as_ref(), n, &href)?;
    Ok(Basis {
        ev: ev_all[..m].to_vec(),
        t,
        w,
        full_probe_min: evp[0],
    })
}

fn lowest_hbeta_eig(
    solver: &dyn SymmetricEigensolver,
    basis: &Basis,
    m: usize,
    alpha: f64,
) -> SuiteResult<f64> {
    let fac = (2.0 / 3.0) * (4.0 * alpha).exp();
    let mut mat = vec![0.0_f64; m * m];
    for a in 0..m {
        for b in 0..m {
            mat[a * m + b] = basis.t[a * 8 + b] + fac * basis.w[a * 8 + b];
        }
    }
    let (e, _) = sym_solve(solver, m, &mat)?;
    Ok(e[0])
}

fn spectrum_row(
    solver: &dyn SymmetricEigensolver,
    basis: &Basis,
    m: usize,
) -> SuiteResult<WdwTable1Row> {
    let mut lambda_min_hbeta = f64::INFINITY;
    for k in 0..=74 {
        let val = lowest_hbeta_eig(solver, basis, m, -2.5 + k as f64 * 0.05)?;
        lambda_min_hbeta = lambda_min_hbeta.min(val);
    }
    let lambda_min_probe = lowest_hbeta_eig(solver, basis, m, PROBE_ALPHA)?;
    let mut spectrum_residual = 0.0_f64;
    for a in 0..m {
        for b in 0..m {
            let target = if a == b { basis.ev[a] } else { 0.0 };
            let diff = (basis.t[a * 8 + b] + (2.0 / 3.0) * basis.w[a * 8 + b] - target).abs();
            spectrum_residual = spectrum_residual.max(diff);
        }
    }
    Ok(WdwTable1Row {
        kind: "spectrum",
        label: format!("M={m}"),
        m_chords: m,
        n_alpha: 0,
        e0: basis.ev[0],
        e1: if m >= 2 { basis.ev[1] } else { f64::NAN },
        e2: if m >= 3 { basis.ev[2] } else { f64::NAN },
        degeneracy_split: if m >= 3 {
            (basis.ev[2] - basis.ev[1]).abs()
        } else {
            f64::NAN
        },
        lambda_min_hbeta,
        lambda_min_probe,
        lambda_min_probe_full: basis.full_probe_min,
        probe_rel_change: (lambda_min_probe - basis.full_probe_min).abs() / basis.full_probe_min,
        spectrum_residual,
        dewitt_q_mean: f64::NAN,
        dewitt_q_drift: f64::NAN,
    })
}

fn symplectic_row(basis: &Basis) -> WdwTable1Row {
    let (m, n) = (4usize, 200usize);
    let (a_min, a_max, p_chi) = (-1.0_f64, 1.0_f64, 1.0_f64);
    let da = (a_max - a_min) / n as f64;
    let om = |al: f64, a: usize, b: usize| -> f64 {
        let vsch = (-2.0 * al).exp() + 2.0 * (4.0 * al).exp() - 2.0 * LAMBDA0 * (6.0 * al).exp();
        let fac = (2.0 / 3.0) * (4.0 * al).exp();
        basis.t[a * 8 + b]
            + fac * basis.w[a * 8 + b]
            + if a == b { p_chi * p_chi - vsch } else { 0.0 }
    };
    let mut re = vec![0.0_f64; (n + 1) * m];
    let mut im = vec![0.0_f64; (n + 1) * m];
    re[0] = 1.0;
    for a in 0..m {
        re[m + a] = re[a] - 0.5 * da * da * om(a_min, a, 0);
        im[m + a] = if a == 0 { da } else { 0.0 };
    }
    for step in 1..n {
        let al = a_min + step as f64 * da;
        let (prev, cur, next) = ((step - 1) * m, step * m, (step + 1) * m);
        for a in 0..m {
            let (mut sr, mut si) = (0.0, 0.0);
            for b in 0..m {
                let o = om(al, a, b);
                sr += o * re[cur + b];
                si += o * im[cur + b];
            }
            re[next + a] = 2.0 * re[cur + a] - re[prev + a] - da * da * sr;
            im[next + a] = 2.0 * im[cur + a] - im[prev + a] - da * da * si;
        }
    }
    // Lean4-Anchor: E8Simulator.LorentzianChord.dewitt_symplectic_wronskian_conservation
    let mut qs = Vec::with_capacity(n);
    for step in 0..n {
        let mut s = 0.0;
        for a in 0..m {
            s += re[step * m + a] * im[(step + 1) * m + a]
                - im[step * m + a] * re[(step + 1) * m + a];
        }
        qs.push(s / da);
    }
    let q_mean = qs.iter().sum::<f64>() / n as f64;
    let q_drift = qs
        .iter()
        .map(|q| (q - q_mean).abs())
        .fold(0.0_f64, f64::max);
    WdwTable1Row {
        kind: "symplectic",
        label: format!("N_alpha={n} M={m} P_chi=1"),
        m_chords: m,
        n_alpha: n,
        e0: f64::NAN,
        e1: f64::NAN,
        e2: f64::NAN,
        degeneracy_split: f64::NAN,
        lambda_min_hbeta: f64::NAN,
        lambda_min_probe: f64::NAN,
        lambda_min_probe_full: f64::NAN,
        probe_rel_change: f64::NAN,
        spectrum_residual: f64::NAN,
        dewitt_q_mean: q_mean,
        dewitt_q_drift: q_drift,
    }
}

/// Table 1 rows: M = 1, 2, 4, 8 chord spectrum convergence plus the N_alpha = 200
/// symplectic DeWitt current row.
pub fn table1_rows() -> T1Rows {
    table1_rows_with(&ComputeBackend::select())
}

fn table1_rows_with(backend: &ComputeBackend) -> T1Rows {
    let basis = build_basis(backend)?;
    let solver = backend.symmetric();
    let mut rows = Vec::with_capacity(CHORD_M_VALUES.len() + 1);
    for &m in &CHORD_M_VALUES {
        rows.push(spectrum_row(solver.as_ref(), &basis, m)?);
    }
    rows.push(symplectic_row(&basis));
    Ok(rows)
}

/// Cheap playground subset (< 0.5 s): the full Table 1.
pub fn playground_rows() -> T1Rows {
    table1_rows()
}

struct Projected {
    norm2: f64,
    alpha: f64,
    p2: f64,
    m0: f64,
    p_re: Vec<f64>,
    p_im: Vec<f64>,
    c_re: Vec<f64>,
    c_im: Vec<f64>,
}

fn project_state(
    evec: &[f64],
    pos: &[usize],
    alphas: &[f64],
    h: f64,
    m_chords: usize,
    a0: f64,
    p0: f64,
) -> Projected {
    let n_alpha = alphas.len();
    let dim = n_alpha * m_chords;
    let mut re = vec![0.0_f64; dim];
    let mut im = vec![0.0_f64; dim];
    for (j, &al) in alphas.iter().enumerate() {
        let g = (-((al - a0) * (al - a0)) / (2.0 * PW_SIGMA * PW_SIGMA)).exp();
        let (s, c) = (p0 * al).sin_cos();
        re[j * m_chords] = g * c;
        im[j * m_chords] = g * s;
    }
    let norm_raw: f64 = re.iter().zip(im.iter()).map(|(r, i)| r * r + i * i).sum();
    let mut c_re = vec![0.0_f64; pos.len()];
    let mut c_im = vec![0.0_f64; pos.len()];
    let inv = if norm_raw > 0.0 {
        1.0 / norm_raw.sqrt()
    } else {
        0.0
    };
    re.iter_mut().for_each(|x| *x *= inv);
    im.iter_mut().for_each(|x| *x *= inv);
    let mut norm2 = 0.0;
    for (idx, &n) in pos.iter().enumerate() {
        let base = n * dim;
        let ev = &evec[base..base + dim];
        let cr: f64 = ev.iter().zip(re.iter()).map(|(a, b)| a * b).sum();
        let ci: f64 = ev.iter().zip(im.iter()).map(|(a, b)| a * b).sum();
        c_re[idx] = cr;
        c_im[idx] = ci;
        norm2 += cr * cr + ci * ci;
    }
    let sc = if norm2 > 0.0 { 1.0 / norm2.sqrt() } else { 0.0 };
    let mut p_re = vec![0.0_f64; dim];
    let mut p_im = vec![0.0_f64; dim];
    for (idx, &n) in pos.iter().enumerate() {
        let (cr, ci) = (c_re[idx] * sc, c_im[idx] * sc);
        c_re[idx] = cr;
        c_im[idx] = ci;
        let ev = &evec[n * dim..(n + 1) * dim];
        for ((pr, pi), vn) in p_re.iter_mut().zip(p_im.iter_mut()).zip(ev.iter()) {
            *pr += cr * vn;
            *pi += ci * vn;
        }
    }
    let (mut alpha, mut m0, mut p2) = (0.0, 0.0, 0.0);
    for (j, &al) in alphas.iter().enumerate() {
        let base = j * m_chords;
        let mut d = 0.0;
        for a in 0..m_chords {
            let i = base + a;
            d += p_re[i] * p_re[i] + p_im[i] * p_im[i];
            let (rp, ip) = if j + 1 < n_alpha {
                (p_re[i + m_chords], p_im[i + m_chords])
            } else {
                (0.0, 0.0)
            };
            let (rm, im_) = if j > 0 {
                (p_re[i - m_chords], p_im[i - m_chords])
            } else {
                (0.0, 0.0)
            };
            p2 += p_re[i] * (ip - im_) / (2.0 * h) - p_im[i] * (rp - rm) / (2.0 * h);
        }
        alpha += al * d;
        m0 += p_re[base] * p_re[base] + p_im[base] * p_im[base];
    }
    Projected {
        norm2,
        alpha,
        p2,
        m0,
        p_re,
        p_im,
        c_re,
        c_im,
    }
}

#[allow(clippy::too_many_arguments)]
fn spectral_state(
    chi: f64,
    evec: &[f64],
    pos: &[usize],
    wpos: &[f64],
    c_re: &[f64],
    c_im: &[f64],
    out_re: &mut [f64],
    out_im: &mut [f64],
) {
    let dim = out_re.len();
    out_re.fill(0.0);
    out_im.fill(0.0);
    for (idx, &n) in pos.iter().enumerate() {
        let ph = wpos[idx] * chi;
        let (sn, cs) = ph.sin_cos();
        let (rr, ri) = (
            c_re[idx] * cs + c_im[idx] * sn,
            c_im[idx] * cs - c_re[idx] * sn,
        );
        let base = n * dim;
        for i in 0..dim {
            let vn = evec[base + i];
            out_re[i] += rr * vn;
            out_im[i] += ri * vn;
        }
    }
}

fn expect_alpha(alphas: &[f64], m_chords: usize, re: &[f64], im: &[f64]) -> f64 {
    let mut s = 0.0;
    for (j, &al) in alphas.iter().enumerate() {
        let mut d = 0.0;
        for a in 0..m_chords {
            let i = j * m_chords + a;
            d += re[i] * re[i] + im[i] * im[i];
        }
        s += al * d;
    }
    s
}

fn expect_hbeta(hb_all: &[f64], n_alpha: usize, m_chords: usize, re: &[f64], im: &[f64]) -> f64 {
    let mut s = 0.0;
    let stride = m_chords * m_chords;
    for j in 0..n_alpha {
        let hb = &hb_all[j * stride..(j + 1) * stride];
        for a in 0..m_chords {
            for b in 0..m_chords {
                let (ia, ib) = (j * m_chords + a, j * m_chords + b);
                s += hb[a * m_chords + b] * (re[ia] * re[ib] + im[ia] * im[ib]);
            }
        }
    }
    s
}

#[allow(clippy::too_many_arguments)]
fn pw_run(
    solver: &dyn SymmetricEigensolver,
    basis: &Basis,
    kappa_q3: f64,
    lambda0: f64,
    delta_lambda: f64,
    grid: (usize, usize, usize),
) -> SuiteResult<WdwTable2Row> {
    let (n_alpha, m_chords, n_chi) = grid;
    if !(8..=512).contains(&n_alpha) || !(2..=8).contains(&m_chords) || n_chi < 32 {
        return Err(SuiteError::InvalidInput(
            "Page-Wootters grid out of supported range".to_string(),
        ));
    }
    let h = (PW_ALPHA_MAX - PW_ALPHA_MIN) / (n_alpha as f64 + 1.0);
    let alphas: Vec<f64> = (0..n_alpha)
        .map(|j| PW_ALPHA_MIN + (j as f64 + 1.0) * h)
        .collect();
    let dim = n_alpha * m_chords;
    let stride = m_chords * m_chords;
    let mut hb_all = vec![0.0_f64; n_alpha * stride];
    let mut theta = vec![0.0_f64; dim * dim];
    for (j, &al) in alphas.iter().enumerate() {
        let fac = (2.0 / 3.0) * (4.0 * al).exp();
        let vsch = (-2.0 * al).exp() + 2.0 * (4.0 * al).exp()
            - 2.0 * (lambda0 + delta_lambda) * (6.0 * al).exp()
            + kappa_q3 * ALPHA_E8_D6 * (2.0 * al).exp();
        for a in 0..m_chords {
            for b in 0..m_chords {
                let hb = basis.t[a * 8 + b] + fac * basis.w[a * 8 + b];
                hb_all[j * stride + a * m_chords + b] = hb;
                let (p, q) = (j * m_chords + a, j * m_chords + b);
                theta[p * dim + q] -= hb;
                if a == b {
                    theta[p * dim + q] += 2.0 / (h * h) + vsch;
                }
            }
        }
        if j + 1 < n_alpha {
            for a in 0..m_chords {
                let (p, q) = (j * m_chords + a, (j + 1) * m_chords + a);
                theta[p * dim + q] -= 1.0 / (h * h);
                theta[q * dim + p] -= 1.0 / (h * h);
            }
        }
    }
    let (ev, evec) = sym_solve(solver, dim, &theta)?;
    let pos: Vec<usize> = (0..dim).filter(|&i| ev[i] > 0.0).collect();
    if pos.is_empty() {
        return Err(SuiteError::Numeric(
            "no positive-frequency modes in Page-Wootters operator".to_string(),
        ));
    }
    let theta_min_positive = ev[pos[0]];
    let proj = |a: f64, p: f64| project_state(&evec, &pos, &alphas, h, m_chords, a, p);
    let (mut ra0, mut rp0) = (0.254_f64, -4.93_f64);
    for _ in 0..12 {
        let pr = proj(ra0, rp0);
        let (f1, f2) = (pr.alpha - PW_TARGET_ALPHA, pr.p2 - PW_TARGET_P);
        if f1.abs() < 1.0e-12 && f2.abs() < 1.0e-12 {
            break;
        }
        let st = 1.0e-5_f64;
        let pa = proj(ra0 + st, rp0);
        let pb = proj(ra0, rp0 + st);
        let det = ((pa.alpha - pr.alpha) * (pb.p2 - pr.p2)
            - (pb.alpha - pr.alpha) * (pa.p2 - pr.p2))
            / (st * st);
        if !det.is_finite() || det.abs() < 1.0e-20 {
            return Err(SuiteError::Numeric(
                "Page-Wootters calibration Jacobian is singular".to_string(),
            ));
        }
        ra0 -= (f1 * (pb.p2 - pr.p2) - f2 * (pb.alpha - pr.alpha)) / st / det;
        rp0 -= ((pa.alpha - pr.alpha) * f2 - f1 * (pa.p2 - pr.p2)) / st / det;
    }
    let ini = proj(ra0, rp0);
    if !((ini.alpha - PW_TARGET_ALPHA).abs() < 1.0e-8 && (ini.p2 - PW_TARGET_P).abs() < 1.0e-8) {
        return Err(SuiteError::Numeric(
            "Page-Wootters initial-state calibration did not converge".to_string(),
        ));
    }
    let wpos: Vec<f64> = pos.iter().map(|&i| ev[i].sqrt()).collect();
    let (c_re, c_im) = (ini.c_re.clone(), ini.c_im.clone());
    let hb_init = expect_hbeta(&hb_all, n_alpha, m_chords, &ini.p_re, &ini.p_im);
    let dt = PW_CHI_MAX / n_chi as f64;
    let (mut sample_alpha, mut sample_hb) = (vec![0.0_f64; n_chi + 1], vec![0.0_f64; n_chi + 1]);
    let (mut re, mut im) = (vec![0.0_f64; dim], vec![0.0_f64; dim]);
    let state_at = |chi: f64, r: &mut [f64], i: &mut [f64]| {
        spectral_state(chi, &evec, &pos, &wpos, &c_re, &c_im, r, i);
    };
    let mut norm_drift = 0.0_f64;
    for s in 0..=n_chi {
        state_at(s as f64 * dt, &mut re, &mut im);
        sample_alpha[s] = expect_alpha(&alphas, m_chords, &re, &im);
        sample_hb[s] = expect_hbeta(&hb_all, n_alpha, m_chords, &re, &im);
        let n2: f64 = re.iter().zip(im.iter()).map(|(r, i)| r * r + i * i).sum();
        norm_drift = norm_drift.max((n2 - 1.0).abs());
    }
    let mut imin = 1;
    for s in 2..n_chi {
        if sample_alpha[s] < sample_alpha[imin] {
            imin = s;
        }
    }
    let (y0, y1, y2) = (
        sample_alpha[imin - 1],
        sample_alpha[imin],
        sample_alpha[imin + 1],
    );
    let denom = y0 - 2.0 * y1 + y2;
    let (min_chi, min_alpha) = if denom > 0.0 {
        (
            (imin as f64 + 0.5 * (y0 - y2) / denom) * dt,
            y1 - (y2 - y0) * (y2 - y0) / (8.0 * denom),
        )
    } else {
        (imin as f64 * dt, y1)
    };
    let post: Vec<f64> = sample_hb
        .iter()
        .enumerate()
        .filter(|(s, _)| *s as f64 * dt > min_chi)
        .map(|(_, v)| *v)
        .collect();
    let (hb_post_max, hb_post_mean) = if post.is_empty() {
        (f64::NAN, f64::NAN)
    } else {
        (
            post.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            post.iter().sum::<f64>() / post.len() as f64,
        )
    };
    let phi_chord = dt * (sample_hb.iter().sum::<f64>() - 0.5 * (sample_hb[0] + sample_hb[n_chi]));
    let (mut fwd_re, mut fwd_im) = (vec![0.0_f64; dim], vec![0.0_f64; dim]);
    state_at(PW_CHI_MAX, &mut fwd_re, &mut fwd_im);
    let (mut back_re, mut back_im) = (vec![0.0_f64; dim], vec![0.0_f64; dim]);
    for (idx, &n) in pos.iter().enumerate() {
        let base = n * dim;
        let ev = &evec[base..base + dim];
        let fr: f64 = ev.iter().zip(fwd_re.iter()).map(|(a, b)| a * b).sum();
        let fi: f64 = ev.iter().zip(fwd_im.iter()).map(|(a, b)| a * b).sum();
        let (sn, cs) = (wpos[idx] * PW_CHI_MAX).sin_cos();
        let (rr, ri) = (fr * cs - fi * sn, fr * sn + fi * cs);
        for i in 0..dim {
            let vn = evec[base + i];
            back_re[i] += rr * vn;
            back_im[i] += ri * vn;
        }
    }
    let (mut diff2, mut norm2) = (0.0_f64, 0.0_f64);
    for i in 0..dim {
        let (dr, di) = (back_re[i] - ini.p_re[i], back_im[i] - ini.p_im[i]);
        diff2 += dr * dr + di * di;
        norm2 += ini.p_re[i] * ini.p_re[i] + ini.p_im[i] * ini.p_im[i];
    }
    let trev_err = if norm2 > 0.0 {
        (diff2 / norm2).sqrt()
    } else {
        f64::NAN
    };
    Ok(WdwTable2Row {
        kind: "",
        label: String::new(),
        kappa_q3: 0.0,
        lambda_eff: 0.0,
        energy_gev: 0.0,
        energy_over_mpl4: 0.0,
        lambda_rel_shift: 0.0,
        n_alpha,
        m_chords,
        a_bounce: min_alpha.exp(),
        min_alpha,
        alpha_initial: ini.alpha,
        p_alpha_initial: ini.p2,
        positive_fraction: ini.norm2,
        m0_initial_fraction: ini.m0,
        hbeta_initial: hb_init,
        hbeta_post_bounce_max: hb_post_max,
        hbeta_post_bounce_mean: hb_post_mean,
        norm_drift,
        time_reversal_error: trev_err,
        positive_modes: pos.len(),
        theta_min_positive,
        dln_abounce_dln_lambda: 0.0,
        delta_phi_chord: 0.0,
        chi_max: PW_CHI_MAX,
        phi_chord,
    })
}

/// Reduced Planck mass M_Pl,red = M_PL_GEV / sqrt(8 pi) in GeV.
pub fn m_pl_reduced_gev() -> f64 {
    M_PL_GEV / (8.0 * PI).sqrt()
}

/// Table 2 rows at full resolution: bounce baseline, hybrid Q3 on/off, and five scales.
pub fn table2_rows() -> T2Rows {
    table2_rows_with(&ComputeBackend::select(), PW_GRID)
}

/// Reduced-grid Table 2 for the cheap lock (e.g. 48, 4, 200).
pub fn table2_grid(n_alpha: usize, m_chords: usize, n_chi: usize) -> T2Rows {
    table2_rows_with(&ComputeBackend::select(), (n_alpha, m_chords, n_chi))
}

fn table2_rows_with(backend: &ComputeBackend, grid: (usize, usize, usize)) -> T2Rows {
    let basis = build_basis(backend)?;
    let solver = backend.symmetric();
    let run = |kappa: f64, lam: f64, dl: f64| pw_run(solver.as_ref(), &basis, kappa, lam, dl, grid);
    let mut base = run(0.0, LAMBDA0, 0.0)?;
    let mut q3 = run(1.0, LAMBDA0, 0.0)?;
    let plus = run(0.0, LAMBDA0 * DERIV_DLN_LAMBDA.exp(), 0.0)?;
    let minus = run(0.0, LAMBDA0 * (-DERIV_DLN_LAMBDA).exp(), 0.0)?;
    let dln_a = (plus.a_bounce.ln() - minus.a_bounce.ln()) / (2.0 * DERIV_DLN_LAMBDA);
    let dphi_dln = (plus.phi_chord - minus.phi_chord) / (2.0 * DERIV_DLN_LAMBDA);
    base.kind = "bounce";
    base.label = "Q3 off baseline".to_string();
    base.lambda_eff = LAMBDA0;
    base.dln_abounce_dln_lambda = dln_a;
    q3.kind = "q3";
    q3.label = "Q3 on (kappa_Q3=1)".to_string();
    q3.kappa_q3 = 1.0;
    q3.lambda_eff = LAMBDA0;
    q3.dln_abounce_dln_lambda = dln_a;
    q3.delta_phi_chord = q3.phi_chord - base.phi_chord;
    let mut rows = vec![base, q3];
    let mpl_red = m_pl_reduced_gev();
    for (&name, &energy) in SCALE_NAMES.iter().zip(SCALE_ENERGIES_GEV.iter()) {
        let x = (energy / mpl_red).powi(4);
        let rel = x / LAMBDA0;
        let mut row = run(0.0, LAMBDA0, x)?;
        row.kind = "scale";
        row.label = format!("{name} ({energy:e} GeV)");
        row.lambda_eff = LAMBDA0 + x;
        row.energy_gev = energy;
        row.energy_over_mpl4 = x;
        row.lambda_rel_shift = rel;
        row.dln_abounce_dln_lambda = dln_a;
        row.delta_phi_chord = dphi_dln * rel.ln_1p();
        rows.push(row);
    }
    Ok(rows)
}
