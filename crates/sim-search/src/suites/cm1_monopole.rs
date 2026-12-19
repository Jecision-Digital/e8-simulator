//! M-1：準晶 DEC 上的 Dirac 磁單極子（立體角相位）、弦隱身與 2I/2O 簡併對決。
//!
//! 純 Zone B：幾何與 HO4 位能複用 `c3_dwave`；矩陣為複數厄米（Van Oosterom–Strackee 立體角）。

use sim_core::traits::HermitianEigensolver;
use sim_geom::lattice::DecComplex;

use crate::suites::common::{cross, dot, unit, vnorm, Potential, SuiteError, SuiteResult};

/// Van Oosterom–Strackee 有號立體角（`r_u, r_v` 為單位向量）。
pub fn solid_angle(r_u: [f64; 3], r_v: [f64; 3], n_north: [f64; 3]) -> f64 {
    // 注意：必須用 atan2(num, den) 保留象限；先除再 atan2(.,1) 會丟失分支。
    let num = dot(n_north, cross(r_u, r_v));
    let den = 1.0 + dot(n_north, r_u) + dot(n_north, r_v) + dot(r_u, r_v);
    2.0 * num.atan2(den)
}

/// 狄拉克弦相位：`theta_uv = 0.5 n_D omega_uv`。
pub fn string_phase(r_u: [f64; 3], r_v: [f64; 3], n_north: [f64; 3], n_d: f64) -> f64 {
    0.5 * n_d * solid_angle(r_u, r_v, n_north)
}

/// 挖掉原點後的保留索引（原點硬核 Dirichlet；鄰居 diag_sum 不動）。
pub fn kept_vertices(dec: &DecComplex) -> Vec<usize> {
    (0..dec.pos.len())
        .filter(|&u| vnorm(dec.pos[u]) >= 1.0e-9)
        .collect()
}

/// 複數厄米單極子哈密頓量（列優先 `H[row*n+col] = [re, im]`），`n` 為保留頂點數。
pub fn monopole_hamiltonian(
    dec: &DecComplex,
    n_north_raw: [f64; 3],
    n_d: f64,
) -> (Vec<[f64; 2]>, usize) {
    let n_north = unit(n_north_raw);
    let kept = kept_vertices(dec);
    let n = kept.len();
    let mut local = vec![usize::MAX; dec.pos.len()];
    for (k, &g) in kept.iter().enumerate() {
        local[g] = k;
    }
    let pot = Potential::Ho4;
    let mut h = vec![[0.0_f64; 2]; n * n];
    for (k, &g) in kept.iter().enumerate() {
        let r = vnorm(dec.pos[g]);
        h[k * n + k] = [dec.diag_sum[g] / dec.vol[g] + pot.value(r), 0.0];
    }
    for (eid, &(u, v)) in dec.edges.iter().enumerate() {
        let (ku, kv) = (local[u], local[v]);
        if ku == usize::MAX || kv == usize::MAX {
            continue;
        }
        let ru = unit(dec.pos[u]);
        let rv = unit(dec.pos[v]);
        let theta = string_phase(ru, rv, n_north, n_d);
        let amp = -dec.star1[eid] / (dec.vol[u] * dec.vol[v]).sqrt();
        let (s, c) = theta.sin_cos();
        h[ku * n + kv] = [amp * c, amp * s];
        h[kv * n + ku] = [amp * c, -amp * s];
    }
    (h, n)
}

/// 對單極子哈密頓量求升序特徵值。
// Lean4-Anchor: E8Simulator.MonopoleGauge.dirac_string_integer_invisibility
pub fn spectrum(
    dec: &DecComplex,
    n_north: [f64; 3],
    n_d: f64,
    solver: &dyn HermitianEigensolver,
) -> SuiteResult<(Vec<f64>, usize)> {
    let (h, n) = monopole_hamiltonian(dec, n_north, n_d);
    let (evals, _) = solver
        .solve_complex_hermitian(n, &h)
        .map_err(|reason| SuiteError::Eigensolver(reason.to_string()))?;
    Ok((evals, n))
}

/// 最低 6 顆基態總機率密度（`sum |psi|^2 / vol`；供 VTU 視覺化）。
pub fn ground_density(
    dec: &DecComplex,
    n_north: [f64; 3],
    n_d: f64,
    solver: &dyn HermitianEigensolver,
) -> SuiteResult<Vec<f64>> {
    let (h, n) = monopole_hamiltonian(dec, n_north, n_d);
    let (evals, vecs) = solver
        .solve_complex_hermitian(n, &h)
        .map_err(|reason| SuiteError::Eigensolver(reason.to_string()))?;
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| evals[a].total_cmp(&evals[b]));
    let kept = kept_vertices(dec);
    let mut density = vec![0.0_f64; dec.pos.len()];
    for (k, &g) in kept.iter().enumerate() {
        let prob: f64 = idx
            .iter()
            .take(6)
            .map(|&m| {
                let z = vecs[m * n + k];
                z[0] * z[0] + z[1] * z[1]
            })
            .sum();
        density[g] = prob / dec.vol[g];
    }
    Ok(density)
}

/// 最大絕對特徵值差（兩方向、同維度）。
pub fn max_spectrum_shift(a: &[f64], b: &[f64]) -> f64 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x - y).abs())
        .fold(0.0_f64, f64::max)
}

/// 把升序能階分群（相鄰差 < tol 算同群），回傳 `(start, len)`。
// Lean4-Anchor: E8Simulator.GroupRepresentations.double_cover_2o_vs_2i_spinor
pub fn groups(evals: &[f64], tol: f64) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0usize;
    for k in 1..evals.len() {
        if evals[k] - evals[k - 1] > tol {
            out.push((start, k - start));
            start = k;
        }
    }
    out.push((start, evals.len() - start));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::suites::common::{d6_geometry, z3_geometry};

    fn solver() -> crate::backend::ComputeBackend {
        crate::backend::ComputeBackend::select()
    }

    const N1: [f64; 3] = [0.17, 0.29, 0.94];
    const N2: [f64; 3] = [-0.61, 0.53, -0.59];

    #[test]
    fn string_is_invisible_for_integer_n_d_only() {
        let solver = solver();
        let dec = d6_geometry(7.5, [0.0; 3]);
        let (a, _) = spectrum(&dec, N1, 1.0, solver.hermitian()).expect("spectrum");
        let (b, _) = spectrum(&dec, N2, 1.0, solver.hermitian()).expect("spectrum");
        assert!(max_spectrum_shift(&a, &b) < 1.0e-13);
        let (c, _) = spectrum(&dec, N1, 0.5, solver.hermitian()).expect("spectrum");
        let (d, _) = spectrum(&dec, N2, 0.5, solver.hermitian()).expect("spectrum");
        assert!(max_spectrum_shift(&c, &d) > 1.0e-2);
    }

    #[test]
    fn nd5_d6_sixfold_vs_z3_two_plus_four() {
        let solver = solver();
        let d6 = d6_geometry(7.5, [0.0; 3]);
        let z3 = z3_geometry(7.5);
        let (ed, _) = spectrum(&d6, N1, 5.0, solver.hermitian()).expect("spectrum");
        let (ez, _) = spectrum(&z3, N1, 5.0, solver.hermitian()).expect("spectrum");
        assert!(ed[5] - ed[0] < 1.0e-12, "D6 split {}", ed[5] - ed[0]);
        assert!(ez[5] - ez[0] > 1.0e-3, "Z3 split {}", ez[5] - ez[0]);
        let tol = 1.0e-6;
        let mut sizes = groups(&ez[..6], tol)
            .into_iter()
            .map(|(_, len)| len)
            .collect::<Vec<_>>();
        sizes.sort_unstable();
        assert_eq!(sizes, vec![2, 4], "Z3 multiplet sizes {sizes:?}");
    }
}
