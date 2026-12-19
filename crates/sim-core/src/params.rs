//! 理論幾何旋鈕與評測背景參數定義。

use crate::traits::GeomError;

/// SmoothGaussian 安全護欄（杜絕 D6->H3 切投 rho ~ w_cut^3 引發 64x 頂點數與 O(N^3) 爆炸）
pub const SMOOTH_GAUSSIAN_MAX_SIGMA: f64 = 0.30;
pub const SMOOTH_GAUSSIAN_MAX_WCUT: f64 = 1.25;

/// 視窗權重形態（DEC 同步加權契約：star0'(u) = W_u * star0(u), star1'(uv) = sqrt(W_u * W_v) * star1(uv)）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum WindowKind {
    /// 剛性球形階躍視窗 Theta(w0 - r_perp)
    HardStep = 0,
    /// 緊支撐平滑窗 W(r_perp) = cos^2(pi * r_perp / (2 * w0))，截斷鎖死 w0（0% 頂點膨脹，傅立葉尾 k^-4）
    SmoothCos2 = 1,
    /// 緊支撐 C^3 平滑窗 W(r_perp) = cos^4(pi * r_perp / (2 * w0))，截斷鎖死 w0（0% 頂點膨脹，傅立葉尾 k^-6）
    SmoothCos4 = 2,
    /// 高斯波函數視窗 W(r_perp) = exp(-r_perp^2 / (2 * sigma_w^2))；
    /// 強制受限於 sigma_w <= 0.30 且有效截斷 w_cut <= 1.25 護欄。
    SmoothGaussian = 3,
}

/// 嚴格過定幾何旋鈕向量（候選物理理論本身之旋鈕，維持 N_geom = 3..6 維）
///
/// # Examples
///
/// ```
/// use sim_core::params::GeomKnobVector;
/// let knobs = GeomKnobVector::canonical_hard(7.5);
/// assert_eq!(knobs.r_par_cut, 7.5);
/// assert!(knobs.effective_perp_cutoff().is_ok());
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeomKnobVector {
    /// 視窗特徵半徑 w0（HardStep/SmoothCos2/SmoothCos4 模式下即嚴格截斷半徑）
    pub w0: f64,
    /// 平滑波函數寬度 sigma_w（僅 SmoothGaussian 使用；其餘模式為 0.0）
    pub sigma_w: f64,
    /// 內空間背景勢曲率 kappa_perp（用於 C-1 / C-2 諧振塔）
    pub kappa_perp: f64,
    /// 視窗類型
    pub window_kind: WindowKind,
    /// 離散時間鏈間距（預設 A_TAU_STAR_D6）
    pub a_tau: f64,
    /// 平行空間截斷半徑（點雲生成窗口大小）
    pub r_par_cut: f64,
}

impl GeomKnobVector {
    /// 正典 Paper 2 / 5 / 6 剛性基準參數（供回歸鎖測試使用）
    pub const fn canonical_hard(r_par_cut: f64) -> Self {
        Self {
            w0: crate::constants::ssot_papers::CANONICAL_W0,
            sigma_w: 0.0,
            kappa_perp: 0.0,
            window_kind: WindowKind::HardStep,
            a_tau: crate::constants::ssot_papers::A_TAU_STAR_D6,
            r_par_cut,
        }
    }

    /// 取得有效內空間截斷半徑（SmoothCos2/Cos4 嚴格鎖死 w0 零膨脹；SmoothGaussian 強制套用安全護欄）
    pub fn effective_perp_cutoff(&self) -> Result<f64, GeomError> {
        if !(self.w0 > 0.0 && self.w0.is_finite()) {
            return Err(GeomError::WindowCutoffExceeded);
        }
        match self.window_kind {
            WindowKind::HardStep | WindowKind::SmoothCos2 | WindowKind::SmoothCos4 => Ok(self.w0),
            WindowKind::SmoothGaussian => {
                if !(self.sigma_w > 0.0
                    && self.sigma_w.is_finite()
                    && self.sigma_w <= SMOOTH_GAUSSIAN_MAX_SIGMA)
                {
                    return Err(GeomError::WindowCutoffExceeded);
                }
                let w_cut = self.w0.max(4.0 * self.sigma_w);
                if w_cut > SMOOTH_GAUSSIAN_MAX_WCUT {
                    return Err(GeomError::WindowCutoffExceeded);
                }
                Ok(w_cut)
            }
        }
    }
}

/// 零歧義空間度規背景（徹底消除 scale_s 與 metric 雙重縮放打架風險）
///
/// # 尺度口徑（E8SIM-3 黃金鎖；零行為變動的防呆註記）
///
/// - `Conformal { scale_s: s }` 沿用歷史的**主動縮放**口徑：
///   `coords_C = s * coords_proper`、`star0_C = s^3 * star0_proper`，
///   以維持 `E8SIM-3` 黃金鎖逐位元不動。
/// - `Diagonal` 與 `General` 輸出於**標準物理單位**
///   （`rho_phys = V / sum(star0) ≈ 1.0`），並於 `S = s I_3` 滿足精確換算律
///   `star0_D = star0_C / s^3`、`star1_D = star1_C / s`、`star2_D = star2_C * s`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricBackground {
    /// 標準平直歐氏背景 g = I_3
    Flat,
    /// 共形縮放 g_{ij} = s^2 delta_{ij}（Paper 6 G0-1 s = phi^k 與 Exp 1 視界 s = 4.0）
    Conformal { scale_s: f64 },
    /// 對角各向異性拉伸（Paper 6 G0-2 (phi^k1, phi^k2, phi^k3)）
    Diagonal { stretches: [f64; 3] },
    /// 一般對稱正定度規張量 g_{ij}
    General([[f64; 3]; 3]),
}

/// 幾何建構之評測背景上下文（非理論自由旋鈕，用於 G0-1 Pisot 等變鎖與 ln(phi)-DSI 相子掃描）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvalContext {
    /// 內空間相子偏移 c_perp in R^3（Paper 6 DSI 週期掃描預設 M_ph = 32 組偏移）
    pub c_perp: [f64; 3],
    /// 零歧義度規背景
    pub background: MetricBackground,
}

impl EvalContext {
    pub const fn canonical() -> Self {
        Self {
            c_perp: [0.0, 0.0, 0.0],
            background: MetricBackground::Flat,
        }
    }

    pub const fn conformal(scale_s: f64, c_perp: [f64; 3]) -> Self {
        Self {
            c_perp,
            background: MetricBackground::Conformal { scale_s },
        }
    }

    pub const fn diagonal(stretches: [f64; 3], c_perp: [f64; 3]) -> Self {
        Self {
            c_perp,
            background: MetricBackground::Diagonal { stretches },
        }
    }
}

impl Default for EvalContext {
    fn default() -> Self {
        Self::canonical()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        EvalContext, GeomKnobVector, MetricBackground, WindowKind, SMOOTH_GAUSSIAN_MAX_SIGMA,
        SMOOTH_GAUSSIAN_MAX_WCUT,
    };
    use crate::traits::GeomError;

    #[test]
    fn window_kind_discriminants_are_stable() {
        assert_eq!(WindowKind::HardStep as u8, 0);
        assert_eq!(WindowKind::SmoothCos2 as u8, 1);
        assert_eq!(WindowKind::SmoothCos4 as u8, 2);
        assert_eq!(WindowKind::SmoothGaussian as u8, 3);
    }

    #[test]
    fn tight_support_windows_lock_the_cutoff_to_w0() {
        for kind in [WindowKind::SmoothCos2, WindowKind::SmoothCos4] {
            let knobs = GeomKnobVector {
                window_kind: kind,
                ..GeomKnobVector::canonical_hard(4.0)
            };
            assert_eq!(knobs.effective_perp_cutoff(), Ok(0.80));
        }
    }

    #[test]
    fn smooth_gaussian_returns_effective_cutoff_within_guardrail() {
        let knobs = GeomKnobVector {
            w0: 0.80,
            sigma_w: 0.25,
            window_kind: WindowKind::SmoothGaussian,
            ..GeomKnobVector::canonical_hard(4.0)
        };
        assert_eq!(knobs.effective_perp_cutoff(), Ok(1.0));
    }

    #[test]
    fn smooth_gaussian_rejects_sigma_above_guardrail() {
        assert_eq!(SMOOTH_GAUSSIAN_MAX_SIGMA, 0.30);
        let knobs = GeomKnobVector {
            sigma_w: 0.50,
            window_kind: WindowKind::SmoothGaussian,
            ..GeomKnobVector::canonical_hard(4.0)
        };
        assert_eq!(
            knobs.effective_perp_cutoff(),
            Err(GeomError::WindowCutoffExceeded)
        );
    }

    #[test]
    fn smooth_gaussian_rejects_effective_cutoff_above_max_wcut() {
        assert_eq!(SMOOTH_GAUSSIAN_MAX_WCUT, 1.25);
        let knobs = GeomKnobVector {
            w0: 1.30,
            sigma_w: 0.10,
            window_kind: WindowKind::SmoothGaussian,
            ..GeomKnobVector::canonical_hard(4.0)
        };
        assert_eq!(
            knobs.effective_perp_cutoff(),
            Err(GeomError::WindowCutoffExceeded)
        );
    }

    #[test]
    fn degenerate_window_widths_are_rejected() {
        let nan_w0 = GeomKnobVector {
            w0: f64::NAN,
            ..GeomKnobVector::canonical_hard(4.0)
        };
        assert_eq!(
            nan_w0.effective_perp_cutoff(),
            Err(GeomError::WindowCutoffExceeded)
        );

        let non_positive_w0 = GeomKnobVector {
            w0: 0.0,
            ..GeomKnobVector::canonical_hard(4.0)
        };
        assert_eq!(
            non_positive_w0.effective_perp_cutoff(),
            Err(GeomError::WindowCutoffExceeded)
        );

        let nan_sigma = GeomKnobVector {
            sigma_w: f64::NAN,
            window_kind: WindowKind::SmoothGaussian,
            ..GeomKnobVector::canonical_hard(4.0)
        };
        assert_eq!(
            nan_sigma.effective_perp_cutoff(),
            Err(GeomError::WindowCutoffExceeded)
        );
    }

    #[test]
    fn eval_context_constructors_and_default_are_canonical() {
        let canonical = EvalContext::canonical();
        assert_eq!(EvalContext::default(), canonical);
        assert_eq!(canonical.background, MetricBackground::Flat);
        assert_eq!(canonical.c_perp, [0.0, 0.0, 0.0]);

        let conformal = EvalContext::conformal(1.618_033_988_749_895, [0.1, 0.2, 0.3]);
        assert_eq!(
            conformal.background,
            MetricBackground::Conformal {
                scale_s: 1.618_033_988_749_895
            }
        );
        assert_eq!(conformal.c_perp, [0.1, 0.2, 0.3]);

        let diagonal = EvalContext::diagonal([1.0, 2.0, 3.0], [0.0; 3]);
        assert_eq!(
            diagonal.background,
            MetricBackground::Diagonal {
                stretches: [1.0, 2.0, 3.0]
            }
        );
        assert_eq!(diagonal.c_perp, [0.0; 3]);
    }
}
