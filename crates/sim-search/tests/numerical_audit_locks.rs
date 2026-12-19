//! Phase E 全 6 線集中數字稽核鎖（單一權威測試檔）。

use sim_core::params::{EvalContext, GeomKnobVector, MetricBackground};
use sim_core::traits::GeometryEngine;
use sim_geom::lattice::MeshKind;

use sim_search::backend::ComputeBackend;

fn backend() -> ComputeBackend {
    ComputeBackend::select()
}

fn flat_snapshot(r_cut: f64) -> sim_geom::DecMeshSnapshot {
    let knobs = GeomKnobVector::canonical_hard(r_cut);
    let ctx = EvalContext {
        c_perp: [0.0; 3],
        background: MetricBackground::Flat,
    };
    sim_geom::D6LatticeEngine::new()
        .build_geometry(&knobs, &ctx)
        .expect("flat geometry")
}

fn spectral_density(snapshot: &sim_geom::DecMeshSnapshot, lambda: f64) -> f64 {
    let backend = backend();
    let op = sim_fields::ChiralHalvedOperator::assemble(snapshot, None, None).expect("assemble");
    let (n2, gram) = sim_fields::chiral_gram_row_major(&op, backend.gemm()).expect("gram");
    let evals = backend.inner().eigenvalues(n2, &gram).expect("eigenvalues");
    let volume: f64 = snapshot.star0.iter().sum();
    let inv_l2 = 1.0 / (lambda * lambda);
    let trace: f64 = evals
        .iter()
        .map(|value| (-value * inv_l2).exp())
        .sum::<f64>()
        * 2.0;
    trace / volume
}

#[test]
fn audit_c1_pisot_and_sanity() {
    let flat = flat_snapshot(4.6);
    let m_gamma = sim_fields::gates::measure_g5(&flat, 0xE8C1_0001).expect("g5");
    assert!(m_gamma < 1.0e-12, "m_gamma = {m_gamma:e}");
    let knobs = GeomKnobVector::canonical_hard(4.6);
    let ctx = EvalContext::conformal(sim_core::constants::ssot_papers::PHI, [0.0; 3]);
    let mut scaled = sim_geom::D6LatticeEngine::new()
        .build_geometry(&knobs, &ctx)
        .expect("conformal geometry");
    sim_search::pipeline::unscale_conformal_to_proper(
        &mut scaled,
        sim_core::constants::ssot_papers::PHI,
    );
    let flat_density = spectral_density(&flat, 1.0);
    let pisot_density = spectral_density(&scaled, 1.0);
    assert!(
        (flat_density - pisot_density).abs() < 1.0e-12,
        "Pisot density diff = {:e}",
        (flat_density - pisot_density).abs()
    );
}

#[test]
fn audit_c2_harmonic_tower_and_landau_pole() {
    assert_eq!(
        sim_search::c2_harmonic_rge::n_kk_total(
            sim_search::c2_harmonic_rge::Ladder::Linear,
            sim_search::c2_harmonic_rge::M_PL_GEV / 83.0,
            15
        ),
        815.0
    );
    let gauss = sim_search::c2_harmonic_rge::analytic_towers()
        .expect("towers")
        .into_iter()
        .find(|tower| tower.name == "QHO-gauss")
        .expect("gauss tower");
    let r_wall = std::f64::consts::PI * gauss.r_perp;
    assert!((79.35..=79.40).contains(&r_wall), "R_wall* = {r_wall}");
    let (_, alpha_gut_inv, _) =
        sim_search::c2_harmonic_rge::ps3_baseline_check().expect("baseline");
    assert!(
        (41.40..=41.41).contains(&alpha_gut_inv),
        "alpha = {alpha_gut_inv}"
    );
    let lp = sim_search::c2_harmonic_rge::landau_pole_scale(
        sim_search::c2_harmonic_rge::Ladder::Linear,
        83.0,
        0.0,
        1.0,
    )
    .expect("LP");
    assert!(lp < sim_search::c2_harmonic_rge::m_lat_uv());
}

#[test]
fn audit_c3_dwave_fwave_and_poisson() {
    let backend = backend();
    let solver = backend.symmetric();
    let d6 = sim_search::suites::common::d6_geometry(7.5, [0.0; 3]);
    let z3 = sim_search::suites::common::z3_geometry(7.5);
    let a = sim_search::c3_dwave::analyze(
        &d6,
        sim_search::c3_dwave::Potential::Ho4,
        None,
        solver.as_ref(),
    )
    .expect("d6");
    let b = sim_search::c3_dwave::analyze(
        &z3,
        sim_search::c3_dwave::Potential::Ho4,
        None,
        solver.as_ref(),
    )
    .expect("z3");
    assert!(a.d_split() < 1.0e-12);
    assert!(b.d_split() > 1.0e-3);
    assert_eq!(a.d_pattern(), "5");
    assert_eq!(b.d_pattern(), "2+3");
    let f = sim_search::c3_dwave::analyze(
        &sim_search::suites::common::d6_geometry(7.0, [0.0; 3]),
        sim_search::c3_dwave::Potential::Ho4,
        None,
        solver.as_ref(),
    )
    .expect("f");
    assert_eq!(f.f_pattern(), "4+3");
    let poisson = sim_geom::lattice::build_dec_for_mesh(
        MeshKind::PoissonVoronoi { seed: 0xC3B0_0001 },
        7.5,
        4.5,
    );
    assert!(poisson.div_err < 1.0e-14);
    let p = sim_search::c3_dwave::analyze(
        &poisson,
        sim_search::c3_dwave::Potential::Ho4,
        None,
        solver.as_ref(),
    )
    .expect("poisson");
    assert!(p.d_split() > 1.0e-2, "poisson d_split = {:e}", p.d_split());
}

#[test]
fn audit_m1_monopole_string_and_sixfold() {
    let backend = backend();
    let dec = sim_search::suites::common::d6_geometry(7.5, [0.0; 3]);
    let n1 = [0.17, 0.29, 0.94];
    let n2 = [-0.61, 0.53, -0.59];
    for nd in [1.0_f64, 2.0, 5.0] {
        let (a, _) = sim_search::cm1_monopole::spectrum(&dec, n1, nd, backend.hermitian())
            .expect("spectrum");
        let (b, _) = sim_search::cm1_monopole::spectrum(&dec, n2, nd, backend.hermitian())
            .expect("spectrum");
        assert!(sim_search::cm1_monopole::max_spectrum_shift(&a, &b) < 1.0e-13);
    }
    let (a, _) =
        sim_search::cm1_monopole::spectrum(&dec, n1, 0.5, backend.hermitian()).expect("half");
    let (b, _) =
        sim_search::cm1_monopole::spectrum(&dec, n2, 0.5, backend.hermitian()).expect("half");
    assert!(sim_search::cm1_monopole::max_spectrum_shift(&a, &b) > 1.0e-2);
    let (e, _) =
        sim_search::cm1_monopole::spectrum(&dec, n1, 5.0, backend.hermitian()).expect("six");
    assert!(e[5] - e[0] < 1.0e-12);
    let z3 = sim_search::suites::common::z3_geometry(7.5);
    let (ez, _) =
        sim_search::cm1_monopole::spectrum(&z3, n1, 5.0, backend.hermitian()).expect("z3 six");
    assert!(ez[5] - ez[0] > 1.0e-3);
    let mut sizes = sim_search::cm1_monopole::groups(&ez[..6], 1.0e-6)
        .into_iter()
        .map(|(_, len)| len)
        .collect::<Vec<_>>();
    sizes.sort_unstable();
    assert_eq!(sizes, vec![2, 4]);
}

#[test]
fn audit_g1_g2_metric_and_tidal_linearity() {
    let backend = backend();
    let solver = backend.symmetric();
    for bg in [
        MetricBackground::Diagonal {
            stretches: [2.0, 0.5, 1.0],
        },
        MetricBackground::General([[1.2, 0.35, -0.15], [0.35, 0.9, 0.2], [-0.15, 0.2, 1.1]]),
    ] {
        let knobs = GeomKnobVector::canonical_hard(7.5);
        let snap = sim_geom::D6LatticeEngine::new()
            .build_geometry(
                &knobs,
                &EvalContext {
                    c_perp: [0.0; 3],
                    background: bg,
                },
            )
            .expect("metric geometry");
        assert!(snap.voronoi_divergence_error() < 1.0e-14);
        let density = snap.coords_par.len() as f64 / snap.star0.iter().sum::<f64>();
        assert!((0.95..=1.05).contains(&density), "density = {density}");
    }
    let e1 = 1.0e-5_f64;
    let e2 = 1.0e-4_f64;
    let (s1, _, _) = sim_search::cg_metric_probe::fixed_d6(
        7.0,
        sim_search::cg_metric_probe::stretches_for_eps(e1),
        solver.as_ref(),
    )
    .expect("fixed");
    let (s2, _, _) = sim_search::cg_metric_probe::fixed_d6(
        7.0,
        sim_search::cg_metric_probe::stretches_for_eps(e2),
        solver.as_ref(),
    )
    .expect("fixed");
    let slope1 = s1 / e1;
    let slope2 = s2 / e2;
    assert!(((slope1 - slope2).abs() / slope2).abs() < 0.01);
    let (z3, _) = sim_search::cg_metric_probe::z3_d6(
        7.0,
        sim_search::cg_metric_probe::stretches_for_eps(e1),
        solver.as_ref(),
    )
    .expect("z3");
    assert!(z3 > 0.05);
}

#[test]
fn audit_g3_self_gravity_and_adm() {
    let backend = backend();
    let solver = backend.symmetric();
    let geo = sim_search::cg3_self_gravity::Geo::d6(10.0);
    let eig = sim_search::cg3_self_gravity::decompose_k(&geo, solver.as_ref()).expect("K");
    let sol = sim_search::cg3_self_gravity::solve_soliton(&geo, &eig, 20.0, 7.5, 0.0, 0xC3_0001)
        .expect("soliton");
    assert!(sol.eps < 1.0e-12);
    assert!(sol.etot < 0.0);
    let sol_adm =
        sim_search::cg3_self_gravity::solve_soliton(&geo, &eig, 20.0, 7.5, 0.05, 0xC3_0001)
            .expect("adm");
    assert!(sol_adm.etot < sol.etot, "ADM must deepen binding");

    let geo_core = sim_search::cg3_self_gravity::Geo::d6(7.0);
    let eig_core =
        sim_search::cg3_self_gravity::decompose_k(&geo_core, solver.as_ref()).expect("K core");
    let sol_core = sim_search::cg3_self_gravity::solve_soliton(
        &geo_core, &eig_core, 80.0, 5.2, 0.0, 0xC3_0002,
    )
    .expect("core");
    let (evals, vecs) = solver
        .solve_real_symmetric(geo_core.n(), &sol_core.h)
        .expect("spectrum");
    let dec = sim_search::suites::common::d6_geometry(7.0, [0.0; 3]);
    let weights = sim_search::c3_dwave::projection_weights(&dec, &vecs, geo_core.n(), 2, 1.0);
    let mut idx: Vec<usize> = (0..geo_core.n()).collect();
    idx.sort_by(|&a, &b| weights[b].total_cmp(&weights[a]));
    let mut chosen: Vec<usize> = idx[..5].to_vec();
    chosen.sort_by_key(|&k| evals[k].to_bits());
    let e: Vec<f64> = chosen.iter().map(|&k| evals[k]).collect();
    assert!(
        e[4] - e[0] < 1.0e-12,
        "D6 orbital split = {:e}",
        e[4] - e[0]
    );

    let z3 = sim_search::suites::common::z3_geometry(7.0);
    let e2 = sim_search::c3_dwave::analyze(
        &z3,
        sim_search::c3_dwave::Potential::Ho4,
        None,
        solver.as_ref(),
    )
    .expect("z3");
    assert!(e2.d_split() > 0.1);
}

#[test]
fn audit_h1a_higgs_collapse_rescue_and_breathing() {
    let backend = backend();
    let solver = backend.symmetric();
    let collapsed =
        sim_search::ch1_higgs_gravity::run_star(9.0, 20.0, 0.20, 0.0, 0xC1_0002, solver.as_ref())
            .expect("collapsed H-1A star");
    assert!(
        collapsed.sol.r_rms < 0.2,
        "lambda=0 r_rms = {:e}",
        collapsed.sol.r_rms
    );
    let rescued =
        sim_search::ch1_higgs_gravity::run_star(9.0, 20.0, 0.20, 20.0, 0xC1_0002, solver.as_ref())
            .expect("rescued H-1A star");
    assert!(
        rescued.sol.r_rms > 1.5,
        "lambda=20 r_rms = {:e}",
        rescued.sol.r_rms
    );
    let geo = sim_search::cg3_self_gravity::Geo::d6(12.0);
    let breathing = sim_search::ch1_higgs_gravity::run_breathing(
        &geo,
        &sim_search::ch1_higgs_gravity::BreathingConfig {
            steps: 16,
            ..sim_search::ch1_higgs_gravity::BreathingConfig::default()
        },
        solver.as_ref(),
    )
    .expect("16-step breathing");
    assert!(
        breathing.norm_drift < 1.0e-12,
        "breathing norm drift = {:e}",
        breathing.norm_drift
    );
}

#[test]
fn audit_h1b_discrete_weyl_4d_3d_and_gut() {
    let backend = backend();
    let solver = backend.symmetric();
    let geo = sim_search::cg3_self_gravity::Geo::d6(10.5); // R_int=7.5
    let omega = sim_search::ch1b_mexican_hat::omega_field(&geo);
    let hhat = sim_search::ch1b_mexican_hat::hhat_field(&geo);
    let action_4d = sim_search::ch1b_mexican_hat::weyl_action_4d(
        &geo,
        &omega,
        &hhat,
        sim_search::ch1b_mexican_hat::XI_4D,
    )
    .expect("4D Weyl action");
    assert!(
        action_4d.rel_diff < 1.0e-13,
        "4D Weyl rel = {:e}",
        action_4d.rel_diff
    );
    let background = sim_search::ch1b_mexican_hat::background_from_g3(
        &geo,
        0.08,
        20.0,
        7.5,
        0xC3_0001,
        solver.as_ref(),
    )
    .expect("G-3 alpha=0.08 background");
    let action_3d = sim_search::ch1b_mexican_hat::weyl_action_3d(
        &geo,
        &background.psi_c,
        &hhat,
        sim_search::ch1b_mexican_hat::XI_3D,
    )
    .expect("3D Weyl action");
    assert!(
        action_3d.rel_diff < 1.0e-13,
        "3D Weyl rel = {:e}",
        action_3d.rel_diff
    );

    let gut = sim_search::ch1b_mexican_hat::gut_quartic_rows();
    for (n, expected) in [(0usize, 0.606983_f64), (1, 0.455237), (2, 0.509866)] {
        let row = gut
            .iter()
            .find(|row| {
                row.group == sim_search::ch1b_mexican_hat::GutGroup::Ps3 && row.n_nu_tau == n
            })
            .expect("PS3 GUT row");
        let table_value = (row.lambda_h * 1.0e6).round() / 1.0e6;
        assert!(
            (table_value - expected).abs() < 1.0e-9,
            "PS3 n={n}: table value {table_value} vs {expected} (raw {:e})",
            row.lambda_h
        );
    }
}

#[test]
fn audit_s1_lightcone_reversal_and_isotropy() {
    let d6 = sim_search::cg3_self_gravity::Geo::d6(15.0);
    let z3 = sim_search::cg3_self_gravity::Geo::z3(15.0);
    let d6_row = sim_search::cs1_resonance_lightcone::lightcone_run("D6", &d6, 128, 0.05, 5.0)
        .expect("D6 light cone");
    let z3_row = sim_search::cs1_resonance_lightcone::lightcone_run("Z3", &z3, 128, 0.05, 5.0)
        .expect("Z3 light cone");
    assert!(
        d6_row.time_reversal_l2_err < 1.0e-12,
        "D6 reversal = {:e}",
        d6_row.time_reversal_l2_err
    );
    assert!(
        d6_row.aniso_axis_vs_diag < z3_row.aniso_axis_vs_diag,
        "D6 aniso {:e} >= Z3 {:e}",
        d6_row.aniso_axis_vs_diag,
        z3_row.aniso_axis_vs_diag
    );
}

#[test]
fn audit_qg_area_law_mots_and_bmv() {
    let backend = backend();
    let solver = backend.symmetric();
    let small = sim_search::cg3_self_gravity::Geo::d6(7.0); // V=223 (R_int=4.0); backend-robust full entropy
    let zeros = vec![0.0_f64; small.n()];
    let k = sim_fields::sparse::CsrReal::from_dec_scalar(
        &small.vol,
        &small.diag_sum,
        &small.edges,
        &small.star1,
        &zeros,
        None,
    )
    .expect("small flat K");
    let state = sim_search::cqg_quantum_gravity::SymplecticState::new(solver.as_ref(), &k)
        .expect("small symplectic state");
    let full = state
        .full_entropy(solver.as_ref())
        .expect("small full entropy");
    assert!(full.s_ee < 1.0e-11, "full S = {:e}", full.s_ee);
    assert!(
        full.min_nu_raw >= 0.5 - 1.0e-11,
        "full min_nu = {:e}",
        full.min_nu_raw
    );

    let geo = sim_search::cg3_self_gravity::Geo::d6(12.0);
    let table = sim_search::cqg_quantum_gravity::bmv_time_table(&geo).expect("BMV table");
    let bell = table
        .rows
        .iter()
        .find(|row| (row.ratio - 1.0).abs() < 1.0e-15)
        .expect("BMV bell row");
    assert!(
        (bell.c_qg - 1.0).abs() < 1.0e-12,
        "BMV C_QG = {:e}",
        bell.c_qg
    );
    assert!(bell.c_sc < 1.0e-14, "BMV C_SC = {:e}", bell.c_sc);

    let d6_iso =
        sim_search::cqg_quantum_gravity::bmv_isotropy("D6", &geo).expect("D6 BMV isotropy");
    let z3_iso = sim_search::cqg_quantum_gravity::bmv_isotropy(
        "Z3",
        &sim_search::cg3_self_gravity::Geo::z3(12.0),
    )
    .expect("Z3 BMV isotropy");
    assert!(
        d6_iso.std_over_mean < z3_iso.std_over_mean,
        "D6 std/mean {:e} >= Z3 {:e}",
        d6_iso.std_over_mean,
        z3_iso.std_over_mean
    );

    let mots_geo = sim_search::cg3_self_gravity::Geo::d6(9.0);
    let mots = sim_search::cqg_quantum_gravity::mots_scan(solver.as_ref(), &mots_geo, &[1.2])
        .expect("MOTS scan");
    assert!(mots[0].has_mots);
    assert!((1.0..=3.5).contains(&mots[0].r_h));
}

#[test]
fn audit_w1_zeeman_wavepacket_and_antiflow() {
    let backend = backend();
    let zeeman = sim_search::suites::cw1_zeeman_wavepacket::zeeman_scan(&backend).expect("A-6");
    for row in zeeman.iter().filter(|row| row.grid == "D6" && row.b > 0.0) {
        assert!(
            row.max_spacing_err < 1.0e-3,
            "A-6 D6 B={} spacing err = {:e}",
            row.b,
            row.max_spacing_err
        );
    }
    let weak = zeeman
        .iter()
        .find(|row| row.grid == "D6" && (row.b - 1.0e-3).abs() < 1.0e-15)
        .expect("D6 B=1e-3");
    assert!(
        weak.equidist_rel < 1.0e-3,
        "A-6 D6 B=1e-3 equidist rel = {:e}",
        weak.equidist_rel
    );

    let scatter =
        sim_search::suites::cw1_zeeman_wavepacket::monopole_scatter(&backend).expect("A-8");
    for row in &scatter {
        assert!(
            row.reversal_l2 < 1.0e-12,
            "A-8 n_D={} reversal l2 = {:e}",
            row.n_d,
            row.reversal_l2
        );
    }

    let conjugate =
        sim_search::suites::cw1_zeeman_wavepacket::conjugate_flow(&backend).expect("B-7");
    assert!(
        conjugate.max_phi_diff < 1.0e-13,
        "B-7 max|ΔΦ| = {:e}",
        conjugate.max_phi_diff
    );
    assert!(
        conjugate.j_sum < 1.0e-13,
        "B-7 |J+ + J-| = {:e}",
        conjugate.j_sum
    );
}

#[test]
fn audit_w2_meissner_su2_callias_and_portal() {
    let su2 = sim_search::suites::cw2_su2_monopole::su2_scan().expect("A-4");
    for row in &su2 {
        assert!(
            row.gauge_abs < 1.0e-13,
            "A-4 {} lambda={} gauge = {:e}",
            row.grid,
            row.lambda,
            row.gauge_abs
        );
    }

    // A-1/A-5/A-7 三個掃描互不共享狀態，以 scoped threads 並行取得，
    // 讓 15 條稽核鎖的總時距留在預算內。
    let (higgs, levels, portal) = std::thread::scope(|scope| {
        let higgs = scope.spawn(sim_search::suites::cw2_gauge_higgs::higgs_scan);
        let levels = scope.spawn(|| {
            let backend = backend();
            sim_search::suites::cw2_jackiw_rebbi::hedge_spectrum(&backend, 0.05)
        });
        let portal = scope.spawn(|| {
            let backend = backend();
            let solver = backend.symmetric();
            sim_search::suites::cw2_gauge_higgs::dual_scan(solver.as_ref())
        });
        (
            higgs.join().expect("A-1 thread"),
            levels.join().expect("A-5 thread"),
            portal.join().expect("A-7 thread"),
        )
    });
    let higgs = higgs.expect("A-1");
    for row in &higgs {
        assert!(
            row.gauge_abs < 1.0e-13,
            "A-1 v={} {} gauge = {:e}",
            row.v,
            row.model,
            row.gauge_abs
        );
    }

    // A-5：8V Wilson–Callias 零模。`jr_scan` 會同時跑 ±y 部門，實測約 34 s，
    // 超出測試預算；此處改用公開單部門 `hedge_spectrum`，並以零模對（能量異號、
    // 手性相反）鎖定手性翻轉。y→−y 部門的 X 反演鎖仍需 `jr_scan`，未納入本鎖（見
    // CHANGELOG Wave 5A 的偏差登記）。
    let levels = levels.expect("A-5 Callias");
    let zero = &levels[0];
    assert!(
        zero.singlet > 0.98,
        "A-5 singlet overlap = {:e}",
        zero.singlet
    );
    for level in &levels {
        assert!(
            level.residual <= 1.0e-8,
            "A-5 level e={:e} residual = {:e}",
            level.e,
            level.residual
        );
    }
    assert!(
        levels[0].e * levels[1].e < 0.0,
        "A-5 zero-mode pair not ±E: {:e} {:e}",
        levels[0].e,
        levels[1].e
    );
    assert!(
        levels[0].chirality < -0.95 && levels[1].chirality > 0.95,
        "A-5 chirality flip: {:e} -> {:e}",
        levels[0].chirality,
        levels[1].chirality
    );

    let portal = portal.expect("A-7");
    for row in &portal {
        assert!(
            row.norm_drift < 1.0e-13,
            "A-7 gamma={} portal norm drift = {:e}",
            row.gamma,
            row.norm_drift
        );
        assert!(
            row.string_rotation_diff < 1.0e-12,
            "A-7 gamma={} n_D=2 string diff = {:e}",
            row.gamma,
            row.string_rotation_diff
        );
    }
}

#[test]
fn audit_w3_double_wall_modular_virial_and_stochastic() {
    let backend = backend();

    let one = sim_search::suites::cw3_double_wall::fixed_point(1.0, 0.0);
    assert!(one.found, "B-5 (1,0) fixed point not found");
    assert!(
        (one.r_wall - 200.12).abs() < 0.01,
        "B-5 R_wall*(1,0) = {} vs 200.12",
        one.r_wall
    );
    assert!(
        one.residual < 1.0e-11,
        "B-5 (1,0) residual = {:e}",
        one.residual
    );
    let six = sim_search::suites::cw3_double_wall::fixed_point(6.356, 0.0);
    assert!(six.found, "B-5 (6.356,0) fixed point not found");
    assert!(
        (six.r_wall - 79.38).abs() < 0.01,
        "B-5 R_wall*(6.356,0) = {} vs 79.38",
        six.r_wall
    );
    assert!(
        six.residual < 1.0e-11,
        "B-5 (6.356,0) residual = {:e}",
        six.residual
    );

    // B-3：公開入口只有整表 `gaussian_scan`（無單點版本），此處只斷言 R_A=2.5 兩列。
    let gauss = sim_search::suites::cw3_self_consistent_qg::gaussian_scan(&backend).expect("B-3");
    let at_25 = gauss
        .iter()
        .filter(|row| (row.r_a - 2.5).abs() < 1.0e-15)
        .collect::<Vec<_>>();
    assert_eq!(at_25.len(), 2, "B-3 R_A=2.5 rows");
    for row in at_25 {
        assert!(
            row.rel < 1.0e-5,
            "B-3 R_A=2.5 {} first-law rel = {:e}",
            row.pert,
            row.rel
        );
    }

    let volume = sim_search::suites::cw3_c1_window_probe::simpson_volume_test(0.3, 0.8);
    let exact = 4.0 / 3.0 * std::f64::consts::PI * 0.8_f64.powi(3);
    assert!(
        (volume - exact).abs() < 1.0e-10,
        "B-6 volume formula = {volume} vs {exact}",
    );
}

#[test]
fn audit_w4_spin2_and_quantum_bounce() {
    let backend = backend();

    // A-2：45° 旋轉的 plus 模必須等於 cross 模（螺旋度基底）。
    let plus45 = sim_search::suites::cw4_spin2_graviton::pol_weights_rotated(
        [0.0, 0.0, 1.0],
        "plus",
        std::f64::consts::PI / 4.0,
    );
    let cross = sim_search::suites::cw4_spin2_graviton::pol_weights("cross");
    for i in 0..5 {
        assert!(
            (plus45[i] - cross[i]).abs() < 1.0e-12,
            "A-2 helicity 45° component {i} diff = {:e}",
            (plus45[i] - cross[i]).abs()
        );
    }
    let tt = sim_search::suites::cw4_spin2_graviton::theta_tt().expect("A-2 TT");
    let at_45 = tt
        .iter()
        .find(|(theta, _, _)| (theta - std::f64::consts::PI / 4.0).abs() < 1.0e-15)
        .expect("45° TT row");
    assert!(
        (at_45.1 - at_45.2).abs() < 1.0e-12,
        "A-2 45° helicity c+ - cx = {:e}",
        (at_45.1 - at_45.2).abs()
    );

    let matched = sim_search::suites::cw4_spin2_graviton::table1b(&backend).expect("A-2 Maxwell");
    for row in &matched {
        assert!(
            row.d1d0 < 1.0e-24,
            "A-2 {} same-grid d1d0 = {:e}",
            row.grid,
            row.d1d0
        );
        assert!(
            row.abs_diff < 0.05,
            "A-2 {} |c_GW² - c_EM²| = {:e}",
            row.grid,
            row.abs_diff
        );
    }
    let wave = sim_search::suites::cw4_spin2_graviton::table1d().expect("A-2 Verlet");
    assert!(
        wave.reversal_err < 1.0e-12,
        "A-2 Verlet reversal = {:e}",
        wave.reversal_err
    );

    let (uniform, _) = sim_search::suites::cw4_quantum_bounce::table2a(&backend).expect("A-3 ZP");
    for row in &uniform {
        assert!(
            (row.ratio - row.psi.powi(-2)).abs() < 1.0e-12,
            "A-3 psi={} ratio={} vs {:e}",
            row.psi,
            row.ratio,
            row.psi.powi(-2)
        );
    }
    let barriers = sim_search::suites::cw4_quantum_bounce::table2b().expect("A-3 barrier");
    let alpha_c = barriers[0].alpha_c;
    assert!(
        alpha_c > 0.14 && alpha_c < 0.20,
        "A-3 alpha_c(0) = {alpha_c}"
    );
    let a_p = sim_search::suites::cw4_quantum_bounce::calibrate_a_p().expect("A-3 a_p");
    let bounce = sim_search::suites::cw4_quantum_bounce::wave2c().expect("A-3 WDW");
    assert!(
        bounce.r_bounce > a_p,
        "A-3 R_bounce = {} <= a_p = {}",
        bounce.r_bounce,
        a_p
    );
    assert!(
        bounce.t_sing > 0.5 && bounce.t_sing < 6.0,
        "A-3 classical t_sing = {}",
        bounce.t_sing
    );
    assert!(bounce.r_rebound > bounce.r_bounce, "A-3 no rebound");
}

#[test]
fn audit_w4_adaptive_horizon_area_law() {
    let backend = backend();
    let phasons = &sim_search::suites::cw4_adaptive_horizon::PHASONS[..3];

    let area = sim_search::suites::cw4_adaptive_horizon::table3a_with_params(
        &backend,
        3.8,
        1.52,
        &[1.0, 1.2, 1.4],
        phasons,
    )
    .expect("B-4 Table 3A light");
    assert!(
        area.fixed_ratio <= 1.02,
        "B-4 3A fixed_ratio = {}",
        area.fixed_ratio
    );
    assert!(area.r2_eucl > 0.98, "B-4 3A r2_eucl = {}", area.r2_eucl);
    for row in &area.rows {
        assert!(
            row.min_nu >= 0.5 - 1.0e-10,
            "B-4 3A S={} min_nu = {:e}",
            row.s,
            row.min_nu
        );
    }

    let mots = sim_search::suites::cw4_adaptive_horizon::table3b_with_params(
        &backend,
        &[0.75, 0.95, 1.15],
        2.2,
        phasons,
    )
    .expect("B-4 Table 3B light");
    assert!(mots.r2_ah > 0.96, "B-4 3B r2_ah = {}", mots.r2_ah);
    for row in &mots.rows {
        assert!(row.psi_h > 1.9, "B-4 3B M={} psi_h = {}", row.m, row.psi_h);
        assert!(
            row.min_nu >= 0.5 - 1.0e-10,
            "B-4 3B M={} min_nu = {:e}",
            row.m,
            row.min_nu
        );
    }
}

#[test]
fn audit_v07_w1_w2_regge_5cell_and_d6_hessian() {
    use sim_geom::regge::{evaluate_action, ReggeActionParams, SimplicialComplex};
    use sim_search::suites::cw5_regge_hessian::{analyze_flat_hessian, hessian_analysis};
    use sim_search::suites::cw5_regge_hmc::{run_hmc, HmcParams};
    let five = SimplicialComplex::five_cell_s3(1.0).expect("5-cell");
    let sigma = five.flat_sigma();
    let eh = ReggeActionParams {
        kappa_eh: 1.0,
        gamma_r2: 0.0,
        lambda_vol: 0.0,
        mu_barrier: 0.0,
    };
    let evaluation = evaluate_action(&five, &sigma, &eh).expect("5-cell action");
    let eps_exact = 2.0 * std::f64::consts::PI - 3.0 * (1.0_f64 / 3.0).acos();
    for deficit in &evaluation.deficits {
        assert!((deficit - eps_exact).abs() < 1.0e-14);
    }
    // 平直 D6 精確 Hessian：對稱殘差、零模 3·V_deep、GHP 負模與 gamma_crit。
    let d6 = SimplicialComplex::from_d6(5.4, [0.0, 0.0, 0.0]).expect("D6");
    let flat = analyze_flat_hessian(&d6).expect("flat hessian");
    assert!(
        flat.eh_sym_err < 1.0e-13,
        "eh_sym_err = {:e}",
        flat.eh_sym_err
    );
    let analysis = hessian_analysis(&flat, &backend()).expect("hessian analysis");
    assert_eq!(analysis.n_zero_r2, 3 * analysis.v_deep);
    assert!(analysis.n_neg_eh > 0 && analysis.gamma_crit > 0.0);
    // 5-cell 實測穩定點短 HMC：無偏均分指標。
    let stable = HmcParams {
        action: ReggeActionParams {
            kappa_eh: 1.0,
            gamma_r2: 1.0,
            lambda_vol: 10.0,
            mu_barrier: 0.05,
        },
        beta: 1.0,
        alpha: -1.0,
        burn_in: 150,
        production: 400,
        leapfrog_steps: 10,
        thin: 1,
        eps_init: 0.02,
        seed: 0xC5_7001,
        target_acc: 0.75,
        pre_minimize_steps: 3000,
        auto_tune: true,
    };
    let free: Vec<usize> = (0..five.num_edges()).collect();
    let ensemble = run_hmc(&five, &sigma, &free, &stable).expect("5-cell hmc");
    assert!(
        (0.25..=0.99).contains(&ensemble.acc_rate),
        "acc = {}",
        ensemble.acc_rate
    );
    assert!(
        (ensemble.sd_eq - 1.0).abs() < 0.25,
        "sd_eq = {}",
        ensemble.sd_eq
    );
    assert!((ensemble.jarzynski_mean - 1.0).abs() < 0.25);
}

#[test]
fn audit_v07_w3_double_wall_csaki_and_chiral_quench() {
    use sim_search::suites::cw6_chiral_quench::{build_wall_system, mirror_operator_error};
    use sim_search::suites::cw6_double_wall_regge::table1;
    let rows = table1().expect("Wall 1 table1");
    let eta = |dv: f64| -> f64 {
        rows.iter()
            .find(|r| r.mode == "dw_phi0" && (r.dv - dv).abs() < 1.0e-9)
            .map(|r| r.eta_resp)
            .unwrap_or(f64::NAN)
    };
    let p_left = |dv: f64| -> f64 {
        rows.iter()
            .find(|r| r.mode == "dw_phi0" && (r.dv - dv).abs() < 1.0e-9)
            .map(|r| r.p_l)
            .unwrap_or(f64::NAN)
    };
    assert!(
        eta(3.0) < 0.2 && eta(-3.0) > 0.85,
        "eta(+3)={} eta(-3)={}",
        eta(3.0),
        eta(-3.0)
    );
    assert!(p_left(3.0) < 0.05 && p_left(-3.0) > 0.95);
    // 牆 2 鏡像等譜與手性相反。
    let system = build_wall_system().expect("wall system");
    assert!(mirror_operator_error(&system) < 1.0e-12);
    assert!((system.chi0_l + system.chi0_r).abs() < 1.0e-12);
    assert!(system.chi0_l.abs() > 0.95, "chi0_l = {}", system.chi0_l);
}

#[test]
fn audit_v07_w4_dynamic_tower_and_regge_collins() {
    use sim_geom::regge::SimplicialComplex;
    use sim_search::suites::cw7_dynamic_tower_rge::table2;
    use sim_search::suites::cw7_regge_collins_oneloop::{reconstruct_flat_positions, table4};
    let tower = table2(&backend()).expect("tower table2");
    let row = |needle: &str| -> (f64, f64, f64) {
        tower
            .iter()
            .find(|r| r.label.contains(needle))
            .map(|r| (r.r_wall_lp, r.alpha_inv_mpl, r.omega_log))
            .unwrap_or((f64::NAN, f64::NAN, f64::NAN))
    };
    let (r1, a1, w1) = row("A/rho=1.000/b=+0.000");
    assert!((r1 - 200.121973388).abs() < 1.0e-6, "R_wall(rho=1) = {r1}");
    assert!(a1 > 0.0, "alpha_inv(rho=1,b=0) = {a1}");
    assert!((w1 - 13.057005211).abs() < 1.0e-6, "omega_log = {w1}");
    let (r2, a2, _) = row("A/rho=6.356/b=+0.000");
    assert!(
        (r2 - 79.378489882).abs() < 1.0e-6,
        "R_wall(rho=6.356) = {r2}"
    );
    assert!(a2 > 0.0);
    // 牆 4：BFS 內稟嵌入與離散 de Rham 恆等式。
    let d6 = SimplicialComplex::from_d6(5.4, [0.0, 0.0, 0.0]).expect("D6");
    let positions = reconstruct_flat_positions(&d6).expect("BFS flat positions");
    let mut worst = 0.0_f64;
    for (index, edge) in d6.edges.iter().enumerate() {
        let dx = [
            positions[edge[0]][0] - positions[edge[1]][0],
            positions[edge[0]][1] - positions[edge[1]][1],
            positions[edge[0]][2] - positions[edge[1]][2],
        ];
        let length = (dx[0] * dx[0] + dx[1] * dx[1] + dx[2] * dx[2]).sqrt();
        worst = worst.max((length - d6.flat_lengths[index]).abs());
    }
    assert!(worst < 1.0e-11, "BFS edge error = {worst:e}");
    let rows = table4(&backend()).expect("collins table4");
    let item = |name: &str| -> f64 {
        rows.iter()
            .find(|r| r.item == name)
            .map(|r| r.value)
            .unwrap_or(f64::NAN)
    };
    assert!(
        item("bfs_embed_err") < 1.0e-11,
        "bfs_embed_err = {}",
        item("bfs_embed_err")
    );
    assert!(item("norm_S1_d0_inf") < 1.0e-13);
    assert!(item("norm_delta_S1_d0_inf") < 1.0e-13);
}

#[test]
fn audit_v08_w1_o5_and_sm_two_loop_rge() {
    use sim_search::suites::cw8_singlet_rge::{
        beta_sm_one_loop, beta_sm_two_loop, delta_beta_singlet_one_loop,
        delta_beta_singlet_two_loop, run_pure_sm, unitarity_max_a0, Couplings, DEFAULT_DT,
    };
    let lam = 0.1_f64;
    let c = Couplings {
        g1: 0.0,
        g2: 0.0,
        g3: 0.0,
        yt: 0.0,
        yb: 0.0,
        ytau: 0.0,
        ynu: 0.0,
        lam_h: lam,
        lam_hs: lam,
        lam_s: lam,
    };
    let one = beta_sm_one_loop(&c).add_scaled(&delta_beta_singlet_one_loop(&c), 1.0);
    let two = beta_sm_two_loop(&c).add_scaled(&delta_beta_singlet_two_loop(&c), 1.0);
    for value in [one.lam_h, one.lam_hs, one.lam_s] {
        assert!(
            (value - 26.0 * lam * lam).abs() < 1.0e-14,
            "O(5) 1-loop = {value}"
        );
    }
    for value in [two.lam_h, two.lam_hs, two.lam_s] {
        assert!(
            (value + 348.0 * lam * lam * lam).abs() < 1.0e-14,
            "O(5) 2-loop = {value}"
        );
    }
    let a0 = unitarity_max_a0(&c);
    assert!((a0 - 7.0 * lam / (16.0 * std::f64::consts::PI)).abs() < 1.0e-14);
    // 純 SM 兩圈 Buttazzo 基準點。
    let run = run_pure_sm(125.11, 173.34, 80.3692, 0.1184, DEFAULT_DT);
    let mu = run.mu_inst_gev.expect("mu_inst must exist");
    assert!(
        (9.5..=11.2).contains(&mu.log10()),
        "log10 mu_inst = {}",
        mu.log10()
    );
    assert!(run.lam_h_island1 < 0.0 && run.lam_h_island2 < 0.0);
}

#[test]
fn audit_v08_w2_unitarity_ewpo_and_corridors() {
    use sim_search::suites::cw8_ewpo_sobol::{evaluate_singlet_ewpo, sobol_points};
    use sim_search::suites::cw8_sm_bsm_scan::{evaluate_broken_point, find_broken_corridor};
    let zero = evaluate_singlet_ewpo(125.11, 500.0, 0.0);
    assert!(zero.d_s.abs() < 1.0e-15 && zero.d_t.abs() < 1.0e-15);
    assert!(zero.d_u.abs() < 1.0e-15 && zero.dm_w_mev.abs() < 1.0e-15);
    let heavy = evaluate_singlet_ewpo(125.11, 1000.0, 1.0);
    assert!((0.10..=0.16).contains(&heavy.d_s), "dS = {}", heavy.d_s);
    assert!((-0.30..=-0.20).contains(&heavy.d_t), "dT = {}", heavy.d_t);
    assert!(heavy.d_u.abs() < 0.02 && heavy.dm_w_mev < 0.0);
    let corridor = find_broken_corridor(1000.0, 0.18, 1.0);
    let dual = corridor.dual.expect("dual corridor at 1000 GeV");
    let width = dual[1] - dual[0];
    assert!(width < 0.05, "corridor width = {width}");
    let mid = 0.5 * (dual[0] + dual[1]);
    let point = evaluate_broken_point(1000.0, mid, 0.18);
    assert!(point.all_green, "1000 GeV midpoint must be all green");
    let first = sobol_points(16, 4);
    let second = sobol_points(16, 4);
    assert_eq!(first, second);
    for sample in &first {
        for value in sample {
            assert!(*value > 0.0 && *value < 1.0, "sobol point = {value}");
        }
    }
}

#[test]
fn audit_v08_w3_d6_fopt_bounce_and_direct_lhc() {
    use sim_search::suites::cw8_ewpo_sobol::{evaluate_direct_lhc, global_ew_vacuum_ok_z2};
    use sim_search::suites::cw8_fopt_potential::zero_d_scan;
    // 直接 LHC 共振：500 GeV 混合被 hh 排除、1000 GeV 通過。
    let killed = evaluate_direct_lhc(125.11, 500.0, 0.22, 814.2099);
    assert!(!killed.direct_lhc_pass, "500 GeV must be excluded");
    let passed = evaluate_direct_lhc(125.11, 1000.0, 0.11, 1656.7114);
    assert!(passed.direct_lhc_pass, "1000 GeV must pass");
    // T=0 全局真空：95 GeV Z2 被排除、120 GeV 通過。
    assert!(!global_ew_vacuum_ok_z2(125.11, 95.0, 0.296, 0.05, 246.22));
    assert!(global_ew_vacuum_ok_z2(125.11, 120.0, 0.296, 0.05, 246.22));
    // 0D 強一級相變：黃金窗 118 GeV vc/Tc>1、破缺 750 GeV 無強 FOPT。
    let rows = zero_d_scan().expect("0D FOPT scan");
    let golden = rows
        .iter()
        .find(|r| r.label.contains("118"))
        .expect("golden 118 row");
    assert!(
        golden.strong_fopt && golden.vc_over_tc > 1.0,
        "vc/Tc = {}",
        golden.vc_over_tc
    );
    let broken = rows
        .iter()
        .find(|r| r.label.contains("750"))
        .expect("broken 750 row");
    assert!(
        !broken.strong_fopt,
        "750 GeV broken branch must be NO_STRONG_FOPT"
    );
}

#[test]
fn audit_v09_radion_conformal_trace_anomaly_and_lhc_bounds() {
    use sim_search::suites::cw9_radion_spectrum::{
        c_gammagamma, c_gg, evaluate_radion, solve_radion_mixing,
    };
    let m_h = 125.11;
    let m_phi = 1000.0;
    let lambda_phi = 5000.0;
    let mixing = solve_radion_mixing(m_h, m_phi, 1.0 / 6.0, lambda_phi).expect("conformal mixing");
    assert!((mixing.z2 - 1.0).abs() < 1.0e-15, "Z2 = {}", mixing.z2);
    let sum = mixing.kappa_v_h.powi(2) + mixing.kappa_v_phi.powi(2);
    assert!((sum - 1.0).abs() < 1.0e-14, "kappa sum = {sum}");
    assert!(
        mixing.eig_residual < 1.0e-12,
        "eig residual = {}",
        mixing.eig_residual
    );
    let row = evaluate_radion(m_h, m_phi, 1.0 / 6.0, lambda_phi).expect("radion row");
    assert!(row.h125_pass, "125 GeV Higgs gates must pass");
    assert!(
        row.br_jj > 0.85 && row.br_zz < 1.0e-2,
        "BR jj = {}, BR ZZ = {}",
        row.br_jj,
        row.br_zz
    );
    let gamma = 246.22 / lambda_phi;
    let gg = c_gg(1.0, gamma, gamma).re / gamma;
    assert!((gg - 23.0 / 3.0).abs() < 1.0e-4, "c_gg/gamma = {gg}");
    let aa = c_gammagamma(1.0, gamma, gamma, gamma).re / gamma;
    assert!((aa - 80.0 / 9.0).abs() < 1.0e-4, "c_ggamma/gamma = {aa}");
}

#[test]
fn audit_v09_acoustic_spectral_dimension_and_d6_filter() {
    use sim_search::suites::cw9_acoustic_universe::{
        d6_double_wall_filter_rows, spectral_dimension_row,
    };
    let low = spectral_dimension_row(1.0e15).expect("low Lambda row");
    assert!(
        (low.d_s_island1 - 4.0).abs() < 1.0e-3,
        "d_s(1e15) = {}",
        low.d_s_island1
    );
    let mid = spectral_dimension_row(1.0e18).expect("mid Lambda row");
    assert!(mid.d_s_island1 > 6.0, "d_s(1e18) = {}", mid.d_s_island1);
    let high = spectral_dimension_row(1.0e20).expect("high Lambda row");
    assert!(high.d_s_island1 < 0.5, "d_s(1e20) = {}", high.d_s_island1);
    let rows = d6_double_wall_filter_rows().expect("D6 filter rows");
    let last_same = rows
        .iter()
        .rev()
        .find(|r| r.mode == "same_wall")
        .expect("same-wall row");
    assert!(
        last_same.suppression > 1.0e3,
        "same-wall suppression = {}",
        last_same.suppression
    );
    let r_wall = rows
        .iter()
        .find(|r| r.mode == "R_wall_pure")
        .expect("R-wall row");
    assert!(
        r_wall.overlap < 1.0e-15,
        "R-wall overlap = {}",
        r_wall.overlap
    );
    let cross: Vec<_> = rows.iter().filter(|r| r.mode == "cross_wall").collect();
    assert_eq!(cross.len(), 3);
    assert!(cross[1].overlap < cross[0].overlap && cross[2].overlap < cross[1].overlap);
}

#[test]
fn audit_v092_lorentzian_wdw_chord_and_page_wootters_bounce() {
    use sim_search::suites::cw10_lorentzian_wdw_chord::{table1_rows, table2_grid};
    let rows = table1_rows().expect("cw10 table1");
    let spec: Vec<_> = rows.iter().filter(|r| r.kind == "spectrum").collect();
    assert_eq!(spec.len(), 4);
    for r in &spec {
        assert!(
            r.lambda_min_hbeta > 0.0,
            "H_beta must stay positive definite"
        );
        assert!(r.e0 > 0.0 && r.e0.is_finite());
        assert!(
            r.spectrum_residual < 1.0e-9,
            "residual = {}",
            r.spectrum_residual
        );
    }
    let sym = rows
        .iter()
        .find(|r| r.kind == "symplectic")
        .expect("symplectic row");
    assert!(
        sym.dewitt_q_drift < 1.0e-12,
        "DeWitt drift = {}",
        sym.dewitt_q_drift
    );
    let mixed = table2_grid(48, 4, 200).expect("cw10 table2 reduced");
    let base = mixed
        .iter()
        .find(|r| r.kind == "bounce")
        .expect("bounce row");
    assert!(base.a_bounce > (-2.0_f64).exp() && base.min_alpha > -2.0);
    assert!(base.norm_drift < 1.0e-13 && base.time_reversal_error < 1.0e-13);
    assert!(base.hbeta_post_bounce_max > base.hbeta_initial);
    let q3 = mixed.iter().find(|r| r.kind == "q3").expect("q3 row");
    assert!((q3.a_bounce - base.a_bounce).abs() > 1.0e-5);
    assert!(q3.norm_drift < 1.0e-13);
    let scales: Vec<_> = mixed.iter().filter(|r| r.kind == "scale").collect();
    assert_eq!(scales.len(), 5);
    let heaviest = scales.last().expect("heaviest scale");
    assert!(heaviest.lambda_rel_shift > 1.0e-5, "M_KK pluck strength");
    assert!((heaviest.a_bounce - base.a_bounce).abs() > 1.0e-6);
}

#[test]
fn audit_v092_lefschetz_thimble_matches_wdw_and_flt_audit() {
    use sim_search::suites::cw10_lefschetz_thimble::{table3_rows, table4_rows};
    let rows = table3_rows().expect("cw10 table3");
    assert_eq!(rows.len(), 8);
    for r in &rows {
        assert_eq!(r.region, "tunneling");
        assert_eq!(r.saddle_count, 1);
        assert!(r.monotone_decay);
        assert!(
            r.phase_residual < 1.0e-11,
            "phase residual = {}",
            r.phase_residual
        );
        assert!(r.res_wdw < 1.0e-7, "res_WDW = {}", r.res_wdw);
        assert!(r.gl_abs > 0.0 && r.gl_abs.is_finite());
    }
    let flt = table4_rows().expect("cw10 table4");
    assert_eq!(flt.len(), 18);
    for r in &flt {
        if r.q0 < 3.0 {
            assert!(r.tunneling && r.ns_im > 0.0);
            assert!(
                r.w_damp < 0.0,
                "FLT instability must be reported: {}",
                r.w_damp
            );
        } else {
            assert!(!r.tunneling);
            assert!(
                r.w_damp.abs() < 1.0e-15,
                "w_damp beyond neck = {}",
                r.w_damp
            );
        }
    }
}
