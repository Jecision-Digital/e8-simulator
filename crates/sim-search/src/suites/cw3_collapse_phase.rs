//! Wave 3B-1 B-2：大盒 virial、相對論坍縮線與 Higgs 救援邊界。
use crate::suites::cg3_self_gravity::{solve_soliton_sparse, Geo};
use crate::suites::common::SuiteResult;
use crate::ComputeBackend;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct BoxRow {
    pub lambda: f64,
    pub r_int: f64,
    pub v: usize,
    pub t_geom: f64,
    pub t_solve: f64,
    pub iters: usize,
    pub etot: f64,
    pub r_rms: f64,
    pub ratio: f64,
    pub virial: f64,
    pub one_minus: f64,
}

pub fn box_scan(backend: &ComputeBackend) -> SuiteResult<Vec<BoxRow>> {
    let solver = backend.symmetric();
    let mut rows = Vec::new();
    for r_int in [9.0_f64, 12.0, 15.0, 18.0] {
        let t0 = Instant::now();
        let geo = Geo::d6(r_int + 3.0);
        let t_geom = t0.elapsed().as_secs_f64();
        for lambda in [0.0_f64, 1.0] {
            let t1 = Instant::now();
            let sol = solve_soliton_sparse(&geo, 20.0, r_int, 0.0, lambda, 0, solver.as_ref())?;
            let t_solve = t1.elapsed().as_secs_f64();
            rows.push(BoxRow {
                lambda,
                r_int,
                v: geo.n(),
                t_geom,
                t_solve,
                iters: sol.iters,
                etot: sol.etot,
                r_rms: sol.r_rms,
                ratio: r_int / sol.r_rms.max(1e-30),
                virial: sol.virial,
                one_minus: 1.0 - sol.virial,
            });
        }
    }
    Ok(rows)
}

#[derive(Debug, Clone)]
pub struct GRow {
    pub g: f64,
    pub alpha_lo: f64,
    pub alpha_hi: f64,
    pub alpha_c: f64,
    pub r_lo: f64,
    pub psi_lo: f64,
    pub r_hi: f64,
    pub psi_hi: f64,
    pub galpha: f64,
}

pub fn collapse_line(backend: &ComputeBackend) -> SuiteResult<Vec<GRow>> {
    let solver = backend.symmetric();
    let geo = Geo::d6(12.0);
    let mut rows = Vec::new();
    for g in [16.0_f64, 20.0, 24.0, 28.0] {
        let lo = solve_soliton_sparse(&geo, g, 9.0, 0.0, 0.0, 0, solver.as_ref())?;
        let r_lo = lo.r_rms;
        let mut hi_a = 0.25_f64;
        let mut hi = solve_soliton_sparse(&geo, g, 9.0, hi_a, 0.0, 0, solver.as_ref())?;
        while hi.r_rms > 0.5 && hi_a < 1.0 {
            hi_a = (hi_a * 2.0).min(1.0);
            hi = solve_soliton_sparse(&geo, g, 9.0, hi_a, 0.0, 0, solver.as_ref())?;
        }
        let mut l = 0.0_f64;
        let mut h = hi_a;
        for _ in 0..10 {
            let m = 0.5 * (l + h);
            let s = solve_soliton_sparse(&geo, g, 9.0, m, 0.0, 0, solver.as_ref())?;
            if s.r_rms > 1.0 {
                l = m;
            } else {
                h = m;
            }
        }
        let ares = solve_soliton_sparse(&geo, g, 9.0, h, 0.0, 0, solver.as_ref())?;
        let ac = 0.5 * (l + h);
        rows.push(GRow {
            g,
            alpha_lo: l,
            alpha_hi: h,
            alpha_c: ac,
            r_lo,
            psi_lo: lo.max_psi_c,
            r_hi: ares.r_rms,
            psi_hi: ares.max_psi_c,
            galpha: g * ac,
        });
    }
    Ok(rows)
}

#[derive(Debug, Clone)]
pub struct ARow {
    pub alpha: f64,
    pub lam_lo: f64,
    pub lam_hi: f64,
    pub lam_c: f64,
    pub psi_col: f64,
    pub psi6_col: f64,
    pub r_res: f64,
    pub psi_res: f64,
    pub lam_over_psi6: f64,
}

pub fn rescue_boundary(backend: &ComputeBackend) -> SuiteResult<Vec<ARow>> {
    let solver = backend.symmetric();
    let geo = Geo::d6(12.0);
    let mut rows = Vec::new();
    for alpha in [0.20_f64, 0.24, 0.28, 0.32] {
        let lo = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, 0.0, 0, solver.as_ref())?;
        let mut hi_l = 20.0_f64;
        let mut hi = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, hi_l, 0, solver.as_ref())?;
        while hi.r_rms < 1.0 && hi_l < 1024.0 {
            hi_l = (hi_l * 2.0).min(1024.0);
            hi = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, hi_l, 0, solver.as_ref())?;
        }
        let mut l = 0.0_f64;
        let mut h = hi_l;
        for _ in 0..12 {
            let m = 0.5 * (l + h);
            let s = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, m, 0, solver.as_ref())?;
            if s.r_rms < 0.5 {
                l = m;
            } else {
                h = m;
            }
        }
        let lc = 0.5 * (l + h);
        let res = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, h, 0, solver.as_ref())?;
        rows.push(ARow {
            alpha,
            lam_lo: l,
            lam_hi: h,
            lam_c: lc,
            psi_col: lo.max_psi_c,
            psi6_col: lo.max_psi_c.powi(6),
            r_res: res.r_rms,
            psi_res: res.max_psi_c,
            lam_over_psi6: lc / lo.max_psi_c.powi(6).max(1e-30),
        });
    }
    Ok(rows)
}

pub fn box_scan_light(backend: &ComputeBackend) -> SuiteResult<Vec<BoxRow>> {
    let solver = backend.symmetric();
    let mut rows = Vec::new();
    for r_int in [9.0_f64, 12.0, 18.0] {
        let t0 = Instant::now();
        let geo = Geo::d6(r_int + 3.0);
        let tg = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let sol = solve_soliton_sparse(&geo, 20.0, r_int, 0.0, 0.0, 0, solver.as_ref())?;
        let ts = t1.elapsed().as_secs_f64();
        rows.push(BoxRow {
            lambda: 0.0,
            r_int,
            v: geo.n(),
            t_geom: tg,
            t_solve: ts,
            iters: sol.iters,
            etot: sol.etot,
            r_rms: sol.r_rms,
            ratio: r_int / sol.r_rms.max(1e-30),
            virial: sol.virial,
            one_minus: 1.0 - sol.virial,
        });
    }
    Ok(rows)
}

pub fn collapse_line_light(backend: &ComputeBackend) -> SuiteResult<Vec<GRow>> {
    let solver = backend.symmetric();
    let geo = Geo::d6(12.0);
    let mut rows = Vec::new();
    for g in [16.0_f64, 20.0, 24.0, 28.0] {
        let lo = solve_soliton_sparse(&geo, g, 9.0, 0.0, 0.0, 0, solver.as_ref())?;
        let mut hi_a = 0.25;
        let mut hi = solve_soliton_sparse(&geo, g, 9.0, hi_a, 0.0, 0, solver.as_ref())?;
        while hi.r_rms > 0.5 && hi_a < 1.0 {
            hi_a = (hi_a * 2.0).min(1.0);
            hi = solve_soliton_sparse(&geo, g, 9.0, hi_a, 0.0, 0, solver.as_ref())?;
        }
        let (mut l, mut h) = (0.0_f64, hi_a);
        for _ in 0..6 {
            let m = 0.5 * (l + h);
            let s = solve_soliton_sparse(&geo, g, 9.0, m, 0.0, 0, solver.as_ref())?;
            if s.r_rms > 1.0 {
                l = m
            } else {
                h = m
            }
        }
        let ac = 0.5 * (l + h);
        let ares = solve_soliton_sparse(&geo, g, 9.0, h, 0.0, 0, solver.as_ref())?;
        rows.push(GRow {
            g,
            alpha_lo: 0.0,
            alpha_hi: hi_a,
            alpha_c: ac,
            r_lo: lo.r_rms,
            psi_lo: lo.max_psi_c,
            r_hi: ares.r_rms,
            psi_hi: ares.max_psi_c,
            galpha: g * ac,
        });
    }
    Ok(rows)
}

pub fn rescue_boundary_light(backend: &ComputeBackend) -> SuiteResult<Vec<ARow>> {
    let solver = backend.symmetric();
    let geo = Geo::d6(12.0);
    let mut rows = Vec::new();
    for alpha in [0.20_f64, 0.24, 0.28, 0.32] {
        let lo = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, 0.0, 0, solver.as_ref())?;
        let mut hi_l = 20.0;
        let mut hi = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, hi_l, 0, solver.as_ref())?;
        while hi.r_rms < 1.0 && hi_l < 1024.0 {
            hi_l = (hi_l * 2.0).min(1024.0);
            hi = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, hi_l, 0, solver.as_ref())?;
        }
        let (mut l, mut h) = (0.0_f64, hi_l);
        for _ in 0..6 {
            let m = 0.5 * (l + h);
            let s = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, m, 0, solver.as_ref())?;
            if s.r_rms < 0.5 {
                l = m
            } else {
                h = m
            }
        }
        let lc = 0.5 * (l + h);
        let res = solve_soliton_sparse(&geo, 20.0, 9.0, alpha, h, 0, solver.as_ref())?;
        rows.push(ARow {
            alpha,
            lam_lo: 0.0,
            lam_hi: hi_l,
            lam_c: lc,
            psi_col: lo.max_psi_c,
            psi6_col: lo.max_psi_c.powi(6),
            r_res: res.r_rms,
            psi_res: res.max_psi_c,
            lam_over_psi6: lc / lo.max_psi_c.powi(6).max(1e-30),
        });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ComputeBackend;
    #[test]
    fn b2_big_box_virial_approaches_unity() -> SuiteResult<()> {
        let rows = box_scan_light(&ComputeBackend::select())?;
        assert_eq!(rows.len(), 3);
        for w in rows.windows(2) {
            assert!(w[1].virial > w[0].virial);
        }
        let v18 = rows
            .iter()
            .filter(|r| (r.r_int - 18.0).abs() < 1e-12)
            .map(|r| r.virial)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(v18 > 0.975, "virial18 {v18}");
        Ok(())
    }
    #[test]
    fn b2_relativistic_collapse_line_monotone() -> SuiteResult<()> {
        let solver = ComputeBackend::select().symmetric();
        let geo = Geo::d6(12.0);
        let cases = [
            (16.0_f64, 0.20_f64, true),
            (20.0, 0.10, true),
            (20.0, 0.20, false),
            (28.0, 0.10, false),
        ];
        for (g, a, smooth) in cases {
            let s = solve_soliton_sparse(&geo, g, 9.0, a, 0.0, 0, solver.as_ref())?;
            if smooth {
                assert!(s.r_rms > 2.0, "g {g} a {a} r {}", s.r_rms);
            } else {
                assert!(s.r_rms < 0.2, "g {g} a {a} r {}", s.r_rms);
            }
        }
        Ok(())
    }
    #[test]
    fn b2_higgs_rescue_boundary_grows_with_alpha() -> SuiteResult<()> {
        let solver = ComputeBackend::select().symmetric();
        let geo = Geo::d6(12.0);
        let cases = [
            (0.20_f64, 5.0_f64, false),
            (0.20, 8.0, true),
            (0.28, 8.0, false),
            (0.28, 22.0, true),
        ];
        for (a, l, rescued) in cases {
            let s = solve_soliton_sparse(&geo, 20.0, 9.0, a, l, 0, solver.as_ref())?;
            if rescued {
                assert!(s.r_rms > 2.0, "a {a} l {l} r {}", s.r_rms);
            } else {
                assert!(s.r_rms < 0.2, "a {a} l {l} r {}", s.r_rms);
            }
        }
        Ok(())
    }
}
