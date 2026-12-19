//! 內稟四面體幾何：3x3 Gram 矩陣、零消去正弦二面角與精確解析導數。
//!
//! 局域 6 邊固定順序與對面映射見 [`LOCAL_EDGE_ENDPOINTS`] 與 [`OPPOSITE_FACES`]。
//! 二面角以 `atan2(sin, cos)` 取得，`sin` 由體積恆等式 `V = 2 A_i A_j sin(theta) / (3 l)`
//! 直接開根號得到，全程沒有 `sqrt(1 - cos^2)` 型式的相減，故極扁／極尖四面體仍保
//! 完整 FP64 精度。

use super::ReggeError;

/// 局域邊數。
pub const NUM_LOCAL_EDGES: usize = 6;

/// 局域 6 邊的固定端點順序（`e0=(0,1)`, `e1=(0,2)`, `e2=(0,3)`, `e3=(1,2)`, `e4=(1,3)`, `e5=(2,3)`）。
pub const LOCAL_EDGE_ENDPOINTS: [[usize; 2]; NUM_LOCAL_EDGES] =
    [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];

/// 局域邊 `k` 所夾的兩個對面 `(i, j)`。
pub const OPPOSITE_FACES: [[usize; 2]; NUM_LOCAL_EDGES] =
    [[2, 3], [1, 3], [1, 2], [0, 3], [0, 2], [0, 1]];

/// Gram 行列式的相對門檻（`det G > DET_RTOL * max(s)^3`）。
const DET_RTOL: f64 = 1e-15;

/// 單一四面體的內稟幾何量。
#[derive(Debug, Clone, PartialEq)]
pub struct SimplexGeom {
    /// `det G`（`G` 為以頂點 0 為原點的 3x3 Gram 矩陣）。
    pub det_g: f64,
    /// 3-體積 `sqrt(det G) / 6`。
    pub volume: f64,
    /// 4 個面（對面於頂點 `i`）的面積。
    pub face_areas: [f64; 4],
    /// 4x4 內法向 Gram 矩陣 `M_ij = grad(lambda_i) . grad(lambda_j)`（供 P1 FEM／Whitney）。
    pub face_gram_m: [[f64; 4]; 4],
    /// 6 個局域邊的內二面角 `theta_k in (0, pi)`。
    pub dihedrals: [f64; 6],
}

/// 對平方邊長 `s_m` 的精確解析導數。
#[derive(Debug, Clone, PartialEq)]
pub struct SimplexDerivs {
    /// `d ln det G / d s_m`。
    pub d_ln_det_ds: [f64; 6],
    /// `d V / d s_m`。
    pub d_vol_ds: [f64; 6],
    /// `d_theta_ds[k][m] = d theta_k / d s_m`。
    pub d_theta_ds: [[f64; 6]; 6],
}

// Lean4-Anchor: E8Simulator.ReggeGeometry.regular_tet_two_gram_det
// Lean4-Anchor: E8Simulator.ReggeGeometry.regular_tet_schlafli_symmetry
fn gram(s: &[f64; 6]) -> [[f64; 3]; 3] {
    [
        [s[0], 0.5 * (s[0] + s[1] - s[3]), 0.5 * (s[0] + s[2] - s[4])],
        [0.5 * (s[0] + s[1] - s[3]), s[1], 0.5 * (s[1] + s[2] - s[5])],
        [0.5 * (s[0] + s[2] - s[4]), 0.5 * (s[1] + s[2] - s[5]), s[2]],
    ]
}

/// `dG/ds_m`：對應 [`gram`] 的常數對稱矩陣。
fn gram_partial(m: usize) -> [[f64; 3]; 3] {
    let mut g = [[0.0_f64; 3]; 3];
    // 對角邊 s0=(0,1), s1=(0,2), s2=(0,3) 出現於 G00/G11/G22；
    // 交叉項 s3=(1,2), s4=(1,3), s5=(2,3) 只出現在對應的負半係數。
    match m {
        0 => {
            g[0][0] = 1.0;
            g[0][1] = 0.5;
            g[1][0] = 0.5;
            g[0][2] = 0.5;
            g[2][0] = 0.5;
        }
        1 => {
            g[1][1] = 1.0;
            g[0][1] = 0.5;
            g[1][0] = 0.5;
            g[1][2] = 0.5;
            g[2][1] = 0.5;
        }
        2 => {
            g[2][2] = 1.0;
            g[0][2] = 0.5;
            g[2][0] = 0.5;
            g[1][2] = 0.5;
            g[2][1] = 0.5;
        }
        3 => {
            g[0][1] = -0.5;
            g[1][0] = -0.5;
        }
        4 => {
            g[0][2] = -0.5;
            g[2][0] = -0.5;
        }
        _ => {
            g[1][2] = -0.5;
            g[2][1] = -0.5;
        }
    }
    g
}

fn det3(g: &[[f64; 3]; 3]) -> f64 {
    g[0][0] * (g[1][1] * g[2][2] - g[1][2] * g[2][1])
        - g[0][1] * (g[1][0] * g[2][2] - g[1][2] * g[2][0])
        + g[0][2] * (g[1][0] * g[2][1] - g[1][1] * g[2][0])
}

/// 對稱正定 3x3 的精確逆（伴隨矩陣除以行列式）。
fn inv3(g: &[[f64; 3]; 3], det: f64) -> [[f64; 3]; 3] {
    let c00 = g[1][1] * g[2][2] - g[1][2] * g[2][1];
    let c01 = -(g[1][0] * g[2][2] - g[1][2] * g[2][0]);
    let c02 = g[1][0] * g[2][1] - g[1][1] * g[2][0];
    let c10 = -(g[0][1] * g[2][2] - g[0][2] * g[2][1]);
    let c11 = g[0][0] * g[2][2] - g[0][2] * g[2][0];
    let c12 = -(g[0][0] * g[2][1] - g[0][1] * g[2][0]);
    let c20 = g[0][1] * g[1][2] - g[0][2] * g[1][1];
    let c21 = -(g[0][0] * g[1][2] - g[0][2] * g[1][0]);
    let c22 = g[0][0] * g[1][1] - g[0][1] * g[1][0];
    [
        [c00 / det, c10 / det, c20 / det],
        [c01 / det, c11 / det, c21 / det],
        [c02 / det, c12 / det, c22 / det],
    ]
}

fn mat3_mul(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let mut z = 0.0;
            for l in 0..3 {
                z += a[i][l] * b[l][j];
            }
            out[i][j] = z;
        }
    }
    out
}

/// 由 `K = G^{-1}` 擴展成 4x4 法向 Gram 矩陣 `M`（重心座標梯度內積）。
fn expand_k(k: &[[f64; 3]; 3]) -> [[f64; 4]; 4] {
    let mut m = [[0.0_f64; 4]; 4];
    for a in 0..3 {
        for b in 0..3 {
            m[a + 1][b + 1] = k[a][b];
        }
    }
    for b in 1..4 {
        let s = k[0][b - 1] + k[1][b - 1] + k[2][b - 1];
        m[0][b] = -s;
        m[b][0] = -s;
    }
    let mut z = 0.0;
    for row in k.iter() {
        for &value in row.iter() {
            z += value;
        }
    }
    m[0][0] = z;
    m
}

struct Core {
    det_g: f64,
    volume: f64,
    m: [[f64; 4]; 4],
    cos_t: [f64; 6],
    sin_t: [f64; 6],
}

fn core_from_s(s: &[f64; 6]) -> Result<Core, ReggeError> {
    let max_s = s.iter().cloned().fold(0.0_f64, f64::max);
    let mut valid = max_s.is_finite() && max_s > 0.0;
    for &v in s {
        valid = valid && v.is_finite() && v > 0.0;
    }
    if !valid {
        return Err(ReggeError::DegenerateSimplex { tet: 0, det_g: 0.0 });
    }
    let g = gram(s);
    let det_g = det3(&g);
    let sylvester = g[0][0] > 0.0 && g[0][0] * g[1][1] - g[0][1] * g[0][1] > 0.0;
    if !sylvester || det_g <= DET_RTOL * max_s * max_s * max_s || !det_g.is_finite() {
        return Err(ReggeError::DegenerateSimplex { tet: 0, det_g });
    }
    let k = inv3(&g, det_g);
    let m = expand_k(&k);
    let mut cos_t = [0.0_f64; 6];
    let mut sin_t = [0.0_f64; 6];
    for e in 0..6 {
        let i = OPPOSITE_FACES[e][0];
        let j = OPPOSITE_FACES[e][1];
        let denom = (m[i][i] * m[j][j]).sqrt();
        cos_t[e] = -m[i][j] / denom;
        sin_t[e] = (s[e] / (det_g * m[i][i] * m[j][j])).sqrt();
    }
    Ok(Core {
        det_g,
        volume: 0.5 * det_g.sqrt() / 3.0,
        m,
        cos_t,
        sin_t,
    })
}

fn geom_from_core(c: &Core) -> SimplexGeom {
    let mut face_areas = [0.0_f64; 4];
    for i in 0..4 {
        face_areas[i] = 0.5 * (c.det_g * c.m[i][i]).sqrt();
    }
    let mut dihedrals = [0.0_f64; 6];
    for e in 0..6 {
        dihedrals[e] = c.sin_t[e].atan2(c.cos_t[e]);
    }
    SimplexGeom {
        det_g: c.det_g,
        volume: c.volume,
        face_areas,
        face_gram_m: c.m,
        dihedrals,
    }
}

/// 計算單一四面體幾何（無導數）。
pub fn simplex_geom(s: [f64; 6]) -> Result<SimplexGeom, ReggeError> {
    let core = core_from_s(&s)?;
    Ok(geom_from_core(&core))
}

/// 計算單一四面體幾何與對 `s_m` 的精確解析導數。
pub fn simplex_geom_and_derivs(s: [f64; 6]) -> Result<(SimplexGeom, SimplexDerivs), ReggeError> {
    let core = core_from_s(&s)?;
    let geom = geom_from_core(&core);
    let g = gram(&s);
    let k = inv3(&g, core.det_g);
    let mut d_ln_det_ds = [0.0_f64; 6];
    let mut d_vol_ds = [0.0_f64; 6];
    let mut d_theta_ds = [[0.0_f64; 6]; 6];
    for m_idx in 0..6 {
        let dg = gram_partial(m_idx);
        let mut tr = 0.0;
        for (b, row) in k.iter().enumerate() {
            for (a, &value) in row.iter().enumerate() {
                tr += value * dg[a][b];
            }
        }
        d_ln_det_ds[m_idx] = tr;
        d_vol_ds[m_idx] = 0.5 * core.volume * tr;
        let mut neg_dg = [[0.0_f64; 3]; 3];
        for (a, row) in dg.iter().enumerate() {
            for (b, &value) in row.iter().enumerate() {
                neg_dg[a][b] = -value;
            }
        }
        let dk = mat3_mul(&mat3_mul(&k, &neg_dg), &k);
        let dm = expand_k(&dk);
        for e in 0..6 {
            let i = OPPOSITE_FACES[e][0];
            let j = OPPOSITE_FACES[e][1];
            let mii = core.m[i][i];
            let mjj = core.m[j][j];
            let dcos = -dm[i][j] / (mii * mjj).sqrt()
                - 0.5 * core.cos_t[e] * (dm[i][i] / mii + dm[j][j] / mjj);
            d_theta_ds[e][m_idx] = -dcos / core.sin_t[e];
        }
    }
    Ok((
        geom,
        SimplexDerivs {
            d_ln_det_ds,
            d_vol_ds,
            d_theta_ds,
        },
    ))
}
