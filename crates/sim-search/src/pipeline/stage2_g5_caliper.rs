//! G5（m_gamma）與 4D Caliper 單點／批次執行、跨 scheme 去重。

use super::*;

/// G5（m_gamma）單點結果。
#[derive(Debug, Clone, Copy)]
pub struct G5Point {
    /// 對應的 Stage 2A 點編號。
    pub id: u64,
    /// 加權方案。
    pub scheme: crate::spec::SchemeKind,
    /// 光子質量閘門值（NaN 代表算子退化）。
    pub m_gamma: f64,
    /// 順磁項。
    pub term_h1: f64,
    /// 逆磁項。
    pub term_h2: f64,
}

/// G5 選點：A1/mean 低於門檻者 ∪ Top-N，上限 max_candidates（依 A1 由低到高）。
pub fn select_g5_points(
    spec: &ExperimentSpec,
    points: &[SpectralActionPoint],
) -> Vec<SpectralActionPoint> {
    let mut ranked: Vec<&SpectralActionPoint> = points
        .iter()
        .filter(|point| point.a1_over_mean.is_finite())
        .collect();
    ranked.sort_by(|left, right| {
        left.a1_over_mean
            .partial_cmp(&right.a1_over_mean)
            .unwrap_or(core::cmp::Ordering::Equal)
            .then_with(|| left.scheme.as_str().cmp(right.scheme.as_str()))
            .then(left.id.cmp(&right.id))
    });
    let threshold = spec.stage2.g5_a1_over_mean_below;
    let below = ranked
        .iter()
        .filter(|point| point.a1_over_mean < threshold)
        .count();
    let wanted = spec
        .stage2
        .g5_top_n
        .max(below)
        .min(spec.stage2.g5_max_candidates);
    ranked
        .iter()
        .take(wanted)
        .map(|point| (*point).clone())
        .collect()
}

pub fn stage2_canonical_snapshot(knobs: &GeomKnobVector) -> Result<DecMeshSnapshot, CampaignError> {
    let canvas = GeomKnobVector {
        kappa_perp: 0.0,
        ..*knobs
    };
    D6LatticeEngine::new()
        .build_geometry(&canvas, &EvalContext::canonical())
        .map_err(CampaignError::Geometry)
}

pub fn evaluate_g5_point(
    spec: &ExperimentSpec,
    point: &SpectralActionPoint,
    backend: &C1EigenBackend,
) -> Result<G5Point, CampaignError> {
    let snapshot = stage2_canonical_snapshot(&point.knobs)?;
    stage0_check(&snapshot)?;
    if backend.use_chiral_2v() {
        // S5a：2V 手性 G5（含 H1/H2 分項），與 4V 路徑鎖在 1e-15。
        #[cfg(feature = "accel-openblas")]
        let svd = crate::accel::OpenBlasComplexSvd::new();
        #[cfg(all(
            not(feature = "accel-openblas"),
            all(feature = "accel-accelerate", target_os = "macos")
        ))]
        let svd = crate::accel::AccelerateComplexSvd::new();
        #[cfg(not(any(
            feature = "accel-openblas",
            all(feature = "accel-accelerate", target_os = "macos")
        )))]
        let svd = sim_fields::PureRustComplexSvd::new();
        let measurement = match point.scheme {
            crate::spec::SchemeKind::SchemeB => {
                let mut potentials =
                    sim_fields::perp_wall_potentials(point.kappa_perp, &snapshot.window_weight)?;
                with_mass_shift(spec, &mut potentials);
                sim_fields::measure_g5_chiral_with_engines(
                    &snapshot,
                    spec.stage2.g5_seed,
                    spec.stage2.lambda,
                    Some(&potentials),
                    backend.as_solver(),
                    backend.gemm(),
                    &svd,
                )?
            }
            crate::spec::SchemeKind::SchemeA => {
                sim_fields::measure_g5_chiral_scheme_a_with_engines(
                    &snapshot,
                    spec.stage2.g5_seed,
                    spec.stage2.lambda,
                    backend.as_solver(),
                    backend.gemm(),
                    &svd,
                )?
            }
        };
        return Ok(G5Point {
            id: point.id,
            scheme: point.scheme,
            m_gamma: measurement.measurement.m_gamma,
            term_h1: measurement.measurement.term_h1,
            term_h2: measurement.measurement.term_h2,
        });
    }
    // E8SIM-12（D7）：H_W 組裝沿用 E8SIM-4/8B/8C 的同一組入口；唯一差別是
    // B = V†Y 改由 backend.gemm() 執行（feature 關閉時 = PureRustComplexGemm，
    // 與舊 `duhamel_second_variation` 逐位元相同）。
    let h = match point.scheme {
        crate::spec::SchemeKind::SchemeB => {
            sim_fields::assemble_wilson_dirac_window_wall(&snapshot, None, point.kappa_perp)?
        }
        crate::spec::SchemeKind::SchemeA => {
            sim_fields::assemble_wilson_dirac_scheme_a(&snapshot, None)?
        }
    };
    let n = sim_fields::SPINOR_COMPONENTS * snapshot.vertex_count();
    if h.len() != n * n {
        return Err(CampaignError::Fields(FieldsError::InvalidMatrixLength {
            expected: n * n,
            actual: h.len(),
        }));
    }
    let (evals, evecs) = backend
        .as_solver()
        .solve_complex_hermitian(n, &h)
        .map_err(|reason| CampaignError::Fields(FieldsError::EigensolverRejected(reason)))?;
    let field = sim_fields::pure_gauge_phases(&snapshot, spec.stage2.g5_seed);
    let (term_h2, term_h1, _s_second) = sim_fields::duhamel_second_variation_with_gemm(
        &snapshot,
        &evals,
        &evecs,
        &field,
        spec.stage2.lambda,
        backend.gemm(),
    )?;
    let m_gamma = sim_fields::m_gamma_from_duhamel(term_h2, term_h1);
    Ok(G5Point {
        id: point.id,
        scheme: point.scheme,
        m_gamma,
        term_h1,
        term_h2,
    })
}

/// G5 原始數值（去重快取值；不含 id／scheme，命中者共用同一份位元）。
#[derive(Debug, Clone, Copy)]
pub struct G5Raw {
    m_gamma: f64,
    term_h1: f64,
    term_h2: f64,
}

/// 從檢查點重放已完成項（長度不符視為未命中，交由重算處理）。
pub fn checkpoint_replay(
    runtime: &StageRuntime<'_>,
    key: &str,
    expected: usize,
) -> Option<Vec<f64>> {
    let checkpoint = runtime.checkpoint?;
    let values = checkpoint.get(key)?;
    (values.len() == expected).then_some(values)
}

/// 執行 Stage 2B（G5 光子零質量）。
///
/// 舊簽名相容包裝：預設三池＋`StderrProgress`、無預算、無檢查點。
pub fn run_stage2_g5(
    spec: &ExperimentSpec,
    candidates: &[SpectralActionPoint],
    backend: &C1EigenBackend,
) -> Result<Vec<G5Point>, CampaignError> {
    let config = RuntimeConfig::default();
    let pools = RuntimePools::build(config.pools).map_err(runtime_error)?;
    let progress = StderrProgress;
    let runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (points, _report) = run_stage2_g5_with_runtime(spec, candidates, backend, &runtime)?;
    Ok(points)
}

/// 執行 Stage 2B：走 `pool_dense`（併發上限 2）＋精確算子去重＋檢查點。
pub fn run_stage2_g5_with_runtime(
    spec: &ExperimentSpec,
    candidates: &[SpectralActionPoint],
    backend: &C1EigenBackend,
    runtime: &StageRuntime<'_>,
) -> Result<(Vec<G5Point>, StageReport), CampaignError> {
    let keys: Vec<OperatorDedupKey> = candidates
        .iter()
        .map(|point| OperatorDedupKey::for_point(&point.knobs, point.scheme, point.kappa_perp))
        .collect();
    // 情境指紋：幾何／時間鏈／G5 種子任一改動都不得重放舊檢查點。
    let context = checkpoint_context(&[
        spec.geometry.r_par_cut.to_bits(),
        spec.geometry.a_tau.to_bits(),
        spec.stage2.g5_seed,
        backend_context_fingerprint(backend),
    ]);
    let budget = runtime.budget();
    let outcome = run_dedup_stage(
        "g5",
        &keys,
        "dense",
        runtime.dense_concurrency(),
        &budget,
        runtime.pools.dense(),
        runtime.progress,
        |index| -> Result<G5Raw, String> {
            let point = &candidates[index];
            let checkpoint_key = keys[index].checkpoint_key_scoped("g5", context);
            if let Some(values) = checkpoint_replay(runtime, &checkpoint_key, 3) {
                return Ok(G5Raw {
                    m_gamma: values[0],
                    term_h1: values[1],
                    term_h2: values[2],
                });
            }
            match evaluate_g5_point(spec, point, backend) {
                Ok(g5) => {
                    if let Some(checkpoint) = runtime.checkpoint {
                        if let Err(error) = checkpoint
                            .append(&checkpoint_key, &[g5.m_gamma, g5.term_h1, g5.term_h2])
                        {
                            return Err(error.to_string());
                        }
                    }
                    Ok(G5Raw {
                        m_gamma: g5.m_gamma,
                        term_h1: g5.term_h1,
                        term_h2: g5.term_h2,
                    })
                }
                Err(error) => Err(format!("{error}")),
            }
        },
    );
    let mut g5 = Vec::new();
    for (index, item) in outcome.items.iter().enumerate() {
        if let Some(result) = item {
            let raw = result.clone().map_err(CampaignError::Numeric)?;
            g5.push(G5Point {
                id: candidates[index].id,
                scheme: candidates[index].scheme,
                m_gamma: raw.m_gamma,
                term_h1: raw.term_h1,
                term_h2: raw.term_h2,
            });
        }
    }
    let report = StageReport {
        stage: "g5".to_string(),
        status: outcome.status,
        completed: outcome.completed,
        total: outcome.total,
        elapsed_s: outcome.elapsed_s,
        dedup: outcome.stats,
    };
    Ok((g5, report))
}

/// 4D 光子卡尺單點結果。
#[derive(Debug, Clone, Copy)]
pub struct CaliperPoint {
    /// 對應的 Stage 2A 點編號。
    pub id: u64,
    /// 加權方案。
    pub scheme: crate::spec::SchemeKind,
    /// 磁場扇區二階變分。
    pub z_b: f64,
    /// 電場扇區二階變分。
    pub z_e: f64,
    /// c_EM² = Z_B / Z_E。
    pub c_em_sq: f64,
}

/// Stage 2C 選點：m_gamma 低於門檻者（上限）＋ canonical 對照。
pub fn select_caliper_candidates(
    spec: &ExperimentSpec,
    g5: &[G5Point],
    all: &[SpectralActionPoint],
) -> Vec<SpectralActionPoint> {
    let threshold = spec.stage2.caliper_m_gamma_below;
    let mut survivors: Vec<G5Point> = g5
        .iter()
        .copied()
        .filter(|point| point.m_gamma.is_finite() && point.m_gamma < threshold)
        .collect();
    survivors.sort_by(|left, right| {
        left.m_gamma
            .partial_cmp(&right.m_gamma)
            .unwrap_or(core::cmp::Ordering::Equal)
            .then_with(|| left.scheme.as_str().cmp(right.scheme.as_str()))
            .then(left.id.cmp(&right.id))
    });
    survivors.truncate(spec.stage2.caliper_max_candidates);
    let mut selected: Vec<SpectralActionPoint> = Vec::new();
    let mut seen: std::collections::HashSet<(u8, u64)> = std::collections::HashSet::new();
    for survivor in &survivors {
        let found = all
            .iter()
            .find(|point| point.scheme == survivor.scheme && point.id == survivor.id);
        if let Some(point) = found {
            if seen.insert((point.scheme as u8, point.id)) {
                selected.push(point.clone());
            }
        }
    }
    for kind in &spec.stage2.canonical_controls {
        let Some(knobs) = spec.canonical_knobs(*kind) else {
            continue;
        };
        let found = all.iter().find(|point| {
            point.scheme == crate::spec::SchemeKind::SchemeB
                && point.knobs == knobs
                && point.kappa_perp.to_bits() == spec.stage2.caliper_control_kappa.to_bits()
        });
        if let Some(point) = found {
            if seen.insert((point.scheme as u8, point.id)) {
                selected.push(point.clone());
            }
        }
    }
    selected
}

/// 單點 4D 光子卡尺量測（未去重原語；供去重 A/B 對照與測試使用）。
///
/// 去重路徑必須經由 [`run_stage2_caliper_with_runtime`]；本函式是「不經快取的
/// 來源計算」，其結果可與去重命中值逐位元比對。
pub fn evaluate_caliper_point(
    spec: &ExperimentSpec,
    point: &SpectralActionPoint,
    backend: &C1EigenBackend,
) -> Result<CaliperPoint, CampaignError> {
    let snapshot = stage2_canonical_snapshot(&point.knobs)?;
    stage0_check(&snapshot)?;
    let h0 = match point.scheme {
        crate::spec::SchemeKind::SchemeB => {
            let mut potentials =
                sim_fields::perp_wall_potentials(point.kappa_perp, &snapshot.window_weight)?;
            with_mass_shift(spec, &mut potentials);
            sim_fields::assemble_wilson_dirac_with_wall(&snapshot, None, Some(&potentials))?
        }
        crate::spec::SchemeKind::SchemeA => {
            sim_fields::assemble_wilson_dirac_scheme_a(&snapshot, None)?
        }
    };
    // E8SIM-12（D7）：每頻率 10 次 V†Y 全部走 backend.gemm()。
    // E8SIM-12B S4：`E8SIM_CHIRAL_2V=1` 時改走 2V 手性 Caliper（每頻率 1 次 2V 分解）。
    let caliper = if backend.use_chiral_2v() {
        let op = match point.scheme {
            crate::spec::SchemeKind::SchemeB => {
                let mut potentials =
                    sim_fields::perp_wall_potentials(point.kappa_perp, &snapshot.window_weight)?;
                with_mass_shift(spec, &mut potentials);
                sim_fields::ChiralHalvedOperator::assemble(&snapshot, None, Some(&potentials))?
            }
            crate::spec::SchemeKind::SchemeA => {
                sim_fields::ChiralHalvedOperator::assemble_scheme_a(&snapshot, None)?
            }
        };
        #[cfg(feature = "accel-openblas")]
        let svd = crate::accel::OpenBlasComplexSvd::new();
        #[cfg(all(
            not(feature = "accel-openblas"),
            all(feature = "accel-accelerate", target_os = "macos")
        ))]
        let svd = crate::accel::AccelerateComplexSvd::new();
        #[cfg(not(any(
            feature = "accel-openblas",
            all(feature = "accel-accelerate", target_os = "macos")
        )))]
        let svd = sim_fields::PureRustComplexSvd::new();
        sim_fields::cavity_caliper_chiral_on_operator(
            &snapshot,
            &op,
            spec.stage2.caliper_r_win,
            spec.geometry.a_tau,
            spec.stage2.lambda,
            spec.stage2.caliper_n_half,
            backend.as_solver(),
            backend.gemm(),
            &svd,
        )?
    } else {
        sim_fields::cavity_caliper_on_operator_with_gemm(
            &snapshot,
            &h0,
            spec.stage2.caliper_r_win,
            spec.geometry.a_tau,
            spec.stage2.lambda,
            spec.stage2.caliper_n_half,
            backend.as_solver(),
            backend.gemm(),
        )?
    };
    Ok(CaliperPoint {
        id: point.id,
        scheme: point.scheme,
        z_b: caliper.z_b,
        z_e: caliper.z_e,
        c_em_sq: caliper.c_em_sq,
    })
}

/// 4D 光子卡尺原始數值（去重快取值；不含 id／scheme）。
#[derive(Debug, Clone, Copy)]
pub struct CaliperRaw {
    z_b: f64,
    z_e: f64,
    c_em_sq: f64,
}

/// 執行 Stage 2C（4D 光子卡尺）。
///
/// 舊簽名相容包裝：預設三池＋`StderrProgress`、無預算、無檢查點。
pub fn run_stage2_caliper(
    spec: &ExperimentSpec,
    candidates: &[SpectralActionPoint],
    backend: &C1EigenBackend,
) -> Result<Vec<CaliperPoint>, CampaignError> {
    let config = RuntimeConfig::default();
    let pools = RuntimePools::build(config.pools).map_err(runtime_error)?;
    let progress = StderrProgress;
    let runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (points, _report) = run_stage2_caliper_with_runtime(spec, candidates, backend, &runtime)?;
    Ok(points)
}

/// 執行 Stage 2C：走 `pool_dense`（併發上限 2）＋精確算子去重＋檢查點。
///
/// 去重鍵為 [`OperatorDedupKey`]（HardStep／SchemeB κ=0 正規化為 Unweighted）；
/// 命中項直接回傳來源計算的 f64 位元複本，故與未去重路徑逐位元相同。
pub fn run_stage2_caliper_with_runtime(
    spec: &ExperimentSpec,
    candidates: &[SpectralActionPoint],
    backend: &C1EigenBackend,
    runtime: &StageRuntime<'_>,
) -> Result<(Vec<CaliperPoint>, StageReport), CampaignError> {
    let keys: Vec<OperatorDedupKey> = candidates
        .iter()
        .map(|point| OperatorDedupKey::for_point(&point.knobs, point.scheme, point.kappa_perp))
        .collect();
    // 情境指紋：幾何／時間鏈／譜尺度／卡尺窗與頻數任一改動都不得重放舊檢查點。
    let context = checkpoint_context(&[
        spec.geometry.r_par_cut.to_bits(),
        spec.geometry.a_tau.to_bits(),
        spec.stage2.lambda.to_bits(),
        spec.stage2.caliper_r_win.to_bits(),
        spec.stage2.caliper_n_half as u64,
        backend_context_fingerprint(backend),
    ]);
    let budget = runtime.budget();
    let outcome = run_dedup_stage(
        "caliper",
        &keys,
        "dense",
        runtime.dense_concurrency(),
        &budget,
        runtime.pools.dense(),
        runtime.progress,
        |index| -> Result<CaliperRaw, String> {
            let point = &candidates[index];
            let checkpoint_key = keys[index].checkpoint_key_scoped("cal", context);
            if let Some(values) = checkpoint_replay(runtime, &checkpoint_key, 3) {
                return Ok(CaliperRaw {
                    z_b: values[0],
                    z_e: values[1],
                    c_em_sq: values[2],
                });
            }
            match evaluate_caliper_point(spec, point, backend) {
                Ok(caliper) => {
                    if let Some(checkpoint) = runtime.checkpoint {
                        if let Err(error) = checkpoint.append(
                            &checkpoint_key,
                            &[caliper.z_b, caliper.z_e, caliper.c_em_sq],
                        ) {
                            return Err(error.to_string());
                        }
                    }
                    Ok(CaliperRaw {
                        z_b: caliper.z_b,
                        z_e: caliper.z_e,
                        c_em_sq: caliper.c_em_sq,
                    })
                }
                Err(error) => Err(format!("{error}")),
            }
        },
    );
    let mut caliper = Vec::new();
    for (index, item) in outcome.items.iter().enumerate() {
        if let Some(result) = item {
            let raw = result.clone().map_err(CampaignError::Numeric)?;
            caliper.push(CaliperPoint {
                id: candidates[index].id,
                scheme: candidates[index].scheme,
                z_b: raw.z_b,
                z_e: raw.z_e,
                c_em_sq: raw.c_em_sq,
            });
        }
    }
    let report = StageReport {
        stage: "caliper".to_string(),
        status: outcome.status,
        completed: outcome.completed,
        total: outcome.total,
        elapsed_s: outcome.elapsed_s,
        dedup: outcome.stats,
    };
    Ok((caliper, report))
}

pub fn find_g5(g5: &[G5Point], scheme: crate::spec::SchemeKind, id: u64) -> Option<G5Point> {
    g5.iter()
        .find(|point| point.scheme == scheme && point.id == id)
        .copied()
}

pub fn find_caliper(
    caliper: &[CaliperPoint],
    scheme: crate::spec::SchemeKind,
    id: u64,
) -> Option<CaliperPoint> {
    caliper
        .iter()
        .find(|point| point.scheme == scheme && point.id == id)
        .copied()
}

/// 通用實驗各階段耗時（毫秒；不進入 .e8bin，只供報告與 profiling）。
#[derive(Debug, Clone, Copy, Default)]
pub struct ExperimentTimings {
    /// Stage 1 幾何 DSI 全量掃描。
    pub stage1_ms: u128,
    /// Stage 2 代表點選取。
    pub selection_ms: u128,
    /// Stage 2A 譜作用量密度（含 M_ph_2a 與兩個方案）。
    pub stage2a_ms: u128,
    /// Top-N 高解析複核。
    pub refine_ms: u128,
    /// Stage 2B G5 光子零質量。
    pub g5_ms: u128,
    /// Stage 2C 4D 光子卡尺。
    pub caliper_ms: u128,
    /// Stage 2 全部（選點 + 2A + 複核 + 2B + 2C）。
    pub stage2_total_ms: u128,
}

/// 通用實驗執行結果（全部在記憶體內；落盤由 Zone B 薄殼負責）。
#[derive(Debug, Clone)]
pub struct ExperimentResult {
    /// Stage 1 幾何 DSI 全量掃描。
    pub stage1: Stage1Campaign,
    /// Stage 2 代表點 plan。
    pub plan: Vec<Stage2PlanEntry>,
    /// 方案 B Stage 2A 點（已含高解析複核）。
    pub scheme_b: Vec<SpectralActionPoint>,
    /// 方案 A Stage 2A 點（已含高解析複核）。
    pub scheme_a: Vec<SpectralActionPoint>,
    /// 實際以 refined_m_phason 重算的點數（兩個方案合計）。
    pub refined_points: usize,
    /// Stage 2B G5 結果。
    pub g5: Vec<G5Point>,
    /// Stage 2C 卡尺結果。
    pub caliper: Vec<CaliperPoint>,
    /// 各階段耗時。
    pub timings: ExperimentTimings,
}

/// 通用實驗執行引擎（唯一的 Stage 1／2A／2B／2C 漏斗接線點）。
///
/// 所有掃描盒、取樣數、配額與門檻一律來自 `ExperimentSpec`；本函式不得出現
/// 任何單一實驗的魔數。單點求解器由呼叫端注入（Zone A 永不依賴 Zone B）。
pub fn run_experiment(
    spec: &ExperimentSpec,
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
) -> Result<ExperimentResult, CampaignError> {
    let started = std::time::Instant::now();
    let stage1 = run_stage1_campaign(spec)?;
    let stage1_ms = started.elapsed().as_millis();
    let mut result = run_stage2_campaign(spec, &stage1, backend, precision)?;
    result.timings.stage1_ms = stage1_ms;
    Ok(result)
}

/// 由已完成的 Stage 1 結果跑 Stage 2 全漏斗（避免重複 Stage 1）。
///
/// 舊簽名相容包裝：預設三池、無預算、無進度事件、無檢查點。
pub fn run_stage2_campaign(
    spec: &ExperimentSpec,
    stage1: &Stage1Campaign,
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
) -> Result<ExperimentResult, CampaignError> {
    let config = RuntimeConfig::default();
    let pools = RuntimePools::build(config.pools).map_err(runtime_error)?;
    let progress = NoProgress;
    let runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (result, _report) =
        run_stage2_campaign_with_runtime(spec, stage1, backend, precision, &runtime)?;
    Ok(result)
}

/// 由已完成的 Stage 1 結果跑 Stage 2 全漏斗，並回傳階段報告（逾時／去重／續跑狀態）。
///
/// 逾時語意（DoR D5）：任一階段預算到期即不再開新任務、不進下一階段；回傳的
/// [`RunReport`] 會標示 `TimedOutPartial`，由 CLI 寫入 `.e8meta.json` 並 exit 0。
pub fn run_stage2_campaign_with_runtime(
    spec: &ExperimentSpec,
    stage1: &Stage1Campaign,
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
    runtime: &StageRuntime<'_>,
) -> Result<(ExperimentResult, RunReport), CampaignError> {
    let mut report = RunReport::default();
    if !spec.stage2.enabled {
        let result = ExperimentResult {
            stage1: stage1.clone(),
            plan: Vec::new(),
            scheme_b: Vec::new(),
            scheme_a: Vec::new(),
            refined_points: 0,
            g5: Vec::new(),
            caliper: Vec::new(),
            timings: ExperimentTimings::default(),
        };
        report.checkpoint_replays = runtime
            .checkpoint
            .map(Checkpoint::replay_count)
            .unwrap_or(0);
        return Ok((result, report));
    }
    let stage2_started = Instant::now();
    let selection_started = Instant::now();
    let plan = select_stage2_configs(spec, stage1)?;
    let selection_ms = selection_started.elapsed().as_millis();

    // ---- Stage 2A ----
    let stage2a_started = Instant::now();
    let (spectrum, stage2a_report) =
        run_stage2_spectral_action_with_runtime(spec, &plan, backend, precision, runtime)?;
    let stage2a_ms = stage2a_started.elapsed().as_millis();
    let mut partial = !stage2a_report.is_complete();
    report.push_stage(stage2a_report);
    let mut scheme_b = spectrum.scheme_b;
    let mut scheme_a = spectrum.scheme_a;

    // ---- Refine（Top-N 高解析複核）----
    let refine_started = Instant::now();
    let mut refined_points = 0usize;
    if !partial {
        for points in [&mut scheme_b, &mut scheme_a] {
            let selected = select_refined_points(spec, points);
            if selected.is_empty() {
                continue;
            }
            let (refined, refine_report) =
                refine_spectral_action_points_with_runtime(spec, &selected, backend, runtime)?;
            let complete = refine_report.is_complete();
            report.push_stage(refine_report);
            refined_points += refined.len();
            for point in refined {
                if let Some(slot) = points.iter_mut().find(|existing| existing.id == point.id) {
                    *slot = point;
                }
            }
            if !complete {
                partial = true;
                break;
            }
        }
    }
    let refine_ms = refine_started.elapsed().as_millis();

    let mut all_points: Vec<SpectralActionPoint> = Vec::new();
    all_points.extend(scheme_b.iter().cloned());
    all_points.extend(scheme_a.iter().cloned());

    // ---- Stage 2B：G5 ----
    let g5_started = Instant::now();
    let mut g5 = Vec::new();
    if !partial && spec.stage2.g5_enabled {
        let candidates = select_g5_points(spec, &all_points);
        if !candidates.is_empty() {
            let (points, g5_report) =
                run_stage2_g5_with_runtime(spec, &candidates, backend, runtime)?;
            partial = !g5_report.is_complete();
            report.push_stage(g5_report);
            g5 = points;
        }
    }
    let g5_ms = g5_started.elapsed().as_millis();

    // ---- Stage 2C：Caliper ----
    let caliper_started = Instant::now();
    let mut caliper = Vec::new();
    if !partial && spec.stage2.caliper_enabled {
        let candidates = select_caliper_candidates(spec, &g5, &all_points);
        if !candidates.is_empty() {
            let (points, caliper_report) =
                run_stage2_caliper_with_runtime(spec, &candidates, backend, runtime)?;
            report.push_stage(caliper_report);
            caliper = points;
        }
    }
    let caliper_ms = caliper_started.elapsed().as_millis();
    report.checkpoint_replays = runtime
        .checkpoint
        .map(Checkpoint::replay_count)
        .unwrap_or(0);
    let result = ExperimentResult {
        stage1: stage1.clone(),
        plan,
        scheme_b,
        scheme_a,
        refined_points,
        g5,
        caliper,
        timings: ExperimentTimings {
            stage1_ms: 0,
            selection_ms,
            stage2a_ms,
            refine_ms,
            g5_ms,
            caliper_ms,
            stage2_total_ms: stage2_started.elapsed().as_millis(),
        },
    };
    Ok((result, report))
}

/// 把 Stage 2 漏斗結果組成 .e8bin 紀錄（依輸入順序，NaN 保留未評欄位）。
pub fn stage2_records(
    points: &[SpectralActionPoint],
    g5: &[G5Point],
    caliper: &[CaliperPoint],
) -> Vec<CandidateRecord> {
    points
        .iter()
        .map(|point| {
            let mut record = CandidateRecord::new_unevaluated(
                CandidateId(point.id),
                EvalStage::Stage2Spectrum,
                Verdict::Pass,
                point.knobs.window_kind as u8,
                point.knobs.w0,
                point.knobs.sigma_w,
                point.kappa_perp,
                point.knobs.a_tau,
            );
            record.dsi_amp = point.a1_over_mean;
            if let Some(g5_point) = find_g5(g5, point.scheme, point.id) {
                record.m_gamma = g5_point.m_gamma;
            }
            if let Some(caliper_point) = find_caliper(caliper, point.scheme, point.id) {
                record.c_em_sq = caliper_point.c_em_sq;
            }
            record
        })
        .collect()
}

/// 由 spec 與量測結果組出 .e8meta.json 的 campaign 揭露區塊。
#[allow(clippy::too_many_arguments)]
pub fn campaign_meta(
    stage: &str,
    spec: &ExperimentSpec,
    hardstep_baseline: f64,
    dsi_definition: &str,
    selection_rule: &str,
    solver: &SolverDescriptor,
    environment: &str,
    stage2a_precision: &str,
) -> CampaignMeta {
    CampaignMeta {
        stage: stage.to_string(),
        dsi_definition: dsi_definition.to_string(),
        selection_rule: selection_rule.to_string(),
        hardstep_baseline_dsi_amp: hardstep_baseline,
        stage1_n_s: spec.stage1.n_scales,
        stage1_m_ph: spec.stage1.m_phason,
        stage1_r_par_cut: spec.geometry.r_par_cut,
        stage2_n_s: spec.stage2.n_scales_2a,
        stage2_m_ph: spec.stage2.m_phason_2a,
        stage2_lambda: spec.stage2.lambda,
        kappa_perp_values: spec.stage2.kappa_perp_values.clone(),
        refined_top_n: spec.stage2.refined_top_n,
        refined_m_phason: spec.stage2.refined_m_phason,
        g5_seed: spec.stage2.g5_seed,
        caliper_r_win: spec.stage2.caliper_r_win,
        caliper_n_half: spec.stage2.caliper_n_half,
        solver: solver.name.to_string(),
        environment: environment.to_string(),
        stage2a_precision: stage2a_precision.to_string(),
        refined_precision: "fp64_strict".to_string(),
        sampling_version: STAGE2A_SAMPLING_VERSION.to_string(),
    }
}

/// 協議 v1.3 的 Stage 2A 取樣版本（寫入 meta；物理判準不含此欄位）。
pub const STAGE2A_SAMPLING_VERSION: &str = "v1.3";

/// v1.3 Stage 2A 相子取樣：m 個**獨立方向**（不是 ± 反演對）。
///
/// 由 phason_shifts(2m) 的反演對池中只取正方向成員（c1, c2, ...），確保
/// 兩個相子不互為 ±c⊥（TA v1.3 明文要求）。Stage 1 與 refine 仍用原本的
/// 反演對稱 Halton 取樣。
pub fn stage2a_phason_shifts(m_ph: usize, radius: f64) -> Vec<[f64; 3]> {
    debug_assert!(m_ph >= 1);
    if m_ph <= 1 {
        return Vec::new();
    }
    dsi::phason_shifts(m_ph * 2, radius)
        .chunks(2)
        .map(|pair| pair[0])
        .take(m_ph)
        .collect()
}

/// 由 spec 檔路徑與內容雜湊建構 spec 指紋。
pub fn spec_meta(path: &str, sha256: &str) -> SpecMeta {
    SpecMeta {
        path: path.to_string(),
        sha256: sha256.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::geometry_group_key;
    use sim_core::params::{GeomKnobVector, WindowKind};

    fn knobs(kind: WindowKind, w0: f64, sigma_w: f64, r_par_cut: f64) -> GeomKnobVector {
        GeomKnobVector {
            w0,
            sigma_w,
            kappa_perp: 0.0,
            window_kind: kind,
            a_tau: 1.2591,
            r_par_cut,
        }
    }

    /// E8SIM-10P G2-CR P0：分組鍵必須用 effective_perp_cutoff，不是 w0。
    #[test]
    fn geometry_group_key_uses_effective_cutoff_not_w0() {
        let hard = knobs(WindowKind::HardStep, 0.80, 0.0, 7.50);
        let gauss_same_w0 = knobs(WindowKind::SmoothGaussian, 0.80, 0.20, 7.50);
        assert_eq!(
            geometry_group_key(&hard).unwrap(),
            geometry_group_key(&gauss_same_w0).unwrap()
        );
        let gauss_sigma_driven = knobs(WindowKind::SmoothGaussian, 0.70, 0.20, 7.50);
        assert_eq!(
            geometry_group_key(&hard).unwrap(),
            geometry_group_key(&gauss_sigma_driven).unwrap()
        );
        let gauss_wide = knobs(WindowKind::SmoothGaussian, 0.80, 0.30, 7.50);
        assert_ne!(
            geometry_group_key(&hard).unwrap(),
            geometry_group_key(&gauss_wide).unwrap()
        );
        let hard_other_r = knobs(WindowKind::HardStep, 0.80, 0.0, 6.30);
        assert_ne!(
            geometry_group_key(&hard).unwrap(),
            geometry_group_key(&hard_other_r).unwrap()
        );
        for kind in [WindowKind::SmoothCos2, WindowKind::SmoothCos4] {
            let smooth = knobs(kind, 0.80, 0.0, 7.50);
            assert_eq!(
                geometry_group_key(&hard).unwrap(),
                geometry_group_key(&smooth).unwrap()
            );
        }
        let illegal = knobs(WindowKind::SmoothGaussian, 0.80, 0.50, 7.50);
        assert!(geometry_group_key(&illegal).is_err());
    }
}
