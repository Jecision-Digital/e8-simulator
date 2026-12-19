mod cw9_radion_acoustic {
    //! v0.9 四道快速單元鎖（純 Rust、零外部依賴）。
    //!
    //! 執行：`cargo test --release -p sim-search cw9_radion_acoustic`

    use sim_search::suites::cw9_acoustic_universe::{
        d6_double_wall_filter_rows, dperp_alpha_table, spectral_dimension_row,
        spectral_dimension_table, D6FilterRow,
    };
    use sim_search::suites::cw9_radion_spectrum::{
        c_gammagamma, c_gg, radion_dperp_rows, radion_playground_rows, sm_higgs_widths_gev,
        solve_radion_mixing,
    };

    #[test]
    fn w9_conformal_radion_ghost_free_and_low_energy_trace_anomaly() {
        for &m_phi in &[250.0_f64, 500.0, 1000.0, 3000.0] {
            for &lambda_phi in &[1000.0_f64, 5000.0, 20000.0] {
                let mix = solve_radion_mixing(125.11, m_phi, 1.0 / 6.0, lambda_phi)
                    .expect("conformal mixing must exist");
                assert!(
                    (mix.z2 - 1.0).abs() < 1.0e-15,
                    "xi=1/6 Z^2 = {} (m_phi={m_phi}, lambda={lambda_phi})",
                    mix.z2
                );
                let sum = mix.kappa_v_h * mix.kappa_v_h + mix.kappa_v_phi * mix.kappa_v_phi;
                assert!(
                    (sum - 1.0).abs() < 1.0e-14,
                    "kappa sum rule = {sum} (m_phi={m_phi}, lambda={lambda_phi})"
                );
                assert!(
                    mix.eig_residual < 1.0e-12,
                    "eigenvalue reconstruction residual = {}",
                    mix.eig_residual
                );
            }
        }
        // v0.9.1：課本歸一化自檢（125.11 GeV 純 SM 希格斯）。
        let (gamma_gg_sm, gamma_ggam_sm) = sm_higgs_widths_gev(125.11);
        let gamma_gg_sm_mev = gamma_gg_sm * 1.0e3;
        let gamma_ggam_sm_kev = gamma_ggam_sm * 1.0e6;
        assert!(
            (0.16..=0.23).contains(&gamma_gg_sm_mev),
            "Gamma_LO(h->gg) = {gamma_gg_sm_mev} MeV"
        );
        assert!(
            (8.0..=10.5).contains(&gamma_ggam_sm_kev),
            "Gamma(h->gamma gamma) = {gamma_ggam_sm_kev} keV"
        );
        let target_gg = 23.0 / 3.0;
        let target_gamma = 80.0 / 9.0;
        for &m_phi in &[0.001_f64, 0.01, 0.1, 1.0] {
            let mix = solve_radion_mixing(125.11, m_phi, 0.0, 5000.0)
                .expect("minimal radion mixing must exist");
            let c_gg_phi = c_gg(m_phi, mix.kappa_f_phi, mix.kappa_anom_phi);
            let c_gamma_phi =
                c_gammagamma(m_phi, mix.kappa_v_phi, mix.kappa_f_phi, mix.kappa_anom_phi);
            let ratio_gg = c_gg_phi.re / mix.gamma;
            let ratio_gamma = c_gamma_phi.re / mix.gamma;
            assert!(
                (ratio_gg - target_gg).abs() < 1.0e-4,
                "c_gg/gamma = {ratio_gg} at m_phi={m_phi}"
            );
            assert!(
                (ratio_gamma - target_gamma).abs() < 1.0e-4,
                "c_gamma/gamma = {ratio_gamma} at m_phi={m_phi}"
            );
            assert!(c_gg_phi.im.abs() < 1.0e-12);
            assert!(c_gamma_phi.im.abs() < 1.0e-10);
        }
    }

    #[test]
    fn w9_radion_trace_anomaly_enhances_gg_and_conformal_suppresses_zz() {
        let rows = radion_playground_rows().expect("radion playground rows");
        assert_eq!(rows.len(), 3, "three models expected");
        let singlet = &rows[0];
        let minimal = &rows[1];
        let conformal = &rows[2];
        let singlet_ratio = singlet.kappa_g_phi / singlet.kappa_v_phi;
        let minimal_ratio = minimal.kappa_g_phi / minimal.kappa_v_phi;
        assert!(
            (singlet_ratio - 1.0).abs() < 1.0e-12,
            "pure singlet kappa_g/kappa_V = {singlet_ratio}"
        );
        assert!(
            minimal_ratio > 10.0 * singlet_ratio,
            "radion kappa_g/kappa_V = {minimal_ratio} vs singlet {singlet_ratio}"
        );
        assert!((minimal.kappa_anom_phi - minimal.gamma).abs() < 1.0e-12);
        assert!(conformal.br_jj > 0.85, "BR(jj) = {}", conformal.br_jj);
        assert!(conformal.br_zz < 1.0e-2, "BR(ZZ) = {}", conformal.br_zz);
        assert!(conformal.h125_pass);
        assert!(conformal.all_green, "conformal row must pass at 5 TeV");
        assert!(minimal.h125_pass);
        assert!(conformal.kappa_anom_phi > 0.0);
    }

    #[test]
    fn w9_spectral_dimension_unfolds_4_to_7_to_0() {
        let low = spectral_dimension_row(1.0e15).expect("low-scale row");
        assert!((low.d_s_island1 - 4.0).abs() < 1.0e-6);
        assert!((low.d_s_island2 - 4.0).abs() < 1.0e-6);
        let rising = spectral_dimension_row(1.0e17).expect("rising row");
        assert!(rising.d_s_island1 > low.d_s_island1);
        let mid = spectral_dimension_row(1.0e18).expect("mid-scale row");
        assert!(
            mid.d_s_island1 > 6.0,
            "island1 d_s(1e18) = {}",
            mid.d_s_island1
        );
        assert!(
            mid.d_s_island2 > 6.0,
            "island2 d_s(1e18) = {}",
            mid.d_s_island2
        );
        assert!(mid.d_s_island1 > rising.d_s_island1);
        let table = spectral_dimension_table().expect("spectral dimension table");
        assert_eq!(table.len(), 16);
        let peak1 = table
            .iter()
            .map(|r| r.d_s_island1)
            .fold(f64::NEG_INFINITY, f64::max);
        let peak2 = table
            .iter()
            .map(|r| r.d_s_island2)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(peak1 > 6.0 && peak2 > 6.0, "peaks {peak1} {peak2}");
        let high = spectral_dimension_row(1.0e20).expect("high-scale row");
        assert!(high.d_s_island1 < 0.5);
        assert!(high.d_s_island2 < 0.5);
        assert!(high.d_s_island1 < mid.d_s_island1);
        let alpha = dperp_alpha_table();
        assert_eq!(alpha.len(), 4);
        let expected_sq = [1.0 / 6.0, 3.0 / 10.0, 3.0 / 8.0, 7.0 / 18.0];
        for (row, target) in alpha.iter().zip(expected_sq) {
            assert!((row.alpha_sq - target).abs() < 1.0e-15);
            assert!((row.alpha_abs - target.sqrt()).abs() < 1.0e-15);
        }
    }

    #[test]
    fn w9_d6_double_wall_gaussian_filter_hierarchy_and_dark_isolation() {
        let rows = d6_double_wall_filter_rows().expect("D6 double-wall filter rows");
        let same: Vec<&D6FilterRow> = rows.iter().filter(|r| r.mode == "same_wall").collect();
        assert_eq!(same.len(), 5);
        assert!((same[0].overlap - 1.0).abs() < 1.0e-8);
        for w in same.windows(2) {
            assert!(
                w[1].overlap < w[0].overlap,
                "same-wall overlap not monotone: {} -> {}",
                w[0].overlap,
                w[1].overlap
            );
        }
        let last = same[same.len() - 1];
        assert!(
            last.suppression > 1.0e3,
            "same-wall suppression r0=0->3.5 = {}",
            last.suppression
        );
        assert!(last.overlap < 1.0e-3);
        let cross: Vec<&D6FilterRow> = rows.iter().filter(|r| r.mode == "cross_wall").collect();
        assert_eq!(cross.len(), 3);
        for w in cross.windows(2) {
            assert!(
                w[1].overlap < w[0].overlap,
                "cross-wall overlap not monotone: {} -> {}",
                w[0].overlap,
                w[1].overlap
            );
        }
        assert!(cross[0].overlap > 1.0e-5);
        assert!(cross[2].overlap < 1.0e-9);
        for r in &cross {
            assert!(r.weight_l < 1.0e-2);
            assert!(r.weight_r > 0.99);
        }
        let r_wall = rows
            .iter()
            .find(|r| r.mode == "R_wall_pure")
            .expect("R-wall row");
        assert!(
            r_wall.overlap.abs() < 1.0e-15,
            "R-wall overlap = {}",
            r_wall.overlap
        );
        assert!(r_wall.weight_l < 1.0e-15);
        assert!((r_wall.weight_r - 1.0).abs() < 1.0e-12);
    }

    #[test]
    fn w9_dperp_scaling_is_uniform_and_keeps_zz_at_1000_gev() {
        let rows = radion_dperp_rows().expect("dperp rows");
        let targets = [
            (1.0_f64, 1.076686_f64),
            (3.0, 1.444526),
            (6.0, 1.615029),
            (7.0, 1.644665),
        ];
        let a1 = (1.0_f64 / 6.0).sqrt();
        for (d, target) in targets {
            let row = rows
                .iter()
                .find(|r| {
                    (r.d_perp - d).abs() < 1.0e-9
                        && (r.xi - 1.0 / 6.0).abs() < 1.0e-6
                        && (r.m_phi_gev - 1000.0).abs() < 1.0e-6
                })
                .unwrap_or_else(|| panic!("missing d_perp={d} row"));
            let got = row.lambda_phi_min_gev / 1000.0;
            assert!(
                (got - target).abs() < 1.0e-4,
                "d_perp={d} Lambda_min={got} TeV, expected {target}"
            );
            assert_eq!(row.dominant_channel.as_str(), "ZZ", "d_perp={d}");
            assert!(
                (row.alpha_abs / a1 - row.coupling_scale).abs() < 1.0e-12,
                "d_perp={d} coupling_scale={} vs alpha ratio={}",
                row.coupling_scale,
                row.alpha_abs / a1
            );
        }
    }
}
