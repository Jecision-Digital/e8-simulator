//! 單點量測與 canonical 評分：Super-K 政策、score_measurement、evaluate_canonical_*。

use super::*;

/// 單點量測失敗原因（幾何或場論層）。Zone B 以資料回報，不 panic。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointFailure {
    /// 幾何建構失敗。
    Geometry(sim_core::traits::GeomError),
    /// 場論量測失敗。
    Fields(FieldsError),
}

/// 單點數值量測結果（數值閘門欄位）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointDiagnostics {
    /// 內域頂點數 V。
    pub vertex_count: usize,
    /// 內域邊數 E。
    pub edge_count: usize,
    /// Paper 5 G1：Voronoi 散度誤差。
    pub voronoi_div_err: f64,
    /// Paper 5 G2：相對厄米性誤差。
    pub hermiticity_err: f64,
    /// Paper 5 G3：相對 U(1) 協變誤差。
    pub gauge_cov_err: f64,
    /// Paper 5 G5：PO/TA 定案光子質量閘門值。
    pub m_gamma: f64,
}

impl PointDiagnostics {
    /// 全欄位 NaN 的「未量測」樣本（Sentinel Rule）。
    pub const fn unevaluated() -> Self {
        Self {
            vertex_count: 0,
            edge_count: 0,
            voronoi_div_err: f64::NAN,
            hermiticity_err: f64::NAN,
            gauge_cov_err: f64::NAN,
            m_gamma: f64::NAN,
        }
    }

    /// 轉接為 sim_core 硬數值閘門（NaN 一律不通過）。
    pub fn sanity_gate(&self) -> NumericalSanityGate {
        NumericalSanityGate {
            voronoi_div_err: self.voronoi_div_err,
            hermiticity_err: self.hermiticity_err,
            gauge_cov_err: self.gauge_cov_err,
            m_gamma: self.m_gamma,
        }
    }
}

/// 單點完整量測（可能失敗；失敗時 snapshot 仍可能存在供除錯）。
#[derive(Debug, Clone)]
pub struct PointMeasurement {
    /// 數值量測結果；失敗時未量測欄位為 NaN。
    pub diagnostics: PointDiagnostics,
    /// 幾何快照（僅幾何成功時存在）。
    pub snapshot: Option<DecMeshSnapshot>,
    /// 失敗原因（成功為 None）。
    pub failure: Option<PointFailure>,
}

/// Super-K 單邊下界政策的判定結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SuperKPolicy {
    /// 未提供 Super-K tau_p。
    NotProvided,
    /// tau_p >= 2.4e34 yr：零懲罰（Delta chi^2 = 0.0）。
    ZeroPenalty,
    /// tau_p < 2.4e34 yr：直接 HardFail。
    HardFail {
        /// 實際輸入的 tau_p（yr）。
        tau_p_years: f64,
    },
    /// 非有限 tau_p：數值閘門失敗（不進行物理評分）。
    NonFinite,
}

/// 套用 Super-K 單邊下界政策（純函式，唯一判定點）。
pub fn apply_super_k_policy(physics: &PhysicalObservables) -> SuperKPolicy {
    match physics.super_k_tau_p {
        None => SuperKPolicy::NotProvided,
        Some(tau) if !tau.0.is_finite() => SuperKPolicy::NonFinite,
        Some(tau) if tau.0 < SUPER_K_TAU_P_LOWER_BOUND_YEARS => {
            SuperKPolicy::HardFail { tau_p_years: tau.0 }
        }
        Some(_) => SuperKPolicy::ZeroPenalty,
    }
}

/// 幾何 + 場論量測（不含裁判；單次量測可重複用於不同裁判配置）。
///
/// 分層漏斗（TA 增補）：
/// - Stage 0 只建幾何並檢查 sanity.stage0_passed()（Voronoi 散度）；
///   未過即早停，不再跑 Dirac / 光子卡尺，未量測欄位保持 f64::NAN；
/// - Stage 1 僅在 Stage 0 通過後才量測 G2/G3/G5（四項數值閘門填齊）。
pub fn measure_canonical_point(knobs: &GeomKnobVector, ctx: &EvalContext) -> PointMeasurement {
    match D6LatticeEngine::new().build_geometry(knobs, ctx) {
        Ok(snapshot) => {
            let vertex_count = snapshot.vertex_count();
            let edge_count = snapshot.edge_count();
            let voronoi_div_err = snapshot.voronoi_divergence_error();
            let stage0_gate = NumericalSanityGate {
                voronoi_div_err,
                hermiticity_err: f64::NAN,
                gauge_cov_err: f64::NAN,
                m_gamma: f64::NAN,
            };
            if !stage0_gate.stage0_passed() {
                return PointMeasurement {
                    diagnostics: PointDiagnostics {
                        vertex_count,
                        edge_count,
                        voronoi_div_err,
                        hermiticity_err: f64::NAN,
                        gauge_cov_err: f64::NAN,
                        m_gamma: f64::NAN,
                    },
                    snapshot: Some(snapshot),
                    failure: None,
                };
            }
            match measure_point_gates(&snapshot) {
                Ok((hermiticity_err, gauge_cov_err, m_gamma)) => PointMeasurement {
                    diagnostics: PointDiagnostics {
                        vertex_count,
                        edge_count,
                        voronoi_div_err,
                        hermiticity_err,
                        gauge_cov_err,
                        m_gamma,
                    },
                    snapshot: Some(snapshot),
                    failure: None,
                },
                Err(error) => PointMeasurement {
                    diagnostics: PointDiagnostics {
                        vertex_count,
                        edge_count,
                        voronoi_div_err,
                        hermiticity_err: f64::NAN,
                        gauge_cov_err: f64::NAN,
                        m_gamma: f64::NAN,
                    },
                    snapshot: Some(snapshot),
                    failure: Some(PointFailure::Fields(error)),
                },
            }
        }
        Err(error) => PointMeasurement {
            diagnostics: PointDiagnostics::unevaluated(),
            snapshot: None,
            failure: Some(PointFailure::Geometry(error)),
        },
    }
}

pub fn measure_point_gates(snapshot: &DecMeshSnapshot) -> Result<(f64, f64, f64), FieldsError> {
    let hermiticity_err = measure_g2(snapshot)?;
    let gauge_cov_err = measure_g3(snapshot, STAGE0A_GAUGE_SEED)?;
    let m_gamma = measure_g5_detailed(snapshot, STAGE0A_G5_SEED)?.m_gamma;
    Ok((hermiticity_err, gauge_cov_err, m_gamma))
}

pub fn numerical_sanity_fail_report() -> OracleReport {
    OracleReport {
        verdict: Verdict::NumericalSanityFail,
        max_norm_residual: f64::NAN,
        total_chi2: f64::NAN,
    }
}

/// 單點完整評測結果（含落盤所需紀錄與 mesh 快照）。
#[derive(Debug, Clone)]
pub struct PointEvaluation {
    /// 固定 104-byte 落盤紀錄。
    pub record: CandidateRecord,
    /// 數值量測結果。
    pub diagnostics: PointDiagnostics,
    /// 幾何快照（僅成功時存在；供 .e8mesh 匯出）。
    pub snapshot: Option<DecMeshSnapshot>,
    /// 裁判報告（數值閘門失敗時為 NaN 卡方）。
    pub oracle_report: OracleReport,
    /// Super-K 單邊政策判定。
    pub super_k: SuperKPolicy,
    /// 失敗原因（成功為 None）。
    pub failure: Option<PointFailure>,
}

impl PointEvaluation {
    /// 是否通過數值閘門且未被 Super-K 判 HardFail。
    pub fn is_physically_viable(&self) -> bool {
        matches!(self.record.verdict, 0)
    }
}

/// 以既有量測結果評分（不重跑幾何／特徵解）。
///
/// 分層漏斗規則（TA 增補）：
/// - Stage 0：只檢查幾何數值閘門 sanity.stage0_passed()；未過即回傳
///   EvalStage::Stage0Topo + Verdict::NumericalSanityFail，其餘未評欄位保持
///   f64::NAN。此路徑嚴禁呼叫 TrainingOracle::evaluate_training（裁判會先檢查
///   stage1，NaN 會被誤判為數值失敗，也浪費全譜計算）。
/// - Stage 1：Dirac 與光子卡尺的四項數值閘門填齊且通過後，才呼叫
///   evaluate_training(&sanity, &phys)；未過則停在 Stage2Spectrum 且不呼叫裁判。
/// - Super-K 低於下界 -> HardFail（仍保留其他物理觀測量之合法 chi^2）；
/// - 其餘交 TrainingOracle 評分（裁判看不到 super_k_tau_p，故高於下界不會被懲罰）。
pub fn score_measurement(
    id: CandidateId,
    knobs: &GeomKnobVector,
    measurement: PointMeasurement,
    physics: &PhysicalObservables,
    oracle: &dyn TrainingOracle,
) -> PointEvaluation {
    let super_k = apply_super_k_policy(physics);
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

    let PointMeasurement {
        diagnostics,
        snapshot,
        failure,
    } = measurement;
    record.voronoi_div_err = diagnostics.voronoi_div_err;

    // ---- Stage 0：只做幾何與 sanity.stage0_passed() ----
    let stage0_gate = NumericalSanityGate {
        voronoi_div_err: diagnostics.voronoi_div_err,
        hermiticity_err: f64::NAN,
        gauge_cov_err: f64::NAN,
        m_gamma: f64::NAN,
    };
    if !stage0_gate.stage0_passed() {
        // 早停：維持 new_unevaluated 的 Stage0Topo / NumericalSanityFail 與 NaN 欄位。
        return PointEvaluation {
            record,
            diagnostics,
            snapshot,
            oracle_report: numerical_sanity_fail_report(),
            super_k,
            failure,
        };
    }

    // ---- Stage 1：Dirac + 光子卡尺，四項數值閘門必須填齊 ----
    record.stage_reached = EvalStage::Stage2Spectrum as u8;
    record.m_gamma = diagnostics.m_gamma;
    let sanity = diagnostics.sanity_gate();
    let stage1_failure =
        failure.is_some() || matches!(super_k, SuperKPolicy::NonFinite) || !sanity.stage1_passed();
    if stage1_failure {
        return PointEvaluation {
            record,
            diagnostics,
            snapshot,
            oracle_report: numerical_sanity_fail_report(),
            super_k,
            failure,
        };
    }

    // ---- Stage 3：四項數值閘門通過後才允許呼叫訓練裁判 ----
    record.stage_reached = EvalStage::Stage3StrongField as u8;

    // Super-K 單邊政策：訓練組裁判不得看到 tau_p（高於下界零懲罰；低於下界在此 HardFail）。
    let mut scored_physics = *physics;
    scored_physics.super_k_tau_p = None;
    let report = oracle.evaluate_training(&sanity, &scored_physics);

    record.dsi_amp = physics.dsi_amp.map_or(f64::NAN, |value| value.0);
    record.c_em_sq = physics.c_em_sq.map_or(f64::NAN, |value| value.0);
    record.z_harm = physics.z_harm.map_or(f64::NAN, |value| value.0);
    record.max_norm_residual = report.max_norm_residual;
    record.total_chi2 = report.total_chi2;

    let mut verdict = report.verdict;
    if matches!(super_k, SuperKPolicy::HardFail { .. }) {
        verdict = Verdict::HardFail;
    }
    record.verdict = verdict as u8;
    debug_assert!(
        !matches!(super_k, SuperKPolicy::ZeroPenalty) || record.total_chi2.is_finite(),
        "Super-K zero-penalty path must produce a finite physical chi^2"
    );

    PointEvaluation {
        record,
        diagnostics,
        snapshot,
        oracle_report: report,
        super_k,
        failure: None,
    }
}

/// 單點完整評測（含 mesh 快照，供 CLI smoke 匯出 .e8mesh）。
pub fn evaluate_canonical_point_detailed(
    id: CandidateId,
    knobs: &GeomKnobVector,
    ctx: &EvalContext,
    physics: &PhysicalObservables,
    oracle: &dyn TrainingOracle,
) -> PointEvaluation {
    let measurement = measure_canonical_point(knobs, ctx);
    score_measurement(id, knobs, measurement, physics, oracle)
}

/// 單點評測（E8SIM-6 指定 API）：回傳固定 104-byte CandidateRecord。
pub fn evaluate_canonical_point(
    id: CandidateId,
    knobs: &GeomKnobVector,
    ctx: &EvalContext,
    physics: &PhysicalObservables,
    oracle: &dyn TrainingOracle,
) -> CandidateRecord {
    evaluate_canonical_point_detailed(id, knobs, ctx, physics, oracle).record
}

/// 由裁判配置判定 .e8meta.json 的 pruning_mode（E8SIM-5 G4 防「未配置誤當已驗證」）。
pub fn pruning_mode_for(config: &TrainingOracleConfig) -> PruningMode {
    if config.dsi_acceptance_band.is_some() || config.chi2_prune_threshold.is_finite() {
        PruningMode::ExplicitBounds
    } else {
        PruningMode::UnprunedSweep
    }
}

/// 批次評測的單一候選點（含相圖座標與呼叫端注入之物理觀測量）。
#[derive(Debug, Clone, Copy)]
pub struct CandidatePoint {
    /// 全域確定性編號（批次歸約排序鍵）。
    pub id: CandidateId,
    /// 幾何旋鈕。
    pub knobs: GeomKnobVector,
    /// 呼叫端注入之物理觀測量（實驗目標由呼叫端配置，不寫死）。
    pub physics: PhysicalObservables,
}

/// 以 rayon 平行評測，並依 CandidateId 確定性歸約後整塊寫入 sink。
pub fn evaluate_canonical_batch(
    points: &[CandidatePoint],
    ctx: &EvalContext,
    oracle: &dyn TrainingOracle,
    sink: &dyn CandidateSink,
) -> Result<usize, IoError> {
    let mut records: Vec<CandidateRecord> = points
        .par_iter()
        .map(|point| evaluate_canonical_point(point.id, &point.knobs, ctx, &point.physics, oracle))
        .collect();
    records.sort_unstable_by_key(|record| record.id);
    for chunk in records.chunks(BATCH_WRITE_CHUNK) {
        sink.write_batch(chunk)?;
    }
    sink.flush()?;
    Ok(records.len())
}

// ---------------------------------------------------------------------------
// E8SIM-10A：Stage 0/1 幾何加權 DSI 掃描（Zone B）
// ---------------------------------------------------------------------------
//
// 分層契約（嚴格對齊 sim_core::records::EvalStage）：
// - Stage 0（Stage0Topo = 0）：只建幾何並檢查 sanity.stage0_passed()（Voronoi
//   正定與散度）。幾何建構失敗或散度超標即早停，回報 NumericalSanityFail，
//   其餘未評欄位維持 NaN；此路徑嚴禁呼叫任何 Stage 1 以上運算或訓練裁判。
// - Stage 1（Stage1Fast = 1）：幾何加權 ln(phi)-DSI 掃描，只填 dsi_amp
//   （與 Stage 0 已量測的 voronoi_div_err）；其餘物理欄位維持 NaN。
// - 本模組的 Stage 1 路徑從頭到尾不呼叫 TrainingOracle。
