mod cw7_collins_and_tower {
    //! v0.7-W4 牆 4（`QG-3B`）三道具名快速鎖（純 Rust、零外部依賴）。
    //!
    //! 執行：`cargo test --release -p sim-search cw7_collins_and_tower`
    #![allow(clippy::needless_range_loop)]

    use sim_core::traits::SymmetricEigensolver;
    use sim_geom::regge::{ReggeActionParams, SimplicialComplex};
    use sim_search::suites::cw5_regge_ensemble::{build_mesh, MeshKind};
    use sim_search::suites::cw5_regge_hmc::{run_hmc, HmcParams};
    use sim_search::suites::cw7_regge_collins_oneloop::{
        assemble_operators, average_operators, flat_embedding_error, measure_speeds,
        reconstruct_flat_positions, Operators, G_LOOP,
    };
    use sim_search::ComputeBackend;
    use std::time::Instant;

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn deep_edges(complex: &SimplicialComplex) -> Vec<usize> {
        (0..complex.edges.len())
            .filter(|&e| complex.is_deep_interior_edge[e])
            .collect()
    }

    fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn unit3(a: [f64; 3]) -> [f64; 3] {
        let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        [a[0] / n, a[1] / n, a[2] / n]
    }

    /// 直接由一圈算符（ΔK^(0), ΔS^(1)）量測純量／光子的一圈位移平均（避免 c²(g)-c²(0) 相消）。
    fn direct_loop_shifts(
        ops: &Operators,
        complex: &SimplicialComplex,
        positions: &[[f64; 3]],
    ) -> (f64, f64) {
        use sim_search::suites::cw7_regge_collins_oneloop::{K0_WAVE, R_SUPP_FRACTION};
        use std::f64::consts::PI;
        let nv = positions.len();
        let ne = complex.edges.len();
        let mut deep_ep = vec![false; nv];
        for (i, e) in complex.edges.iter().enumerate() {
            if complex.is_deep_interior_edge[i] {
                deep_ep[e[0]] = true;
                deep_ep[e[1]] = true;
            }
        }
        let radius = |p: [f64; 3]| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        let rmax = (0..nv)
            .filter(|&v| deep_ep[v])
            .map(|v| radius(positions[v]))
            .fold(0.0_f64, f64::max);
        let rs = R_SUPP_FRACTION * rmax;
        let env = |r: f64| {
            if r < rs {
                let c = (PI * r / (2.0 * rs)).cos();
                c * c
            } else {
                0.0
            }
        };
        let w: Vec<f64> = positions.iter().map(|p| env(radius(*p))).collect();
        let mid: Vec<[f64; 3]> = complex
            .edges
            .iter()
            .map(|e| {
                let (a, b) = (positions[e[0]], positions[e[1]]);
                [
                    0.5 * (a[0] + b[0]),
                    0.5 * (a[1] + b[1]),
                    0.5 * (a[2] + b[2]),
                ]
            })
            .collect();
        let delta: Vec<[f64; 3]> = complex
            .edges
            .iter()
            .map(|e| {
                let (a, b) = (positions[e[0]], positions[e[1]]);
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
            })
            .collect();
        let env_e: Vec<f64> = mid.iter().map(|m| env(radius(*m))).collect();
        let phi = 0.5 * (1.0 + 5.0_f64.sqrt());
        let dirs: Vec<[f64; 3]> = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .iter()
            .flat_map(|&(s1, s2)| {
                [
                    [0.0, s1, s2 * phi],
                    [s1, s2 * phi, 0.0],
                    [s2 * phi, 0.0, s1],
                ]
            })
            .map(unit3)
            .collect();
        let den_sc = K0_WAVE * K0_WAVE * ops.m0_consistent.quadratic(&w);
        let sub_k = ops.delta_k0.quadratic(&w);
        let (mut sc_sum, mut em_sum) = (0.0_f64, 0.0_f64);
        for n in &dirs {
            let n = *n;
            let refv = if n[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let pol = unit3(cross3(n, refv));
            let pr: Vec<f64> = positions
                .iter()
                .enumerate()
                .map(|(v, p)| w[v] * (K0_WAVE * (n[0] * p[0] + n[1] * p[1] + n[2] * p[2])).cos())
                .collect();
            let pi: Vec<f64> = positions
                .iter()
                .enumerate()
                .map(|(v, p)| w[v] * (K0_WAVE * (n[0] * p[0] + n[1] * p[1] + n[2] * p[2])).sin())
                .collect();
            let num_sc = ops.delta_k0.quadratic(&pr) + ops.delta_k0.quadratic(&pi) - sub_k;
            sc_sum += num_sc / den_sc;
            let a0: Vec<f64> = (0..ne)
                .map(|i| {
                    env_e[i] * (pol[0] * delta[i][0] + pol[1] * delta[i][1] + pol[2] * delta[i][2])
                })
                .collect();
            let ar: Vec<f64> = (0..ne)
                .map(|i| {
                    a0[i]
                        * (K0_WAVE * (n[0] * mid[i][0] + n[1] * mid[i][1] + n[2] * mid[i][2])).cos()
                })
                .collect();
            let ai: Vec<f64> = (0..ne)
                .map(|i| {
                    a0[i]
                        * (K0_WAVE * (n[0] * mid[i][0] + n[1] * mid[i][1] + n[2] * mid[i][2])).sin()
                })
                .collect();
            let num_em = ops.delta_s1.quadratic(&ar) + ops.delta_s1.quadratic(&ai)
                - ops.delta_s1.quadratic(&a0);
            let den_em = K0_WAVE * K0_WAVE * ops.m1.quadratic(&a0);
            em_sum += num_em / den_em;
        }
        (sc_sum / dirs.len() as f64, em_sum / dirs.len() as f64)
    }

    fn block_min_eig(solver: &dyn SymmetricEigensolver, block: &[[f64; 6]; 6]) -> f64 {
        let mut flat = [0.0_f64; 36];
        for i in 0..6 {
            for j in 0..6 {
                flat[i * 6 + j] = block[i][j];
            }
        }
        let (values, _) = solver
            .solve_real_symmetric(6, &flat)
            .expect("6x6 symmetric eigensolve");
        values[0]
    }

    fn local_edge_min_eigs(backend: &ComputeBackend, ops: &Operators) -> (f64, f64, f64) {
        let solver = backend.symmetric();
        let (mut m1, mut s1, mut ds1) = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
        for tid in 0..ops.local_m1.len() {
            m1 = m1.min(block_min_eig(solver.as_ref(), &ops.local_m1[tid]));
            s1 = s1.min(block_min_eig(solver.as_ref(), &ops.local_s1[tid]));
            ds1 = ds1.min(block_min_eig(solver.as_ref(), &ops.local_delta_s1[tid]));
        }
        (m1, s1, ds1)
    }

    fn dense_min_eig(backend: &ComputeBackend, dense: &[f64], n: usize) -> f64 {
        let (values, _) = backend
            .symmetric()
            .solve_real_symmetric(n, dense)
            .expect("dense symmetric eigensolve");
        values[0]
    }

    fn edge_graph_connected(complex: &SimplicialComplex) -> bool {
        let ne = complex.edges.len();
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); ne];
        for te in &complex.tet_edges {
            for a in 0..6 {
                for b in 0..6 {
                    if a != b {
                        adj[te[a]].push(te[b]);
                    }
                }
            }
        }
        let mut seen = vec![false; ne];
        let mut stack = vec![0usize];
        seen[0] = true;
        let mut count = 0usize;
        while let Some(edge) = stack.pop() {
            count += 1;
            for &next in &adj[edge] {
                if !seen[next] {
                    seen[next] = true;
                    stack.push(next);
                }
            }
        }
        count == ne
    }

    #[test]
    fn w4_intrinsic_fem_whitney_exact_de_rham_and_bfs_embedding() {
        let t0 = Instant::now();
        let backend = ComputeBackend::select();
        let complex = build_mesh(MeshKind::D6, 5.4, 0xC3B0_0001).expect("D6 mesh");
        let positions = reconstruct_flat_positions(&complex).expect("BFS embedding");
        let embed_err = flat_embedding_error(&complex, &positions);
        assert!(
            embed_err < 1.0e-11,
            "BFS flat embedding error {embed_err:.3e} >= 1e-11"
        );
        // 確定性 ±0.02 對數邊長微擾（非平直幾何）。
        let flat = complex.flat_sigma();
        let mut state = 0xC7_4A11_u64;
        let sigma: Vec<f64> = flat
            .iter()
            .map(|&s| {
                let sign = if splitmix64(&mut state) & 1 == 0 {
                    1.0
                } else {
                    -1.0
                };
                s + 0.02 * sign
            })
            .collect();
        let ops = assemble_operators(&complex, &sigma, G_LOOP, &backend).expect("operators");
        let m0_min = ops.m0_diag.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(m0_min > 0.0, "M0 min diagonal {m0_min} must be > 0");
        let (m1_min, s1_min, ds1_min) = local_edge_min_eigs(&backend, &ops);
        assert!(m1_min > 0.0, "M1 local min eig {m1_min} must be > 0");
        assert!(
            edge_graph_connected(&complex),
            "edge-tet graph must be connected (local SPD => global M1 SPD)"
        );
        assert!(s1_min > -1.0e-9, "S1 local min eig {s1_min} must be >= 0");
        assert!(
            ds1_min > -1.0e-9,
            "delta S1 local min eig {ds1_min} must be >= 0"
        );
        let nv = complex.num_vertices;
        let k0_min = dense_min_eig(&backend, &ops.k0.to_dense(), nv);
        let dk0_min = dense_min_eig(&backend, &ops.delta_k0.to_dense(), nv);
        assert!(k0_min > -1.0e-9, "K0 global min eig {k0_min} must be >= 0");
        assert!(
            dk0_min > -1.0e-9,
            "delta K0 global min eig {dk0_min} must be >= 0"
        );
        let potential: Vec<f64> = positions
            .iter()
            .map(|p| 0.7 * p[0] - 0.4 * p[1] + 0.9 * p[2] + 0.05 * p[0] * p[1])
            .collect();
        let d0: Vec<f64> = complex
            .edges
            .iter()
            .map(|e| potential[e[1]] - potential[e[0]])
            .collect();
        let inf_norm = |v: &[f64]| v.iter().map(|x| x.abs()).fold(0.0_f64, f64::max);
        let s1_d0 = inf_norm(&ops.s1.mul(&d0));
        let ds1_d0 = inf_norm(&ops.delta_s1.mul(&d0));
        assert!(s1_d0 < 1.0e-13, "||S1 d0||_inf = {s1_d0:.3e} >= 1e-13");
        assert!(
            ds1_d0 < 1.0e-13,
            "||deltaS1 d0||_inf = {ds1_d0:.3e} >= 1e-13"
        );
        println!(
            "[w4-lock1] embed_err={embed_err:.3e} M0_min={m0_min:.6e} M1_local_min={m1_min:.6e} \
             S1_local_min={s1_min:.3e} dS1_local_min={ds1_min:.3e} K0_min={k0_min:.3e} \
             dK0_min={dk0_min:.3e} ||S1 d0||={s1_d0:.3e} ||dS1 d0||={ds1_d0:.3e} \
             t={:.3}s",
            t0.elapsed().as_secs_f64()
        );
    }

    #[test]
    fn w4_one_loop_collins_quadratic_scaling_and_zero_envelope_bias() {
        let t0 = Instant::now();
        let backend = ComputeBackend::select();
        let complex = build_mesh(MeshKind::D6, 5.4, 0xC3B0_0001).expect("D6 mesh");
        let positions = reconstruct_flat_positions(&complex).expect("BFS embedding");
        let flat = complex.flat_sigma();
        let ops0 = assemble_operators(&complex, &flat, 0.0, &backend).expect("tree operators");
        let sp0 = measure_speeds(&ops0, &complex, &positions).expect("tree speeds");
        assert!(
            sp0.scalar_mean >= 0.85 && sp0.scalar_mean <= 1.15,
            "tree scalar c2 = {} outside [0.85, 1.15]",
            sp0.scalar_mean
        );
        assert!(
            sp0.em_mean >= 0.85 && sp0.em_mean <= 1.15,
            "tree EM c2 = {} outside [0.85, 1.15]",
            sp0.em_mean
        );
        // g_loop = 0：一圈算符精確為零 ⇒ 一圈位移精確為 0。
        let ones_v = vec![1.0_f64; complex.num_vertices];
        let ones_e = vec![1.0_f64; complex.edges.len()];
        assert!(
            ops0.delta_k0.mul(&ones_v).iter().all(|&v| v == 0.0),
            "g_loop=0 must leave delta K0 identically zero"
        );
        assert!(
            ops0.delta_s1.mul(&ones_e).iter().all(|&v| v == 0.0),
            "g_loop=0 must leave delta S1 identically zero"
        );
        assert_eq!(
            ops0.delta_k0
                .to_dense()
                .iter()
                .filter(|&&v| v != 0.0)
                .count(),
            0
        );
        assert_eq!(
            ops0.delta_s1
                .to_dense()
                .iter()
                .filter(|&&v| v != 0.0)
                .count(),
            0
        );
        let ops02 = assemble_operators(&complex, &flat, 0.2, &backend).expect("ops g=0.2");
        let ops04 = assemble_operators(&complex, &flat, 0.4, &backend).expect("ops g=0.4");
        let sp02 = measure_speeds(&ops02, &complex, &positions).expect("speeds g=0.2");
        let sp04 = measure_speeds(&ops04, &complex, &positions).expect("speeds g=0.4");
        let sc02 = sp02.scalar_mean - sp0.scalar_mean;
        let sc04 = sp04.scalar_mean - sp0.scalar_mean;
        let em02 = sp02.em_mean - sp0.em_mean;
        let em04 = sp04.em_mean - sp0.em_mean;
        let sc_ratio = sc04 / sc02;
        let em_ratio = em04 / em02;
        // 直接由一圈算符量測位移（避免 c²(g)-c²(0) 的浮點相消），嚴格檢核 g² 標度。
        let (d_sc02, d_em02) = direct_loop_shifts(&ops02, &complex, &positions);
        let (d_sc04, d_em04) = direct_loop_shifts(&ops04, &complex, &positions);
        let d_sc_ratio = d_sc04 / d_sc02;
        let d_em_ratio = d_em04 / d_em02;
        assert!(
            (d_sc_ratio - 4.0).abs() < 1.0e-12,
            "direct scalar quadratic ratio {d_sc_ratio} != 4"
        );
        assert!(
            (d_em_ratio - 4.0).abs() < 1.0e-12,
            "direct EM quadratic ratio {d_em_ratio} != 4"
        );
        assert!(
            (d_sc04 - sc04).abs() <= 1.0e-8 * sc04.abs().max(1.0e-12),
            "direct scalar shift {d_sc04} inconsistent with c2 difference {sc04}"
        );
        assert!(
            (d_em04 - em04).abs() <= 1.0e-8 * em04.abs().max(1.0e-12),
            "direct EM shift {d_em04} inconsistent with c2 difference {em04}"
        );
        println!(
            "[w4-lock2] tree scalar={:.6} EM={:.6} sc_shift02={:.3e} sc_shift04={:.3e} \
             em_shift02={:.3e} em_shift04={:.3e} sc_ratio={sc_ratio:.15} \
             em_ratio={em_ratio:.15} t={:.3}s",
            sp0.scalar_mean,
            sp0.em_mean,
            sc02,
            sc04,
            em02,
            em04,
            t0.elapsed().as_secs_f64()
        );
    }

    #[test]
    fn w4_dynamic_regge_collins_ensemble_and_d6_vs_z3_isotropy() {
        let t0 = Instant::now();
        let backend = ComputeBackend::select();
        let mut static_scalar_aniso = Vec::new();
        let mut static_em_aniso = Vec::new();
        for (mesh_index, &(seed, kind)) in [
            (0xC3B0_0001_u64, MeshKind::D6),
            (0xC3B0_0002, MeshKind::CubicZ3),
        ]
        .iter()
        .enumerate()
        {
            let complex = build_mesh(kind, 5.4, seed).expect("mesh");
            let positions = reconstruct_flat_positions(&complex).expect("BFS embedding");
            let flat = complex.flat_sigma();
            let static_ops =
                assemble_operators(&complex, &flat, G_LOOP, &backend).expect("static ops");
            let static_sp =
                measure_speeds(&static_ops, &complex, &positions).expect("static speeds");
            assert!(
                static_sp.scalar_mean.is_finite() && static_sp.scalar_mean > 0.0,
                "static scalar c2 must be finite > 0: {}",
                static_sp.scalar_mean
            );
            assert!(
                static_sp.em_mean.is_finite() && static_sp.em_mean > 0.0,
                "static EM c2 must be finite > 0: {}",
                static_sp.em_mean
            );
            let free = deep_edges(&complex);
            assert!(!free.is_empty(), "deep interior edges must exist");
            let action = ReggeActionParams {
                gamma_r2: 0.5,
                lambda_vol: 0.2,
                mu_barrier: 0.05,
                ..ReggeActionParams::default()
            };
            let params = HmcParams {
                action,
                burn_in: 8,
                production: 12,
                leapfrog_steps: 8,
                eps_init: 0.02,
                seed: 0xC7_3001 + mesh_index as u64,
                pre_minimize_steps: 30,
                ..HmcParams::default()
            };
            let ensemble = run_hmc(&complex, &flat, &free, &params).expect("short HMC");
            let dyn_ops =
                average_operators(&complex, &ensemble.samples, G_LOOP, &backend).expect("avg ops");
            let dyn_sp = measure_speeds(&dyn_ops, &complex, &positions).expect("dyn speeds");
            assert!(
                dyn_sp.scalar_mean.is_finite() && dyn_sp.scalar_mean > 0.0,
                "dynamic scalar c2 must be finite > 0: {}",
                dyn_sp.scalar_mean
            );
            assert!(
                dyn_sp.em_mean.is_finite() && dyn_sp.em_mean > 0.0,
                "dynamic EM c2 must be finite > 0: {}",
                dyn_sp.em_mean
            );
            println!(
                "[w4-lock3] {:<3} static: scalar={:.6} sc_aniso={:.6e} em={:.6} em_aniso={:.6e} | \
                 dyn(n={}): scalar={:.6} sc_aniso={:.6e} em={:.6} em_aniso={:.6e}",
                kind.label(),
                static_sp.scalar_mean,
                static_sp.scalar_aniso,
                static_sp.em_mean,
                static_sp.em_aniso,
                ensemble.samples.len(),
                dyn_sp.scalar_mean,
                dyn_sp.scalar_aniso,
                dyn_sp.em_mean,
                dyn_sp.em_aniso
            );
            static_scalar_aniso.push(static_sp.scalar_aniso);
            static_em_aniso.push(static_sp.em_aniso);
        }
        assert!(
            static_em_aniso[0] < static_em_aniso[1],
            "D6 EM anisotropy {} must be below Z3 {}",
            static_em_aniso[0],
            static_em_aniso[1]
        );
        println!(
            "[w4-lock3] EM_aniso D6<Z3 asserted: {} < {} ; scalar aniso (Z3 cubic-zero) D6={} Z3={} ; t={:.3}s",
            static_em_aniso[0],
            static_em_aniso[1],
            static_scalar_aniso[0],
            static_scalar_aniso[1],
            t0.elapsed().as_secs_f64()
        );
    }
}
