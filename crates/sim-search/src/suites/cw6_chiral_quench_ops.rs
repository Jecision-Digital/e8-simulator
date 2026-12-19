//! v0.7-W3 牆 2 輔助：8V Wilson–Callias 算符的稀疏組裝、鏡像與複數 CSR 小工具。
use crate::suites::common::{SuiteError, SuiteResult};
use sim_fields::sparse::CsrComplex;
use sim_geom::lattice::FullDecComplex;

pub(crate) fn norm3(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}
pub(crate) fn cmul(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
pub(crate) fn cadd(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
pub(crate) fn cconj(a: [f64; 2]) -> [f64; 2] {
    [a[0], -a[1]]
}
pub(crate) fn u_mat(q: [f64; 4]) -> [[[f64; 2]; 2]; 2] {
    [
        [[q[0], -q[3]], [-q[2], -q[1]]],
        [[q[2], -q[1]], [q[0], q[3]]],
    ]
}
pub(crate) fn u_dag(q: [f64; 4]) -> [[[f64; 2]; 2]; 2] {
    let u = u_mat(q);
    [
        [cconj(u[0][0]), cconj(u[1][0])],
        [cconj(u[0][1]), cconj(u[1][1])],
    ]
}
pub(crate) fn pauli(e: [f64; 3]) -> [[[f64; 2]; 2]; 2] {
    [[[e[2], 0.0], [e[0], -e[1]]], [[e[0], e[1]], [-e[2], 0.0]]]
}
pub(crate) fn idx(u: usize, a: usize, s: usize) -> usize {
    4 * u + 2 * a + s
}

pub(crate) type Triplet = (usize, usize, [f64; 2]);

/// W 塊（左上 +W、右下 -W）。
pub(crate) fn push_w(
    full: &FullDecComplex,
    q: &[[f64; 4]],
    rw: f64,
    n4: usize,
    out: &mut Vec<Triplet>,
) {
    let n = full.int_v.len();
    for u in 0..n {
        let diag = 0.5 * rw * full.diag_sum[u] / full.star0[u];
        for i in 0..4 {
            out.push((4 * u + i, 4 * u + i, [diag, 0.0]));
            out.push((n4 + 4 * u + i, n4 + 4 * u + i, [-diag, 0.0]));
        }
    }
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        if u >= n || v >= n {
            continue;
        }
        let amp = -0.5 * rw * full.star1[eid] / (full.star0[u] * full.star0[v]).sqrt();
        let uq = u_mat(q[eid]);
        let uqd = u_dag(q[eid]);
        for a in 0..2 {
            for b in 0..2 {
                for s in 0..2 {
                    let f = [amp * uq[a][b][0], amp * uq[a][b][1]];
                    let r = [amp * uqd[a][b][0], amp * uqd[a][b][1]];
                    let (iu, iv) = (idx(u, a, s), idx(v, a, s));
                    let (ju, jv) = (idx(u, b, s), idx(v, b, s));
                    out.push((iv, ju, f));
                    out.push((iu, jv, r));
                    out.push((n4 + iv, n4 + ju, [-f[0], -f[1]]));
                    out.push((n4 + iu, n4 + jv, [-r[0], -r[1]]));
                }
            }
        }
    }
}

/// D 塊（左下 D、右上 D†）。
#[allow(clippy::needless_range_loop)]
pub(crate) fn push_d(
    full: &FullDecComplex,
    phi: &[[f64; 3]],
    q: &[[f64; 4]],
    y: f64,
    n4: usize,
    out: &mut Vec<Triplet>,
) {
    let n = full.int_v.len();
    let mut push = |row: usize, col: usize, v: [f64; 2]| {
        out.push((n4 + row, col, v));
        out.push((col, n4 + row, cconj(v)));
    };
    for u in 0..n {
        let p = phi[u];
        let m = [[[p[2], 0.0], [p[0], -p[1]]], [[p[0], p[1]], [-p[2], 0.0]]];
        for a in 0..2 {
            for b in 0..2 {
                let v = [y * m[a][b][0], y * m[a][b][1]];
                for s in 0..2 {
                    push(idx(u, a, s), idx(u, b, s), v);
                }
            }
        }
    }
    for (eid, &(u, v)) in full.edges.iter().enumerate() {
        if u >= n || v >= n {
            continue;
        }
        let dx = [
            full.points[v][0] - full.points[u][0],
            full.points[v][1] - full.points[u][1],
            full.points[v][2] - full.points[u][2],
        ];
        let ell = norm3(dx);
        if ell < 1e-14 {
            continue;
        }
        let ehat = [dx[0] / ell, dx[1] / ell, dx[2] / ell];
        let c = 0.5 * full.star1[eid] * ell / (full.star0[u] * full.star0[v]).sqrt();
        let uq = u_mat(q[eid]);
        let uqd = u_dag(q[eid]);
        let pm = pauli(ehat);
        for a in 0..2 {
            for b in 0..2 {
                for ss in 0..2 {
                    for tt in 0..2 {
                        let fwd = cmul([-c * uq[a][b][0], -c * uq[a][b][1]], pm[ss][tt]);
                        let rev = cmul([c * uqd[a][b][0], c * uqd[a][b][1]], pm[ss][tt]);
                        push(idx(v, a, ss), idx(u, b, tt), fwd);
                        push(idx(u, a, ss), idx(v, b, tt), rev);
                    }
                }
            }
        }
    }
}

pub(crate) fn build_h(
    full: &FullDecComplex,
    phi: &[[f64; 3]],
    q: &[[f64; 4]],
    y: f64,
    rw: f64,
) -> SuiteResult<CsrComplex> {
    let n4 = 4 * full.int_v.len();
    let mut trips: Vec<Triplet> = Vec::new();
    push_w(full, q, rw, n4, &mut trips);
    push_d(full, phi, q, y, n4, &mut trips);
    CsrComplex::from_triplets(2 * n4, &trips).map_err(|e| SuiteError::Numeric(e.to_string()))
}

pub(crate) fn swap_block(i: usize, n4: usize) -> usize {
    if i < n4 {
        i + n4
    } else {
        i - n4
    }
}

pub(crate) fn mirror_operator(h: &CsrComplex, n4: usize) -> SuiteResult<CsrComplex> {
    let n = h.nrows();
    let mut trips: Vec<Triplet> = Vec::with_capacity(h.nnz());
    for i in 0..n {
        let mi = swap_block(i, n4);
        for p in h.row_ptr[i] as usize..h.row_ptr[i + 1] as usize {
            let j = h.col_idx[p] as usize;
            trips.push((mi, swap_block(j, n4), h.val[p]));
        }
    }
    CsrComplex::from_triplets(n, &trips).map_err(|e| SuiteError::Numeric(e.to_string()))
}

pub(crate) fn negate_operator(h: &CsrComplex) -> CsrComplex {
    let mut out = h.clone();
    for v in &mut out.val {
        *v = [-v[0], -v[1]];
    }
    out
}
