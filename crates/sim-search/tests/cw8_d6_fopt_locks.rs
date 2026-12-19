mod cw8_d6_fopt {
    use sim_search::suites::cw8_d6_fopt::{bubble_wall_scan, export_d6_bubble_vtu};
    use sim_search::suites::cw8_ewpo_sobol::{
        evaluate_direct_lhc, evaluate_z2_dm_lz, global_ew_vacuum_ok_z2,
    };
    use sim_search::suites::cw8_fopt_potential::{
        bounce_at, nucleation, optimal_bounce_at, zero_d_scan,
    };
    use sim_search::suites::cw8_higgs_inputs::{invert_from_lam_s, M_H_POLE_GEV, V_EW_GEV};
    use std::time::Instant;

    #[test]
    fn w3_direct_lhc_kills_500gev_and_passes_1000gev_plus_global_vac_kills_95gev() {
        let inv500 = invert_from_lam_s(M_H_POLE_GEV, 500.0, 0.22, 0.18, V_EW_GEV);
        let lhc500 = evaluate_direct_lhc(M_H_POLE_GEV, 500.0, 0.22, inv500.v_sigma_gev);
        assert!(
            !lhc500.direct_lhc_pass,
            "500 GeV must fail direct LHC: {lhc500:?}"
        );
        assert!(lhc500.sigma_hh_fb > lhc500.limit_hh_fb);
        let inv1000 = invert_from_lam_s(M_H_POLE_GEV, 1000.0, 0.11, 0.18, V_EW_GEV);
        let lhc1000 = evaluate_direct_lhc(M_H_POLE_GEV, 1000.0, 0.11, inv1000.v_sigma_gev);
        assert!(
            lhc1000.direct_lhc_pass,
            "1000 GeV must pass direct LHC: {lhc1000:?}"
        );
        assert!(lhc1000.sigma_hh_fb < lhc1000.limit_hh_fb);
        let lhc1500 = evaluate_direct_lhc(M_H_POLE_GEV, 1500.0, 0.075, 0.0);
        assert!(lhc1500.direct_lhc_pass);
        let z2 = evaluate_direct_lhc(M_H_POLE_GEV, 120.0, 0.0, 0.0);
        assert!(z2.direct_lhc_pass && z2.sigma_hh_fb == 0.0);
        assert!(!global_ew_vacuum_ok_z2(
            M_H_POLE_GEV,
            95.0,
            0.296,
            0.05,
            V_EW_GEV
        ));
        assert!(!global_ew_vacuum_ok_z2(
            M_H_POLE_GEV,
            65.0,
            0.296,
            0.05,
            V_EW_GEV
        ));
        assert!(global_ew_vacuum_ok_z2(
            M_H_POLE_GEV,
            115.0,
            0.296,
            0.05,
            V_EW_GEV
        ));
        assert!(!global_ew_vacuum_ok_z2(
            M_H_POLE_GEV,
            114.0,
            0.296,
            0.05,
            V_EW_GEV
        ));
        let dm = evaluate_z2_dm_lz(M_H_POLE_GEV, 120.0, 0.296);
        assert!(dm.sigma_si_cm2 > 1.0e-44 && dm.sigma_si_cm2 < 1.0e-42);
        assert!(!dm.lz_pass);
    }

    #[test]
    fn w3_0d_daisy_fopt_finds_strong_vc_over_tc_and_broken_tev_no_barrier() {
        let start = Instant::now();
        let rows = zero_d_scan().expect("zero_d_scan");
        let elapsed = start.elapsed().as_secs_f64();
        assert_eq!(rows.len(), 8);
        let broken: Vec<_> = rows
            .iter()
            .filter(|r| r.label.starts_with("broken"))
            .collect();
        assert_eq!(broken.len(), 2);
        for r in broken {
            assert!(!r.strong_fopt);
            assert!(r.vc_over_tc < 0.5);
            assert!(r.t_c.is_nan() || r.vc_over_tc < 1.0);
        }
        let g116 = rows
            .iter()
            .find(|r| (r.m_sigma - 116.0).abs() < 1e-9)
            .expect("116");
        let g118 = rows
            .iter()
            .find(|r| (r.m_sigma - 118.0).abs() < 1e-9)
            .expect("118");
        let g120 = rows
            .iter()
            .find(|r| (r.m_sigma - 120.0).abs() < 1e-9)
            .expect("120");
        let g122 = rows
            .iter()
            .find(|r| (r.m_sigma - 122.0).abs() < 1e-9)
            .expect("122");
        let g125 = rows
            .iter()
            .find(|r| (r.m_sigma - 125.0).abs() < 1e-9)
            .expect("125");
        let g130 = rows
            .iter()
            .find(|r| (r.m_sigma - 130.0).abs() < 1e-9)
            .expect("130");
        assert!(g116.strong_fopt && g116.vc_over_tc > 3.0);
        assert!(g118.strong_fopt && g118.vc_over_tc > 2.0);
        assert!(g120.strong_fopt && g120.vc_over_tc > 1.5);
        assert!(g122.strong_fopt && g122.vc_over_tc > 1.0);
        assert!(!g125.strong_fopt && g125.vc_over_tc < 1.0);
        assert!(!g130.strong_fopt);
        assert!(g118.vc_over_tc_daisy1l > 2.5 && g118.vc_over_tc_daisy1l < 5.0);
        assert!(g120.vc_over_tc_daisy1l > 1.5);
        assert!(g122.vc_over_tc_daisy1l > 1.2);
        assert!(g116.t_c.is_finite() && g118.t_c.is_finite());
        assert!(elapsed < 0.5, "zero_d_scan too slow: {elapsed:.3}s");
    }

    #[test]
    fn w3_1d_o3_bounce_derrick_virial_and_nucleation_tn() {
        let b = bounce_at(125.0, 0.296, 0.05, 80.0, -0.35).expect("bounce");
        let derrick_err = (b.derrick_ratio - 1.0).abs();
        assert!(derrick_err < 2.0e-2, "derrick ratio {}", b.derrick_ratio);
        assert!(b.alpha_b >= -0.35 && b.alpha_b <= 0.20);
        assert!(b.s3_over_t > 100.0 && b.s3_over_t < 150.0);
        let opt = optimal_bounce_at(125.0, 0.296, 0.05, 80.0).expect("optimal bounce");
        assert!(opt.alpha_b >= -0.35 && opt.alpha_b <= 0.201);
        assert!((opt.derrick_ratio - 1.0).abs() < 2.0e-2);
        assert!(opt.s3_over_t <= b.s3_over_t + 1.0e-6);
        let start = Instant::now();
        let nuc = nucleation(125.0, 0.296, 0.05).expect("nucleation");
        let elapsed = start.elapsed().as_secs_f64();
        let n = nuc.expect("m_sigma=125 GeV golden window has a thermal nucleation root");
        assert!(
            (n.s3_over_t - 140.0).abs() < 0.5,
            "S3/T at T_n = {}",
            n.s3_over_t
        );
        assert!(n.t_n > 130.0 && n.t_n < 140.0, "T_n = {}", n.t_n);
        assert!(n.v_n_over_t_n > 0.3 && n.v_n_over_t_n < 0.8);
        assert!(n.alpha_b >= -0.35 && n.alpha_b <= 0.20);
        assert!((n.derrick_ratio - 1.0).abs() < 2.0e-2);
        assert!(n.alpha_gw > 0.0 && n.alpha_gw.is_finite());
        assert!(n.beta_over_h > 0.0 && n.beta_over_h.is_finite());
        assert!(elapsed < 2.0, "nucleation too slow: {elapsed:.3}s");
    }

    #[test]
    fn w3_3d_d6_vs_z3_dec_bubble_wall_convergence_and_isotropy() {
        let rows = bubble_wall_scan().expect("bubble_wall_scan");
        assert_eq!(rows.len(), 3, "D6, D6_shift and Z3 rows expected");
        let d6 = rows.iter().find(|r| r.mesh == "D6").expect("D6 row");
        let z3 = rows.iter().find(|r| r.mesh == "Z3").expect("Z3 row");
        let shift = rows
            .iter()
            .find(|r| r.mesh == "D6_shift")
            .expect("D6_shift row");
        for r in &rows {
            assert!(r.v > 1000, "{} vertices", r.v);
            assert!(r.s3_dec_over_tn > 0.0 && r.s3_dec_over_tn.is_finite());
            assert!(r.rel_to_1d.is_finite() && r.rel_to_1d > -1.0 && r.rel_to_1d < 1.0);
            assert!(r.grad_res < 1.0e-7, "{} grad_res {}", r.mesh, r.grad_res);
            assert!(r.mu_q < 0.0, "{} mu_Q = {}", r.mesh, r.mu_q);
            assert!(r.cv_5fold.is_finite() && r.cv_5fold >= 0.0);
            assert!(
                r.cv_all.is_finite() && r.cv_all > 0.0 && r.cv_all < 0.15,
                "{} cv_all = {}",
                r.mesh,
                r.cv_all
            );
        }
        assert!(d6.rel_to_1d < 0.0 && z3.rel_to_1d < 0.0);
        // Single-orbit I_h self-check on the centred D6 mesh only (not a sphericity claim):
        assert!(
            d6.cv_5fold < 1.0e-12,
            "D6 single-orbit cv_5fold = {}",
            d6.cv_5fold
        );
        // True cross-orbit 62-direction CV: D6 and Z3 are comparable (no 1e13 claim).
        assert!(
            (d6.cv_all - 7.760e-2).abs() < 5.0e-3,
            "D6 cv_all = {}",
            d6.cv_all
        );
        assert!(
            (z3.cv_all - 7.935e-2).abs() < 5.0e-3,
            "Z3 cv_all = {}",
            z3.cv_all
        );
        assert!(
            (shift.cv_all - 1.292e-1).abs() < 1.0e-2,
            "D6_shift cv_all = {}",
            shift.cv_all
        );
        // Constrained stationary states: non-zero Lagrange multiplier on all meshes.
        assert!((d6.mu_q + 0.1559).abs() < 5.0e-3, "D6 mu_Q = {}", d6.mu_q);
        let path =
            std::env::temp_dir().join(format!("w8_fopt_bubble_d6_{}.vtu", std::process::id()));
        export_d6_bubble_vtu(&path).expect("vtu export");
        let text = std::fs::read_to_string(&path).expect("read vtu");
        assert!(text.contains("Name=\"h_field\""));
        assert!(text.contains("Name=\"s_field\""));
        assert!(text.contains("Name=\"wall_energy_density\""));
        let _ = std::fs::remove_file(&path);
    }
}
