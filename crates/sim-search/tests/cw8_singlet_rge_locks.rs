mod cw8_singlet_rge {
    //! v0.8-W1 四道快速單元鎖（純 Rust、零外部依賴）。
    //!
    //! 執行：`cargo test --release -p sim-search cw8_singlet_rge`

    use sim_search::suites::cw8_higgs_inputs::{
        evaluate_ir_oracle, invert_from_lam_s, invert_from_v_sigma, ALPHA_S_MZ,
        BUTTAZZO_ALPHA_S_REF, BUTTAZZO_M_T_REF_GEV, M_H_POLE_GEV, M_T_POLE_ERR, M_T_POLE_GEV,
        M_W_POLE_GEV, UV_LAMBDA_H_MAX, UV_LAMBDA_H_MIN, V_EW_GEV,
    };
    use sim_search::suites::cw8_singlet_rge::{
        beta_sm_one_loop, beta_sm_two_loop, delta_beta_singlet_one_loop,
        delta_beta_singlet_two_loop, gamma_h_two_loop_singlet, initial_couplings_sm, run_pure_sm,
        run_rge, Couplings, RgeConfig, SingletMatch, DEFAULT_DT,
    };

    fn in_uv_window(lam_h: f64) -> bool {
        lam_h.is_finite() && (UV_LAMBDA_H_MIN..=UV_LAMBDA_H_MAX).contains(&lam_h)
    }

    #[test]
    fn w1_o5_exact_two_loop_reduction() {
        for &lam in &[0.1_f64, 0.3] {
            let c = Couplings {
                lam_h: lam,
                lam_hs: lam,
                lam_s: lam,
                ..Default::default()
            };
            let one = beta_sm_one_loop(&c).add_scaled(&delta_beta_singlet_one_loop(&c), 1.0);
            let two = beta_sm_two_loop(&c).add_scaled(&delta_beta_singlet_two_loop(&c), 1.0);
            let target1 = 26.0 * lam * lam;
            let target2 = -348.0 * lam * lam * lam;
            for (got, target) in [
                (one.lam_h, target1),
                (one.lam_hs, target1),
                (one.lam_s, target1),
                (two.lam_h, target2),
                (two.lam_hs, target2),
                (two.lam_s, target2),
            ] {
                assert!((got - target).abs() < 1.0e-14, "got {got}, target {target}");
            }

            let c_sm = Couplings {
                lam_h: lam,
                ..Default::default()
            };
            let sm_b2 = beta_sm_two_loop(&c_sm).lam_h;
            assert!((sm_b2 - (-312.0 * lam.powi(3))).abs() < 1.0e-14);

            let c_singlet = Couplings {
                lam_s: lam,
                ..Default::default()
            };
            let singlet_b2 = delta_beta_singlet_two_loop(&c_singlet).lam_s;
            assert!((singlet_b2 - (-204.0 * lam.powi(3))).abs() < 1.0e-14);

            assert!((gamma_h_two_loop_singlet(lam) - lam * lam).abs() < 1.0e-14);
        }
    }

    #[test]
    fn w1_pure_sm_buttazzo_benchmark_and_mt_band() {
        let reference = run_pure_sm(
            M_H_POLE_GEV,
            BUTTAZZO_M_T_REF_GEV,
            M_W_POLE_GEV,
            BUTTAZZO_ALPHA_S_REF,
            DEFAULT_DT,
        );
        let mu_inst = reference
            .mu_inst_gev
            .expect("pure SM must develop an instability scale");
        let log_mu_inst = mu_inst.log10();
        assert!(
            (9.5..=11.2).contains(&log_mu_inst),
            "log10(mu_inst/GeV) = {log_mu_inst}"
        );
        assert!(reference.lam_h_island1 < 0.0);
        assert!(reference.lam_h_island2 < 0.0);

        let central = run_pure_sm(
            M_H_POLE_GEV,
            M_T_POLE_GEV,
            M_W_POLE_GEV,
            ALPHA_S_MZ,
            DEFAULT_DT,
        );
        let lower_mt = run_pure_sm(
            M_H_POLE_GEV,
            M_T_POLE_GEV - M_T_POLE_ERR,
            M_W_POLE_GEV,
            ALPHA_S_MZ,
            DEFAULT_DT,
        );
        let mu_central = central
            .mu_inst_gev
            .expect("central pure SM must be unstable");
        let mu_lower = lower_mt
            .mu_inst_gev
            .expect("lower-m_t pure SM must be unstable");
        assert!(
            mu_lower > mu_central,
            "lower m_t must raise mu_inst: {mu_lower} vs {mu_central}"
        );

        let coarse = run_pure_sm(
            M_H_POLE_GEV,
            BUTTAZZO_M_T_REF_GEV,
            M_W_POLE_GEV,
            BUTTAZZO_ALPHA_S_REF,
            DEFAULT_DT,
        );
        let fine = run_pure_sm(
            M_H_POLE_GEV,
            BUTTAZZO_M_T_REF_GEV,
            M_W_POLE_GEV,
            BUTTAZZO_ALPHA_S_REF,
            DEFAULT_DT / 2.0,
        );
        assert!((coarse.lam_h_island1 - fine.lam_h_island1).abs() < 1.0e-6);
        assert!((coarse.lam_h_island2 - fine.lam_h_island2).abs() < 1.0e-6);
        let coarse_log = coarse
            .mu_inst_gev
            .expect("coarse run must be unstable")
            .log10();
        let fine_log = fine.mu_inst_gev.expect("fine run must be unstable").log10();
        assert!((coarse_log - fine_log).abs() < 1.0e-6);
    }

    #[test]
    fn w1_singlet_closed_form_inversion_sign_flip_and_ir_oracle() {
        // Exact 2x2 mass-matrix eigenvalue reconstruction for both sin(theta) signs.
        for &sin_theta in &[0.20_f64, -0.20] {
            for &v_sigma in &[300.0_f64, 1200.0] {
                let inv = invert_from_v_sigma(M_H_POLE_GEV, 500.0, sin_theta, v_sigma, V_EW_GEV);
                let eigs = inv.mass_squared_eigenvalues();
                let mh2 = M_H_POLE_GEV * M_H_POLE_GEV;
                let ms2 = 500.0_f64 * 500.0;
                assert!((eigs[0] - mh2).abs() < 1.0e-12 * mh2);
                assert!((eigs[1] - ms2).abs() < 1.0e-12 * ms2);
            }
            let inv = invert_from_lam_s(M_H_POLE_GEV, 500.0, sin_theta, 0.18, V_EW_GEV);
            let eigs = inv.mass_squared_eigenvalues();
            let mh2 = M_H_POLE_GEV * M_H_POLE_GEV;
            let ms2 = 500.0_f64 * 500.0;
            assert!((eigs[0] - mh2).abs() < 1.0e-12 * mh2);
            assert!((eigs[1] - ms2).abs() < 1.0e-12 * ms2);
        }

        // Negative tree-level shift for m_sigma < m_h.
        for &sin_theta in &[0.15_f64, -0.15] {
            let heavy = invert_from_lam_s(M_H_POLE_GEV, 500.0, sin_theta, 0.18, V_EW_GEV);
            let light = invert_from_lam_s(M_H_POLE_GEV, 95.0, sin_theta, 0.18, V_EW_GEV);
            assert!(heavy.dlam_tree > 0.0);
            assert!(light.dlam_tree < 0.0);
        }

        // kappa_lambda sign flip:
        // sin(theta)>0 -> kappa_lambda<1; sin(theta)<0 -> kappa_lambda>1
        // (the second requires the v/v_sigma term to dominate, chosen here at
        // lambda_s=10 which stays perturbative).
        let plus = invert_from_lam_s(M_H_POLE_GEV, 200.0, 0.30, 10.0, V_EW_GEV);
        let minus = invert_from_lam_s(M_H_POLE_GEV, 200.0, -0.30, 10.0, V_EW_GEV);
        assert!(plus.kappa_lam < 1.0);
        assert!(minus.kappa_lam > 1.0);
        assert!(plus.lam_s < 4.0 * std::f64::consts::PI);
        assert!(minus.lam_s < 4.0 * std::f64::consts::PI);

        // IR oracle excludes |sin(theta)|=0.40 and passes |sin(theta)|=0.10.
        for &sin_theta in &[0.40_f64, -0.40] {
            let inv = invert_from_lam_s(M_H_POLE_GEV, 500.0, sin_theta, 0.18, V_EW_GEV);
            let verdict =
                evaluate_ir_oracle(M_H_POLE_GEV, 500.0, sin_theta, inv.v_sigma_gev, inv.lam_hs);
            assert!(!verdict.ir_pass);
            assert!(!verdict.mu_h_pass);
        }
        for &sin_theta in &[0.10_f64, -0.10] {
            let inv = invert_from_lam_s(M_H_POLE_GEV, 500.0, sin_theta, 0.18, V_EW_GEV);
            let verdict =
                evaluate_ir_oracle(M_H_POLE_GEV, 500.0, sin_theta, inv.v_sigma_gev, inv.lam_hs);
            assert!(verdict.ir_pass);
            assert!(verdict.mu_h_pass && verdict.kappa_lam_pass && verdict.br_inv_pass);
        }

        // BR(h -> sigma sigma) formula and hard gate for m_sigma < m_h/2.
        let small_br = evaluate_ir_oracle(M_H_POLE_GEV, 50.0, 0.0, 1000.0, 0.003);
        assert!(small_br.br_inv > 0.0 && small_br.br_inv < 0.107);
        assert!(small_br.br_inv_pass && small_br.ir_pass);
        let huge_br = evaluate_ir_oracle(M_H_POLE_GEV, 50.0, 0.0, 1000.0, 0.50);
        assert!(huge_br.br_inv > 0.107);
        assert!(!huge_br.br_inv_pass);
        assert!(!huge_br.ir_pass);
        let no_decay = evaluate_ir_oracle(M_H_POLE_GEV, 95.0, 0.10, 500.0, 0.50);
        assert_eq!(no_decay.br_inv, 0.0);
        assert!(no_decay.br_inv_pass);
    }

    #[test]
    fn w1_singlet_rescues_vacuum_and_hits_v07_uv_islands() {
        let init = initial_couplings_sm(M_H_POLE_GEV, M_T_POLE_GEV, M_W_POLE_GEV, ALPHA_S_MZ);

        // A valid TeV singlet witness that simultaneously satisfies full
        // stability, full perturbativity, the 2026-12 IR oracle, and hits the
        // sim-v0.7.0 UV lambda_h window at both island 1 and island 2.
        let witness_m_sigma = 500.0;
        let witness_sin = 0.22;
        let witness_lam_s = 0.18;
        let inv = invert_from_lam_s(
            M_H_POLE_GEV,
            witness_m_sigma,
            witness_sin,
            witness_lam_s,
            V_EW_GEV,
        );
        let oracle = evaluate_ir_oracle(
            M_H_POLE_GEV,
            witness_m_sigma,
            witness_sin,
            inv.v_sigma_gev,
            inv.lam_hs,
        );
        assert!(oracle.ir_pass);
        let cfg = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
            witness_m_sigma,
            SingletMatch {
                dlam_tree: inv.dlam_tree,
                lam_hs: inv.lam_hs,
                lam_s: witness_lam_s,
            },
        );
        let run = run_rge(init, M_T_POLE_GEV, cfg);
        assert!(run.completed);
        assert!(!run.landau_pole);
        assert!(run.stable_all);
        assert!(run.pert_pass);
        assert!(run.mu_inst_gev.is_none());
        assert!(in_uv_window(run.lam_h_island1));
        assert!(in_uv_window(run.lam_h_island2));

        // A second independent witness (m_sigma = 1 TeV, sin(theta)=0.11).
        let inv2 = invert_from_lam_s(M_H_POLE_GEV, 1000.0, 0.11, 0.18, V_EW_GEV);
        let oracle2 = evaluate_ir_oracle(M_H_POLE_GEV, 1000.0, 0.11, inv2.v_sigma_gev, inv2.lam_hs);
        assert!(oracle2.ir_pass);
        let cfg2 = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
            1000.0,
            SingletMatch {
                dlam_tree: inv2.dlam_tree,
                lam_hs: inv2.lam_hs,
                lam_s: 0.18,
            },
        );
        let run2 = run_rge(init, M_T_POLE_GEV, cfg2);
        assert!(run2.completed && run2.stable_all && run2.pert_pass);
        assert!(in_uv_window(run2.lam_h_island1));
        assert!(in_uv_window(run2.lam_h_island2));

        // Too large lambda_s(m_sigma)=0.35 must trigger a scalar Landau pole.
        let inv_landau = invert_from_lam_s(M_H_POLE_GEV, 500.0, 0.20, 0.35, V_EW_GEV);
        let cfg_landau = RgeConfig::eft(DEFAULT_DT).with_singlet_threshold(
            500.0,
            SingletMatch {
                dlam_tree: inv_landau.dlam_tree,
                lam_hs: inv_landau.lam_hs,
                lam_s: 0.35,
            },
        );
        let landau_run = run_rge(init, M_T_POLE_GEV, cfg_landau);
        assert!(landau_run.landau_pole);
        assert!(!landau_run.pert_pass);
        assert!(!landau_run.completed);
    }
}
