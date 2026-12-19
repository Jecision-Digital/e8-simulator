//! Chebyshev spectral evolution: Miller-normalised Bessel coefficients,
//! stable Clenshaw summation and the real/complex evolution plans.

use super::*;

// =============================================================================
// Bessel coefficients (Miller downward recurrence, identity-normalized)
// =============================================================================

/// Start order for the Miller recurrence: above the turning point by a margin
/// that shrinks the tail far below the requested tolerance.
fn bessel_start_order(x: f64, tol: f64) -> usize {
    let digits = (-tol.log10()).max(1.0);
    let delta = 16.0 * x.cbrt() + 16.0 + 2.0 * digits;
    let order = x.ceil() + delta;
    if !order.is_finite() || order <= 0.0 {
        return 0;
    }
    (order as usize).min(BESSEL_MAX_ORDER)
}

fn bessel_miller(x: f64, order: usize) -> Vec<f64> {
    let mut y = vec![0.0; order + 1];
    y[order] = 1.0;
    let mut y_next = 0.0; // Y_{n+2}
    let mut y_cur = 1.0; // Y_{n+1} (starts as Y_order)
    for n in (0..order).rev() {
        let value = (2.0 * (n as f64 + 1.0) / x) * y_cur - y_next;
        y[n] = value;
        y_next = y_cur;
        y_cur = value;
        if !value.is_finite() || value.abs() > 1.0e200 {
            let factor = 1.0e-200;
            for slot in y[n..=order].iter_mut() {
                *slot *= factor;
            }
            y_next *= factor;
            y_cur *= factor;
        }
    }
    let mut max_abs = 0.0f64;
    for &value in &y {
        if !value.is_finite() {
            return vec![0.0; order + 1];
        }
        max_abs = max_abs.max(value.abs());
    }
    if max_abs == 0.0 {
        return vec![0.0; order + 1];
    }
    let inv = 1.0 / max_abs;
    for slot in y.iter_mut() {
        *slot *= inv;
    }
    // Identity J0 + 2 * (J2 + J4 + ...) = 1 fixes the arbitrary Miller scale.
    let mut sum = y[0];
    let mut n = 2usize;
    while n <= order {
        sum += 2.0 * y[n];
        n += 2;
    }
    if !sum.is_finite() || sum == 0.0 {
        return vec![0.0; order + 1];
    }
    for slot in y.iter_mut() {
        *slot /= sum;
    }
    y
}

/// All Bessel functions J_0(x), J_1(x), ... up to (and including) the last
/// order whose magnitude exceeds tol.
///
/// The coefficients are Miller-normalized through J0 + 2*(J2 + J4 + ...) = 1,
/// so the returned vector satisfies the identity to rounding while remaining
/// overflow-safe for large arguments. Negative x is handled through
/// J_n(-x) = (-1)^n J_n(x); x = 0 returns [1.0].
pub fn bessel_j_all(x: f64, tol: f64) -> Vec<f64> {
    if x.is_nan() {
        return vec![f64::NAN];
    }
    if !x.is_finite() {
        return vec![0.0];
    }
    let tolerance = if tol.is_finite() && tol > 0.0 {
        tol
    } else {
        f64::EPSILON
    };
    let xa = x.abs();
    if xa == 0.0 {
        return vec![1.0];
    }
    let mut order = bessel_start_order(xa, tolerance);
    let mut attempt = 0usize;
    loop {
        let mut values = bessel_miller(xa, order);
        let tail = if order > 0 {
            values[order].abs().max(values[order - 1].abs())
        } else {
            values[order].abs()
        };
        let target = (tolerance * 1.0e-3).max(f64::MIN_POSITIVE);
        if tail <= target || attempt >= 6 || order >= BESSEL_MAX_ORDER {
            if x < 0.0 {
                for (n, value) in values.iter_mut().enumerate() {
                    if n % 2 == 1 {
                        *value = -*value;
                    }
                }
            }
            // Keep a little extra tail so the J0 + 2(J2 + J4 + ...) identity
            // remains accurate well below the requested tolerance.
            let keep_threshold = (tolerance * 1.0e-3).max(f64::MIN_POSITIVE);
            let mut last = 0usize;
            for n in (1..=order).rev() {
                if values[n].abs() > keep_threshold {
                    last = n;
                    break;
                }
            }
            values.truncate(last + 1);
            return values;
        }
        let grown = order.saturating_mul(2).max(order + 16);
        if grown <= order {
            break;
        }
        order = grown.min(BESSEL_MAX_ORDER);
        attempt += 1;
    }
    let mut values = bessel_miller(xa, order);
    if x < 0.0 {
        for (n, value) in values.iter_mut().enumerate() {
            if n % 2 == 1 {
                *value = -*value;
            }
        }
    }
    values
}

// =============================================================================
// Chebyshev spectral evolution
// =============================================================================

fn chebyshev_scaling(low: f64, high: f64) -> Result<(f64, f64), FieldsError> {
    if !(low.is_finite() && high.is_finite() && high > low) {
        return Err(FieldsError::SparseBreakdown(
            "Chebyshev bounds must be finite and strictly increasing",
        ));
    }
    let center = 0.5 * (low + high);
    let half_width = 0.5 * (high - low);
    if !center.is_finite() || !half_width.is_finite() || half_width <= 0.0 {
        return Err(FieldsError::SparseBreakdown(
            "Chebyshev scaling degenerated",
        ));
    }
    Ok((center, half_width))
}

fn chebyshev_coefficients(beta: f64, order_hint: Option<usize>) -> (Vec<f64>, Vec<f64>) {
    let j = bessel_j_all(beta, BESSEL_TRUNCATION_TOL);
    let available = j.len().saturating_sub(1);
    let order = match order_hint {
        Some(hint) => hint.min(available),
        None => available,
    };
    let mut coeff_re = vec![0.0; order + 1];
    let mut coeff_im = vec![0.0; order + 1];
    coeff_re[0] = j[0];
    for n in 1..=order {
        let scaled = 2.0 * j[n];
        match n % 4 {
            0 => coeff_re[n] = scaled,
            1 => coeff_im[n] = -scaled,
            2 => coeff_re[n] = -scaled,
            _ => coeff_im[n] = scaled,
        }
    }
    (coeff_re, coeff_im)
}

/// Reusable scratch space for Chebyshev stepping. Construct once with
/// ChebyshevWorkspace::new; step never allocates.
#[derive(Debug, Clone, Default)]
pub struct ChebyshevWorkspace {
    b1_re: Vec<f64>,
    b1_im: Vec<f64>,
    b2_re: Vec<f64>,
    b2_im: Vec<f64>,
    t_re: Vec<f64>,
    t_im: Vec<f64>,
    n_re: Vec<f64>,
    n_im: Vec<f64>,
    len: usize,
}

impl ChebyshevWorkspace {
    /// Allocate eight vectors of length n.
    pub fn new(n: usize) -> Self {
        let mut workspace = Self::default();
        workspace.resize(n);
        workspace
    }

    /// Resize the scratch vectors (may allocate).
    pub fn resize(&mut self, n: usize) {
        self.b1_re.resize(n, 0.0);
        self.b1_im.resize(n, 0.0);
        self.b2_re.resize(n, 0.0);
        self.b2_im.resize(n, 0.0);
        self.t_re.resize(n, 0.0);
        self.t_im.resize(n, 0.0);
        self.n_re.resize(n, 0.0);
        self.n_im.resize(n, 0.0);
        self.len = n;
    }

    /// Workspace dimension.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the workspace is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[allow(clippy::too_many_arguments)]
fn chebyshev_clenshaw(
    n: usize,
    shift: f64,
    scale: f64,
    coeff_re: &[f64],
    coeff_im: &[f64],
    phase_re: f64,
    phase_im: f64,
    mut apply: impl FnMut(&[f64], &[f64], &mut [f64], &mut [f64]) -> Result<(), FieldsError>,
    re: &mut [f64],
    im: &mut [f64],
    ws: &mut ChebyshevWorkspace,
) -> Result<(), FieldsError> {
    if ws.len < n {
        return Err(FieldsError::SparseInvalidParameter(
            "Chebyshev workspace is smaller than the state vector",
        ));
    }
    let order = coeff_re.len().saturating_sub(1);
    ws.b1_re[..n].fill(0.0);
    ws.b1_im[..n].fill(0.0);
    ws.b2_re[..n].fill(0.0);
    ws.b2_im[..n].fill(0.0);
    for k in (1..=order).rev() {
        apply(
            &ws.b1_re[..n],
            &ws.b1_im[..n],
            &mut ws.t_re[..n],
            &mut ws.t_im[..n],
        )?;
        let cr = coeff_re[k];
        let ci = coeff_im[k];
        for i in 0..n {
            let xr = (ws.t_re[i] - shift * ws.b1_re[i]) / scale;
            let xi = (ws.t_im[i] - shift * ws.b1_im[i]) / scale;
            let vr = re[i];
            let vi = im[i];
            ws.n_re[i] = 2.0 * xr - ws.b2_re[i] + cr * vr - ci * vi;
            ws.n_im[i] = 2.0 * xi - ws.b2_im[i] + cr * vi + ci * vr;
        }
        std::mem::swap(&mut ws.b2_re, &mut ws.b1_re);
        std::mem::swap(&mut ws.b2_im, &mut ws.b1_im);
        std::mem::swap(&mut ws.b1_re, &mut ws.n_re);
        std::mem::swap(&mut ws.b1_im, &mut ws.n_im);
    }
    apply(
        &ws.b1_re[..n],
        &ws.b1_im[..n],
        &mut ws.t_re[..n],
        &mut ws.t_im[..n],
    )?;
    for i in 0..n {
        let xr = (ws.t_re[i] - shift * ws.b1_re[i]) / scale;
        let xi = (ws.t_im[i] - shift * ws.b1_im[i]) / scale;
        let out_re = coeff_re[0] * re[i] - coeff_im[0] * im[i] + xr - ws.b2_re[i];
        let out_im = coeff_re[0] * im[i] + coeff_im[0] * re[i] + xi - ws.b2_im[i];
        re[i] = phase_re * out_re - phase_im * out_im;
        im[i] = phase_re * out_im + phase_im * out_re;
    }
    Ok(())
}

/// Chebyshev evolution plan for a real symmetric CSR Hamiltonian.
///
/// The expansion is
/// e^{-i H dt} = e^{-i center dt} * sum_n c_n T_n((H - center) / half_width)
/// with c_n = 2 (-i)^n J_n(half_width * dt) for n >= 1 and c_0 = J_0. The
/// signed argument makes negative dt exact time reversal.
#[derive(Debug, Clone)]
pub struct ChebyshevPlanReal {
    h: CsrReal,
    n: usize,
    shift: f64,
    scale: f64,
    coeff_re: Vec<f64>,
    coeff_im: Vec<f64>,
    phase_re: f64,
    phase_im: f64,
}

impl ChebyshevPlanReal {
    /// Build the plan: estimate spectral bounds (12-step Lanczos + 2% margin)
    /// and precompute the Bessel/Chebyshev coefficients.
    pub fn new(h: &CsrReal, dt: f64, order_hint: Option<usize>) -> Result<Self, FieldsError> {
        if !dt.is_finite() {
            return Err(FieldsError::SparseInvalidParameter(
                "Chebyshev dt must be finite",
            ));
        }
        let n = h.validate_structure()?;
        let (low, high) = if n == 0 {
            (0.0, 1.0)
        } else {
            h.estimate_spectral_bounds(SPECTRAL_LANCZOS_STEPS)?
        };
        let (shift, scale) = chebyshev_scaling(low, high)?;
        let beta = scale * dt;
        let (coeff_re, coeff_im) = chebyshev_coefficients(beta, order_hint);
        let angle = -shift * dt;
        Ok(Self {
            h: h.clone(),
            n,
            shift,
            scale,
            coeff_re,
            coeff_im,
            phase_re: angle.cos(),
            phase_im: angle.sin(),
        })
    }

    /// State dimension.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Number of Chebyshev terms actually used.
    pub fn order(&self) -> usize {
        self.coeff_re.len().saturating_sub(1)
    }

    /// Fresh workspace matching this plan.
    pub fn workspace(&self) -> ChebyshevWorkspace {
        ChebyshevWorkspace::new(self.n)
    }

    /// Advance (re, im) by dt. Allocates nothing; ws must be at least n long.
    pub fn step(
        &self,
        re: &mut [f64],
        im: &mut [f64],
        ws: &mut ChebyshevWorkspace,
    ) -> Result<(), FieldsError> {
        let n = self.n;
        if re.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: re.len(),
            });
        }
        if im.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: im.len(),
            });
        }
        if re.iter().chain(im.iter()).any(|v| !v.is_finite()) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        let h = &self.h;
        chebyshev_clenshaw(
            n,
            self.shift,
            self.scale,
            &self.coeff_re,
            &self.coeff_im,
            self.phase_re,
            self.phase_im,
            |xr, xi, yr, yi| h.spmv_on_complex_soa(xr, xi, yr, yi),
            re,
            im,
            ws,
        )
    }
}

/// Chebyshev evolution plan for a complex Hermitian CSR Hamiltonian.
#[derive(Debug, Clone)]
pub struct ChebyshevPlanComplex {
    h: CsrComplex,
    n: usize,
    shift: f64,
    scale: f64,
    coeff_re: Vec<f64>,
    coeff_im: Vec<f64>,
    phase_re: f64,
    phase_im: f64,
}

impl ChebyshevPlanComplex {
    /// Build the plan from Hermitian spectral bounds.
    pub fn new(h: &CsrComplex, dt: f64, order_hint: Option<usize>) -> Result<Self, FieldsError> {
        if !dt.is_finite() {
            return Err(FieldsError::SparseInvalidParameter(
                "Chebyshev dt must be finite",
            ));
        }
        let n = h.validate_structure()?;
        let (low, high) = if n == 0 {
            (0.0, 1.0)
        } else {
            h.estimate_spectral_bounds(SPECTRAL_LANCZOS_STEPS)?
        };
        let (shift, scale) = chebyshev_scaling(low, high)?;
        let beta = scale * dt;
        let (coeff_re, coeff_im) = chebyshev_coefficients(beta, order_hint);
        let angle = -shift * dt;
        Ok(Self {
            h: h.clone(),
            n,
            shift,
            scale,
            coeff_re,
            coeff_im,
            phase_re: angle.cos(),
            phase_im: angle.sin(),
        })
    }

    /// State dimension.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Number of Chebyshev terms actually used.
    pub fn order(&self) -> usize {
        self.coeff_re.len().saturating_sub(1)
    }

    /// Fresh workspace matching this plan.
    pub fn workspace(&self) -> ChebyshevWorkspace {
        ChebyshevWorkspace::new(self.n)
    }

    /// Advance (re, im) by dt. Allocates nothing; ws must be at least n long.
    pub fn step(
        &self,
        re: &mut [f64],
        im: &mut [f64],
        ws: &mut ChebyshevWorkspace,
    ) -> Result<(), FieldsError> {
        let n = self.n;
        if re.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: re.len(),
            });
        }
        if im.len() != n {
            return Err(FieldsError::SparseShapeMismatch {
                expected: n,
                actual: im.len(),
            });
        }
        if re.iter().chain(im.iter()).any(|v| !v.is_finite()) {
            return Err(FieldsError::SparseNonFiniteEntry);
        }
        let h = &self.h;
        chebyshev_clenshaw(
            n,
            self.shift,
            self.scale,
            &self.coeff_re,
            &self.coeff_im,
            self.phase_re,
            self.phase_im,
            |xr, xi, yr, yi| h.spmv_on_complex_soa(xr, xi, yr, yi),
            re,
            im,
            ws,
        )
    }
}

/// One-shot real Chebyshev step (allocates an internal plan + workspace).
pub fn chebyshev_step_real(
    h: &CsrReal,
    dt: f64,
    re: &mut [f64],
    im: &mut [f64],
) -> Result<(), FieldsError> {
    let plan = ChebyshevPlanReal::new(h, dt, None)?;
    let mut workspace = plan.workspace();
    plan.step(re, im, &mut workspace)
}

/// One-shot complex Chebyshev step (allocates an internal plan + workspace).
pub fn chebyshev_step_complex(
    h: &CsrComplex,
    dt: f64,
    re: &mut [f64],
    im: &mut [f64],
) -> Result<(), FieldsError> {
    let plan = ChebyshevPlanComplex::new(h, dt, None)?;
    let mut workspace = plan.workspace();
    plan.step(re, im, &mut workspace)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eigensolver::PureRustHermitianEigensolver;
    use sim_geom::PureRustSymmetricEigensolver;

    fn dense_tridiagonal(n: usize, diag: &[f64], off: &[f64]) -> Vec<f64> {
        let mut dense = vec![0.0; n * n];
        for i in 0..n {
            dense[i * n + i] = diag[i];
        }
        for i in 0..(n - 1) {
            dense[i * n + i + 1] = off[i];
            dense[(i + 1) * n + i] = off[i];
        }
        dense
    }

    fn max_abs_diff(a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f64, f64::max)
    }

    fn dense_expm_real(
        n: usize,
        dense: &[f64],
        dt: f64,
        re: &[f64],
        im: &[f64],
    ) -> (Vec<f64>, Vec<f64>) {
        let solver = PureRustSymmetricEigensolver::new();
        let (evals, vecs) = solver
            .solve_real_symmetric(n, dense)
            .expect("dense eigensolve");
        let mut out_re = vec![0.0; n];
        let mut out_im = vec![0.0; n];
        for k in 0..n {
            let mut ar = 0.0;
            let mut ai = 0.0;
            for row in 0..n {
                let v = vecs[k * n + row];
                ar += v * re[row];
                ai += v * im[row];
            }
            let (s, c) = (dt * evals[k]).sin_cos();
            let rr = c * ar + s * ai;
            let ri = c * ai - s * ar;
            for row in 0..n {
                let v = vecs[k * n + row];
                out_re[row] += v * rr;
                out_im[row] += v * ri;
            }
        }
        (out_re, out_im)
    }

    fn dense_expm_complex(n: usize, dense: &[[f64; 2]], dt: f64, x: &[[f64; 2]]) -> Vec<[f64; 2]> {
        let solver = PureRustHermitianEigensolver::new();
        let (evals, vecs) = solver
            .solve_complex_hermitian(n, dense)
            .expect("dense complex eigensolve");
        let mut out = vec![[0.0, 0.0]; n];
        for k in 0..n {
            let mut ar = 0.0;
            let mut ai = 0.0;
            for row in 0..n {
                let v = vecs[k * n + row];
                let z = x[row];
                ar += v[0] * z[0] + v[1] * z[1];
                ai += v[0] * z[1] - v[1] * z[0];
            }
            let (s, c) = (dt * evals[k]).sin_cos();
            let rr = c * ar + s * ai;
            let ri = c * ai - s * ar;
            for row in 0..n {
                let v = vecs[k * n + row];
                out[row][0] += v[0] * rr - v[1] * ri;
                out[row][1] += v[0] * ri + v[1] * rr;
            }
        }
        out
    }

    fn hermitian_test_matrix(n: usize) -> Vec<[f64; 2]> {
        let mut dense = vec![[0.0, 0.0]; n * n];
        for i in 0..n {
            dense[i * n + i] = [2.0 + i as f64 * 0.05, 0.0];
        }
        for i in 0..(n - 1) {
            let re = 0.3 * ((i as f64) * 0.41).cos();
            let im = 0.4 * ((i as f64) * 0.33).sin();
            dense[i * n + i + 1] = [re, im];
            dense[(i + 1) * n + i] = [re, -im];
        }
        for i in 0..n.min(3) {
            let j = n - 1 - i;
            if i < j {
                let re = 0.07;
                let im = -0.05;
                dense[i * n + j] = [re, im];
                dense[j * n + i] = [re, -im];
            }
        }
        dense
    }

    #[test]
    fn bessel_identity_and_sign() {
        for x in [0.5, 1.0, 3.7, 12.0, 40.0, 1000.0] {
            let j = bessel_j_all(x, 1.0e-14);
            let mut even_sum = j[0];
            let mut n = 2usize;
            while n < j.len() {
                even_sum += 2.0 * j[n];
                n += 2;
            }
            assert!((even_sum - 1.0).abs() < 1.0e-12, "identity at {x}");
            let j_neg = bessel_j_all(-x, 1.0e-14);
            for k in 0..j.len().min(j_neg.len()) {
                let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
                assert!((j_neg[k] - sign * j[k]).abs() < 1.0e-13);
            }
        }
        assert_eq!(bessel_j_all(0.0, 1.0e-12), vec![1.0]);
        let j = bessel_j_all(1.0, 1.0e-15);
        assert!((j[0] - 0.765_197_686_557_966_6).abs() < 1.0e-13);
        assert!((j[1] - 0.440_050_585_744_933_6).abs() < 1.0e-13);
        let j2 = bessel_j_all(2.0, 1.0e-15);
        assert!((j2[0] - 0.223_890_779_141_235_8).abs() < 1.0e-13);
        assert!((j2[1] - 0.576_724_807_756_887_4).abs() < 1.0e-13);
    }

    #[test]
    fn chebyshev_real_matches_dense_exponential() {
        let n = 16usize;
        let diag: Vec<f64> = (0..n).map(|i| 0.5 + i as f64 * 0.23).collect();
        let off: Vec<f64> = (0..(n - 1))
            .map(|i| 0.2 + 0.1 * (i as f64 * 0.5).cos())
            .collect();
        let dense = dense_tridiagonal(n, &diag, &off);
        let matrix = CsrReal::from_dense(n, &dense).expect("csr");
        let mut re = vec![0.0; n];
        let mut im = vec![0.0; n];
        fill_pseudo_random(&mut re, 11);
        fill_pseudo_random(&mut im, 12);
        let original = (re.clone(), im.clone());
        let dt = 0.15;
        let plan = ChebyshevPlanReal::new(&matrix, dt, None).expect("plan");
        let mut ws = plan.workspace();
        plan.step(&mut re, &mut im, &mut ws).expect("step");
        let (expected_re, expected_im) = dense_expm_real(n, &dense, dt, &original.0, &original.1);
        assert!(
            max_abs_diff(&re, &expected_re) < 1.0e-10,
            "real part err {}",
            max_abs_diff(&re, &expected_re)
        );
        assert!(
            max_abs_diff(&im, &expected_im) < 1.0e-10,
            "imag part err {}",
            max_abs_diff(&im, &expected_im)
        );
        let reverse = ChebyshevPlanReal::new(&matrix, -dt, None).expect("reverse plan");
        reverse
            .step(&mut re, &mut im, &mut ws)
            .expect("reverse step");
        assert!(
            max_abs_diff(&re, &original.0) < 1.0e-9,
            "reverse real {}",
            max_abs_diff(&re, &original.0)
        );
        assert!(
            max_abs_diff(&im, &original.1) < 1.0e-9,
            "reverse imag {}",
            max_abs_diff(&im, &original.1)
        );
        let mut conv_re = original.0.clone();
        let mut conv_im = original.1.clone();
        chebyshev_step_real(&matrix, dt, &mut conv_re, &mut conv_im).expect("convenience");
        assert!(max_abs_diff(&conv_re, &expected_re) < 1.0e-10);
        assert!(max_abs_diff(&conv_im, &expected_im) < 1.0e-10);
    }

    #[test]
    fn chebyshev_complex_matches_dense_exponential() {
        let n = 10usize;
        let dense = hermitian_test_matrix(n);
        let matrix = CsrComplex::from_dense(n, &dense).expect("csr");
        let mut re = vec![0.0; n];
        let mut im = vec![0.0; n];
        fill_pseudo_random(&mut re, 21);
        fill_pseudo_random(&mut im, 22);
        let mut x = vec![[0.0, 0.0]; n];
        for i in 0..n {
            x[i] = [re[i], im[i]];
        }
        let original = x.clone();
        let dt = 0.2;
        let plan = ChebyshevPlanComplex::new(&matrix, dt, None).expect("plan");
        let mut ws = plan.workspace();
        plan.step(&mut re, &mut im, &mut ws).expect("step");
        let expected = dense_expm_complex(n, &dense, dt, &original);
        for i in 0..n {
            assert!((re[i] - expected[i][0]).abs() < 1.0e-10);
            assert!((im[i] - expected[i][1]).abs() < 1.0e-10);
        }
        let reverse = ChebyshevPlanComplex::new(&matrix, -dt, None).expect("reverse plan");
        reverse
            .step(&mut re, &mut im, &mut ws)
            .expect("reverse step");
        for i in 0..n {
            assert!((re[i] - original[i][0]).abs() < 1.0e-9);
            assert!((im[i] - original[i][1]).abs() < 1.0e-9);
        }
    }

    #[test]
    fn chebyshev_zero_matrix_is_identity() {
        let n = 4usize;
        let dense = vec![0.0; n * n];
        let matrix = CsrReal::from_dense(n, &dense).expect("csr");
        let mut re = vec![1.0, -2.0, 3.0, -4.0];
        let mut im = vec![0.5, 1.5, -2.5, 3.5];
        let original = (re.clone(), im.clone());
        chebyshev_step_real(&matrix, 0.7, &mut re, &mut im).expect("zero step");
        assert!(max_abs_diff(&re, &original.0) < 1.0e-13);
        assert!(max_abs_diff(&im, &original.1) < 1.0e-13);
    }
}
