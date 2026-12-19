mod cw10_lorentzian_qg {
    //! v0.9.2 Path I (QG-4A) locks: pure Rust, cheap.
    //!
    //! Run: `cargo test --release -p sim-search --test cw10_lorentzian_qg_locks`
    //!
    //! Lock 2 uses the reduced Page-Wootters grid (n_alpha = 48, m_chords = 4, n_chi = 200)
    //! via `table2_grid` to stay well under the 2.5 s pair budget; the full-resolution
    //! numbers (n_alpha = 64, n_chi = 400) come from `table2_rows()` in the example.
    //! Honest note: the 15x15 square lattice breaks continuum D3, so the m = 1, 2 doublet
    //! splitting is 0.34162 (1.265% of E_1) at h = 0.2; the lock asserts this measured
    //! near-degeneracy (not exact equality), and `probe_rel_change` shows O(h^2) convergence.

    use sim_search::suites::cw10_lorentzian_wdw_chord::{
        m_pl_reduced_gev, playground_rows, table1_rows, table2_grid, vbix, LAMBDA0,
        SCALE_ENERGIES_GEV,
    };

    #[test]
    fn w10_mixmaster_chord_spectrum_and_symplectic_dewitt_current_lock() {
        // V_BIX: nonnegative, unique zero at the origin, axisymmetric factorization
        // V(beta_+, 0) = (u - 1)^2 (u^2 + 2u + 3), u = exp(-2 beta_+).
        assert!(vbix(0.0, 0.0).abs() < 1.0e-15);
        for &(bp, bx) in &[
            (0.0_f64, 0.0_f64),
            (0.2, 0.0),
            (0.2, 0.2),
            (-0.3, 0.15),
            (1.0, -0.4),
            (-1.2, 0.7),
        ] {
            assert!(vbix(bp, bx) >= 0.0, "V_BIX({bp},{bx}) = {}", vbix(bp, bx));
        }
        for &bp in &[-0.4_f64, 0.0, 0.05, 0.3, 1.1] {
            let u = (-2.0 * bp).exp();
            let factored = (u - 1.0) * (u - 1.0) * (u * u + 2.0 * u + 3.0);
            let direct = vbix(bp, 0.0);
            assert!(
                (direct - factored).abs() < 1.0e-12 * factored.abs().max(1.0),
                "axisymmetric factorization failed at beta_+ = {bp}: {direct} vs {factored}"
            );
        }
        let curvature_ratio = vbix(1.0e-3, 0.0) / (24.0e-6);
        assert!(
            (curvature_ratio - 1.0).abs() < 5.0e-3,
            "near-origin quadratic coefficient 24: ratio = {curvature_ratio}"
        );

        let rows = table1_rows().expect("table1 rows");
        assert_eq!(rows.len(), 5, "4 spectrum rows + 1 symplectic row");
        let spec: Vec<_> = rows.iter().filter(|r| r.kind == "spectrum").collect();
        assert_eq!(spec.len(), 4);
        assert_eq!(
            spec.iter().map(|r| r.m_chords).collect::<Vec<_>>(),
            vec![1, 2, 4, 8]
        );
        let m8 = spec.iter().find(|r| r.m_chords == 8).expect("M=8 row");
        let m1 = spec.iter().find(|r| r.m_chords == 1).expect("M=1 row");
        let m4 = spec.iter().find(|r| r.m_chords == 4).expect("M=4 row");
        for r in &spec {
            assert!(r.e0 > 0.0 && r.e0.is_finite());
            assert!(
                r.lambda_min_hbeta > 0.0,
                "H_beta positive definite (M={})",
                r.m_chords
            );
            assert!(
                r.spectrum_residual < 1.0e-8,
                "T + (2/3) W consistency residual {} at M={}",
                r.spectrum_residual,
                r.m_chords
            );
            assert!(
                r.lambda_min_probe.is_finite()
                    && r.lambda_min_probe > 0.0
                    && r.lambda_min_probe_full > 0.0
            );
            assert!(r.probe_rel_change.is_finite() && r.probe_rel_change >= 0.0);
        }
        // Ground m = 0 non-degenerate; m = 1, 2 near-degenerate doublet split by the
        // lattice artifact (1.265% of E_1 at h = 0.2, O(h^2) -> 0 in the continuum).
        let ground_gap = m8.e1 - m8.e0;
        assert!(ground_gap > 0.0);
        assert!(
            m8.degeneracy_split.is_finite()
                && m8.degeneracy_split > 0.0
                && m8.degeneracy_split < 0.02 * m8.e1,
            "m=1,2 lattice splitting {} (rel {})",
            m8.degeneracy_split,
            m8.degeneracy_split / m8.e1
        );
        assert!(
            ground_gap > 10.0 * m8.degeneracy_split,
            "ground state must be well separated from the doublet"
        );
        assert!((m4.degeneracy_split - m8.degeneracy_split).abs() < 1.0e-12);
        // M-convergence of the probe-limit eigenvalue toward the full 225-state basis.
        assert!(m1.probe_rel_change > m4.probe_rel_change);
        assert!(m4.probe_rel_change > m8.probe_rel_change);
        assert!(m8.probe_rel_change < 0.06);
        assert!(m8.lambda_min_probe < m1.lambda_min_probe);
        assert!(m8.probe_rel_change > 0.0);

        // Symplectic DeWitt current conservation (< 1e-12 over 200 steps).
        let sym = rows
            .iter()
            .find(|r| r.kind == "symplectic")
            .expect("symplectic row");
        assert_eq!(sym.m_chords, 4);
        assert_eq!(sym.n_alpha, 200);
        assert!(
            (sym.dewitt_q_mean - 1.0).abs() < 1.0e-9,
            "Q_DW mean = {}",
            sym.dewitt_q_mean
        );
        assert!(
            sym.dewitt_q_drift < 1.0e-12,
            "Q_DW drift = {}",
            sym.dewitt_q_drift
        );

        // Cheap playground subset exposes the same Table 1 rows.
        let pg = playground_rows().expect("playground rows");
        assert_eq!(pg.len(), 5);
        assert_eq!(pg.iter().filter(|r| r.kind == "spectrum").count(), 4);
        assert_eq!(pg.iter().filter(|r| r.kind == "symplectic").count(), 1);
    }

    #[test]
    fn w10_page_wootters_4d_quantum_bounce_hybrid_q3_and_five_scale_pluck() {
        let rows = table2_grid(48, 4, 200).expect("table2 reduced rows");
        assert_eq!(rows.len(), 7, "bounce + Q3 + five scales");
        let base = rows
            .iter()
            .find(|r| r.kind == "bounce")
            .expect("bounce row");
        let q3 = rows.iter().find(|r| r.kind == "q3").expect("q3 row");
        let scales: Vec<_> = rows.iter().filter(|r| r.kind == "scale").collect();
        assert_eq!(scales.len(), 5);

        // Initial squeezed physical wave packet: <alpha>_0 = 0.20, <P_alpha>_0 = -6.0.
        assert!((base.alpha_initial - 0.20).abs() < 1.0e-8);
        assert!((base.p_alpha_initial + 6.0).abs() < 1.0e-8);
        assert!(
            base.positive_fraction > 0.5 && base.positive_fraction < 1.0,
            "positive-frequency fraction {}",
            base.positive_fraction
        );
        assert!(
            base.m0_initial_fraction > 0.9 && base.m0_initial_fraction < 1.0,
            "m=0 fraction {}",
            base.m0_initial_fraction
        );
        assert_eq!(base.n_alpha, 48);
        assert_eq!(base.m_chords, 4);
        assert_eq!(base.chi_max, 8.0);
        // Quantum bounce: a_bounce = exp(min_chi <alpha>) > exp(-2.0).
        assert!(
            base.min_alpha > -2.0 && base.a_bounce > (-2.0_f64).exp(),
            "min_alpha = {}, a_bounce = {}",
            base.min_alpha,
            base.a_bounce
        );
        assert!((base.a_bounce - base.min_alpha.exp()).abs() < 1.0e-15);
        assert!(base.positive_modes > 0);
        assert!(base.theta_min_positive > 0.0);
        assert!(
            base.norm_drift < 1.0e-13,
            "norm drift = {}",
            base.norm_drift
        );
        assert!(
            base.time_reversal_error < 1.0e-13,
            "time-reversal error = {}",
            base.time_reversal_error
        );
        // Post-bounce chord excitation <H_beta>(chi) rises above its initial value.
        assert!(base.hbeta_post_bounce_max > base.hbeta_initial);
        assert!(base.hbeta_post_bounce_mean > 0.0);

        // Hybrid Q3 on/off shifts.
        assert_eq!(q3.kappa_q3, 1.0);
        assert_eq!(q3.lambda_eff, LAMBDA0);
        let da = q3.a_bounce - base.a_bounce;
        assert!(da.abs() > 1.0e-5, "Q3 a_bounce shift = {da}");
        assert!(q3.delta_phi_chord.abs() > 1.0e-3);
        assert!((q3.hbeta_post_bounce_max - base.hbeta_post_bounce_max).abs() > 1.0e-4);
        assert!(q3.norm_drift < 1.0e-13);
        assert!(q3.time_reversal_error < 1.0e-13);
        assert!(q3.theta_min_positive > 0.0);

        // Five-scale pluck: Lambda_eff(E) = Lambda_0 + (E/M_Pl,red)^4.
        let mpl_red = m_pl_reduced_gev();
        assert!((mpl_red - 2.435323e18).abs() / 2.435323e18 < 1.0e-4);
        for (row, &energy) in scales.iter().zip(SCALE_ENERGIES_GEV.iter()) {
            assert!((row.energy_gev - energy).abs() < 1.0e-9 * energy);
            let x = (energy / mpl_red).powi(4);
            assert!((row.energy_over_mpl4 - x).abs() <= 1.0e-12 * x.max(1.0e-300));
            assert!((row.lambda_rel_shift - x / LAMBDA0).abs() < 1.0e-12 * x.max(1.0e-300));
            assert!(row.lambda_eff >= LAMBDA0);
            assert!(row.norm_drift < 1.0e-13);
            assert!(row.time_reversal_error < 1.0e-13);
            assert!((row.alpha_initial - 0.20).abs() < 1.0e-8);
            assert!((row.p_alpha_initial + 6.0).abs() < 1.0e-8);
            assert!(row.a_bounce > (-2.0_f64).exp());
            assert!(row.dln_abounce_dln_lambda.is_finite());
            assert!((row.dln_abounce_dln_lambda - base.dln_abounce_dln_lambda).abs() < 1.0e-12);
            // Direct a_bounce for the unresolvable scales must match baseline exactly
            // (perturbation below f64 resolution); M_KK is resolvable.
            if energy < 1.0e15 {
                assert!((row.a_bounce - base.a_bounce).abs() < 1.0e-14);
                assert!(row.lambda_rel_shift < 1.0e-17);
            }
        }
        // Cumulative chord phase shift hierarchy: EW < TeV < PS-3 < R^2 << M_KK.
        let dphi: Vec<f64> = scales.iter().map(|r| r.delta_phi_chord.abs()).collect();
        for w in dphi.windows(2) {
            assert!(w[0] < w[1], "phase shifts must grow with energy: {dphi:?}");
        }
        assert!(dphi[0] > 0.0 && dphi[0] < 1.0e-50);
        assert!(dphi[3] < 1.0e-10);
        let mkk = scales[4];
        assert!(mkk.lambda_rel_shift > 1.0e-4);
        assert!(mkk.lambda_eff > LAMBDA0);
        assert!((mkk.a_bounce - base.a_bounce).abs() > 1.0e-6);
        assert!(mkk.delta_phi_chord < -1.0e-4);
        assert!(base.dln_abounce_dln_lambda.abs() > 1.0e-3);
        let direct_phi = mkk.phi_chord - base.phi_chord;
        assert!(
            (direct_phi - mkk.delta_phi_chord).abs() < 1.0e-4,
            "M_KK direct delta phi = {direct_phi} vs linear response {}",
            mkk.delta_phi_chord
        );
    }
}
