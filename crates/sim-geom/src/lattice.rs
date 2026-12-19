//! D6 -> H3 準晶點雲生成、3D Voronoi 裁切與離散外微積分（DEC）複形。
//!
//! 本模組為 E8SIM-3 之 11 支幾何/DEC 權威函式無損搬遷（來源見各函式 doc）：
//! - 8 支取自 phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs
//! - build_full_dec_complex 取自 phase4_7/e8_phase7_2_common_lightcone.rs
//! - sort_points_deterministic 取自 phase8/e8_phase8_m2_kroner_calabi.rs
//!
//! 舊檔 Vec3 全面改寫為 [f64; 3]，運算順序、分支、容差常數（EPS、1e-11、1e-20 ...）
//! 皆與來源逐行對應，不得重排以維持逐位元可重現性。
//!
//! 單一 Voronoi 實作契約：build_dec_complex 與 build_full_dec_complex 共用
//! build_voronoi_cells（裁切/星算子幾何）與 accumulate_edges（u < v 邊索引），
//! 且兩者入口都先呼叫 sort_points_deterministic 做正典頂點排序。

use std::collections::{HashMap, VecDeque};
use std::f64::consts::PI;
use std::sync::Arc;
use std::thread;

use sim_core::params::WindowKind;

/// sqrt(5)：Z\[phi] 代數整數投影常數（與來源相同精度常數）。
pub const SQRT5: f64 = 2.236_067_977_499_79;
/// 黃金比例 phi = (1 + sqrt(5)) / 2（與來源相同精度常數）。
pub const PHI: f64 = 1.618_033_988_749_895;
/// phi 的 Galois 共軛 phi_bar = -1 / phi。
pub const PHI_BAR: f64 = -0.618_033_988_749_894_8;

// -----------------------------------------------------------------------------
// [f64; 3] 向量運算：逐一對應舊檔 impl Vec3（運算順序不得重排）
// -----------------------------------------------------------------------------

#[inline]
pub(crate) fn vadd(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
pub(crate) fn vsub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
pub(crate) fn vscale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
pub(crate) fn vdot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn vcross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub(crate) fn vnorm2(a: [f64; 3]) -> f64 {
    vdot(a, a)
}

#[inline]
pub(crate) fn vnorm(a: [f64; 3]) -> f64 {
    vnorm2(a).sqrt()
}

#[inline]
pub(crate) fn vunit(a: [f64; 3]) -> [f64; 3] {
    let n = vnorm(a);
    if n > 0.0 {
        vscale(a, 1.0 / n)
    } else {
        [0.0, 0.0, 0.0]
    }
}

#[inline]
pub(crate) fn vzero() -> [f64; 3] {
    [0.0, 0.0, 0.0]
}

// -----------------------------------------------------------------------------
// Section 1: exact Z\[phi] generation of the E8 -> H3 and Z^3 point sets
// 來源：phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs:90-247
// -----------------------------------------------------------------------------

/// Z\[phi] 半代數整數 (a + b*phi)/2（來源 ZPhiHalf，wave3:125-138）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ZPhiHalf {
    a: i64,
    b: i64,
}

impl ZPhiHalf {
    #[inline]
    fn new(a: i64, b: i64) -> Self {
        Self { a, b }
    }
    #[inline]
    fn to_par(self) -> f64 {
        0.5 * (self.a as f64 + self.b as f64 * PHI)
    }
    #[inline]
    fn to_perp(self) -> f64 {
        0.5 * (self.a as f64 + self.b as f64 * PHI_BAR)
    }
}

/// 來源：phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs:141（d6_to_par_perp）。
///
/// 將 D6 整數座標 n in Z^6 精確分解為平行（physical H3）與垂直（internal）分量；
/// 兩者互為 Z\[phi] 的 Galois 共軛（par + perp in Z、par - perp in (sqrt5/2) Z）。
#[inline]
// Lean4-Anchor: E8Simulator.PisotPeriodicity.d6_ortho_norm_identity
// Lean4-Anchor: E8Simulator.PisotPeriodicity.galois_conj_mul
pub fn d6_to_par_perp(n: [i32; 6]) -> ([f64; 3], [f64; 3]) {
    let x = ZPhiHalf::new((n[0] - n[1]) as i64, (n[4] + n[5]) as i64);
    let y = ZPhiHalf::new((n[2] - n[3]) as i64, (n[0] + n[1]) as i64);
    let z = ZPhiHalf::new((n[4] - n[5]) as i64, (n[2] + n[3]) as i64);
    (
        [x.to_par(), y.to_par(), z.to_par()],
        [x.to_perp(), y.to_perp(), z.to_perp()],
    )
}

/// 來源：phase12/e8_paper6_wave1_e8_d6d2_and_window_dsi.rs:73（d6_seed_for_cperp）。
///
/// 由內空間相子偏移 c_perp 反推最近且偶宇稱的 D6 種子點；供 G0-1／DSI 相子掃描
/// 使用（TA 要求同步參照 wave1 定義，不得自行猜測）。
pub fn d6_seed_for_cperp(c_perp: [f64; 3]) -> [i32; 6] {
    let bx = -2.0 * c_perp[0] / SQRT5;
    let by = -2.0 * c_perp[1] / SQRT5;
    let bz = -2.0 * c_perp[2] / SQRT5;
    let ax = 2.0 * PHI * c_perp[0] / SQRT5;
    let ay = 2.0 * PHI * c_perp[1] / SQRT5;
    let az = 2.0 * PHI * c_perp[2] / SQRT5;
    let nr = [
        0.5 * (by + ax),
        0.5 * (by - ax),
        0.5 * (bz + ay),
        0.5 * (bz - ay),
        0.5 * (bx + az),
        0.5 * (bx - az),
    ];
    let mut n = [0i32; 6];
    for k in 0..6 {
        n[k] = nr[k].round() as i32;
    }
    let sum: i32 = n.iter().sum();
    if sum & 1 != 0 {
        // 翻轉捨入誤差最大的座標以恢復 D6 偶宇稱（與 wave1 完全一致）。
        let mut best_k = 0usize;
        let mut best_err = -1.0_f64;
        for k in 0..6 {
            let err = (nr[k] - n[k] as f64).abs();
            if err > best_err {
                best_err = err;
                best_k = k;
            }
        }
        if nr[best_k] >= n[best_k] as f64 {
            n[best_k] += 1;
        } else {
            n[best_k] -= 1;
        }
    }
    n
}

/// 來源：phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs:151（build_d6_bfs_steps）。
///
/// 建立 D6 鄰接步向量：15 組雙軸 ±1 基底步，加上 L1 <= 4 且
/// |perp|^2 < 0.25、|par|^2 < 12 的短步，排序去重。
pub fn build_d6_bfs_steps() -> Vec<[i32; 6]> {
    let mut steps: Vec<[i32; 6]> = Vec::new();
    for i in 0..6 {
        for j in (i + 1)..6 {
            for &si in &[-1, 1] {
                for &sj in &[-1, 1] {
                    let mut v = [0i32; 6];
                    v[i] = si;
                    v[j] = sj;
                    steps.push(v);
                }
            }
        }
    }
    let mut short_steps: Vec<[i32; 6]> = Vec::new();
    for a in 0..steps.len() {
        for b in (a + 1)..steps.len() {
            let mut s = [0i32; 6];
            let mut l1 = 0;
            for k in 0..6 {
                s[k] = steps[a][k] + steps[b][k];
                l1 += s[k].abs();
            }
            if l1 > 0 && l1 <= 4 {
                let (par, perp) = d6_to_par_perp(s);
                if vnorm2(perp) < 0.25 && vnorm2(par) < 12.0 {
                    short_steps.push(s);
                }
            }
        }
    }
    steps.extend(short_steps);
    steps.sort();
    steps.dedup();
    steps
}

/// 單一正典點的比較器：|p|^2 -> x -> y -> z（來源 wave3:188-197／phase8:166-175）。
#[inline]
pub(crate) fn point_cmp(a: &[f64; 3], b: &[f64; 3]) -> std::cmp::Ordering {
    vnorm2(*a)
        .partial_cmp(&vnorm2(*b))
        .unwrap()
        .then_with(|| a[0].partial_cmp(&b[0]).unwrap())
        .then_with(|| a[1].partial_cmp(&b[1]).unwrap())
        .then_with(|| a[2].partial_cmp(&b[2]).unwrap())
}

/// 來源：phase8/e8_phase8_m2_kroner_calabi.rs:166（sort_points_deterministic）。
///
/// 正典頂點排序（|p|^2, x, y, z 嚴格字典序），供所有 DEC/特徵值路徑共用。
pub fn sort_points_deterministic(pts: &mut [[f64; 3]]) {
    pts.sort_by(point_cmp);
}

/// D6 站點：平行（physical）座標、垂直（internal）座標與原始整數座標。
#[derive(Clone, Copy, Debug)]
pub struct D6Site {
    /// 物理 H3 座標（已除以密度正規化常數 a_raw）。
    pub par: [f64; 3],
    /// 內空間垂直座標（原始 D6 投影座標，未除以 a_raw）。
    pub perp: [f64; 3],
    /// 原始 D6 整數座標。
    pub lattice: [i32; 6],
}

/// 來源：phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs:201（generate_e8_h3_points）
/// 之逐行搬遷版本（僅回傳 par 座標）。
///
/// 以密度正規化（每單位體積一點）投影 D6 子晶格至 H3，垂直寬度 w_perp，
/// 點雲半徑 r_box_eff；輸出以 sort_points_deterministic 排序。
pub fn generate_e8_h3_points(r_box_eff: f64, w_perp: f64) -> Vec<[f64; 3]> {
    let rho_raw = (16.0 * PI / (15.0 * SQRT5)) * w_perp.powi(3);
    let a_raw = rho_raw.powf(-1.0 / 3.0);
    let r_raw = r_box_eff * a_raw;
    let r_raw2 = r_raw * r_raw;
    let w2 = w_perp * w_perp + 1e-12;

    let steps = build_d6_bfs_steps();
    let mut visited: HashMap<[i32; 6], [f64; 3]> = HashMap::new();
    let mut queue: VecDeque<[i32; 6]> = VecDeque::new();
    let origin = [0i32; 6];
    visited.insert(origin, [0.0, 0.0, 0.0]);
    queue.push_back(origin);

    while let Some(cur) = queue.pop_front() {
        for st in &steps {
            let mut nxt = [0i32; 6];
            for k in 0..6 {
                nxt[k] = cur[k] + st[k];
            }
            if visited.contains_key(&nxt) {
                continue;
            }
            let (par, perp) = d6_to_par_perp(nxt);
            if vnorm2(perp) <= w2 && vnorm2(par) <= r_raw2 {
                visited.insert(nxt, vscale(par, 1.0 / a_raw));
                queue.push_back(nxt);
            }
        }
    }
    let mut pts: Vec<[f64; 3]> = visited.into_values().collect();
    sort_points_deterministic(&mut pts);
    pts
}

/// 引擎用擴充版本：帶 c_perp 相子偏移、同時回傳 par/perp/整數座標。
///
/// E8SIM-10P：改以**整數晶格盒 + 相子窗交集的直接列舉**取代 6D BFS（輸出逐位元不變）。
///
/// D6 點 n 與 par/perp 之間是 Z\[phi] 的正合雙射：以
/// ```text
/// x = ((n0-n1) + (n4+n5) phi)/2,  y = ((n2-n3) + (n0+n1) phi)/2,
/// z = ((n4-n5) + (n2+n3) phi)/2
/// ```
/// 的整數對 (A_k, B_k) 改寫後，站點條件 |par|^2 <= r^2、|perp-c|^2 <= w^2
/// 每個座標各自給出 A_k 的必要區間（寬度 4r 與 4w 的交集），B_k 則由
/// |B_k sqrt5 + 2 c_k| <= 2r + 2w 給出有限界。因此只需列舉
/// `B1+B2+B3` 為偶數的整數三組，並在區間內以宇稱（A1≡B2、A2≡B3、A3≡B1 mod 2）
/// 取 A_k，再以與舊 BFS 完全相同的 d6_to_par_perp / vnorm2 判準過濾。
///
/// 等價性：舊 BFS 的外殼 (+2) 只用於連通性探索，站點判準完全相同；直接列舉
/// 給出「所有滿足站點條件的格點」，與舊 BFS 在 204 組 (r, w, c) 上逐位元一致
/// （見 tests/golden_locks.rs 的 reference BFS 鎖與 E8SIM-10P 證據）。
/// 輸出仍以同一 `point_cmp` 排序，故順序、par/perp/lattice 逐位元不變。
// Lean4-Anchor: E8Simulator.PisotPeriodicity.d6_pisot_preserves_parity
pub fn generate_e8_h3_lattice(r_box_eff: f64, w_perp: f64, c_perp: [f64; 3]) -> Vec<D6Site> {
    let rho_raw = (16.0 * PI / (15.0 * SQRT5)) * w_perp.powi(3);
    let a_raw = rho_raw.powf(-1.0 / 3.0);
    generate_e8_h3_lattice_with_norm(r_box_eff, a_raw, w_perp, c_perp)
}

/// 與 [`generate_e8_h3_lattice`] 相同，但歸一化因子 `a_norm` 由呼叫端固定（G-1：與 BFS 窗半徑解耦）。
///
/// `r_box_eff`/`w_perp` 與原函式同義；`a_norm` 取代原本由 `w_perp` 推得的 `a_raw`。
pub fn generate_e8_h3_lattice_with_norm(
    r_box_eff: f64,
    a_norm: f64,
    w_perp: f64,
    c_perp: [f64; 3],
) -> Vec<D6Site> {
    let a_raw = a_norm;
    let r_raw = r_box_eff * a_raw;
    let r_raw2 = r_raw * r_raw;
    let w2 = w_perp * w_perp + 1e-12;

    // 每個座標 (A_k, B_k)：|perp_k - c_k| <= w 給出 A_k 的寬 4w 區間，
    // |par_k| <= r 給出寬 4r 區間；兩者交集即必要區間。
    // B_k 的必要界由兩式相減：B_k sqrt5 + 2 c_k ∈ [-(2r+2w), 2r+2w]。
    let mut b_max = [0i32; 3];
    for k in 0..3 {
        let bound = (2.0 * r_raw + 2.0 * w_perp + 2.0 * c_perp[k].abs()) / SQRT5;
        b_max[k] = bound.ceil() as i32 + 1;
    }
    // 區間端點以浮點常數推得，僅作前篩（真值仍由下方 d6_to_par_perp 判準決定），
    // 因此放寬 1e-7 以免捨入誤差漏掉邊界點。
    const INTERVAL_PAD: f64 = 1.0e-7;

    let mut sites: Vec<D6Site> = Vec::new();
    let mut lo = [0i32; 3];
    let mut hi = [0i32; 3];
    for b1 in -b_max[0]..=b_max[0] {
        for b2 in -b_max[1]..=b_max[1] {
            for b3 in -b_max[2]..=b_max[2] {
                let bs = [b1, b2, b3];
                // D6 偶宇稱：sum n = B1 + B2 + B3 必須為偶數。
                if (bs[0] + bs[1] + bs[2]) & 1 != 0 {
                    continue;
                }
                let mut interval_ok = true;
                for k in 0..3 {
                    let b = bs[k] as f64;
                    let perp_lo = 2.0 * c_perp[k] - b * PHI_BAR - 2.0 * w_perp;
                    let perp_hi = 2.0 * c_perp[k] - b * PHI_BAR + 2.0 * w_perp;
                    let par_lo = -b * PHI - 2.0 * r_raw;
                    let par_hi = -b * PHI + 2.0 * r_raw;
                    let low = perp_lo.max(par_lo) - INTERVAL_PAD;
                    let high = perp_hi.min(par_hi) + INTERVAL_PAD;
                    let low_int = low.ceil();
                    let high_int = high.floor();
                    if low_int > high_int {
                        interval_ok = false;
                        break;
                    }
                    lo[k] = low_int as i32;
                    hi[k] = high_int as i32;
                }
                if !interval_ok {
                    continue;
                }
                // 整數性：n0=(A1+B2)/2, n1=(B2-A1)/2, ... 要求
                // A1≡B2、A2≡B3、A3≡B1 (mod 2)。
                let parity = [
                    bs[1].rem_euclid(2),
                    bs[2].rem_euclid(2),
                    bs[0].rem_euclid(2),
                ];
                let mut a1 = lo[0] + (parity[0] - lo[0]).rem_euclid(2);
                while a1 <= hi[0] {
                    let mut a2 = lo[1] + (parity[1] - lo[1]).rem_euclid(2);
                    while a2 <= hi[1] {
                        let mut a3 = lo[2] + (parity[2] - lo[2]).rem_euclid(2);
                        while a3 <= hi[2] {
                            let n = [
                                (a1 + bs[1]) >> 1,
                                (bs[1] - a1) >> 1,
                                (a2 + bs[2]) >> 1,
                                (bs[2] - a2) >> 1,
                                (bs[0] + a3) >> 1,
                                (bs[0] - a3) >> 1,
                            ];
                            let (par, perp) = d6_to_par_perp(n);
                            if vnorm2(vsub(perp, c_perp)) <= w2 && vnorm2(par) <= r_raw2 {
                                sites.push(D6Site {
                                    par: vscale(par, 1.0 / a_raw),
                                    perp,
                                    lattice: n,
                                });
                            }
                            a3 += 2;
                        }
                        a2 += 2;
                    }
                    a1 += 2;
                }
            }
        }
    }
    sites.sort_by(|a, b| point_cmp(&a.par, &b.par));
    sites
}

/// 來源：phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs:233（generate_cubic_points）。
///
/// 等密度 Z^3 對照晶格（密度 1，同球半徑），輸出正典排序。
pub fn generate_cubic_points(r_box_eff: f64) -> Vec<[f64; 3]> {
    let lim = r_box_eff.ceil() as i32;
    let r2 = r_box_eff * r_box_eff + 1e-12;
    let mut pts = Vec::new();
    for ix in -lim..=lim {
        for iy in -lim..=lim {
            for iz in -lim..=lim {
                let p = [ix as f64, iy as f64, iz as f64];
                if vnorm2(p) <= r2 {
                    pts.push(p);
                }
            }
        }
    }
    sort_points_deterministic(&mut pts);
    pts
}

// -----------------------------------------------------------------------------
// Section 2/3: exact 3D Voronoi clipping + primal DEC complex
// 來源：wave3:249-511、phase4_7:228-864（兩者裁切/星算子幾何逐行等價）
// -----------------------------------------------------------------------------

/// 單一 Voronoi 面（來源 PolyFace，wave3:253-258）。
#[derive(Clone)]
pub struct PolyFace {
    verts: Vec<[f64; 3]>,
    normal: [f64; 3],
    neighbor: Option<usize>,
}

/// 凸多面體裁切器（來源 ConvexPoly，wave3:260-396）。
pub struct ConvexPoly {
    faces: Vec<PolyFace>,
}

impl ConvexPoly {
    /// 來源 wave3:265／phase4_7:244（cube）。
    pub fn cube(center: [f64; 3], half: f64) -> Self {
        let p = [
            vadd(center, [-half, -half, -half]),
            vadd(center, [half, -half, -half]),
            vadd(center, [half, half, -half]),
            vadd(center, [-half, half, -half]),
            vadd(center, [-half, -half, half]),
            vadd(center, [half, -half, half]),
            vadd(center, [half, half, half]),
            vadd(center, [-half, half, half]),
        ];
        let faces = vec![
            PolyFace {
                verts: vec![p[0], p[3], p[2], p[1]],
                normal: [0.0, 0.0, -1.0],
                neighbor: None,
            },
            PolyFace {
                verts: vec![p[4], p[5], p[6], p[7]],
                normal: [0.0, 0.0, 1.0],
                neighbor: None,
            },
            PolyFace {
                verts: vec![p[0], p[1], p[5], p[4]],
                normal: [0.0, -1.0, 0.0],
                neighbor: None,
            },
            PolyFace {
                verts: vec![p[3], p[7], p[6], p[2]],
                normal: [0.0, 1.0, 0.0],
                neighbor: None,
            },
            PolyFace {
                verts: vec![p[0], p[4], p[7], p[3]],
                normal: [-1.0, 0.0, 0.0],
                neighbor: None,
            },
            PolyFace {
                verts: vec![p[1], p[2], p[6], p[5]],
                normal: [1.0, 0.0, 0.0],
                neighbor: None,
            },
        ];
        Self { faces }
    }

    /// 來源 wave3:287／phase4_7:266（max_radius2）。
    pub fn max_radius2(&self, center: [f64; 3]) -> f64 {
        let mut r2 = 0.0_f64;
        for f in &self.faces {
            for &v in &f.verts {
                let d2 = vnorm2(vsub(v, center));
                if d2 > r2 {
                    r2 = d2;
                }
            }
        }
        r2
    }

    /// 來源 wave3:298／phase4_7:279（clip_halfspace）。
    pub fn clip_halfspace(&mut self, plane_pt: [f64; 3], normal: [f64; 3], neighbor_id: usize) {
        const EPS: f64 = 1e-11;
        let mut new_faces: Vec<PolyFace> = Vec::with_capacity(self.faces.len() + 1);
        let mut cap_pts: Vec<[f64; 3]> = Vec::new();
        let mut any_outside = false;

        for face in &self.faces {
            let m = face.verts.len();
            if m < 3 {
                continue;
            }
            let mut dists = Vec::with_capacity(m);
            let mut has_in = false;
            let mut has_out = false;
            for &v in &face.verts {
                let d = vdot(vsub(v, plane_pt), normal);
                dists.push(d);
                if d > EPS {
                    has_out = true;
                } else {
                    has_in = true;
                }
            }
            if !has_out {
                for (idx, &d) in dists.iter().enumerate() {
                    if d.abs() <= EPS {
                        cap_pts.push(face.verts[idx]);
                    }
                }
                new_faces.push(face.clone());
                continue;
            }
            any_outside = true;
            if !has_in {
                continue;
            }
            let mut clipped: Vec<[f64; 3]> = Vec::with_capacity(m + 1);
            for k in 0..m {
                let kn = (k + 1) % m;
                let va = face.verts[k];
                let vb = face.verts[kn];
                let da = dists[k];
                let db = dists[kn];
                let in_a = da <= EPS;
                let in_b = db <= EPS;
                if in_a {
                    if clipped
                        .last()
                        .map_or(true, |p| vnorm2(vsub(*p, va)) > 1e-20)
                    {
                        clipped.push(va);
                    }
                    if da.abs() <= EPS {
                        cap_pts.push(va);
                    }
                }
                if in_a != in_b {
                    let t = da / (da - db);
                    let vh = vadd(va, vscale(vsub(vb, va), t));
                    if clipped
                        .last()
                        .map_or(true, |p| vnorm2(vsub(*p, vh)) > 1e-20)
                    {
                        clipped.push(vh);
                    }
                    cap_pts.push(vh);
                }
            }
            if clipped.len() >= 2 && vnorm2(vsub(clipped[0], *clipped.last().unwrap())) <= 1e-20 {
                clipped.pop();
            }
            if clipped.len() >= 3 {
                new_faces.push(PolyFace {
                    verts: clipped,
                    normal: face.normal,
                    neighbor: face.neighbor,
                });
            }
        }
        if !any_outside {
            return;
        }
        let mut uniq: Vec<[f64; 3]> = Vec::new();
        for p in cap_pts {
            if !uniq.iter().any(|q| vnorm2(vsub(*q, p)) < 1e-18) {
                uniq.push(p);
            }
        }
        if uniq.len() >= 3 {
            let mut c = vzero();
            for &p in &uniq {
                c = vadd(c, p);
            }
            c = vscale(c, 1.0 / uniq.len() as f64);
            let ref_v = if normal[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let u = vunit(vcross(normal, ref_v));
            let v = vunit(vcross(normal, u));
            uniq.sort_by(|a, b| {
                let da = vsub(*a, c);
                let db = vsub(*b, c);
                vdot(da, v)
                    .atan2(vdot(da, u))
                    .partial_cmp(&vdot(db, v).atan2(vdot(db, u)))
                    .unwrap()
            });
            new_faces.push(PolyFace {
                verts: uniq,
                normal,
                neighbor: Some(neighbor_id),
            });
        }
        self.faces = new_faces;
    }

    /// 來源 wave3:373（三欄版）與 phase4_7:388（四欄版，多回傳面頂點）之單一實作。
    ///
    /// 回傳 (volume, [(neighbor, area, unit_normal, face_vertices)])；
    /// wave3 路徑忽略最後一欄，phase4_7 路徑用於對偶邊重建。數學順序與兩來源一致。
    pub fn extract_cell_data(&self, center: [f64; 3]) -> (f64, Vec<CellFace>) {
        let mut vol = 0.0;
        let mut face_list = Vec::with_capacity(self.faces.len());
        for f in &self.faces {
            if f.verts.len() < 3 {
                continue;
            }
            let v0 = f.verts[0];
            let mut area_vec = vzero();
            for k in 1..(f.verts.len() - 1) {
                let e1 = vsub(f.verts[k], v0);
                let e2 = vsub(f.verts[k + 1], v0);
                area_vec = vadd(area_vec, vcross(e1, e2));
            }
            let area = 0.5 * vdot(area_vec, f.normal);
            if area > 1e-12 {
                let h = vdot(vsub(v0, center), f.normal);
                vol += (1.0 / 3.0) * area * h;
                if let Some(nb) = f.neighbor {
                    face_list.push((nb, area, f.normal, f.verts.clone()));
                }
            }
        }
        (vol, face_list)
    }
}

/// DEC 面資料：(neighbor, area, unit_normal, face_vertices)。
pub type CellFace = (usize, f64, [f64; 3], Vec<[f64; 3]>);

/// 共用 Voronoi 核心：對 int_v 內每個頂點建構精確 Voronoi 胞腔。
///
/// 來源：wave3:413-467 與 phase4_7:500-575 之逐行等價主鏈（多執行緒、dist_idx
/// 距離排序、cube(pi, 2.6)、4*max_radius2 + 1e-8 提前終止、divergence 誤差），
/// 為 sim-geom 內唯一的 Voronoi 實作。
fn build_voronoi_cells(
    points: &[[f64; 3]],
    int_v: &[usize],
) -> (Vec<f64>, Vec<Vec<CellFace>>, f64) {
    let n_pts = points.len();
    let mut vol_all = vec![1.0_f64; n_pts];
    let mut cell_faces: Vec<Vec<CellFace>> = vec![Vec::new(); n_pts];
    if int_v.is_empty() {
        return (vol_all, cell_faces, 0.0);
    }
    let n_v = int_v.len();

    let pts_arc = Arc::new(points.to_vec());
    let n_threads = thread::available_parallelism()
        .map(|v| v.get())
        .unwrap_or(4)
        .min(8);
    let chunk = n_v.div_ceil(n_threads);
    let mut handles = Vec::new();
    for t in 0..n_threads {
        let start = t * chunk;
        let end = ((t + 1) * chunk).min(n_v);
        if start >= end {
            continue;
        }
        let ids_slice = int_v[start..end].to_vec();
        let pts_ref = Arc::clone(&pts_arc);
        handles.push(thread::spawn(move || {
            let mut out = Vec::with_capacity(ids_slice.len());
            let mut dist_idx: Vec<(f64, usize)> = Vec::with_capacity(256);
            for &i in &ids_slice {
                let pi = pts_ref[i];
                dist_idx.clear();
                for (j, &pj) in pts_ref.iter().enumerate() {
                    if j != i {
                        let d2 = vnorm2(vsub(pj, pi));
                        if d2 < 25.0 {
                            dist_idx.push((d2, j));
                        }
                    }
                }
                dist_idx.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                let mut poly = ConvexPoly::cube(pi, 2.6);
                for &(d2, j) in &dist_idx {
                    if d2 > 4.0 * poly.max_radius2(pi) + 1e-8 {
                        break;
                    }
                    let pj = pts_ref[j];
                    poly.clip_halfspace(vscale(vadd(pi, pj), 0.5), vunit(vsub(pj, pi)), j);
                }
                let (vol, faces) = poly.extract_cell_data(pi);
                let mut div_v = vzero();
                for (_, area, normal, _) in &faces {
                    div_v = vadd(div_v, vscale(*normal, *area));
                }
                let div_err = vnorm(div_v) / vol.powf(2.0 / 3.0);
                out.push((i, vol, faces, div_err));
            }
            out
        }));
    }

    let mut max_div_err = 0.0_f64;
    for h in handles {
        for (i, vol, faces, de) in h.join().unwrap() {
            vol_all[i] = vol;
            cell_faces[i] = faces;
            max_div_err = max_div_err.max(de);
        }
    }
    (vol_all, cell_faces, max_div_err)
}

// -----------------------------------------------------------------------------
// Section 2b: 零配置扁平 Voronoi 裁切器（E8SIM-14B 改動 A/B/C）
// -----------------------------------------------------------------------------
//
// 與上方 ConvexPoly 逐位元等價的扁平版本：面與頂點存於兩組可複用 Vec（雙緩衝），
// 內層迴圈不配置堆記憶體、不複製多面體面（`face.clone()` 的零配置等價是「把頂點
// 搬進備用緩衝」）。浮點算式、容差（EPS = 1e-11、1e-20、1e-18）與頂點順序皆與
// ConvexPoly::clip_halfspace 逐行對應。

/// 扁平 Voronoi 面：頂點位於 `verts[start .. start + len]`。
#[derive(Clone, Copy, Debug)]
struct FlatFace {
    start: u32,
    len: u32,
    normal: [f64; 3],
    neighbor: Option<usize>,
}

/// 3D 均勻網格桶邊長（改動 C；點雲半徑 7.5 時約 6^3--8^3 桶）。
const GRID_H: f64 = 2.75;
/// 兩段式鄰居查詢的第一段半徑平方：3x3x3 桶可完整覆蓋 d2 < R1_SQ。
const R1_SQ: f64 = 7.5;
/// 原始 dist_idx 的距離平方上限（與 `d2 < 25.0` 相同；第二段改由 5x5x5 桶覆蓋）。
const R2_SQ: f64 = 25.0;

/// 3D 均勻網格的桶座標（夾在 [0, dims) 以免浮點邊界越界）。
#[inline]
fn grid_coord(min: [f64; 3], dims: [i64; 3], p: [f64; 3]) -> [usize; 3] {
    let mut out = [0usize; 3];
    for k in 0..3 {
        let mut c = ((p[k] - min[k]) / GRID_H).floor() as i64;
        if c < 0 {
            c = 0;
        }
        if c >= dims[k] {
            c = dims[k] - 1;
        }
        out[k] = c as usize;
    }
    out
}

/// 跨細胞、跨建構複用的零配置工作區（改動 A/B）。
///
/// 每個 Stage 1 平行任務以 `map_init` 持有一份，內層逐細胞／逐相子複用：
/// 雙緩衝扁平面與頂點、距離暫存、蓋面點暫存、CSR 3D 網格、距離索引。
/// 建構後容量保留，後續幾何只做 `clear` + `push`（不重新配置）。
pub struct VoronoiScratch {
    faces_a: Vec<FlatFace>,
    faces_b: Vec<FlatFace>,
    verts_a: Vec<[f64; 3]>,
    verts_b: Vec<[f64; 3]>,
    dists: Vec<f64>,
    cap_pts: Vec<[f64; 3]>,
    uniq: Vec<[f64; 3]>,
    dist_idx: Vec<(f64, usize)>,
    bbox_min: [f64; 3],
    bbox_max: [f64; 3],
    cur_max_r2: f64,
    grid_min: [f64; 3],
    grid_dims: [i64; 3],
    cell_offsets: Vec<u32>,
    cell_cursor: Vec<u32>,
    cell_pts: Vec<u32>,
    fallback_count: usize,
    fast_skip_count: usize,
}

/// 平面角度排序的 5 區間（與 `atan2(y, x)` 由 -π 到 π 的升序完全對應）。
#[inline]
fn angle_region(x: f64, y: f64) -> u8 {
    if y < 0.0 {
        1
    } else if y > 0.0 {
        3
    } else if x < 0.0 {
        if y.is_sign_negative() {
            0
        } else {
            4
        }
    } else {
        2
    }
}

impl Default for VoronoiScratch {
    fn default() -> Self {
        Self::new()
    }
}

impl VoronoiScratch {
    /// 空白工作區（容量於第一次幾何時成長，之後複用）。
    pub fn new() -> Self {
        Self {
            faces_a: Vec::new(),
            faces_b: Vec::new(),
            verts_a: Vec::new(),
            verts_b: Vec::new(),
            dists: Vec::new(),
            cap_pts: Vec::new(),
            uniq: Vec::new(),
            dist_idx: Vec::new(),
            bbox_min: [0.0; 3],
            bbox_max: [0.0; 3],
            cur_max_r2: 0.0,
            grid_min: [0.0; 3],
            grid_dims: [1; 3],
            cell_offsets: Vec::new(),
            cell_cursor: Vec::new(),
            cell_pts: Vec::new(),
            fallback_count: 0,
            fast_skip_count: 0,
        }
    }

    /// 兩段式查詢第二段（大細胞回退）被觸發的細胞數（測試／證據用）。
    pub fn fallback_count(&self) -> usize {
        self.fallback_count
    }

    /// 前置快篩（`!any_outside`）提前返回的裁切次數（測試／證據用）。
    pub fn fast_skip_count(&self) -> usize {
        self.fast_skip_count
    }

    /// 以正立方體初始化當前多面體（與 ConvexPoly::cube 同頂點、同面序、同法向量）。
    fn reset_cube(&mut self, center: [f64; 3], half: f64) {
        let p = [
            vadd(center, [-half, -half, -half]),
            vadd(center, [half, -half, -half]),
            vadd(center, [half, half, -half]),
            vadd(center, [-half, half, -half]),
            vadd(center, [-half, -half, half]),
            vadd(center, [half, -half, half]),
            vadd(center, [half, half, half]),
            vadd(center, [-half, half, half]),
        ];
        const FACES: [([usize; 4], [f64; 3]); 6] = [
            ([0, 3, 2, 1], [0.0, 0.0, -1.0]),
            ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
            ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
            ([3, 7, 6, 2], [0.0, 1.0, 0.0]),
            ([0, 4, 7, 3], [-1.0, 0.0, 0.0]),
            ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
        ];
        self.bbox_min = vsub(center, [half, half, half]);
        self.bbox_max = vadd(center, [half, half, half]);
        self.faces_a.clear();
        self.verts_a.clear();
        for (indices, normal) in FACES {
            let start = self.verts_a.len() as u32;
            for &index in indices.iter() {
                self.verts_a.push(p[index]);
            }
            self.faces_a.push(FlatFace {
                start,
                len: 4,
                normal,
                neighbor: None,
            });
        }
    }

    /// 與 ConvexPoly::max_radius2 同式同序（面序、面內頂點序）。
    fn max_radius2(&self, center: [f64; 3]) -> f64 {
        let mut r2 = 0.0_f64;
        for face in &self.faces_a {
            let start = face.start as usize;
            let end = start + face.len as usize;
            for &vert in &self.verts_a[start..end] {
                let d2 = vnorm2(vsub(vert, center));
                if d2 > r2 {
                    r2 = d2;
                }
            }
        }
        r2
    }

    /// 零配置 clip_halfspace_flat：回傳 false 表示「切面外側沒有頂點」而原封不動
    /// （對應原版 `!any_outside` 的提前返回）；回傳 true 表示已把裁切結果寫進
    /// 備用緩衝並 swap 成當前多面體。
    fn clip_halfspace_flat(
        &mut self,
        center: [f64; 3],
        plane_pt: [f64; 3],
        normal: [f64; 3],
        neighbor_id: usize,
    ) -> bool {
        const EPS: f64 = 1e-11;
        // 第一階段（零寫入）：只讀掃描是否有任何頂點在外側。
        // 這是多數呼叫會走的路徑，因此不寫 self.dists、不配記憶體、不碰備用緩衝。
        let mut any_outside = false;
        {
            let faces = &self.faces_a;
            let verts = &self.verts_a;
            'scan: for face in faces {
                let start = face.start as usize;
                let end = start + face.len as usize;
                for &vert in &verts[start..end] {
                    if vdot(vsub(vert, plane_pt), normal) > EPS {
                        any_outside = true;
                        break 'scan;
                    }
                }
            }
        }
        if !any_outside {
            self.fast_skip_count += 1;
            return false;
        }
        // 第二階段：確定要切，才計算全部 signed distance（與原版同式同序）。
        self.dists.clear();
        {
            let faces = &self.faces_a;
            let verts = &self.verts_a;
            let dists = &mut self.dists;
            for face in faces {
                let start = face.start as usize;
                let end = start + face.len as usize;
                for &vert in &verts[start..end] {
                    dists.push(vdot(vsub(vert, plane_pt), normal));
                }
            }
        }
        // 第二階段：沿用已算好的 dists 真正裁切（寫入備用緩衝）。
        {
            let faces_a = &self.faces_a;
            let verts_a = &self.verts_a;
            let dists = &self.dists;
            let faces_b = &mut self.faces_b;
            let verts_b = &mut self.verts_b;
            let cap_pts = &mut self.cap_pts;
            let uniq = &mut self.uniq;
            faces_b.clear();
            verts_b.clear();
            cap_pts.clear();
            for face in faces_a {
                let m = face.len as usize;
                let base = face.start as usize;
                if m < 3 {
                    continue;
                }
                let mut has_in = false;
                let mut has_out = false;
                for k in 0..m {
                    if dists[base + k] > EPS {
                        has_out = true;
                    } else {
                        has_in = true;
                    }
                }
                if !has_out {
                    // 零配置等價於 face.clone()：頂點搬進備用緩衝。
                    let start = verts_b.len() as u32;
                    verts_b.extend_from_slice(&verts_a[base..base + m]);
                    for k in 0..m {
                        if dists[base + k].abs() <= EPS {
                            cap_pts.push(verts_a[base + k]);
                        }
                    }
                    faces_b.push(FlatFace {
                        start,
                        len: m as u32,
                        normal: face.normal,
                        neighbor: face.neighbor,
                    });
                    continue;
                }
                if !has_in {
                    continue;
                }
                let start = verts_b.len();
                for k in 0..m {
                    let kn = (k + 1) % m;
                    let va = verts_a[base + k];
                    let vb = verts_a[base + kn];
                    let da = dists[base + k];
                    let db = dists[base + kn];
                    let in_a = da <= EPS;
                    let in_b = db <= EPS;
                    if in_a {
                        let last = if verts_b.len() > start {
                            Some(verts_b[verts_b.len() - 1])
                        } else {
                            None
                        };
                        if last.map_or(true, |p| vnorm2(vsub(p, va)) > 1e-20) {
                            verts_b.push(va);
                        }
                        if da.abs() <= EPS {
                            cap_pts.push(va);
                        }
                    }
                    if in_a != in_b {
                        let t = da / (da - db);
                        let vh = vadd(va, vscale(vsub(vb, va), t));
                        let last = if verts_b.len() > start {
                            Some(verts_b[verts_b.len() - 1])
                        } else {
                            None
                        };
                        if last.map_or(true, |p| vnorm2(vsub(p, vh)) > 1e-20) {
                            verts_b.push(vh);
                        }
                        cap_pts.push(vh);
                    }
                }
                if verts_b.len() >= start + 2
                    && vnorm2(vsub(verts_b[start], verts_b[verts_b.len() - 1])) <= 1e-20
                {
                    verts_b.pop();
                }
                let len = verts_b.len() - start;
                if len >= 3 {
                    faces_b.push(FlatFace {
                        start: start as u32,
                        len: len as u32,
                        normal: face.normal,
                        neighbor: face.neighbor,
                    });
                } else {
                    verts_b.truncate(start);
                }
            }
            // 蓋面（cap face）：沿用原版的去重順序、質心、座標軸與角度排序；
            // 角度預先算好再排序，避免比較閉包重複呼叫 atan2。
            if !cap_pts.is_empty() {
                uniq.clear();
                for &p in cap_pts.iter() {
                    if !uniq.iter().any(|q| vnorm2(vsub(*q, p)) < 1e-18) {
                        uniq.push(p);
                    }
                }
                if uniq.len() >= 3 {
                    let mut c = vzero();
                    for &p in uniq.iter() {
                        c = vadd(c, p);
                    }
                    c = vscale(c, 1.0 / uniq.len() as f64);
                    let ref_v = if normal[0].abs() < 0.9 {
                        [1.0, 0.0, 0.0]
                    } else {
                        [0.0, 1.0, 0.0]
                    };
                    let u = vunit(vcross(normal, ref_v));
                    let v = vunit(vcross(normal, u));
                    // 以 5 區間＋外積取代 atan2（每個元素 1 次三角函數 -> 0 次）；
                    // 對同向等角者回傳 Equal，`sort_by` 為穩定排序，與原本角度穩定排序同序。
                    uniq.sort_by(|pa, pb| {
                        let da = vsub(*pa, c);
                        let db = vsub(*pb, c);
                        let xa = vdot(da, u);
                        let ya = vdot(da, v);
                        let xb = vdot(db, u);
                        let yb = vdot(db, v);
                        angle_region(xa, ya)
                            .cmp(&angle_region(xb, yb))
                            .then_with(|| (xb * ya).total_cmp(&(xa * yb)))
                    });
                    let start = verts_b.len() as u32;
                    for &p in uniq.iter() {
                        verts_b.push(p);
                    }
                    faces_b.push(FlatFace {
                        start,
                        len: uniq.len() as u32,
                        normal,
                        neighbor: Some(neighbor_id),
                    });
                }
            }
        }
        std::mem::swap(&mut self.faces_a, &mut self.faces_b);
        std::mem::swap(&mut self.verts_a, &mut self.verts_b);
        self.refresh_bbox_and_radius(center);
        true
    }

    /// 一次掃描同時更新 AABB 與外接半徑平方（AABB 供零 sqrt 拒斥、r2 供切面早停）。
    fn refresh_bbox_and_radius(&mut self, center: [f64; 3]) {
        let mut mn = [f64::INFINITY; 3];
        let mut mx = [f64::NEG_INFINITY; 3];
        let mut r2 = 0.0_f64;
        for &v in &self.verts_a {
            for k in 0..3 {
                if v[k] < mn[k] {
                    mn[k] = v[k];
                }
                if v[k] > mx[k] {
                    mx[k] = v[k];
                }
            }
            let d2 = vnorm2(vsub(v, center));
            if d2 > r2 {
                r2 = d2;
            }
        }
        if self.verts_a.is_empty() {
            mn = [0.0; 3];
            mx = [0.0; 3];
        }
        self.bbox_min = mn;
        self.bbox_max = mx;
        self.cur_max_r2 = r2;
    }

    /// 最近一次裁切後的頂點外接半徑平方（對同一個 center）。
    fn cur_max_r2(&self) -> f64 {
        self.cur_max_r2
    }

    /// 重建扁平 CSR 3D 均勻網格（桶邊長 GRID_H；零 HashMap、單趟計數＋前綴和）。
    fn build_grid(&mut self, points: &[[f64; 3]]) {
        let n = points.len();
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for p in points {
            for k in 0..3 {
                if p[k] < min[k] {
                    min[k] = p[k];
                }
                if p[k] > max[k] {
                    max[k] = p[k];
                }
            }
        }
        let mut dims = [1i64; 3];
        for k in 0..3 {
            let span = ((max[k] - min[k]) / GRID_H).floor();
            dims[k] = (span as i64 + 1).max(1);
        }
        let cells = (dims[0] * dims[1] * dims[2]) as usize;
        self.grid_min = min;
        self.grid_dims = dims;
        self.cell_offsets.clear();
        self.cell_offsets.resize(cells + 1, 0);
        for p in points {
            let c = grid_coord(min, dims, *p);
            let cell = (c[2] * dims[1] as usize + c[1]) * dims[0] as usize + c[0];
            self.cell_offsets[cell + 1] += 1;
        }
        for cell in 0..cells {
            self.cell_offsets[cell + 1] += self.cell_offsets[cell];
        }
        self.cell_cursor.clear();
        self.cell_cursor
            .extend_from_slice(&self.cell_offsets[..cells]);
        self.cell_pts.clear();
        self.cell_pts.resize(n, 0);
        for (index, p) in points.iter().enumerate() {
            let c = grid_coord(min, dims, *p);
            let cell = (c[2] * dims[1] as usize + c[1]) * dims[0] as usize + c[0];
            let slot = self.cell_cursor[cell] as usize;
            self.cell_pts[slot] = index as u32;
            self.cell_cursor[cell] += 1;
        }
    }

    /// 兩段式半徑鄰居查詢的收集器（FN-3）。
    ///
    /// - `pass == 0`：3x3x3 桶、收集 `d2 < R1_SQ`（數學上完整：任一軸差 2 桶以上
    ///   的點距離必 > h = 2.75 > sqrt(R1_SQ)）；
    /// - `pass == 1`：5x5x5 桶、收集 `R1_SQ <= d2 < R2_SQ`（任一軸差 3 桶以上
    ///   的點距離必 > 2h = 5.5 > sqrt(25)）。
    ///
    /// 收集順序不保證與全域索引同序，但 `sort_dist_idx` 以 `(d2, j)` 全序鎖死，
    /// 與原版「j 遞增線性掃描 + 穩定排序」逐位元一致。
    fn collect_neighbors_two_pass(&mut self, points: &[[f64; 3]], i: usize, pass: usize) {
        let (radius, min_d2, max_d2) = if pass == 0 {
            (1i64, 0.0_f64, R1_SQ)
        } else {
            (2i64, R1_SQ, R2_SQ)
        };
        self.dist_idx.clear();
        let dims = self.grid_dims;
        let pi = points[i];
        let center = grid_coord(self.grid_min, dims, pi);
        for dz in -radius..=radius {
            let cz = center[2] as i64 + dz;
            if !(0..dims[2]).contains(&cz) {
                continue;
            }
            for dy in -radius..=radius {
                let cy = center[1] as i64 + dy;
                if !(0..dims[1]).contains(&cy) {
                    continue;
                }
                for dx in -radius..=radius {
                    let cx = center[0] as i64 + dx;
                    if !(0..dims[0]).contains(&cx) {
                        continue;
                    }
                    let cell = (cz * dims[1] + cy) as usize * dims[0] as usize + cx as usize;
                    let lo = self.cell_offsets[cell] as usize;
                    let hi = self.cell_offsets[cell + 1] as usize;
                    for k in lo..hi {
                        let j = self.cell_pts[k] as usize;
                        if j == i {
                            continue;
                        }
                        let d2 = vnorm2(vsub(points[j], pi));
                        if d2 >= min_d2 && d2 < max_d2 {
                            self.dist_idx.push((d2, j));
                        }
                    }
                }
            }
        }
    }

    /// 逐位元破平手鎖：(d2, j) 排序等價於原版線性掃描（j 遞增）＋穩定排序。
    fn sort_dist_idx(&mut self) {
        self.dist_idx
            .sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    }

    /// 從扁平面提取 Stage 1 所需的 (vol, div_v, terms)（零 face.clone()）。
    ///
    /// 浮點算式與 extract_cell_data 完全相同：面積向量、area > 1e-12、體積
    /// (1/3) area h、div_v += normal*area（僅 face.neighbor 有的面），
    /// 以及 Stage 1 的 (neighbor, area, l) 推入順序。
    fn extract_cell_stage1(
        &self,
        points: &[[f64; 3]],
        i: usize,
        terms: &mut Vec<(u32, f64, f64)>,
        diag_sum: &mut f64,
    ) -> (f64, [f64; 3]) {
        let center = points[i];
        let mut vol = 0.0_f64;
        let mut div_v = vzero();
        for face in &self.faces_a {
            let m = face.len as usize;
            if m < 3 {
                continue;
            }
            let base = face.start as usize;
            let v0 = self.verts_a[base];
            let mut area_vec = vzero();
            for k in 1..(m - 1) {
                let e1 = vsub(self.verts_a[base + k], v0);
                let e2 = vsub(self.verts_a[base + k + 1], v0);
                area_vec = vadd(area_vec, vcross(e1, e2));
            }
            let area = 0.5 * vdot(area_vec, face.normal);
            if area > 1e-12 {
                let h = vdot(vsub(v0, center), face.normal);
                vol += (1.0 / 3.0) * area * h;
                if let Some(nb) = face.neighbor {
                    div_v = vadd(div_v, vscale(face.normal, area));
                    let l = vnorm(vsub(points[nb], center));
                    if l > 1e-12 {
                        *diag_sum += area / l;
                        terms.push((nb as u32, area, l));
                    }
                }
            }
        }
        (vol, div_v)
    }
}

/// 視窗權重 W(r_perp)（合約見 sim-core `params::WindowKind`）。
///
/// `r_perp` 為**物理內空間距離** ||g^{-1/2}(x_perp - c_perp)||，支援半徑恆為 w0。
/// engine 的視窗權重與本模組 `diag_sum_weighted` 的累加路徑共用本函式，
/// 確保 `star1_weighted` 與加權對角使用同一組 W（HardStep = 1）。
pub fn window_weight(kind: WindowKind, w0: f64, sigma_w: f64, r_perp: f64) -> f64 {
    match kind {
        WindowKind::HardStep => 1.0,
        WindowKind::SmoothCos2 => {
            let c = (PI * r_perp / (2.0 * w0)).cos();
            c * c
        }
        WindowKind::SmoothCos4 => {
            let c = (PI * r_perp / (2.0 * w0)).cos();
            let c2 = c * c;
            c2 * c2
        }
        WindowKind::SmoothGaussian => (-(r_perp * r_perp) / (2.0 * sigma_w * sigma_w)).exp(),
    }
}

/// 加權對角（`FullDecComplex::diag_sum_weighted`）所需的視窗形態參數。
///
/// `r_perp` 由呼叫端（engine）以物理口徑 ||g^{-1/2}(x_perp - c_perp)|| 逐點提供，
/// 本結構只描述 W 的形態；W 的實際計算一律走 [`window_weight`]。
#[derive(Debug, Clone, Copy)]
pub struct WindowSpec {
    /// 視窗形態（合約見 sim-core `params::WindowKind`）。
    pub kind: WindowKind,
    /// 視窗特徵半徑 w0（HardStep / SmoothCos2 / SmoothCos4 的截斷半徑）。
    pub w0: f64,
    /// 平滑高斯寬度 sigma_w（僅 SmoothGaussian 使用）。
    pub sigma_w: f64,
}

/// 共用邊表：u < v 的活動內域邊、star1 = A_e / l_e、對角權重與面法向量。
struct EdgeTables {
    edges: Vec<(usize, usize)>,
    star1: Vec<f64>,
    diag_sum: Vec<f64>,
    /// 含外殼鄰居的視窗加權對角項（僅呼叫端提供 W 時填值）。
    diag_sum_weighted: Option<Vec<f64>>,
    edge_normal: Vec<[f64; 3]>,
    min_star1: f64,
}

/// 共用邊索引：兩條路徑唯一合法的 u < v 邊建構（wave3:470-498／phase4_7:589-648）。
fn accumulate_edges(
    points: &[[f64; 3]],
    is_int_v: &[bool],
    cell_faces: &[Vec<CellFace>],
    int_v: &[usize],
    weights: Option<&[f64]>,
) -> EdgeTables {
    let n_pts = points.len();
    let mut edge_area_acc: HashMap<(usize, usize), (f64, usize)> = HashMap::new();
    let mut diag_sum = vec![0.0_f64; n_pts];
    // C-1（E8SIM-8A）：對內域頂點同步累計**含外殼鄰居**的加權對角
    //   Σ over ALL Voronoi 面鄰居 sqrt(W_i W_j)・area_ij / |p_i - p_j|
    // （外殼鄰居 j 的 W_j 由呼叫端以其 coords_perp 計算後一併傳入）。
    let mut diag_sum_weighted = weights.map(|_| vec![0.0_f64; n_pts]);
    for &i in int_v {
        for (nb, area, _, _) in &cell_faces[i] {
            let j = *nb;
            let ekey = if i < j { (i, j) } else { (j, i) };
            let entry = edge_area_acc.entry(ekey).or_insert((0.0, 0));
            entry.0 += *area;
            entry.1 += 1;
            let l = vnorm(vsub(points[j], points[i]));
            if l > 1e-12 {
                diag_sum[i] += area / l;
                if let (Some(w), Some(acc)) = (weights, diag_sum_weighted.as_mut()) {
                    acc[i] += (w[i] * w[j]).sqrt() * area / l;
                }
            }
        }
    }

    let mut edges: Vec<(usize, usize)> = edge_area_acc
        .iter()
        .filter(|(&(u, v), &(asum, cnt))| is_int_v[u] && is_int_v[v] && (asum / cnt as f64) > 1e-11)
        .map(|(&e, _)| e)
        .collect();
    edges.sort();

    let mut star1 = Vec::with_capacity(edges.len());
    let mut min_star1 = f64::INFINITY;
    for &(u, v) in &edges {
        let (asum, cnt) = edge_area_acc[&(u, v)];
        let area = asum / cnt as f64;
        let l = vnorm(vsub(points[v], points[u]));
        let s1 = area / l;
        if s1 < min_star1 {
            min_star1 = s1;
        }
        star1.push(s1);
    }

    // 每條邊的 Voronoi 面單位法向量（由鄰接胞腔的共享面取得；同一幾何面必一致）。
    let mut normals: HashMap<(usize, usize), [f64; 3]> = HashMap::new();
    for &i in int_v {
        for (nb, _, normal, _) in &cell_faces[i] {
            let j = *nb;
            let ekey = if i < j { (i, j) } else { (j, i) };
            normals.entry(ekey).or_insert(*normal);
        }
    }
    let mut edge_normal = Vec::with_capacity(edges.len());
    for &e in &edges {
        edge_normal.push(*normals.get(&e).expect("edge normal must exist"));
    }

    EdgeTables {
        edges,
        star1,
        diag_sum,
        diag_sum_weighted,
        edge_normal,
        min_star1,
    }
}

/// 精簡 DEC 複形（來源 DecComplex，wave3:402-411；供 Dirac 幾何檢核使用）。
#[derive(Debug, Clone)]
pub struct DecComplex {
    /// 標籤。
    pub name: &'static str,
    /// 內域頂點位置（與 vol 同序）。
    pub pos: Vec<[f64; 3]>,
    /// star0：Voronoi 胞腔體積。
    pub vol: Vec<f64>,
    /// 內域-內域邊（全域索引；內域點為正典前綴時等於區域索引），強制 u < v。
    pub edges: Vec<(usize, usize)>,
    /// star1 = A_e / l_e。
    pub star1: Vec<f64>,
    /// 每頂點所有 Voronoi 鄰邊之 star1 和。
    pub diag_sum: Vec<f64>,
    /// Voronoi 散度閉合誤差最大值（Paper 5 G1）。
    pub div_err: f64,
    /// 平均配位數 2E / V。
    pub mean_coord: f64,
}

/// 來源：phase12/e8_paper6_wave3_cem2_and_jacobson_ee.rs:413（build_dec_complex）。
///
/// 與 build_full_dec_complex 共用 build_voronoi_cells 與 accumulate_edges；
/// 入口先做 sort_points_deterministic，確保兩條路徑的頂點/邊索引完全一致。
// Lean4-Anchor: E8Simulator.PisotPeriodicity.d6_pisot_invertible
// Lean4-Anchor: E8Simulator.PisotPeriodicity.d6_pisot_eigen_action
pub fn build_dec_complex(mut pts: Vec<[f64; 3]>, r_int: f64, name: &'static str) -> DecComplex {
    sort_points_deterministic(&mut pts);
    let n_pts = pts.len();
    let is_int_v: Vec<bool> = pts.iter().map(|p| vnorm(*p) <= r_int).collect();
    let int_v: Vec<usize> = (0..n_pts).filter(|&i| is_int_v[i]).collect();
    let n_v = int_v.len();

    // 扁平零配置 VoronoiScratch ＋ 唯讀 CSR 3D 網格：只抽 vol/diag/(nb,area,l)，
    // 不再配置 2D 面；最後由 terms 重建內域邊與 star1。
    let mut scratch = VoronoiScratch::new();
    let voronoi = build_voronoi_cells_serial(&pts, &int_v, &mut scratch);

    let mut v_to_int = vec![usize::MAX; n_pts];
    for (local, &global) in int_v.iter().enumerate() {
        v_to_int[global] = local;
    }
    let mut edge_area_acc: HashMap<(usize, usize), (f64, usize)> = HashMap::new();
    for local in 0..n_v {
        let gi = int_v[local];
        let lo = voronoi.terms_ptr[local] as usize;
        let hi = voronoi.terms_ptr[local + 1] as usize;
        for &(neighbor, area, _) in &voronoi.terms[lo..hi] {
            let j = neighbor as usize;
            let ekey = if gi < j { (gi, j) } else { (j, gi) };
            let entry = edge_area_acc.entry(ekey).or_insert((0.0, 0));
            entry.0 += area;
            entry.1 += 1;
        }
    }
    let mut edges: Vec<(usize, usize)> = edge_area_acc
        .iter()
        .filter(|(&(u, v), &(asum, cnt))| is_int_v[u] && is_int_v[v] && (asum / cnt as f64) > 1e-11)
        .map(|(&e, _)| e)
        .collect();
    edges.sort();
    let mut star1 = Vec::with_capacity(edges.len());
    for &(u, v) in &edges {
        let (asum, cnt) = edge_area_acc[&(u, v)];
        let area = asum / cnt as f64;
        let l = vnorm(vsub(pts[v], pts[u]));
        star1.push(area / l);
    }

    let pos = int_v.iter().map(|&i| pts[i]).collect::<Vec<_>>();
    let vol = int_v
        .iter()
        .map(|&i| voronoi.star0_all[i])
        .collect::<Vec<_>>();
    let mean_coord = if n_v > 0 {
        2.0 * edges.len() as f64 / n_v as f64
    } else {
        0.0
    };
    DecComplex {
        name,
        pos,
        vol,
        edges,
        star1,
        diag_sum: voronoi.diag_sum_int,
        div_err: voronoi.max_div_err,
        mean_coord,
    }
}

/// 空間雜湊頂點合併器（來源 VertexMerger，phase4_7:415-461）。
///
/// 以精確歐氏容差 1e-7 識別相鄰 Voronoi 胞腔共享的頂點。
struct VertexMerger {
    cell_size: f64,
    tol2: f64,
    verts: Vec<[f64; 3]>,
    buckets: HashMap<(i64, i64, i64), Vec<usize>>,
}

impl VertexMerger {
    fn new(tol: f64) -> Self {
        Self {
            cell_size: tol * 20.0,
            tol2: tol * tol,
            verts: Vec::new(),
            buckets: HashMap::new(),
        }
    }

    fn key(&self, p: [f64; 3]) -> (i64, i64, i64) {
        (
            (p[0] / self.cell_size).floor() as i64,
            (p[1] / self.cell_size).floor() as i64,
            (p[2] / self.cell_size).floor() as i64,
        )
    }

    fn get_or_insert(&mut self, p: [f64; 3]) -> usize {
        let (gx, gy, gz) = self.key(p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(list) = self.buckets.get(&(gx + dx, gy + dy, gz + dz)) {
                        for &id in list {
                            if vnorm2(vsub(self.verts[id], p)) <= self.tol2 {
                                return id;
                            }
                        }
                    }
                }
            }
        }
        let id = self.verts.len();
        self.verts.push(p);
        self.buckets.entry((gx, gy, gz)).or_default().push(id);
        id
    }
}

/// 完整 3D Primal-Dual DEC 複形（來源 FullDecComplex，phase4_7:463-498；
/// 本版僅保留 snapshot 所需之 2-cell 資料與幾何自檢欄位）。
#[derive(Debug, Clone)]
pub struct FullDecComplex {
    /// 全部（含外殼）正典點座標。
    pub points: Vec<[f64; 3]>,
    /// 內域標記（|p| <= r_int）。
    pub is_int_v: Vec<bool>,
    /// 內域全域索引（正典排序下為前綴）。
    pub int_v: Vec<usize>,
    /// star0：Voronoi 胞腔體積（外殼預設 1.0，與來源相同）。
    pub star0: Vec<f64>,
    /// 活動內域邊 (u, v)，強制 u < v。
    pub edges: Vec<(usize, usize)>,
    /// star1 = A_e / l_e。
    pub star1: Vec<f64>,
    /// 每內域頂點**含邊界** Voronoi 對角項：Σ over 該點所有 Voronoi 面的
    /// area / |p_i - p_j|（順序與 int_v 一致；鄰居 j 可為外殼點）。
    ///
    /// 此量與 `build_dec_complex` 的 `DecComplex.diag_sum` 同源（皆由
    /// `accumulate_edges` 的 `tables.diag_sum` 映射而來），供 Paper 5 Dirac
    /// 對角使用；`star1` 只涵蓋內域-內域邊，故不含邊界貢獻。
    pub diag_sum: Vec<f64>,
    /// 每內域頂點**含邊界鄰居**的視窗加權 Voronoi 對角項：
    /// `Σ over ALL Voronoi 面鄰居 sqrt(W_i W_j)・area / |p_i - p_j|`
    /// （順序與 `int_v` / `diag_sum` 一致；鄰居可為外殼點）。
    ///
    /// `None` 表示呼叫端未提供視窗資料（`build_full_dec_complex`）；
    /// `build_full_dec_complex_weighted` 一律填入。
    pub diag_sum_weighted: Option<Vec<f64>>,
    /// 每條活動邊的 Voronoi 面單位法向量（供度規背景星算子轉換）。
    pub edge_normal: Vec<[f64; 3]>,
    /// 每個原始面（2-cell）之活動邊 (edge_id, orientation)，
    /// orientation = +1 表示面環行進方向與 u -> v 同向。
    pub face_int_edges: Vec<Vec<(usize, f64)>>,
    /// 每個原始面之對偶邊向量 q_b - q_a（供度規背景星算子轉換）。
    pub face_dual_vec: Vec<[f64; 3]>,
    /// star2 = |e*_f| / |f|。
    pub star2: Vec<f64>,
    /// Voronoi 散度閉合誤差最大值（Paper 5 G1）。
    pub max_div_err: f64,
    /// star1 最小值（正值驗證用）。
    pub min_star1: f64,
    /// 共圓平面性最大誤差（數值自檢）。
    pub max_coplanar_err: f64,
}

/// 來源：phase4_7/e8_phase7_2_common_lightcone.rs:500（build_full_dec_complex）。
///
/// 提供 2-cell（face_int_edges / star2）與對偶幾何；與 build_dec_complex
/// 共用同一套 build_voronoi_cells 與 accumulate_edges，入口先做正典排序。
pub fn build_full_dec_complex(mut points: Vec<[f64; 3]>, r_int: f64) -> FullDecComplex {
    sort_points_deterministic(&mut points);
    build_full_dec_complex_sorted(points, r_int, None)
}

/// 與 [`build_full_dec_complex`] 相同，但額外計算含外殼鄰居的視窗加權對角項
/// [`FullDecComplex::diag_sum_weighted`]（C-1 Stage 1 幾何 DSI／方案 A 的唯一真值來源）。
///
/// `r_perp_all[i]` 為輸入點 i 的**物理內空間半徑** ||g^{-1/2}(x_perp - c_perp)||
/// （可含外殼點——外殼點仍在內空間視窗內，故 W 有定義）；本函式以與 engine
/// 共用的 [`window_weight`] 算出全部點的 W_i，再於 `accumulate_edges` 內
/// 同步累加 Σ over ALL Voronoi 面鄰居 sqrt(W_u W_v)・area/|p_u - p_v|。
///
/// points 與 r_perp_all 會以同一正典全序排序（與 `sort_points_deterministic`
/// 結果一致），回傳點/邊/面索引與 [`build_full_dec_complex`] 完全相同。
///
/// Panics：`points.len() != r_perp_all.len()`（呼叫端契約，engine 恆滿足）。
pub fn build_full_dec_complex_weighted(
    mut points: Vec<[f64; 3]>,
    mut r_perp_all: Vec<f64>,
    r_int: f64,
    window: WindowSpec,
) -> FullDecComplex {
    assert_eq!(
        points.len(),
        r_perp_all.len(),
        "r_perp_all must cover every input point (including the shell)"
    );
    sort_points_with_r_perp(&mut points, &mut r_perp_all);
    let weights: Vec<f64> = r_perp_all
        .iter()
        .map(|&r| window_weight(window.kind, window.w0, window.sigma_w, r))
        .collect();
    build_full_dec_complex_sorted(points, r_int, Some(weights))
}

/// 物理座標 Voronoi＋橢球內域：`points` 為 `y = S x`、`is_int` 為座標空間 `|x| <= r_int`。
///
/// 與 [`build_full_dec_complex_weighted`] 同源，只多帶入外部內域遮罩（硬核或橢球）。
pub fn build_full_dec_complex_weighted_ellipsoid(
    mut points: Vec<[f64; 3]>,
    mut r_perp_all: Vec<f64>,
    mut is_int: Vec<bool>,
    window: WindowSpec,
) -> FullDecComplex {
    assert_eq!(points.len(), r_perp_all.len());
    assert_eq!(points.len(), is_int.len());
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|&a, &b| point_cmp(&points[a], &points[b]));
    let sorted_points: Vec<[f64; 3]> = order.iter().map(|&i| points[i]).collect();
    let sorted_r: Vec<f64> = order.iter().map(|&i| r_perp_all[i]).collect();
    let sorted_int: Vec<bool> = order.iter().map(|&i| is_int[i]).collect();
    points = sorted_points;
    r_perp_all = sorted_r;
    is_int = sorted_int;
    let weights: Vec<f64> = r_perp_all
        .iter()
        .map(|&r| window_weight(window.kind, window.w0, window.sigma_w, r))
        .collect();
    build_full_dec_complex_sorted_masked(points, None, Some(weights), Some(&is_int))
}

/// 與 `sort_points_deterministic` 使用同一 `point_cmp` 全序，並同步重排輔助陣列。
///
/// `point_cmp` 為嚴格全序（|p|^2, x, y, z），故以索引排序後 gather 的點序列
/// 與直接排序點序列逐位元一致；輔助陣列（每點 r_perp）隨同一置換搬移。
/// 檢查點集是否已依 `point_cmp` 遞增排序（O(n)，供跳過重複排序）。
fn points_are_point_cmp_sorted(points: &[[f64; 3]]) -> bool {
    points
        .windows(2)
        .all(|w| point_cmp(&w[0], &w[1]) != core::cmp::Ordering::Greater)
}

fn sort_points_with_r_perp(points: &mut [[f64; 3]], r_perp: &mut [f64]) {
    let mut order: Vec<usize> = (0..points.len()).collect();
    order.sort_by(|&a, &b| point_cmp(&points[a], &points[b]));
    let sorted_points: Vec<[f64; 3]> = order.iter().map(|&i| points[i]).collect();
    let sorted_r_perp: Vec<f64> = order.iter().map(|&i| r_perp[i]).collect();
    points.copy_from_slice(&sorted_points);
    r_perp.copy_from_slice(&sorted_r_perp);
}

/// Stage-1（ln(phi)-DSI）專用精簡 DEC 核心：只保留 `star0` 與對角項所需資料。
///
/// E8SIM-10P：Stage 1 的觀測量 `Q_geom` 只需要 `star0` 與 `diag_sum_weighted`
/// （分子分母），不需要 2D 面 / star2 / star1（省下 build_full_dec_complex 的
/// 對偶邊反查與面排序成本）。本型別與 `build_full_dec_complex_weighted` 共用
/// `build_voronoi_cells` 與同一正典排序，故 `star0`、`diag_sum` 逐位元相同；
/// 加權對角由 [`Stage1DecCore::diag_sum_weighted`] 以**相同的累加順序與運算式**
/// `(w_i * w_j).sqrt() * area / l` 重現，結果與完整版逐位元一致。
///
/// 契約：`points.len() == r_perp_all.len()`（與加權完整版相同）。
pub struct Stage1DecCore {
    points: Vec<[f64; 3]>,
    int_v: Vec<usize>,
    star0_all: Vec<f64>,
    diag_sum_int: Vec<f64>,
    /// 扁平 CSR 對角項：(neighbor, area, l)，由 terms_ptr 切段（零內層 Vec 配置）。
    terms_ptr: Vec<u32>,
    terms: Vec<(u32, f64, f64)>,
    r_perp_all: Vec<f64>,
    max_div_err: f64,
    fallback_count: usize,
    fast_skip_count: usize,
}

impl Stage1DecCore {
    /// 正典排序後的全部點（含外殼）。
    pub fn points(&self) -> &[[f64; 3]] {
        &self.points
    }

    /// 內域全域索引（正典排序下為前綴）。
    pub fn int_v(&self) -> &[usize] {
        &self.int_v
    }

    /// `star0`（外殼預設 1.0，與 `build_full_dec_complex` 相同口徑）。
    pub fn star0_all(&self) -> &[f64] {
        &self.star0_all
    }

    /// 內域順序的非加權對角 Σ area/|p_i-p_j|（與 `accumulate_edges` 同式同序）。
    pub fn diag_sum_int(&self) -> &[f64] {
        &self.diag_sum_int
    }

    /// 每點（含外殼）的物理內空間半徑 ||g^{-1/2}(x_perp - c_perp)||（正典排序後）。
    pub fn r_perp_all(&self) -> &[f64] {
        &self.r_perp_all
    }

    /// Voronoi 散度閉合誤差最大值（Stage 0 閘門值）。
    pub fn max_div_err(&self) -> f64 {
        self.max_div_err
    }

    /// 逐細胞的 `(neighbor, area, l)` 扁平 CSR（Stage 1 內部結構）。
    pub fn terms(&self) -> &[(u32, f64, f64)] {
        &self.terms
    }

    /// 每個內域頂點（同 `int_v` 順序）的視窗加權對角**原始累加值**
    /// `Σ sqrt(W_i W_j) area / l`（未乘呼叫端的度規 par_scale）。
    ///
    /// 累加順序與 `accumulate_edges` 完全一致（每個頂點按 Voronoi 面順序），
    /// 且只含 `l > 1e-12` 的面，與完整版逐位元一致。
    pub fn diag_sum_weighted(&self, window: WindowSpec) -> Vec<f64> {
        let weights = self.window_weights(window);
        self.diag_sum_weighted_with_weights(&weights)
    }

    /// 全部點（含外殼）的視窗權重 W(r_perp)（長度 = points.len()）。
    pub fn window_weights(&self, window: WindowSpec) -> Vec<f64> {
        self.r_perp_all
            .iter()
            .map(|&r| window_weight(window.kind, window.w0, window.sigma_w, r))
            .collect()
    }

    /// 以已算好的權重累加視窗加權對角（避免同一組 W 被重算多次）。
    ///
    /// 累加順序與算式與完整版逐位元一致：每個內域頂點按 Voronoi 面順序累加
    /// `(w_i * w_j).sqrt() * area / l`，只含 `l > 1e-12` 的面。
    pub fn diag_sum_weighted_with_weights(&self, weights: &[f64]) -> Vec<f64> {
        let mut out = Vec::with_capacity(self.int_v.len());
        for (local, &i) in self.int_v.iter().enumerate() {
            let w_i = weights[i];
            let mut acc = 0.0_f64;
            let lo = self.terms_ptr[local] as usize;
            let hi = self.terms_ptr[local + 1] as usize;
            for &(j, area, l) in &self.terms[lo..hi] {
                acc += (w_i * weights[j as usize]).sqrt() * area / l;
            }
            out.push(acc);
        }
        out
    }

    /// 兩段式查詢第二段（大細胞回退）被觸發的細胞數（證據用）。
    pub fn fallback_count(&self) -> usize {
        self.fallback_count
    }

    /// 裁切前置快篩（`!any_outside`）提前返回的次數（證據用）。
    pub fn fast_skip_count(&self) -> usize {
        self.fast_skip_count
    }
}

/// Stage 1 專用 Voronoi 輸出（扁平 CSR；內層零 Vec 配置）。
struct Stage1Voronoi {
    star0_all: Vec<f64>,
    diag_sum_int: Vec<f64>,
    terms_ptr: Vec<u32>,
    terms: Vec<(u32, f64, f64)>,
    max_div_err: f64,
    fallback_count: usize,
    fast_skip_count: usize,
}

/// 純單執行緒、零 Arc／零 `thread::spawn` 的 Stage 1 Voronoi 建構（改動 A）。
///
/// 外層 `pool_geom` 已對 (幾何組 × 尺度) 吃滿核心，此處不再生執行緒；每個細胞
/// 以 `VoronoiScratch` 的扁平雙緩衝完成裁切，並以扁平 CSR 3D 網格做兩段式鄰居
/// 查詢（改動 B/C）。輸出與 `build_voronoi_cells` + 原本的逐細胞抽出逐位元相同。
fn build_voronoi_cells_serial(
    points: &[[f64; 3]],
    int_v: &[usize],
    scratch: &mut VoronoiScratch,
) -> Stage1Voronoi {
    let n_pts = points.len();
    let mut star0_all = vec![1.0_f64; n_pts];
    let mut diag_sum_int = Vec::with_capacity(int_v.len());
    let mut terms: Vec<(u32, f64, f64)> = Vec::new();
    let mut terms_ptr: Vec<u32> = Vec::with_capacity(int_v.len() + 1);
    terms_ptr.push(0);
    let mut max_div_err = 0.0_f64;
    scratch.fallback_count = 0;
    scratch.fast_skip_count = 0;
    if int_v.is_empty() || points.is_empty() {
        return Stage1Voronoi {
            star0_all,
            diag_sum_int,
            terms_ptr,
            terms,
            max_div_err,
            fallback_count: 0,
            fast_skip_count: 0,
        };
    }
    scratch.build_grid(points);
    for &i in int_v {
        let pi = points[i];
        scratch.reset_cube(pi, 2.6);
        let mut cur_max_r2 = scratch.max_radius2(pi);
        // 第一段：3x3x3 桶內 d2 < R1_SQ（數學上完整，見 collect_neighbors_two_pass）。
        scratch.collect_neighbors_two_pass(points, i, 0);
        scratch.sort_dist_idx();
        let mut broke = false;
        let first_len = scratch.dist_idx.len();
        for index in 0..first_len {
            let (d2, j) = scratch.dist_idx[index];
            if d2 > 4.0 * cur_max_r2 + 1e-8 {
                broke = true;
                break;
            }
            let pj = points[j];
            // 零 sqrt 的 AABB 拒斥：極遠角點仍在中垂面內側 -> 必然 !any_outside。
            let diff = vsub(pj, pi);
            let far = [
                if diff[0] >= 0.0 {
                    scratch.bbox_max[0]
                } else {
                    scratch.bbox_min[0]
                },
                if diff[1] >= 0.0 {
                    scratch.bbox_max[1]
                } else {
                    scratch.bbox_min[1]
                },
                if diff[2] >= 0.0 {
                    scratch.bbox_max[2]
                } else {
                    scratch.bbox_min[2]
                },
            ];
            if vdot(vsub(far, pi), diff) <= 0.5 * d2 - 1e-9 {
                continue;
            }
            if scratch.clip_halfspace_flat(pi, vscale(vadd(pi, pj), 0.5), vunit(vsub(pj, pi)), j) {
                cur_max_r2 = scratch.cur_max_r2();
            }
        }
        // 第二段（大細胞回退）：僅當 4*r2 + 1e-8 >= R1_SQ 時，才可能還有
        // R1_SQ <= d2 < 25 的點切得到；5x5x5 桶完整覆蓋 d2 < 25。
        if !broke && 4.0 * cur_max_r2 + 1e-8 >= R1_SQ {
            scratch.fallback_count += 1;
            scratch.collect_neighbors_two_pass(points, i, 1);
            scratch.sort_dist_idx();
            let second_len = scratch.dist_idx.len();
            for index in 0..second_len {
                let (d2, j) = scratch.dist_idx[index];
                if d2 > 4.0 * cur_max_r2 + 1e-8 {
                    break;
                }
                let pj = points[j];
                if scratch.clip_halfspace_flat(
                    pi,
                    vscale(vadd(pi, pj), 0.5),
                    vunit(vsub(pj, pi)),
                    j,
                ) {
                    cur_max_r2 = scratch.cur_max_r2();
                }
            }
        }
        let mut diag_acc = 0.0_f64;
        let (vol, div_v) = scratch.extract_cell_stage1(points, i, &mut terms, &mut diag_acc);
        star0_all[i] = vol;
        diag_sum_int.push(diag_acc);
        terms_ptr.push(terms.len() as u32);
        // 與原版 max_div_err.max(de) 等價（NaN 一律被忽略）。
        let div_err = vnorm(div_v) / vol.powf(2.0 / 3.0);
        if div_err > max_div_err {
            max_div_err = div_err;
        }
    }
    Stage1Voronoi {
        star0_all,
        diag_sum_int,
        terms_ptr,
        terms,
        max_div_err,
        fallback_count: scratch.fallback_count,
        fast_skip_count: scratch.fast_skip_count,
    }
}

/// 建構 Stage-1 精簡核心：與 `build_full_dec_complex_weighted` 同源排序與 Voronoi
/// 核心，但跳過 2D 面 / star2 / star1。`r_perp_all` 與 `points` 以同一正典全序排序。
pub fn build_stage1_dec_core(
    points: Vec<[f64; 3]>,
    r_perp_all: Vec<f64>,
    r_int: f64,
) -> Stage1DecCore {
    let mut scratch = VoronoiScratch::new();
    build_stage1_dec_core_with_scratch(points, r_perp_all, r_int, &mut scratch)
}

/// 與 `build_stage1_dec_core` 相同，但由呼叫端提供可跨幾何複用的工作區
/// （Stage 1 批次：每個 (幾何組, 尺度) 任務一份 `map_init` scratch）。
pub fn build_stage1_dec_core_with_scratch(
    mut points: Vec<[f64; 3]>,
    mut r_perp_all: Vec<f64>,
    r_int: f64,
    scratch: &mut VoronoiScratch,
) -> Stage1DecCore {
    assert_eq!(
        points.len(),
        r_perp_all.len(),
        "r_perp_all must cover every input point (including the shell)"
    );
    // `generate_e8_h3_lattice` 已依 point_cmp 排序；先 O(n) 檢查，避免重複 O(n log n) 排序。
    if !points_are_point_cmp_sorted(&points) {
        sort_points_with_r_perp(&mut points, &mut r_perp_all);
    }
    let n_pts = points.len();
    let is_int_v: Vec<bool> = points.iter().map(|p| vnorm(*p) <= r_int).collect();
    let int_v: Vec<usize> = (0..n_pts).filter(|&i| is_int_v[i]).collect();
    let voronoi = build_voronoi_cells_serial(&points, &int_v, scratch);
    Stage1DecCore {
        points,
        int_v,
        star0_all: voronoi.star0_all,
        diag_sum_int: voronoi.diag_sum_int,
        terms_ptr: voronoi.terms_ptr,
        terms: voronoi.terms,
        r_perp_all,
        max_div_err: voronoi.max_div_err,
        fallback_count: voronoi.fallback_count,
        fast_skip_count: voronoi.fast_skip_count,
    }
}

/// 已排序點雲的完整 DEC 建構（唯二入口的共用實作）。
fn build_full_dec_complex_sorted(
    points: Vec<[f64; 3]>,
    r_int: f64,
    weights: Option<Vec<f64>>,
) -> FullDecComplex {
    build_full_dec_complex_sorted_masked(points, Some(r_int), weights, None)
}

fn build_full_dec_complex_sorted_masked(
    points: Vec<[f64; 3]>,
    r_int: Option<f64>,
    weights: Option<Vec<f64>>,
    is_int_override: Option<&[bool]>,
) -> FullDecComplex {
    let n_pts = points.len();
    let is_int_v: Vec<bool> = match is_int_override {
        Some(mask) => mask.to_vec(),
        None => {
            let r = r_int.expect("r_int required without explicit interior mask");
            points.iter().map(|p| vnorm(*p) <= r).collect()
        }
    };
    let int_v: Vec<usize> = (0..n_pts).filter(|&i| is_int_v[i]).collect();

    let (star0_all, cell_faces, max_div_err) = build_voronoi_cells(&points, &int_v);
    let tables = accumulate_edges(&points, &is_int_v, &cell_faces, &int_v, weights.as_deref());

    // 含邊界 Voronoi 對角項：tables 以全域點索引累加，此處依 int_v 映射到
    // 內域索引（順序與 int_v / pos 一致）。與 build_dec_complex 的 diag_int 同構。
    let mut v_to_int = vec![usize::MAX; n_pts];
    for (local, &global) in int_v.iter().enumerate() {
        v_to_int[global] = local;
    }
    let mut diag_int = vec![0.0_f64; int_v.len()];
    for &i in &int_v {
        diag_int[v_to_int[i]] = tables.diag_sum[i];
    }
    let diag_int_weighted = tables.diag_sum_weighted.map(|weighted| {
        let mut mapped = vec![0.0_f64; int_v.len()];
        for &i in &int_v {
            mapped[v_to_int[i]] = weighted[i];
        }
        mapped
    });

    // 建立全域點空間雜湊網格（供空球條件 O(1) 精確反查共圓原始頂點）。
    let grid_h = 1.5_f64;
    let mut pt_grid: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    for (idx, &p) in points.iter().enumerate() {
        let key = (
            (p[0] / grid_h).floor() as i64,
            (p[1] / grid_h).floor() as i64,
            (p[2] / grid_h).floor() as i64,
        );
        pt_grid.entry(key).or_default().push(idx);
    }

    // 步驟 2：彙整活動對偶 Voronoi 邊與見證內域頂點。
    let mut v_merger = VertexMerger::new(1e-8);
    let mut active_dual_edges: HashMap<(usize, usize), usize> = HashMap::new();
    for &i in &int_v {
        for (nb, _, _, verts) in &cell_faces[i] {
            let j = *nb;
            if is_int_v[j] && i < j {
                let m = verts.len();
                let vids: Vec<usize> = verts.iter().map(|&p| v_merger.get_or_insert(p)).collect();
                for k in 0..m {
                    let va = vids[k];
                    let vb = vids[(k + 1) % m];
                    if va == vb {
                        continue;
                    }
                    let de_key = if va < vb { (va, vb) } else { (vb, va) };
                    active_dual_edges.entry(de_key).or_insert(i);
                }
            }
        }
    }

    // 步驟 3：對每條對偶 Voronoi 邊 e* = (qa, qb)，以嚴格空球定義反查共圓頂點。
    let mut face_int_edges: Vec<Vec<(usize, f64)>> = Vec::new();
    let mut face_dual_vec: Vec<[f64; 3]> = Vec::new();
    let mut star2: Vec<f64> = Vec::new();
    let mut max_coplanar_err = 0.0_f64;

    let mut edge_map: HashMap<(usize, usize), usize> =
        HashMap::with_capacity(tables.edges.len() * 2);
    for (eid, &e) in tables.edges.iter().enumerate() {
        edge_map.insert(e, eid);
    }

    let mut dual_edge_keys: Vec<((usize, usize), usize)> = active_dual_edges.into_iter().collect();
    dual_edge_keys.sort_by_key(|&(k, _)| k);

    for ((va, vb), witness_u) in dual_edge_keys {
        let qa = v_merger.verts[va];
        let qb = v_merger.verts[vb];
        let dual_vec = vsub(qb, qa);
        let l_dual = vnorm(dual_vec);
        if l_dual <= 1e-10 {
            continue;
        }
        let n_hat = vscale(dual_vec, 1.0 / l_dual);

        // 精確空球半徑 R_a = |p_u - q_a|, R_b = |p_u - q_b|。
        let ra = vnorm(vsub(points[witness_u], qa));
        let rb = vnorm(vsub(points[witness_u], qb));
        let tol_r = 1e-5;

        let span = ((ra + tol_r) / grid_h).ceil() as i64;
        let gx0 = (qa[0] / grid_h).floor() as i64;
        let gy0 = (qa[1] / grid_h).floor() as i64;
        let gz0 = (qa[2] / grid_h).floor() as i64;

        let mut sites: Vec<usize> = Vec::with_capacity(8);
        for dx in -span..=span {
            for dy in -span..=span {
                for dz in -span..=span {
                    if let Some(bucket) = pt_grid.get(&(gx0 + dx, gy0 + dy, gz0 + dz)) {
                        for &s in bucket {
                            let da = vnorm(vsub(points[s], qa));
                            if (da - ra).abs() <= tol_r {
                                let db = vnorm(vsub(points[s], qb));
                                if (db - rb).abs() <= tol_r {
                                    sites.push(s);
                                }
                            }
                        }
                    }
                }
            }
        }
        if sites.len() < 3 {
            continue;
        }

        // 依右手定則繞著 n_hat 逆時針排序這 k 個共圓原始頂點。
        let mut centroid = vzero();
        for &s in &sites {
            centroid = vadd(centroid, points[s]);
        }
        centroid = vscale(centroid, 1.0 / sites.len() as f64);

        for &s in &sites {
            let copl = vdot(vsub(points[s], centroid), n_hat).abs();
            if copl > max_coplanar_err {
                max_coplanar_err = copl;
            }
        }

        let ref_v = if n_hat[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u_ax = vunit(vcross(n_hat, ref_v));
        let v_ax = vunit(vcross(n_hat, u_ax));

        sites.sort_by(|&a, &b| {
            let da = vsub(points[a], centroid);
            let db = vsub(points[b], centroid);
            vdot(da, v_ax)
                .atan2(vdot(da, u_ax))
                .partial_cmp(&vdot(db, v_ax).atan2(vdot(db, u_ax)))
                .unwrap()
        });

        let k = sites.len();
        let mut int_e: Vec<(usize, f64)> = Vec::new();
        for m in 0..k {
            let sa = sites[m];
            let sb = sites[(m + 1) % k];
            let (ekey, sgn) = if sa < sb {
                ((sa, sb), 1.0)
            } else {
                ((sb, sa), -1.0)
            };
            if let Some(&eid) = edge_map.get(&ekey) {
                int_e.push((eid, sgn));
            }
        }
        if int_e.is_empty() {
            continue;
        }

        let p0 = points[sites[0]];
        let mut area_vec = vzero();
        for m in 1..(k - 1) {
            let e1 = vsub(points[sites[m]], p0);
            let e2 = vsub(points[sites[m + 1]], p0);
            area_vec = vadd(area_vec, vcross(e1, e2));
        }
        let area_f = 0.5 * vdot(area_vec, n_hat);
        if area_f <= 1e-12 {
            continue;
        }

        face_int_edges.push(int_e);
        face_dual_vec.push(dual_vec);
        star2.push(l_dual / area_f);
    }

    FullDecComplex {
        points,
        is_int_v,
        int_v,
        star0: star0_all,
        edges: tables.edges,
        star1: tables.star1,
        diag_sum: diag_int,
        diag_sum_weighted: diag_int_weighted,
        edge_normal: tables.edge_normal,
        face_int_edges,
        face_dual_vec,
        star2,
        max_div_err,
        min_star1: tables.min_star1,
        max_coplanar_err,
    }
}

#[cfg(test)]
mod tests {
    use super::{generate_e8_h3_lattice, point_cmp, sort_points_deterministic};
    use std::cmp::Ordering;

    /// 正典比較器唯一性：sort_points_deterministic 與 generate_e8_h3_lattice
    /// 必須共用同一支 point_cmp，否則 SoA（coords_par/coords_perp/window_weight）
    /// 重排時會索引錯位。此測試以「對已排序輸出再排一次必須是 no-op」鎖定。
    #[test]
    fn canonical_point_comparator_is_shared_and_idempotent() {
        let sites = generate_e8_h3_lattice(7.0, 0.80, [0.0; 3]);
        assert!(!sites.is_empty());

        // 產生器輸出必須已依 point_cmp 嚴格非遞減。
        for pair in sites.windows(2) {
            assert_ne!(
                point_cmp(&pair[0].par, &pair[1].par),
                Ordering::Greater,
                "generate_e8_h3_lattice output violates point_cmp ordering"
            );
        }

        // sort_points_deterministic 使用同一比較器 => 對已排序序列為 no-op。
        let mut par: Vec<[f64; 3]> = sites.iter().map(|s| s.par).collect();
        sort_points_deterministic(&mut par);
        for (i, site) in sites.iter().enumerate() {
            assert_eq!(par[i], site.par, "comparator drift at index {i}");
        }
    }
}

// -----------------------------------------------------------------------------
// Function-level 微基準（E8SIM-14B / FN-2、FN-3；預設 ignore，手動 --ignored 執行）
// -----------------------------------------------------------------------------
#[cfg(test)]
mod function_level_bench {
    use super::*;
    use std::hint::black_box;
    use std::time::Instant;

    fn median(values: &mut [f64]) -> f64 {
        values.sort_by(|a, b| a.partial_cmp(b).unwrap());
        values[values.len() / 2]
    }

    /// 固定輸入：正典 E8 腔體點雲 + 內域索引（r_int = r_par_cut - 3 = 4.50）。
    fn canonical_points() -> (Vec<[f64; 3]>, Vec<usize>) {
        let sites = generate_e8_h3_lattice(7.50, 0.80, [0.0, 0.0, 0.0]);
        let mut points: Vec<[f64; 3]> = sites.iter().map(|site| site.par).collect();
        sort_points_deterministic(&mut points);
        let int_v: Vec<usize> = (0..points.len())
            .filter(|&i| vnorm(points[i]) <= 4.50)
            .collect();
        (points, int_v)
    }

    /// 單一切面：(plane_pt, unit_normal, neighbor)。
    type ClipPlane = ([f64; 3], [f64; 3], usize);

    /// 每個代表細胞的固定切面序列（最近 K 個鄰居，依原版 (d2) 穩定排序）。
    fn clip_plans(points: &[[f64; 3]], cells: &[usize], k: usize) -> Vec<(usize, Vec<ClipPlane>)> {
        let mut plans = Vec::new();
        for &i in cells {
            let pi = points[i];
            let mut neigh: Vec<(f64, usize)> = (0..points.len())
                .filter(|&j| j != i)
                .map(|j| (vnorm2(vsub(points[j], pi)), j))
                .filter(|&(d2, _)| d2 < 25.0)
                .collect();
            neigh.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let planes: Vec<ClipPlane> = neigh
                .iter()
                .take(k)
                .map(|&(_, j)| {
                    let pj = points[j];
                    (vscale(vadd(pi, pj), 0.5), vunit(vsub(pj, pi)), j)
                })
                .collect();
            plans.push((i, planes));
        }
        plans
    }

    /// FN-2 微基準：同一批細胞、固定切面序列，舊 ConvexPoly::clip_halfspace
    /// vs 新零配置扁平淡 clip_halfspace_flat（含 !any_outside 快篩與 Scratch 複用）。
    #[test]
    #[ignore = "function-level micro-benchmark: run with --ignored --nocapture"]
    fn fn2_clip_old_vs_flat_median() {
        let (points, int_v) = canonical_points();
        let cells: Vec<usize> = int_v.iter().take(20).copied().collect();
        let k = 16;
        let plans = clip_plans(&points, &cells, k);
        let reps = 40;
        let mut old_ms = Vec::with_capacity(reps);
        let mut flat_ms = Vec::with_capacity(reps);
        let mut scratch = VoronoiScratch::new();
        for _ in 0..reps {
            let t = Instant::now();
            for (i, planes) in &plans {
                let mut poly = ConvexPoly::cube(points[*i], 2.6);
                for &(plane, normal, j) in planes {
                    poly.clip_halfspace(plane, normal, j);
                }
                black_box(poly.max_radius2(points[*i]));
            }
            old_ms.push(t.elapsed().as_secs_f64() * 1e3);

            let t = Instant::now();
            for (i, planes) in &plans {
                scratch.reset_cube(points[*i], 2.6);
                for &(plane, normal, j) in planes {
                    scratch.clip_halfspace_flat(points[*i], plane, normal, j);
                }
                black_box(scratch.max_radius2(points[*i]));
            }
            flat_ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
        // Zone A src 禁輸出巨集（Gate 5）；微基準只斷言兩條路徑都完成，數字見證據檔。
        assert!(median(&mut old_ms).is_finite() && median(&mut flat_ms).is_finite());
    }

    /// FN-1 序列路徑（ConvexPoly + 每細胞配置）的單次建構參考實作。
    fn old_serial_build(points: &[[f64; 3]], int_v: &[usize]) -> f64 {
        let n_pts = points.len();
        let mut vol_all = vec![1.0_f64; n_pts];
        let mut max_div_err = 0.0_f64;
        let mut dist_idx: Vec<(f64, usize)> = Vec::new();
        for &i in int_v {
            let pi = points[i];
            dist_idx.clear();
            for (j, &pj) in points.iter().enumerate() {
                if j != i {
                    let d2 = vnorm2(vsub(pj, pi));
                    if d2 < 25.0 {
                        dist_idx.push((d2, j));
                    }
                }
            }
            dist_idx.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            let mut poly = ConvexPoly::cube(pi, 2.6);
            for &(d2, j) in &dist_idx {
                if d2 > 4.0 * poly.max_radius2(pi) + 1e-8 {
                    break;
                }
                let pj = points[j];
                poly.clip_halfspace(vscale(vadd(pi, pj), 0.5), vunit(vsub(pj, pi)), j);
            }
            let (vol, faces) = poly.extract_cell_data(pi);
            vol_all[i] = vol;
            let mut div_v = vzero();
            for (_, area, normal, _) in &faces {
                div_v = vadd(div_v, vscale(*normal, *area));
            }
            max_div_err = max_div_err.max(vnorm(div_v) / vol.powf(2.0 / 3.0));
        }
        max_div_err + vol_all.iter().sum::<f64>()
    }

    /// FN-2 微基準：單次 Stage 1 Voronoi 建構（舊 ConvexPoly 序列路徑 vs 新扁平零克隆）。
    #[test]
    #[ignore = "function-level micro-benchmark: run with --ignored --nocapture"]
    fn fn2_build_old_vs_flat_median() {
        let (points, int_v) = canonical_points();
        let reps = 9;
        let mut old_ms = Vec::with_capacity(reps);
        let mut flat_ms = Vec::with_capacity(reps);
        let mut scratch = VoronoiScratch::new();
        for _ in 0..reps {
            let t = Instant::now();
            black_box(old_serial_build(&points, &int_v));
            old_ms.push(t.elapsed().as_secs_f64() * 1e3);

            let t = Instant::now();
            let out = build_voronoi_cells_serial(&points, &int_v, &mut scratch);
            black_box(out.max_div_err + out.fast_skip_count as f64);
            flat_ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
        // Zone A src 禁輸出巨集（Gate 5）；微基準只斷言兩條路徑都完成，數字見證據檔。
        assert!(median(&mut old_ms).is_finite() && median(&mut flat_ms).is_finite());
    }

    /// FN-3 微基準：鄰居查詢。舊「全掃 + 穩定排 d2」vs 新「CSR 3D 網格 + 兩段式
    /// 收集 + (d2, j) 破平手排序」。兩側都只計收集/排序時間，裁切另計（同一真實序列）。
    #[test]
    #[ignore = "function-level micro-benchmark: run with --ignored --nocapture"]
    fn fn3_neighbors_fullscan_vs_grid_median() {
        let (points, int_v) = canonical_points();
        let reps = 15;
        let mut old_ms = Vec::with_capacity(reps);
        let mut new_ms = Vec::with_capacity(reps);
        let mut fallback_total = 0usize;

        for _ in 0..reps {
            // 舊：每細胞全掃 1,766 點（d2 < 25）+ 穩定排序。
            let t = Instant::now();
            let mut dist_idx: Vec<(f64, usize)> = Vec::new();
            let mut total = 0usize;
            for &i in &int_v {
                let pi = points[i];
                dist_idx.clear();
                for (j, &pj) in points.iter().enumerate() {
                    if j != i {
                        let d2 = vnorm2(vsub(pj, pi));
                        if d2 < 25.0 {
                            dist_idx.push((d2, j));
                        }
                    }
                }
                dist_idx.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                total += dist_idx.len();
            }
            black_box(total);
            old_ms.push(t.elapsed().as_secs_f64() * 1e3);

            // 新：建網格一次，之後兩段式收集 + (d2, j) 排序（回退與否由真實裁切決定）。
            let mut scratch = VoronoiScratch::new();
            scratch.build_grid(&points);
            let mut query_s = 0.0_f64;
            let mut fallback = 0usize;
            for &i in &int_v {
                let pi = points[i];
                scratch.reset_cube(pi, 2.6);
                let mut cur_max_r2 = scratch.max_radius2(pi);
                let tq = Instant::now();
                scratch.collect_neighbors_two_pass(&points, i, 0);
                scratch.sort_dist_idx();
                query_s += tq.elapsed().as_secs_f64();
                let first = scratch.dist_idx.len();
                let mut broke = false;
                for index in 0..first {
                    let (d2, j) = scratch.dist_idx[index];
                    if d2 > 4.0 * cur_max_r2 + 1e-8 {
                        broke = true;
                        break;
                    }
                    let pj = points[j];
                    if scratch.clip_halfspace_flat(
                        pi,
                        vscale(vadd(pi, pj), 0.5),
                        vunit(vsub(pj, pi)),
                        j,
                    ) {
                        cur_max_r2 = scratch.cur_max_r2();
                    }
                }
                if !broke && 4.0 * cur_max_r2 + 1e-8 >= R1_SQ {
                    fallback += 1;
                    let tq = Instant::now();
                    scratch.collect_neighbors_two_pass(&points, i, 1);
                    scratch.sort_dist_idx();
                    query_s += tq.elapsed().as_secs_f64();
                    let second = scratch.dist_idx.len();
                    for index in 0..second {
                        let (d2, j) = scratch.dist_idx[index];
                        if d2 > 4.0 * cur_max_r2 + 1e-8 {
                            break;
                        }
                        let pj = points[j];
                        if scratch.clip_halfspace_flat(
                            pi,
                            vscale(vadd(pi, pj), 0.5),
                            vunit(vsub(pj, pi)),
                            j,
                        ) {
                            cur_max_r2 = scratch.cur_max_r2();
                        }
                    }
                }
            }
            fallback_total = fallback;
            new_ms.push(query_s * 1e3);
        }
        // Zone A src 禁輸出巨集（Gate 5）；微基準只斷言兩條路徑都完成，數字見證據檔。
        assert!(median(&mut old_ms).is_finite() && median(&mut new_ms).is_finite());
        black_box(fallback_total);
    }
}

/// 一等公民網格種類（D6／Z3／Poisson 無序對照）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MeshKind {
    /// E8 -> H3 切投（`w0` 與相子 `c_perp`）。
    D6 { w0: f64, c_perp: [f64; 3] },
    /// 立方 Z3 等密度對照。
    CubicZ3,
    /// Poisson 無序 Voronoi（固定 SplitMix64 種子）。
    PoissonVoronoi { seed: u64 },
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn uniform01(state: &mut u64) -> f64 {
    (splitmix64(state) >> 11) as f64 / (1u64 << 53) as f64
}

/// 球內單位密度 Poisson 點雲（確定性、溫和最小間距 `d_min = 0.35`）。
pub fn generate_poisson_points(r_box_eff: f64, seed: u64) -> Vec<[f64; 3]> {
    let volume = 4.0 / 3.0 * PI * r_box_eff.powi(3);
    let target = volume.round().max(1.0) as usize;
    let d_min = 0.35_f64;
    let d_min2 = d_min * d_min;
    let r2 = r_box_eff * r_box_eff;
    let mut state = seed;
    let mut points: Vec<[f64; 3]> = Vec::with_capacity(target);
    let max_attempts = target.saturating_mul(1000).max(10_000);
    let mut attempts = 0usize;
    while points.len() < target && attempts < max_attempts {
        attempts += 1;
        let candidate = [
            (2.0 * uniform01(&mut state) - 1.0) * r_box_eff,
            (2.0 * uniform01(&mut state) - 1.0) * r_box_eff,
            (2.0 * uniform01(&mut state) - 1.0) * r_box_eff,
        ];
        if candidate[0] * candidate[0] + candidate[1] * candidate[1] + candidate[2] * candidate[2]
            > r2
        {
            continue;
        }
        if points.iter().any(|other| {
            let dx = other[0] - candidate[0];
            let dy = other[1] - candidate[1];
            let dz = other[2] - candidate[2];
            dx * dx + dy * dy + dz * dz < d_min2
        }) {
            continue;
        }
        points.push(candidate);
    }
    sort_points_deterministic(&mut points);
    points
}

/// 由 `MeshKind` 統一建構 DEC 複形（所有種類共用同一 Voronoi/DEC 管線）。
pub fn build_dec_for_mesh(kind: MeshKind, r_box_eff: f64, r_int: f64) -> DecComplex {
    match kind {
        MeshKind::D6 { w0, c_perp } => {
            let sites = generate_e8_h3_lattice(r_box_eff, w0, c_perp);
            let points = sites.into_iter().map(|site| site.par).collect();
            build_dec_complex(points, r_int, "mesh_d6")
        }
        MeshKind::CubicZ3 => build_dec_complex(generate_cubic_points(r_box_eff), r_int, "mesh_z3"),
        MeshKind::PoissonVoronoi { seed } => build_dec_complex(
            generate_poisson_points(r_box_eff, seed),
            r_int,
            "mesh_poisson",
        ),
    }
}
