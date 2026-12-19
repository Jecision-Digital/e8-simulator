//! 共用純量 DEC 幾何、位能、諧波投影與 3D 向量 helper。
//!
//! 所有 suites 只依賴此處；禁止套件間交叉引用。

use sim_geom::lattice::{
    build_dec_complex, generate_cubic_points, generate_e8_h3_lattice, DecComplex,
};

/// 實驗套件統一錯誤：library 公開 API 不 panic，一律以 `Result<_, SuiteError>` 回傳。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuiteError {
    /// DEC 幾何建構失敗。
    Geometry(String),
    /// 特徵值／奇異值求解失敗。
    Eigensolver(String),
    /// 輸入參數不合法。
    InvalidInput(String),
    /// 數值非有限或非正定。
    Numeric(String),
}

impl core::fmt::Display for SuiteError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Geometry(message) => write!(f, "geometry: {message}"),
            Self::Eigensolver(message) => write!(f, "eigensolver: {message}"),
            Self::InvalidInput(message) => write!(f, "invalid input: {message}"),
            Self::Numeric(message) => write!(f, "numeric: {message}"),
        }
    }
}

impl std::error::Error for SuiteError {}

/// 套件共用 `Result` 別名。
pub type SuiteResult<T> = Result<T, SuiteError>;

/// 三種中心勢。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Potential {
    /// HO4：0.0625 r² + 0.025 r⁴。
    Ho4,
    /// Woods–Saxon：-4.5/(1+exp((r-3.2)/0.5))。
    WoodsSaxon,
    /// 正則化庫侖：-8/sqrt(r²+0.25)。
    Coulomb,
    /// 連續體標度 HO4：V = (1/L²)[0.0625 (r/L)² + 0.025 (r/L)⁴]。
    Ho4Scaled(f64),
}

impl Potential {
    /// 名稱。
    pub fn name(self) -> &'static str {
        match self {
            Potential::Ho4 => "HO4",
            Potential::WoodsSaxon => "WS",
            Potential::Coulomb => "COUL",
            Potential::Ho4Scaled(_) => "HO4L",
        }
    }

    /// 位能值 V(r)。
    pub fn value(self, r: f64) -> f64 {
        match self {
            Potential::Ho4 => 0.0625 * r * r + 0.025 * r * r * r * r,
            Potential::WoodsSaxon => -4.5 / (1.0 + ((r - 3.2) / 0.5).exp()),
            Potential::Coulomb => -8.0 / (r * r + 0.25).sqrt(),
            Potential::Ho4Scaled(l) => {
                let q = r / l;
                (0.0625 * q * q + 0.025 * q * q * q * q) / (l * l)
            }
        }
    }
}

/// D6（E8→H3 切投）幾何；`c_perp` 為相子平移。
pub fn d6_geometry(r_cut: f64, c_perp: [f64; 3]) -> DecComplex {
    let pts = generate_e8_h3_lattice(r_cut, 0.80, c_perp)
        .into_iter()
        .map(|site| site.par)
        .collect::<Vec<_>>();
    build_dec_complex(pts, r_cut - 3.0, "c3_d6")
}

/// Z3 立方幾何（O_h 對稱）。
pub fn z3_geometry(r_cut: f64) -> DecComplex {
    build_dec_complex(generate_cubic_points(r_cut), r_cut - 3.0, "c3_z3")
}

pub fn vnorm(p: [f64; 3]) -> f64 {
    (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()
}

/// 單位向量（零向量回傳原向量，避免 NaN；呼叫端應先驗證）。
pub fn unit(p: [f64; 3]) -> [f64; 3] {
    let r = vnorm(p);
    if r == 0.0 {
        return p;
    }
    [p[0] / r, p[1] / r, p[2] / r]
}

/// 3D 內積。
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 3D 外積。
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// 實對稱哈密頓量（列優先 V×V）。`center` 為 Some 時以最近格點為勢能中心。
pub fn hamiltonian(dec: &DecComplex, pot: Potential, center: Option<[f64; 3]>) -> Vec<f64> {
    let n = dec.vol.len();
    let mut h = vec![0.0_f64; n * n];
    for u in 0..n {
        let r = match center {
            Some(c) => vnorm([
                dec.pos[u][0] - c[0],
                dec.pos[u][1] - c[1],
                dec.pos[u][2] - c[2],
            ]),
            None => vnorm(dec.pos[u]),
        };
        h[u * n + u] = dec.diag_sum[u] / dec.vol[u] + pot.value(r);
    }
    for (eid, &(u, v)) in dec.edges.iter().enumerate() {
        let off = -dec.star1[eid] / (dec.vol[u] * dec.vol[v]).sqrt();
        h[u * n + v] = off;
        h[v * n + u] = off;
    }
    h
}

fn poly(l: usize) -> Vec<Box<dyn Fn([f64; 3]) -> f64>> {
    match l {
        0 => vec![Box::new(|_p| 1.0)],
        1 => vec![Box::new(|p| p[0]), Box::new(|p| p[1]), Box::new(|p| p[2])],
        2 => vec![
            Box::new(|p| p[0] * p[1]),
            Box::new(|p| p[1] * p[2]),
            Box::new(|p| p[2] * p[0]),
            Box::new(|p| p[0] * p[0] - p[1] * p[1]),
            Box::new(|p| 3.0 * p[2] * p[2] - (p[0] * p[0] + p[1] * p[1] + p[2] * p[2])),
        ],
        _ => vec![
            Box::new(|p| p[0] * p[1] * p[2]),
            Box::new(|p| {
                p[0] * (5.0 * p[0] * p[0] - 3.0 * (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]))
            }),
            Box::new(|p| {
                p[1] * (5.0 * p[1] * p[1] - 3.0 * (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]))
            }),
            Box::new(|p| {
                p[2] * (5.0 * p[2] * p[2] - 3.0 * (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]))
            }),
            Box::new(|p| p[0] * (p[1] * p[1] - p[2] * p[2])),
            Box::new(|p| p[1] * (p[2] * p[2] - p[0] * p[0])),
            Box::new(|p| p[2] * (p[0] * p[0] - p[1] * p[1])),
        ],
    }
}

/// 多重態投影權重 P_l(k)（Gram–Schmidt 正交化後，對每個本徵向量 k）。
pub fn projection_weights(
    dec: &DecComplex,
    vecs: &[f64],
    n: usize,
    l: usize,
    scale: f64,
) -> Vec<f64> {
    // q_m[u] = poly_m(pos_u) * sqrt(vol_u) * exp(-r²/8)。
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for f in poly(l) {
        let mut q = vec![0.0_f64; n];
        for u in 0..n {
            let r2 = dec.pos[u][0] * dec.pos[u][0]
                + dec.pos[u][1] * dec.pos[u][1]
                + dec.pos[u][2] * dec.pos[u][2];
            q[u] = f(dec.pos[u]) * dec.vol[u].sqrt() * (-r2 / (8.0 * scale * scale)).exp();
        }
        for prev in &basis {
            let dot: f64 = q.iter().zip(prev.iter()).map(|(a, b)| a * b).sum();
            for (qi, pi) in q.iter_mut().zip(prev.iter()) {
                *qi -= dot * pi;
            }
        }
        let norm2: f64 = q.iter().map(|a| a * a).sum();
        if norm2 > 1.0e-24 {
            let inv = 1.0 / norm2.sqrt();
            for qi in &mut q {
                *qi *= inv;
            }
            basis.push(q);
        }
    }
    (0..n)
        .map(|k| {
            basis
                .iter()
                .map(|q| {
                    let mut acc = 0.0_f64;
                    for u in 0..n {
                        acc += q[u] * vecs[k * n + u];
                    }
                    acc * acc
                })
                .sum::<f64>()
        })
        .collect()
}

/// Poisson 無序網格幾何（C-3b 對照組；`seed` 固定可重現）。
pub fn poisson_geometry(r_cut: f64, seed: u64) -> DecComplex {
    sim_geom::lattice::build_dec_for_mesh(
        sim_geom::lattice::MeshKind::PoissonVoronoi { seed },
        r_cut,
        r_cut - 3.0,
    )
}
