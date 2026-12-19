mod cw10_lorentzian_qg {
    //! v0.9.2 Path II (QG-4B) locks (pure Rust).
    //!
    //! Run: `cargo test --release -p sim-search --test cw10_lorentzian_qg_locks_b`
    //!
    //! Cheap sets: Table 3 uses 8 rows (each 5-point WDW finite difference needs five
    //! thimble evaluations); Table 4 uses 18 rows with 8000-step RK4 shooting. Both locks
    //! stay well under the 2.5 s budget in release mode.

    use sim_search::suites::cw10_lefschetz_thimble::{
        halliwell_discriminant, halliwell_h, halliwell_saddles, lorentzian_gl, table3_rows,
        table4_rows, Complex, CURVATURE_K, FLT_Q1, LAMBDA_COSMO, PLANCK_HBAR, Q_NECK,
        THIMBLE_PHASE_TOL, WDW_TOL,
    };

    #[test]
    fn w10_lefschetz_thimble_zero_oscillation_and_exact_wdw_cross_check() {
        let rows = table3_rows().expect("table3 rows");
        assert_eq!(rows.len(), 8, "expected 2 x 4 Table 3 rows");
        for row in &rows {
            assert_eq!(row.region, "tunneling");
            assert_eq!(row.saddle_count, 1);
            assert!(
                row.monotone_decay,
                "Re(h) must strictly decrease along the thimble (q0={}, q1={})",
                row.q0, row.q1
            );
            assert!(
                row.phase_residual < THIMBLE_PHASE_TOL,
                "phase residual {} >= {THIMBLE_PHASE_TOL} at (q0={}, q1={})",
                row.phase_residual,
                row.q0,
                row.q1
            );
            assert!(
                row.res_wdw < WDW_TOL,
                "WDW residual {} >= {WDW_TOL} at (q0={}, q1={})",
                row.res_wdw,
                row.q0,
                row.q1
            );
            assert!(row.gl_abs > 0.0 && row.gl_abs.is_finite());
            // Upper Vilenkin saddle action and forbidden lower saddle (n2 = 0).
            let row_saddles = halliwell_saddles(row.q0, row.q1).expect("row saddle");
            assert_eq!(row_saddles.len(), 1);
            let n1 = row_saddles[0];
            let h1 = halliwell_h(n1, row.q0, row.q1);
            let amp = CURVATURE_K - LAMBDA_COSMO * row.q0 / 3.0;
            let re_exact = -(6.0 / (PLANCK_HBAR * LAMBDA_COSMO)) * amp.powf(1.5);
            assert!(
                (h1.re - re_exact).abs() < 1.0e-12,
                "Re h(N1) = {} vs exact {re_exact}",
                h1.re
            );
            let n2 = Complex::new(n1.re, -n1.im);
            assert!(halliwell_h(n2, row.q0, row.q1).re > 0.0);
        }
        // Exact upper-half Vilenkin saddle and action at q0=0, q1=6.
        let saddles = halliwell_saddles(0.0, 6.0).expect("saddles");
        assert_eq!(saddles.len(), 1);
        let n1 = saddles[0];
        assert!((n1.re - 3.0).abs() < 1.0e-12);
        assert!((n1.im - 3.0).abs() < 1.0e-12);
        let h1 = halliwell_h(n1, 0.0, 6.0);
        assert!((h1.re + 6.0).abs() < 1.0e-12, "Re h(N1) = {}", h1.re);
        let n2 = Complex::new(n1.re, -n1.im);
        let h2 = halliwell_h(n2, 0.0, 6.0);
        assert!(h2.re > 0.0, "Re h(N2) = {} must be positive", h2.re);
        // Discriminant factorization: 144 (3k - q0)(3k - q1) = 144 * 3 * (-3).
        let disc = halliwell_discriminant(0.0, 6.0);
        assert!((disc + 1296.0).abs() < 1.0e-9, "discriminant = {disc}");
        assert!((Q_NECK - 3.0).abs() < 1.0e-15);
        // Absolute normalization check against a direct rotated-contour integral.
        let gl = lorentzian_gl(0.0, 6.0).expect("G_L at q0=0, q1=6");
        assert!(
            (gl.re - 0.002_399_128_045_948_641).abs() < 1.0e-9,
            "G_L real = {}",
            gl.re
        );
        assert!(
            (gl.im - 0.000_727_983_945_977_305_5).abs() < 1.0e-9,
            "G_L imag = {}",
            gl.im
        );
        // Classically allowed region: two real saddles, both thimbles summed.
        let allowed = halliwell_saddles(3.5, 6.0).expect("allowed saddles");
        assert_eq!(allowed.len(), 2);
        assert!(allowed[0].im == 0.0 && allowed[1].im == 0.0);
        assert!(allowed[0].re > 0.0 && allowed[1].re > allowed[0].re);
        let gl_allowed = lorentzian_gl(3.5, 6.0).expect("allowed G_L");
        assert!(
            (gl_allowed.re - 2.570_828_192_215_433).abs() < 1.0e-7,
            "allowed G_L real = {}",
            gl_allowed.re
        );
        assert!(
            (gl_allowed.im - 0.780_084_103_872_276_9).abs() < 1.0e-7,
            "allowed G_L imag = {}",
            gl_allowed.im
        );
    }

    #[test]
    fn w10_flt_perturbation_audit_tunneling_vs_lorentzian_neck() {
        let rows = table4_rows().expect("table4 rows");
        assert_eq!(rows.len(), 18, "expected 6 x 3 Table 4 rows");
        for row in &rows {
            assert!((row.q1 - FLT_Q1).abs() < 1.0e-15);
            if row.q0 < Q_NECK {
                assert!(row.tunneling, "q0={} must be tunneling", row.q0);
                assert!(row.ns_im > 0.0, "Vilenkin saddle has Im N_s > 0");
                assert!(
                    row.w_damp < 0.0,
                    "FLT instability expected: w_damp={} (q0={}, ell={})",
                    row.w_damp,
                    row.q0,
                    row.ell
                );
            } else {
                assert!(!row.tunneling);
                assert!(row.q0 > Q_NECK);
                assert!(row.ns_im == 0.0, "real bounce saddle must be purely real");
                assert!(
                    row.w_damp.abs() < 1.0e-12,
                    "w_damp must vanish at real saddle: {} (ell={})",
                    row.w_damp,
                    row.ell
                );
            }
        }
        // ell = 0 analytic on-shell action: S = q0 q1 / (2 N_s).
        let row_l0 = rows
            .iter()
            .find(|r| (r.q0 - 0.25).abs() < 1.0e-12 && r.ell == 0)
            .expect("q0=0.25 ell=0 row");
        let ns = Complex::new(row_l0.ns_re, row_l0.ns_im);
        let s_exact = Complex::new(0.25 * FLT_Q1, 0.0) * ns.inv() * 0.5;
        assert!((row_l0.s_beta_re - s_exact.re).abs() < 1.0e-7);
        assert!((row_l0.s_beta_im - s_exact.im).abs() < 1.0e-7);
        assert!((row_l0.w_damp - s_exact.im).abs() < 1.0e-7);
        // Approaching the neck from the tunneling side reduces the ell=0 instability.
        let r295 = rows
            .iter()
            .find(|r| (r.q0 - 2.95).abs() < 1.0e-12 && r.ell == 0)
            .expect("q0=2.95 ell=0 row");
        let r250 = rows
            .iter()
            .find(|r| (r.q0 - 2.50).abs() < 1.0e-12 && r.ell == 0)
            .expect("q0=2.50 ell=0 row");
        assert!(r295.w_damp.abs() < r250.w_damp.abs());
        // Pure real Lorentzian bounce at q0=3.50: all ell channels have Im S = 0, w_damp = 0.
        let r350 = rows
            .iter()
            .find(|r| (r.q0 - 3.50).abs() < 1.0e-12 && r.ell == 6)
            .expect("q0=3.50 ell=6 row");
        assert!(r350.s_beta_im.abs() < 1.0e-12);
        assert!(r350.w_damp == 0.0);
    }
}
