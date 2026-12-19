mod cw7_collins_and_tower {
    //! v0.7-W4 Wall 3 快速鎖（純 Zone B；用輕量小腔表驅動 Table 1 建構，避開預設 D6 腔 7.5 s 成本）。
    //!
    //! `w4_dynamic_tower_reduces_to_static_c2_and_landau_free` 驗證：
    //! 1. (ΔV=0, φ=0) 時模式 A/B（κ_R=ζ_Z=1）對所有 (ρ, b_KK) 精確退回
    //!    `cw3_double_wall::fixed_point`（含 200.121973 / 79.378490 ℓ_P 與 Λ、M_KK），誤差 < 1e-12；
    //! 2. Table 1 全部 160 列固定點殘差 < 1e-12，且布林欄與判據一致；
    //! 3. 動態偏移（ΔV=±0.8, φ∈{0,π/2,π}）下，ρ=6.356 全部 4 個 b_KK 與模式 A/B 皆
    //!    `alpha_inv_mpl > 0`（零朗道極點）；ρ=1 的 b_KK≤0 亦為正，而 ρ=1,b=+4 的朗道極點
    //!    依實照報（`landau_free == false`）；
    //! 4. PSI/ILL 安全窗：ρ=6.356 基線 79.378 < 80.9 未通過，動態模式 A/B (b=0) 抬升後通過；
    //! 5. 5-cell 對照列（ζ_Z=1.0）κ_R 不對稱 κ(-3) > κ(+3) > 1，且 Table 2 摘要 16 列一致。

    use sim_search::suites::c2_harmonic_rge::{
        alpha_gut_inv, alpha_inv_at, m_lat_uv, psi_ill_lower, Ladder,
    };
    use sim_search::suites::cw3_double_wall::fixed_point;
    use sim_search::suites::cw6_double_wall_cavity::table2_with_radii;
    use sim_search::suites::cw6_double_wall_regge::table1_for_dvs;
    use sim_search::suites::cw7_dynamic_tower_rge::{
        table1_from_wave3, table2, Table1Row, Table2Row, B_KK_VALUES, RHO_VALUES,
    };
    use sim_search::ComputeBackend;
    use std::f64::consts::{FRAC_PI_2, PI};

    const DYNAMIC: [(f64, f64); 7] = [
        (0.0, 0.0),
        (-0.8, 0.0),
        (0.8, 0.0),
        (-0.8, FRAC_PI_2),
        (0.8, FRAC_PI_2),
        (-0.8, PI),
        (0.8, PI),
    ];

    fn find1<'a>(
        rows: &'a [Table1Row],
        mode: &str,
        rho: f64,
        dv: f64,
        phi: f64,
        b_kk: f64,
    ) -> &'a Table1Row {
        rows.iter()
            .find(|r| {
                r.mode == mode
                    && (r.rho - rho).abs() < 1.0e-12
                    && (r.dv - dv).abs() < 1.0e-12
                    && (r.phi_ab - phi).abs() < 1.0e-12
                    && (r.b_kk - b_kk).abs() < 1.0e-12
            })
            .expect("table1 row present")
    }

    fn find2<'a>(rows: &'a [Table2Row], label: &str) -> &'a Table2Row {
        rows.iter()
            .find(|r| r.label == label)
            .expect("table2 row present")
    }

    #[test]
    fn w4_dynamic_tower_reduces_to_static_c2_and_landau_free() {
        let backend = ComputeBackend::select();
        // 輕量小腔（r_box=5.5, r_int=2.8；V_w=61, 2n=122）驅動 κ_R/ζ_Z，避免預設腔 7.5 s 成本。
        let rows2 = table2_with_radii(&backend, 5.5, 2.8).expect("small cavity wave3 table2");
        let rows5 = table1_for_dvs(&[-3.0, 0.0, 3.0]).expect("5-cell table1");
        let rows = table1_from_wave3(&rows2, &rows5).expect("coupled tower table1");
        assert_eq!(rows.len(), 112 + 48, "Table 1 row count");
        assert_eq!(rows.iter().filter(|r| r.mode == "A").count(), 56);
        assert_eq!(rows.iter().filter(|r| r.mode == "B").count(), 56);
        assert_eq!(rows.iter().filter(|r| r.mode == "A_5cell").count(), 24);
        assert_eq!(rows.iter().filter(|r| r.mode == "B_5cell").count(), 24);

        // 1) 嚴格退化：所有 (ρ, b_KK) 的 (0,0) 均退回 cw3 靜態 C-2 固定點（< 1e-12）。
        for &rho in &RHO_VALUES {
            for &b_kk in &B_KK_VALUES {
                let reference = fixed_point(rho, b_kk);
                assert!(reference.found, "static reference found");
                for mode in ["A", "B"] {
                    let row = find1(&rows, mode, rho, 0.0, 0.0, b_kk);
                    let wall_err = (row.r_wall_lp - reference.r_wall).abs();
                    assert!(
                        wall_err < 1.0e-12,
                        "static reduction mode={mode} rho={rho} b={b_kk}: R_wall={} ref={} err={wall_err:e}",
                        row.r_wall_lp,
                        reference.r_wall
                    );
                    let lam_rel = (row.lambda_gev - reference.lambda).abs() / reference.lambda;
                    let mkk_rel = (row.m_kk_gev - reference.mkk).abs() / reference.mkk;
                    assert!(lam_rel < 1.0e-12, "static lambda rel={lam_rel:e}");
                    assert!(mkk_rel < 1.0e-12, "static mkk rel={mkk_rel:e}");
                    assert!((row.kappa_r - 1.0).abs() < 1.0e-12);
                    assert!((row.zeta_z - 1.0).abs() < 1.0e-12);
                }
            }
        }
        let one = find1(&rows, "A", 1.0, 0.0, 0.0, 0.0);
        let six = find1(&rows, "A", 6.356, 0.0, 0.0, 0.0);
        assert!(
            (one.r_wall_lp - fixed_point(1.0, 0.0).r_wall).abs() < 1.0e-12
                && (one.r_wall_lp - 200.121973).abs() < 1.0e-6,
            "rho=1 static wall {}",
            one.r_wall_lp
        );
        assert!(
            (six.r_wall_lp - fixed_point(6.356, 0.0).r_wall).abs() < 1.0e-12
                && (six.r_wall_lp - 79.378490).abs() < 1.0e-6,
            "rho=6.356 static wall {}",
            six.r_wall_lp
        );
        let one_b = find1(&rows, "B", 1.0, 0.0, 0.0, 0.0);
        let six_b = find1(&rows, "B", 6.356, 0.0, 0.0, 0.0);
        assert!((one_b.r_wall_lp - one.r_wall_lp).abs() < 1.0e-12);
        assert!((six_b.r_wall_lp - six.r_wall_lp).abs() < 1.0e-12);

        // 2) 全部 160 列殘差 < 1e-12；布林欄與判據一致；數值有限遞增。
        let lower = psi_ill_lower();
        for row in &rows {
            assert!(
                row.fp_res.is_finite() && row.fp_res < 1.0e-12,
                "fp_res {:e}",
                row.fp_res
            );
            assert!(row.r_wall_lp.is_finite() && row.r_wall_lp > 0.0);
            assert!(row.m_kk_gev.is_finite() && row.m_kk_gev > 0.0);
            assert!(row.lambda_gev.is_finite() && row.lambda_gev > 0.0);
            assert!(row.kappa_r.is_finite() && row.kappa_r > 0.0);
            assert!(row.zeta_z.is_finite() && row.zeta_z > 0.0);
            assert_eq!(row.landau_free, row.alpha_inv_mpl > 0.0);
            assert_eq!(row.psi_ill_pass, row.r_wall_lp > lower);
        }

        // 3) 零朗道極點：ρ=6.356 全部 b_KK 與動態偏移皆 α^{-1}>0；ρ=1,b≤0 亦為正；
        //    ρ=1,b=+4 的朗道極點照實回報。
        for row in &rows {
            if !matches!(row.mode, "A" | "B") {
                continue;
            }
            let dynamic_pair = DYNAMIC.iter().any(|&(dv, phi)| {
                (row.dv - dv).abs() < 1.0e-12 && (row.phi_ab - phi).abs() < 1.0e-12
            });
            assert!(dynamic_pair);
            if (row.rho - 6.356).abs() < 1.0e-12 {
                assert!(
                    row.alpha_inv_mpl > 0.0 && row.landau_free,
                    "rho=6.356 Landau-free failed mode={} dv={} phi={} b={} alpha={}",
                    row.mode,
                    row.dv,
                    row.phi_ab,
                    row.b_kk,
                    row.alpha_inv_mpl
                );
            } else if row.b_kk <= 0.0 {
                assert!(
                    row.alpha_inv_mpl > 0.0 && row.landau_free,
                    "rho=1 b<=0 Landau-free failed mode={} dv={} phi={} b={} alpha={}",
                    row.mode,
                    row.dv,
                    row.phi_ab,
                    row.b_kk,
                    row.alpha_inv_mpl
                );
            }
        }
        let pole = find1(&rows, "A", 1.0, 0.0, 0.0, 4.0);
        assert!(
            !pole.landau_free && pole.alpha_inv_mpl < 0.0,
            "rho=1,b=+4 pole reported"
        );
        // α^{-1}(M_UV) 的獨立重算（c2 口徑，b0=0）於一列抽查。
        let dyn_row = find1(&rows, "A", 6.356, -0.8, 0.0, 1.0);
        let recheck = alpha_inv_at(Ladder::Linear, dyn_row.m_kk_gev, m_lat_uv(), 0.0, 1.0);
        assert!((dyn_row.alpha_inv_mpl - recheck).abs() < 1.0e-12);
        let _ = alpha_gut_inv();

        // 4) PSI/ILL 安全窗：ρ=6.356,b=0 靜態 < 80.9；動態模式 A/B 抬升後 > 80.9。
        for mode in ["A", "B"] {
            let stat = find1(&rows, mode, 6.356, 0.0, 0.0, 0.0);
            assert!(!stat.psi_ill_pass, "static rho=6.356 below 80.9");
            for &(dv, phi) in &DYNAMIC[1..] {
                let row = find1(&rows, mode, 6.356, dv, phi, 0.0);
                assert!(
                    row.psi_ill_pass && row.r_wall_lp > lower,
                    "dynamic PSI/ILL mode={mode} dv={dv} phi={phi}: R_wall={}",
                    row.r_wall_lp
                );
            }
        }

        // 5) 5-cell 對照列：ζ_Z=1、κ_R 由 dw_phi0 比值、κ(-3) > κ(+3) > 1。
        for &rho in &RHO_VALUES {
            for &b_kk in &B_KK_VALUES {
                let ref_a = fixed_point(rho, b_kk);
                let base = find1(&rows, "A_5cell", rho, 0.0, 0.0, b_kk);
                assert!((base.zeta_z - 1.0).abs() < 1.0e-15);
                assert!((base.kappa_r - 1.0).abs() < 1.0e-12);
                assert!((base.r_wall_lp - ref_a.r_wall).abs() < 1.0e-12);
                let m3 = find1(&rows, "B_5cell", rho, -3.0, 0.0, b_kk);
                let p3 = find1(&rows, "B_5cell", rho, 3.0, 0.0, b_kk);
                let b0 = find1(&rows, "B_5cell", rho, 0.0, 0.0, b_kk);
                assert!(m3.kappa_r > p3.kappa_r && p3.kappa_r > 1.0);
                assert!((m3.r_wall_lp / b0.r_wall_lp - m3.kappa_r).abs() < 1.0e-12);
                assert!((p3.r_wall_lp / b0.r_wall_lp - p3.kappa_r).abs() < 1.0e-12);
                let a_m3 = find1(&rows, "A_5cell", rho, -3.0, 0.0, b_kk);
                assert!((a_m3.r_wall_lp - base.r_wall_lp).abs() < 1.0e-12);
            }
        }

        // 6) Table 2：16 列摘要、ω_log、餘裕與模式 A/B 基線一致。
        let summary = table2(&backend).expect("table2 summary");
        assert_eq!(summary.len(), 16);
        let golden = 0.5 * (1.0 + 5.0_f64.sqrt());
        let omega_expected = 2.0 * PI / golden.ln();
        for r in &summary {
            assert!((r.omega_log - omega_expected).abs() < 1.0e-12);
            assert!((r.omega_log - 13.05704).abs() < 1.0e-4);
            assert!((r.psi_ill_margin - (r.r_wall_lp - lower)).abs() < 1.0e-12);
        }
        let a_six = find2(&summary, "A/rho=6.356/b=+0.000");
        let b_six = find2(&summary, "B/rho=6.356/b=+0.000");
        assert!((a_six.r_wall_lp - 79.378490).abs() < 1.0e-6);
        assert!((a_six.r_wall_lp - fixed_point(6.356, 0.0).r_wall).abs() < 1.0e-12);
        assert!((a_six.r_wall_lp - b_six.r_wall_lp).abs() < 1.0e-12);
        assert!((a_six.omega_log - 13.05704).abs() < 1.0e-4);
        let a_one = find2(&summary, "A/rho=1.000/b=+0.000");
        assert!((a_one.r_wall_lp - 200.121973).abs() < 1.0e-6);
        assert!((a_one.psi_ill_margin - (200.121973 - 80.9)).abs() < 1.0e-5);
        let pole_sum = find2(&summary, "A/rho=1.000/b=+4.000");
        assert!(pole_sum.alpha_inv_mpl < 0.0);
    }
}
