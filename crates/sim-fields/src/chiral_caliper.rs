//! E8SIM-12B S4：Caliper 的 2V 手性核心（Z_B 先行；Z_E 見同檔下半）。
//!
//! 規格來源：TA「S4 Caliper 2V」Q1–Q5 終審與 `S4_PREFLIGHT.md`：
//! - 每個 Matsubara 頻率 `A(ω) = A0 + wt·I`（`op.shifted(wt)`），特徵值 `±σ_k`、θ=π/4；
//! - `Z_B`：`ac/as` 拆兩個實場各自組 C（情況 B 的 `M_L/M_R`），H2 通道 `+Σ Fp Re(M2_L+M2_R)_kk`；
//! - `act` 為逐頂點遮罩；`C` 只填 active 列。

use sim_core::traits::{ComplexGemmEngine, ComplexSvdEngine, HermitianEigensolver};

use crate::chiral::{
    cnorm2_local, edge_blocks, electric_kernel, gram_kernel, u_conj_times_times_v, ChiralEdgeTable,
    ChiralHalvedOperator, ChiralSvd,
};
use crate::dirac::{cadd, cmul, cpx, spectral_f_prime, Complex};

/// 逐邊 `(u32, u32)` 與 `a_fwd / a_bwd`（2V 2×2 塊）之幾何摘要已由 `edge_blocks` 提供。
fn masked_perturbation(
    edges: &ChiralEdgeTable,
    field: &[f64],
    n2: usize,
    act: &[bool],
    include_dagger: bool,
) -> Vec<Complex> {
    let mut out = vec![cpx(0.0, 0.0); n2 * n2];
    for (eid, &amp) in field.iter().enumerate() {
        if amp == 0.0 {
            continue;
        }
        let u = edges.edge_u[eid];
        let v = edges.edge_v[eid];
        let (_, blk_uu_f, blk_ul_f, blk_uu_b, blk_ul_b) = edge_blocks(edges, eid);
        for aa in 0..2 {
            for bb in 0..2 {
                let a_fwd = cadd(blk_uu_f[aa][bb], imag_times(blk_ul_f[aa][bb]));
                let a_bwd = cadd(blk_uu_b[aa][bb], imag_times(blk_ul_b[aa][bb]));
                let fwd = cmul(cpx(0.0, amp), a_fwd);
                let bwd = cmul(cpx(0.0, -amp), a_bwd);
                if include_dagger {
                    // C^dag 的 (v,u) 塊 = conj(C 的 (u,v) 塊)、(u,v) 塊 = conj(C 的 (v,u) 塊)。
                    if act[v] {
                        out[(2 * v + bb) * n2 + (2 * u + aa)] = cpx(fwd[0], -fwd[1]);
                    }
                    if act[u] {
                        out[(2 * u + bb) * n2 + (2 * v + aa)] = cpx(bwd[0], -bwd[1]);
                    }
                } else {
                    if act[u] {
                        out[(2 * u + aa) * n2 + (2 * v + bb)] = fwd;
                    }
                    if act[v] {
                        out[(2 * v + aa) * n2 + (2 * u + bb)] = bwd;
                    }
                }
            }
        }
    }
    out
}

/// H1 型（Duhamel 二階）四扇區和：`2Σ_{k,l}[g|B++|² + h|B+-|²]`，
/// 其中 `B++ = (M_L + M_R)/2`、`B+- = (M_L - M_R)/2`（row-major `[k*n2+l]` 讀）。
// Lean4-Anchor: E8Simulator.ChiralHalving.caliper_gamma4_diag_and_beta_offdiag
pub(crate) fn chiral_h1_term_masked(
    decomp: &ChiralSvd,
    m_l: &[Complex],
    m_r: &[Complex],
    lambda: f64,
) -> f64 {
    let n2 = decomp.singular_values.len();
    let fp: Vec<f64> = decomp
        .singular_values
        .iter()
        .map(|&s| spectral_f_prime(s, lambda))
        .collect();
    let inv = 1.0 / (lambda * lambda);
    let mut t = 0.0_f64;
    for k in 0..n2 {
        let sk = decomp.singular_values[k];
        for l in 0..n2 {
            let sl = decomp.singular_values[l];
            let ml = m_l[k * n2 + l];
            let mr = m_r[k * n2 + l];
            let bpp = cpx(0.5 * (ml[0] + mr[0]), 0.5 * (ml[1] + mr[1]));
            let bpm = cpx(0.5 * (ml[0] - mr[0]), 0.5 * (ml[1] - mr[1]));
            let g = gram_kernel(sk, sl, fp[k], fp[l], lambda);
            let h = electric_kernel(sk, sl, fp[k], fp[l], inv);
            t += 2.0 * (g * cnorm2_local(bpp) + h * cnorm2_local(bpm));
        }
    }
    t
}

/// H2 型（對角）和：`+Σ_k Fp(σ_k) Re((M2_L + M2_R)_kk)`。
pub(crate) fn chiral_h2_term_masked(
    decomp: &ChiralSvd,
    m_l: &[Complex],
    m_r: &[Complex],
    lambda: f64,
) -> f64 {
    let n2 = decomp.singular_values.len();
    let mut acc = 0.0_f64;
    for k in 0..n2 {
        let diag = m_l[k * n2 + k][0] + m_r[k * n2 + k][0];
        acc += spectral_f_prime(decomp.singular_values[k], lambda) * diag;
    }
    acc
}

fn imag_times(z: Complex) -> Complex {
    cpx(-z[1], z[0])
}

/// 4V `packed_duhamel_terms` 的 2V 對應（單一複數場 `a = ac + i·as`）。
///
/// `t1`（diagonal H2）用 `|a|²`；`t2`（H1）拆成 `ac` 與 `as` 兩個實場後相加（TA Q1 雷 #1）。
pub(crate) fn chiral_packed_duhamel(
    op: &ChiralHalvedOperator,
    decomp: &ChiralSvd,
    act: &[bool],
    ac: &[f64],
    as_: &[f64],
    lambda: f64,
    gemm: &dyn ComplexGemmEngine,
) -> Result<f64, crate::FieldsError> {
    let edges = op.edges();
    let n2 = decomp.singular_values.len();
    // H1: 兩次實場。
    let mut h1 = 0.0_f64;
    for field in [ac, as_] {
        if field.iter().all(|&x| x == 0.0) {
            continue;
        }
        let c = masked_perturbation(edges, field, n2, act, false);
        let cd = masked_perturbation(edges, field, n2, act, true);
        let m_l = u_conj_times_times_v(&decomp.u, &c, &decomp.v, n2, gemm)?;
        let m_r = u_conj_times_times_v(&decomp.v, &cd, &decomp.u, n2, gemm)?;
        h1 += chiral_h1_term_masked(decomp, &m_l, &m_r, lambda);
    }
    // H2: |a|² 實場（負號已在係數裡，見 `masked_perturbation_squared`）。
    let mut a2 = vec![0.0_f64; ac.len()];
    for (slot, (&c, &s)) in a2.iter_mut().zip(ac.iter().zip(as_.iter())) {
        *slot = c * c + s * s;
    }
    let c2 = masked_perturbation_squared(edges, &a2, n2, act, false);
    let c2d = masked_perturbation_squared(edges, &a2, n2, act, true);
    let m2_l = u_conj_times_times_v(&decomp.u, &c2, &decomp.v, n2, gemm)?;
    let m2_r = u_conj_times_times_v(&decomp.v, &c2d, &decomp.u, n2, gemm)?;
    let h2 = chiral_h2_term_masked(decomp, &m2_l, &m2_r, lambda);
    Ok(h1 + h2)
}

/// H2 通道的塊：係數 `-|a|²`（負號已含），其餘與 `masked_perturbation` 相同。
fn masked_perturbation_squared(
    edges: &ChiralEdgeTable,
    field: &[f64],
    n2: usize,
    act: &[bool],
    include_dagger: bool,
) -> Vec<Complex> {
    let mut out = vec![cpx(0.0, 0.0); n2 * n2];
    for (eid, &amp) in field.iter().enumerate() {
        if amp == 0.0 {
            continue;
        }
        let u = edges.edge_u[eid];
        let v = edges.edge_v[eid];
        let (_, blk_uu_f, blk_ul_f, blk_uu_b, blk_ul_b) = edge_blocks(edges, eid);
        for aa in 0..2 {
            for bb in 0..2 {
                let a_fwd = cadd(blk_uu_f[aa][bb], imag_times(blk_ul_f[aa][bb]));
                let a_bwd = cadd(blk_uu_b[aa][bb], imag_times(blk_ul_b[aa][bb]));
                let fwd = cmul(cpx(-amp, 0.0), a_fwd);
                let bwd = cmul(cpx(-amp, 0.0), a_bwd);
                if include_dagger {
                    if act[v] {
                        out[(2 * v + bb) * n2 + (2 * u + aa)] = cpx(fwd[0], -fwd[1]);
                    }
                    if act[u] {
                        out[(2 * u + bb) * n2 + (2 * v + aa)] = cpx(bwd[0], -bwd[1]);
                    }
                } else {
                    if act[u] {
                        out[(2 * u + aa) * n2 + (2 * v + bb)] = fwd;
                    }
                    if act[v] {
                        out[(2 * v + aa) * n2 + (2 * u + bb)] = bwd;
                    }
                }
            }
        }
    }
    out
}

/// 單一 Matsubara 頻率的 `Z_B` integrand（不含外層 `2·dw` 累加）：
/// `darg · (0.5(T1+T2) − 0.5(B1+B2)) / nb`。
#[allow(clippy::too_many_arguments)]
pub(crate) fn chiral_zb_integrand(
    op: &ChiralHalvedOperator,
    decomp: &ChiralSvd,
    st: f64,
    lambda: f64,
    nb: f64,
    act: &[bool],
    ac1: &[f64],
    as1: &[f64],
    ac2: &[f64],
    as2: &[f64],
    bg1: &[f64],
    bg2: &[f64],
    solver: &dyn HermitianEigensolver,
    gemm: &dyn ComplexGemmEngine,
    svd: &dyn ComplexSvdEngine,
) -> Result<f64, crate::FieldsError> {
    let _ = (solver, svd);
    let zeros = vec![0.0_f64; ac1.len()];
    let t1 = chiral_packed_duhamel(op, decomp, act, ac1, as1, lambda, gemm)?;
    let t2 = chiral_packed_duhamel(op, decomp, act, ac2, as2, lambda, gemm)?;
    let b1 = chiral_packed_duhamel(op, decomp, act, bg1, &zeros, lambda, gemm)?;
    let b2 = chiral_packed_duhamel(op, decomp, act, bg2, &zeros, lambda, gemm)?;
    let darg = (-st * st / (lambda * lambda)).exp();
    Ok(darg * (0.5 * (t1 + t2) - 0.5 * (b1 + b2)) / nb)
}

fn diag_c_times(d: &[Complex], x: &[Complex], n2: usize) -> Vec<Complex> {
    let mut out = vec![cpx(0.0, 0.0); n2 * n2];
    for col in 0..n2 {
        for row in 0..n2 {
            out[row + col * n2] = cmul(d[row / 2], x[row + col * n2]);
        }
    }
    out
}

fn gemm_ct_none(
    a: &[Complex],
    b: &[Complex],
    n2: usize,
    gemm: &dyn ComplexGemmEngine,
) -> Result<Vec<Complex>, crate::FieldsError> {
    let mut c = vec![cpx(0.0, 0.0); n2 * n2];
    gemm.zgemm(
        sim_core::traits::GemmTranspose::ConjTranspose,
        sim_core::traits::GemmTranspose::None,
        n2,
        n2,
        n2,
        cpx(1.0, 0.0),
        a,
        n2,
        b,
        n2,
        cpx(0.0, 0.0),
        &mut c,
        n2,
    )
    .map_err(crate::FieldsError::GemmRejected)?;
    Ok(c)
}

fn adjoint_row_major(x: &[Complex], n2: usize) -> Vec<Complex> {
    let mut out = vec![cpx(0.0, 0.0); n2 * n2];
    for k in 0..n2 {
        for l in 0..n2 {
            let value = x[l * n2 + k];
            out[k * n2 + l] = cpx(value[0], -value[1]);
        }
    }
    out
}

/// e4 四扇區塊：回傳 `(pp, pm, sign_neg_pp, sign_neg_pm)`，
/// 扇區 `(+,+)` 用 `pp`、`(-,-)` 用 `sign_neg_pp·pp`、`(+,-)` 用 `pm`、`(-,+)` 用 `sign_neg_pm·pm`。
/// `op`: 0 = I4（bp）、1 = Γ4（bg）、2 = β（bb）。
fn e4_sector_pair(
    op: u8,
    p: &[Complex],
    q: &[Complex],
    r: &[Complex],
    n2: usize,
) -> (Vec<Complex>, Vec<Complex>, f64, f64) {
    let r_dag = adjoint_row_major(r, n2);
    let mut pp = vec![cpx(0.0, 0.0); n2 * n2];
    let mut pm = vec![cpx(0.0, 0.0); n2 * n2];
    for k in 0..n2 * n2 {
        match op {
            0 => {
                pp[k] = cpx(0.5 * (p[k][0] + q[k][0]), 0.5 * (p[k][1] + q[k][1]));
                pm[k] = cpx(0.5 * (p[k][0] - q[k][0]), 0.5 * (p[k][1] - q[k][1]));
            }
            1 => {
                pp[k] = cpx(0.5 * (p[k][0] - q[k][0]), 0.5 * (p[k][1] - q[k][1]));
                pm[k] = cpx(0.5 * (p[k][0] + q[k][0]), 0.5 * (p[k][1] + q[k][1]));
            }
            _ => {
                pp[k] = cpx(0.5 * (r[k][0] + r_dag[k][0]), 0.5 * (r[k][1] + r_dag[k][1]));
                pm[k] = cpx(0.5 * (r[k][0] - r_dag[k][0]), 0.5 * (r[k][1] - r_dag[k][1]));
            }
        }
    }
    let sign_neg = if op == 2 { -1.0 } else { 1.0 };
    (pp, pm, sign_neg, sign_neg)
}

/// 單一頻率、單一 Λ 的 `Z_E` integrand：`(s(pr,pi) − s(p0,0))/nb`。
#[allow(clippy::too_many_arguments)]
pub(crate) fn chiral_ze_integrand(
    decomp: &ChiralSvd,
    a_tau: f64,
    w: f64,
    lambda: f64,
    nb: f64,
    act: &[bool],
    pr: &[f64],
    pi: &[f64],
    p0: &[f64],
    gemm: &dyn ComplexGemmEngine,
) -> Result<f64, crate::FieldsError> {
    let n2 = decomp.singular_values.len();
    let sigma = &decomp.singular_values;
    let s = (w * a_tau).sin() / a_tau;
    let c = (w * a_tau).cos();
    let wp = crate::dirac::WILSON_RW * (w * a_tau).sin();
    let wpp = crate::dirac::WILSON_RW * a_tau * c;
    let spp = -a_tau * (w * a_tau).sin();
    let inv2 = 1.0 / (lambda * lambda);
    let element = |values: &[f64]| -> Vec<Complex> {
        values
            .iter()
            .enumerate()
            .map(|(u, &x)| if act[u] { cpx(x, 0.0) } else { cpx(0.0, 0.0) })
            .collect()
    };
    let part = |d: &[Complex]| -> Result<f64, crate::FieldsError> {
        let dv = diag_c_times(d, &decomp.u, n2);
        let du = diag_c_times(d, &decomp.v, n2);
        let p = gemm_ct_none(&decomp.u, &dv, n2, gemm)?;
        let q = gemm_ct_none(&decomp.v, &du, n2, gemm)?;
        let r = gemm_ct_none(&decomp.u, &du, n2, gemm)?;
        let s_buf = gemm_ct_none(&decomp.v, &dv, n2, gemm)?;
        // TA Q4：β 通道對共軛是反線性的，必須把 D 拆回實部場 D_c 與虛部場 D_s 兩模後相加：
        //   P_c=(P+P†)/2、P_s=(P−P†)/(2i)（Q 同理）、R_c=(R+S†)/2、R_s=(R−S†)/(2i)。
        let p_adj = adjoint_row_major(&p, n2);
        let q_adj = adjoint_row_major(&q, n2);
        let s_adj = adjoint_row_major(&s_buf, n2);
        let half_sum = |a: &[Complex], b: &[Complex]| -> Vec<Complex> {
            a.iter()
                .zip(b.iter())
                .map(|(x, y)| cpx(0.5 * (x[0] + y[0]), 0.5 * (x[1] + y[1])))
                .collect()
        };
        let half_diff_i = |a: &[Complex], b: &[Complex]| -> Vec<Complex> {
            // (a - b) / (2i) = -i/2 (a-b)
            a.iter()
                .zip(b.iter())
                .map(|(x, y)| {
                    let dr = x[0] - y[0];
                    let di = x[1] - y[1];
                    cpx(0.5 * di, -0.5 * dr)
                })
                .collect()
        };
        let p_c = half_sum(&p, &p_adj);
        let p_s = half_diff_i(&p, &p_adj);
        let q_c = half_sum(&q, &q_adj);
        let q_s = half_diff_i(&q, &q_adj);
        let r_c = half_sum(&r, &s_adj);
        let r_s = half_diff_i(&r, &s_adj);
        let combine = |c: &(Vec<Complex>, Vec<Complex>, f64, f64),
                       s: &(Vec<Complex>, Vec<Complex>, f64, f64)|
         -> (Vec<Complex>, Vec<Complex>, f64, f64) {
            let (c_pp, c_pm, c_spp, c_spm) = c;
            let (s_pp, s_pm, s_spp, s_spm) = s;
            let pp = c_pp
                .iter()
                .zip(s_pp.iter())
                .map(|(a, b)| cpx(a[0] - b[1], a[1] + b[0])) // a + i b
                .collect::<Vec<Complex>>();
            let pm = c_pm
                .iter()
                .zip(s_pm.iter())
                .map(|(a, b)| cpx(a[0] - b[1], a[1] + b[0]))
                .collect::<Vec<Complex>>();
            let _ = (c_spp, c_spm, s_spp, s_spm);
            (pp, pm, *c_spp, *c_spm)
        };
        let i_blk = combine(
            &e4_sector_pair(0, &p_c, &q_c, &r_c, n2),
            &e4_sector_pair(0, &p_s, &q_s, &r_s, n2),
        );
        let g_blk = combine(
            &e4_sector_pair(1, &p_c, &q_c, &r_c, n2),
            &e4_sector_pair(1, &p_s, &q_s, &r_s, n2),
        );
        let b_blk = combine(
            &e4_sector_pair(2, &p_c, &q_c, &r_c, n2),
            &e4_sector_pair(2, &p_s, &q_s, &r_s, n2),
        );
        // 對角（|Φ|² 純實）：O(V²)。
        let mut s2 = 0.0_f64;
        for k in 0..n2 {
            let mut acc0 = 0.0_f64;
            let mut accs = 0.0_f64;
            for idx in 0..n2 {
                let q2 = {
                    let z = d[idx / 2];
                    z[0] * z[0] + z[1] * z[1]
                };
                let uv = decomp.u[idx + k * n2];
                let vv = decomp.v[idx + k * n2];
                acc0 += q2 * (uv[0] * uv[0] + uv[1] * uv[1] + vv[0] * vv[0] + vv[1] * vv[1]);
                accs += q2 * (uv[0] * vv[0] + uv[1] * vv[1]);
            }
            let half = 2.0 * (c * c + wp * wp + s * spp) * 0.5 * acc0 + 2.0 * sigma[k] * wpp * accs;
            s2 += -2.0 * inv2 * (-sigma[k] * sigma[k] * inv2).exp() * half;
        }
        // 兩扇區折疊（TA：四扇區精確等於 2×(++ , +-) 兩扇區；kernel 分別 k(σk,σl) 與 k(σk,-σl)）。
        let mut s1 = 0.0_f64;
        for k in 0..n2 {
            let sk = sigma[k];
            for (l, &sl) in sigma.iter().enumerate() {
                let idx = k * n2 + l;
                let sum_pp = sk + sl;
                let sum_pm = sk - sl;
                let x_pp = cpx(
                    i_blk.0[idx][0] * 2.0 * s * c + b_blk.0[idx][0] * sum_pp * wp,
                    i_blk.0[idx][1] * 2.0 * s * c + b_blk.0[idx][1] * sum_pp * wp,
                );
                let y_pp = cpx(g_blk.0[idx][0] * sum_pp * c, g_blk.0[idx][1] * sum_pp * c);
                let x_pm = cpx(
                    i_blk.1[idx][0] * 2.0 * s * c + b_blk.1[idx][0] * sum_pm * wp,
                    i_blk.1[idx][1] * 2.0 * s * c + b_blk.1[idx][1] * sum_pm * wp,
                );
                let y_pm = cpx(g_blk.1[idx][0] * sum_pm * c, g_blk.1[idx][1] * sum_pm * c);
                let kpp = crate::photon::k_lambda(sk, sl, lambda);
                let kpm = crate::photon::k_lambda(sk, -sl, lambda);
                s1 += 2.0
                    * (kpp
                        * (x_pp[0] * x_pp[0]
                            + x_pp[1] * x_pp[1]
                            + y_pp[0] * y_pp[0]
                            + y_pp[1] * y_pp[1])
                        + kpm
                            * (x_pm[0] * x_pm[0]
                                + x_pm[1] * x_pm[1]
                                + y_pm[0] * y_pm[0]
                                + y_pm[1] * y_pm[1]));
            }
        }
        Ok((-s * s * inv2).exp() * (s2 + s1 * inv2))
    };
    let prc = element(pr);
    let pic = element(pi);
    let d = prc
        .iter()
        .zip(pic.iter())
        .map(|(a, b)| cpx(a[0], b[0]))
        .collect::<Vec<Complex>>();
    let sf = part(&d)?;
    let s0 = part(&element(p0))?;
    Ok((sf - s0) / nb)
}
