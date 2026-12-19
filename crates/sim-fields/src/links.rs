//! U(1) 連桿相位生成、規範變換與精確協變檢定。
//!
//! **唯一權威來源**（PO 裁決）：`phase11/e8_stage0a_spectral_action_smoke.rs`
//! - 精確 U(1) 協變檢定：s0a:719-747
//! - 純規範 1-form `A_uv = phi_u - phi_v`：s0a:2490-2496
//! - 固定種子 PRNG（母倉 LCG）：s0a:713-717
//! - 常數：s0a:60-84（`R_BOX=7.5, R_INT=4.5, M0=0.05, RW=1.0, LAM_MAIN=1.2`）
//!
//! 本票的 `wave2`／`wave3` 不得作為實作來源；本模組只使用 stage0a。
//!
//! **PRNG 分工（票面要求 vs 權威數值）**：
//! - `pure_gauge_phases` 必須與 stage0a 的純規範位形逐位元一致（Table 2 對照），
//!   故沿用 s0a:713-717 的 LCG。
//! - 一般 U(1) 連桿相位生成（票面要求的固定種子自寫 PRNG）用 SplitMix64；
//!   兩者皆零外部 crate、確定性可重現。
//!
//! **符號約定**：
//! - Gate G3 走 stage0a 慣例：純規範 `A_uv = phi_u - phi_v`，算子共軛
//!   `H[U^g] = G H[1] G†`，`G = diag(exp(i phi_u))`。
//! - 票面要求的連結級變換 `U_e -> exp(i(lambda_v - lambda_u)) U_e`
//!   （即 `A_e -> A_e + lambda_v - lambda_u`）由 `gauge_transform_phases` 提供；
//!   與 G3 慣例只差參數反號，物理等價。

use std::f64::consts::PI;

use sim_geom::DecMeshSnapshot;

use crate::dirac::{assemble_wilson_dirac, cconj, cmul, cpx, Complex};
use crate::FieldsError;

/// 母倉 stage0a 的確定性 LCG：均勻 `[-1, 1)`（s0a:713-717 逐行搬遷）。
#[inline]
fn lcg_next(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (((*seed >> 11) as f64) / ((1u64 << 53) as f64)) * 2.0 - 1.0
}

/// SplitMix64：自寫零依賴 PRNG（票面指定的固定種子相位生成器）。
///
/// 參考向量（釘在 `golden_fields.rs::test_deterministic_links`）：
/// `seed = 0` 首輸出 `0xE220A8397B1DCDAF`。
#[derive(Debug, Clone, Copy)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// 以固定種子建立 PRNG。
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// 下一個 64-bit 輸出。
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 均勻 `[0, 1)`：取高 53 bits 轉 f64。
    pub fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }

    /// 均勻 `[-1, 1)`。
    pub fn next_signed_unit(&mut self) -> f64 {
        2.0 * self.next_f64() - 1.0
    }

    /// 均勻連桿角 `[-π, π)`。
    pub fn next_angle(&mut self) -> f64 {
        PI * (2.0 * self.next_f64() - 1.0)
    }
}

/// U(1) 連結 `U = exp(i A)` 的複數表示 `[cos A, sin A]`。
#[inline]
// Lean4-Anchor: E8Simulator.MonopoleGauge.unitary_gauge_conjugation
pub fn u1_link(phase: f64) -> Complex {
    cpx(phase.cos(), phase.sin())
}

/// 生成 `edge_count` 個固定種子的 U(1) 連桿角（SplitMix64，均勻 `[-π, π)`）。
pub fn u1_phases(edge_count: usize, seed: u64) -> Vec<f64> {
    let mut rng = SplitMix64::new(seed);
    (0..edge_count).map(|_| rng.next_angle()).collect()
}

/// 生成每頂點 gauge 參數 `phi_v = π * lcg_next`（母倉 stage0a:725-726）。
///
/// 這是 G3 與純規範位形使用的權威隨機源；固定種子即可重現 stage0a 的位形。
pub fn generate_gauge_angles(vertex_count: usize, seed: u64) -> Vec<f64> {
    let mut state = seed;
    (0..vertex_count)
        .map(|_| PI * lcg_next(&mut state))
        .collect()
}

/// 純規範 1-form：`A_uv = phi_u - phi_v`（U=1 的 gauge orbit；s0a:2490-2496）。
///
/// `phi_u = 0.5 * (lcg_next + 1) ∈ [0, 1)`，與 stage0a 逐位元相同。
pub fn pure_gauge_phases(snapshot: &DecMeshSnapshot, seed: u64) -> Vec<f64> {
    let mut state = seed;
    let phi: Vec<f64> = (0..snapshot.vertex_count())
        .map(|_| 0.5 * (lcg_next(&mut state) + 1.0))
        .collect();
    let mut phases = Vec::with_capacity(snapshot.edge_count());
    for eid in 0..snapshot.edge_count() {
        let u = snapshot.edge_u[eid] as usize;
        let v = snapshot.edge_v[eid] as usize;
        phases.push(phi[u] - phi[v]);
    }
    phases
}

/// 規範變換（票面連結級規格）：`A_e -> A_e + lambda_v - lambda_u`。
///
/// 對應 `U_e -> exp(i(lambda_v - lambda_u)) U_e`。
/// 注意 Gate G3 採 stage0a 慣例（`A = phi_u - phi_v` 配 `G = diag(e^{i phi})`），
/// 本函式與該慣例只差 `lambda -> -phi`，屬同一規範軌道。
pub fn gauge_transform_phases(
    snapshot: &DecMeshSnapshot,
    phases: &[f64],
    lambda: &[f64],
) -> Result<Vec<f64>, FieldsError> {
    let n_v = snapshot.vertex_count();
    if lambda.len() != n_v {
        return Err(FieldsError::GaugeCountMismatch {
            expected: n_v,
            actual: lambda.len(),
        });
    }
    for (vertex, &angle) in lambda.iter().enumerate() {
        if !angle.is_finite() {
            return Err(FieldsError::NonFiniteGaugeAngle { vertex });
        }
    }
    let n_e = snapshot.edge_count();
    if phases.len() != n_e {
        return Err(FieldsError::PhaseCountMismatch {
            expected: n_e,
            actual: phases.len(),
        });
    }
    let mut out = Vec::with_capacity(n_e);
    for eid in 0..n_e {
        let u = snapshot.edge_u[eid] as usize;
        let v = snapshot.edge_v[eid] as usize;
        let transformed = phases[eid] + lambda[v] - lambda[u];
        if !transformed.is_finite() {
            return Err(FieldsError::NonFinitePhase { edge: eid });
        }
        out.push(transformed);
    }
    Ok(out)
}

/// 運算子級規範共軛 `G H G†`，`G = diag(exp(i phi_v))`（stage0a 慣例）。
pub fn site_gauge_conjugate(h: &[Complex], vertex_count: usize, phi: &[f64]) -> Vec<Complex> {
    let n = 4 * vertex_count;
    debug_assert_eq!(h.len(), n * n);
    let g: Vec<Complex> = phi.iter().map(|&angle| u1_link(angle)).collect();
    let mut out = vec![cpx(0.0, 0.0); n * n];
    for u in 0..vertex_count {
        for v in 0..vertex_count {
            let factor = cmul(g[u], cconj(g[v]));
            for i in 0..4 {
                for j in 0..4 {
                    let src = h[(4 * u + i) * n + (4 * v + j)];
                    out[(4 * u + i) * n + (4 * v + j)] = cmul(factor, src);
                }
            }
        }
    }
    out
}

/// 精確 U(1) 協變檢定（stage0a:719-747）：純規範 `A_uv = phi_u - phi_v` 下
/// `max |H[U^g] - G H[1] G†|` 與 `max |H[U^g]|`，`G = diag(e^{i phi_u})`。
pub fn gauge_covariance_error(
    snapshot: &DecMeshSnapshot,
    phi: &[f64],
) -> Result<(f64, f64), FieldsError> {
    let n_v = snapshot.vertex_count();
    if phi.len() != n_v {
        return Err(FieldsError::GaugeCountMismatch {
            expected: n_v,
            actual: phi.len(),
        });
    }
    for (vertex, &angle) in phi.iter().enumerate() {
        if !angle.is_finite() {
            return Err(FieldsError::NonFiniteGaugeAngle { vertex });
        }
    }
    let n = 4 * n_v;
    let mut phases = Vec::with_capacity(snapshot.edge_count());
    for eid in 0..snapshot.edge_count() {
        let u = snapshot.edge_u[eid] as usize;
        let v = snapshot.edge_v[eid] as usize;
        phases.push(phi[u] - phi[v]);
    }
    let h_free = assemble_wilson_dirac(snapshot, None)?;
    let h_gauge = assemble_wilson_dirac(snapshot, Some(&phases))?;
    let h_conj = site_gauge_conjugate(&h_free, n_v, phi);

    let mut max_err = 0.0_f64;
    let mut max_abs = 0.0_f64;
    for row in 0..n {
        for col in 0..n {
            let lhs = h_gauge[row * n + col];
            let rhs = h_conj[row * n + col];
            let err = ((lhs[0] - rhs[0]).powi(2) + (lhs[1] - rhs[1]).powi(2)).sqrt();
            if err > max_err {
                max_err = err;
            }
            let abs = lhs[0].hypot(lhs[1]);
            if abs > max_abs {
                max_abs = abs;
            }
        }
    }
    Ok((max_err, max_abs))
}

/// 以母倉 stage0a 的固定種子產生 gauge 參數後執行協變檢定（G3 便捷入口）。
pub fn gauge_covariance_error_seeded(
    snapshot: &DecMeshSnapshot,
    seed: u64,
) -> Result<(f64, f64), FieldsError> {
    let phi = generate_gauge_angles(snapshot.vertex_count(), seed);
    gauge_covariance_error(snapshot, &phi)
}
