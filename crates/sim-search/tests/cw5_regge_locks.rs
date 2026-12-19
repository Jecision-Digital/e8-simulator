mod cw5_regge {
    //! v0.7-W2：`QG-3A` 動態 Regge + R² 系綜五道快速鎖（純 Rust、零外部依賴）。
    //!
    //! 執行：`cargo test --release -p sim-search cw5_regge`

    use sim_geom::lattice::generate_poisson_points;
    use sim_geom::regge::{
        evaluate_action, evaluate_action_and_gradient, ReggeActionParams, SimplicialComplex,
    };
    use sim_search::suites::cw5_regge_ensemble::{build_mesh, MeshKind};
    use sim_search::suites::cw5_regge_hessian::{
        analyze_flat_hessian, curvature_spectrum, gather_deep, hessian_analysis,
        project_fluctuation, regularity_stats,
    };
    use sim_search::suites::cw5_regge_hmc::{leapfrog_trajectory, run_hmc, HmcParams};
    use sim_search::ComputeBackend;

    fn action(kappa: f64, gamma: f64, lambda: f64, mu: f64) -> ReggeActionParams {
        ReggeActionParams {
            kappa_eh: kappa,
            gamma_r2: gamma,
            lambda_vol: lambda,
            mu_barrier: mu,
        }
    }

    fn free_all(complex: &SimplicialComplex) -> Vec<usize> {
        (0..complex.num_edges()).collect()
    }

    fn deep_edges(complex: &SimplicialComplex) -> Vec<usize> {
        (0..complex.num_edges())
            .filter(|&edge| complex.is_deep_interior_edge[edge])
            .collect()
    }

    fn mean_free(ensemble: &sim_search::suites::cw5_regge_hmc::HmcEnsemble) -> f64 {
        ensemble.sample_mean_sigma.iter().sum::<f64>() / ensemble.sample_mean_sigma.len() as f64
    }

    fn mean_var(ensemble: &sim_search::suites::cw5_regge_hmc::HmcEnsemble) -> f64 {
        ensemble.sample_var_sigma.iter().sum::<f64>() / ensemble.sample_var_sigma.len() as f64
    }

    #[test]
    fn w2_five_cell_hmc_equipartition_and_ghp_cure() {
        let five = SimplicialComplex::five_cell_s3(1.0).expect("5-cell");
        let free = free_all(&five);
        // (a) 純 EH：共形模無下界，HMC 應觀測到 sigma 單調暴衝。
        let eh = HmcParams {
            action: action(1.0, 0.0, 0.0, 0.05),
            beta: 1.0,
            alpha: -1.0,
            burn_in: 60,
            production: 120,
            leapfrog_steps: 10,
            thin: 1,
            eps_init: 0.02,
            seed: 0xC5_1001,
            target_acc: 0.75,
            pre_minimize_steps: 0,
            auto_tune: true,
        };
        let escape = run_hmc(&five, &five.flat_sigma(), &free, &eh).expect("EH escape");
        assert!(
            mean_free(&escape) > 0.2,
            "GHP conformal escape: mean sigma = {}",
            mean_free(&escape)
        );
        // (b) 規格草案點 (gamma=0.5, lambda=0.2) 之駐點為鞍點（負曲率 ⇒ 無良定義系綜）。
        let saddle_params = HmcParams {
            action: action(1.0, 0.5, 0.2, 0.05),
            beta: 1.0,
            pre_minimize_steps: 3000,
            ..eh
        };
        let stationary =
            run_hmc(&five, &five.flat_sigma(), &free, &saddle_params).expect("saddle point");
        let saddle_spectrum = curvature_spectrum(
            &five,
            &stationary.samples[0],
            &free,
            &saddle_params.action,
            ComputeBackend::select().symmetric().as_ref(),
        )
        .expect("saddle spectrum");
        let negative = saddle_spectrum
            .iter()
            .filter(|&&value| value < -1.0e-6)
            .count();
        assert!(
            negative > 0,
            "spec point must be a saddle: {saddle_spectrum:?}"
        );
        // 實測穩定點 (gamma=1, lambda=10)：正定 Hessian 與無偏 HMC。
        let stable = ReggeActionParams {
            kappa_eh: 1.0,
            gamma_r2: 1.0,
            lambda_vol: 10.0,
            mu_barrier: 0.05,
        };
        let stable_min = HmcParams {
            action: stable,
            ..saddle_params
        };
        let stable_stationary =
            run_hmc(&five, &five.flat_sigma(), &free, &stable_min).expect("stable point");
        let stable_spectrum = curvature_spectrum(
            &five,
            &stable_stationary.samples[0],
            &free,
            &stable,
            ComputeBackend::select().symmetric().as_ref(),
        )
        .expect("stable spectrum");
        assert!(
            stable_spectrum.first().copied().unwrap_or(0.0) > 0.0,
            "stable point must be a minimum: {stable_spectrum:?}"
        );
        let mut variances = Vec::new();
        for (index, beta) in [1.0_f64, 4.0].into_iter().enumerate() {
            let params = HmcParams {
                action: stable,
                beta,
                alpha: -1.0,
                burn_in: 200,
                production: 1200,
                leapfrog_steps: 10,
                thin: 1,
                eps_init: 0.02,
                seed: 0xC5_1010 + index as u64,
                target_acc: 0.75,
                pre_minimize_steps: 3000,
                auto_tune: true,
            };
            let ensemble = run_hmc(&five, &five.flat_sigma(), &free, &params).expect("stable hmc");
            assert!(
                (0.55..=0.98).contains(&ensemble.acc_rate),
                "beta={beta} acc = {}",
                ensemble.acc_rate
            );
            assert!(
                (ensemble.sd_eq - 1.0).abs() < 0.15,
                "beta={beta} sd_eq = {}",
                ensemble.sd_eq
            );
            assert!(
                (ensemble.jarzynski_mean - 1.0).abs() < 0.15,
                "beta={beta} jarzynski = {}",
                ensemble.jarzynski_mean
            );
            variances.push(mean_var(&ensemble));
        }
        let ratio = variances[0] / variances[1].max(1.0e-300);
        assert!((2.5..=6.0).contains(&ratio), "var(1)/var(4) = {ratio}");
    }

    #[test]
    fn w2_analytic_hessian_matches_fd_and_diffeo_zero_modes() {
        let d6 = SimplicialComplex::from_d6(5.4, [0.0, 0.0, 0.0]).expect("D6");
        let flat = analyze_flat_hessian(&d6).expect("flat hessian");
        assert!(
            flat.eh_sym_err < 1.0e-13,
            "eh_sym_err = {:e}",
            flat.eh_sym_err
        );
        let backend = ComputeBackend::select();
        let analysis = hessian_analysis(&flat, &backend).expect("hessian analysis");
        assert_eq!(
            analysis.n_zero_r2,
            3 * analysis.v_deep,
            "ker H_R2 must equal 3*V_deep translation zero modes"
        );
        assert!(analysis.n_zero_eh >= analysis.n_zero_r2);
        assert!(analysis.n_neg_eh > 0, "GHP negative modes must exist");
        // 抽測 5 欄：解析 Hessian vs 梯度中心差分。
        let sigma = d6.flat_sigma();
        let sigma_s = &sigma;
        let h = 1.0e-6;
        let eh_action = action(1.0, 0.0, 0.0, 0.0);
        let r2_action = action(0.0, 1.0, 0.0, 0.0);
        let mut worst_eh = 0.0_f64;
        let mut worst_r2 = 0.0_f64;
        for column in 0..5 {
            let edge = flat.deep_edges[column];
            let mut plus = sigma_s.clone();
            let mut minus = sigma_s.clone();
            plus[edge] += h;
            minus[edge] -= h;
            let (_, grad_eh_plus) =
                evaluate_action_and_gradient(&d6, &plus, &eh_action).expect("+");
            let (_, grad_eh_minus) =
                evaluate_action_and_gradient(&d6, &minus, &eh_action).expect("-");
            let (_, grad_r2_plus) =
                evaluate_action_and_gradient(&d6, &plus, &r2_action).expect("+");
            let (_, grad_r2_minus) =
                evaluate_action_and_gradient(&d6, &minus, &r2_action).expect("-");
            for row in 0..flat.n_deep {
                let hinge = flat.deep_edges[row];
                let fd_eh = (grad_eh_plus[hinge] - grad_eh_minus[hinge]) / (2.0 * h);
                let fd_r2 = (grad_r2_plus[hinge] - grad_r2_minus[hinge]) / (2.0 * h);
                let an_eh = flat.h_eh[row * flat.n_deep + column];
                let an_r2 = flat.h_r2[row * flat.n_deep + column];
                let scale_eh = fd_eh.abs().max(1.0);
                let scale_r2 = fd_r2.abs().max(1.0);
                worst_eh = worst_eh.max((an_eh - fd_eh).abs() / scale_eh);
                worst_r2 = worst_r2.max((an_r2 - fd_r2).abs() / scale_r2);
            }
        }
        assert!(worst_eh < 1.0e-6, "H_EH FD relative error = {worst_eh:e}");
        assert!(worst_r2 < 1.0e-6, "H_R2 FD relative error = {worst_r2:e}");
        // H_EH_phys + 1.05 * gamma_crit * H_R2_phys 必須全正。
        assert!(analysis.gamma_crit > 0.0);
        let solver = backend.symmetric();
        let n_phys = analysis.n_phys;
        let mut shifted = analysis.h_eh_phys.clone();
        for a in 0..n_phys {
            shifted[a * n_phys + a] += 1.05 * analysis.gamma_crit * analysis.h_r2_phys[a];
        }
        let (values, _) = solver
            .solve_real_symmetric(n_phys, &shifted)
            .expect("eigen");
        assert!(
            values.first().copied().unwrap_or(0.0) > 0.0,
            "gamma_crit shift must be positive, min = {}",
            values.first().copied().unwrap_or(0.0)
        );
    }

    #[test]
    fn w2_hmc_detailed_balance_reversibility_and_simplex_reject() {
        let five = SimplicialComplex::five_cell_s3(1.0).expect("5-cell");
        let free = free_all(&five);
        let params = HmcParams {
            action: action(1.0, 1.0, 10.0, 0.05),
            beta: 1.0,
            alpha: -1.0,
            burn_in: 0,
            production: 1,
            leapfrog_steps: 6,
            thin: 1,
            eps_init: 0.005,
            seed: 0xC5_2001,
            target_acc: 0.75,
            pre_minimize_steps: 0,
            auto_tune: false,
        };
        let sigma0 = five.flat_sigma();
        let momenta: Vec<f64> = (0..free.len())
            .map(|index| 0.3 * (index as f64 + 1.0) - 0.7)
            .collect();
        let (forward, final_momenta) =
            leapfrog_trajectory(&five, &sigma0, &momenta, &free, &params, 0.005, 6)
                .expect("forward");
        let negated: Vec<f64> = final_momenta.iter().map(|value| -value).collect();
        let (backward, back_momenta) =
            leapfrog_trajectory(&five, &forward, &negated, &free, &params, 0.005, 6)
                .expect("backward");
        let mut worst_sigma = 0.0_f64;
        let mut worst_p = 0.0_f64;
        for (index, &edge) in free.iter().enumerate() {
            worst_sigma = worst_sigma.max((backward[edge] - sigma0[edge]).abs());
            worst_p = worst_p.max((back_momenta[index] + momenta[index]).abs());
        }
        assert!(
            worst_sigma < 1.0e-12,
            "reversibility sigma = {worst_sigma:e}"
        );
        assert!(worst_p < 1.0e-12, "reversibility p = {worst_p:e}");
        // 超大動量撞擊退化邊界：必須乾淨回報 Err（不產生 NaN）。
        let huge: Vec<f64> = vec![1.0e3; free.len()];
        let hit = leapfrog_trajectory(&five, &sigma0, &huge, &free, &params, 0.25, 50);
        assert!(hit.is_err(), "huge momentum must hit the degeneracy wall");
        // 粗步長短鏈：撞牆被計入 simplex_rejects，且狀態全有限。
        let wild = HmcParams {
            eps_init: 0.25,
            leapfrog_steps: 40,
            burn_in: 10,
            production: 20,
            ..params
        };
        let ensemble = run_hmc(&five, &five.flat_sigma(), &free, &wild).expect("wild hmc");
        assert!(ensemble.simplex_rejects > 0);
        for sample in &ensemble.samples {
            for &value in sample {
                assert!(value.is_finite());
            }
            assert!(evaluate_action(&five, sample, &wild.action).is_ok());
        }
    }

    #[test]
    fn w2_d6_hmc_phys_vs_diffeo_projection_and_correlation() {
        let d6 = SimplicialComplex::from_d6(5.4, [0.0, 0.0, 0.0]).expect("D6");
        let flat = analyze_flat_hessian(&d6).expect("flat hessian");
        let analysis = hessian_analysis(&flat, &ComputeBackend::select()).expect("analysis");
        let free = deep_edges(&d6);
        let params = HmcParams {
            action: action(1.0, 1.0, 0.2, 0.05),
            beta: 1.0,
            alpha: -1.0,
            burn_in: 60,
            production: 200,
            leapfrog_steps: 10,
            thin: 1,
            eps_init: 0.02,
            seed: 0xC5_3001,
            target_acc: 0.75,
            pre_minimize_steps: 200,
            auto_tune: true,
        };
        let ensemble = run_hmc(&d6, &d6.flat_sigma(), &free, &params).expect("D6 hmc");
        assert!(
            (0.75..=1.25).contains(&ensemble.sd_eq),
            "sd_eq = {}",
            ensemble.sd_eq
        );
        let mean_deep: Vec<f64> = (0..flat.n_deep)
            .map(|a| {
                let mut sum = 0.0;
                for sample in &ensemble.samples {
                    sum += sample[flat.deep_edges[a]];
                }
                sum / ensemble.samples.len() as f64
            })
            .collect();
        let mut worst = 0.0_f64;
        for sample in &ensemble.samples {
            let deep = gather_deep(&flat, sample);
            let mut delta = vec![0.0_f64; flat.n_deep];
            for a in 0..flat.n_deep {
                delta[a] = deep[a] - mean_deep[a];
            }
            let (phys, diffeo) = project_fluctuation(&analysis, &delta);
            let mut norm2 = 0.0;
            for value in &delta {
                norm2 += value * value;
            }
            let scale = flat.n_deep as f64;
            let residual = ((phys * phys + diffeo * diffeo) - norm2 / scale).abs();
            worst = worst.max(residual / (norm2 / scale).max(1.0e-300));
        }
        assert!(
            worst < 1.0e-13,
            "orthogonal decomposition residual = {worst:e}"
        );
        // 曲率關聯：C_eps(0) > 0 與所有採樣狀態 det > 0。
        let interiors: Vec<usize> = (0..d6.num_edges())
            .filter(|&edge| d6.is_interior_edge[edge])
            .collect();
        let mut series: Vec<Vec<f64>> =
            vec![Vec::with_capacity(ensemble.samples.len()); interiors.len()];
        for sample in &ensemble.samples {
            let evaluation = evaluate_action(&d6, sample, &params.action).expect("deficit");
            for (index, &edge) in interiors.iter().enumerate() {
                series[index].push(evaluation.deficits[edge]);
            }
        }
        let mut variance = 0.0;
        for values in &series {
            let mean = values.iter().sum::<f64>() / values.len() as f64;
            for value in values {
                variance += (value - mean) * (value - mean);
            }
        }
        assert!(variance > 0.0, "C_eps(0) must be positive");
        for sample in ensemble.samples.iter().take(5) {
            let stats = regularity_stats(&d6, sample, &params.action).expect("regularity");
            assert!(stats.min_det_ratio > 0.0);
        }
    }

    #[test]
    fn w2_three_mesh_anti_crumpling_comparison_valid() {
        let poisson_points = generate_poisson_points(5.4, 0xC3B0_0003);
        let meshes = [
            ("D6", build_mesh(MeshKind::D6, 5.4, 0).expect("D6")),
            ("Z3", build_mesh(MeshKind::CubicZ3, 5.4, 0).expect("Z3")),
            (
                "Poisson",
                SimplicialComplex::from_points_delaunay(&poisson_points, 2.4).expect("Poisson"),
            ),
        ];
        let mut eps_by_mesh = Vec::new();
        for (label, complex) in &meshes {
            assert_eq!(complex.euler_characteristic(), 1, "{label} chi");
            let flat_action = action(1.0, 1.0, 0.2, 0.05);
            let flat_probe =
                evaluate_action(complex, &complex.flat_sigma(), &flat_action).expect("flat");
            assert!(
                flat_probe.max_abs_interior_deficit < 1.0e-12,
                "{label} flat deficit"
            );
            assert!(!deep_edges(complex).is_empty(), "{label} deep edges");
            let free = deep_edges(complex);
            let mut per_gamma = Vec::new();
            for (index, gamma) in [1.0_f64, 0.1].into_iter().enumerate() {
                let params = HmcParams {
                    action: action(1.0, gamma, 0.2, 0.05),
                    beta: 1.0,
                    alpha: -1.0,
                    burn_in: 30,
                    production: 60,
                    leapfrog_steps: 10,
                    thin: 1,
                    eps_init: 0.02,
                    seed: 0xC5_4001 + index as u64,
                    target_acc: 0.75,
                    pre_minimize_steps: 150,
                    auto_tune: true,
                };
                let ensemble =
                    run_hmc(complex, &complex.flat_sigma(), &free, &params).expect("hmc");
                let eps_rms = ensemble.eps_rms_series.iter().sum::<f64>()
                    / ensemble.eps_rms_series.len().max(1) as f64;
                assert!(eps_rms.is_finite() && eps_rms >= 0.0);
                for sample in &ensemble.samples {
                    assert!(sample.iter().all(|value| value.is_finite()));
                }
                per_gamma.push(eps_rms);
            }
            assert!(
                per_gamma[1] > per_gamma[0],
                "{label}: lowering gamma must raise eps_rms ({:e} vs {:e})",
                per_gamma[1],
                per_gamma[0]
            );
            eps_by_mesh.push(per_gamma[1]);
        }
        for value in eps_by_mesh {
            assert!(value.is_finite());
        }
    }
}
