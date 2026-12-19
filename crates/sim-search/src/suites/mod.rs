//! Zone B 物理實驗套件（DDD 限界上下文）。
//!
//! 共用原語集中於 [`common`]；各套件不得直接 `use` 彼此。

pub mod c2_harmonic_rge;
pub mod c3_dwave;
pub mod cg3_self_gravity;
pub mod cg_metric_probe;
pub mod ch1_higgs_gravity;
pub mod ch1b_mexican_hat;
pub mod cm1_monopole;
pub mod common;
pub(crate) mod cqg_linalg;
pub mod cqg_quantum_gravity;
pub mod cs1_resonance_lightcone;
pub mod cw10_lefschetz_thimble;
pub mod cw10_lorentzian_wdw_chord;
pub mod cw1_zeeman_wavepacket;
pub mod cw2_gauge_higgs;
pub mod cw2_jackiw_rebbi;
pub mod cw2_su2_monopole;
pub mod cw3_c1_window_probe;
pub mod cw3_collapse_phase;
pub mod cw3_double_wall;
pub mod cw3_self_consistent_qg;
pub mod cw4_adaptive_horizon;
pub mod cw4_quantum_bounce;
pub mod cw4_spin2_graviton;
pub mod cw5_regge_ensemble;
pub mod cw5_regge_hessian;
pub mod cw5_regge_hmc;
pub mod cw6_chiral_quench;
pub mod cw6_chiral_quench_ops;
pub mod cw6_double_wall_cavity;
pub mod cw6_double_wall_regge;
pub mod cw7_dynamic_tower_rge;
pub mod cw7_regge_collins_oneloop;
pub mod cw8_d6_fopt;
pub mod cw8_ewpo_sobol;
pub mod cw8_fopt_potential;
pub mod cw8_higgs_inputs;
pub mod cw8_singlet_rge;
pub mod cw8_sm_bsm_scan;
pub mod cw9_acoustic_universe;
pub mod cw9_radion_spectrum;
