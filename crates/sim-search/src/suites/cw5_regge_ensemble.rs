//! v0.7-W2：`QG-3A` 四張實測表——5-cell 閉流形 GHP 崩潰 vs R² 穩定（＋Schwinger–Dyson）、
//! 平直 `D6`/`Z^3`/`Poisson` 解析 Hessian 與精確 `gamma_crit`、`D6` 動態系綜物理／規範分解、
//! 三網格抗皺縮（Anti-Crumpling）掃描。
//!
//! 所有 HMC 與解析 Hessian 邏輯都在 [`crate::suites::cw5_regge_hmc`]；本檔只組表。

use sim_geom::lattice::generate_poisson_points;
use sim_geom::regge::{ReggeActionParams, SimplicialComplex};

use crate::suites::common::{SuiteError, SuiteResult};
use crate::suites::cw5_regge_hessian::{
    analyze_flat_hessian, curvature_spectrum, gather_deep, hessian_analysis, project_fluctuation,
    regularity_stats, FlatHessian, HessianAnalysis, RegularityStats,
};
use crate::suites::cw5_regge_hmc::{run_hmc, HmcEnsemble, HmcParams};
use crate::ComputeBackend;

/// `kappa`（EH 係數）固定 1。
pub const KAPPA: f64 = 1.0;
/// 體積項係數（Table 3/4 固定）。
pub const LAMBDA_V: f64 = 0.2;
/// 屏障係數（Table 3/4 固定）。
pub const MU_B: f64 = 0.05;
/// 規格草案的 R² 係數（實測為鞍點，見 [`table1a`] 註記）。
pub const SPEC_GAMMA: f64 = 0.5;
/// 規格草案的體積係數。
pub const SPEC_LAMBDA_V: f64 = 0.2;
/// 實測穩定 R² 係數（正定 Hessian 全 > 0）。
pub const STABLE_GAMMA: f64 = 1.0;
/// 實測穩定體積係數。
pub const STABLE_LAMBDA_V: f64 = 10.0;

fn action(kappa: f64, gamma: f64, lambda: f64, mu: f64) -> ReggeActionParams {
    ReggeActionParams {
        kappa_eh: kappa,
        gamma_r2: gamma,
        lambda_vol: lambda,
        mu_barrier: mu,
    }
}

/// 三種等密度網格。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshKind {
    /// E8->H3 切投 (D_6)。
    D6,
    /// 立方 (Z^3)（Kuhn 剖分）。
    CubicZ3,
    /// Poisson 無序 Voronoi（固定種子）。
    Poisson,
}

impl MeshKind {
    /// 表格標籤。
    pub fn label(self) -> &'static str {
        match self {
            Self::D6 => "D6",
            Self::CubicZ3 => "Z3",
            Self::Poisson => "Poisson",
        }
    }
}

/// 由既有確定性產生器建構複形（`r_cut` 為外截半徑，內域半徑 `r_int = r_cut - 3`）。
pub fn build_mesh(kind: MeshKind, r_cut: f64, seed: u64) -> SuiteResult<SimplicialComplex> {
    let built = match kind {
        MeshKind::D6 => SimplicialComplex::from_d6(r_cut, [0.0, 0.0, 0.0]),
        MeshKind::CubicZ3 => SimplicialComplex::from_cubic_z3(r_cut),
        MeshKind::Poisson => {
            let points = generate_poisson_points(r_cut, seed);
            SimplicialComplex::from_points_delaunay(&points, r_cut - 3.0)
        }
    };
    built.map_err(|error| SuiteError::Geometry(format!("{}: {error}", kind.label())))
}

fn deep_edges(complex: &SimplicialComplex) -> Vec<usize> {
    (0..complex.edges.len())
        .filter(|&edge| complex.is_deep_interior_edge[edge])
        .collect()
}

/// 5-cell 閉流形 HMC 的統一設定（`action` 已含 `kappa, gamma, lambda, mu_B`）。
fn five_cell_params(
    action: ReggeActionParams,
    alpha: f64,
    beta: f64,
    burn_in: usize,
    production: usize,
    seed: u64,
) -> HmcParams {
    HmcParams {
        action,
        beta,
        alpha,
        burn_in,
        production,
        leapfrog_steps: 10,
        thin: 1,
        eps_init: 0.02,
        seed,
        target_acc: 0.75,
        pre_minimize_steps: 3000,
        auto_tune: true,
    }
}

/// Table 1A 單列。
#[derive(Debug, Clone)]
pub struct Table1ARow {
    /// 參數組標籤。
    pub label: &'static str,
    /// `gamma`。
    pub gamma: f64,
    /// `lambda_V`。
    pub lambda: f64,
    /// 反溫度。
    pub beta: f64,
    /// 凍結步長。
    pub eps: f64,
    /// 生產期接受率。
    pub acc: f64,
    /// 撞牆拒斥。
    pub simplex_rejects: usize,
    /// `mean |Delta H|`。
    pub mean_abs_dh: f64,
    /// Jarzynski。
    pub jarzynski: f64,
    /// Schwinger–Dyson 指標。
    pub sd_eq: f64,
    /// 自由邊 `sigma` 平均。
    pub mean_sigma: f64,
    /// `rms(delta sigma)`。
    pub rms_dsigma: f64,
    /// `beta * Var`。
    pub beta_times_var: f64,
    /// 平均 `epsilon_rms`。
    pub mean_eps_rms: f64,
    /// 平均總體積。
    pub mean_volume: f64,
}

fn five_cell_row(
    label: &'static str,
    complex: &SimplicialComplex,
    params: &HmcParams,
) -> SuiteResult<Table1ARow> {
    let free: Vec<usize> = (0..complex.num_edges()).collect();
    let ensemble = run_hmc(complex, &complex.flat_sigma(), &free, params)?;
    let n_free = free.len() as f64;
    let mean_var = ensemble.sample_var_sigma.iter().sum::<f64>() / n_free;
    let mean_sigma = ensemble.sample_mean_sigma.iter().sum::<f64>() / n_free;
    let mean_eps_rms =
        ensemble.eps_rms_series.iter().sum::<f64>() / ensemble.eps_rms_series.len().max(1) as f64;
    let mut volume = 0.0;
    for sample in &ensemble.samples {
        volume += regularity_stats(complex, sample, &params.action)?.total_volume;
    }
    volume /= ensemble.samples.len() as f64;
    Ok(Table1ARow {
        label,
        gamma: params.action.gamma_r2,
        lambda: params.action.lambda_vol,
        beta: params.beta,
        eps: ensemble.eps_used,
        acc: ensemble.acc_rate,
        simplex_rejects: ensemble.simplex_rejects,
        mean_abs_dh: ensemble.mean_abs_dh,
        jarzynski: ensemble.jarzynski_mean,
        sd_eq: ensemble.sd_eq,
        mean_sigma,
        rms_dsigma: mean_var.sqrt(),
        beta_times_var: params.beta * mean_var,
        mean_eps_rms,
        mean_volume: volume,
    })
}

/// Table 1A：純 EH 逃逸 ＋（實測穩定）R² 溫標掃描 ＋ 規格鞍點對照。
pub fn table1a() -> SuiteResult<Vec<Table1ARow>> {
    let five = SimplicialComplex::five_cell_s3(1.0)
        .map_err(|error| SuiteError::Geometry(error.to_string()))?;
    let mut rows = Vec::new();
    // 純 EH：共形模無下界（從平直參考起跑，不暖身）。
    let mut eh = five_cell_params(
        action(KAPPA, 0.0, 0.0, MU_B),
        -1.0,
        1.0,
        100,
        200,
        0xC5_0011,
    );
    eh.pre_minimize_steps = 0;
    rows.push(five_cell_row("EH_only", &five, &eh)?);
    // 規格草案 (gamma = 0.5, lambda = 0.2)：實測為鞍點（見 curvature_spectrum 鎖）。
    let spec = five_cell_params(
        action(KAPPA, SPEC_GAMMA, SPEC_LAMBDA_V, MU_B),
        -1.0,
        1.0,
        300,
        600,
        0xC5_0012,
    );
    rows.push(five_cell_row("R2_spec_saddle", &five, &spec)?);
    // 實測穩定 (gamma = 1, lambda = 10)：溫標掃描。
    for beta in [0.5_f64, 1.0, 2.0, 4.0] {
        let params = five_cell_params(
            action(KAPPA, STABLE_GAMMA, STABLE_LAMBDA_V, MU_B),
            -1.0,
            beta,
            300,
            1000,
            0xC5_0013,
        );
        rows.push(five_cell_row("R2_stable", &five, &params)?);
    }
    Ok(rows)
}

/// Table 1B 單列。
#[derive(Debug, Clone)]
pub struct Table1BRow {
    /// 測度冪次。
    pub alpha: f64,
    /// 屏障係數。
    pub mu_b: f64,
    /// 接受率。
    pub acc: f64,
    /// Schwinger–Dyson。
    pub sd_eq: f64,
    /// `mean sigma`。
    pub mean_sigma: f64,
    /// `rms(delta sigma)`。
    pub rms_dsigma: f64,
    /// 平均 `epsilon_rms`。
    pub mean_eps_rms: f64,
    /// 平均體積。
    pub mean_volume: f64,
}

/// Table 1B：測度 `alpha` 與屏障 `mu_B` 靈敏度（`beta = 1`）。
pub fn table1b() -> SuiteResult<Vec<Table1BRow>> {
    let five = SimplicialComplex::five_cell_s3(1.0)
        .map_err(|error| SuiteError::Geometry(error.to_string()))?;
    let mut rows = Vec::new();
    for (index, (alpha, mu_b)) in [
        (-1.0_f64, 0.05_f64),
        (0.0, 0.05),
        (1.0, 0.05),
        (-1.0, 0.005),
    ]
    .into_iter()
    .enumerate()
    {
        let params = five_cell_params(
            action(KAPPA, STABLE_GAMMA, STABLE_LAMBDA_V, mu_b),
            alpha,
            1.0,
            200,
            600,
            0xC5_0020 + index as u64,
        );
        let row = five_cell_row("measure", &five, &params)?;
        rows.push(Table1BRow {
            alpha,
            mu_b,
            acc: row.acc,
            sd_eq: row.sd_eq,
            mean_sigma: row.mean_sigma,
            rms_dsigma: row.rms_dsigma,
            mean_eps_rms: row.mean_eps_rms,
            mean_volume: row.mean_volume,
        });
    }
    Ok(rows)
}

/// Table 2 單列。
#[derive(Debug, Clone)]
pub struct Table2Row {
    /// 網格標籤。
    pub mesh: &'static str,
    /// 頂點數。
    pub v: usize,
    /// 純深層頂點數。
    pub v_deep: usize,
    /// 深層內域邊數。
    pub e_deep: usize,
    /// `H^(R^2)` 零模數。
    pub n_zero_r2: usize,
    /// `H^(EH)` 零模數。
    pub n_zero_eh: usize,
    /// 物理子空間維度。
    pub n_phys: usize,
    /// 對稱殘差。
    pub eh_sym_err: f64,
    /// GHP 負模數。
    pub n_neg_eh: usize,
    /// 物理子空間最小正特徵值。
    pub lam_min_r2_phys: f64,
    /// 精確臨界耦合。
    pub gamma_crit: f64,
    /// 平直最小正則度。
    pub min_q_reg_flat: f64,
    /// 平直平均正則度。
    pub mean_q_reg_flat: f64,
    /// 歐拉特徵數。
    pub chi: i64,
    /// 平直最大內域虧角。
    pub max_abs_eps_flat: f64,
}

/// Table 2：三網格平直解析 Hessian 與精確 `gamma_crit`（`r_cut = 6.0`）。
pub fn table2(backend: &ComputeBackend) -> SuiteResult<Vec<Table2Row>> {
    let mut rows = Vec::new();
    for (seed, kind) in [
        (0xC3B0_0001_u64, MeshKind::D6),
        (0xC3B0_0002, MeshKind::CubicZ3),
        (0xC3B0_0003, MeshKind::Poisson),
    ] {
        let complex = build_mesh(kind, 6.0, seed)?;
        let flat: FlatHessian = analyze_flat_hessian(&complex)?;
        let analysis: HessianAnalysis = hessian_analysis(&flat, backend)?;
        rows.push(Table2Row {
            mesh: kind.label(),
            v: complex.num_vertices,
            v_deep: analysis.v_deep,
            e_deep: analysis.n_deep,
            n_zero_r2: analysis.n_zero_r2,
            n_zero_eh: analysis.n_zero_eh,
            n_phys: analysis.n_phys,
            eh_sym_err: analysis.eh_sym_err,
            n_neg_eh: analysis.n_neg_eh,
            lam_min_r2_phys: analysis.lam_min_r2_phys,
            gamma_crit: analysis.gamma_crit,
            min_q_reg_flat: flat.min_q_reg,
            mean_q_reg_flat: flat.mean_q_reg,
            chi: complex.euler_characteristic(),
            max_abs_eps_flat: flat.max_abs_interior_deficit,
        });
    }
    Ok(rows)
}

/// 動態系綜統計（Table 3/4 共用）。
#[derive(Debug, Clone)]
pub struct EnsembleStats {
    /// 接受率。
    pub acc: f64,
    /// 撞牆拒斥數。
    pub simplex_rejects: usize,
    /// `mean |Delta H|`。
    pub mean_abs_dh: f64,
    /// `sd_eq`。
    pub sd_eq: f64,
    /// 總漲落 rms。
    pub rms_total: f64,
    /// 物理漲落 rms。
    pub rms_phys: f64,
    /// 規範漲落 rms。
    pub rms_diffeo: f64,
    /// 平均 `epsilon_rms`。
    pub eps_rms: f64,
    /// 平均體積比。
    pub volume_ratio: f64,
    /// `epsilon_rms` lag-1。
    pub rho1_eps: f64,
    /// 平均正則度。
    pub mean_q_reg: f64,
    /// 最小 `det` 比。
    pub min_det_ratio: f64,
    /// 曲率密度。
    pub mean_r_density: f64,
    /// 每樣本虧角（內域鉸鏈）。
    pub deficits: Vec<Vec<f64>>,
}

fn ensemble_stats(
    complex: &SimplicialComplex,
    ensemble: &HmcEnsemble,
    flat: &FlatHessian,
    analysis: &HessianAnalysis,
    action: &ReggeActionParams,
) -> SuiteResult<EnsembleStats> {
    let mean_deep: Vec<f64> = (0..flat.n_deep)
        .map(|a| {
            let mut sum = 0.0;
            for sample in &ensemble.samples {
                sum += sample[flat.deep_edges[a]];
            }
            sum / ensemble.samples.len() as f64
        })
        .collect();
    let mut total2 = 0.0;
    let mut phys2 = 0.0;
    let mut diff2 = 0.0;
    let mut count = 0usize;
    let mut volume_ratio = 0.0;
    let mut q_sum = 0.0;
    let mut min_det = f64::INFINITY;
    let mut r_density = 0.0;
    let mut deficits = Vec::with_capacity(ensemble.samples.len());
    for sample in &ensemble.samples {
        let deep = gather_deep(flat, sample);
        let mut delta = vec![0.0_f64; flat.n_deep];
        for a in 0..flat.n_deep {
            delta[a] = deep[a] - mean_deep[a];
        }
        let (phys, diffeo) = project_fluctuation(analysis, &delta);
        let mut norm2 = 0.0;
        for value in &delta {
            norm2 += value * value;
        }
        let scale = flat.n_deep as f64;
        total2 += norm2 / scale;
        phys2 += phys * phys;
        diff2 += diffeo * diffeo;
        count += 1;
        let stats: RegularityStats = regularity_stats(complex, sample, action)?;
        volume_ratio += stats.total_volume;
        q_sum += stats.mean_q_reg;
        if stats.min_det_ratio < min_det {
            min_det = stats.min_det_ratio;
        }
        r_density += stats.mean_r_density;
        let evaluation = sim_geom::regge::evaluate_action(complex, sample, action)
            .map_err(|error| SuiteError::Numeric(error.to_string()))?;
        deficits.push(evaluation.deficits);
    }
    let m = count.max(1) as f64;
    let flat_volume = sim_geom::regge::evaluate_action(complex, &complex.flat_sigma(), action)
        .map_err(|error| SuiteError::Numeric(error.to_string()))?
        .total_volume;
    let eps_rms =
        ensemble.eps_rms_series.iter().sum::<f64>() / ensemble.eps_rms_series.len().max(1) as f64;
    Ok(EnsembleStats {
        acc: ensemble.acc_rate,
        simplex_rejects: ensemble.simplex_rejects,
        mean_abs_dh: ensemble.mean_abs_dh,
        sd_eq: ensemble.sd_eq,
        rms_total: (total2 / m).sqrt(),
        rms_phys: (phys2 / m).sqrt(),
        rms_diffeo: (diff2 / m).sqrt(),
        eps_rms,
        volume_ratio: volume_ratio / m / flat_volume,
        rho1_eps: ensemble.rho1_eps,
        mean_q_reg: q_sum / m,
        min_det_ratio: min_det,
        mean_r_density: r_density / m,
        deficits,
    })
}

/// Table 3A 單列。
#[derive(Debug, Clone)]
pub struct Table3ARow {
    /// `gamma`。
    pub gamma: f64,
    /// `mu_B`。
    pub mu_b: f64,
    /// 統計。
    pub stats: EnsembleStats,
}

fn d6_params(gamma: f64, mu_b: f64, seed: u64) -> HmcParams {
    HmcParams {
        action: action(KAPPA, gamma, LAMBDA_V, mu_b),
        beta: 1.0,
        alpha: -1.0,
        burn_in: 150,
        production: 350,
        leapfrog_steps: 10,
        thin: 1,
        eps_init: 0.02,
        seed,
        target_acc: 0.75,
        pre_minimize_steps: 300,
        auto_tune: true,
    }
}

/// Table 3A：`D6` 上 `gamma` 與 `mu_B` 分離對照（`r_cut = 6.0`，只演化深層內域邊）。
pub fn table3a() -> SuiteResult<(Vec<Table3ARow>, FlatHessian, HessianAnalysis)> {
    let backend = ComputeBackend::select();
    let complex = build_mesh(MeshKind::D6, 6.0, 0xC3B0_0001)?;
    let flat = analyze_flat_hessian(&complex)?;
    let analysis = hessian_analysis(&flat, &backend)?;
    let free = deep_edges(&complex);
    let mut rows = Vec::new();
    for (index, (gamma, mu_b)) in [(1.0_f64, 0.05_f64), (1.0, 0.01), (0.3, 0.05)]
        .into_iter()
        .enumerate()
    {
        let params = d6_params(gamma, mu_b, 0xC5_0030 + index as u64);
        let ensemble = run_hmc(&complex, &complex.flat_sigma(), &free, &params)?;
        let stats = ensemble_stats(&complex, &ensemble, &flat, &analysis, &params.action)?;
        rows.push(Table3ARow { gamma, mu_b, stats });
    }
    Ok((rows, flat, analysis))
}

/// Table 3B 單列。
#[derive(Debug, Clone)]
pub struct Table3BRow {
    /// 對偶圖距離。
    pub distance: usize,
    /// 歸一化關聯 `C_eps(d) / C_eps(0)`。
    pub correlation: f64,
    /// 樣本對數。
    pub pairs: usize,
}

/// Table 3B：內域鉸鏈虧角的對偶距離關聯（`gamma = 1, mu_B = 0.05`）。
pub fn table3b() -> SuiteResult<Vec<Table3BRow>> {
    let backend = ComputeBackend::select();
    let complex = build_mesh(MeshKind::D6, 6.0, 0xC3B0_0001)?;
    let flat = analyze_flat_hessian(&complex)?;
    let analysis = hessian_analysis(&flat, &backend)?;
    let free = deep_edges(&complex);
    let params = d6_params(1.0, 0.05, 0xC5_0040);
    let ensemble = run_hmc(&complex, &complex.flat_sigma(), &free, &params)?;
    let stats = ensemble_stats(&complex, &ensemble, &flat, &analysis, &params.action)?;
    let rows =
        crate::suites::cw5_regge_hessian::correlation_by_dual_distance(&complex, &stats.deficits)?;
    Ok(rows
        .into_iter()
        .map(|(distance, correlation, pairs)| Table3BRow {
            distance,
            correlation,
            pairs,
        })
        .collect())
}

/// Table 4 單列。
#[derive(Debug, Clone)]
pub struct Table4Row {
    /// 網格。
    pub mesh: &'static str,
    /// `gamma`。
    pub gamma: f64,
    /// 統計。
    pub stats: EnsembleStats,
    /// `q_reg` 相對平直下降百分比。
    pub q_reg_drop_pct: f64,
}

/// Table 4：三網格抗皺縮掃描（`r_cut = 6.0`，`gamma in {2.0, 0.5, 0.15, 0.05}`）。
pub fn table4() -> SuiteResult<Vec<Table4Row>> {
    let backend = ComputeBackend::select();
    let mut rows = Vec::new();
    for (index, kind) in [MeshKind::D6, MeshKind::CubicZ3, MeshKind::Poisson]
        .into_iter()
        .enumerate()
    {
        let complex = build_mesh(kind, 6.0, 0xC3B0_0001 + index as u64)?;
        let flat = analyze_flat_hessian(&complex)?;
        let analysis = hessian_analysis(&flat, &backend)?;
        let free = deep_edges(&complex);
        let flat_q = flat.mean_q_reg;
        for (gamma_index, gamma) in [2.0_f64, 0.5, 0.15, 0.05].into_iter().enumerate() {
            let params = HmcParams {
                burn_in: 150,
                production: 300,
                pre_minimize_steps: 200,
                seed: 0xC5_0050 + (index * 10 + gamma_index) as u64,
                ..d6_params(gamma, MU_B, 0)
            };
            let ensemble = run_hmc(&complex, &complex.flat_sigma(), &free, &params)?;
            let stats = ensemble_stats(&complex, &ensemble, &flat, &analysis, &params.action)?;
            rows.push(Table4Row {
                mesh: kind.label(),
                gamma,
                q_reg_drop_pct: (1.0 - stats.mean_q_reg / flat_q) * 100.0,
                stats,
            });
        }
    }
    Ok(rows)
}

/// 5-cell 穩定點的曲率譜證據（負特徵值 ⇒ 鞍點，無良定義系綜）。
pub fn five_cell_curvature_evidence(backend: &ComputeBackend) -> SuiteResult<(Vec<f64>, Vec<f64>)> {
    let five = SimplicialComplex::five_cell_s3(1.0)
        .map_err(|error| SuiteError::Geometry(error.to_string()))?;
    let free: Vec<usize> = (0..five.num_edges()).collect();
    let solver = backend.symmetric();
    let mut spectra = Vec::new();
    for (gamma, lambda) in [(SPEC_GAMMA, SPEC_LAMBDA_V), (STABLE_GAMMA, STABLE_LAMBDA_V)] {
        let params = five_cell_params(
            action(KAPPA, gamma, lambda, MU_B),
            -1.0,
            1.0,
            0,
            1,
            0xC5_0060,
        );
        let ensemble = run_hmc(&five, &five.flat_sigma(), &free, &params)?;
        let minimizer = &ensemble.samples[0];
        let spectrum =
            curvature_spectrum(&five, minimizer, &free, &params.action, solver.as_ref())?;
        spectra.push(spectrum);
    }
    Ok((spectra[0].clone(), spectra[1].clone()))
}
