mod cw8_sm_bsm_scan {
    //! v0.8-W2 四道快速單元鎖（純 Rust、零外部求解器）。
    //!
    //! 執行：`cargo test --release -p sim-search cw8_sm_bsm_scan`

    use rayon::prelude::*;
    use sim_search::suites::cw8_ewpo_sobol::{evaluate_singlet_ewpo, sobol_points};
    use sim_search::suites::cw8_singlet_rge::{unitarity_max_a0, Couplings};
    use sim_search::suites::cw8_sm_bsm_scan::{evaluate_broken_point, find_broken_corridor};
    use std::f64::consts::PI;

    #[test]
    fn w2_unitarity_kills_spurious_two_loop_fixed_point() {
        for &lam in &[0.1_f64, 0.3, 1.0, 2.0] {
            let c = Couplings {
                lam_h: lam,
                lam_hs: lam,
                lam_s: lam,
                ..Default::default()
            };
            let target = 7.0 * lam / (16.0 * PI);
            let diff = (unitarity_max_a0(&c) - target).abs();
            assert!(diff < 1.0e-14, "O(5) residual {diff} for lam={lam}");
        }
        let boundary = 4.0 * PI / 3.0;
        let pass = Couplings {
            lam_h: boundary - 1.0e-4,
            ..Default::default()
        };
        let fail = Couplings {
            lam_h: boundary + 1.0e-4,
            ..Default::default()
        };
        assert!(unitarity_max_a0(&pass) <= 0.5);
        assert!(unitarity_max_a0(&fail) > 0.5);

        // W1 spurious two-loop fixed point: lambda_UV ~ 11.8 < 4 pi, now killed.
        let spurious = evaluate_broken_point(1000.0, 0.20, 0.18);
        assert!(!spurious.run.unitarity_pass);
        assert!(spurious.run.max_a0_seen > 0.5);
        assert!(spurious.run.stable_all);
        assert!(spurious.run.pert_pass);

        // Physical W1 witness survives all gates.
        let witness = evaluate_broken_point(500.0, 0.22, 0.18);
        assert!(witness.run.unitarity_pass);
        assert!(witness.run.stable_all);
        assert!(witness.run.pert_pass);
        assert!(witness.uv_hit);
        assert!(witness.all_green);
    }

    #[test]
    fn w2_sobol_determinism_and_convergence() {
        let a = sobol_points(1000, 4);
        let b = sobol_points(1000, 4);
        assert_eq!(a, b);
        assert!(a.iter().all(|p| p.iter().all(|x| *x > 0.0 && *x < 1.0)));
        let big = sobol_points(512, 3);
        let small = sobol_points(256, 3);
        assert_eq!(&big[..256], &small[..]);

        let exact = (std::f64::consts::E - 1.0) * (2.0 / PI) * (4.0 / 3.0);
        for &n in &[1024usize, 2048] {
            let pts = sobol_points(n, 3);
            let mut sum = 0.0;
            for p in &pts {
                sum += p[0].exp() * (PI * p[1]).sin() * (1.0 + p[2] * p[2]);
            }
            let err = (sum / n as f64 - exact).abs();
            assert!(err < 1.0e-3, "Sobol integral error {err} at N={n}");
        }

        // Lightweight 3D physical Sobol scan: count legal survivors in the Table 1B box.
        let ln_lo = 130.0_f64.ln();
        let span = 3000.0_f64.ln() - ln_lo;
        let pts = sobol_points(512, 3);
        let legal: Vec<bool> = pts
            .par_iter()
            .map(|u| {
                let m_sigma = (ln_lo + u[0] * span).exp();
                let sin_theta = -0.30 + 0.60 * u[1];
                let lam_s = 0.02 + 0.26 * u[2];
                evaluate_broken_point(m_sigma, sin_theta, lam_s).legal
            })
            .collect();
        let n256 = legal[..256].iter().filter(|x| **x).count();
        let n512 = legal.iter().filter(|x| **x).count();
        assert!(n256 > 0 && n512 > 0);
        let r256 = n256 as f64 / 256.0;
        let r512 = n512 as f64 / 512.0;
        assert!(
            (r256 - r512).abs() < 0.08,
            "legal fractions inconsistent: {r256} vs {r512}"
        );
    }

    #[test]
    fn w2_ewpo_oblique_exact_decoupling_and_signs() {
        let m_h = 125.11;
        let zero = evaluate_singlet_ewpo(m_h, 1000.0, 0.0);
        assert!(zero.d_s.abs() < 1.0e-15);
        assert!(zero.d_t.abs() < 1.0e-15);
        assert!(zero.d_u.abs() < 1.0e-15);
        assert!(zero.dm_w_mev.abs() < 1.0e-15);
        let equal = evaluate_singlet_ewpo(m_h, m_h, 1.0);
        assert!(equal.d_s.abs() < 1.0e-14);
        assert!(equal.d_t.abs() < 1.0e-14);
        assert!(equal.d_u.abs() < 1.0e-14);
        assert!(equal.dm_w_mev.abs() < 1.0e-14);

        let heavy = evaluate_singlet_ewpo(m_h, 1000.0, 1.0);
        assert!((0.10..=0.16).contains(&heavy.d_s), "dS={}", heavy.d_s);
        assert!((-0.30..=-0.20).contains(&heavy.d_t), "dT={}", heavy.d_t);
        assert!(heavy.d_u.abs() < 0.02);
        assert!(heavy.dm_w_mev < 0.0);
    }

    #[test]
    fn w2_surviving_corridor_and_95gev_verdict() {
        let jobs = [
            (500.0_f64, 1.0_f64),
            (500.0, -1.0),
            (1000.0, 1.0),
            (1000.0, -1.0),
        ];
        let rows: Vec<_> = jobs
            .par_iter()
            .map(|&(m_sigma, sign)| {
                let corridor = find_broken_corridor(m_sigma, 0.18, sign);
                let mid = corridor.dual.map(|iv| sign * 0.5 * (iv[0] + iv[1]));
                let point = mid.map(|s| evaluate_broken_point(m_sigma, s, 0.18));
                (m_sigma, sign, corridor, point)
            })
            .collect();
        for (m_sigma, sign, corridor, point) in rows {
            let i1 = corridor
                .island1
                .unwrap_or_else(|| panic!("missing island1 for {m_sigma} {sign}"));
            let i2 = corridor
                .island2
                .unwrap_or_else(|| panic!("missing island2 for {m_sigma} {sign}"));
            let d = corridor
                .dual
                .unwrap_or_else(|| panic!("missing dual for {m_sigma} {sign}"));
            assert!(i1[1] - i1[0] > 0.0 && i1[1] - i1[0] < 0.05);
            assert!(i2[1] - i2[0] > 0.0 && i2[1] - i2[0] < 0.05);
            assert!(d[1] - d[0] > 0.0 && d[1] - d[0] < 0.05);
            let p = point.unwrap_or_else(|| panic!("missing midpoint for {m_sigma} {sign}"));
            assert!(p.ir_pass);
            assert!(p.ewpo_pass);
            assert!(p.stable_all);
            assert!(p.pert_pass);
            assert!(p.unitarity_pass);
            assert!(p.uv_hit);
            assert!(p.all_green);
        }

        for &sin_theta in &[0.10_f64, -0.10, 0.20, -0.20] {
            let p = evaluate_broken_point(95.0, sin_theta, 0.18);
            assert!(!p.stable_all, "95 GeV mixed state must be unstable");
        }
    }

    #[test]
    fn op_mps_01_r_flat_and_o5_gap_lock() {
        use sim_search::suites::cw8_higgs_inputs::{
            invert_from_lam_s, ALPHA_S_MZ, M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, V_EW_GEV,
        };
        use sim_search::suites::cw8_singlet_rge::{
            couplings_at_mu, initial_couplings_sm, RgeConfig, SingletMatch, DEFAULT_DT,
        };
        const M_PS: f64 = 1.11e11;
        let at = |m: f64, s: f64, ls: f64| {
            let inv = invert_from_lam_s(M_H_POLE_GEV, m, s, ls, V_EW_GEV);
            let init = initial_couplings_sm(M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, ALPHA_S_MZ);
            let cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
                m,
                SingletMatch {
                    dlam_tree: inv.dlam_tree,
                    lam_hs: inv.lam_hs,
                    lam_s: ls,
                },
            );
            couplings_at_mu(init, M_T_POLE_GEV, M_PS, cfg)
        };
        let y6 = at(1000.0, -0.1125, 0.18);
        let r_flat = -y6.lam_hs / (y6.lam_h * y6.lam_s).sqrt();
        assert!(
            (0.68..=0.73).contains(&r_flat),
            "Row #6 r_flat at M_PS = {r_flat}"
        );
        for (m, s, ls) in [
            (1000.0_f64, 0.11075_f64, 0.1375_f64),
            (2000.0, 0.057496, 0.1445),
        ] {
            let p = evaluate_broken_point(m, s, ls);
            assert!(p.uv_hit, "corridor point must hit both UV islands (m={m})");
            let y = at(m, s, ls);
            let (lh, lhs, lsp) = (y.lam_h, y.lam_hs, y.lam_s);
            let sp = (lh - lhs)
                .abs()
                .max((lh - lsp).abs())
                .max((lhs - lsp).abs())
                / lh;
            assert!((0.03..=0.06).contains(&sp), "rel_spread_O5 = {sp} at m={m}");
        }
    }
}
