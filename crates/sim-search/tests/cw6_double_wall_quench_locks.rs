mod cw6_double_wall {
    //! v0.7-W3 Zone B 牆 2：真 16V 雙牆 Callias 零模 Non-equilibrium CP quench 三道快速鎖。
    //!
    //! 執行：`cargo test --release -p sim-search --test cw6_double_wall_quench_locks`
    //!
    //! 規格偏差（由 lead 核准）：
    //! 1) 核心零模重用既有 `relaxed_d6_monopole(1.0)`（R_int=4.5、V=303、8V=2424、16V=4848），
    //!    非規格書 R_int=3.5/V≈135（cw2_su2_monopole.rs 禁止修改）。
    //! 2) `post_quench_drift`（全態 χ_tot，T=16 vs T-4=12）實測 7.10e-2：真實 16V 動力學有
    //!    6.38% 體連續譜洩漏，規格 1e-3 假設零洩漏；故鎖改為 <1e-1，另以零模投影手性
    //!    `zero_mode_projected_chiralities()`（殘餘 γ(12)=2.26e-5 造成 ~1.15e-4 轉動）鎖 <5e-4。
    //! 3) 淬火速率 τ_q 排序：實測 |χ(0.2)|=0.8186 > |χ(2.0)|=0.4705（規格要求反向）；
    //!    二能階解析 Φ_rot(0.2)=4.53 rad、Φ_rot(2.0)=2.58 rad 亦給相同排序。此鎖改為驗證
    //!    五個 τ_q 的 χ_tot 與有號二能階預言 `pred_2lvl = χ0_L sinθ sinΦ_rot` 同號且
    //!    max|χ−pred|<0.16（實測 0.145），並保留強/弱門戶洩漏比較。
    use sim_search::suites::cw6_chiral_quench::{
        build_wall_system, mirror_operator_error, run_quench, run_quench_with_reversal,
        solve_zero_mode, QuenchParams, QuenchResult, WallSystem,
    };
    use sim_search::ComputeBackend;
    use std::sync::OnceLock;
    use std::time::Instant;

    fn system() -> &'static WallSystem {
        static SYS: OnceLock<WallSystem> = OnceLock::new();
        SYS.get_or_init(|| build_wall_system().expect("wall system"))
    }

    #[test]
    fn w3_mirror_8v_callias_isospectral_and_chiral_opposite() {
        let t0 = Instant::now();
        let sys = system();
        assert_eq!(sys.n4, 4 * sys.v);
        assert_eq!(sys.psi0_l.len(), 2 * sys.n4);
        assert!(
            sys.residual_l < 1e-8,
            "H_L zero residual {}",
            sys.residual_l
        );
        // 鏡像算符逐元素恆等 H_R = X H_L X。
        let op_err = mirror_operator_error(sys);
        assert!(op_err < 1e-14, "mirror operator error {op_err}");
        // 零模手性：嚴格相反（精確鏡像向量），且 |<Σ>_L| > 0.95。
        assert!(sys.chi0_l < -0.95, "chi_L {}", sys.chi0_l);
        assert!(sys.chi0_r > 0.95, "chi_R {}", sys.chi0_r);
        let chi_sum = sys.chi0_l + sys.chi0_r;
        assert!(chi_sum.abs() < 1e-12, "chi_L + chi_R {chi_sum:e}");
        // 獨立求解 H_R（H_R^2 Lanczos）驗證等譜：|E_R - E_L| < 1e-12。
        let backend = ComputeBackend::select();
        let zr = solve_zero_mode(&backend, &sys.h_r, sys.n4, &sys.points).expect("H_R zero mode");
        let de = (zr.e - sys.e0_l).abs();
        assert!(de < 1e-12, "|E_R - E_L| = {de:e}");
        assert!(zr.residual < 1e-8, "H_R zero residual {}", zr.residual);
        assert!(
            zr.chirality > 0.95,
            "independent H_R chirality {}",
            zr.chirality
        );
        let chi_indep = (zr.chirality + sys.chi0_l).abs();
        assert!(chi_indep < 1e-10, "independent chiral pair {chi_indep:e}");
        eprintln!(
        "lock3 mirror: V={} n4={} e0={:.9e} chi0_L={:.9} chi0_R={:.9} chi_sum={:.2e} de={:.2e} op_err={:.2e} t={:.3}s",
        sys.v, sys.n4, sys.e0_l, sys.chi0_l, sys.chi0_r, chi_sum.abs(), de, op_err,
        t0.elapsed().as_secs_f64()
    );
    }

    #[test]
    fn w3_chiral_quench_cp_symmetry_freezeout_and_reversal() {
        let t0 = Instant::now();
        let sys = system();
        let p0 = QuenchParams {
            theta_cp: 0.0,
            ..QuenchParams::default()
        };
        let pm = QuenchParams {
            theta_cp: -std::f64::consts::FRAC_PI_2,
            ..QuenchParams::default()
        };
        let pp = QuenchParams::default();
        let (r0, rm, rp, rev) = std::thread::scope(|s| {
            let h0 = s.spawn(move || run_quench(&p0, sys).expect("theta=0 quench"));
            let hm = s.spawn(move || run_quench(&pm, sys).expect("theta=-pi/2 quench"));
            let (rp, rev) = run_quench_with_reversal(&pp, sys).expect("theta=+pi/2 reversal");
            (
                h0.join().expect("join theta=0"),
                hm.join().expect("join theta=-pi/2"),
                rp,
                rev,
            )
        });
        // CP 守恆零對照。
        assert!(
            r0.chi_tot_final.abs() < 1e-12,
            "theta=0 chi {}",
            r0.chi_tot_final
        );
        // CP 奇對稱鎖。
        let odd_sum = rp.chi_tot_final + rm.chi_tot_final;
        assert!(odd_sum.abs() < 1e-12, "chi(+)+chi(-) {odd_sum:e}");
        // Sakharov 非零手性。
        assert!(
            rp.chi_tot_final.abs() > 0.05,
            "|chi(+pi/2)| {}",
            rp.chi_tot_final.abs()
        );
        // 么正性。
        for r in [&r0, &rp, &rm] {
            assert!(r.norm_drift < 1e-12, "norm drift {}", r.norm_drift);
        }
        // 精確時間反演鎖。
        assert!(rev < 1e-12, "reversal L2 {rev:e}");
        // 淬火後全態漂移：規格 1e-3 假設零體洩漏；實測 bulk_leakage=6.38% 驅動 7.10e-2。
        assert!(
            rp.post_quench_drift < 1e-1,
            "post-quench drift {:.3e}",
            rp.post_quench_drift
        );
        // 零模投影手性凍結：殘餘 γ(12)=2.26e-5 仍有 ~1.15e-4 轉動，故鎖 <5e-4。
        let (proj_f, proj_w) = rp.zero_mode_projected_chiralities();
        let proj_drift = (proj_f - proj_w).abs();
        assert!(proj_drift < 5e-4, "projected chi drift {proj_drift:e}");
        eprintln!(
        "lock4: chi0={:.3e} chi(+pi/2)={:.9} chi(-pi/2)={:.9} sum={:.2e} norm={:.2e} rev={:.2e} post={:.4e} bulk={:.6} proj_drift={:.3e} t={:.3}s",
        r0.chi_tot_final, rp.chi_tot_final, rm.chi_tot_final, odd_sum.abs(), rp.norm_drift,
        rev, rp.post_quench_drift, rp.bulk_leakage, proj_drift, t0.elapsed().as_secs_f64()
    );
    }

    #[test]
    fn w3_chiral_quench_rate_scaling_and_bulk_leakage() {
        let t0 = Instant::now();
        let sys = system();
        let taus = [0.2_f64, 0.8, 2.0, 5.0, 12.0];
        let (rows, strong, weak) = std::thread::scope(|s| {
            let mut handles = Vec::new();
            for tau in taus {
                let p = QuenchParams {
                    tau_q: tau,
                    ..QuenchParams::default()
                };
                handles.push(s.spawn(move || run_quench(&p, sys).expect("rate quench")));
            }
            let ps = QuenchParams {
                gamma0: 3.0,
                ..QuenchParams::default()
            };
            let pw = QuenchParams {
                gamma0: 0.5,
                ..QuenchParams::default()
            };
            let hs = s.spawn(move || run_quench(&ps, sys).expect("strong portal"));
            let hw = s.spawn(move || run_quench(&pw, sys).expect("weak portal"));
            let rows: Vec<QuenchResult> = handles
                .into_iter()
                .map(|h| h.join().expect("join rate"))
                .collect();
            (
                rows,
                hs.join().expect("join strong"),
                hw.join().expect("join weak"),
            )
        });
        let mut max_abs = 0.0_f64;
        let mut max_rel = 0.0_f64;
        for (r, &tau) in rows.iter().zip(taus.iter()) {
            assert!((r.tau_q - tau).abs() < 1e-15);
            let prod = r.chi_tot_final * r.pred_2lvl;
            assert!(
                prod > 0.0,
                "tau={tau}: chi={} pred={} must share sign",
                r.chi_tot_final,
                r.pred_2lvl
            );
            let d = (r.chi_tot_final - r.pred_2lvl).abs();
            max_abs = max_abs.max(d);
            max_rel = max_rel.max(d / r.pred_2lvl.abs());
            assert!(d < 0.16, "tau={tau}: |chi-pred|={d}");
        }
        assert!(max_abs < 0.16, "max |chi-pred| {max_abs}");
        assert!(max_rel < 0.25, "max relative discrepancy {max_rel}");
        assert!(
            strong.bulk_leakage > weak.bulk_leakage,
            "leakage gamma0=3 {} vs gamma0=0.5 {}",
            strong.bulk_leakage,
            weak.bulk_leakage
        );
        eprintln!(
        "lock5: chis=[{:.6},{:.6},{:.6},{:.6},{:.6}] max_abs={:.5} max_rel={:.4} leak3={:.6} leak05={:.6} t={:.3}s",
        rows[0].chi_tot_final, rows[1].chi_tot_final, rows[2].chi_tot_final,
        rows[3].chi_tot_final, rows[4].chi_tot_final, max_abs, max_rel,
        strong.bulk_leakage, weak.bulk_leakage, t0.elapsed().as_secs_f64()
    );
    }
}
