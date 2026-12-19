//! G-3：薛丁格–牛頓自重力星體＋ADM 共形尺規反作用（純幾何、零 Zone A 改動）。
//!
//! DEC 實對稱動能矩陣 K（2m=1）：K_uu = diag_sum/vol、K_uv = -star1/sqrt(vol_u vol_v)。
//! 泊松方程以 K = Q Λ Q^T 一次分解後精確求解；基態以冪迭代求最小特徵對。

use sim_core::traits::SymmetricEigensolver;
use sim_fields::sparse::{lanczos_lowest_real, pcg_solve_real, CsrReal};
use sim_geom::lattice::DecComplex;

use crate::suites::common::{d6_geometry, vnorm as norm, z3_geometry, SuiteError, SuiteResult};

/// 一個 DEC 幾何（內域順序）。
#[derive(Debug, Clone)]
pub struct Geo {
    /// 內域座標。
    pub pos: Vec<[f64; 3]>,
    /// star0（Voronoi 體積）。
    pub vol: Vec<f64>,
    /// 內域-內域邊。
    pub edges: Vec<(usize, usize)>,
    /// star1 = A/l。
    pub star1: Vec<f64>,
    /// 含邊界的 Voronoi 對角項。
    pub diag_sum: Vec<f64>,
}

impl Geo {
    /// D6（E8→H3 切投）幾何。
    pub fn d6(r_cut: f64) -> Self {
        Self::from_dec(d6_geometry(r_cut, [0.0; 3]))
    }

    /// Z3 立方幾何。
    pub fn z3(r_cut: f64) -> Self {
        Self::from_dec(z3_geometry(r_cut))
    }

    fn from_dec(dec: DecComplex) -> Self {
        Self {
            pos: dec.pos,
            vol: dec.vol,
            edges: dec.edges,
            star1: dec.star1,
            diag_sum: dec.diag_sum,
        }
    }

    /// 頂點數。
    pub fn n(&self) -> usize {
        self.pos.len()
    }
}

fn matvec(a: &[f64], n: usize, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0_f64; n];
    for i in 0..n {
        let row = &a[i * n..(i + 1) * n];
        let mut acc = 0.0_f64;
        for (j, v) in row.iter().enumerate() {
            acc += v * x[j];
        }
        y[i] = acc;
    }
    y
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

/// 動能矩陣 K（實對稱，列優先）。
pub fn kinetic_matrix(geo: &Geo) -> Vec<f64> {
    let n = geo.n();
    let mut k = vec![0.0_f64; n * n];
    for u in 0..n {
        k[u * n + u] = geo.diag_sum[u] / geo.vol[u];
    }
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        let off = -geo.star1[eid] / (geo.vol[u] * geo.vol[v]).sqrt();
        k[u * n + v] = off;
        k[v * n + u] = off;
    }
    k
}

/// K 的全譜分解（降序/升序皆由 solver 決定；此處用升序）。
#[derive(Debug, Clone)]
pub struct KEigen {
    /// 升序特徵值。
    pub evals: Vec<f64>,
    /// 特徵向量：`vecs[k*n+row]`。
    pub vecs: Vec<f64>,
}

/// 對 K 做一次全譜分解。
pub fn decompose_k(geo: &Geo, solver: &dyn SymmetricEigensolver) -> SuiteResult<KEigen> {
    let k = kinetic_matrix(geo);
    let (evals, vecs) = solver
        .solve_real_symmetric(geo.n(), &k)
        .map_err(|reason| SuiteError::Eigensolver(reason.to_string()))?;
    Ok(KEigen { evals, vecs })
}

/// 以 `Q Λ^{-1} Q^T` 解 DEC 泊松方程：回傳 `u_dir`（已除 sqrt(vol)）。
pub fn solve_poisson(geo: &Geo, eig: &KEigen, rhs: &[f64]) -> Vec<f64> {
    let n = geo.n();
    let mut sol = vec![0.0_f64; n];
    for k in 0..n {
        let lam = eig.evals[k];
        if lam <= 1.0e-12 {
            continue;
        }
        let mut qk = 0.0_f64;
        for row in 0..n {
            qk += eig.vecs[k * n + row] * rhs[row];
        }
        let coef = qk / lam;
        for row in 0..n {
            sol[row] += coef * eig.vecs[k * n + row];
        }
    }
    (0..n).map(|u| sol[u] / geo.vol[u].sqrt()).collect()
}

/// 由 φ 求出引力勢 Φ（`g_grav`、`r_int`）。
pub fn potential(geo: &Geo, eig: &KEigen, phi: &[f64], g_grav: f64, r_int: f64) -> Vec<f64> {
    let n = geo.n();
    let rhs = (0..n)
        .map(|u| g_grav * phi[u] * phi[u] / geo.vol[u].sqrt())
        .collect::<Vec<_>>();
    let u_dir = solve_poisson(geo, eig, &rhs);
    let shell = g_grav / (4.0 * std::f64::consts::PI * r_int);
    u_dir.iter().map(|u| -u - shell).collect()
}

/// 外殼邊界殘餘 `d_ext[u] = max(diag_sum[u] - sum_int star1, 0)`。
pub fn ext_boundary_residual(geo: &Geo) -> Vec<f64> {
    let n = geo.n();
    let mut int_sum = vec![0.0_f64; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        int_sum[u] += geo.star1[eid];
        int_sum[v] += geo.star1[eid];
    }
    (0..n)
        .map(|u| (geo.diag_sum[u] - int_sum[u]).max(0.0))
        .collect()
}

fn splitmix(state: &mut u64) -> f64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) as f64 / u64::MAX as f64
}

/// 初始高斯態（`phi_u ∝ sqrt(vol) exp(-r^2/4)`，pseudo-random 正擾動避免對稱陷阱）。
pub fn initial_state(geo: &Geo, seed: u64) -> Vec<f64> {
    let mut state = seed;
    let mut phi = geo
        .pos
        .iter()
        .enumerate()
        .map(|(u, p)| {
            let r2 = p[0] * p[0] + p[1] * p[1] + p[2] * p[2];
            let jitter = 1.0e-3 * (splitmix(&mut state) - 0.5);
            geo.vol[u].sqrt() * (-r2 / 4.0).exp() * (1.0 + jitter)
        })
        .collect::<Vec<_>>();
    let norm2: f64 = phi.iter().map(|x| x * x).sum();
    let inv = 1.0 / norm2.sqrt();
    for x in &mut phi {
        *x *= inv;
    }
    phi
}

/// 稀疏矩陣乘：`y = H x`（O(V+E)）。
pub fn sparse_matvec(diag: &[f64], edges: &[(usize, usize)], off: &[f64], x: &[f64]) -> Vec<f64> {
    let n = diag.len();
    let mut y = (0..n).map(|i| diag[i] * x[i]).collect::<Vec<_>>();
    for (eid, &(u, v)) in edges.iter().enumerate() {
        y[u] += off[eid] * x[v];
        y[v] += off[eid] * x[u];
    }
    y
}

/// 以冪迭代求稀疏 H 的最小特徵對（`B = cI - H` 的 Perron 根）。
pub fn ground_state(
    diag: &[f64],
    edges: &[(usize, usize)],
    off: &[f64],
    start: &[f64],
    tol: f64,
) -> (f64, Vec<f64>) {
    let n = diag.len();
    // Gershgorin 上界：c >= max_i (|H_ii| + Σ_j |H_ij|)。
    let mut row_abs = diag.iter().map(|d| d.abs()).collect::<Vec<_>>();
    for (eid, &(u, v)) in edges.iter().enumerate() {
        row_abs[u] += off[eid].abs();
        row_abs[v] += off[eid].abs();
    }
    let c = row_abs.iter().cloned().fold(0.0_f64, f64::max);
    let mut v = start.to_vec();
    let norm0: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    for x in &mut v {
        *x /= norm0;
    }
    let mut mu = dot(&v, &sparse_matvec(diag, edges, off, &v));
    for _ in 0..4000 {
        let hv = sparse_matvec(diag, edges, off, &v);
        let mut w = vec![0.0_f64; n];
        for i in 0..n {
            w[i] = c * v[i] - hv[i];
        }
        let wn = w.iter().map(|x| x * x).sum::<f64>().sqrt();
        if wn <= 0.0 {
            break;
        }
        for i in 0..n {
            v[i] = w[i] / wn;
        }
        let hv = sparse_matvec(diag, edges, off, &v);
        let new_mu = dot(&v, &hv);
        let mut resid = 0.0_f64;
        for i in 0..n {
            resid = resid.max((hv[i] - new_mu * v[i]).abs());
        }
        let converged = (new_mu - mu).abs() < 1e-14 && resid < tol;
        mu = new_mu;
        if converged {
            break;
        }
    }
    let sign = if v.iter().sum::<f64>() < 0.0 {
        -1.0
    } else {
        1.0
    };
    for x in &mut v {
        *x *= sign;
    }
    (mu, v)
}

/// 以 Φ 與 ADM 補償 `alpha_pn` 建出 H。
pub fn build_hamiltonian(
    geo: &Geo,
    phi: &[f64],
    potential: &[f64],
    alpha_pn: f64,
    g_grav: f64,
    r_int: f64,
) -> Vec<f64> {
    let _ = phi;
    let (diag, off) = build_hamiltonian_sparse(geo, potential, alpha_pn, g_grav, r_int);
    let n = geo.n();
    let mut h = vec![0.0_f64; n * n];
    for u in 0..n {
        h[u * n + u] = diag[u];
    }
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        h[u * n + v] = off[eid];
        h[v * n + u] = off[eid];
    }
    h
}

/// 共形縮放後的 DEC 權重 `(v_tilde, d_tilde, w_tilde)`。
///
/// `v_tilde = psi_c^6 vol`、`w_tilde = psi_c psi_c' star1`、
/// `d_tilde = sum_int w_tilde + psi_c psi_ext d_ext`。
fn conformal_star(
    geo: &Geo,
    potential: &[f64],
    alpha_pn: f64,
    g_grav: f64,
    r_int: f64,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = geo.n();
    let shell = g_grav / (4.0 * std::f64::consts::PI * r_int);
    let psi_ext = 1.0 + alpha_pn * shell;
    let d_ext = ext_boundary_residual(geo);
    let psi_c = potential
        .iter()
        .map(|p| (1.0 - alpha_pn * p).max(1.0e-6))
        .collect::<Vec<_>>();
    let v_tilde = (0..n)
        .map(|u| psi_c[u].powi(6) * geo.vol[u])
        .collect::<Vec<_>>();
    let w_tilde = (0..geo.edges.len())
        .map(|eid| {
            let (u, v) = geo.edges[eid];
            psi_c[u] * psi_c[v] * geo.star1[eid]
        })
        .collect::<Vec<_>>();
    let mut d_tilde = vec![0.0_f64; n];
    for (eid, &(u, v)) in geo.edges.iter().enumerate() {
        d_tilde[u] += w_tilde[eid];
        d_tilde[v] += w_tilde[eid];
    }
    for u in 0..n {
        d_tilde[u] += psi_c[u] * psi_ext * d_ext[u];
    }
    (v_tilde, d_tilde, w_tilde)
}

/// 直接建構稀疏 `(diag, off)` 形式的 H（`off` 與 `geo.edges` 同序）。
pub fn build_hamiltonian_sparse(
    geo: &Geo,
    potential: &[f64],
    alpha_pn: f64,
    g_grav: f64,
    r_int: f64,
) -> (Vec<f64>, Vec<f64>) {
    let (v_tilde, d_tilde, w_tilde) = conformal_star(geo, potential, alpha_pn, g_grav, r_int);
    let n = geo.n();
    let diag = (0..n)
        .map(|u| d_tilde[u] / v_tilde[u] + potential[u])
        .collect::<Vec<_>>();
    let off = (0..geo.edges.len())
        .map(|eid| {
            let (u, v) = geo.edges[eid];
            -w_tilde[eid] / (v_tilde[u] * v_tilde[v]).sqrt()
        })
        .collect::<Vec<_>>();
    (diag, off)
}

/// 以稀疏引擎建構最終 H（可含希格斯自交互 `2 lambda_h phi^2 / v_tilde`）。
fn sparse_hamiltonian(
    geo: &Geo,
    potential: &[f64],
    phi: &[f64],
    alpha_pn: f64,
    g_grav: f64,
    r_int: f64,
    lambda_h: f64,
) -> SuiteResult<(CsrReal, Vec<f64>)> {
    let (v_tilde, d_tilde, w_tilde) = conformal_star(geo, potential, alpha_pn, g_grav, r_int);
    let mut eff_pot = potential.to_vec();
    if lambda_h != 0.0 {
        for (u, value) in eff_pot.iter_mut().enumerate() {
            *value += 2.0 * lambda_h * phi[u] * phi[u] / v_tilde[u];
        }
    }
    let h = CsrReal::from_dec_scalar(&v_tilde, &d_tilde, &geo.edges, &w_tilde, &eff_pot, None)
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    Ok((h, v_tilde))
}

/// 將基態定向為和為正（與稠密冪迭代的符號慣例一致）。
fn orient_positive(values: &mut [f64]) {
    if values.iter().sum::<f64>() < 0.0 {
        for value in values.iter_mut() {
            *value = -*value;
        }
    }
}

/// 自洽 SN/ADM 結果。
#[derive(Debug, Clone)]
pub struct Soliton {
    /// 收斂迭代數。
    pub iters: usize,
    /// 最後一步 |ΔΦ|。
    pub eps: f64,
    /// 基態能量（φ^T H φ）。
    pub e0: f64,
    /// 動能 T = φ^T K φ。
    pub t: f64,
    /// 位能 U = Σ Φ φ²。
    pub u: f64,
    /// W = U/2。
    pub w: f64,
    /// Etot = T + W。
    pub etot: f64,
    /// virial = -W/(2T)。
    pub virial: f64,
    /// 希格斯自交互能 E_int = lambda_h Σ φ⁴/v_tilde（λ_h=0 時為 0）。
    pub e_int: f64,
    /// 含希格斯項的 virial：-W/(2T+3E_int)（λ_h=0 時等於 `virial`）。
    pub virial_higgs: f64,
    /// r_rms。
    pub r_rms: f64,
    /// 收斂 φ（n 維）。
    pub phi: Vec<f64>,
    /// 收斂 Φ。
    pub potential: Vec<f64>,
    /// 最終 H。
    pub h: Vec<f64>,
    /// 最終 ψ_c 最大值。
    pub max_psi_c: f64,
}

/// 跑自洽迴圈（SN 或 ADM）。
pub fn solve_soliton(
    geo: &Geo,
    k_eig: &KEigen,
    g_grav: f64,
    r_int: f64,
    alpha_pn: f64,
    seed: u64,
) -> SuiteResult<Soliton> {
    let n = geo.n();
    let mut phi = initial_state(geo, seed);
    let mut pot = vec![0.0_f64; n];
    let mut iters = 0usize;
    let mut eps = f64::INFINITY;
    let (mut h_diag, mut h_off) = build_hamiltonian_sparse(geo, &pot, alpha_pn, g_grav, r_int);
    for iter in 1..=400 {
        let (e0, phi_new) = ground_state(&h_diag, &geo.edges, &h_off, &phi, 1.0e-12);
        let _ = e0;
        let pot_new = potential(geo, k_eig, &phi_new, g_grav, r_int);
        let mut delta = 0.0_f64;
        let mut mixed = vec![0.0_f64; n];
        for u in 0..n {
            mixed[u] = 0.5 * pot[u] + 0.5 * pot_new[u];
            delta = delta.max((mixed[u] - pot[u]).abs());
        }
        pot = mixed;
        phi = phi_new;
        (h_diag, h_off) = build_hamiltonian_sparse(geo, &pot, alpha_pn, g_grav, r_int);
        iters = iter;
        eps = delta;
        if delta < 1.0e-12 {
            break;
        }
    }
    // 最終一致性：用收斂 Φ 解一次基態（ADM 動能取 t = e0 - u）。
    let h_final = build_hamiltonian(geo, &phi, &pot, alpha_pn, g_grav, r_int);
    let (_, phi_final) = ground_state(&h_diag, &geo.edges, &h_off, &phi, 1.0e-13);
    let u: f64 = (0..n).map(|i| pot[i] * phi_final[i] * phi_final[i]).sum();
    let e0 = dot(&phi_final, &matvec(&h_final, n, &phi_final));
    let t = e0 - u;
    let w = 0.5 * u;
    let etot = t + w;
    let virial = -w / (2.0 * t);
    let r_rms = (0..n)
        .map(|i| norm(geo.pos[i]).powi(2) * phi_final[i] * phi_final[i])
        .sum::<f64>()
        .sqrt();
    let shell = g_grav / (4.0 * std::f64::consts::PI * r_int);
    let max_psi_c = pot
        .iter()
        .map(|p| 1.0 - alpha_pn * p)
        .fold(0.0_f64, f64::max)
        .max(1.0 + alpha_pn * shell);
    Ok(Soliton {
        iters,
        eps,
        e0,
        t,
        u,
        w,
        etot,
        virial,
        e_int: 0.0,
        virial_higgs: virial,
        r_rms,
        phi: phi_final,
        potential: pot,
        h: h_final,
        max_psi_c,
    })
}

/// 以 v0.5.1 稀疏引擎跑自洽迴圈：PCG 泊松＋Lanczos 基態（Zone A 零改動）。
///
/// 每次迭代以熱啟動 PCG 解 `K y = g φ²/sqrt(vol)`，組成 `Φ = -y/sqrt(vol) - g/(4πr_int)`
/// 並以 0.5 阻尼混合；再以 `(v_tilde, d_tilde, w_tilde)` 組 H（可加
/// `2 lambda_h φ²/v_tilde`），由 Lanczos 求最低特徵對。收斂判準為
/// `max|ΔΦ| < 1e-12`；λ_h=0 時與稠密 `solve_soliton` 的定點一致。
pub fn solve_soliton_sparse(
    geo: &Geo,
    g_grav: f64,
    r_int: f64,
    alpha_pn: f64,
    lambda_h: f64,
    seed: u64,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<Soliton> {
    let n = geo.n();
    if n == 0 {
        return Err(SuiteError::InvalidInput(
            "solve_soliton_sparse requires a non-empty geometry".to_string(),
        ));
    }
    if !g_grav.is_finite()
        || !r_int.is_finite()
        || r_int <= 0.0
        || !alpha_pn.is_finite()
        || !lambda_h.is_finite()
    {
        return Err(SuiteError::InvalidInput(
            "solve_soliton_sparse requires finite parameters and r_int > 0".to_string(),
        ));
    }
    // 動能矩陣 K 只建一次；rhs 每迭代更新。
    let zeros = vec![0.0_f64; n];
    let k_csr = CsrReal::from_dec_scalar(
        &geo.vol,
        &geo.diag_sum,
        &geo.edges,
        &geo.star1,
        &zeros,
        None,
    )
    .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    let inv_sqrt_vol = geo
        .vol
        .iter()
        .map(|vol| 1.0 / vol.sqrt())
        .collect::<Vec<_>>();
    let shell = g_grav / (4.0 * std::f64::consts::PI * r_int);
    let mut phi = initial_state(geo, seed);
    let mut potential = vec![0.0_f64; n];
    let mut y_poisson = vec![0.0_f64; n];
    let mut rhs = vec![0.0_f64; n];
    let mut iters = 0usize;
    let mut eps = f64::INFINITY;
    let mut e0 = 0.0_f64;
    let mut v_tilde = Vec::new();
    let mut h_csr: Option<CsrReal> = None;
    // 以 K 的基態作為自洽迴圈初值（與稠密路徑的第一步同軌跡，消除初始瞬態）。
    let (h0, _) = sparse_hamiltonian(geo, &potential, &phi, alpha_pn, g_grav, r_int, lambda_h)?;
    let (_, evecs0, _, _) = lanczos_lowest_real(&h0, 1, 1, 24, 1.0e-12, 30, solver, Some(&phi))
        .map_err(|err| SuiteError::Numeric(err.to_string()))?;
    if evecs0.len() < n {
        return Err(SuiteError::Numeric(
            "lanczos returned an empty eigenpair".to_string(),
        ));
    }
    phi.copy_from_slice(&evecs0[..n]);
    orient_positive(&mut phi);
    for iter in 1..=400 {
        for u in 0..n {
            rhs[u] = g_grav * phi[u] * phi[u] * inv_sqrt_vol[u];
        }
        pcg_solve_real(&k_csr, &rhs, &mut y_poisson, 1.0e-13, 600)
            .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        let mut delta = 0.0_f64;
        for u in 0..n {
            let raw = -y_poisson[u] * inv_sqrt_vol[u] - shell;
            let damped = 0.5 * potential[u] + 0.5 * raw;
            delta = delta.max((damped - potential[u]).abs());
            potential[u] = damped;
        }
        let (h, weights) =
            sparse_hamiltonian(geo, &potential, &phi, alpha_pn, g_grav, r_int, lambda_h)?;
        let (evals, evecs, _, _) =
            lanczos_lowest_real(&h, 1, 1, 24, 1.0e-12, 30, solver, Some(&phi))
                .map_err(|err| SuiteError::Numeric(err.to_string()))?;
        if evals.is_empty() || evecs.len() < n {
            return Err(SuiteError::Numeric(
                "lanczos returned an empty eigenpair".to_string(),
            ));
        }
        e0 = evals[0];
        phi.copy_from_slice(&evecs[..n]);
        orient_positive(&mut phi);
        v_tilde = weights;
        h_csr = Some(h);
        iters = iter;
        eps = delta;
        if delta < 1.0e-12 {
            break;
        }
    }
    let h_csr = h_csr
        .ok_or_else(|| SuiteError::Numeric("sparse soliton produced no Hamiltonian".to_string()))?;
    // 最終一致性：以收斂 Φ 的 H 求 e0（λ_h=0 時 t = e0 - u）。
    let h = h_csr.to_dense(n);
    let u: f64 = (0..n).map(|i| potential[i] * phi[i] * phi[i]).sum::<f64>();
    let e_int = lambda_h * (0..n).map(|i| phi[i].powi(4) / v_tilde[i]).sum::<f64>();
    let t = e0 - u - 2.0 * e_int;
    let w = 0.5 * u;
    let etot = t + w + e_int;
    let virial = -w / (2.0 * t);
    let virial_higgs = -w / (2.0 * t + 3.0 * e_int);
    let r_rms = (0..n)
        .map(|i| norm(geo.pos[i]).powi(2) * phi[i] * phi[i])
        .sum::<f64>()
        .sqrt();
    let max_psi_c = potential
        .iter()
        .map(|p| 1.0 - alpha_pn * p)
        .fold(0.0_f64, f64::max)
        .max(1.0 + alpha_pn * shell);
    Ok(Soliton {
        iters,
        eps,
        e0,
        t,
        u,
        w,
        etot,
        virial,
        e_int,
        virial_higgs,
        r_rms,
        phi,
        potential,
        h,
        max_psi_c,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_geom::eigensolver::PureRustSymmetricEigensolver;

    #[test]
    fn sn_soliton_converges_bound_and_virial() {
        let geo = Geo::d6(10.5); // R_int = 7.5
        let solver = PureRustSymmetricEigensolver::new();
        let eig = decompose_k(&geo, &solver).expect("K eigensolve");
        let sol = solve_soliton(&geo, &eig, 20.0, 7.5, 0.0, 0xC3_0001).expect("soliton");
        assert!(sol.eps < 1.0e-12, "eps = {:e}", sol.eps);
        assert!(sol.etot < 0.0, "Etot = {:e}", sol.etot);
        let lam = 20.0 / (8.0 * std::f64::consts::PI);
        assert!(sol.r_rms * lam > 2.5, "r_rms*lam = {:e}", sol.r_rms * lam);
        // 有限箱 R=7.5（r_rms ~ 3.6，僅 2.1 倍相關長度）的 virial 漂移；
        // 連續體極限需 R >= 15，本鎖以離散有限箱實際值為界。
        assert!((sol.virial - 1.0).abs() < 0.45, "virial = {:e}", sol.virial);
    }

    fn max_abs_diff(a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0_f64, f64::max)
    }

    #[test]
    fn sparse_soliton_matches_dense_g3() {
        let geo = Geo::d6(10.5); // R_int = 7.5
        let solver = PureRustSymmetricEigensolver::new();
        let eig = decompose_k(&geo, &solver).expect("K eigensolve");
        for alpha in [0.0_f64, 0.05] {
            let dense =
                solve_soliton(&geo, &eig, 20.0, 7.5, alpha, 0xC3_0001).expect("dense soliton");
            let sparse = solve_soliton_sparse(&geo, 20.0, 7.5, alpha, 0.0, 0xC3_0001, &solver)
                .expect("sparse soliton");
            let phi_diff = max_abs_diff(&dense.phi, &sparse.phi);
            let potential_diff = max_abs_diff(&dense.potential, &sparse.potential);
            let h_diff = max_abs_diff(&dense.h, &sparse.h);
            println!(
                "alpha={alpha}: phi={phi_diff:e} potential={potential_diff:e} H={h_diff:e} e0={:e} etot={:e} iters={}/{}",
                (dense.e0 - sparse.e0).abs(),
                (dense.etot - sparse.etot).abs(),
                dense.iters,
                sparse.iters
            );
            assert!(phi_diff < 1.0e-10, "alpha={alpha}: phi diff {phi_diff:e}");
            assert!(
                potential_diff < 1.0e-10,
                "alpha={alpha}: potential diff {potential_diff:e}"
            );
            assert!(h_diff < 1.0e-10, "alpha={alpha}: H diff {h_diff:e}");
            for (label, dense_value, sparse_value) in [
                ("e0", dense.e0, sparse.e0),
                ("t", dense.t, sparse.t),
                ("u", dense.u, sparse.u),
                ("w", dense.w, sparse.w),
                ("etot", dense.etot, sparse.etot),
                ("virial", dense.virial, sparse.virial),
                ("r_rms", dense.r_rms, sparse.r_rms),
                ("max_psi_c", dense.max_psi_c, sparse.max_psi_c),
            ] {
                let diff = (dense_value - sparse_value).abs();
                assert!(diff < 1.0e-10, "alpha={alpha}: {label} diff {diff:e}");
            }
            assert_eq!(sparse.e_int, 0.0);
            assert_eq!(sparse.virial_higgs, sparse.virial);
        }
    }

    #[test]
    fn self_gravity_orbital_d_splitting_d6_vs_z3() {
        use crate::suites::common::{d6_geometry, projection_weights, z3_geometry};
        use sim_core::traits::SymmetricEigensolver;

        let solver = PureRustSymmetricEigensolver::new();
        let mut splits = Vec::new();
        for grid in ["D6", "Z3"] {
            let r_cut = 8.2_f64;
            let geo = if grid == "D6" {
                Geo::d6(r_cut)
            } else {
                Geo::z3(r_cut)
            };
            let eig = decompose_k(&geo, &solver).expect("K eigensolve");
            let sol = solve_soliton(&geo, &eig, 80.0, 5.2, 0.0, 0xC3_0002).expect("soliton");
            let n = geo.n();
            let (evals, vecs) = solver
                .solve_real_symmetric(n, &sol.h)
                .expect("final spectrum");
            let dec = if grid == "D6" {
                d6_geometry(r_cut, [0.0; 3])
            } else {
                z3_geometry(r_cut)
            };
            let w = projection_weights(&dec, &vecs, n, 2, 1.0);
            let mut idx: Vec<usize> = (0..n).collect();
            idx.sort_by(|&a, &b| {
                w[b].partial_cmp(&w[a])
                    .unwrap_or(core::cmp::Ordering::Equal)
            });
            let mut chosen: Vec<usize> = idx[..5.min(n)].to_vec();
            chosen.sort_by(|&a, &b| {
                evals[a]
                    .partial_cmp(&evals[b])
                    .unwrap_or(core::cmp::Ordering::Equal)
            });
            let e = chosen.iter().map(|&k| evals[k]).collect::<Vec<_>>();
            let split = e.last().unwrap() - e[0];
            splits.push((grid, split));
        }
        let d6 = splits.iter().find(|(g, _)| *g == "D6").unwrap().1;
        let z3 = splits.iter().find(|(g, _)| *g == "Z3").unwrap().1;
        assert!(d6 < 1.0e-12, "D6 split = {d6:e}");
        assert!(z3 > 1.0e-3, "Z3 split = {z3:e}");
    }
}
