//! Stage 2A／Refine／2B／2C 編排、2V 手性與 4V 路徑、RunReport 寫入。

use super::*;

/// Stage 2 代表點（分窗配額 + canonical 對照 + 分層）。
#[derive(Debug, Clone)]
pub struct Stage2PlanEntry {
    /// 配置在 plan 中的索引（決定輸出紀錄編號）。
    pub id: u64,
    /// 幾何旋鈕（kappa_perp 由 Stage 2A 掃描另行注入）。
    pub knobs: GeomKnobVector,
    /// 選點角色（top_k / canonical_control / stratified_low / stratified_high）。
    pub role: &'static str,
    /// Stage 1 的 dsi_amp。
    pub stage1_dsi_amp: f64,
}

pub fn ranked_valid<'a>(
    candidates: &'a [DsiCandidate],
    records: &'a [CandidateRecord],
) -> Vec<(&'a DsiCandidate, &'a CandidateRecord)> {
    let mut ranked: Vec<(&DsiCandidate, &CandidateRecord)> = candidates
        .iter()
        .zip(records.iter())
        .filter(|(_, record)| {
            record.stage_reached == EvalStage::Stage1Fast as u8 && record.dsi_amp.is_finite()
        })
        .collect();
    ranked.sort_by(
        |(left_candidate, left_record), (right_candidate, right_record)| {
            left_record
                .dsi_amp
                .partial_cmp(&right_record.dsi_amp)
                .unwrap_or(core::cmp::Ordering::Equal)
                .then(left_candidate.id.cmp(&right_candidate.id))
        },
    );
    ranked
}

/// 依 spec 配額選出 Stage 2 代表點（不得依 Stage 2 結果調整）。
pub fn select_stage2_configs(
    spec: &ExperimentSpec,
    stage1: &Stage1Campaign,
) -> Result<Vec<Stage2PlanEntry>, CampaignError> {
    spec.validate()?;
    let ranked = ranked_valid(&stage1.candidates, &stage1.records);
    let mut selected: Vec<Stage2PlanEntry> = Vec::new();
    let mut seen: std::collections::HashSet<(u8, u64, u64)> = std::collections::HashSet::new();
    let mut push = |knobs: GeomKnobVector, role: &'static str, dsi_amp: f64| {
        if seen.insert(knobs_key(&knobs)) {
            selected.push(Stage2PlanEntry {
                id: 0,
                knobs,
                role,
                stage1_dsi_amp: dsi_amp,
            });
        }
    };

    // 1. 分窗 Top-K（依 stage-1 dsi_amp 由低到高），且**分散到 w0 切片**：
    //    O(w0^9) 成本控制（協議 v1.2）：最低 dsi_amp 會擠在 w0 ≈ 0.95（4V ≈ 2030），
    //    故先每個 w0 切片各取 1 個最佳，再依名次補滿 top_k_per_window。
    let slices = spec.stage2.stratified_slices.max(1);
    let span = spec.geometry.w0_max - spec.geometry.w0_min;
    let width = if span > 0.0 {
        span / slices as f64
    } else {
        0.0
    };
    let slice_of = |w0: f64| -> usize {
        if width <= 0.0 {
            return 0;
        }
        let raw = ((w0 - spec.geometry.w0_min) / width).floor();
        (raw.max(0.0) as usize).min(slices - 1)
    };
    for kind in &spec.stage2.top_k_window_kinds {
        let mut kind_ranked: Vec<(&DsiCandidate, &CandidateRecord)> = Vec::new();
        for (candidate, record) in &ranked {
            if candidate.knobs.window_kind == *kind {
                kind_ranked.push((*candidate, *record));
            }
        }
        if kind_ranked.is_empty() {
            continue;
        }
        let mut used = vec![false; kind_ranked.len()];
        let mut picked: Vec<usize> = Vec::new();
        for slice in 0..slices {
            if picked.len() >= spec.stage2.top_k_per_window {
                break;
            }
            if let Some(index) =
                kind_ranked
                    .iter()
                    .enumerate()
                    .position(|(index, (candidate, _))| {
                        !used[index] && slice_of(candidate.knobs.w0) == slice
                    })
            {
                used[index] = true;
                picked.push(index);
            }
        }
        for (index, used_entry) in used.iter_mut().enumerate() {
            if picked.len() >= spec.stage2.top_k_per_window {
                break;
            }
            if !*used_entry {
                *used_entry = true;
                picked.push(index);
            }
        }
        for index in picked {
            let (candidate, record) = kind_ranked[index];
            push(candidate.knobs, "top_k", record.dsi_amp);
        }
    }

    // 2. Canonical 對照（w0 = canonical_w0）。
    for kind in &spec.stage2.canonical_controls {
        let Some(knobs) = spec.canonical_knobs(*kind) else {
            return Err(CampaignError::Numeric(
                "canonical control geometry is not covered by this spec".to_string(),
            ));
        };
        let record = stage1
            .candidates
            .iter()
            .position(|candidate| candidate.knobs == knobs)
            .map(|position| stage1.records[position])
            .ok_or_else(|| {
                CampaignError::Numeric("canonical control record is missing".to_string())
            })?;
        push(knobs, "canonical_control", record.dsi_amp);
    }

    // 3. 分層（w0 切片 × 最低／最高 dsi_amp）。
    let slices = spec.stage2.stratified_slices;
    let span = spec.geometry.w0_max - spec.geometry.w0_min;
    let width = span / slices as f64;
    for slice in 0..slices {
        let low = spec.geometry.w0_min + width * slice as f64;
        let high = if slice + 1 == slices {
            spec.geometry.w0_max
        } else {
            low + width
        };
        let mut members: Vec<(&DsiCandidate, &CandidateRecord)> = ranked
            .iter()
            .filter(|(candidate, _)| {
                let w0 = candidate.knobs.w0;
                w0 >= low && (w0 < high || (slice + 1 == slices && w0 <= high))
            })
            .copied()
            .collect();
        if members.is_empty() {
            continue;
        }
        members.sort_by(
            |(left_candidate, left_record), (right_candidate, right_record)| {
                left_record
                    .dsi_amp
                    .partial_cmp(&right_record.dsi_amp)
                    .unwrap_or(core::cmp::Ordering::Equal)
                    .then(left_candidate.id.cmp(&right_candidate.id))
            },
        );
        push(members[0].0.knobs, "stratified_low", members[0].1.dsi_amp);
        if spec.stage2.stratified_per_slice >= 2 && members.len() > 1 {
            let last = members.len() - 1;
            push(
                members[last].0.knobs,
                "stratified_high",
                members[last].1.dsi_amp,
            );
        }
    }

    for (index, entry) in selected.iter_mut().enumerate() {
        entry.id = index as u64;
    }
    Ok(selected)
}

/// 譜作用量密度掃描的單一 (配置, kappa, 方案) 點。
#[derive(Debug, Clone)]
pub struct SpectralActionPoint {
    /// 輸出紀錄編號（方案 B：plan_id * kappa_count + kappa_index；方案 A：plan_id）。
    pub id: u64,
    /// 幾何旋鈕（kappa_perp 欄位保留原始 spec 值，實際 κ 見 kappa_perp）。
    pub knobs: GeomKnobVector,
    /// 方案 B 的 kappa_perp（方案 A 為 0）。
    pub kappa_perp: f64,
    /// 加權方案。
    pub scheme: crate::spec::SchemeKind,
    /// 相子取樣數（M_ph_2a 或 refined_m_phason）。
    pub m_phason: usize,
    /// 一次傅立葉半振幅 / mean（A1/mean）。
    pub a1_over_mean: f64,
    /// peak-to-peak / mean。
    pub ptp_over_mean: f64,
    /// 樣本平均值。
    pub mean: f64,
    /// 逐縮放點的 s_spec 樣本（半開 0..N_s_2a）。
    pub samples: Vec<f64>,
}

/// 第一次傅立葉半振幅與 ptp（除以 mean）：(A1/mean, ptp/mean, mean)。
pub fn first_harmonic_and_ptp(samples: &[f64]) -> Option<(f64, f64, f64)> {
    if samples.len() < 2 {
        return None;
    }
    let n = samples.len();
    let mean = samples.iter().sum::<f64>() / n as f64;
    if !(mean.is_finite() && mean != 0.0) {
        return None;
    }
    let mut re = 0.0_f64;
    let mut im = 0.0_f64;
    for (j, &value) in samples.iter().enumerate() {
        if !value.is_finite() {
            return None;
        }
        let theta = 2.0 * core::f64::consts::PI * j as f64 / n as f64;
        re += value * theta.cos();
        im -= value * theta.sin();
    }
    let a1 = 2.0 * (re * re + im * im).sqrt() / n as f64;
    let min = samples.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = samples.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let result = (a1 / mean.abs(), (max - min) / mean.abs(), mean);
    if result.0.is_finite() && result.1.is_finite() && result.2.is_finite() {
        Some(result)
    } else {
        None
    }
}

pub fn dirac_mass_shift(spec: &ExperimentSpec) -> f64 {
    spec.stage2.dirac_mass_m0 - sim_fields::dirac::DIRAC_MASS_M0
}

/// 把 Dirac 質量偏移以 wall 逐頂點加上（Zone A 的 `wall_masses` 只檢查有限性）。
pub fn with_mass_shift(spec: &ExperimentSpec, potentials: &mut [f64]) {
    let shift = dirac_mass_shift(spec);
    if shift != 0.0 {
        for value in potentials.iter_mut() {
            *value += shift;
        }
    }
}

/// 2V 手性譜作用量密度（S5b：Stage 2A 主函式與 Refine 共用）。
///
/// 對 `snapshot` 組 2V 手性算子（方案 B 可帶 κ 勢牆；方案 A 走共形加權），
/// 取 Gram 矩陣後只用 `JOBZ='N'` 特徵值，回傳 `2Σexp(−σ²/Λ²)/volume`。
#[allow(clippy::too_many_arguments)]
pub fn chiral_spectral_density(
    snapshot: &DecMeshSnapshot,
    lambda: f64,
    volume: f64,
    wall: Option<&[f64]>,
    scheme_a: bool,
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
) -> Result<f64, CampaignError> {
    let op = if scheme_a {
        sim_fields::ChiralHalvedOperator::assemble_scheme_a(snapshot, None)?
    } else {
        sim_fields::ChiralHalvedOperator::assemble(snapshot, None, wall)?
    };
    let (n2, gram) = sim_fields::chiral_gram_row_major(&op, backend.gemm())?;
    // 手性路徑一律用 FP64 求 Gram 特徵值：G = A^H A 會平方條件數，
    // FP32 會把 σ_min 的相對誤差放大到 ~ε·κ²（實測 A1 漂移 1.9%），
    // 因此 screening 階段也走 FP64；n2=606 的 JOBZ='N' 仍遠快於 4V 全譜。
    let _ = precision;
    let evals = backend.eigenvalues_with_precision(n2, &gram, Stage2APrecision::Fp64)?;
    let inv_lambda_sq = 1.0 / (lambda * lambda);
    let mut trace = 0.0_f64;
    for value in &evals {
        trace += (-value * inv_lambda_sq).exp();
    }
    let trace = 2.0 * trace;
    if !trace.is_finite() {
        return Err(CampaignError::Numeric(
            "non-finite chiral spectral trace".to_string(),
        ));
    }
    Ok(trace / volume)
}

/// 譜作用量密度 Tr exp(-H^2/Lambda^2) / sum(star0_proper)。
pub fn spectral_action_density(
    evals: &[f64],
    lambda: f64,
    star0_proper: f64,
) -> Result<f64, CampaignError> {
    if !(star0_proper.is_finite() && star0_proper > 0.0) {
        return Err(CampaignError::Numeric(
            "non-positive proper volume in spectral action density".to_string(),
        ));
    }
    let inv_lambda_sq = 1.0 / (lambda * lambda);
    let mut trace = 0.0_f64;
    for &eval in evals {
        trace += (-eval * eval * inv_lambda_sq).exp();
    }
    if !trace.is_finite() {
        return Err(CampaignError::Numeric(
            "non-finite spectral action trace".to_string(),
        ));
    }
    Ok(trace / star0_proper)
}

pub fn stage2_context(scale: f64, shift: &[f64; 3]) -> EvalContext {
    EvalContext {
        c_perp: [shift[0] * scale, shift[1] * scale, shift[2] * scale],
        background: MetricBackground::Conformal { scale_s: scale },
    }
}

/// 把 Conformal 主動縮放 snapshot 還原成 **proper（s = 1 正典）表示**，再交給 Dirac 組裝。
///
/// 背景：`build_geometry` 在 `MetricBackground::Conformal { scale_s: s }` 下回傳的是
/// 主動縮放表示（`coords_par = s·proper`、`star0 = s³·proper`、`star1 = diag = s¹·proper`、
/// `star2 = s⁻¹·proper`）。若直接丟進 `assemble_wilson_dirac_*`，動能項會撿到 s⁻¹、
/// Wilson 項撿到 s⁻²，讓 `s_spec(s=φ) ≠ s_spec(s=1)` 產生 50–150% 假漂移
/// （TA 直驗 P0）。
///
/// 本函式只改 Zone B，不動 sim-geom／sim-fields：逐欄位乘回 proper 冪次，
/// `coords_perp`／`window_weight`／`diag_sum` 的 Voronoi 幾何拓撲與權重保持原樣。
pub fn unscale_conformal_to_proper(snapshot: &mut DecMeshSnapshot, scale: f64) {
    debug_assert!(
        scale.is_finite() && scale > 0.0,
        "conformal scale must be positive"
    );
    if scale == 1.0 {
        return;
    }
    let inv_s = 1.0 / scale;
    let inv_s3 = inv_s * inv_s * inv_s;
    for coord in &mut snapshot.coords_par {
        coord[0] *= inv_s;
        coord[1] *= inv_s;
        coord[2] *= inv_s;
    }
    for value in &mut snapshot.star0 {
        *value *= inv_s3;
    }
    for value in &mut snapshot.star0_weighted {
        *value *= inv_s3;
    }
    for value in &mut snapshot.star1 {
        *value *= inv_s;
    }
    for value in &mut snapshot.star1_weighted {
        *value *= inv_s;
    }
    for value in &mut snapshot.diag_sum {
        *value *= inv_s;
    }
    for value in &mut snapshot.diag_sum_weighted {
        *value *= inv_s;
    }
    for value in &mut snapshot.star2 {
        *value *= scale;
    }
}

/// 正典 proper 腔體總體積：`sum(star0) / s^3`（**未加權**裸體積；協議 v1.2 §4）。
///
/// 這必須是未加權的 `star0`，不是 `star0_weighted`：方案 B 在 κ = 0 時分子是
/// 未加權算子，若分母用加權體積會製造假 DSI 振盪（TA 直驗核彈 3）。
pub fn proper_volume(snapshot: &DecMeshSnapshot, scale: f64) -> Result<f64, CampaignError> {
    let s3 = scale * scale * scale;
    let mut total = 0.0_f64;
    for &value in &snapshot.star0 {
        total += value / s3;
    }
    if !(total.is_finite() && total > 0.0) {
        return Err(CampaignError::Numeric(
            "non-positive proper volume in stage-2A geometry".to_string(),
        ));
    }
    Ok(total)
}

pub fn stage0_check(snapshot: &DecMeshSnapshot) -> Result<(), CampaignError> {
    let gate = NumericalSanityGate {
        voronoi_div_err: snapshot.voronoi_divergence_error(),
        hermiticity_err: f64::NAN,
        gauge_cov_err: f64::NAN,
        m_gamma: f64::NAN,
    };
    if gate.stage0_passed() {
        Ok(())
    } else {
        Err(CampaignError::Numeric(
            "stage-0 sanity gate failed inside stage-2A sweep".to_string(),
        ))
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spectral_samples_single(
    spec: &ExperimentSpec,
    knobs: &GeomKnobVector,
    kappa_perp: f64,
    scheme: crate::spec::SchemeKind,
    m_phason: usize,
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
    independent_phasons: bool,
) -> Result<Vec<f64>, CampaignError> {
    let stage2 = &spec.stage2;
    let n_s = stage2.n_scales_2a;
    let shifts = if independent_phasons {
        stage2a_phason_shifts(m_phason, spec.stage1.phason_radius)
    } else {
        dsi::phason_shifts(m_phason, spec.stage1.phason_radius)
    };
    let phases = shifts.len() as f64;
    let scales = dsi::scale_grid(n_s);
    let engine = D6LatticeEngine::new();
    let mut sums = vec![0.0_f64; n_s];
    for (j, &scale) in scales.iter().take(n_s).enumerate() {
        for shift in &shifts {
            let ctx = stage2_context(scale, shift);
            let mut snapshot = engine
                .build_geometry(knobs, &ctx)
                .map_err(CampaignError::Geometry)?;
            stage0_check(&snapshot)?;
            // Conformal 主動縮放 -> proper 表示，才可與 s=1 逐位元比較（TA P0）。
            unscale_conformal_to_proper(&mut snapshot, scale);
            let volume = proper_volume(&snapshot, 1.0)?;
            let n = sim_fields::SPINOR_COMPONENTS * snapshot.vertex_count();
            let value = if backend.use_chiral_2v() {
                // P0-3：直接複用 `chiral_spectral_density`（強制 FP64），
                // 不再把 screening 的 Fp32Screen 餵進 Gram 路徑（防 κ² 放大）。
                match scheme {
                    crate::spec::SchemeKind::SchemeB => {
                        let mut potentials =
                            sim_fields::perp_wall_potentials(kappa_perp, &snapshot.window_weight)?;
                        with_mass_shift(spec, &mut potentials);
                        chiral_spectral_density(
                            &snapshot,
                            stage2.lambda,
                            volume,
                            Some(&potentials),
                            false,
                            backend,
                            Stage2APrecision::Fp64,
                        )?
                    }
                    crate::spec::SchemeKind::SchemeA => chiral_spectral_density(
                        &snapshot,
                        stage2.lambda,
                        volume,
                        None,
                        true,
                        backend,
                        Stage2APrecision::Fp64,
                    )?,
                }
            } else {
                match scheme {
                    crate::spec::SchemeKind::SchemeB => {
                        let mut potentials =
                            sim_fields::perp_wall_potentials(kappa_perp, &snapshot.window_weight)?;
                        with_mass_shift(spec, &mut potentials);
                        let h = sim_fields::assemble_wilson_dirac_with_wall(
                            &snapshot,
                            None,
                            Some(&potentials),
                        )?;
                        let evals = backend.eigenvalues_with_precision(n, &h, precision)?;
                        spectral_action_density(&evals, stage2.lambda, volume)?
                    }
                    crate::spec::SchemeKind::SchemeA => {
                        let h = sim_fields::assemble_wilson_dirac_scheme_a(&snapshot, None)?;
                        let evals = backend.eigenvalues_with_precision(n, &h, precision)?;
                        spectral_action_density(&evals, stage2.lambda, volume)?
                    }
                }
            };
            sums[j] += value;
        }
    }
    Ok(sums.into_iter().map(|sum| sum / phases).collect())
}

/// 單點 Stage 2A 重算（Top-5 複核與確定性抽樣共用；id 由呼叫端覆寫）。
#[allow(clippy::too_many_arguments)]
pub fn evaluate_spectral_action_point(
    spec: &ExperimentSpec,
    knobs: &GeomKnobVector,
    kappa_perp: f64,
    scheme: crate::spec::SchemeKind,
    m_phason: usize,
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
    independent_phasons: bool,
) -> Result<SpectralActionPoint, CampaignError> {
    let samples = spectral_samples_single(
        spec,
        knobs,
        kappa_perp,
        scheme,
        m_phason,
        backend,
        precision,
        independent_phasons,
    )?;
    let (a1_over_mean, ptp_over_mean, mean) = first_harmonic_and_ptp(&samples)
        .ok_or_else(|| CampaignError::Numeric("degenerate stage-2A samples".to_string()))?;
    Ok(SpectralActionPoint {
        id: 0,
        knobs: *knobs,
        kappa_perp,
        scheme,
        m_phason,
        a1_over_mean,
        ptp_over_mean,
        mean,
        samples,
    })
}

/// Stage 2A 雙方案結果。
#[derive(Debug, Clone)]
pub struct Stage2Spectrum {
    /// 方案 B（每配置 × 每個 kappa）。
    pub scheme_b: Vec<SpectralActionPoint>,
    /// 方案 A（每配置一個對照點）。
    pub scheme_a: Vec<SpectralActionPoint>,
}

pub fn evaluate_config_spectrum(
    spec: &ExperimentSpec,
    plan: &Stage2PlanEntry,
    plan_index: usize,
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
) -> Result<SchemeSpectrumBatch, CampaignError> {
    let stage2 = &spec.stage2;
    let n_s = stage2.n_scales_2a;
    let shifts = stage2a_phason_shifts(stage2.m_phason_2a, spec.stage1.phason_radius);
    let phases = shifts.len() as f64;
    let scales = dsi::scale_grid(n_s);
    let run_b = stage2.schemes.contains(&crate::spec::SchemeKind::SchemeB);
    let run_a = stage2.schemes.contains(&crate::spec::SchemeKind::SchemeA);
    let kappa_count = stage2.kappa_perp_values.len();
    let mut b_sums = vec![vec![0.0_f64; n_s]; if run_b { kappa_count } else { 0 }];
    let mut a_sums = vec![0.0_f64; n_s];
    let engine = D6LatticeEngine::new();
    let knobs = plan.knobs;
    for (j, &scale) in scales.iter().take(n_s).enumerate() {
        for shift in &shifts {
            let ctx = stage2_context(scale, shift);
            let mut snapshot = engine
                .build_geometry(&knobs, &ctx)
                .map_err(CampaignError::Geometry)?;
            stage0_check(&snapshot)?;
            // Conformal 主動縮放 -> proper 表示，才可與 s=1 逐位元比較（TA P0）。
            unscale_conformal_to_proper(&mut snapshot, scale);
            let volume = proper_volume(&snapshot, 1.0)?;
            let n = sim_fields::SPINOR_COMPONENTS * snapshot.vertex_count();
            // 核彈 5：HardStep（W_u ≡ 1）下所有 κ 的 V_perp ≡ 0，且方案 A 與未加權
            // 逐位元相同 => 每個 (j, shift) 只組一次 H、只解一次，複用給全部 κ 與方案 A。
            if knobs.window_kind == sim_core::params::WindowKind::HardStep {
                let density = if backend.use_chiral_2v() {
                    chiral_spectral_density(
                        &snapshot,
                        stage2.lambda,
                        volume,
                        None,
                        false,
                        backend,
                        precision,
                    )?
                } else {
                    let h = sim_fields::assemble_wilson_dirac_with_wall(&snapshot, None, None)?;
                    let evals = backend.eigenvalues_with_precision(n, &h, precision)?;
                    spectral_action_density(&evals, stage2.lambda, volume)?
                };
                if run_b {
                    for row in b_sums.iter_mut() {
                        row[j] += density;
                    }
                }
                if run_a {
                    a_sums[j] += density;
                }
            } else {
                if run_b {
                    for (ki, &kappa) in stage2.kappa_perp_values.iter().enumerate() {
                        let mut potentials =
                            sim_fields::perp_wall_potentials(kappa, &snapshot.window_weight)?;
                        with_mass_shift(spec, &mut potentials);
                        if backend.use_chiral_2v() {
                            b_sums[ki][j] += chiral_spectral_density(
                                &snapshot,
                                stage2.lambda,
                                volume,
                                Some(&potentials),
                                false,
                                backend,
                                precision,
                            )?;
                            continue;
                        }
                        let h = sim_fields::assemble_wilson_dirac_with_wall(
                            &snapshot,
                            None,
                            Some(&potentials),
                        )?;
                        let evals = backend.eigenvalues_with_precision(n, &h, precision)?;
                        b_sums[ki][j] += spectral_action_density(&evals, stage2.lambda, volume)?;
                    }
                }
                if run_a {
                    if backend.use_chiral_2v() {
                        a_sums[j] += chiral_spectral_density(
                            &snapshot,
                            stage2.lambda,
                            volume,
                            None,
                            true,
                            backend,
                            precision,
                        )?;
                    } else {
                        let h = sim_fields::assemble_wilson_dirac_scheme_a(&snapshot, None)?;
                        let evals = backend.eigenvalues_with_precision(n, &h, precision)?;
                        a_sums[j] += spectral_action_density(&evals, stage2.lambda, volume)?;
                    }
                }
            }
        }
    }

    let mut scheme_b: Vec<SpectralActionPoint> = Vec::new();
    let mut scheme_a: Vec<SpectralActionPoint> = Vec::new();
    if run_b {
        for (ki, &kappa) in stage2.kappa_perp_values.iter().enumerate() {
            let samples: Vec<f64> = b_sums[ki].iter().map(|sum| sum / phases).collect();
            let (a1_over_mean, ptp_over_mean, mean) =
                first_harmonic_and_ptp(&samples).ok_or_else(|| {
                    CampaignError::Numeric("degenerate scheme-B stage-2A samples".to_string())
                })?;
            scheme_b.push(SpectralActionPoint {
                id: (plan_index * kappa_count + ki) as u64,
                knobs,
                kappa_perp: kappa,
                scheme: crate::spec::SchemeKind::SchemeB,
                m_phason: stage2.m_phason_2a,
                a1_over_mean,
                ptp_over_mean,
                mean,
                samples,
            });
        }
    }
    if run_a {
        let samples: Vec<f64> = a_sums.iter().map(|sum| sum / phases).collect();
        let (a1_over_mean, ptp_over_mean, mean) =
            first_harmonic_and_ptp(&samples).ok_or_else(|| {
                CampaignError::Numeric("degenerate scheme-A stage-2A samples".to_string())
            })?;
        scheme_a.push(SpectralActionPoint {
            id: plan_index as u64,
            knobs,
            kappa_perp: 0.0,
            scheme: crate::spec::SchemeKind::SchemeA,
            m_phason: stage2.m_phason_2a,
            a1_over_mean,
            ptp_over_mean,
            mean,
            samples,
        });
    }
    Ok((scheme_b, scheme_a))
}

/// 單一配置的 (方案 B, 方案 A) Stage 2A 批次。
pub type SchemeSpectrumBatch = (Vec<SpectralActionPoint>, Vec<SpectralActionPoint>);

/// 執行 Stage 2A（方案 B 與方案 A 共用同一批 (j, m) 幾何）。
///
/// 舊簽名相容包裝：預設三池、無預算、無進度事件。
pub fn run_stage2_spectral_action(
    spec: &ExperimentSpec,
    plan: &[Stage2PlanEntry],
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
) -> Result<Stage2Spectrum, CampaignError> {
    let config = RuntimeConfig::default();
    let pools = RuntimePools::build(config.pools).map_err(runtime_error)?;
    let progress = NoProgress;
    let runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (spectrum, _report) =
        run_stage2_spectral_action_with_runtime(spec, plan, backend, precision, &runtime)?;
    Ok(spectrum)
}

/// 執行 Stage 2A：走 `pool_sparse`、逐設定回報 done+ETA、預算到期即停止開新任務。
pub fn run_stage2_spectral_action_with_runtime(
    spec: &ExperimentSpec,
    plan: &[Stage2PlanEntry],
    backend: &C1EigenBackend,
    precision: Stage2APrecision,
    runtime: &StageRuntime<'_>,
) -> Result<(Stage2Spectrum, StageReport), CampaignError> {
    spec.validate()?;
    let total = plan.len();
    let budget = runtime.budget();
    let outcome = run_budgeted_stage(
        "stage2a",
        total,
        "sparse",
        runtime.sparse_concurrency(),
        &budget,
        runtime.pools.sparse(),
        runtime.progress,
        |plan_index| {
            evaluate_config_spectrum(spec, &plan[plan_index], plan_index, backend, precision)
        },
    );
    let mut scheme_b = Vec::new();
    let mut scheme_a = Vec::new();
    for result in outcome.items.into_iter().flatten() {
        let (mut b, mut a) = result?;
        scheme_b.append(&mut b);
        scheme_a.append(&mut a);
    }
    let report = StageReport {
        stage: "stage2a".to_string(),
        status: outcome.status,
        completed: outcome.completed,
        total: outcome.total,
        elapsed_s: outcome.elapsed_s,
        dedup: DedupStats::default(),
    };
    Ok((Stage2Spectrum { scheme_b, scheme_a }, report))
}

/// Top-N 高解析複核名單：cap 由呼叫端給定（v1.4：跨方案合計上限）。
pub fn select_refined_points_capped(
    spec: &ExperimentSpec,
    points: &[SpectralActionPoint],
    cap: usize,
) -> Vec<SpectralActionPoint> {
    let _ = spec;
    if points.is_empty() || cap == 0 {
        return Vec::new();
    }
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|&left, &right| {
        points[left]
            .a1_over_mean
            .partial_cmp(&points[right].a1_over_mean)
            .unwrap_or(core::cmp::Ordering::Equal)
            .then(points[left].id.cmp(&points[right].id))
    });
    let take = cap.min(points.len());
    order
        .iter()
        .take(take)
        .map(|&index| points[index].clone())
        .collect()
}

/// Top-N 高解析複核名單（單一方案內上限 = spec.refined_top_n）。
pub fn select_refined_points(
    spec: &ExperimentSpec,
    points: &[SpectralActionPoint],
) -> Vec<SpectralActionPoint> {
    select_refined_points_capped(spec, points, spec.stage2.refined_top_n)
}

/// 以 refined_m_phason 重算指定點（逐點平行；id 與方案保持不變）。
///
/// 舊簽名相容包裝：預設三池、無預算、無進度事件。
pub fn refine_spectral_action_points(
    spec: &ExperimentSpec,
    points: &[SpectralActionPoint],
    backend: &C1EigenBackend,
) -> Result<Vec<SpectralActionPoint>, CampaignError> {
    let config = RuntimeConfig::default();
    let pools = RuntimePools::build(config.pools).map_err(runtime_error)?;
    let progress = NoProgress;
    let runtime = StageRuntime {
        config: &config,
        pools: &pools,
        progress: &progress,
        checkpoint: None,
    };
    let (refined, _report) =
        refine_spectral_action_points_with_runtime(spec, points, backend, &runtime)?;
    Ok(refined)
}

/// 高解析複核：走 `pool_sparse`、逐點 done+ETA、預算到期即停止。
pub fn refine_spectral_action_points_with_runtime(
    spec: &ExperimentSpec,
    points: &[SpectralActionPoint],
    backend: &C1EigenBackend,
    runtime: &StageRuntime<'_>,
) -> Result<(Vec<SpectralActionPoint>, StageReport), CampaignError> {
    spec.validate()?;
    let total = points.len();
    if total == 0 {
        return Ok((
            Vec::new(),
            StageReport {
                stage: "refine".to_string(),
                status: StageStatus::Complete,
                completed: 0,
                total: 0,
                elapsed_s: 0.0,
                dedup: DedupStats::default(),
            },
        ));
    }
    let m_ph = spec.stage2.refined_m_phason;
    let budget = runtime.budget();
    let outcome = run_budgeted_stage(
        "refine",
        total,
        "sparse",
        runtime.sparse_concurrency(),
        &budget,
        runtime.pools.sparse(),
        runtime.progress,
        |index| -> Result<SpectralActionPoint, CampaignError> {
            let point = &points[index];
            let mut refined = evaluate_spectral_action_point(
                spec,
                &point.knobs,
                point.kappa_perp,
                point.scheme,
                m_ph,
                backend,
                Stage2APrecision::Fp64,
                false,
            )?;
            refined.id = point.id;
            Ok(refined)
        },
    );
    let mut refined = Vec::new();
    for result in outcome.items.into_iter().flatten() {
        refined.push(result?);
    }
    let report = StageReport {
        stage: "refine".to_string(),
        status: outcome.status,
        completed: outcome.completed,
        total: outcome.total,
        elapsed_s: outcome.elapsed_s,
        dedup: DedupStats::default(),
    };
    Ok((refined, report))
}
