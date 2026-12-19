//! 3D 單純形複形與共球多面體 Canonical Pulling 剖分。
//!
//! 建構流程（`from_points_delaunay`）：
//! 1. 站點以 [`sort_points_deterministic`] 正典排序並去除重合點；
//! 2. 對每個內域站點 `|p_i| <= r_int` 以 `ConvexPoly::cube` 裁切鄰站點半空間建 Voronoi 胞腔，
//!    收集所有 Voronoi 頂點候選（`CellFace.3` 面頂點已是全域座標，無需再加 `p_i`）；
//! 3. 以緊空球容差 `1e-7` 收集共球站點集 `S(q)`，並直接以排序後的 `S(q)` 去重；
//! 4. `|S(q)| > 4` 時以 `S(q)` 算術質心定向凸包面，再以 `v_min = min S(q)` 做 pulling 扇形剖分；
//! 5. 去重四面體後僅保留實際使用之頂點，保序壓縮重編號（確保歐拉特徵數正確）；
//! 6. 以三角形共享次數檢核流形並標記內域／深層內域邊。

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use crate::lattice::{
    generate_cubic_points, generate_e8_h3_lattice, sort_points_deterministic, ConvexPoly,
};
use sim_core::constants::ssot_papers::CANONICAL_W0;

use super::simplex::{LOCAL_EDGE_ENDPOINTS, NUM_LOCAL_EDGES};
use super::ReggeError;

/// Voronoi 裁切初始立方體半邊長（與 `lattice.rs` 既有核心一致）。
const VORONOI_CUBE_HALF: f64 = 2.6;
/// 共球站點容差（緊空球）。
const COSPHERICAL_TOL: f64 = 1e-7;
/// 重合站點容差（平方距離）。
const DUPLICATE_POINT_TOL2: f64 = 1e-14;
/// 凸包面共面容差。
const PLANE_TOL: f64 = 1e-9;
/// 共線三點門檻。
const COLLINEAR_TOL: f64 = 1e-10;
/// 鄰站點預篩（平方距離上限；超過者不可能切入半邊長 2.6 的胞腔）。
const NEIGHBOR_CUTOFF2: f64 = 81.0;

const TET_FACES: [[usize; 3]; 4] = [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]];

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f64; 3], k: f64) -> [f64; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm2(a: [f64; 3]) -> f64 {
    dot(a, a)
}
fn norm(a: [f64; 3]) -> f64 {
    norm2(a).sqrt()
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let n = norm(a);
    if n > 0.0 {
        scale(a, 1.0 / n)
    } else {
        a
    }
}

/// 3D 單純形複形（純內稟：建構後只保留拓撲與參考邊長）。
#[derive(Debug, Clone, PartialEq)]
pub struct SimplicialComplex {
    /// 實際出現於至少一顆四面體中的壓縮後頂點數。
    pub num_vertices: usize,
    /// 全域邊表（`u < v`，字典序）。
    pub edges: Vec<[usize; 2]>,
    /// 邊是否為內域鉸鏈（不屬於任何邊界三角形）。
    pub is_interior_edge: Vec<bool>,
    /// 邊是否為深層內域邊（所有 incident 四面體之 6 邊皆為內域邊）。
    pub is_deep_interior_edge: Vec<bool>,
    /// 四面體（4 頂點升序）。
    pub tets: Vec<[usize; 4]>,
    /// 每顆四面體對應的 6 條全域邊索引（對齊局域邊序）。
    pub tet_edges: Vec<[usize; 6]>,
    /// 不重複三角形總數 `F`。
    pub num_triangles: usize,
    /// 平直歐氏參考邊長。
    pub flat_lengths: Vec<f64>,
    /// CSR：每條邊的 incident 四面體起點。
    pub edge_tets_ptr: Vec<u32>,
    /// CSR：`(tet_id, local_edge_idx)`。
    pub edge_tets: Vec<(u32, u8)>,
}

impl SimplicialComplex {
    /// 邊數。
    pub fn num_edges(&self) -> usize {
        self.edges.len()
    }

    /// 四面體數。
    pub fn num_tets(&self) -> usize {
        self.tets.len()
    }

    /// 平直參考之對數邊長 `sigma_e = ln(ell_e)`。
    pub fn flat_sigma(&self) -> Vec<f64> {
        self.flat_lengths.iter().map(|l| l.ln()).collect()
    }

    /// 歐拉特徵數 `V - E + F - T`。
    pub fn euler_characteristic(&self) -> i64 {
        self.num_vertices as i64 - self.edges.len() as i64 + self.num_triangles as i64
            - self.tets.len() as i64
    }

    /// 正四面體（`V=4, E=6, F=4, T=1`）。
    pub fn regular_tetrahedron(edge_len: f64) -> Result<Self, ReggeError> {
        if !edge_len.is_finite() || edge_len <= 0.0 {
            return Err(ReggeError::InvalidParameter { what: "edge_len" });
        }
        Self::assemble(vec![[0, 1, 2, 3]], 4, |_, _| edge_len)
    }

    /// 5-cell（`S^3`，`V=5, E=10, F=10, T=5`，`chi = 0`）。
    pub fn five_cell_s3(edge_len: f64) -> Result<Self, ReggeError> {
        if !edge_len.is_finite() || edge_len <= 0.0 {
            return Err(ReggeError::InvalidParameter { what: "edge_len" });
        }
        let tets = vec![
            [1, 2, 3, 4],
            [0, 2, 3, 4],
            [0, 1, 3, 4],
            [0, 1, 2, 4],
            [0, 1, 2, 3],
        ];
        Self::assemble(tets, 5, |_, _| edge_len)
    }

    /// 由任意點集建 Delaunay 複形（`r_int` 為內域半徑，只對內域站點建胞腔）。
    pub fn from_points_delaunay(points: &[[f64; 3]], r_int: f64) -> Result<Self, ReggeError> {
        if !r_int.is_finite() || r_int <= 0.0 {
            return Err(ReggeError::InvalidParameter { what: "r_int" });
        }
        for p in points {
            if !p[0].is_finite() || !p[1].is_finite() || !p[2].is_finite() {
                return Err(ReggeError::InvalidParameter { what: "points" });
            }
        }
        let mut pts = points.to_vec();
        sort_points_deterministic(&mut pts);
        pts.dedup_by(|a, b| norm2(sub(*a, *b)) < DUPLICATE_POINT_TOL2);
        let n = pts.len();
        if n < 4 {
            return Err(ReggeError::EmptyComplex);
        }
        let r_int2 = r_int * r_int;
        let sites: Vec<usize> = (0..n).filter(|&i| norm2(pts[i]) <= r_int2).collect();
        if sites.is_empty() {
            return Err(ReggeError::EmptyComplex);
        }
        let mut candidates: Vec<[f64; 3]> = Vec::new();
        for &i in &sites {
            let pi = pts[i];
            let mut dist: Vec<(f64, usize)> = Vec::new();
            for (j, pj) in pts.iter().enumerate() {
                if j == i {
                    continue;
                }
                let d2 = norm2(sub(*pj, pi));
                if d2 <= NEIGHBOR_CUTOFF2 {
                    dist.push((d2, j));
                }
            }
            dist.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            let mut poly = ConvexPoly::cube(pi, VORONOI_CUBE_HALF);
            for &(d2, j) in &dist {
                if d2 > 4.0 * poly.max_radius2(pi) + 1e-8 {
                    break;
                }
                let pj = pts[j];
                poly.clip_halfspace(scale(add(pi, pj), 0.5), unit(sub(pj, pi)), j);
            }
            let (_vol, faces) = poly.extract_cell_data(pi);
            for face in faces {
                for v in face.3 {
                    candidates.push(v);
                }
            }
        }
        if candidates.is_empty() {
            return Err(ReggeError::EmptyComplex);
        }
        let mut seen: BTreeSet<Vec<usize>> = BTreeSet::new();
        let mut tets: Vec<[usize; 4]> = Vec::new();
        for q in candidates {
            let mut r_q = f64::INFINITY;
            for p in &pts {
                let d = norm(sub(q, *p));
                if d < r_q {
                    r_q = d;
                }
            }
            let mut s_set: Vec<usize> = Vec::new();
            for (idx, p) in pts.iter().enumerate() {
                if (norm(sub(q, *p)) - r_q).abs() < COSPHERICAL_TOL {
                    s_set.push(idx);
                }
            }
            if s_set.len() < 4 {
                continue;
            }
            if !seen.insert(s_set.clone()) {
                continue;
            }
            pull_triangulate(&pts, &s_set, &mut tets);
        }
        if tets.is_empty() {
            return Err(ReggeError::EmptyComplex);
        }
        tets.sort();
        tets.dedup();
        let mut used: Vec<usize> = tets.iter().flat_map(|t| t.iter().copied()).collect();
        used.sort_unstable();
        used.dedup();
        let mut old_to_new: BTreeMap<usize, usize> = BTreeMap::new();
        for (new, &old) in used.iter().enumerate() {
            old_to_new.insert(old, new);
        }
        let mut compact: Vec<[usize; 4]> = Vec::with_capacity(tets.len());
        for t in &tets {
            let mut nt = [0usize; 4];
            for k in 0..4 {
                match old_to_new.get(&t[k]) {
                    Some(&v) => nt[k] = v,
                    None => return Err(ReggeError::EmptyComplex),
                }
            }
            compact.push(nt);
        }
        compact.sort_unstable();
        compact.dedup();
        let positions: Vec<[f64; 3]> = used.iter().map(|&i| pts[i]).collect();
        let num_vertices = used.len();
        Self::assemble(compact, num_vertices, |u, v| {
            norm(sub(positions[u], positions[v]))
        })
    }

    /// 正典 `D6 -> H3` 點雲之 Delaunay 複形（`w_cut = CANONICAL_W0`，`r_int = r_cut - 3`）。
    pub fn from_d6(r_cut: f64, c_perp: [f64; 3]) -> Result<Self, ReggeError> {
        if !r_cut.is_finite() || r_cut <= 3.5 {
            return Err(ReggeError::InvalidParameter { what: "r_cut" });
        }
        for c in c_perp {
            if !c.is_finite() {
                return Err(ReggeError::InvalidParameter { what: "c_perp" });
            }
        }
        let sites = generate_e8_h3_lattice(r_cut, CANONICAL_W0, c_perp);
        let pts: Vec<[f64; 3]> = sites.iter().map(|s| s.par).collect();
        Self::from_points_delaunay(&pts, r_cut - 3.0)
    }

    /// 等密度 `Z^3` 對照點雲之 Delaunay 複形（`r_int = r_cut - 3`）。
    pub fn from_cubic_z3(r_cut: f64) -> Result<Self, ReggeError> {
        if !r_cut.is_finite() || r_cut <= 3.5 {
            return Err(ReggeError::InvalidParameter { what: "r_cut" });
        }
        let pts = generate_cubic_points(r_cut);
        Self::from_points_delaunay(&pts, r_cut - 3.0)
    }

    fn assemble(
        tets: Vec<[usize; 4]>,
        num_vertices: usize,
        len_of: impl Fn(usize, usize) -> f64,
    ) -> Result<Self, ReggeError> {
        if tets.is_empty() {
            return Err(ReggeError::EmptyComplex);
        }
        for t in &tets {
            if !(t[0] < t[1] && t[1] < t[2] && t[2] < t[3]) || t[3] >= num_vertices {
                return Err(ReggeError::InvalidParameter {
                    what: "tet vertex order",
                });
            }
        }
        let mut edge_set: BTreeSet<(usize, usize)> = BTreeSet::new();
        for t in &tets {
            for e in LOCAL_EDGE_ENDPOINTS {
                edge_set.insert((t[e[0]], t[e[1]]));
            }
        }
        let edges: Vec<[usize; 2]> = edge_set.iter().map(|&(u, v)| [u, v]).collect();
        let index: BTreeMap<(usize, usize), usize> = edge_set
            .iter()
            .enumerate()
            .map(|(i, &pair)| (pair, i))
            .collect();
        let mut tet_edges: Vec<[usize; NUM_LOCAL_EDGES]> = Vec::with_capacity(tets.len());
        for t in &tets {
            let mut te = [0usize; NUM_LOCAL_EDGES];
            for (k, e) in LOCAL_EDGE_ENDPOINTS.iter().enumerate() {
                match index.get(&(t[e[0]], t[e[1]])) {
                    Some(&eid) => te[k] = eid,
                    None => return Err(ReggeError::EmptyComplex),
                }
            }
            tet_edges.push(te);
        }
        let num_edges = edges.len();
        let mut flat_lengths = Vec::with_capacity(num_edges);
        for e in &edges {
            let l = len_of(e[0], e[1]);
            if !l.is_finite() || l <= 0.0 {
                return Err(ReggeError::DegenerateSimplex { tet: 0, det_g: 0.0 });
            }
            flat_lengths.push(l);
        }
        let mut tris: Vec<[usize; 3]> = Vec::with_capacity(4 * tets.len());
        for t in &tets {
            for f in TET_FACES {
                tris.push([t[f[0]], t[f[1]], t[f[2]]]);
            }
        }
        tris.sort_unstable();
        let mut unique_tris: Vec<[usize; 3]> = Vec::new();
        let mut tri_counts: Vec<u32> = Vec::new();
        let mut i = 0usize;
        while i < tris.len() {
            let mut j = i + 1;
            while j < tris.len() && tris[j] == tris[i] {
                j += 1;
            }
            let count = (j - i) as u32;
            if count > 2 {
                return Err(ReggeError::NonManifoldFace {
                    triangle: unique_tris.len(),
                    count,
                });
            }
            unique_tris.push(tris[i]);
            tri_counts.push(count);
            i = j;
        }
        let num_triangles = unique_tris.len();
        let mut is_interior_edge = vec![true; num_edges];
        for (ti, tri) in unique_tris.iter().enumerate() {
            if tri_counts[ti] != 1 {
                continue;
            }
            for (a, b) in [(tri[0], tri[1]), (tri[0], tri[2]), (tri[1], tri[2])] {
                if let Some(&eid) = index.get(&(a, b)) {
                    is_interior_edge[eid] = false;
                }
            }
        }
        let mut is_deep_interior_edge = vec![true; num_edges];
        for te in &tet_edges {
            let all_interior = te.iter().all(|&e| is_interior_edge[e]);
            if !all_interior {
                for &e in te {
                    is_deep_interior_edge[e] = false;
                }
            }
        }
        let mut per_edge = vec![0u32; num_edges];
        for te in &tet_edges {
            for &e in te {
                per_edge[e] += 1;
            }
        }
        let mut edge_tets_ptr = Vec::with_capacity(num_edges + 1);
        let mut acc = 0u32;
        edge_tets_ptr.push(0);
        for &c in &per_edge {
            acc += c;
            edge_tets_ptr.push(acc);
        }
        let mut cursor = edge_tets_ptr[..num_edges].to_vec();
        let mut edge_tets = vec![(0u32, 0u8); acc as usize];
        for (tid, te) in tet_edges.iter().enumerate() {
            for (k, &e) in te.iter().enumerate() {
                let slot = cursor[e] as usize;
                edge_tets[slot] = (tid as u32, k as u8);
                cursor[e] += 1;
            }
        }
        Ok(Self {
            num_vertices,
            edges,
            is_interior_edge,
            is_deep_interior_edge,
            tets,
            tet_edges,
            num_triangles,
            flat_lengths,
            edge_tets_ptr,
            edge_tets,
        })
    }
}

fn facet_normal(pts: &[[f64; 3]], facet: &[usize], c_s: &[f64; 3]) -> Option<[f64; 3]> {
    let pa = pts[facet[0]];
    for b in 1..facet.len() {
        for c in (b + 1)..facet.len() {
            let raw = cross(sub(pts[facet[b]], pa), sub(pts[facet[c]], pa));
            let n = norm(raw);
            if n < COLLINEAR_TOL {
                continue;
            }
            let mut n_hat = scale(raw, 1.0 / n);
            if dot(sub(*c_s, pa), n_hat) > 0.0 {
                n_hat = scale(n_hat, -1.0);
            }
            return Some(n_hat);
        }
    }
    None
}

fn pull_triangulate(pts: &[[f64; 3]], set: &[usize], out: &mut Vec<[usize; 4]>) {
    if set.len() == 4 {
        let mut t = [set[0], set[1], set[2], set[3]];
        t.sort_unstable();
        out.push(t);
        return;
    }
    let v_min = set[0];
    let mut c_s = [0.0_f64; 3];
    for &v in set {
        c_s = add(c_s, pts[v]);
    }
    c_s = scale(c_s, 1.0 / set.len() as f64);
    let mut facets: Vec<Vec<usize>> = Vec::new();
    for a in 0..set.len() {
        for b in (a + 1)..set.len() {
            for c in (b + 1)..set.len() {
                let pa = pts[set[a]];
                let pb = pts[set[b]];
                let pc = pts[set[c]];
                let raw = cross(sub(pb, pa), sub(pc, pa));
                let len = norm(raw);
                if len < COLLINEAR_TOL {
                    continue;
                }
                let mut n_hat = scale(raw, 1.0 / len);
                if dot(sub(c_s, pa), n_hat) > 0.0 {
                    n_hat = scale(n_hat, -1.0);
                }
                let mut on_face = true;
                for &d in set {
                    if dot(sub(pts[d], pa), n_hat) > PLANE_TOL {
                        on_face = false;
                        break;
                    }
                }
                if !on_face {
                    continue;
                }
                let mut facet: Vec<usize> = set
                    .iter()
                    .copied()
                    .filter(|&d| dot(sub(pts[d], pa), n_hat).abs() <= PLANE_TOL)
                    .collect();
                facet.sort_unstable();
                facets.push(facet);
            }
        }
    }
    facets.sort();
    facets.dedup();
    for facet in &facets {
        if facet.len() < 3 || facet.contains(&v_min) {
            continue;
        }
        let Some(n_hat) = facet_normal(pts, facet, &c_s) else {
            continue;
        };
        let mut c_f = [0.0_f64; 3];
        for &v in facet {
            c_f = add(c_f, pts[v]);
        }
        c_f = scale(c_f, 1.0 / facet.len() as f64);
        let ref_v = if n_hat[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u_hat = unit(cross(n_hat, ref_v));
        let w_hat = cross(n_hat, u_hat);
        let mut cyc = facet.clone();
        cyc.sort_by(|&a, &b| {
            let da = sub(pts[a], c_f);
            let db = sub(pts[b], c_f);
            let aa = dot(da, w_hat).atan2(dot(da, u_hat));
            let ab = dot(db, w_hat).atan2(dot(db, u_hat));
            aa.partial_cmp(&ab)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.cmp(&b))
        });
        let f_min = facet[0];
        if let Some(pos) = cyc.iter().position(|&x| x == f_min) {
            cyc.rotate_left(pos);
        }
        for k in 1..cyc.len().saturating_sub(1) {
            let mut t = [v_min, cyc[0], cyc[k], cyc[k + 1]];
            t.sort_unstable();
            out.push(t);
        }
    }
}
