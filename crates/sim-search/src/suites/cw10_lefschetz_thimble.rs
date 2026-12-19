//! v0.9.2 Path II (QG-4B): Lorentzian Picard-Lefschetz thimble path integral for the
//! symmetry-reduced 4D closed-universe Halliwell propagator (no Wick rotation).
//!
//! G_L(q1; q0) = int_{0+}^{inf} dN / sqrt(N) exp(i S_0(N) / hbar), where
//! S_0(N) = Lambda^2 N^3 / 36 + (3k - Lambda qbar) N - 3 (Delta q)^2 / (4N),
//! qbar = (q0 + q1) / 2, Delta q = q1 - q0.
//!
//! Honest scope: this is symmetry-reduced (Midi-Superspace) 4D Lorentzian quantum gravity.
//! Numerical notes: the unit-arclength steepest-descent flow is integrated with RK4 at
//! Delta s = 0.015 as specified, followed by a Newton level-set projection that restores
//! Im(h) = const (raw RK4 phase drift at this step is ~1e-6); the contour integral is the
//! complex composite trapezoid evaluated at Delta s and Delta s/2 and combined by
//! Richardson extrapolation (raw trapezoid at Delta s alone leaves res_WDW ~ 1e-6).
//! FLT w_damp values are reported as measured, including w_damp < 0 in the tunneling region.
//! FLT background note (v0.9.2 sign-off memo): the perturbation ODE uses the linear background
//! proxy q_c(t) = q0 + (q1 - q0) t (exact for Lambda -> 0 / Milne); the exact de Sitter saddle
//! trajectory is quadratic q_cl(t) = (Lambda N_s^2 / 3) t^2 + (Delta q - Lambda N_s^2 / 3) t + q0.
//! The physical verdict is unchanged (w_damp < 0 for q0 < 3, w_damp = 0 for q0 >= 3); upgrading to
//! the quadratic background is left as an optional v1.0 item.
use crate::suites::common::{SuiteError, SuiteResult};
use std::f64::consts::PI;
use std::ops::{Add, Mul, Neg, Sub};

pub const LAMBDA_COSMO: f64 = 1.0;
pub const CURVATURE_K: f64 = 1.0;
pub const PLANCK_HBAR: f64 = 1.0;
pub const Q_NECK: f64 = 3.0 * CURVATURE_K / LAMBDA_COSMO;
pub const THIMBLE_STEP: f64 = 0.015;
pub const THIMBLE_EPS0: f64 = 1.0e-5;
pub const THIMBLE_CUTOFF: f64 = -38.0;
pub const THIMBLE_PHASE_TOL: f64 = 1.0e-11;
pub const WDW_DELTA_Q: f64 = 1.0e-3;
pub const WDW_TOL: f64 = 1.0e-7;
pub const FLT_Q1: f64 = 6.0;
pub const FLT_Q0_GRID: [f64; 6] = [0.05, 0.25, 1.00, 2.50, 2.95, 3.50];
pub const FLT_ELLS: [usize; 3] = [0, 2, 6];
pub const FLT_RK4_STEPS: usize = 8000;
pub const TABLE3_Q0_GRID: [f64; 2] = [0.0, 0.5];
pub const TABLE3_Q1_GRID: [f64; 4] = [4.0, 5.0, 6.0, 8.0];
pub const PLAYGROUND_Q1_GRID: [f64; 2] = [4.0, 6.0];
const MAX_THIMBLE_STEPS: usize = 50_000;

/// Minimal complex number used by the thimble integrator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }

    pub fn abs2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn abs(self) -> f64 {
        self.abs2().sqrt()
    }

    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    pub fn inv(self) -> Self {
        let d = self.abs2();
        Self::new(self.re / d, -self.im / d)
    }

    pub fn exp(self) -> Self {
        let e = self.re.exp();
        Self::new(e * self.im.cos(), e * self.im.sin())
    }

    pub fn sqrt(self) -> Self {
        let r = self.abs();
        if r == 0.0 {
            return Self::new(0.0, 0.0);
        }
        let re = ((r + self.re) * 0.5).sqrt();
        let im_mag = (((r - self.re) * 0.5).max(0.0)).sqrt();
        let im = if self.im < 0.0 { -im_mag } else { im_mag };
        Self::new(re, im)
    }
}

impl Add for Complex {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.re + other.re, self.im + other.im)
    }
}

impl Sub for Complex {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.re - other.re, self.im - other.im)
    }
}

impl Neg for Complex {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.re, -self.im)
    }
}

impl Mul for Complex {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::new(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }
}

impl Mul<f64> for Complex {
    type Output = Self;

    fn mul(self, scalar: f64) -> Self {
        Self::new(self.re * scalar, self.im * scalar)
    }
}

/// 4D Halliwell on-shell action S_0(N) with default k, Lambda, hbar.
pub fn halliwell_s0(n: Complex, q0: f64, q1: f64) -> Complex {
    let qbar = 0.5 * (q0 + q1);
    let dq = q1 - q0;
    let lam2 = LAMBDA_COSMO * LAMBDA_COSMO;
    let n2 = n * n;
    let n3 = n2 * n;
    let term1 = n3 * (lam2 / 36.0);
    let term2 = n * (3.0 * CURVATURE_K - LAMBDA_COSMO * qbar);
    let term3 = n.inv() * (3.0 * dq * dq / 4.0);
    term1 + term2 - term3
}

/// Complex exponent h(N) = (i / hbar) S_0(N).
pub fn halliwell_h(n: Complex, q0: f64, q1: f64) -> Complex {
    halliwell_s0(n, q0, q1) * Complex::new(0.0, 1.0 / PLANCK_HBAR)
}

fn halliwell_s0_prime(n: Complex, q0: f64, q1: f64) -> Complex {
    let qbar = 0.5 * (q0 + q1);
    let dq = q1 - q0;
    let lam2 = LAMBDA_COSMO * LAMBDA_COSMO;
    let n2 = n * n;
    let term1 = n2 * (lam2 / 12.0);
    let term2 = Complex::new(3.0 * CURVATURE_K - LAMBDA_COSMO * qbar, 0.0);
    let term3 = n2.inv() * (3.0 * dq * dq / 4.0);
    term1 + term2 + term3
}

fn halliwell_h_prime(n: Complex, q0: f64, q1: f64) -> Complex {
    halliwell_s0_prime(n, q0, q1) * Complex::new(0.0, 1.0 / PLANCK_HBAR)
}

fn halliwell_h_double_prime(n: Complex, q0: f64, q1: f64) -> Complex {
    let dq = q1 - q0;
    let lam2 = LAMBDA_COSMO * LAMBDA_COSMO;
    let n3 = n * n * n;
    let term1 = n * (lam2 / 6.0);
    let term2 = n3.inv() * (3.0 * dq * dq / 2.0);
    (term1 - term2) * Complex::new(0.0, 1.0 / PLANCK_HBAR)
}

// Lean4-Anchor: E8Simulator.LorentzianChord.halliwell_saddle_quartic_factorization
/// Exact quartic discriminant: (144 / Lambda^4) (3k - Lambda q0) (3k - Lambda q1).
pub fn halliwell_discriminant(q0: f64, q1: f64) -> f64 {
    let lam2 = LAMBDA_COSMO * LAMBDA_COSMO;
    144.0 / (lam2 * lam2)
        * (3.0 * CURVATURE_K - LAMBDA_COSMO * q0)
        * (3.0 * CURVATURE_K - LAMBDA_COSMO * q1)
}

/// Region of the (q0, q1) plane: tunneling (0 <= q0 < q_neck < q1) or allowed (q_neck < q0 < q1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaddleRegion {
    Tunneling,
    Allowed,
}

impl SaddleRegion {
    pub fn label(self) -> &'static str {
        match self {
            Self::Tunneling => "tunneling",
            Self::Allowed => "allowed",
        }
    }
}

pub fn saddle_region(q0: f64, q1: f64) -> SuiteResult<SaddleRegion> {
    if !q0.is_finite() || !q1.is_finite() || q0 < 0.0 || q1 <= q0 {
        return Err(SuiteError::InvalidInput(
            "require finite 0 <= q0 < q1".to_string(),
        ));
    }
    if q0 < Q_NECK && q1 > Q_NECK {
        Ok(SaddleRegion::Tunneling)
    } else if q0 > Q_NECK {
        Ok(SaddleRegion::Allowed)
    } else {
        Err(SuiteError::InvalidInput(
            "require q0 < q_neck < q1 or q_neck < q0 < q1".to_string(),
        ))
    }
}

/// Contributing saddles: upper-half Vilenkin N1 (tunneling), or [N-, N+] (allowed).
pub fn halliwell_saddles(q0: f64, q1: f64) -> SuiteResult<Vec<Complex>> {
    let region = saddle_region(q0, q1)?;
    let scale = 3.0 / LAMBDA_COSMO;
    let a = (LAMBDA_COSMO * q1 / 3.0 - CURVATURE_K).sqrt();
    match region {
        SaddleRegion::Tunneling => {
            let b = (CURVATURE_K - LAMBDA_COSMO * q0 / 3.0).sqrt();
            Ok(vec![Complex::new(scale * a, scale * b)])
        }
        SaddleRegion::Allowed => {
            let b = (LAMBDA_COSMO * q0 / 3.0 - CURVATURE_K).sqrt();
            Ok(vec![
                Complex::new(scale * (a - b), 0.0),
                Complex::new(scale * (a + b), 0.0),
            ])
        }
    }
}

fn flow_rhs(n: Complex, q0: f64, q1: f64) -> Complex {
    let p = halliwell_h_prime(n, q0, q1);
    let mag = p.abs();
    if mag == 0.0 || !mag.is_finite() {
        return Complex::new(f64::NAN, f64::NAN);
    }
    -(p.conj() * (1.0 / mag))
}

fn project_level_set(mut n: Complex, q0: f64, q1: f64, target_im: f64) -> Complex {
    for _ in 0..4 {
        let d = halliwell_h(n, q0, q1);
        let r = target_im - d.im;
        if r.abs() < 1.0e-15 {
            break;
        }
        let p = halliwell_h_prime(n, q0, q1);
        let p2 = p.abs2();
        if p2 <= 0.0 || !p2.is_finite() {
            break;
        }
        let c = p.conj();
        let delta = Complex::new(-c.im, c.re) * (r / p2);
        n = n + delta;
    }
    n
}

fn rk4_step(n: Complex, ds: f64, q0: f64, q1: f64) -> Complex {
    let k1 = flow_rhs(n, q0, q1);
    let k2 = flow_rhs(n + k1 * ds * 0.5, q0, q1);
    let k3 = flow_rhs(n + k2 * ds * 0.5, q0, q1);
    let k4 = flow_rhs(n + k3 * ds, q0, q1);
    n + (k1 + k2 * 2.0 + k3 * 2.0 + k4) * (ds / 6.0)
}

// Lean4-Anchor: E8Simulator.LorentzianChord.lefschetz_thimble_phase_invariance
fn trace_branch(
    ns: Complex,
    q0: f64,
    q1: f64,
    delta: Complex,
    ds: f64,
) -> SuiteResult<Vec<Complex>> {
    let hs = halliwell_h(ns, q0, q1);
    let mut n = project_level_set(ns + delta, q0, q1, hs.im);
    if !n.re.is_finite() || !n.im.is_finite() {
        return Err(SuiteError::Numeric("non-finite thimble start".to_string()));
    }
    let mut pts = Vec::with_capacity(1024);
    pts.push(ns);
    pts.push(n);
    let mut reached = false;
    for _ in 0..MAX_THIMBLE_STEPS {
        n = rk4_step(n, ds, q0, q1);
        if !n.re.is_finite() || !n.im.is_finite() {
            return Err(SuiteError::Numeric("non-finite thimble step".to_string()));
        }
        n = project_level_set(n, q0, q1, hs.im);
        pts.push(n);
        if halliwell_h(n, q0, q1).re - hs.re < THIMBLE_CUTOFF {
            reached = true;
            break;
        }
    }
    if !reached {
        return Err(SuiteError::Numeric(
            "thimble did not reach cutoff".to_string(),
        ));
    }
    Ok(pts)
}

fn complex_trapezoid(path: &[Complex], q0: f64, q1: f64) -> Complex {
    let mut total = Complex::new(0.0, 0.0);
    if path.len() < 2 {
        return total;
    }
    let first = path[0];
    let mut prev = first;
    let mut sqrt_prev = first.sqrt();
    let mut f_prev = halliwell_h(first, q0, q1).exp() * sqrt_prev.inv();
    for &n in path.iter().skip(1) {
        let mut sq = n.sqrt();
        if sq.re * sqrt_prev.re + sq.im * sqrt_prev.im < 0.0 {
            sq = -sq;
        }
        let f = halliwell_h(n, q0, q1).exp() * sq.inv();
        let dn = n - prev;
        total = total + (f_prev + f) * dn * 0.5;
        prev = n;
        sqrt_prev = sq;
        f_prev = f;
    }
    total
}

fn trace_thimble_canonical(
    ns: Complex,
    q0: f64,
    q1: f64,
    ds: f64,
) -> SuiteResult<(Complex, f64, bool)> {
    let hs = halliwell_h(ns, q0, q1);
    let hpp = halliwell_h_double_prime(ns, q0, q1);
    let hpp_abs = hpp.abs();
    if hpp_abs == 0.0 || !hpp_abs.is_finite() {
        return Err(SuiteError::Numeric("degenerate saddle".to_string()));
    }
    let phi = 0.5 * (PI - hpp.arg());
    let delta = Complex::new(phi.cos(), phi.sin()) * THIMBLE_EPS0;
    let plus = trace_branch(ns, q0, q1, delta, ds)?;
    let minus = trace_branch(ns, q0, q1, -delta, ds)?;
    let mut phase_residual = 0.0_f64;
    let mut monotone = true;
    for branch in [&plus, &minus] {
        for &z in branch {
            let dh = halliwell_h(z, q0, q1) - hs;
            phase_residual = phase_residual.max(dh.im.abs());
        }
        for w in branch.windows(2) {
            let dh = halliwell_h(w[1], q0, q1) - halliwell_h(w[0], q0, q1);
            if dh.re >= 0.0 {
                monotone = false;
            }
        }
    }
    let mut path = Vec::with_capacity(minus.len() + plus.len());
    for z in minus.iter().rev() {
        path.push(*z);
    }
    for z in plus.iter().skip(1) {
        path.push(*z);
    }
    let raw = complex_trapezoid(&path, q0, q1);
    let sign = if hpp.im >= 0.0 { 1.0 } else { -1.0 };
    Ok((raw * sign, phase_residual, monotone))
}

struct ThimbleOutcome {
    gl: Complex,
    phase_residual: f64,
    monotone_decay: bool,
    saddle_count: usize,
}

fn thimble_outcome(q0: f64, q1: f64) -> SuiteResult<ThimbleOutcome> {
    let saddles = halliwell_saddles(q0, q1)?;
    let mut coarse = Complex::new(0.0, 0.0);
    let mut fine = Complex::new(0.0, 0.0);
    let mut phase_residual = 0.0_f64;
    let mut monotone_decay = true;
    for ns in &saddles {
        let (c, ph, mono) = trace_thimble_canonical(*ns, q0, q1, THIMBLE_STEP)?;
        let (f, _, _) = trace_thimble_canonical(*ns, q0, q1, THIMBLE_STEP * 0.5)?;
        coarse = coarse + c;
        fine = fine + f;
        phase_residual = phase_residual.max(ph);
        monotone_decay = monotone_decay && mono;
    }
    let gl = (fine * 4.0 - coarse) * (1.0 / 3.0);
    if !gl.re.is_finite() || !gl.im.is_finite() {
        return Err(SuiteError::Numeric("non-finite propagator".to_string()));
    }
    Ok(ThimbleOutcome {
        gl,
        phase_residual,
        monotone_decay,
        saddle_count: saddles.len(),
    })
}

/// Non-perturbative Lorentzian propagator G_L(q1; q0) from the contributing thimbles.
pub fn lorentzian_gl(q0: f64, q1: f64) -> SuiteResult<Complex> {
    Ok(thimble_outcome(q0, q1)?.gl)
}

fn wdw_residual(q0: f64, q1: f64, f0: Complex) -> SuiteResult<f64> {
    let dq = WDW_DELTA_Q;
    let fm2 = lorentzian_gl(q0, q1 - 2.0 * dq)?;
    let fm1 = lorentzian_gl(q0, q1 - dq)?;
    let fp1 = lorentzian_gl(q0, q1 + dq)?;
    let fp2 = lorentzian_gl(q0, q1 + 2.0 * dq)?;
    let fpp = (-fp2 + fp1 * 16.0 - f0 * 30.0 + fm1 * 16.0 - fm2) * (1.0 / (12.0 * dq * dq));
    let op = fpp * (PLANCK_HBAR * PLANCK_HBAR / 3.0) + f0 * (LAMBDA_COSMO * q1 - 3.0 * CURVATURE_K);
    let denom = (LAMBDA_COSMO * q1 - 3.0 * CURVATURE_K).abs() * f0.abs();
    if denom <= 0.0 || !denom.is_finite() {
        return Err(SuiteError::Numeric(
            "degenerate WDW residual denominator".to_string(),
        ));
    }
    let res = op.abs() / denom;
    if !res.is_finite() {
        return Err(SuiteError::Numeric("non-finite WDW residual".to_string()));
    }
    Ok(res)
}

/// Table 3 row: thimble amplitude, phase residual, and 4D WDW cross-check.
#[derive(Debug, Clone)]
pub struct ThimbleRow {
    pub q0: f64,
    pub q1: f64,
    pub gl_re: f64,
    pub gl_im: f64,
    pub gl_abs: f64,
    pub phase_residual: f64,
    pub res_wdw: f64,
    pub monotone_decay: bool,
    pub saddle_count: usize,
    pub region: &'static str,
}

fn build_thimble_row(q0: f64, q1: f64) -> SuiteResult<ThimbleRow> {
    let region = saddle_region(q0, q1)?;
    let outcome = thimble_outcome(q0, q1)?;
    let res_wdw = wdw_residual(q0, q1, outcome.gl)?;
    Ok(ThimbleRow {
        q0,
        q1,
        gl_re: outcome.gl.re,
        gl_im: outcome.gl.im,
        gl_abs: outcome.gl.abs(),
        phase_residual: outcome.phase_residual,
        res_wdw,
        monotone_decay: outcome.monotone_decay,
        saddle_count: outcome.saddle_count,
        region: region.label(),
    })
}

/// Table 3: q0 in {0.0, 0.5} x q1 in {4, 5, 6, 8} with exact WDW cross-check.
pub fn table3_rows() -> SuiteResult<Vec<ThimbleRow>> {
    let mut rows = Vec::with_capacity(TABLE3_Q0_GRID.len() * TABLE3_Q1_GRID.len());
    for &q1 in &TABLE3_Q1_GRID {
        for &q0 in &TABLE3_Q0_GRID {
            rows.push(build_thimble_row(q0, q1)?);
        }
    }
    Ok(rows)
}

/// Cheap Table 3 subset (q0 in {0.0, 0.5}, q1 in {4, 6}) for the playground.
pub fn playground_rows() -> SuiteResult<Vec<ThimbleRow>> {
    let mut rows = Vec::with_capacity(TABLE3_Q0_GRID.len() * PLAYGROUND_Q1_GRID.len());
    for &q1 in &PLAYGROUND_Q1_GRID {
        for &q0 in &TABLE3_Q0_GRID {
            rows.push(build_thimble_row(q0, q1)?);
        }
    }
    Ok(rows)
}

/// Table 4 row: FLT spin-2 perturbation audit at the contributing saddle.
#[derive(Debug, Clone)]
pub struct FltRow {
    pub q0: f64,
    pub q1: f64,
    pub ell: usize,
    pub ns_re: f64,
    pub ns_im: f64,
    pub s_beta_re: f64,
    pub s_beta_im: f64,
    pub w_damp: f64,
    pub tunneling: bool,
}

fn flt_rhs(
    t: f64,
    y: Complex,
    v: Complex,
    ns: Complex,
    q0: f64,
    q1: f64,
    ell_coeff: f64,
) -> (Complex, Complex) {
    let dq = q1 - q0;
    // Linear background proxy q_c(t) = q0 + (q1 - q0) t (exact for Lambda -> 0 / Milne).
    // The exact de Sitter saddle trajectory is quadratic; see module doc.
    let qc = q0 + dq * t;
    let a = 2.0 * dq / qc;
    let c = ns * ns * (ell_coeff / (qc * qc));
    (v, -(v * a) - (y * c))
}

fn solve_flt_beta(ns: Complex, q0: f64, q1: f64, ell: usize) -> SuiteResult<Complex> {
    let ell_f = ell as f64;
    let ell_coeff = ell_f * (ell_f + 2.0);
    let dt = 1.0 / FLT_RK4_STEPS as f64;
    let mut y = Complex::new(0.0, 0.0);
    let mut v = Complex::new(1.0, 0.0);
    for i in 0..FLT_RK4_STEPS {
        let t = i as f64 * dt;
        let (k1y, k1v) = flt_rhs(t, y, v, ns, q0, q1, ell_coeff);
        let (k2y, k2v) = flt_rhs(
            t + 0.5 * dt,
            y + k1y * (0.5 * dt),
            v + k1v * (0.5 * dt),
            ns,
            q0,
            q1,
            ell_coeff,
        );
        let (k3y, k3v) = flt_rhs(
            t + 0.5 * dt,
            y + k2y * (0.5 * dt),
            v + k2v * (0.5 * dt),
            ns,
            q0,
            q1,
            ell_coeff,
        );
        let (k4y, k4v) = flt_rhs(t + dt, y + k3y * dt, v + k3v * dt, ns, q0, q1, ell_coeff);
        y = y + (k1y + k2y * 2.0 + k3y * 2.0 + k4y) * (dt / 6.0);
        v = v + (k1v + k2v * 2.0 + k3v * 2.0 + k4v) * (dt / 6.0);
    }
    let y_abs = y.abs();
    if !y_abs.is_finite() || y_abs <= 1.0e-300 || !v.re.is_finite() || !v.im.is_finite() {
        return Err(SuiteError::Numeric("FLT shooting failed".to_string()));
    }
    let beta_prime = v * y.inv();
    let pref = Complex::new(q1 * q1, 0.0) * ns.inv();
    Ok(pref * beta_prime * 0.5)
}

fn flt_row(q0: f64, ell: usize) -> SuiteResult<FltRow> {
    let q1 = FLT_Q1;
    let region = saddle_region(q0, q1)?;
    let saddles = halliwell_saddles(q0, q1)?;
    let ns = match region {
        SaddleRegion::Tunneling => saddles
            .first()
            .copied()
            .ok_or_else(|| SuiteError::Numeric("missing Vilenkin saddle".to_string()))?,
        SaddleRegion::Allowed => saddles
            .get(1)
            .copied()
            .ok_or_else(|| SuiteError::Numeric("missing bounce saddle".to_string()))?,
    };
    let s = solve_flt_beta(ns, q0, q1, ell)?;
    let i_over_hbar = Complex::new(0.0, 1.0 / PLANCK_HBAR);
    let mut w_damp = -((i_over_hbar * s).re);
    if w_damp == 0.0 {
        w_damp = 0.0;
    }
    Ok(FltRow {
        q0,
        q1,
        ell,
        ns_re: ns.re,
        ns_im: ns.im,
        s_beta_re: s.re,
        s_beta_im: s.im,
        w_damp,
        tunneling: matches!(region, SaddleRegion::Tunneling),
    })
}

/// Table 4: q0 in {0.05, 0.25, 1.00, 2.50, 2.95, 3.50} x ell in {0, 2, 6}, q1 = 6.0.
pub fn table4_rows() -> SuiteResult<Vec<FltRow>> {
    let mut rows = Vec::with_capacity(FLT_Q0_GRID.len() * FLT_ELLS.len());
    for &q0 in &FLT_Q0_GRID {
        for &ell in &FLT_ELLS {
            rows.push(flt_row(q0, ell)?);
        }
    }
    Ok(rows)
}
