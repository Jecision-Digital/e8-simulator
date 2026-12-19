//! Stage 1 幾何分群、批次去重掃描、DsiScanScope 與 .e8meta dsi 區塊。

use super::*;

/// Stage 1 幾何 DSI 的單一候選（只含掃描所需欄位）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DsiCandidate {
    /// 全域確定性編號（批次歸約排序鍵）。
    pub id: CandidateId,
    /// 幾何旋鈕。
    pub knobs: GeomKnobVector,
}

/// 依掃描盒產生 CandidateId 0..count 的確定性候選（Halton 2/3/5）。
pub fn deterministic_dsi_candidates(count: u64, scan_box: &GeomScanBox) -> Vec<DsiCandidate> {
    (0..count)
        .map(|id| DsiCandidate {
            id: CandidateId(id),
            knobs: scan_box.candidate(CandidateId(id)),
        })
        .collect()
}

/// Stage 1 幾何 DSI 的單點結果。
#[derive(Debug, Clone)]
pub struct Stage1Evaluation {
    /// 固定 104-byte 落盤紀錄。
    pub record: CandidateRecord,
    /// Stage 0 幾何探針（幾何 Err 時為 None）。
    pub stage0: Option<Stage0Probe>,
    /// 完整掃描結果（僅 Stage 1 成功時存在）。
    pub dsi: Option<DsiScan>,
    /// 失敗原因（成功為 None）。
    pub failure: Option<DsiError>,
}

impl Stage1Evaluation {
    /// Stage 0 數值閘門是否通過（Voronoi 正定與散度）。
    pub fn stage0_gate_passed(&self) -> bool {
        self.failure.is_none() && self.stage0.as_ref().is_some_and(Stage0Probe::stage0_passed)
    }

    /// 是否完整走完 Stage 1（dsi_amp 已填）。
    pub fn reached_stage1(&self) -> bool {
        self.record.stage_reached == EvalStage::Stage1Fast as u8
    }
}

/// DSI 接受帶 -> .e8meta.json 的 pruning_mode。
///
/// - 未配置接受帶（None）：中性預設，一律 UnprunedSweep，絕不宣稱通過剪枝；
/// - 已顯式注入 (centre, half_width)：ExplicitBounds。
pub fn dsi_pruning_mode(band: Option<(f64, f64)>) -> PruningMode {
    match band {
        Some((centre, half_width)) if centre.is_finite() && half_width.is_finite() => {
            PruningMode::ExplicitBounds
        }
        _ => PruningMode::UnprunedSweep,
    }
}

pub fn dsi_verdict(amplitude: f64, band: Option<(f64, f64)>) -> Verdict {
    match band {
        Some((centre, half_width))
            if centre.is_finite() && half_width.is_finite() && half_width >= 0.0 =>
        {
            if (amplitude - centre).abs() <= half_width {
                Verdict::Pass
            } else {
                Verdict::Pruned
            }
        }
        // 未配置接受帶：stage-1 只做量測，不做物理剪枝判定。
        _ => Verdict::Pass,
    }
}

/// 單點 Stage 0/1 評測：幾何快篩 -> 幾何加權 DSI（不呼叫任何裁判）。
///
/// 回傳的 CandidateRecord 在 Stage 0 失敗時為 Stage0Topo +
/// NumericalSanityFail 且全觀測量欄位 NaN；Stage 1 成功時為 Stage1Fast，
/// 只填 dsi_amp 與 voronoi_div_err。
pub fn evaluate_stage1_dsi_point(
    id: CandidateId,
    knobs: &GeomKnobVector,
    config: &DsiConfig,
    band: Option<(f64, f64)>,
) -> Stage1Evaluation {
    let mut record = CandidateRecord::new_unevaluated(
        id,
        EvalStage::Stage0Topo,
        Verdict::NumericalSanityFail,
        knobs.window_kind as u8,
        knobs.w0,
        knobs.sigma_w,
        knobs.kappa_perp,
        knobs.a_tau,
    );

    // ---- Stage 0：只建幾何 + sanity.stage0_passed() ----
    let stage0 = match dsi::stage0_probe(knobs) {
        Ok(probe) => probe,
        Err(error) => {
            return Stage1Evaluation {
                record,
                stage0: None,
                dsi: None,
                failure: Some(DsiError::Geometry(error)),
            };
        }
    };
    if !stage0.stage0_passed() {
        return Stage1Evaluation {
            record,
            stage0: Some(stage0),
            dsi: None,
            failure: Some(DsiError::Stage0SanityFail),
        };
    }
    record.voronoi_div_err = stage0.voronoi_div_err;

    // ---- Stage 1：幾何加權 DSI 掃描（無裁判、無 Dirac） ----
    let dsi = match dsi::scan_ln_phi_dsi(knobs, config) {
        Ok(scan) => scan,
        Err(error) => {
            // 掃描中任一幾何失敗/散度超標仍屬 Stage 0 早停。
            if matches!(error, DsiError::Geometry(_)) {
                record.voronoi_div_err = f64::NAN;
            }
            return Stage1Evaluation {
                record,
                stage0: Some(stage0),
                dsi: None,
                failure: Some(error),
            };
        }
    };
    record.stage_reached = EvalStage::Stage1Fast as u8;
    record.dsi_amp = dsi.amplitude;
    record.verdict = dsi_verdict(dsi.amplitude, band) as u8;
    Stage1Evaluation {
        record,
        stage0: Some(stage0),
        dsi: Some(dsi),
        failure: None,
    }
}

/// Stage-1 批次掃描的幾何分組鍵：只由影響點雲 / Voronoi DEC 的參數決定。
///
/// 幾何只取決於 `r_par_cut` 與有效截斷半徑 `w_cut = effective_perp_cutoff()`
/// （視窗形態、w0、sigma_w 只影響權重，不影響點雲與 DEC；kappa_perp/a_tau 亦然），
/// 因此同鍵的候選可以共用同一批 (j, m) 幾何（E8SIM-10P Zone B 迴圈互換）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GeometryGroupKey {
    r_par_cut_bits: u64,
    w_cut_bits: u64,
}

/// 由候選旋鈕求出幾何分組鍵（唯一計算點；批次與單元測試共用）。
///
/// 幾何只取決於 `(r_par_cut, effective_perp_cutoff)`：window_kind / w0 / sigma_w
/// 只影響權重，kappa_perp / a_tau 不影響點雲與 Voronoi DEC。
pub fn geometry_group_key(
    knobs: &GeomKnobVector,
) -> Result<GeometryGroupKey, sim_core::traits::GeomError> {
    let w_cut = knobs.effective_perp_cutoff()?;
    Ok(GeometryGroupKey {
        r_par_cut_bits: knobs.r_par_cut.to_bits(),
        w_cut_bits: w_cut.to_bits(),
    })
}

/// Stage-0 已通過、等待 Stage-1 共用幾何掃描的候選。
pub struct PendingStage1Scan {
    index: usize,
    record: CandidateRecord,
    stage0: Stage0Probe,
    knobs: GeomKnobVector,
    window: WindowSpec,
    key: GeometryGroupKey,
}

/// Stage-0 初始紀錄（與單點路徑相同的 new_unevaluated 欄位）。
pub fn stage0_record(knobs: &GeomKnobVector) -> CandidateRecord {
    CandidateRecord::new_unevaluated(
        CandidateId(0),
        EvalStage::Stage0Topo,
        Verdict::NumericalSanityFail,
        knobs.window_kind as u8,
        knobs.w0,
        knobs.sigma_w,
        knobs.kappa_perp,
        knobs.a_tau,
    )
}

/// 以 rayon 平行評測 Stage 0/1，並依 CandidateId 排序歸約後整塊寫入 sink。
///
/// E8SIM-10P：批次改以「相異 `w_cut`（effective_perp_cutoff）」分組。同一組只建
/// 一次 (j, m) 幾何，內層對組內每個視窗形態（HardStep / Cos2 / Cos4 / 各 sigma
/// 的 Gaussian）算完 Q_geom 與 <diag/vol>；SmoothGaussian 的 `w_cut = max(w0, 4σ)`
/// 使其與同截斷半徑的候選自動共用同一份幾何（同一 4σ 只算一次）。
///
/// 歸約使用穩定排序（同 id 保持輸入順序），且每個候選的掃描結果與執行緒數無關，
/// 因此同一輸入批次在任意 rayon 執行緒數下都產生逐位元相同的 .e8bin。
pub fn evaluate_stage1_dsi_batch(
    candidates: &[DsiCandidate],
    config: &DsiConfig,
    band: Option<(f64, f64)>,
    sink: &dyn CandidateSink,
) -> Result<usize, IoError> {
    let outcome = evaluate_stage1_dsi_batch_hooked(
        candidates,
        config,
        band,
        sink,
        Stage1Hooks {
            budget: None,
            progress: None,
            concurrency: 0,
        },
    )?;
    Ok(outcome.written)
}

/// Stage-1 批次 hook：`None` 時與舊路徑行為完全相同（不檢查預算、不發事件）。
pub struct Stage1Hooks<'a> {
    budget: Option<&'a StageBudget>,
    progress: Option<&'a dyn ProgressSink>,
    concurrency: usize,
}

/// 單一幾何分組的掃描結果（預算到期時為 `Skipped`，不再開新任務）。
///
/// E8SIM-14B 改動 D：批次路徑只需 Q_geom（`dsi_amp`），故組結果存 `DsiScan`
/// 而非完整 `DsiScanBundle`（省下 `<diag/vol>` 的逐點除法）。
pub enum Stage1GroupResult {
    Done(Vec<DsiScan>),
    Failed(DsiError),
    Skipped,
}

/// Stage-1 批次結果（寫入筆數＋階段狀態；供 runtime 階段報告使用）。
pub struct Stage1BatchOutcome {
    written: usize,
    status: StageStatus,
    completed: usize,
    total: usize,
    elapsed_s: f64,
}

/// 回報一個 Stage 1 候選完成（done+ETA；可從任意執行緒呼叫）。
pub fn emit_stage1_item(
    progress: Option<&dyn ProgressSink>,
    done: &AtomicUsize,
    started: Instant,
    total: usize,
) {
    let Some(progress) = progress else {
        return;
    };
    let count = done.fetch_add(1, Ordering::SeqCst) + 1;
    let elapsed = started.elapsed().as_secs_f64();
    let eta = eta_seconds(elapsed, count, total);
    progress.item_done("stage1", count, total, elapsed, eta);
}

pub fn evaluate_stage1_dsi_batch_hooked(
    candidates: &[DsiCandidate],
    config: &DsiConfig,
    band: Option<(f64, f64)>,
    sink: &dyn CandidateSink,
    hooks: Stage1Hooks<'_>,
) -> Result<Stage1BatchOutcome, IoError> {
    let started = Instant::now();
    let total = candidates.len();
    let done = AtomicUsize::new(0);
    let expired = || hooks.budget.is_some_and(|budget| budget.is_expired());
    if let Some(progress) = hooks.progress {
        progress.stage_start(
            "stage1",
            total,
            "geom",
            hooks.concurrency,
            hooks.budget.and_then(StageBudget::max_seconds),
        );
    }

    // ---- Stage 0：與單點路徑完全相同的探針與早停語意（幾何組去重、組間平行） ----
    //
    // E8SIM-14B 改動 D：幾何只取決於 (r_par_cut, effective w_cut)，862 個候選僅
    // 104 組。無效平滑窗候選在求鍵時即得到與原版 stage0_probe 相同的 GeomError
    // （同一個 effective_perp_cutoff 護欄），錯誤語意與紀錄欄位逐位元一致。
    let probes: Vec<Option<Result<Stage0Probe, DsiError>>> = if expired() {
        (0..total).map(|_| None).collect()
    } else {
        let mut group_lookup: HashMap<GeometryGroupKey, usize> = HashMap::new();
        let mut group_reps: Vec<usize> = Vec::new();
        let mut candidate_group: Vec<Result<usize, DsiError>> = Vec::with_capacity(total);
        for (index, candidate) in candidates.iter().enumerate() {
            match geometry_group_key(&candidate.knobs) {
                Ok(key) => {
                    let group = *group_lookup.entry(key).or_insert_with(|| {
                        group_reps.push(index);
                        group_reps.len() - 1
                    });
                    candidate_group.push(Ok(group));
                }
                Err(error) => candidate_group.push(Err(DsiError::Geometry(error))),
            }
        }
        let group_probes: Vec<Option<Result<Stage0Probe, DsiError>>> = group_reps
            .par_iter()
            .map(|&representative| {
                if expired() {
                    return None;
                }
                Some(
                    dsi::stage0_probe(&candidates[representative].knobs)
                        .map_err(DsiError::Geometry),
                )
            })
            .collect();
        candidate_group
            .into_iter()
            .map(|group| match group {
                Ok(group) => group_probes[group].clone(),
                Err(error) => Some(Err(error)),
            })
            .collect()
    };
    let mut evaluations: Vec<Option<Stage1Evaluation>> = Vec::with_capacity(candidates.len());
    let mut pending: Vec<PendingStage1Scan> = Vec::new();
    for (index, (candidate, probe)) in candidates.iter().zip(probes).enumerate() {
        let mut record = stage0_record(&candidate.knobs);
        record.id = candidate.id.0;
        match probe {
            None => evaluations.push(None),
            Some(Err(error)) => {
                emit_stage1_item(hooks.progress, &done, started, total);
                evaluations.push(Some(Stage1Evaluation {
                    record,
                    stage0: None,
                    dsi: None,
                    failure: Some(error),
                }));
            }
            Some(Ok(probe)) if !probe.stage0_passed() => {
                emit_stage1_item(hooks.progress, &done, started, total);
                evaluations.push(Some(Stage1Evaluation {
                    record,
                    stage0: Some(probe),
                    dsi: None,
                    failure: Some(DsiError::Stage0SanityFail),
                }));
            }
            Some(Ok(probe)) => {
                // Stage 0 已通過 => 截斷半徑與腔體合法（probe 內含同一組護欄檢查）。
                record.voronoi_div_err = probe.voronoi_div_err;
                pending.push(PendingStage1Scan {
                    index,
                    record,
                    stage0: probe,
                    knobs: candidate.knobs,
                    window: WindowSpec {
                        kind: candidate.knobs.window_kind,
                        w0: candidate.knobs.w0,
                        sigma_w: candidate.knobs.sigma_w,
                    },
                    key: geometry_group_key(&candidate.knobs)
                        .expect("stage0-passed candidate must have a valid perp cutoff"),
                });
                evaluations.push(None);
            }
        }
    }

    // ---- 依幾何等價鍵分組（保持首次出現順序，確保確定性） ----
    let mut group_lookup: HashMap<GeometryGroupKey, usize> = HashMap::new();
    let mut groups: Vec<(GeometryGroupKey, Vec<usize>)> = Vec::new();
    for (position, entry) in pending.iter().enumerate() {
        match group_lookup.get(&entry.key) {
            Some(&group) => groups[group].1.push(position),
            None => {
                group_lookup.insert(entry.key, groups.len());
                groups.push((entry.key, vec![position]));
            }
        }
    }

    // ---- Stage 1：每組共用幾何，內層跑完組內所有視窗形態 ----
    let group_results: Vec<Stage1GroupResult> = groups
        .par_iter()
        .map(|(_, members)| {
            if expired() {
                return Stage1GroupResult::Skipped;
            }
            let representative = &pending[members[0]];
            let windows: Vec<WindowSpec> = members
                .iter()
                .map(|&position| pending[position].window)
                .collect();
            let result =
                match dsi::scan_ln_phi_dsi_shared_weighted(&representative.knobs, &windows, config)
                {
                    Ok(samples) => {
                        let scans: Result<Vec<DsiScan>, DsiError> =
                            samples.into_iter().map(dsi::scan_from_q_samples).collect();
                        match scans {
                            Ok(scans) => Stage1GroupResult::Done(scans),
                            Err(error) => Stage1GroupResult::Failed(error),
                        }
                    }
                    Err(error) => Stage1GroupResult::Failed(error),
                };
            // 進度即時性：整組掃描一完成就逐候選回報 done+ETA（不等到全部收尾）。
            // 到期跳過的分組已在函式開頭 early-return，故此處必為 Done／Failed。
            for _ in members {
                emit_stage1_item(hooks.progress, &done, started, total);
            }
            result
        })
        .collect();

    for ((_, members), result) in groups.iter().zip(group_results) {
        match result {
            Stage1GroupResult::Done(scans) => {
                for (&position, scan) in members.iter().zip(scans) {
                    let entry = &pending[position];
                    let mut record = entry.record;
                    record.stage_reached = EvalStage::Stage1Fast as u8;
                    record.dsi_amp = scan.amplitude;
                    record.verdict = dsi_verdict(scan.amplitude, band) as u8;
                    evaluations[entry.index] = Some(Stage1Evaluation {
                        record,
                        stage0: Some(entry.stage0),
                        dsi: Some(scan),
                        failure: None,
                    });
                }
            }
            Stage1GroupResult::Failed(error) => {
                for &position in members {
                    let entry = &pending[position];
                    let mut record = entry.record;
                    // 掃描失敗仍屬 Stage 0 早停（與單點路徑一致）。
                    if matches!(error, DsiError::Geometry(_)) {
                        record.voronoi_div_err = f64::NAN;
                    }
                    evaluations[entry.index] = Some(Stage1Evaluation {
                        record,
                        stage0: Some(entry.stage0),
                        dsi: None,
                        failure: Some(error.clone()),
                    });
                }
            }
            Stage1GroupResult::Skipped => {}
        }
    }

    let mut records: Vec<CandidateRecord> = Vec::with_capacity(total);
    let mut completed = 0usize;
    for (index, evaluation) in evaluations.into_iter().enumerate() {
        match evaluation {
            Some(evaluation) => {
                records.push(evaluation.record);
                completed += 1;
            }
            None => {
                // 預算到期未開新任務：維持未評估哨兵（run_status 會標 timed_out_partial）。
                let mut record = stage0_record(&candidates[index].knobs);
                record.id = candidates[index].id.0;
                records.push(record);
            }
        }
    }
    records.sort_by_key(|record| record.id);
    for chunk in records.chunks(BATCH_WRITE_CHUNK) {
        sink.write_batch(chunk)?;
    }
    sink.flush()?;
    let elapsed_s = started.elapsed().as_secs_f64();
    let status = if completed == total {
        StageStatus::Complete
    } else {
        StageStatus::TimedOut
    };
    if let Some(progress) = hooks.progress {
        progress.stage_end("stage1", elapsed_s, status);
    }
    Ok(Stage1BatchOutcome {
        written: records.len(),
        status,
        completed,
        total,
        elapsed_s,
    })
}

/// 掃描範圍宣告：固定旋鈕（黃金校準）或完整掃描盒（候選批次）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DsiScanScope {
    /// 固定旋鈕掃描（w0 / sigma_w / kappa_perp / window_kind 為單一值）。
    Fixed {
        /// 視窗特徵半徑 w0。
        w0: f64,
        /// 平滑寬度 sigma_w。
        sigma_w: f64,
        /// 內空間曲率 kappa_perp。
        kappa_perp: f64,
        /// 視窗形態 discriminant。
        window_kind: u8,
    },
    /// 掃描盒（候選批次）。
    ScanBox(GeomScanBox),
}

/// 建立 .e8meta.json：pruning_mode + E8SIM-10A 強制 DSI 揭露區塊。
pub fn dsi_meta_for(
    record_count: u64,
    config: &DsiConfig,
    scope: &DsiScanScope,
    band: Option<(f64, f64)>,
) -> E8Meta {
    let meta = E8Meta::new(record_count, dsi_pruning_mode(band), band, None);
    let dsi_meta = match scope {
        DsiScanScope::Fixed {
            w0,
            sigma_w,
            kappa_perp,
            window_kind,
        } => DsiMeta::fixed(
            dsi::Q_GEOM_DEFINITION,
            config.n_s,
            config.m_ph,
            config.phason_radius,
            config.r_par_cut,
            *w0,
            *sigma_w,
            *kappa_perp,
            *window_kind,
        ),
        DsiScanScope::ScanBox(scan_box) => {
            let mut min_kind = u8::MAX;
            let mut max_kind = 0u8;
            for kind in scan_box.window_kinds {
                min_kind = min_kind.min(kind as u8);
                max_kind = max_kind.max(kind as u8);
            }
            DsiMeta {
                definition: dsi::Q_GEOM_DEFINITION,
                n_s: config.n_s,
                m_ph: config.m_ph,
                phason_radius: config.phason_radius,
                r_par_cut: config.r_par_cut,
                w0_range: scan_box.w0,
                sigma_w_range: scan_box.sigma_w,
                kappa_perp_range: scan_box.kappa_perp,
                window_kind_range: (min_kind, max_kind),
                window_kind_rule: "cycle_by_candidate_id_mod_4",
            }
        }
    };
    meta.with_dsi_scan(dsi_meta)
}

// ---------------------------------------------------------------------------
// E8SIM-10B：實驗即資料（ExperimentSpec 驅動）通用執行引擎
// ---------------------------------------------------------------------------
//
// 紅線：本節不得寫死任何單一實驗的掃描盒數值；所有 w0 / sigma_w / kappa_perp /
// 取樣數 / 選點配額一律來自 crate::spec::ExperimentSpec。物理算子全部委派
// sim-fields / sim-geom，本節只負責接線、漏斗排序與輸出組裝。

/// Stage 1 掃描結果（候選、紀錄與 HardStep canonical 基準）。
#[derive(Debug, Clone)]
pub struct Stage1Campaign {
    /// Stage 1 候選（依 spec 推導，含 Gaussian 去重）。
    pub candidates: Vec<DsiCandidate>,
    /// 與 candidates 同序（id = 索引）的落盤紀錄。
    pub records: Vec<CandidateRecord>,
    /// 相異 (r_par_cut, w_cut) 幾何分組數。
    pub geometry_groups: usize,
    /// 同 spec 的 HardStep canonical 基準 dsi_amp。
    pub hardstep_baseline: f64,
    /// 該基準在候選清單中的 id。
    pub hardstep_baseline_id: u64,
}

pub fn knobs_key(knobs: &GeomKnobVector) -> (u8, u64, u64) {
    let w_cut = knobs.effective_perp_cutoff().map(|value| value.to_bits());
    (
        knobs.window_kind as u8,
        w_cut.unwrap_or(u64::MAX),
        knobs.sigma_w.to_bits(),
    )
}

/// 執行 Stage 1（幾何 DSI 全量掃描）並回報 canonical HardStep 基準。
///
/// 舊簽名相容包裝：使用預設三池、無預算、無進度事件（既有測試零改動）。
pub fn run_stage1_campaign(spec: &ExperimentSpec) -> Result<Stage1Campaign, CampaignError> {
    let config = RuntimeConfig::default();
    let pools = RuntimePools::build(config.pools).map_err(runtime_error)?;
    let progress = NoProgress;
    let runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (campaign, _report) = run_stage1_campaign_with_runtime(spec, &runtime)?;
    Ok(campaign)
}

/// 執行 Stage 1 並回報階段報告：幾何掃描改走 `pool_geom`，預算到期即停止開新任務。
///
/// **逐位元不變保證**：每個候選仍是單一序列計算；幾何分組與歸約順序與舊路徑相同，
/// 只有外層執行器（rayon 池）改變。
pub fn run_stage1_campaign_with_runtime(
    spec: &ExperimentSpec,
    runtime: &StageRuntime<'_>,
) -> Result<(Stage1Campaign, StageReport), CampaignError> {
    spec.validate()?;
    let candidates = spec.stage1_candidates()?;
    let config = spec.dsi_config();
    config
        .validate()
        .map_err(|_| CampaignError::Numeric("invalid stage-1 DSI config".to_string()))?;
    let geometry_groups = spec.geometry_group_count(&candidates)?;
    let sink = MemorySink::new();
    let budget = runtime.budget();
    let outcome = runtime.pools.geom().install(|| {
        evaluate_stage1_dsi_batch_hooked(
            &candidates,
            &config,
            None,
            &sink,
            Stage1Hooks {
                budget: Some(&budget),
                progress: Some(runtime.progress),
                concurrency: runtime.geom_concurrency(),
            },
        )
    })?;
    let mut records = sink.records();
    records.sort_by_key(|record| record.id);
    if records.len() != candidates.len() {
        return Err(CampaignError::Numeric(
            "stage-1 record count does not match candidate count".to_string(),
        ));
    }

    let baseline_knobs = spec.canonical_knobs(WindowKind::HardStep).ok_or_else(|| {
        CampaignError::Numeric(
            "canonical HardStep baseline geometry is not covered by this spec".to_string(),
        )
    })?;
    let position = candidates
        .iter()
        .position(|candidate| candidate.knobs == baseline_knobs)
        .ok_or_else(|| {
            CampaignError::Numeric(
                "canonical HardStep baseline candidate is missing from the sweep".to_string(),
            )
        })?;
    let baseline = records[position].dsi_amp;
    if outcome.status == StageStatus::Complete && !baseline.is_finite() {
        return Err(CampaignError::Numeric(
            "canonical HardStep baseline dsi_amp is not finite".to_string(),
        ));
    }
    let report = StageReport {
        stage: "stage1".to_string(),
        status: outcome.status,
        completed: outcome.completed,
        total: outcome.total,
        elapsed_s: outcome.elapsed_s,
        dedup: DedupStats::default(),
    };
    Ok((
        Stage1Campaign {
            candidates,
            records,
            geometry_groups,
            hardstep_baseline: baseline,
            hardstep_baseline_id: position as u64,
        },
        report,
    ))
}
