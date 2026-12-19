//! v0.7-W2：平直背景精確解析曲率雅可比 `J`、`H^(R^2)`／`H^(EH)`、微分同胚零模分離、
//! 精確 `gamma_crit`、四面體正則度與虧角對偶關聯（純 Zone B，消費 Zone A `sim_geom::regge`）。

use sim_core::traits::SymmetricEigensolver;
use sim_geom::regge::{
    evaluate_action, simplex_geom_and_derivs, ReggeActionParams, ReggeError, SimplexGeom,
    SimplicialComplex,
};

use crate::suites::common::{SuiteError, SuiteResult};
use crate::ComputeBackend;

fn to_suite(error: ReggeError) -> SuiteError {
    SuiteError::Numeric(format!("regge: {error}"))
}

/// 平直背景精確曲率雅可比與兩個 Hessian（`n_deep x n_deep`）。
#[derive(Debug, Clone)]
pub struct FlatHessian {
    /// 深層內域邊數（自由變數維度）。
    pub n_deep: usize,
    /// 內域鉸鏈數（`J` 的列數）。
    pub n_int: usize,
    /// 純深層頂點數。
    pub v_deep: usize,
    /// 內域鉸鏈全域索引（升序）。
    pub int_edges: Vec<usize>,
    /// 深層內域邊全域索引（升序）。
    pub deep_edges: Vec<usize>,
    /// `J[row * n_deep + col]`（列優先）。
    pub j: Vec<f64>,
    /// `H^(R^2)_{gamma=1}`（`n_deep x n_deep`）。
    pub h_r2: Vec<f64>,
    /// `H^(EH)_{kappa=1}`（`n_deep x n_deep`）。
    pub h_eh: Vec<f64>,
    /// `||H_EH - H_EH^T||_inf`。
    pub eh_sym_err: f64,
    /// 內域鉸鏈虧角（平直背景應為 0）。
    pub deficits: Vec<f64>,
    /// 每條邊對偶體積。
    pub dual_volumes: Vec<f64>,
    /// 四面體體積總和。
    pub total_volume: f64,
    /// 平直每顆四面體 `det G`。
    pub flat_det: Vec<f64>,
    /// 平直四面體正則度最小值。
    pub min_q_reg: f64,
    /// 平直四面體正則度平均值。
    pub mean_q_reg: f64,
    /// 平直最大內域虧角。
    pub max_abs_interior_deficit: f64,
}

/// 無量綱四面體正則度（正四面體 = 1）。
pub fn tet_q_reg(geom: &SimplexGeom, s_tet: &[f64; 6]) -> f64 {
    let mean_s = s_tet.iter().sum::<f64>() / 6.0;
    if mean_s <= 0.0 {
        return 0.0;
    }
    6.0 * 2.0_f64.sqrt() * geom.volume / mean_s.powf(1.5)
}

/// 深層頂點數：所有相連邊皆為深層內域邊之頂點。
pub fn count_deep_vertices(complex: &SimplicialComplex) -> usize {
    let mut is_deep_vertex = vec![true; complex.num_vertices];
    for (eid, edge) in complex.edges.iter().enumerate() {
        if !complex.is_deep_interior_edge[eid] {
            is_deep_vertex[edge[0]] = false;
            is_deep_vertex[edge[1]] = false;
        }
    }
    is_deep_vertex.iter().filter(|&&flag| flag).count()
}

/// 組裝平直背景精確解析 Hessian（零有限差分）。
pub fn analyze_flat_hessian(complex: &SimplicialComplex) -> SuiteResult<FlatHessian> {
    let sigma = complex.flat_sigma();
    let params_eh = ReggeActionParams {
        kappa_eh: 1.0,
        gamma_r2: 0.0,
        lambda_vol: 0.0,
        mu_barrier: 0.0,
    };
    let evaluation = evaluate_action(complex, &sigma, &params_eh).map_err(to_suite)?;
    let int_edges: Vec<usize> = (0..complex.edges.len())
        .filter(|&edge| complex.is_interior_edge[edge])
        .collect();
    let deep_edges: Vec<usize> = (0..complex.edges.len())
        .filter(|&edge| complex.is_deep_interior_edge[edge])
        .collect();
    let n_int = int_edges.len();
    let n_deep = deep_edges.len();
    if n_deep == 0 {
        return Err(SuiteError::InvalidInput(
            "no deep interior edges".to_string(),
        ));
    }
    let mut int_row = vec![usize::MAX; complex.edges.len()];
    for (row, &edge) in int_edges.iter().enumerate() {
        int_row[edge] = row;
    }
    let mut deep_col = vec![usize::MAX; complex.edges.len()];
    for (col, &edge) in deep_edges.iter().enumerate() {
        deep_col[edge] = col;
    }
    let s_edge: Vec<f64> = sigma.iter().map(|&value| (2.0 * value).exp()).collect();
    let mut jacobian = vec![0.0_f64; n_int * n_deep];
    let mut flat_det = Vec::with_capacity(complex.tets.len());
    let mut min_q_reg = f64::INFINITY;
    let mut sum_q_reg = 0.0;
    for tet_edges in &complex.tet_edges {
        let mut s_tet = [0.0_f64; 6];
        for (k, &edge) in tet_edges.iter().enumerate() {
            s_tet[k] = s_edge[edge];
        }
        let (geom, derivs) = simplex_geom_and_derivs(s_tet).map_err(to_suite)?;
        let q = tet_q_reg(&geom, &s_tet);
        min_q_reg = min_q_reg.min(q);
        sum_q_reg += q;
        flat_det.push(geom.det_g);
        for k in 0..6 {
            let hinge = tet_edges[k];
            let row = int_row[hinge];
            if row == usize::MAX {
                continue;
            }
            for m in 0..6 {
                let variable = tet_edges[m];
                let col = deep_col[variable];
                if col == usize::MAX {
                    continue;
                }
                jacobian[row * n_deep + col] -= 2.0 * s_edge[variable] * derivs.d_theta_ds[k][m];
            }
        }
    }
    // H^(R^2) = 2 sum_h (s_h / V_h) j_h j_h^T
    let mut h_r2 = vec![0.0_f64; n_deep * n_deep];
    for (row, &hinge) in int_edges.iter().enumerate() {
        let weight = 2.0 * s_edge[hinge] / evaluation.dual_volumes[hinge];
        for a in 0..n_deep {
            let ja = jacobian[row * n_deep + a];
            if ja == 0.0 {
                continue;
            }
            for b in 0..n_deep {
                h_r2[a * n_deep + b] += weight * ja * jacobian[row * n_deep + b];
            }
        }
    }
    // H^(EH) = -diag(l_a) J[deep rows]
    let mut h_eh = vec![0.0_f64; n_deep * n_deep];
    for (a, &edge) in deep_edges.iter().enumerate() {
        let row = int_row[edge];
        if row == usize::MAX {
            return Err(SuiteError::InvalidInput(
                "deep edge is not interior".to_string(),
            ));
        }
        let ell = sigma[edge].exp();
        for b in 0..n_deep {
            h_eh[a * n_deep + b] = -ell * jacobian[row * n_deep + b];
        }
    }
    let mut eh_sym_err = 0.0_f64;
    for a in 0..n_deep {
        for b in 0..n_deep {
            let d = (h_eh[a * n_deep + b] - h_eh[b * n_deep + a]).abs();
            eh_sym_err = eh_sym_err.max(d);
        }
    }
    let n_tets = complex.tets.len() as f64;
    Ok(FlatHessian {
        n_deep,
        n_int,
        v_deep: count_deep_vertices(complex),
        int_edges,
        deep_edges,
        j: jacobian,
        h_r2,
        h_eh,
        eh_sym_err,
        deficits: evaluation.deficits,
        dual_volumes: evaluation.dual_volumes,
        total_volume: evaluation.total_volume,
        flat_det,
        min_q_reg,
        mean_q_reg: sum_q_reg / n_tets,
        max_abs_interior_deficit: evaluation.max_abs_interior_deficit,
    })
}

/// 平直背景 Hessian 的特徵分析、微分同胚零模與精確 `gamma_crit`。
#[derive(Debug, Clone)]
pub struct HessianAnalysis {
    /// 純深層頂點數。
    pub v_deep: usize,
    /// 深層內域邊數。
    pub n_deep: usize,
    /// `H^(R^2)` 零模數。
    pub n_zero_r2: usize,
    /// `H^(EH)` 零模數。
    pub n_zero_eh: usize,
    /// 物理子空間維度。
    pub n_phys: usize,
    /// `H^(EH)` 對稱殘差。
    pub eh_sym_err: f64,
    /// 物理子空間內 `H^(EH)` 負特徵值數（離散 GHP 模）。
    pub n_neg_eh: usize,
    /// `H^(R^2)` 物理子空間最小正特徵值。
    pub lam_min_r2_phys: f64,
    /// 精確臨界耦合。
    pub gamma_crit: f64,
    /// 物理子空間 `H^(R^2)` 特徵值。
    pub lambda_phys: Vec<f64>,
    /// 物理子空間標準正交基 `U_phys[i * n_phys + j]`。
    pub u_phys: Vec<f64>,
    /// 物理子空間 `H^(EH)` 矩陣。
    pub h_eh_phys: Vec<f64>,
    /// 物理子空間 `H^(R^2)` 對角矩陣。
    pub h_r2_phys: Vec<f64>,
}

fn symmetric_eigen(
    solver: &dyn SymmetricEigensolver,
    n: usize,
    matrix: &[f64],
) -> SuiteResult<(Vec<f64>, Vec<f64>)> {
    solver
        .solve_real_symmetric(n, matrix)
        .map_err(|message| SuiteError::Eigensolver(message.to_string()))
}

/// 對平直 Hessian 做特徵分析並回傳精確 `gamma_crit` 與物理／規範基。
pub fn hessian_analysis(
    flat: &FlatHessian,
    backend: &ComputeBackend,
) -> SuiteResult<HessianAnalysis> {
    let solver = backend.symmetric();
    let n_deep = flat.n_deep;
    let (lambda_r2, vecs_r2) = symmetric_eigen(solver.as_ref(), n_deep, &flat.h_r2)?;
    let lam_max = lambda_r2.last().copied().unwrap_or(0.0).max(0.0);
    let threshold = 1.0e-10 * lam_max.max(1.0e-300);
    let n_zero_r2 = lambda_r2
        .iter()
        .filter(|&&value| value <= threshold)
        .count();
    let n_phys = n_deep - n_zero_r2;
    if n_phys == 0 {
        return Err(SuiteError::InvalidInput("no physical subspace".to_string()));
    }
    let lam_min_r2_phys = lambda_r2[n_zero_r2];
    let mut u_phys = vec![0.0_f64; n_deep * n_phys];
    for j in 0..n_phys {
        let column = n_zero_r2 + j;
        for i in 0..n_deep {
            u_phys[i * n_phys + j] = vecs_r2[column * n_deep + i];
        }
    }
    // H_EH_phys = U^T H_EH U
    let mut h_eh_phys = vec![0.0_f64; n_phys * n_phys];
    for a in 0..n_phys {
        for b in 0..n_phys {
            let mut value = 0.0;
            for i in 0..n_deep {
                let ua = u_phys[i * n_phys + a];
                if ua == 0.0 {
                    continue;
                }
                for j in 0..n_deep {
                    value += ua * flat.h_eh[i * n_deep + j] * u_phys[j * n_phys + b];
                }
            }
            h_eh_phys[a * n_phys + b] = value;
        }
    }
    let (lambda_eh_full, _) = symmetric_eigen(solver.as_ref(), n_deep, &flat.h_eh)?;
    let eh_scale = lambda_eh_full
        .iter()
        .map(|value| value.abs())
        .fold(0.0_f64, f64::max)
        .max(1.0e-300);
    let n_zero_eh = lambda_eh_full
        .iter()
        .filter(|&&value| value.abs() <= 1.0e-10 * eh_scale)
        .count();
    let (lambda_eh_phys, _) = symmetric_eigen(solver.as_ref(), n_phys, &h_eh_phys)?;
    let phys_scale = lambda_eh_phys
        .iter()
        .map(|value| value.abs())
        .fold(0.0_f64, f64::max)
        .max(1.0e-300);
    let n_neg_eh = lambda_eh_phys
        .iter()
        .filter(|&&value| value < -1.0e-10 * phys_scale)
        .count();
    // G_GHP = Lambda^{-1/2} H_EH_phys Lambda^{-1/2}
    let mut g_ghp = vec![0.0_f64; n_phys * n_phys];
    for a in 0..n_phys {
        let ia = lambda_r2[n_zero_r2 + a];
        if ia <= 0.0 {
            return Err(SuiteError::Numeric(
                "non-positive physical R2 eigenvalue".to_string(),
            ));
        }
        for b in 0..n_phys {
            let ib = lambda_r2[n_zero_r2 + b];
            g_ghp[a * n_phys + b] = h_eh_phys[a * n_phys + b] / (ia.sqrt() * ib.sqrt());
        }
    }
    let (lambda_ghp, _) = symmetric_eigen(solver.as_ref(), n_phys, &g_ghp)?;
    let gamma_crit = (-lambda_ghp.first().copied().unwrap_or(0.0)).max(0.0);
    Ok(HessianAnalysis {
        v_deep: flat.v_deep,
        n_deep,
        n_zero_r2,
        n_zero_eh,
        n_phys,
        eh_sym_err: flat.eh_sym_err,
        n_neg_eh,
        lam_min_r2_phys,
        gamma_crit,
        lambda_phys: lambda_r2[n_zero_r2..].to_vec(),
        u_phys,
        h_eh_phys,
        h_r2_phys: lambda_r2[n_zero_r2..].to_vec(),
    })
}

/// 把完整 `sigma` 向量投影到深層子空間。
pub fn gather_deep(flat: &FlatHessian, sigma: &[f64]) -> Vec<f64> {
    flat.deep_edges.iter().map(|&edge| sigma[edge]).collect()
}

/// 漲落分解：回傳 `(rms_phys, rms_diffeo)`（皆以 `sqrt(n_deep)` 正規化）。
pub fn project_fluctuation(analysis: &HessianAnalysis, delta: &[f64]) -> (f64, f64) {
    let n_deep = analysis.n_deep;
    let n_phys = analysis.n_phys;
    let mut norm2 = 0.0;
    for value in delta {
        norm2 += value * value;
    }
    let mut phys2 = 0.0;
    for j in 0..n_phys {
        let mut coefficient = 0.0;
        for i in 0..n_deep {
            coefficient += analysis.u_phys[i * n_phys + j] * delta[i];
        }
        phys2 += coefficient * coefficient;
    }
    let scale = n_deep as f64;
    let rms_phys = (phys2 / scale).sqrt();
    let rms_diffeo = ((norm2 - phys2).max(0.0) / scale).sqrt();
    (rms_phys, rms_diffeo)
}

/// 幾何正則度統計（四面體 q_reg、行列式比、虧角、體積）。
#[derive(Debug, Clone)]
pub struct RegularityStats {
    /// 平均 q_reg。
    pub mean_q_reg: f64,
    /// 最小 q_reg。
    pub min_q_reg: f64,
    /// 最小 `det G / det G_flat`。
    pub min_det_ratio: f64,
    /// 內域均方根虧角 `sqrt(mean_h eps_h^2)`。
    pub eps_rms: f64,
    /// 最大絕對內域虧角（對照用）。
    pub max_abs_eps: f64,
    /// 體積總和。
    pub total_volume: f64,
    /// 曲率密度 `(1/V_tot) sum s_h eps_h^2 / V_h`（內域鉸鏈）。
    pub mean_r_density: f64,
}

/// 量測一組 `sigma` 的正則度與曲率密度。
pub fn regularity_stats(
    complex: &SimplicialComplex,
    sigma: &[f64],
    action: &ReggeActionParams,
) -> SuiteResult<RegularityStats> {
    let evaluation = evaluate_action(complex, sigma, action).map_err(to_suite)?;
    let flat = complex.flat_sigma();
    let mut sum_q = 0.0;
    let mut min_q = f64::INFINITY;
    let mut min_det_ratio = f64::INFINITY;
    for tet_edges in &complex.tet_edges {
        let mut s_tet = [0.0_f64; 6];
        let mut s_flat = [0.0_f64; 6];
        for (k, &edge) in tet_edges.iter().enumerate() {
            s_tet[k] = (2.0 * sigma[edge]).exp();
            s_flat[k] = (2.0 * flat[edge]).exp();
        }
        let geom = simplex_geom_and_derivs(s_tet).map_err(to_suite)?.0;
        let geom_flat = simplex_geom_and_derivs(s_flat).map_err(to_suite)?.0;
        let q = tet_q_reg(&geom, &s_tet);
        sum_q += q;
        if q < min_q {
            min_q = q;
        }
        let ratio = geom.det_g / geom_flat.det_g;
        if ratio < min_det_ratio {
            min_det_ratio = ratio;
        }
    }
    let n_tets = complex.tets.len() as f64;
    let mut r_density = 0.0;
    for (edge, &interior) in complex.is_interior_edge.iter().enumerate() {
        if !interior {
            continue;
        }
        let deficit = evaluation.deficits[edge];
        let dual = evaluation.dual_volumes[edge];
        if dual > 0.0 {
            r_density += (2.0 * sigma[edge]).exp() * deficit * deficit / dual;
        }
    }
    let volume = evaluation.total_volume.max(1.0e-300);
    let mut sum_eps2 = 0.0;
    let mut n_int = 0usize;
    for (edge, &interior) in complex.is_interior_edge.iter().enumerate() {
        if interior {
            let deficit = evaluation.deficits[edge];
            sum_eps2 += deficit * deficit;
            n_int += 1;
        }
    }
    let eps_rms = if n_int > 0 {
        (sum_eps2 / n_int as f64).sqrt()
    } else {
        0.0
    };
    Ok(RegularityStats {
        mean_q_reg: sum_q / n_tets,
        min_q_reg: min_q,
        min_det_ratio,
        eps_rms,
        max_abs_eps: evaluation.max_abs_interior_deficit,
        total_volume: evaluation.total_volume,
        mean_r_density: r_density / volume,
    })
}

/// 對角化作用量在 `sigma` 處的數值 Hessian（`free_edges` 子空間，步長 `1e-5`）。
/// 用於驗證「穩定化參數點是否為真極小」——負特徵值即為鞍點方向。
pub fn curvature_spectrum(
    complex: &SimplicialComplex,
    sigma: &[f64],
    free_edges: &[usize],
    action: &ReggeActionParams,
    solver: &dyn SymmetricEigensolver,
) -> SuiteResult<Vec<f64>> {
    let n = free_edges.len();
    let h = 1.0e-5;
    let value = |point: &[f64]| -> SuiteResult<f64> {
        Ok(evaluate_action(complex, point, action)
            .map_err(to_suite)?
            .total)
    };
    let mut matrix = vec![0.0_f64; n * n];
    for a in 0..n {
        for b in 0..n {
            let mut pp = sigma.to_vec();
            let mut pm = sigma.to_vec();
            let mut mp = sigma.to_vec();
            let mut mm = sigma.to_vec();
            pp[free_edges[a]] += h;
            pp[free_edges[b]] += h;
            pm[free_edges[a]] += h;
            pm[free_edges[b]] -= h;
            mp[free_edges[a]] -= h;
            mp[free_edges[b]] += h;
            mm[free_edges[a]] -= h;
            mm[free_edges[b]] -= h;
            matrix[a * n + b] =
                (value(&pp)? - value(&pm)? - value(&mp)? + value(&mm)?) / (4.0 * h * h);
        }
    }
    symmetric_eigen(solver, n, &matrix).map(|(eigenvalues, _)| eigenvalues)
}

/// 依對偶圖距離分箱的內域鉸鏈虧角關聯 `(d, C(d)/C(0), pairs)`（`d = 0..=4`）。
///
/// 兩條鉸鏈的距離定義為「同時包含兩者之四面體」的最少對偶步數（共享一個四面體 = 0）。
pub fn correlation_by_dual_distance(
    complex: &SimplicialComplex,
    deficits: &[Vec<f64>],
) -> SuiteResult<Vec<(usize, f64, usize)>> {
    if deficits.is_empty() {
        return Err(SuiteError::InvalidInput("empty deficit series".to_string()));
    }
    let hinges: Vec<usize> = (0..complex.edges.len())
        .filter(|&edge| complex.is_interior_edge[edge])
        .collect();
    let n = hinges.len();
    if n < 2 {
        return Err(SuiteError::InvalidInput(
            "too few interior hinges".to_string(),
        ));
    }
    let mut local = vec![usize::MAX; complex.edges.len()];
    for (index, &edge) in hinges.iter().enumerate() {
        local[edge] = index;
    }
    // 鉸鏈鄰接（同屬一顆四面體）與每條鉸鏈的樣本平均虧角。
    let mut adjacency: Vec<Vec<usize>> = vec![Vec::new(); n];
    for tet_edges in &complex.tet_edges {
        for k in 0..6 {
            let a = local[tet_edges[k]];
            if a == usize::MAX {
                continue;
            }
            for m in (k + 1)..6 {
                let b = local[tet_edges[m]];
                if b == usize::MAX {
                    continue;
                }
                adjacency[a].push(b);
                adjacency[b].push(a);
            }
        }
    }
    for neighbours in &mut adjacency {
        neighbours.sort_unstable();
        neighbours.dedup();
    }
    let mean_deficit: Vec<f64> = (0..n)
        .map(|index| {
            let edge = hinges[index];
            deficits.iter().map(|row| row[edge]).sum::<f64>() / deficits.len() as f64
        })
        .collect();
    let bins = 5usize;
    let mut sums = vec![0.0_f64; bins];
    let mut pairs = vec![0usize; bins];
    pairs[0] = n;
    let mut variance = 0.0_f64;
    for index in 0..n {
        let mut accumulator = 0.0;
        for row in deficits {
            let centred = row[hinges[index]] - mean_deficit[index];
            accumulator += centred * centred;
        }
        variance += accumulator / deficits.len() as f64;
    }
    variance /= n as f64;
    // 每條鉸鏈做一次 BFS（上限距離 4）。
    let mut distance = vec![usize::MAX; n];
    let mut queue: Vec<usize> = Vec::with_capacity(n);
    for source in 0..n {
        for slot in distance.iter_mut() {
            *slot = usize::MAX;
        }
        queue.clear();
        distance[source] = 0;
        queue.push(source);
        let mut head = 0usize;
        while head < queue.len() {
            let node = queue[head];
            head += 1;
            let depth = distance[node];
            if depth >= bins - 1 {
                continue;
            }
            for &next in &adjacency[node] {
                if distance[next] == usize::MAX {
                    distance[next] = depth + 1;
                    queue.push(next);
                }
            }
        }
        for target in (source + 1)..n {
            let d = distance[target];
            if d == usize::MAX || d >= bins {
                continue;
            }
            let mut accumulator = 0.0;
            for row in deficits {
                accumulator += (row[hinges[source]] - mean_deficit[source])
                    * (row[hinges[target]] - mean_deficit[target]);
            }
            sums[d] += accumulator / deficits.len() as f64;
            pairs[d] += 1;
        }
    }
    let mut rows = Vec::with_capacity(bins);
    for d in 0..bins {
        let value = if pairs[d] == 0 {
            0.0
        } else if d == 0 {
            1.0
        } else if variance <= 0.0 {
            0.0
        } else {
            sums[d] / pairs[d] as f64 / variance
        };
        rows.push((d, value, pairs[d]));
    }
    Ok(rows)
}
