//! v0.8-W1：兩圈 SM + 實純量單態 `sigma` + 右手中微子 `N_R` 的 10 耦合 `beta` 函數。
//!
//! 正規化：`d c / d t = beta^(1)/(16 pi^2) + beta^(2)/(16 pi^2)^2`，`t = ln(mu/GeV)`。
//! 本檔的 `*_one_loop` / `*_two_loop` 回傳未乘迴圈因子的係數；
//! `beta_sm` / `delta_beta_singlet` / `beta_total` 回傳實際導數。
//!
//! 純 SM 兩圈係數逐字取自 Buttazzo et al., arXiv:1307.3536, App. A
//! （含 y_b、y_tau 在規範耦合、y_t、lambda 兩圈中的所有項；`lambda` 的
//! `d lambda / d ln mu^2` 係數已依 `d/dt = 2 d/d ln mu^2` 換算成
//! `1/(16 pi^2)` 慣例，例如 `-156 lambda^3 -> -312 lambda^3`）。
//! 單態純標量 1/2 圈與 `lambda_hs` 規範/湯川 2 圈係數逐字取自 W1 規格 §二。
//! `N_R` 部門實作規格 §二.2 列出的 1 圈項與 `Delta beta_{y_f}^{(2),sigma}=y_f lambda_hs^2`；
//! 未列出的 `N_R` 兩圈純湯川/規範項未實作（`y_nu <= 0.7` 時為高階小修正，已在報告註明）。

use super::Couplings;
use std::f64::consts::PI;

/// 純 SM 一圈 `beta` 係數（未乘 `1/(16 pi^2)`）。
pub fn beta_sm_one_loop(c: &Couplings) -> Couplings {
    let (g1, g2, g3, yt, yb, ytau, lam_h) = (c.g1, c.g2, c.g3, c.yt, c.yb, c.ytau, c.lam_h);
    let (g1sq, g2sq, g3sq) = (g1 * g1, g2 * g2, g3 * g3);
    let (yt2, yb2, ytau2) = (yt * yt, yb * yb, ytau * ytau);
    let lam_h2 = lam_h * lam_h;
    Couplings {
        g1: g1 * g1sq * (41.0 / 10.0),
        g2: g2 * g2sq * (-19.0 / 6.0),
        g3: g3 * g3sq * (-7.0),
        yt: yt * (4.5 * yt2 + 1.5 * yb2 + ytau2 - 8.0 * g3sq - 2.25 * g2sq - 0.85 * g1sq),
        yb: yb * (1.5 * yt2 + 4.5 * yb2 + ytau2 - 8.0 * g3sq - 2.25 * g2sq - 0.25 * g1sq),
        ytau: ytau * (3.0 * yt2 + 3.0 * yb2 + 2.5 * ytau2 - 2.25 * g2sq - 2.25 * g1sq),
        ynu: 0.0,
        lam_h: 24.0 * lam_h2
            + lam_h * (12.0 * yt2 + 12.0 * yb2 + 4.0 * ytau2 - 9.0 * g2sq - 1.8 * g1sq)
            - 6.0 * yt2 * yt2
            - 6.0 * yb2 * yb2
            - 2.0 * ytau2 * ytau2
            + 1.125 * g2sq * g2sq
            + 0.135 * g1sq * g1sq
            + 0.45 * g1sq * g2sq,
        lam_hs: 0.0,
        lam_s: 0.0,
    }
}

/// 純 SM 兩圈 `beta` 係數（未乘 `1/(16 pi^2)^2`）。
pub fn beta_sm_two_loop(c: &Couplings) -> Couplings {
    let (g1, g2, g3, yt, yb, ytau, l) = (c.g1, c.g2, c.g3, c.yt, c.yb, c.ytau, c.lam_h);
    let (g1sq, g2sq, g3sq) = (g1 * g1, g2 * g2, g3 * g3);
    let (yt2, yb2, ytau2) = (yt * yt, yb * yb, ytau * ytau);
    let l2 = l * l;
    let g1_4 = g1sq * g1sq;
    let g2_4 = g2sq * g2sq;
    let g3_4 = g3sq * g3sq;
    let yt4 = yt2 * yt2;
    let yb4 = yb2 * yb2;
    let ytau4 = ytau2 * ytau2;

    let b_g1 = g1sq
        * (44.0 / 5.0 * g3sq + 27.0 / 10.0 * g2sq + 199.0 / 50.0 * g1sq
            - 17.0 / 10.0 * yt2
            - 0.5 * yb2
            - 1.5 * ytau2);
    let b_g2 = g2sq
        * (12.0 * g3sq + 35.0 / 6.0 * g2sq + 9.0 / 10.0 * g1sq
            - 1.5 * yt2
            - 1.5 * yb2
            - 0.5 * ytau2);
    let b_g3 = g3sq * (-26.0 * g3sq + 4.5 * g2sq + 11.0 / 10.0 * g1sq - 2.0 * yt2 - 2.0 * yb2);

    let b_yt = yt2
        * (-12.0 * yt2 - 2.75 * yb2 - 2.25 * ytau2 - 12.0 * l
            + 36.0 * g3sq
            + 225.0 / 16.0 * g2sq
            + 393.0 / 80.0 * g1sq)
        + yb2 * (-0.25 * yb2 + 1.25 * ytau2 + 4.0 * g3sq + 99.0 / 16.0 * g2sq + 7.0 / 80.0 * g1sq)
        + ytau2 * (-2.25 * ytau2 + 15.0 / 8.0 * g2sq + 15.0 / 8.0 * g1sq)
        + 6.0 * l2
        - 108.0 * g3_4
        - 23.0 / 4.0 * g2_4
        + 1187.0 / 600.0 * g1_4
        + 9.0 * g3sq * g2sq
        + 19.0 / 15.0 * g3sq * g1sq
        - 9.0 / 20.0 * g2sq * g1sq;

    let b_yb = yt2
        * (-0.25 * yt2 - 2.75 * yb2
            + 1.25 * ytau2
            + 4.0 * g3sq
            + 99.0 / 16.0 * g2sq
            + 91.0 / 80.0 * g1sq)
        + yb2
            * (-12.0 * yb2 - 2.25 * ytau2 - 12.0 * l
                + 36.0 * g3sq
                + 225.0 / 16.0 * g2sq
                + 237.0 / 80.0 * g1sq)
        + ytau2 * (-2.25 * ytau2 + 15.0 / 8.0 * g2sq + 15.0 / 8.0 * g1sq)
        + 6.0 * l2
        - 108.0 * g3_4
        - 23.0 / 4.0 * g2_4
        - 127.0 / 600.0 * g1_4
        + 9.0 * g3sq * g2sq
        + 31.0 / 15.0 * g3sq * g1sq
        - 27.0 / 20.0 * g2sq * g1sq;

    let b_ytau = 6.0 * l2 - 23.0 / 4.0 * g2_4
        + 1371.0 / 200.0 * g1_4
        + 27.0 / 20.0 * g2sq * g1sq
        + yt2
            * (-27.0 / 4.0 * yt2 + 1.5 * yb2 - 27.0 / 4.0 * ytau2
                + 20.0 * g3sq
                + 45.0 / 8.0 * g2sq
                + 17.0 / 8.0 * g1sq)
        + yb2
            * (-27.0 / 4.0 * yb2 - 27.0 / 4.0 * ytau2
                + 20.0 * g3sq
                + 45.0 / 8.0 * g2sq
                + 5.0 / 8.0 * g1sq)
        + ytau2 * (-3.0 * ytau2 - 12.0 * l + 165.0 / 16.0 * g2sq + 537.0 / 80.0 * g1sq);

    let b_lam = l2
        * (-312.0 * l - 144.0 * yt2 - 144.0 * yb2 - 48.0 * ytau2
            + 108.0 * g2sq
            + 108.0 / 5.0 * g1sq)
        + l * yt2 * (-3.0 * yt2 - 42.0 * yb2 + 80.0 * g3sq + 45.0 / 2.0 * g2sq + 17.0 / 2.0 * g1sq)
        + l * yb2 * (-3.0 * yb2 + 80.0 * g3sq + 45.0 / 2.0 * g2sq + 5.0 / 2.0 * g1sq)
        + l * ytau2 * (-ytau2 + 15.0 / 2.0 * g2sq + 15.0 / 2.0 * g1sq)
        + l * (-73.0 / 8.0 * g2_4 + 1887.0 / 200.0 * g1_4 + 117.0 / 20.0 * g2sq * g1sq)
        + yt4 * (30.0 * yt2 - 6.0 * yb2 - 32.0 * g3sq - 8.0 / 5.0 * g1sq)
        + yt2 * (-9.0 / 4.0 * g2_4 - 171.0 / 100.0 * g1_4 + 63.0 / 10.0 * g2sq * g1sq)
        + yb4 * (-6.0 * yt2 + 30.0 * yb2 - 32.0 * g3sq + 4.0 / 5.0 * g1sq)
        + yb2 * (-9.0 / 4.0 * g2_4 + 9.0 / 20.0 * g1_4 + 27.0 / 10.0 * g2sq * g1sq)
        + ytau4 * (10.0 * ytau2 - 12.0 / 5.0 * g1sq)
        + ytau2 * (-3.0 / 4.0 * g2_4 - 9.0 / 4.0 * g1_4 + 33.0 / 10.0 * g2sq * g1sq)
        + 305.0 / 16.0 * g2_4 * g2sq
        - 3411.0 / 2000.0 * g1_4 * g1sq
        - 289.0 / 80.0 * g2_4 * g1sq
        - 1677.0 / 400.0 * g2sq * g1_4;

    Couplings {
        g1: g1 * b_g1,
        g2: g2 * b_g2,
        g3: g3 * b_g3,
        yt: yt * b_yt,
        yb: yb * b_yb,
        ytau: ytau * b_ytau,
        ynu: 0.0,
        lam_h: b_lam,
        lam_hs: 0.0,
        lam_s: 0.0,
    }
}

/// `sigma + N_R` 擴充的一圈 `beta` 係數（不含純 SM 部分）。
pub fn delta_beta_singlet_one_loop(c: &Couplings) -> Couplings {
    let (g1, g2, yt, yb, ytau, ynu, lam_h, lam_hs, lam_s) = (
        c.g1, c.g2, c.yt, c.yb, c.ytau, c.ynu, c.lam_h, c.lam_hs, c.lam_s,
    );
    let (g1sq, g2sq) = (g1 * g1, g2 * g2);
    let (yt2, yb2, ytau2, ynu2) = (yt * yt, yb * yb, ytau * ytau, ynu * ynu);
    let ty = 3.0 * yt2 + 3.0 * yb2 + ytau2 + ynu2;
    let lam_hs2 = lam_hs * lam_hs;
    Couplings {
        g1: 0.0,
        g2: 0.0,
        g3: 0.0,
        yt: yt * ynu2,
        yb: yb * ynu2,
        ytau: -0.5 * ytau * ynu2,
        ynu: ynu
            * (2.5 * ynu2 + 3.0 * yt2 + 3.0 * yb2 + 0.5 * ytau2
                - 9.0 / 20.0 * g1sq
                - 9.0 / 4.0 * g2sq),
        lam_h: 2.0 * lam_hs2 + 4.0 * lam_h * ynu2 - 2.0 * ynu2 * ynu2,
        lam_hs: lam_hs * (12.0 * lam_h + 6.0 * lam_s + 8.0 * lam_hs)
            + lam_hs * (2.0 * ty - 9.0 / 10.0 * g1sq - 9.0 / 2.0 * g2sq),
        lam_s: 18.0 * lam_s * lam_s + 8.0 * lam_hs2,
    }
}

// Lean4-Anchor: E8Simulator.HiggsSinglet.o5_two_loop_beta_and_unitarity_identities
/// `sigma + N_R` 擴充的兩圈 `beta` 係數（不含純 SM 部分）。
pub fn delta_beta_singlet_two_loop(c: &Couplings) -> Couplings {
    let (g1, g2, g3, yt, yb, ytau, ynu, lam_h, lam_hs, lam_s) = (
        c.g1, c.g2, c.g3, c.yt, c.yb, c.ytau, c.ynu, c.lam_h, c.lam_hs, c.lam_s,
    );
    let (g1sq, g2sq, g3sq) = (g1 * g1, g2 * g2, g3 * g3);
    let (yt2, yb2, ytau2, ynu2) = (yt * yt, yb * yb, ytau * ytau, ynu * ynu);
    let ty = 3.0 * yt2 + 3.0 * yb2 + ytau2 + ynu2;
    let s4 = 27.0 * yt2 * yt2
        + 27.0 * yb2 * yb2
        + 9.0 * ytau2 * ytau2
        + 9.0 * ynu2 * ynu2
        + 42.0 * yt2 * yb2
        + 14.0 * ytau2 * ynu2;
    let lam_hs2 = lam_hs * lam_hs;
    let lam_hs3 = lam_hs2 * lam_hs;
    let g_y = 1671.0 / 400.0 * g1sq * g1sq + 9.0 / 8.0 * g1sq * g2sq - 145.0 / 16.0 * g2sq * g2sq
        + (17.0 / 4.0 * g1sq + 45.0 / 4.0 * g2sq + 40.0 * g3sq) * yt2
        + (5.0 / 4.0 * g1sq + 45.0 / 4.0 * g2sq + 40.0 * g3sq) * yb2
        + (15.0 / 4.0 * g1sq + 15.0 / 4.0 * g2sq) * ytau2
        + (3.0 / 4.0 * g1sq + 15.0 / 4.0 * g2sq) * ynu2
        - 0.5 * s4
        + lam_h * (72.0 / 5.0 * g1sq + 72.0 * g2sq - 24.0 * ty)
        + lam_hs * (3.0 / 5.0 * g1sq + 3.0 * g2sq - 4.0 * ty);
    Couplings {
        g1: 0.0,
        g2: 0.0,
        g3: 0.0,
        yt: yt * lam_hs2,
        yb: yb * lam_hs2,
        ytau: ytau * lam_hs2,
        ynu: ynu * lam_hs2,
        lam_h: -20.0 * lam_h * lam_hs2 - 16.0 * lam_hs3,
        lam_hs: -60.0 * lam_h * lam_h * lam_hs
            - 30.0 * lam_s * lam_s * lam_hs
            - 144.0 * lam_h * lam_hs2
            - 72.0 * lam_s * lam_hs2
            - 42.0 * lam_hs3
            + lam_hs * g_y,
        lam_s: -204.0 * lam_s * lam_s * lam_s - 80.0 * lam_s * lam_hs2 - 64.0 * lam_hs3,
    }
}

fn combine_coeff(one: &Couplings, two: &Couplings) -> Couplings {
    let k = 1.0 / (16.0 * PI * PI);
    let k2 = k * k;
    let mut out = Couplings::default();
    let fields = [
        (one.g1, two.g1),
        (one.g2, two.g2),
        (one.g3, two.g3),
        (one.yt, two.yt),
        (one.yb, two.yb),
        (one.ytau, two.ytau),
        (one.ynu, two.ynu),
        (one.lam_h, two.lam_h),
        (one.lam_hs, two.lam_hs),
        (one.lam_s, two.lam_s),
    ];
    let vals = fields.map(|(a, b)| a * k + b * k2);
    out.g1 = vals[0];
    out.g2 = vals[1];
    out.g3 = vals[2];
    out.yt = vals[3];
    out.yb = vals[4];
    out.ytau = vals[5];
    out.ynu = vals[6];
    out.lam_h = vals[7];
    out.lam_hs = vals[8];
    out.lam_s = vals[9];
    out
}

/// 純 SM 實際導數 `d c / dt`（一圈 + 兩圈）。
pub fn beta_sm(c: &Couplings) -> Couplings {
    combine_coeff(&beta_sm_one_loop(c), &beta_sm_two_loop(c))
}

/// `sigma + N_R` 擴充實際導數 `d c / dt`。
pub fn delta_beta_singlet(c: &Couplings) -> Couplings {
    combine_coeff(
        &delta_beta_singlet_one_loop(c),
        &delta_beta_singlet_two_loop(c),
    )
}

/// 全 10 耦合實際導數 `d c / dt` = 純 SM + `sigma + N_R`。
pub fn beta_total(c: &Couplings) -> Couplings {
    let sm = beta_sm(c);
    let ds = delta_beta_singlet(c);
    sm.add_scaled(&ds, 1.0)
}

/// 兩圈希格斯場反常維度的單態純量貢獻係數：`gamma_H^(2),sigma = lambda_hs^2`
/// （乘上 `1/(16 pi^2)^2`；O(5) 極限下為 `lambda^2`）。
pub fn gamma_h_two_loop_singlet(lam_hs: f64) -> f64 {
    lam_hs * lam_hs
}
