//! C-3：3d 原子／核子 d-波（l=2）在 I_h（D6）與 O_h（Z3 立方）格點上的零劈裂對照。
//!
//! 純 Zone B 實驗：只用 sim-geom 的點雲／DEC 幾何與 sim-core 的對稱特徵解。
//! 純量實對稱哈密頓量（自然單位 2m=1）：
//!   H_uu = diag_sum\[u]/vol\[u] + V(r_u)
//!   H_uv = -star1\[e]/sqrt(vol\[u] vol\[v])
//! 以笛卡兒調和多項式（乘 sqrt(vol)·exp(-r²/8)）投影挑出 s/p/d/f 多重態。

use sim_core::traits::SymmetricEigensolver;
use sim_geom::lattice::DecComplex;

pub use super::common::{
    d6_geometry, hamiltonian, projection_weights, z3_geometry, Potential, SuiteError, SuiteResult,
};

/// 單一幾何×位能的 d-波分析。
#[derive(Debug, Clone)]
pub struct Analysis {
    /// 頂點數。
    pub v: usize,
    /// Voronoi 散度誤差。
    pub div_err: f64,
    /// 5 條 d 態能量（升序）。
    pub d_energies: [f64; 5],
    /// d 態平均能量。
    pub ed: f64,
    /// 5 條 d 態最小投影純度。
    pub min_p2: f64,
    /// p 態平均能量。
    pub ep: f64,
    /// f 態 7 條能量（升序）。
    pub f_energies: [f64; 7],
    /// f 態最小投影純度。
    pub min_p3: f64,
}

/// 對一個幾何與位能求 d/p/f 多重態。
// Lean4-Anchor: E8Simulator.GroupRepresentations.ih_order_and_dwave_irrep
pub fn analyze(
    dec: &DecComplex,
    pot: Potential,
    center: Option<[f64; 3]>,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<Analysis> {
    analyze_scaled(dec, pot, center, 1.0, solver)
}

/// 同 [`analyze`]，但投影探針寬度乘上 `scale`（C-3b 解析度縮放用）。
pub fn analyze_scaled(
    dec: &DecComplex,
    pot: Potential,
    center: Option<[f64; 3]>,
    scale: f64,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<Analysis> {
    let n = dec.vol.len();
    let h = hamiltonian(dec, pot, center);
    let (evals, vecs) = solver
        .solve_real_symmetric(n, &h)
        .map_err(|reason| SuiteError::Eigensolver(reason.to_string()))?;
    let take = |l: usize, count: usize| -> (Vec<f64>, Vec<f64>) {
        let w = projection_weights(dec, &vecs, n, l, scale);
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_by(|&a, &b| w[b].total_cmp(&w[a]));
        let chosen = &idx[..count.min(n)];
        let mut energies = chosen.iter().map(|&k| evals[k]).collect::<Vec<_>>();
        energies.sort_by(f64::total_cmp);
        let min_p = chosen.iter().map(|&k| w[k]).fold(f64::INFINITY, f64::min);
        (energies, vec![min_p])
    };
    let (d_e, d_p) = take(2, 5);
    let (p_e, _) = take(1, 3);
    let (f_e, f_p) = take(3, 7);
    let mut d_energies = [0.0_f64; 5];
    d_energies.copy_from_slice(&d_e[..5]);
    let mut f_energies = [0.0_f64; 7];
    f_energies.copy_from_slice(&f_e[..7]);
    Ok(Analysis {
        v: n,
        div_err: dec.div_err,
        d_energies,
        ed: d_energies.iter().sum::<f64>() / 5.0,
        min_p2: d_p[0],
        ep: p_e.iter().sum::<f64>() / 3.0,
        f_energies,
        min_p3: f_p[0],
    })
}

/// 回傳 d 態總密度與第一條 d 態有號波函數（供 VTU 視覺化；不改動既有 analyze）。
pub fn d_wave_densities(
    dec: &DecComplex,
    pot: Potential,
    center: Option<[f64; 3]>,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<(Vec<f64>, Vec<f64>)> {
    let n = dec.vol.len();
    let h = hamiltonian(dec, pot, center);
    let (_, vecs) = solver
        .solve_real_symmetric(n, &h)
        .map_err(|reason| SuiteError::Eigensolver(reason.to_string()))?;
    let weights = projection_weights(dec, &vecs, n, 2, 1.0);
    let mut idx: Vec<usize> = (0..n).collect();
    idx.sort_by(|&a, &b| weights[b].total_cmp(&weights[a]));
    let chosen = &idx[..5.min(n)];
    let mut density = vec![0.0_f64; n];
    for &k in chosen {
        for u in 0..n {
            let value = vecs[k * n + u];
            density[u] += value * value / dec.vol[u];
        }
    }
    let k0 = chosen[0];
    let mode0 = (0..n)
        .map(|u| vecs[k0 * n + u] / dec.vol[u].sqrt())
        .collect();
    Ok((density, mode0))
}

impl Analysis {
    /// d 劈裂 E5-E1。
    pub fn d_split(&self) -> f64 {
        self.d_energies[4] - self.d_energies[0]
    }
    /// 相對劈裂（除以 Ed-Ep）。
    pub fn d_rel(&self) -> f64 {
        (self.ed - self.ep).abs().max(1.0e-12)
    }
    /// d 分裂形態："5"（無劈裂）／"2+3"／"other"。
    // Lean4-Anchor: E8Simulator.GroupRepresentations.oh_order_and_max_dim
    pub fn d_pattern(&self) -> &'static str {
        let e = self.d_energies;
        if (e[4] - e[0]).abs() < 1.0e-10 {
            return "5";
        }
        let gaps = [e[1] - e[0], e[2] - e[1], e[3] - e[2], e[4] - e[3]];
        let mut max_i = 0;
        for i in 1..4 {
            if gaps[i] > gaps[max_i] {
                max_i = i;
            }
        }
        if max_i == 1 {
            "2+3"
        } else {
            "other"
        }
    }
    /// f 分裂形態："7"／"3+4"／"1+3+3"／"other"。
    // Lean4-Anchor: E8Simulator.GroupRepresentations.ih_forbids_2p_1f_mixing
    pub fn f_pattern(&self) -> &'static str {
        let e = self.f_energies;
        if (e[6] - e[0]).abs() < 1.0e-10 {
            return "7";
        }
        let gaps = (1..7).map(|i| e[i] - e[i - 1]).collect::<Vec<_>>();
        let mut max_i = 0;
        for i in 1..6 {
            if gaps[i] > gaps[max_i] {
                max_i = i;
            }
        }
        match max_i {
            2 => "3+4",
            3 => "4+3",
            0 => "1+3+3",
            _ => "other",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ho4_d6_zero_split_vs_z3_oh_split() {
        let backend = crate::backend::ComputeBackend::select();
        let solver = backend.symmetric();
        let d6 = analyze(
            &d6_geometry(7.5, [0.0; 3]),
            Potential::Ho4,
            None,
            solver.as_ref(),
        )
        .expect("analyze");
        let z3 =
            analyze(&z3_geometry(7.5), Potential::Ho4, None, solver.as_ref()).expect("analyze");
        assert!(d6.d_split() < 1.0e-12, "D6 d-split = {:e}", d6.d_split());
        assert!(z3.d_split() > 1.0e-3, "Z3 d-split = {:e}", z3.d_split());
        assert_eq!(z3.d_pattern(), "2+3", "Z3 pattern = {}", z3.d_pattern());
    }
}
