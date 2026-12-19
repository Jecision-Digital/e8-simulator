mod cw6_double_wall {
    //! v0.7-W3 Wall 1 快速鎖（純 Rust；兩道鎖合計目標 < 8 s）。
    //!
    //! 1. `w3_coupled_5cell_double_wall_gradient_and_csaki_asymmetry`：
    //!    1A 耦合作用量解析梯度 vs 中央 FD（h=1e-6，max|g| 尺度 ≥1）< 1e-7；
    //!    ΔV=+2 強屏蔽（p_L<0.35, η<0.55）vs ΔV=-2 塌陷（p_L>0.65, η>0.65），且 η(+2)<η(-2)。
    //! 2. `w3_d6_3d_double_wall_regge_hellmann_feynman_and_ab_switch`：
    //!    1B 雙牆腔 Hellmann–Feynman ∂ε_-/∂R vs 中央 FD < 1e-7；D6 Regge 聯合鬆弛 grad_norm < 1e-7；
    //!    φ_AB 0→π：ΔV=0 列相對 Z_harm 位移 > 1e-3，ΔV=±0.8 列 |η(0)-η(π)| > 1e-3。
    //!    鎖用小腔 `r_box=5.5, r_int=2.8`（V_w=61, 2n=122；純 Rust 單次腔體對角化約 7 ms）。

    use sim_geom::regge::SimplicialComplex;
    use sim_search::suites::cw6_double_wall_regge::{
        build_d6_double_wall_cavity, d6_cavity_state, five_cell_action_and_gradient, table1,
        table1_for_dvs, table2_with_radii, Table1Row, Table2Row,
    };
    use sim_search::ComputeBackend;
    use std::f64::consts::PI;
    use std::time::Instant;

    fn find1<'a>(rows: &'a [Table1Row], mode: &str, dv: f64) -> &'a Table1Row {
        rows.iter()
            .find(|r| r.mode == mode && (r.dv - dv).abs() < 1.0e-12)
            .expect("table1 row")
    }

    fn find2<'a>(rows: &'a [Table2Row], mode: &str, dv: f64, phi: f64) -> &'a Table2Row {
        rows.iter()
            .find(|r| {
                r.mode == mode && (r.dv - dv).abs() < 1.0e-12 && (r.phi_ab - phi).abs() < 1.0e-12
            })
            .expect("table2 row")
    }

    #[test]
    fn w3_coupled_5cell_double_wall_gradient_and_csaki_asymmetry() {
        let t0 = Instant::now();
        let complex = SimplicialComplex::five_cell_s3(1.0).expect("5-cell");
        let flat = complex.flat_sigma();
        let n = flat.len();
        let sigma: Vec<f64> = flat
            .iter()
            .enumerate()
            .map(|(i, s)| s + 0.04 * ((i as f64) * 0.9).sin())
            .collect();
        let h = 1.0e-6_f64;
        let mut max_fd = 0.0_f64;
        for (dv, phi, bare, r) in [
            (0.7_f64, 0.0_f64, false, 2.3_f64),
            (-0.6_f64, PI / 3.0, false, 1.9_f64),
            (1.1_f64, 0.0_f64, true, 2.2_f64),
        ] {
            let (_, g) = five_cell_action_and_gradient(&complex, &sigma, r, dv, phi, bare)
                .expect("analytic gradient");
            let scale = g.iter().map(|v| v.abs()).fold(1.0_f64, f64::max);
            let mut x = sigma.clone();
            x.push(r);
            for k in 0..g.len() {
                let mut xp = x.clone();
                let mut xm = x.clone();
                xp[k] += h;
                xm[k] -= h;
                let fp = five_cell_action_and_gradient(&complex, &xp[..n], xp[n], dv, phi, bare)
                    .expect("fd+")
                    .0;
                let fm = five_cell_action_and_gradient(&complex, &xm[..n], xm[n], dv, phi, bare)
                    .expect("fd-")
                    .0;
                let fd = (fp - fm) / (2.0 * h);
                let rel = (fd - g[k]).abs() / scale;
                if rel > max_fd {
                    max_fd = rel;
                }
                assert!(
                rel < 1.0e-7,
                "gradient FD dv={dv} phi={phi} bare={bare} comp={k}: analytic={} fd={fd} rel={rel}",
                g[k]
            );
            }
        }
        let rows = table1_for_dvs(&[-2.0, 0.0, 2.0]).expect("table1 +-2");
        assert_eq!(rows.len(), 9);
        let plus = find1(&rows, "dw_phi0", 2.0);
        let minus = find1(&rows, "dw_phi0", -2.0);
        let ref_row = find1(&rows, "dw_phi0", 0.0);
        assert!(plus.p_l < 0.35, "p_L(+2)={} must be < 0.35", plus.p_l);
        assert!(
            plus.eta_resp < 0.55,
            "eta(+2)={} must be < 0.55",
            plus.eta_resp
        );
        assert!(minus.p_l > 0.65, "p_L(-2)={} must be > 0.65", minus.p_l);
        assert!(
            minus.eta_resp > 0.65,
            "eta(-2)={} must be > 0.65",
            minus.eta_resp
        );
        assert!(
            plus.eta_resp < minus.eta_resp,
            "eta asymmetry: eta(+2)={} must be < eta(-2)={}",
            plus.eta_resp,
            minus.eta_resp
        );
        let bare_plus = find1(&rows, "bare", 2.0);
        let eta_plus = (plus.r_bar_l - ref_row.r_bar_l) / (bare_plus.r_bar_l - ref_row.r_bar_l);
        assert!((eta_plus - plus.eta_resp).abs() < 1.0e-12);
        assert!(rows.iter().all(|r| r.grad_norm < 1.0e-9));
        let full = table1().expect("table1");
        assert_eq!(full.len(), 21);
        assert!(full
            .iter()
            .all(|r| r.grad_norm < 1.0e-9 && r.eta_resp.is_finite() && r.v_tot.is_finite()));
        println!(
        "[lock1] max FD rel={max_fd:.3e}; dw_phi0 p_L(+2)={:.6} eta(+2)={:.6}; p_L(-2)={:.6} eta(-2)={:.6}; elapsed={:.3}s",
        plus.p_l,
        plus.eta_resp,
        minus.p_l,
        minus.eta_resp,
        t0.elapsed().as_secs_f64()
    );
    }

    #[test]
    fn w3_d6_3d_double_wall_regge_hellmann_feynman_and_ab_switch() {
        let t0 = Instant::now();
        let backend = ComputeBackend::select();
        let (r_box, r_int) = (5.5_f64, 2.8_f64);
        let cavity = build_d6_double_wall_cavity(&backend, r_box, r_int).expect("cavity");
        assert_eq!(cavity.n, 61, "r_int=2.8 should give V_w=61");
        let h = 1.0e-6_f64;
        let mut max_hf = 0.0_f64;
        for (dv, phi, r) in [
            (0.8_f64, 0.0_f64, 2.0_f64),
            (0.0_f64, 0.4_f64, 2.2_f64),
            (-0.8_f64, PI, 2.4_f64),
        ] {
            let st = d6_cavity_state(&cavity, &backend, dv, r, phi).expect("cavity state");
            let ep = d6_cavity_state(&cavity, &backend, dv, r + h, phi)
                .expect("cavity state+")
                .energy;
            let em = d6_cavity_state(&cavity, &backend, dv, r - h, phi)
                .expect("cavity state-")
                .energy;
            let fd = (ep - em) / (2.0 * h);
            let rel = (st.hf_dr - fd).abs() / 1.0_f64.max(st.hf_dr.abs());
            if rel > max_hf {
                max_hf = rel;
            }
            assert!(
                rel < 1.0e-7,
                "HF vs FD dv={dv} phi={phi} r={r}: hf={} fd={fd} rel={rel}",
                st.hf_dr
            );
        }
        let t_tab = Instant::now();
        let rows = table2_with_radii(&backend, r_box, r_int).expect("table2");
        let tab_elapsed = t_tab.elapsed();
        assert_eq!(rows.len(), 12);
        let max_gn = rows.iter().map(|r| r.grad_norm).fold(0.0_f64, f64::max);
        assert!(
            max_gn < 1.0e-7,
            "D6 Regge joint grad_norm {max_gn} must be < 1e-7"
        );
        assert!(rows
            .iter()
            .all(|r| r.eps_rms.is_finite() && r.v_ratio.is_finite() && r.z_harm > 0.0));
        let z0 = find2(&rows, "dw", 0.0, 0.0).z_harm;
        let zpi = find2(&rows, "dw", 0.0, PI).z_harm;
        let z_rel = (zpi - z0).abs() / z0.abs();
        assert!(
            z_rel > 1.0e-3,
            "Z_harm AB switch |Z(pi)-Z(0)|/Z(0)={z_rel} must be > 1e-3"
        );
        let mut eta_switch_min = f64::INFINITY;
        for dv in [0.8_f64, -0.8_f64] {
            let e0 = find2(&rows, "dw", dv, 0.0).eta_resp;
            let epi = find2(&rows, "dw", dv, PI).eta_resp;
            let diff = (e0 - epi).abs();
            assert!(
                diff > 1.0e-3,
                "eta AB switch dv={dv}: eta(0)={e0} eta(pi)={epi} diff={diff}"
            );
            if diff < eta_switch_min {
                eta_switch_min = diff;
            }
        }
        for dv in [-0.8_f64, 0.0, 0.8_f64] {
            let bare = find2(&rows, "bare", dv, 0.0);
            assert!((bare.p_l_gs - 1.0).abs() < 1.0e-12);
            assert!((bare.z_shift_pct).abs() < 1.0e-12);
            assert!((bare.eta_resp - 1.0).abs() < 1.0e-12);
        }
        println!(
        "[lock2] r_box={r_box} r_int={r_int} V_w={} max HF rel={max_hf:.3e}; max grad_norm={max_gn:.3e}; Z_switch_rel={z_rel:.6}; min eta_diff={eta_switch_min:.6}; table2={:.3}s; elapsed={:.3}s",
        cavity.n,
        tab_elapsed.as_secs_f64(),
        t0.elapsed().as_secs_f64()
    );
    }
}
