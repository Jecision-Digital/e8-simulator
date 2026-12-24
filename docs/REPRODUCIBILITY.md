# Reproducibility matrix (canonical stored results)

This file is the compact audit trail for reproducing the stored result tables in this repository. It records the exact example commands and the C-1/C-1W stage specification families behind the canonical results. The repository-wide experiment index and template commands remain in [`experiments/EXPERIMENTS_INDEX.md`](../experiments/EXPERIMENTS_INDEX.md).

## Environment and backends

- Canonical long-form results were generated with **Rust release builds** and the **Apple Accelerate** backend on macOS. PureRust is the Zone A reference and basic numerical-lock path; it is not the baseline for the long tables.
- Build/test prerequisites: a stable Rust toolchain, Xcode/Apple Accelerate on macOS, and the repository's declared Cargo feature `sim-search/accel-accelerate`.
- Run the commands below from the repository root. The example binaries write into `results/`; commit or snapshot an existing results tree before rerunning if you want to compare against it.
- Timing columns and wall-clock fields are run-dependent. Scientific fields are deterministic for the stated backend and release build.

## Linux first-class support

Linux x86_64 is verified as a first-class build and test path. The stored canonical tables were generated on macOS with Apple Accelerate; Linux runs use a separate working tree and never overwrite the stored tables.

PureRust (zero system dependencies):

~~~bash
cargo test --release --workspace
cargo test --release --workspace -- --ignored
bash scripts/check_lean_anchors.sh
bash scripts/check_zone_a_zero_dep.sh --full
python3 scripts/check_book_numbers.py --strict
bash scripts/build_book.sh --strict
bash scripts/build_book.sh --strict --en
~~~

OpenBLAS fast path (Ubuntu/Debian):

~~~bash
sudo apt-get install -y libopenblas-dev
cargo test --release -p sim-search --features accel-openblas --test numerical_audit_locks
cargo test --release -p sim-search --features accel-openblas --test openblas_differential
cargo test --release -p sim-cli --features sim-search/accel-openblas --test tools
~~~

The OpenBLAS backend uses the same four Zone A operator traits and is selected with --features sim-search/accel-openblas. It is initialized single-threaded to avoid oversubscription with Rayon; set OPENBLAS_NUM_THREADS to override.

On the verification host (Ubuntu 22.04.4 LTS, x86_64, 16-thread AMD Ryzen 7 5700X, Rust 1.100.1):

- PureRust workspace tests, ignored tests, Lean anchors, six gates, book number checks and Chinese/English mdBook passed.
- OpenBLAS passed the 25 numerical-audit locks, the OpenBLAS-vs-PureRust differential audit (Hermitian/Symmetric eigensolvers, complex GEMM, SVD), CLI tools and all 30 canonical examples (exit 0, 1656 s total; slowest cw3_c1_window_probe 812 s).
- Same-host example comparison: c2 harmonic RGE scan 75 s with PureRust and 9 s with OpenBLAS.

Cross-platform ULP note: x86_64 glibc and macOS arm64 can differ by a few ULP in degenerate or iterated quantities. At the canonical D6 Lambda=0.90 point, c_EM^2 differs by 1.457e-12 from the macOS reference; the golden test uses 5e-12 outside macOS arm64 and 1e-12 on macOS arm64. The Linux 30-example run matched the stored primary values within displayed precision; remaining differences were confined to backend/timing fields, last digits, and diagnostic stochastic/degenerate/iterative columns. Stored results were not overwritten.

## Canonical 30 example runs

All rows use the release binary with Apple Accelerate. The `g1_metric_summary` example lives in `sim-geom`; the others live in `sim-search`.

| # | Example | Command | Stored result |
| ---: | :--- | :--- | :--- |
| 1 | `c2_harmonic_rge_scan` | `cargo run --release -p sim-search --features accel-accelerate --example c2_harmonic_rge_scan` | `results/c2_harmonic_rge` |
| 2 | `c3_dwave_splitting` | `cargo run --release -p sim-search --features accel-accelerate --example c3_dwave_splitting` | `results/c3_dwave` |
| 3 | `cg3_self_gravity_soliton` | `cargo run --release -p sim-search --features accel-accelerate --example cg3_self_gravity_soliton` | `results/cg3_self_gravity` |
| 4 | `cg_tidal_metric_probe` | `cargo run --release -p sim-search --features accel-accelerate --example cg_tidal_metric_probe` | `results/cg_metric_probe` |
| 5 | `ch1_higgs_boson_star` | `cargo run --release -p sim-search --features accel-accelerate --example ch1_higgs_boson_star` | `results/h1a_higgs_gravity` |
| 6 | `ch1b_mexican_hat_weyl` | `cargo run --release -p sim-search --features accel-accelerate --example ch1b_mexican_hat_weyl` | `results/h1b_mexican_hat` |
| 7 | `cm1_dirac_monopole` | `cargo run --release -p sim-search --features accel-accelerate --example cm1_dirac_monopole` | `results/cm1_monopole` |
| 8 | `cqg_entanglement_and_bmv` | `cargo run --release -p sim-search --features accel-accelerate --example cqg_entanglement_and_bmv` | `results/cqg_quantum_gravity` |
| 9 | `cs1_resonance_and_lightcone` | `cargo run --release -p sim-search --features accel-accelerate --example cs1_resonance_and_lightcone` | `results/s1_resonance_lightcone` |
| 10 | `cw10_lorentzian_4d_qg` | `cargo run --release -p sim-search --features accel-accelerate --example cw10_lorentzian_4d_qg` | `results/w10_1_lorentzian_4d_qg` |
| 11 | `cw1_pool_ab_wave1` | `cargo run --release -p sim-search --features accel-accelerate --example cw1_pool_ab_wave1` | `results/w1_zeeman_wavepacket` |
| 12 | `cw2_gauge_monopole_portal` | `cargo run --release -p sim-search --features accel-accelerate --example cw2_gauge_monopole_portal` | `results/w2_gauge_monopole_portal` |
| 13 | `cw3_c1_window_probe` | `cargo run --release -p sim-search --features accel-accelerate --example cw3_c1_window_probe` | `results/w3b_c1_window_probe` |
| 14 | `cw3_collapse_phase` | `cargo run --release -p sim-search --features accel-accelerate --example cw3_collapse_phase` | `results/w3b_collapse_phase` |
| 15 | `cw3_double_wall` | `cargo run --release -p sim-search --features accel-accelerate --example cw3_double_wall` | `results/w3a_double_wall` |
| 16 | `cw3_self_consistent_qg` | `cargo run --release -p sim-search --features accel-accelerate --example cw3_self_consistent_qg` | `results/w3a_self_consistent_qg` |
| 17 | `cw4_adaptive_horizon` | `cargo run --release -p sim-search --features accel-accelerate --example cw4_adaptive_horizon` | `results/w4c_adaptive_horizon` |
| 18 | `cw4_quantum_bounce` | `cargo run --release -p sim-search --features accel-accelerate --example cw4_quantum_bounce` | `results/w4b_quantum_bounce` |
| 19 | `cw4_spin2_graviton` | `cargo run --release -p sim-search --features accel-accelerate --example cw4_spin2_graviton` | `results/w4a_spin2_graviton` |
| 20 | `cw5_regge_ensemble` | `cargo run --release -p sim-search --features accel-accelerate --example cw5_regge_ensemble` | `results/w7_2_regge_ensemble` |
| 21 | `cw6_dynamic_double_wall` | `cargo run --release -p sim-search --features accel-accelerate --example cw6_dynamic_double_wall` | `results/w7_3_dynamic_double_wall` |
| 22 | `cw7_regge_collins_and_tower` | `cargo run --release -p sim-search --features accel-accelerate --example cw7_regge_collins_and_tower` | `results/w7_4_regge_collins_and_tower` |
| 23 | `cw8_d6_fopt` | `cargo run --release -p sim-search --features accel-accelerate --example cw8_d6_fopt` | `results/w8_3_d6_fopt` |
| 24 | `cw8_d6_fopt_diag` | `cargo run --release -p sim-search --features accel-accelerate --example cw8_d6_fopt_diag` | `results/w8_3_d6_fopt (diagnostics)` |
| 25 | `cw8_mps_o5_probe` | `cargo run --release -p sim-search --features accel-accelerate --example cw8_mps_o5_probe` | `results/w8_4_mps_o5_probe` |
| 26 | `cw8_singlet_rge` | `cargo run --release -p sim-search --features accel-accelerate --example cw8_singlet_rge` | `results/w8_1_singlet_rge` |
| 27 | `cw8_sm_bsm_scan` | `cargo run --release -p sim-search --features accel-accelerate --example cw8_sm_bsm_scan` | `results/w8_2_sm_bsm_scan` |
| 28 | `cw9_radion_and_acoustic` | `cargo run --release -p sim-search --features accel-accelerate --example cw9_radion_and_acoustic` | `results/w9_1_radion_and_acoustic` |
| 29 | `g1_metric_summary` | `cargo run --release -p sim-geom --example g1_metric_summary` | `results/g1_metric` |
| 30 | `v05_sparse_benchmark` | `cargo run --release -p sim-search --features accel-accelerate --example v05_sparse_benchmark` | `— (stdout only)` |

Some examples also refresh VTU/PVD exports under `results/vtu/`; those are runtime outputs of the same commands.

## C-1 / C-1W long stage specifications

The C-1/C-1W lines are run through the `sim-cli` spec runner. Build it with Accelerate first:

```bash
cargo build --release -p sim-cli --features sim-search/accel-accelerate
```

| Family | Specifications | Stored output | Command pattern |
| :--- | :--- | :--- | :--- |
| C-1 wide window | `experiments/c1_wide_window_v1.toml` | `results/c1_wide_window_v1/` | `./target/release/sim-cli run --spec experiments/c1_wide_window_v1.toml --out-dir results/c1_wide_window_v1 --stage all` |
| C-1 lambda scan | `experiments/archive/c1_phase14a/c1_lambda_{040,060,080,100,120,150}.toml` | `results/lambda_scan/lam_*` | `./target/release/sim-cli run --spec <spec> --out-dir <output> --stage all` |
| C-1W finite-size scan | `experiments/archive/c1_phase14a/c1w_fs_*.toml` | `results/fs_scan/c1w_fs_*/` | `./target/release/sim-cli run --spec <spec> --out-dir <output> --stage all` |
| C-1W m0 scan | `experiments/archive/c1_phase14a/c1w_m0z_*.toml` | `results/m0_scan/c1w_m0z_*/` | `./target/release/sim-cli run --spec <spec> --out-dir <output> --stage all` |
| C-1W Pisot control | `experiments/archive/c1_phase14a/c1w_pisot_w0phi.toml` | `results/fs_scan/c1w_pisot_w0phi/` | `./target/release/sim-cli run --spec experiments/archive/c1_phase14a/c1w_pisot_w0phi.toml --out-dir results/fs_scan/c1w_pisot_w0phi --stage all` |

C-1W finite-size caveat: canonical C-1 and the B-6 stochastic window satisfy `m_gamma < 1e-12`; three large-cavity points (`c1w_fs_050_r900` = `2.745359e-12`, `c1w_fs_060_r900` = `3.362643e-12`, `c1w_fs_080_r820` = `1.056932e-12`) exceed the strict gate and are retained as finite-size FP64 conditioning-floor diagnostics, not G5 passes.

## Verification commands

```bash
cargo test --release --workspace
cargo test --release --workspace -- --ignored
bash scripts/check_lean_anchors.sh
bash scripts/check_zone_a_zero_dep.sh --full
python3 scripts/check_book_numbers.py
bash scripts/build_book.sh --strict
bash scripts/build_book.sh --strict --en
```

Expected public checkpoints for `sim-v0.9.3`: release tests `373 passed / 9 ignored`, ignored tests `9 passed`, Lean `11 modules / 45 anchors`, six gates `6/6`, and book number/parity checks green. The authoritative result files are the stored files under `results/`; see [`results/README.md`](../results/README.md) for backend provenance and caveats.
