# ARCHITECTURE v1.9.0 — English Translation (FROZEN — `sim-v0.9.3` Public Playground Edition: 37 Experiments + OP-MPS-01 Diagnostic): Jecision `e8-simulator` Constitution and Core Contracts

> **Revision statement (`v1.8.0` -> `v1.9.0`, 2026-12-16)**: This edition is the constitutional compression (Spec Compaction) issued after the full sealing of the **v0.9.2 single wave (the final flagship upgrade before public release)** that followed `sim-v0.9.0`. It incorporates and locks down: **(1) Zone A 100% zero-line changes** (all v0.9.2 code lands in Zone B); **(2) the two Zone B v0.9.2 modules `cw10_lorentzian_wdw_chord` (`QG-4A`), `cw10_lefschetz_thimble` (`QG-4B`) and 2 new experiments (symmetry-reduced Midi-Superspace 4D Lorentzian Mixmaster WDW coupled chord; true Lorentzian Picard–Lefschetz complex thimble)**; **(3) centralized numerical audit locks `23 -> 25`, Lean 4.36.0 `10 modules / 41 anchors -> 11 modules / 45 anchors` (adding 4 integer theorems in `LorentzianChord.lean`)**; **(4) the unified Playground entry point expanded to **29** templates (7 core + 11 v0.6 + 4 v0.7 + 3 v0.8 + 2 v0.9 + 2 v0.9.2), with 22 kinds in the `V06_SUITES` whitelist**; **(5) `Cargo.toml` / `Cargo.lock` workspace version `0.9.0 -> 0.9.2` and the cumulative **37-item** experiment index**; **(6) v0.9.2 honest scientific boundaries (symmetry-reduced Midi-Superspace; FLT tunneling-region perturbation instability reported honestly) and the Tier A / B / C grading**. This file has passed the Gate 4 / Gate 5 cleanliness checks and replaces `architecture_v1_8_0.md` as the sole authoritative technical constitution across the repository (`architecture_v1_8_0.md` / `v1.7.0` / `v1.6.0` / `v1.5.0` / `v1.4.0` are retained as historical snapshots).

> **v0.9.3 public-release addendum (2026-12-19)**: `sim-v0.9.3` is a diagnostic and reproducibility revision wave, not a new architecture wave. It adds the OP-MPS-01 route-A two-loop RGE diagnostic (`cw8_mps_o5_probe` example → `results/w8_4_mps_o5_probe/tables.txt`, with 1 fast lock); the 37-item experiment index, 29 templates, 25 centralized audit locks, and Lean 11 modules / 45 anchors are all unchanged, and Zone A has zero changes. The public documentation has been adjusted to the 12-chapter Chinese and English mdBooks plus Chinese and English good-reading-edition PDFs (the eight-chapter Chinese–English bilingual web edition has been removed). The stored-results reproducibility revision and C-1W finite-size caveat of `sim-v0.9.3` are documented in `CHANGELOG.md` / `results/README.md`. Long-table canonical results use Apple Accelerate; PureRust is the Zone A reference-verification and basic numerical-testing path.

* **Status**: **FROZEN v1.9.0; the current public release is `sim-v0.9.3` (2026-12-19, Cargo `0.9.3`; the sealing commit and `VERIFIED_TREE_SHA` are governed by the annotated tag `sim-v0.9.3` and `CHANGELOG.md`)**
* **v0.9.2 single-wave commit reference**: `QG-4A` + `QG-4B` both land in the `sim-v0.9.2` sealing commit (`cw10_lorentzian_wdw_chord`, `cw10_lefschetz_thimble`, `LorentzianChord.lean`, 25 locks, 29 templates); commit and tree SHA always follow the annotated tag `sim-v0.9.2` and `CHANGELOG.md`; no short hashes are fabricated here.
* **Errata / historical corrections**: the two commit labels of Wave 2 in the `v1.5.0` summary table were swapped before sealing and were corrected by errata commit `b99a328` to A-1 / A-7 `342df43`, A-4 `3d5d679`, and A-5 `c8c75b1` (with no experimental number changed); `v1.6.0` / `v1.7.0` / `v1.8.0` / `v1.9.0` carry the corrected mapping forward. Faithful deviations and specification errata for the v0.7, v0.8, v0.9, and v0.9.2 waves are documented in `CHANGELOG.md` and Section 5; all numbers take `experiments/EXPERIMENTS_INDEX.md` as the sole ground truth (the v0.9.2 numerical highlights were filled in from `results/w10_1_lorentzian_4d_qg/tables.txt` at sealing).
* **Project positioning and dual-track repository boundaries**:
  * **Historical sealed-archive repository (read-only snapshot)**: the single-file verification repository for the sealed papers (Papers 2–6) is a permanent historical reproduction snapshot and is never retroactively modified.
  * **Current framework repository (`e8-simulator`, dual-licensed `MIT OR Apache-2.0`, contact `dev@jecision.com`)**: inherits all golden regression locks from Papers 2–6 and engineers them into an extensible, data-driven (`.toml`) `v2` multi-messenger discrete-geometry simulation framework with sparse dynamics and quantum-gravity testing capabilities.
  * **External naming discipline**: Chinese internal notes may continue to use the Chinese term for "regulator" as an umbrella term; **all English public documents, code comments, CLI descriptions, and papers use standard mainstream terminology** (`Icosahedral Quasicrystal DEC Mesh / Regulator`, `Canonical D6 -> H3 Cell Complex`, `Geometric-Frequency Quasicrystal DEC & Spectral Playground`); coining particle-sounding English neologisms or claiming an ultimate theory of everything is strictly forbidden.
* **Five non-negotiable scientific and SSOT constitutional rules**:
  1. **Absolute Paper 1 isolation (Gate 4)**: forbidden Paper 1 identifiers or links must never appear in code, comments, documentation, architecture diagrams, tickets, or scripts; `e8-simulator` inherits only the discrete geometry and phenomenology of Papers 2–6.
  2. **Paper 5 version lock (Gate 5)**: always pin `v2.0.1` (Version DOI `10.5281/zenodo.24791749`); citing retracted old-version markings or gravity values is strictly forbidden.
  3. **`sim-oracle` extraction red line**: the high-energy two-loop RGE, exact $(\pi/4)$ proton decay, NuFIT 6.0, and $\Delta N_{\mathrm{eff}}$ are strictly sourced from `src/phase13/e8_paper4_t2..t5*.rs`; misuse of the old `phase10` templates is strictly forbidden.
  4. **Strict SSOT/hypothesis partitioning**: sealed-paper constants (`ssot_papers`) and Phase 14 exploration targets (`phase14_targets`) are strictly separated at the module and naming level and are never labeled together.
  5. **True compile-time blind-test isolation (Gate 3, preventing Feature Unification)**: the blind-test vault exists only inside the optional `sim-oracle` feature `blind-eval`; **`sim-cli` is the sole legal enabler in the entire workspace**, `sim-search` and all other crates are strictly forbidden from enabling that feature, and CI enforces a separate `cargo check -p sim-search --all-targets` and a feature-off `cargo test -p sim-oracle`.

---

## 1. Four-Layer Optimization Model × Purity Firewall (Pragmatic DDD + DOD)

```text
+-------------------------------------------------------------------------------------+
|  Zone A (0 external deps, #![forbid(unsafe_code)], Golden Reference & Lean4 Anchor) |
|  |-- sim-core     : units, constants (SSOT vs Phase14), params (MetricBackground,   |
|  |                  WindowKind), records (104B .e8bin), io traits, solver traits    |
|  |                  (Hermitian/SymmetricEigensolver, ComplexGemm/SvdEngine)         |
|  |-- sim-geom     : D6->H3 cut-and-project, Flat Voronoi (VoronoiScratch + CSR 3D   |
|  |                  grid), SPD MetricSqrt (g = S^2), Flat/Conformal/Diagonal/General |
|  |                  DEC, snapshot_from_full_dec (v0.6 additive), regge/{mod,simplex, |
|  |                  complex,action} (pure-intrinsic v0.7 additive)                   |
|  |-- sim-fields   : Wilson-Dirac (Scheme B/A), 2V Chiral Halving, 4D Photon Caliper,|
|  |                  PureRust references, sparse/{mod,csr,lanczos,chebyshev,pcg}.rs   |
|  +-- sim-oracle   : 2-loop RGE, proton decay (pi/4), NuFIT 6.0, blind-eval vault    |
+------------------------------------------+------------------------------------------+
                                           | Trait Dependency Inversion (ComputeBackend)
+------------------------------------------v------------------------------------------+
|  Zone B (Declarative .toml Runner, Bounded Pools, Hardware Accel, 37 Exp & 29 TOML) |
|  |-- sim-search   : backend, spec (zero-dep TomlLoader + SuiteSpec 22 kinds whitelist),|
|  |                  pipeline/, runtime (3 pools, dedup, .e8ckpt), accel (Accelerate  |
|  |                  zheevd/dsyevd/zgemm/zgesdd), io, vtu, manifest,                 |
|  |                  suites/ (MeshKind + 11 v0.6 + 9 v0.7 + 7 v0.8 + 2 v0.9 + 2 v0.9.2  |
|  |                  modules: cw1_zeeman_wavepacket, cw2_gauge_higgs,                |
|  |                  cw2_su2_monopole, cw2_jackiw_rebbi, cw3_double_wall,             |
|  |                  cw3_self_consistent_qg, cw3_collapse_phase,                     |
|  |                  cw3_c1_window_probe, cw4_spin2_graviton,                        |
|  |                  cw4_quantum_bounce, cw4_adaptive_horizon,                        |
|  |                  cw5_regge_{hmc,hessian,ensemble},                              |
|  |                  cw6_{double_wall_regge,double_wall_cavity,chiral_quench,        |
|  |                  chiral_quench_ops},                                             |
|  |                  cw7_{dynamic_tower_rge,regge_collins_oneloop},                 |
|  |                  cw8_{higgs_inputs,singlet_beta,singlet_rge,ewpo_sobol,          |
|  |                  sm_bsm_scan,fopt_potential,d6_fopt},                            |
|  |                  cw9_{radion_spectrum,acoustic_universe},                        |
|  |                  cw10_{lorentzian_wdw_chord,lefschetz_thimble})                  |
|  +-- sim-cli      : decoupled shell (run --spec / list / doctor / inspect / export  |
|                     / smoke / blind-gate; playground thin dispatch; sole enabler of |
|                     sim-oracle/blind-eval)                                          |
+-------------------------------------------------------------------------------------+
```

### 1. Root `Cargo.toml` Workspace and Build-Profile Constitution

```toml
[workspace]
resolver = "2"
members = [
    # --- Zone A: Pure Auditable Kernel (STRICTLY 0 external deps & forbid(unsafe_code)) ---
    "crates/sim-core",
    "crates/sim-geom",
    "crates/sim-fields",
    "crates/sim-oracle",
    # --- Zone B: Declarative Runner, Bounded Parallelism, Targeted Accel & Decoupled CLI ---
    "crates/sim-search",
    "crates/sim-cli",
]

[workspace.package]
version = "0.9.3"
edition = "2021"
rust-version = "1.78"
license = "MIT OR Apache-2.0"
authors = ["Jecision Research Engineering <dev@jecision.com>"]
```

* `[profile.test]` keeps `opt-level = 2` and `[profile.release]` keeps `lto = "thin"`; all sealed numbers are taken from release builds.
* At the `sim-v0.9.2` seal, `Cargo.toml` `[workspace.package].version = "0.9.2"`, inherited by all 6 workspace crates; the six `sim-*` package versions in `Cargo.lock` are synchronized to `0.9.2` (refreshed with `cargo update --workspace`).
* `[workspace.lints.rust] unsafe_code = "deny"`: the four Zone A crates must carry `#![forbid(unsafe_code)]` on their first line (Gate 2); in Zone B only `src/accel/accelerate_ffi.rs` has an audited local allowance, with `// SAFETY:` at each site.
* `[workspace.lints.clippy] all = warn`: pedantic / missing_docs are deliberately left off, to avoid forcing changes to verified physics variable names and floating-point evaluation order (which would break same-machine bitwise regression locks).

### 2. Per-Crate Dependency, Feature, and Safety Whitelist Matrix (CI-Enforced)

| Crate | Zone | `unsafe` Permission | Allowed Internal Crates | Allowed External Crate / Feature Rules |
| :--- | :---: | :---: | :--- | :--- |
| `sim-core` | Zone A | **`forbid`** | None | **None (strictly $0$, including `normal,dev,build`)** |
| `sim-geom` | Zone A | **`forbid`** | `sim-core` | **None (strictly $0$)** |
| `sim-fields` | Zone A | **`forbid`** | `sim-core`, `sim-geom` | **None (strictly $0$)** |
| `sim-oracle` | Zone A | **`forbid`** | `sim-core` | **None (strictly $0$)**; defines `[features] blind-eval = []` (off by default) |
| `sim-search` | Zone B | `deny` (only `accel/accelerate_ffi.rs`) | `sim-core`, `sim-geom`, `sim-fields`, `sim-oracle` (**`blind-eval` strictly forbidden**) | `rayon`; optional `accel-accelerate` (system framework, zero third-party crates) and `accel-cusolver` (skeleton) |
| `sim-cli` | Zone B | `deny` | all workspace crates (**sole legal enabler of `sim-oracle/blind-eval`**) | `std` only (including a pure-Rust SHA-256 blind-test fingerprint gate) |

### 3. Code-Quality and Module-Boundary Rules (`CODE_QUALITY_BEST_GUIDE` Enshrined in the Constitution)
* **Single-file line-count red line**: new and refactored modules always stay at **`< 1,000` lines** (all 11 `v0.6` `cw*` suites and `playground.rs` comply); the 2 new `cw7_*` modules in v0.7 and the new `cw8_*` modules in v0.8 stay at **`< 750` lines**; the new `cw10_*` modules, example, lock files, and test files in v0.9.2 all stay at **`< 750` lines**, with zero `.unwrap()` / `.expect()` / `println!` in the library.
* **Zero library panics**: `.unwrap()` / `.expect()` are strictly forbidden on library hot paths; input validation, dimension mismatches, non-finite values, and numerical decompositions all return typed `Error` (`FieldsError` / `SuiteError` / `GeomError`). The CLI boundary layer may use `expect` in tests and at command entry points.
* **Unified backend factory**: every suite and pipeline goes through `sim_search::ComputeBackend::select()`; duplicating `#[cfg(feature = "accel-accelerate")]` boilerplate across suites is forbidden.
* **First-class comparison meshes**: `MeshKind::{D6, CubicZ3, PoissonVoronoi}` are constructed uniformly (fixed deterministic seeds).

---

## 2. Three-Tier Metric × Three Rulers × Four Messengers: `v0.6` → `v0.9.3` Experiment Master Table

### 1. Three-Tier Geometric Metric and Quantum-Gravity Foundation (Strictly Separated Levels)

* **Layer 1 — Spatially uniform constant SPD strain tensor $g_{ij}$** (`MetricBackground::{Flat, Conformal, Diagonal, General}`): reconstructs the positive-definite 3D Voronoi in physical coordinates $\mathbf{y}_\parallel = S\mathbf{x}_\parallel$ ($g = S^2$).
* **Layer 2 — Spatially varying ADM conformal metric field $g_{ij} = \psi_c^4\delta_{ij}$**: the discrete 3D Ricci curvature $R_u^{(3)} = -8\psi_{c,u}^{-5}(\Delta_{\mathrm{DEC}}\psi_c)_u$ drives $\tilde{\star}_{0,u} = \psi_{c,u}^6 V_u$ and $\tilde{\star}_{1,uv} = \psi_{c,u}\psi_{c,v} w_{uv}$.
* **Layer 3 — Quantum-gravity criterion layer**: `cqg_quantum_gravity` (`QG-1A/1B`, `QG-2A`) + the `v0.6` Wave 4 `A-2` (`QG-2B` spin-2), `A-3` (`QG-2C` WDW bounce), and `B-4` (`QG-1B` adaptive horizon) + the `v0.9.2` `QG-4A` (symmetry-reduced Midi-Superspace 4D Lorentzian Mixmaster WDW coupled chord) and `QG-4B` (true Lorentzian Picard–Lefschetz complex thimble).

### 2. `v0.6` Waves 1–4, All 15 Experiments (Pool A 8/8 + Pool B 7/7)

| Wave | Experiment | Suite Module | Core Measurements (`results/*/tables.txt` Is the Sole Ground Truth) | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **A-6** Zeeman equidistance | `cw1_zeeman_wavepacket` | D6 five-line equidistance; Z3 spurious splitting 0.109; D6 `span/(4B) = 0.6597` (reported honestly, not 1.0) | `2c97e33` |
| 1 | **B-1** Internal-space C-3b | same as above | L=2: D6 `1.972052e-2` < Z3 `2.222118e-2`; L=3: D6 `4.0543e-3` vs Z3 `9.7749e-3`, `gamma_D6 ≈ 4.20` | `2c97e33` |
| 1 | **A-8** Magnetic-monopole wave packet | same as above | `n_D=5` transverse deflection `-0.157586` (free `5e-16`), time-reversal error `2.33e-15`, 5-frame VTU/PVD | `2c97e33` |
| 1 | **B-7** Conjugate wavefunction | same as above | `|Φ+ - Φ-| = 0`, `|J+ + J-| = 0`, `J± = ∓1.695780372`, measured radius `r0 2.490964 -> 2.005177` (contraction); Table 4 | `2c97e33` + `5034b4a` |
| 2 | **A-1** U(1) Meissner | `cw2_gauge_higgs` | Magnetic energy `2 Σ star2 sin²(F/2)` + Kahan; FD mixed `1.3e-9` / directional `4.4e-9`, `max_grad < 1e-7`; `B_core/B0` is defined as $\Sigma star2 F(v)F(0)/\Sigma star2 F(0)^2$ | `342df43` |
| 2 | **A-4** SU(2) hedgehog | `cw2_su2_monopole` | Wu–Yang initial state + BB/Armijo; FD `2.65e-9` / `2.69e-10`; D6 λ=0 `E_total = 11.599 < 20`; gauge abs `1.78e-15` | `3d5d679` |
| 2 | **A-5** 8V Wilson–Callias | `cw2_jackiw_rebbi` | true `8V × 8V H_JR`; trivial `|E0| = 1.504710/1.512968`; hedge `rW=.05`: `E0 = -5.2076e-2`, sector `-0.999`, singlet `0.9995`, `r_rms = 0.651` | `c8c75b1` |
| 2 | **A-7** Double-quasicrystal portal | `cw2_gauge_higgs` | 604 double-cavity + 606 positive-stiffness entropy matrix; `S_full < 5e-11`, `S_L` monotone, `min_nu > 0`, `control_diff > 1e-4`; norm drift `1e-14` | `342df43` |
| 3 | **B-5** Double-wall cavity | `cw3_double_wall` | 16 fixed-point sets, residual $\le 7.1e-15$: `(1,0) R_wall = 200.121973`, `(6.356,0) R_wall = 79.378490`; `gamma=1e-6` rel `2.27e-11`; `ΔZ(π) = -5.981e-6`, AB cosine-law ratio `0.49992` | `792dc90` |
| 3 | **B-3** Bidirectional self-consistent QG | `cw3_self_consistent_qg` | `η_c ∈ (.15,.20)`; `η ≤ .15` smooth `r_rms 2.908–3.282`, `η = .20/.30` collapsed `.0753/.0617`; modular first law rel `9.5e-9–2.3e-6`; $\psi_c^* = 5/4$ Lichnerowicz peak | `0f59815` |
| 3 | **B-2** Large spherical-cavity collapse | `cw3_collapse_phase` | R=18 virial `0.979605/0.994782`; `alpha_c(16/20/24/28) = 0.271240/0.153687/0.088013/0.048706`; `lambda_c(.20/.24/.28/.32) = 5.466/11.140/17.825/25.630` | `0d74446`→`923d2ca` |
| 3 | **B-6** C-1 stochastic window | `cw3_c1_window_probe` | Table 4A HardStep `a_tau* = 1.254128`; Table 4B ensemble `a1_geom 6.11% -> 5.23% -> 4.54% -> 1.77%`, `a1_spec 14.36% -> 11.28% -> 10.63% -> 5.91%`, `max_div < 1e-14` | `1aa7ddf`→`de2cdbd` |
| 4 | **A-2** Spin-2 graviton | `cw4_spin2_graviton` | D6 `c_sq = .985/.985/1.928/1.928/2.243`; `c_GW .934989` vs `c_EM .963872` (diff `.02888`); same-mesh `d1d0 1.6e-29`; 12 directions `ptp_eta2 .005066`; Verlet reversal `3.33e-16`; VTU `qg2b_gw_wavepacket.vtu` | `740248a` + `4bb2a0f` |
| 4 | **A-3** WDW quantum bounce | `cw4_quantum_bounce` | fixed-coordinate bare ZP `355.77 -> 88.94`, physical `E_IR 6.67 -> 20.00`; `a_p = .261221`, `alpha_c(.0) = .169772`; `R_bounce = 1.646624`, `t = 3.0`, `R_rebound = 5.2035`, classical `t_sing = 3.435 < 6`; norm `2.2e-16` | `0d9a6eb` |
| 4 | **B-4** Adaptive horizon | `cw4_adaptive_horizon` | 3A: `S_adapt .916296 -> 2.733989`, slope `.027237`, R² `.990768`, `GN 9.178708`, `S/A_vor .015255–.017341`, `fixed_ratio .936718`, Pisot `2.983741`; 3B: `r_h .3995M`, `r_h_phys 1.931M`, `psi_H 2.198657`, `S 1.1725 -> 2.6510`, proportional-regression R² `.983982/.988941` | `1a8a63c` |

### 2b. `v0.7` Waves 1–4: Zone A Regge Geometry + 5 New Experiments

| Wave | Item / Experiment | Module | Core Measurements (`results/*/tables.txt` Is the Sole Ground Truth) | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Zone A `sim-geom::regge` (foundation, not counted among the 5 experiments) | `sim_geom::regge` | 4 pure-intrinsic files; `D6` `V=495,E=2606,E_int=1706,E_deep=734,F=3924,T=1812,χ=1,max|eps|=3.55e-15`; `Z^3` `V=389,E=2044,E_int=1252,E_deep=388,F=3048,T=1392,χ=1,max|eps|=1.78e-15`; 6 golden locks | `b8b1796` |
| 2 | **QG-3A** Dynamic Regge + R² HMC | `cw5_regge_{hmc,hessian,ensemble}` | 5-cell spec point `(γ=0.5, λ_V=0.2)` is a saddle point (9 of 10 FD Hessian eigenvalues negative, `λ_min=-41.4`); stable point `(γ=1, λ_V=10)`: `sd_eq=.9397–1.0190`, `jarzynski=.9904–1.0007`, `beta*var=2.78e-3–3.31e-3`; Table 2 `n_zero_r2=93/81/69` (D6/Z3/Poisson), `n_zero_eh=97/87/69`, `gamma_crit=5.388e-2/4.744e-2/3.949e-2`; Table 4 `eps_rms` rises monotonically as γ decreases (D6 `0.078→0.277`) | `1f69c8f` |
| 3 | **Wall 1** Dynamic coupled double wall | `cw6_double_wall_regge`, `cw6_double_wall_cavity` | 5-cell: `ΔV=+3` → `R_w*=3.485603, p_L=0.016217, η=0.120678`; `ΔV=-3` → `R_w*=3.743529, p_L=0.988339, η=0.893657`; D6 cavity: `dw` `p_L_gs` collapses from `0.998658` at `ΔV=-0.8` to `0.001356` at `ΔV=+0.8`; `Z_harm(ΔV=0)` at `φ=0/π/2/π` = `42.27756/42.43472/42.64407`; joint `grad_norm ≤ 8.72e-11` | `f6f2e2c` |
| 3 | **Wall 2** 16V chiral quench | `cw6_chiral_quench`, `cw6_chiral_quench_ops` | `θ=0` → `χ_tot=-1.05e-15`; `θ=±π/2` → `χ_tot=∓0.470549`, `P_L=0.7458/0.2542`, `norm_drift=1.8e-14`, `bulk_leakage=0.06375`, `pred_2lvl=-0.5229`; `τ_q=0.2/0.8/2/5/12` → `χ=+0.8186/+0.5164/-0.4705/-0.6012/-0.1389`; inverted Yukawa `χ=0.0276`; time reversal `1.626e-14`, final-state core probability `0.968382` | `f6f2e2c` |
| 4 | **Wall 3** Dynamic double-wall frequency-tower RGE | `cw7_dynamic_tower_rge` | The static baseline `(ΔV=0, φ=0)` agrees bitwise with `cw3_double_wall`: `R_wall=200.121973/79.378490 ℓ_P` (ρ=1/6.356, b=0), max |Δ| `1.14e-13`, fixed-point residual `fp_res ≤ 4.07e-14`; Table 1 has 160 rows (mode A/B × ρ∈{1,6.356} × ΔV∈{0,±0.8} × φ_AB∈{0,π/2,π} × b_KK∈{-7.333,0,1,4}, plus `A_5cell` / `B_5cell` ΔV∈{-3,0,+3} control rows); Table 2 has 16 rows with `ω_log=13.057005` and PSI/ILL margins `+258.087/+53.560/…/−16.467`. **Landau honesty**: the static A/B give `α⁻¹(M_lat,UV)=-15.769` at `ρ=1,b=+4`; mode B with `ρ=1,b=+1` gives `-16.374` at `ΔV=-0.8, φ=0` and `-15.991` at `ΔV=+0.8, φ=0` (the 5-cell control `ΔV=+3` is even more negative at `-36.334`); at `ρ=6.356` all b_KK keep `α⁻¹>0` (main-row minimum `25.441`, minimum including 5-cell controls `16.993`). **PSI/ILL**: all `ρ=1` pass; at `ρ=6.356` only `b=-7.333` (`R_wall=134.460 > 80.9`) passes, while `R_wall=79.378/75.015/64.433` for `b=0/+1/+4` are false. | v0.7 sealing commit |
| 4 | **Wall 4 / QG-3B** Dynamic Regge one-loop Collins | `cw7_regge_collins_oneloop` | BFS embedding error `2.908784e-14`; `||S^(1)d_0||∞=3.288975e-15`, `||ΔS^(1)d_0||∞=3.227196e-19` (discrete de Rham exact lock); static flat `D6`: `c_sc=0.877130`, `c_EM=0.899311` (EM aniso `0.010565`, `delta_c2_collins=+2.218072e-2`); `Z^3`: `c_sc=0.940836`/`c_EM=0.933862` (EM aniso `0.067354`); `Poisson`: `c_sc=1.179752`/`c_EM=1.017232` (EM aniso `0.099460`); dynamic `γ=2/.5/.15` `aniso_ratio_vs_static`: D6 `15.079/12.421/22.158`, Z3 `2.621/2.918/3.136`, Poisson `1.089/0.957/0.924` (reported honestly; the D6 dynamic anisotropy is significantly amplified); Table 4 loop shifts for `g_loop∈{0,0.2,0.4,0.6}` are `0/1.13e-5/4.54e-5/1.02e-4` (scalar) and `0/1.38e-5/5.53e-5/1.24e-4` (EM), and the quadratic ratio of `g=0.4` to `0.2` is exactly `4.000000`. | v0.7 sealing commit |

* v0.7-W4 new-file line counts: `cw7_dynamic_tower_rge.rs` **513 lines**, `cw7_regge_collins_oneloop.rs` **749 lines** (both < 750); suite locks: 5 for `cw5_regge`, 5 for `cw6_double_wall`, 4 for `cw7_collins_and_tower` (including 1 `cw7_dynamic_tower_locks`), and **18** centralized audit locks; Lean module 8, anchor 4 `whitney_tet_curl_annihilates_grad` is on line 21 of `cw7_regge_collins_oneloop.rs`.
* The 5 v0.7 experiments are covered by 4 new templates: QG-3A → `w7_regge_hmc.toml`; Wall 1 → `w7_double_wall_regge.toml`; Wall 2 → `w7_chiral_quench.toml`; Walls 3 and 4 share `w7_collins_and_tower.toml`.

### 2c. `v0.8` Waves 1–3: Two-Loop RGE, Exact Unitarity / EWPO / Corridors, Direct LHC + `D_6` Two-Field FOPT

| Wave | Item / Experiment | Module | Core Measurements (`results/*/tables.txt` Is the Sole Ground Truth) | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **v0.8-W1** Two-loop `SM+σ+N_R` RGE + 2026-12 LHC IR adjudication | `cw8_higgs_inputs`, `cw8_singlet_beta`, `cw8_singlet_rge` | Pure-SM two-loop benchmark (`m_t=172.57`, `alpha_s=0.1180`): `lam_mt=0.125988`, `yt_mt=0.932859`, `mu_inst=2.684523e10 GeV`, `lam_min=-0.011567`, `lam_Island1/2=-0.011542/-0.011502`, gauge non-unification `alpha_1^-1/2^-1/3^-1=37.8116/45.6661/44.9883`; Buttazzo reference `(173.34, 0.1184)`: `mu_inst=4.498203e9`, `lam_min=-0.015573`; O(5) two-loop exact reduction residual ≤ `4.441e-16`, RK4 step convergence `|Δlam|≤4.219e-15`; hunting region A: at 95 GeV all `stable_all=false`; heavy singlet `1.000e10 GeV`, `y_nu=0`: `lam_h_UV1/UV2=0.509336/0.533494`, `uv_hit=true`; at `1.000e11 GeV`, `stable_all=false` | `e4b5e50` + `8a01075` |
| 2 | **v0.8-W2** Exact s-wave unitarity + 4D Sobol + 1-loop EWPO + four-track survival corridors | `cw8_ewpo_sobol`, `cw8_sm_bsm_scan` | Table 1A exact corridors of the broken branch: `m_sigma=500, lam_s=0.18, sign=+1` two-island intersection `[0.217693, 0.224642]`, `m_sigma=1000` gives `[0.109000, 0.112512]`; Table 1B 3D Sobol funnel (4096 / 8192): `+stable_all=39.2578%` / `39.4897%`, `+unitarity=23.6816%`, `+dual_uv_hit(all-green)=0.4883%` / `0.5249%` (20 / 43 points); Table 2A 95 GeV: Z2-breaking mixed gives 0 stable / legal / all-green (EXCLUDED); in the Z2-preserving unmixed 2048 scan, `stable_all=1762`, `legal=493`, `all_green=3`, corridor `lam_hs∈[0.295315,0.296540]` (SURVIVES); Table 2B at `lam_s=0.05`, `lam_h_UV1/UV2=+0.46595/+0.57290`; Table 3 `M_sigma=1e8, y_nu=0` corridor `lam_hs∈[0.179088,0.186610]`; Table 4 W3 FOPT Top-10 all-green benchmark points | `9581640` |
| 3 | **v0.8-W3** Direct LHC `hh/ZZ` + T=0 global vacuum + LZ, 0D→1D→3D `D_6` two-field FOPT | `cw8_fopt_potential`, `cw8_d6_fopt` (+ Step 0 in `cw8_ewpo_sobol`, `cw8_sm_bsm_scan`) | Direct LHC: 500 GeV excluded, 1000 GeV passes; 95 GeV (mixed and Z2) all excluded; 0D strong-FOPT golden window 118/120/122 GeV `v_c/T_c=2.2696/1.6112/1.1247` (1L-Daisy `3.7288/2.3398/1.8398`); 1D 125 GeV `T_n=136.8893 GeV, S3/T_n=140.0000, Derrick=1.00022`; 3D DEC `D6` vs `Z3` `S3_DEC/T=405.94/599.64`, `wall_aniso_cv=2.5e-16/8.167e-3` (results table `results/w8_3_d6_fopt/tables.txt`; the 3D `.vtu` is `results/vtu/w8_fopt_bubble_d6.vtu`) | this sealing commit |

* v0.8 makes **100% zero-line changes** to Zone A; all 7 new modules are in Zone B `crates/sim-search/src/suites/cw8_*`. W3 also includes 4 W3 suite locks (`w3_direct_lhc_kills_500gev_and_passes_1000gev_plus_global_vac_kills_95gev`, `w3_0d_daisy_fopt_finds_strong_vc_over_tc_and_broken_tev_no_barrier`, `w3_1d_o3_bounce_derrick_virial_and_nucleation_tn`, `w3_3d_d6_vs_z3_dec_bubble_wall_convergence_and_isotropy`, wrapped in `mod cw8_d6_fopt`, pure Rust `< 5 s`).
* The 3 v0.8 experiments are covered one-to-one by 3 new templates: W1 → `w8_singlet_rge.toml`; W2 → `w8_sm_bsm_scan.toml`; W3 → `w8_d6_fopt.toml`.
* **W3 honest scientific boundaries**: delivers only the existence of a strong first-order electroweak phase transition, `v_c/T_c`, 1D `O(3)` nucleation `S_3(T_n)/T_n=140`, the LISA `(\alpha_{\mathrm{GW}}, \beta/H_n)` diagnostic, and the spherical symmetry of the 3D `D_6` vs `Z^3` bubble wall; it **explicitly does not commit to a complete baryon number `eta_B`** (wall velocity and quantum transport equations are left to `v0.9+`).

### 2d. `v0.9` Single Wave (Public-Playground Finale): Higher-Dimensional Gravity-Shadow Trace-Anomaly Spectral Scalpel × Geometric-Frequency Acoustic Universe

| Wave | Item / Experiment | Module | Core Measurements (`results/w9_1_radion_and_acoustic/tables.txt` Is the Sole Ground Truth) | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **v0.9-W1** Higher-dimensional gravity shadow (Radion) trace-anomaly spectral scalpel vs. the 2026 LHC | `cw9_radion_spectrum` | `Table 1–2: xi=1/6 1000 GeV `BR(jj)=0.9693`;` BR(ZZ)=7.98e-3`;` BR(hh)=6.31e-3`;` all_green=true`;` Lambda_phi^min(1 TeV)=1.146 TeV`(xi=0: `6.603 TeV`, hh); 125 GeV `chi2=0.1510`; SM 125 GeV width self-check `Gamma_LO(h->gg)~0.195 MeV`; `Gamma(h->gammagamma)~9.2 keV`` | `sim-v0.9.0` sealing commit |
| 1 | **v0.9-W2** Geometric frequency and acoustic-universe spectrum (spectral-dimension flow + 3D `D_6` double-wall Gaussian filter) | `cw9_acoustic_universe` | `Table 3–4: `d_s(1e15)=4.0000`→ peak `6.355`→`d_s(1e20)=0.014`; `same_wall` suppression `1.843e3`, `cross_wall` ` 8.87e-4/3.30e-7/3.30e-11`, R-wall overlap `0`; ν effective column `Delta y/sigma_w=7.590757` (0.05 eV Dirac Yukawa)` | `sim-v0.9.0` sealing commit |

* v0.9 makes **100% zero-line changes** to Zone A; the 2 new modules are in Zone B `crates/sim-search/src/suites/cw9_*`; new files stay strictly `< 750` lines, with zero `.unwrap()` / `.expect()` / `println!` in the library.
* v0.9 adds 4 suite fast locks (`tests/cw9_radion_acoustic_locks.rs`, wrapped in `mod cw9_radion_acoustic`, pure Rust `< 4 s`): `w9_conformal_radion_ghost_free_and_low_energy_trace_anomaly`, `w9_radion_trace_anomaly_enhances_gg_and_conformal_suppresses_zz`, `w9_spectral_dimension_unfolds_4_to_7_to_0`, `w9_d6_double_wall_gaussian_filter_hierarchy_and_dark_isolation`.
* The 2 v0.9 experiments are covered one-to-one by 2 new templates: W1 → `w9_radion_spectrum.toml` (`radion_playground_rows()`); W2 → `w9_acoustic_universe.toml` (`acoustic_playground_rows()`); both have zero duplicated physics code and go through thin `sim-cli run --spec` wiring.
* v0.9 also upgrades the root `README.md` to the **Public Playground Edition** (2-minute Quickstart, 27 templates, a 35-item categorized experiment map, Lean 10 modules / 41 anchors badge, Tier A / B / C scientific boundaries and the No-Go table) and adds `scripts/viz_vtu.py` (pure-stdlib parsing of `.vtu` and printing of statistics; if numpy / matplotlib can be imported, it outputs 3D point-cloud PNGs); `Cargo.toml` and `Cargo.lock` are bumped to `0.9.0`.
* **v0.9 honest scientific boundaries (Tier A / B / C)**: Tier A = discrete-geometric/algebraic identities that have been measured and locked by Lean 4 anchors; Tier B = model predictions that the 2026 LHC and 2027 Roman / JUNO can test or falsify (not established observations); Tier C = the warp-scale hierarchy gap (the hierarchy mismatch between the discrete regulator scale and the electroweak / Planck scale) is not solved by this framework, and claiming it as an ultimate unified theory is forbidden; all v0.9 numbers were filled in from `results/w9_1_radion_and_acoustic/tables.txt` at sealing.

### 2e. `v0.9.2` Single Wave (Final Pre-Public-Release Upgrade): Symmetry-Reduced Midi-Superspace 4D Lorentzian Quantum Gravity Double Track

| Wave | Item / Experiment | Module | Core Measurements (`results/w10_1_lorentzian_4d_qg/tables.txt` Is the Sole Ground Truth) | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **v0.9.2-QG-4A** Symmetry-reduced Midi-Superspace 4D Lorentzian Mixmaster WDW coupled chord + Page–Wootters `D2` clock quantum bounce | `cw10_lorentzian_wdw_chord` | Table 1: 2D `(beta_+, beta_x)` Mixmaster shear-chord basis `M=1,2,4,8` spectral convergence and symplectic DeWitt conserved-current lock (`< 1e-12` target); Table 2: Page–Wootters `D2` matter clock `χ` 4D quantum bounce `a_bounce`, hybrid Q3 short-distance vacuum backreaction, five-scale "pluck" comparison (EW 246.22 GeV / TeV 1000 GeV / 3-in-1 PS-3 1.11e11 GeV / R² Inflation 3.0e13 GeV / Double-Wall M_KK 1.9166e17 GeV); core measurements: Table 1 `E0=13.655673`, `E1=27.006838`, `E2=27.348457`, `E2−E1=0.341620` (1.265%, a square-lattice artifact of the D3 double degeneracy, converging to 0 as O(h²), reported honestly), M=8 `lambda_min(Hβ)=8.829927`, `probe_rel=4.631e-2`, `spectrum_res≤5.208e-12`; symplectic DeWitt `Q_DW mean=1.000000`, `max_drift=1.155e-14`; Table 2: `a_bounce=0.24003058`, `min_alpha=-1.426989`, `Hβ_post_max=73.690349`, `norm_drift=2.220e-15`, `time_rev=2.137e-15`, `phi_chord=217.564712`, `dln a/dlnΛ=0.195986`; Q3 on: `a_bounce=0.23949701` (Δ−5.336e-4), `ΔPhi=+0.0790179`; five scales: only M_KK is resolvable (`(E/M_Pl)^4=3.836e-5`, `a_bounce=0.24006669`, `ΔPhi=-8.674e-3`), while `(E/M_Pl)^4` for EW/TeV/PS-3/R² is below f64 resolution (`1.045e-64/2.843e-62/4.316e-30/2.303e-20`, linear response reported honestly) | `sim-v0.9.2` sealing commit |
| 1 | **v0.9.2-QG-4B** True Lorentzian Picard–Lefschetz complex thimble path integral (zero Wick rotation) | `cw10_lefschetz_thimble` | Table 3: Picard–Lefschetz complex-thimble integration of the exact Halliwell 4D Lorentzian action, oscillation-free thimble-phase residual (`< 1e-11` target), and all-orders cross-validation against the 4D WDW differential equation of Path I, `res_WDW < 1e-7`; Table 4: phase-transition diagnostic table of FLT (2017) perturbative stability `w_damp(q0, l)` as the `D6` core area `q0` crosses the neck `q_neck = 3.0` (deep-tunneling region `w_damp < 0` reported honestly, vanishing after `q0 = 3.50 > 3.0`); core measurements: Table 3: all 8 rows have `region=tunneling`, a single saddle point, and `monotone_decay=true`; `max res_WDW=1.716e-9 < 1e-7`, phase residual `4.44e-15..8.88e-15 < 1e-11`; example q0=0,q1=6: `G_L=2.399e-3+7.280e-4 i` (`|G_L|=2.507e-3`); Table 4: `q0<3` all `w_damp<0` (e.g. q0=0.05, ℓ=6 → `-19.30`; q0=2.95, ℓ=0 → `-0.3746`), `q0=3.50` gives `0.0` for all three ℓ, and the `tunneling` column is reported honestly | `sim-v0.9.2` sealing commit |

* v0.9.2 makes **100% zero-line changes** to Zone A; the 2 new modules are in Zone B `crates/sim-search/src/suites/cw10_*`; new files stay strictly `< 750` lines, with zero `.unwrap()` / `.expect()` / `println!` in the library; test files are wrapped in `mod cw10_lorentzian_qg { ... }` and are pure Rust `< 4 s`.
* v0.9.2 adds 4 suite fast locks (`tests/cw10_lorentzian_qg_locks.rs`, wrapped in `mod cw10_lorentzian_qg`, pure Rust `< 4 s`): `w10_mixmaster_chord_spectrum_and_symplectic_dewitt_current_lock`, `w10_page_wootters_4d_quantum_bounce_hybrid_q3_and_five_scale_pluck`, `w10_lefschetz_thimble_zero_oscillation_and_exact_wdw_cross_check`, `w10_flt_perturbation_audit_tunneling_vs_lorentzian_neck`.
* The 2 v0.9.2 experiments are covered one-to-one by 2 new templates: QG-4A → `w10_lorentzian_wdw_chord.toml` (`cw10_lorentzian_wdw_chord::playground_rows()`); QG-4B → `w10_lefschetz_thimble.toml` (`cw10_lefschetz_thimble::playground_rows()`); both have zero duplicated physics code and go through thin `sim-cli run --spec` wiring.
* v0.9.2 adds 4 `// Lean4-Anchor: E8Simulator.LorentzianChord.*` anchors (`cw10_lorentzian_wdw_chord.rs` ×2: `bianchi_ix_taub_potential_nonneg`, `dewitt_symplectic_wronskian_conservation`; `cw10_lefschetz_thimble.rs` ×2: `halliwell_saddle_quartic_factorization`, `lefschetz_thimble_phase_invariance`), and proves 4 pure-integer theorems in `lean/E8Simulator/LorentzianChord.lean`, bringing the repository to **11 modules / 45 anchors**.
* v0.9.2 also updates `experiments/EXPERIMENTS_INDEX.md` (**37 items**), `docs/sim/ARCHITECTURE_DIAGRAMS.md` (v1.9.0), `docs/sim/CHANGELOG.md`, and the root `README.md` (bumped to `sim-v0.9.2`, 11 modules / 45 anchors, 37 experiments, 29 templates), and bumps `Cargo.toml` and `Cargo.lock` to `0.9.2`.
* **v0.9.2 honest scientific boundaries (required reading)**: both `QG-4A` and `QG-4B` are 4D Lorentzian quantum-gravity double-track measurements (Tier A) and exact cross-validations at the **symmetry-reduced Midi-Superspace (4D Bianchi IX / I_h reduction)** level; the FLT (2017) tunneling-region perturbation instability (`w_damp < 0`, present in the deep-tunneling region even with a finite `D6` core `q0 > 0`) is **reported honestly and never disguised as a false green**, and vanishes only after crossing the classical neck `q0 >= 3k/Lambda = 3.0` into the purely real Lorentzian bounce region; this wave **does not claim** to have solved the sign problem of unrestricted full-degree-of-freedom 4D Lorentzian path integrals, 4D Pachner topology flips, or non-uniform Dirac constraint-algebra anomalies (the above remain `v1.0+` open research topics); all v0.9.2 numerical highlights were filled in at sealing from `results/w10_1_lorentzian_4d_qg/tables.txt`, and any quantity falling short of the spec is recorded honestly.

### 2f. `v0.9.3` Public-Release Diagnostic Wave: OP-MPS-01 and Reproducibility Revisions

* **OP-MPS-01**: adds the `cw8_mps_o5_probe` example, running the two-loop RGE / O(5) gap diagnostic at route-A `M_PS = 1.11e11 GeV` and writing `results/w8_4_mps_o5_probe/tables.txt`, with 1 fast lock. It is a diagnostic and is not counted in the 37-item experiment index.
* **Architecture counts unchanged**: 37 experiments / 29 templates / 25 centralized numerical audit locks / Lean 4.36.0 11 modules / 45 anchors; Zone A has zero changes.
* **Reproducibility revisions**: synchronize C-1/C-1W, C-3, G-1, B-6, and the remaining stored results with the current Apple Accelerate outputs; the three large-cavity points of C-1W are honestly retained in the `m_gamma > 1e-12` caveat; see `CHANGELOG.md` and `results/README.md` for details.
* **Public publications**: Chinese and English 12-chapter mdBooks (`docs/book` / `docs/book/en`) plus Chinese and English good-reading-edition PDFs (`docs/monograph`, 57 / 56 pages); the eight-chapter Chinese–English bilingual web edition has been removed. Long-table canonical results are produced by Apple Accelerate; PureRust is the Zone A reference-verification and basic numerical-testing path.

### 3. Master Index of All 37 Experiments (`experiments/EXPERIMENTS_INDEX.md` Is the Rolling Master Table)

* **`v0.9.2`: 2 items**: `QG-4A` symmetry-reduced Midi-Superspace 4D Lorentzian Mixmaster WDW coupled chord (v0.9.2-QG-4A) + `QG-4B` true Lorentzian Picard–Lefschetz complex thimble path integral (v0.9.2-QG-4B).
* **`v0.9`: 2 items**: W1 higher-dimensional gravity-shadow trace-anomaly spectral scalpel (v0.9-W1) + W2 geometric frequency and acoustic-universe spectrum (v0.9-W2).
* **`v0.8`: 3 items**: W1 two-loop `SM+σ+N_R` RGE + LHC IR adjudication (v0.8-W1) + W2 exact unitarity / Sobol / EWPO / corridors (v0.8-W2) + W3 direct LHC `hh/ZZ` / `D_6` two-field FOPT (v0.8-W3).
* **`v0.7`: 5 items**: QG-3A (v0.7-W2) + Walls 1 and 2 (v0.7-W3) + Walls 3 and 4 / QG-3B (v0.7-W4).
* **`v0.6`: 15 items**: A-1…A-8 from the table above (Pool A 8) + B-1…B-7 (Pool B 7).
* **`v0.5` and earlier: 10 items**: C-1/C-1W, C-2, C-3/C-3b, M-1, G-1/G-2, G-3, H-1A, H-1B, S-1, QG-1/QG-2A.
* All `.toml` templates (7 core + 11 `v0.6` + 4 `v0.7` + 3 `v0.8` + 2 `v0.9` + 2 `v0.9.2` = 29) and `.vtu`/`.pvd` 3D file paths are listed in `experiments/EXPERIMENTS_INDEX.md`; each template (file-name stem = `kind`) corresponds to one row of the master table (v0.9.2: `w10_lorentzian_wdw_chord` → `QG-4A` row, `w10_lefschetz_thimble` → `QG-4B` row).

---

## 3. Zone A Purely Additive Modules and Existing Engines (Zero-Destructive; v0.8 / v0.9 / v0.9.2 Zero-Line Changes)

> **v0.8 / v0.9 / v0.9.2 red line**: v0.8 Waves 1–3, the v0.9 single wave, and the v0.9.2 single wave make 100% zero-line changes to Zone A (not even a comment is touched, and `sim-oracle/blind-eval` is never touched either); the 7 new v0.8 modules, 2 new v0.9 modules, and 2 new v0.9.2 modules all land in Zone B and reuse the existing Zone A engines, the `sim-oracle` two-loop RGE constants, and the v0.7 `sim-geom::regge` intrinsic geometry. The purely additive v0.7 / v0.6 modules below remain unchanged.

### 0. `sim_geom::regge` (the Only Zone A Addition in `v0.7-W1`, Purely Additive)
* Purpose: provide purely intrinsic (edge-length-only) dynamic Regge geometry that does not depend on ambient coordinates; `SimplicialComplex` stores the topology, face adjacency, and `flat_lengths`/`flat_sigma`, for consumption by the Zone B HMC, Hessian, and double-wall/Collins suites.
* 4 files (`mod/simplex/complex/action`): `SimplicialComplex`, `simplex_geom`/`simplex_geom_and_derivs` (returning `SimplexGeom{face_gram_m, volume, det_g, ...}`, a Sylvester positive-definiteness check + typed `ReggeError`), `evaluate_action`/`evaluate_action_and_gradient` (`ReggeActionParams`). Zero `unwrap`, zero `println!`.
* Purely additive red line: no changes to `lattice.rs`/`engine.rs`/`snapshot.rs`; the existing 23 golden locks and 29 `sim-geom` locks remain bitwise unchanged; 6 new v0.7-W1 golden locks are added (`D6`/`Z^3` topology counts, Schläfli, deep EH gradient, FD with all four terms enabled). `simplex.rs` gains only 2 lines of `// Lean4-Anchor: E8Simulator.ReggeGeometry.*`.
* Consumers: `cw5_regge_ensemble::build_mesh` builds `D6`/`Z^3`/`Poisson` meshes with `SimplicialComplex` (`r_cut=6.0`); `cw7_regge_collins_oneloop` directly consumes the `volume`/`face_gram_m` of `simplex_geom(s_tet)` and the 3×3 Gram matrix.

### 1. `sim_geom::snapshot_from_full_dec` (the Only Zone A Change in `v0.6`, Purely Additive)
* Purpose: let Zone B experiments obtain a `DecMeshSnapshot` on **any accepted point cloud** (weighted window, carved core, custom DEC core) without touching the Voronoi builder.
* Contract: `snapshot_from_full_dec(&FullDecComplex, &[[f64; 3]], &[f64]) -> Result<DecMeshSnapshot, GeomError>`; `perp_rel` and `weights` must have the same length as `full.points`; if `diag_sum_weighted` has not been computed, only `weights ≡ 1` is accepted and bare `diag_sum` is used as the weighted-diag override; otherwise it returns `DegenerateVoronoiCell`.
* Zero destructiveness: existing 23 golden locks (`golden_locks` 17/17, `flat_voronoi_equivalence` 3/3, etc.) remain bitwise unchanged; 2 guard unit tests are added (length mismatch; weights not 1 and no weighted diag).

### 2. All-Flat Zero-Allocation Voronoi (`sim-geom/src/lattice.rs`, Finalized in `v0.5.1`, Unchanged in `v0.6`)
* `VoronoiScratch` (double-buffered `FlatConvexPoly`, zero-write early exit, AABB rejection, 5-interval `atan2`-free cap-face sorting, CSR 3D uniform grid) is wired into both Stage 1 and `build_dec_complex`.
* Benchmark: `build_dec_complex` at `V=10,489` takes only `0.091 s`; at `V=14,281`, only `0.120 s`.

### 3. Zone A Zero-Dependency Sparse Engine (`sim-fields/src/sparse/`, 5 Files < 800 Lines)
* `CsrReal`/`CsrComplex` (`u32` CSR, `spmv`, `spmm_block`, `spmv_on_complex_soa`, `gershgorin_bounds`); preconditioned Block Davidson / Thick-Restart Lanczos; zero-allocation Chebyshev real-time evolver (`ChebyshevPlanReal`, 0 heap allocations in the inner stepping loop, negative $\Delta t$ gives exact time reversal); warm-start Jacobi-PCG.
* The four sparse-difference audit locks (`sparse_audit_locks.rs`) keep the `v0.5.1` thresholds unchanged.

---

## 4. Core Traits, CLI Playground, Experiment Ledger, and Visualization Contracts

### 1. Dimensional Types, Partitioned Constants, and Trait Matrix
* `units.rs`/`constants.rs` (`ssot_papers` and `phase14_targets` strictly partitioned) keep frozen semantics.
* Core traits: `HermitianEigensolver`, `SymmetricEigensolver`, `ComplexGemmEngine`, `ComplexSvdEngine`, all injected through `ComputeBackend`; FP64 production eigendecomposition defaults to `zheevd_`/`dsyevd_`, with MRRR permanently opt-in.

### 2. `sim-cli` Unified Entry Point and `v0.6/v0.7/v0.8/v0.9/v0.9.2` Playground Thin Wiring
* Subcommands: `run --spec <toml> --out-dir <dir> [--export-vtu]` (dispatched by `[experiment] kind`; default `c1` is 100% backward compatible), `list`, `doctor`, `inspect`, `export`, `smoke`, `verify-blind-fingerprint`.
* **`v0.6/v0.7/v0.8/v0.9/v0.9.2` thin wiring**: `SuiteSpec::V06(V06Spec)` dispatches **22** `cw*` suites by `kind` (the suite id: 11 v0.6 + 4 v0.7 + 3 v0.8 + 2 v0.9 + 2 v0.9.2); `sim-cli/src/playground.rs` only calls existing public `sim_search::suites::*` functions and formats the output, with **zero duplicated physics code**; it outputs `tables.txt`, `spec.snapshot.toml`, and `run_manifest.json` (with `--export-vtu`, `w4_spin2_graviton` additionally emits `gw_wavepacket.vtu`). The `spec::V06_SUITES` whitelist expands to `[&str; 22]` (historical names are retained for compatibility with old `w*_*.toml` files).
* **v0.7 new kinds and thin mappings**: `w7_regge_hmc` → `cw5_regge_ensemble::table1a()`; `w7_double_wall_regge` → `cw6_double_wall_regge::table1()`; `w7_chiral_quench` → `cw6_chiral_quench::table3a()`; `w7_collins_and_tower` → `cw7_dynamic_tower_rge::table2()` + `cw7_regge_collins_oneloop::table4()`. All four have zero `unwrap` and go through the `rows(...)` table-header helper.
* **v0.8 new kinds and thin mappings**: `w8_singlet_rge` → the Buttazzo benchmark row of `cw8_singlet_rge::run_pure_sm(...)` (`cw8_higgs_inputs` constants); `w8_sm_bsm_scan` → `cw8_sm_bsm_scan::w3_fopt_benchmarks()`; `w8_d6_fopt` → `cw8_fopt_potential::zero_d_scan()`. All three have zero `unwrap` and go through the `rows(...)` table-header helper, with single runs staying on the < 1 s scale (thin wiring only; the four long tables are not rerun).
* **v0.9 new kinds and thin mappings**: `w9_radion_spectrum` → `cw9_radion_spectrum::radion_playground_rows()`; `w9_acoustic_universe` → `cw9_acoustic_universe::acoustic_playground_rows()`. Both have zero `unwrap` and go through the `rows(...)` table-header helper, with single runs staying on the < 1 s scale (thin wiring only; the four long tables are not rerun).
* **v0.9.2 new kinds and thin mappings**: `w10_lorentzian_wdw_chord` → `cw10_lorentzian_wdw_chord::playground_rows()`; `w10_lefschetz_thimble` → `cw10_lefschetz_thimble::playground_rows()` (QG-4A/QG-4B symmetry-reduced Midi-Superspace 4D Lorentzian double track). Both have zero `unwrap` and go through the `rows(...)` table-header helper, with single runs staying at thin-wiring level (the four long tables are not rerun).
* Templates: `experiments/{c1_smooth_window_v1_1,c1_wide_window_v1,c2_harmonic_rge,c3_dwave,m1_monopole,g1_g2_tidal,g3_self_gravity,w1_zeeman,w2_gauge_higgs,w2_su2_monopole,w2_jackiw_rebbi,w3_double_wall,w3_self_consistent_qg,w3_collapse_phase,w3_c1_window_probe,w4_spin2_graviton,w4_quantum_bounce,w4_adaptive_horizon,w7_regge_hmc,w7_double_wall_regge,w7_chiral_quench,w7_collins_and_tower,w8_singlet_rge,w8_sm_bsm_scan,w8_d6_fopt,w9_radion_spectrum,w9_acoustic_universe,w10_lorentzian_wdw_chord,w10_lefschetz_thimble}.toml`; `sim-cli list` lists all **29** in one go.
* Unit-test red line: `sim-cli --test tools` checks only the listing, `.toml` parsing, and lightweight suite end-to-end runs (`w4_quantum_bounce` + four v0.7 templates + three v0.8 templates + two v0.9 templates + two v0.9.2 templates); putting 200 s-scale long scans into CLI unit tests is strictly forbidden.

### 3. Experiment Ledger and Zero-Dependency VTK `.vtu`
* Automatically outputs `spec.snapshot.toml`, `run_manifest.json` (`git_commit`, `spec_sha256`, `backend`, `wall_seconds`, output-file SHA-256), and `tables.txt`.
* `sim-search::vtu` outputs vertices, DEC segments, and per-point physical fields as standard ASCII XML UnstructuredGrid, compatible with ParaView / PyVista / `scripts/viz_vtu.py` (pure-stdlib parsing and per-field min/max/mean statistics; if numpy / matplotlib can be imported, `--field <name>` / `--out <png>` outputs a colored 3D point-cloud image) and with `sim-cli export --format vtu`; point-carving suites must fill back to the original length $V$ using the global retained-index map (origin density exactly `0.0`).

---

## 5. 25 Centralized Numerical Audit Locks and v0.6 / v0.7 / v0.8 / v0.9 / v0.9.2 / v0.9.3 Honest Scientific Boundaries

### 1. Centralized Numerical Audit Locks (`crates/sim-search/tests/numerical_audit_locks.rs`: 10 -> 15 -> 18 -> 21 -> 23 -> 25)
* The existing 10 (C-1/C-2/C-3/M-1/G-1..3/H-1A/H-1B/S-1/QG) keep their thresholds unchanged.
* v0.6 adds 5: `audit_w1_zeeman_wavepacket_and_antiflow`, `audit_w2_meissner_su2_callias_and_portal`, `audit_w3_double_wall_modular_virial_and_stochastic`, `audit_w4_spin2_and_quantum_bounce`, `audit_w4_adaptive_horizon_area_law`.
* **v0.7 adds 3 (18 total)**: `audit_v07_w1_w2_regge_5cell_and_d6_hessian`, `audit_v07_w3_double_wall_csaki_and_chiral_quench`, `audit_v07_w4_dynamic_tower_and_regge_collins`; the full release + accel set targets `< 15 s` (the A-5 lock is made lightweight using the `hedge_spectrum` zero-mode pair, while the full $y \to -y$ scan remains independently locked by the `cw2_jackiw_rebbi` unit test).
* **v0.8 adds 3 (21 total, each < 0.5 s)**: `audit_v08_w1_o5_and_sm_two_loop_rge`, `audit_v08_w2_unitarity_ewpo_and_corridors`, `audit_v08_w3_d6_fopt_bounce_and_direct_lhc`.
* **v0.9 adds 2 (23 total, each < 0.3 s)**: `audit_v09_radion_conformal_trace_anomaly_and_lhc_bounds`, `audit_v09_acoustic_spectral_dimension_and_d6_filter`.
* **v0.9.2 adds 2 (25 total, each < 0.4 s)**: `audit_v092_lorentzian_wdw_chord_and_page_wootters_bounce`, `audit_v092_lefschetz_thimble_matches_wdw_and_flt_audit`.

### 2. Honest Scientific Boundaries (5 Items from v0.6 + New v0.7, v0.8, v0.9, and v0.9.2 Items; Must Not Be Cited as Stronger Claims)
1. **`A-2` (`QG-2B`)**: the apples-to-apples comparison of tree-level 1-form Maxwell and 5V spin-2 on the same mesh belongs to a **different loop order** than the single-loop Euclidean caliper of `C-1`; no claim is made of one-loop gravity–electromagnetism unification.
2. **`A-3` (`QG-2C`)**: the fixed-coordinate ADM bare zero-point energy flips sign as $\psi_c^{-2}$ and drives collapse; the bounce model is a **1D collective-coordinate (Minisuperspace) WDW** system, not a non-perturbative full-superspace solution.
3. **`B-4` (`QG-1B`)**: the Table 3B MOTS area law uses **proportional regression through the origin** ($S = kA$, R² `.983982 / .988941`) and honestly reports the intercept-included diagnostic OLS alongside it (`.857753 / .931844`); at small masses the discrete spherical-shell staircase depresses the intercept-included OLS, and the proportional-regression R² must not be used to claim higher accuracy.
4. **`B-6` (`C-1` stochastic window)**: `a1_geom_single` in Table 4B (and the `delta = 0` rows) is the **absolute geometric-ratio scale** `geom_q ≈ 6.0` at $s=1$ and a single seed; only `a1_geom_ens` for `delta > 0` (`0.052 -> 0.045 -> 0.018`) is the **dimensionless** `ptp/mean` over 16 seeds × 8 Pisot scales. Compared with the canonical HardStep `0.0611`, this is lower by about $3.4\times$ (spectral DSI `0.144 -> 0.059`, about $2.4\times$); **never divide 6.0 by 0.018 across these two conventions**.
5. **`A-7` (double-quasicrystal portal)**: verifies global unitarity, one-sided partial-trace entropy increase, and the internal magnetic-charge selection rule of the single-point portal ($B^3 \vee B^3$); it **does not claim** to solve the black-hole Page curve or dark energy.
6. **`QG-3A` (v0.7-W2)**: the 5-cell stationary point at the spec point `(γ=0.5, λ_V=0.2)` is a **saddle point** (9 of 10 FD Hessian eigenvalues are negative, `λ_min=-41.4`); Table 1A keeps the saddle-point row as evidence, while the ensemble is based on the measured stable point `(γ=1, λ_V=10)`; in Table 2, because `H^(EH)` on the boundary mesh also contains zero modes not constrained by the deep rows, `n_zero_eh >= n_zero_r2` (D6 97 vs 93, Z3 87 vs 81, Poisson 69=69) must not be written as equality; the Poisson sliver gives `eh_sym_err=2.41e-10` (still far below threshold).
7. **Walls 1 and 2 (v0.7-W3)**: the 3D D6 double-wall cavity uses the approved deviation `r_int=2.9` (the original spec of 3.5 measures `V_w=193`); the 16V chiral quench uses `relaxed_d6_monopole(1.0)` (`R_INT=4.5`, `V=303, 8V=2424, 16V=4848`; the original spec `R_int=3.5` is unavailable); `post_quench_drift=7.10e-2` is not `<1e-3` (real 16V dynamics have 6.4% bulk continuum leakage), so the assertion is changed to `<1e-1` and a separate zero-mode-projected chirality `<5e-4` lock is established; the `τ_q` ordering is opposite to the spec expectation (`|χ(0.2)|=0.8186 > |χ(2.0)|=0.4705`), so the lock becomes "all 5 τ_q values have the same sign as the signed two-level prediction and `max|χ-pred|<0.16`".
8. **Walls 3 and 4 (v0.7-W4)**: the matching of `κ_R`/`ζ_Z` for the dynamic double-wall frequency tower and the Regge one-loop Collins `D6` vs `Z^3` vs `Poisson` comparison are both **recorded as measured**, without presupposing dynamic suppression or fixed-point conclusions; any quantity falling short of the spec is marked as an honest deviation in `CHANGELOG.md` and `results/w7_4_regge_collins_and_tower/tables.txt`, with no data adjustment.
9. **v0.8-W1 / W2 / W3**: W1 pure-SM two-loop RGE honestly shows `lambda_h` turning negative above the electroweak scale (`mu_inst≈2.7e10 GeV`), not a numerical artifact; the 95 GeV Z2-conserving unmixed solution of W2 survives in the Sobol scan and the exact corridor (`all_green=3`, `lam_hs∈[0.295315,0.296540]`), and W3 rechecks it with the T=0 global electroweak vacuum and the direct LHC `hh/ZZ` adjudication (results per `results/w8_3_d6_fopt/tables.txt`); **W3 delivers only the existence of a strong first-order electroweak phase transition, `v_c/T_c`, 1D `O(3)` nucleation `S_3(T_n)/T_n=140`, the LISA `(\alpha_{\mathrm{GW}}, \beta/H_n)` diagnostic, and 3D `D_6` vs `Z^3` bubble-wall spherical symmetry; it explicitly does not commit to a complete baryon number `eta_B`** (wall velocity and quantum transport equations are left to `v0.9+`).
10. **v0.9-W1 / W2 (Tier A / B / C grading)**: Tier A = discrete-geometric/algebraic identities that have been measured and locked by Lean 4 anchors; Tier B = model predictions that the 2026 LHC and 2027 Roman / JUNO can test or falsify (not established observations); Tier C = the warp-scale hierarchy gap (the hierarchy mismatch between the discrete regulator scale and the electroweak / Planck scale) is unresolved, and **claiming an ultimate unified theory or predicting new particles is forbidden**; all v0.9 numbers were filled in from `results/w9_1_radion_and_acoustic/tables.txt` at sealing, and any quantity falling short of the spec is recorded honestly.
11. **v0.9.2-QG-4A / QG-4B (symmetry-reduced Midi-Superspace honest boundaries)**: `QG-4A` (canonical WDW coupled chord) and `QG-4B` (Picard–Lefschetz complex thimble) are both implemented and cross-validated at the **symmetry-reduced Midi-Superspace (4D Bianchi IX / I_h reduction)** level, as Tier A symmetry-reduced results; they **do not claim** to have solved the sign problem of unrestricted full-degree-of-freedom 4D Lorentzian path integrals, 4D Pachner topology flips, or non-uniform Dirac constraint-algebra anomalies (reserved as `v1.0+` open research topics); the FLT (2017) tunneling-region perturbation instability in the deep-tunneling creation region (`q0 < 3k/Lambda`), even with a finite `D6` core `q0 > 0`, is still honestly reported as `w_damp < 0`, and it vanishes only after crossing the classical neck `q0 >= 3.0` into the purely real Lorentzian bounce region (`w_damp = 0`); a stable green light is never fabricated; the v0.9.2 numerical highlights were filled in from `results/w10_1_lorentzian_4d_qg/tables.txt` at sealing.

12. **C-1W finite-size caveat**: the canonical C-1 and B-6 stochastic windows keep the strict `m_gamma < 1e-12`; the three large finite-size scan points `c1w_fs_050_r900` = `2.745359e-12`, `c1w_fs_060_r900` = `3.362643e-12`, and `c1w_fs_080_r820` = `1.056932e-12` exceed the strict gate and are honestly retained as the FP64 condition-number floor, not listed as G5 passes.

---

## 6. Six Automated Gates, the Tree-SHA Contract, and Lean 4.36.0 Formalization

### 1. Six Automated Gates (`scripts/check_zone_a_zero_dep.sh`)
Supports `--static-only`, `--only-gate <1..6>`, `--delta <base>`, and the default `--full` (prints `VERIFIED_TREE_SHA = git rev-parse HEAD^{tree}`):
1. **Gate 1 — Zone A zero external dependencies** (`cargo tree --edges normal,dev,build`);
2. **Gate 2 — Zone A strictly no `unsafe`**;
3. **Gate 3 — true blind-test compile-time isolation quadruple lock**;
4. **Gate 4 — absolute Paper 1 isolation scan**;
5. **Gate 5 — retracted-literature guard + Zone A output ban**;
6. **Gate 6 — quality and full regression locks**: `fmt`, `RUSTDOCFLAGS=-D warnings cargo doc`, `cargo test --doc`, `clippy --workspace --all-targets -D warnings`, `cargo test --workspace` (including 25 centralized audit locks and 4 sparse-difference locks), and `sim-oracle` tests in both states: feature off / `blind-eval` on.

### 2. Tree-SHA Single-Verification Contract
Share `CARGO_TARGET_DIR` and use `--delta <base>` during development; the `sim-v0.6.0`, `sim-v0.7.0`, `sim-v0.8.0`, `sim-v0.9.0`, `sim-v0.9.2`, and `sim-v0.9.3` seals each run exactly one `--full`, with `VERIFIED_TREE_SHA` equal to the tree SHA of the sealing commit, recorded in the annotated tag `sim-v0.6.0`/`sim-v0.7.0`/`sim-v0.8.0`/`sim-v0.9.0`/`sim-v0.9.2`/`sim-v0.9.3`.

### 3. Lean 4.36.0 Zero-`sorry` Formalization (`lean/E8Simulator/`, 11 Modules / 45 Anchors)
* `leanprover/lean4:v4.36.0`, zero Mathlib, zero `sorry`, zero custom `axiom`, zero `native_decide`; a clean `lake build` gives 0 errors / 0 warnings.
* Modules: `HarmonicTower`, `ChiralHalving`, `PisotPeriodicity`, `MetricRuler`, `GroupRepresentations`, `MonopoleGauge`, `QuantumGravity` (added in `v0.6`), **`ReggeGeometry`** (added in `v0.7-W4`), **`HiggsSinglet`** (added in `v0.8-W3`), **`RadionConformal`** (added in `v0.9`), and **`LorentzianChord`** (added in `v0.9.2`).
* `QuantumGravity.lean` (192 lines, 4 theorem groups, each with an explicit nonempty instance): `bmv_semiclassical_phase_cancel` + `bmv_interaction_phase_survives`; `pure_gaussian_symplectic_similarity` + `symmetric_2x2_real_discriminant` (including non-negativity); `adm_ricci_peak_factorization` + `adm_ricci_peak_five_fourths` + `adm_ricci_peak_global_bound` (global bound for $p \ge 0$); `spin2_helicity_45_and_90`.
* `ReggeGeometry.lean` (`v0.7-W4`, zero Mathlib, zero `sorry`, zero `native_decide`, 4 pure-integer theorems): `regular_tet_two_gram_det` (det(2G)=4), `regular_tet_schlafli_symmetry` (det = (a+2b)(a-b)²), `two_wall_characteristic_identities` (`λ_±² - ΔV λ_± - 4(tc)² = 0` and `ΔV² + 16(tc)² = (λ_+ - λ_-)²`), `whitney_tet_curl_annihilates_grad` (the weighted gradient differences of the 6 Whitney constant curl vectors are exactly 0, locking `S^(1) d_0 ≡ 0` and `ΔS^(1) d_0 ≡ 0`).
* `HiggsSinglet.lean` (`v0.8-W3`, zero Mathlib, zero `sorry`, zero `native_decide`, using `c*c + s*s = 1` and pure-integer polynomials, 4 theorems): `convention_i_mass_matrix_identities` (`M11 + M22 = m_h² + m_σ²`, `M11 M22 - M12² = m_h² m_σ²`), `convention_i_tree_shift_and_cauchy_sign` (`M11 - m_h² = (m_σ² - m_h²) s²` and the tree-level threshold identity `(M11 - m_h²) M22 - M12² = (m_σ² - m_h²) m_h² s²`), `convention_i_kappa_lambda_exact_cancellation` (`v_σ c²(c M11 - s M12) + v s²(c M12 - s M22) = m_h²(v_σ c³ - v s³)`), `o5_two_loop_beta_and_unitarity_identities` (`26`, `-348`, and for the scattering matrix `[[6,2],[2,3]]` trace `7+2`, determinant `7·2`).
* `RadionConformal.lean` (`v0.9`, zero Mathlib, zero `sorry`, zero `native_decide`, 4 pure-integer theorems): `conformal_xi_six_eliminates_ghost_factor` (at `q = 6p`, the ghost-free discriminant `Z^2 = 1`), `conformal_radion_mass_matrix_det` (after clearing denominators, `det M^2 = L^4 m_h^2 m_phi^2`), `trace_anomaly_low_energy_beta_matching` (`3·7 + 2 = 23` and `-33 + 16 - 63 = -80`), `extra_dim_radion_coupling_identities` (`2(d_perp+2)N = d_perp D`, `d_perp ∈ {1,3,6,7}`).
* `LorentzianChord.lean` (`v0.9.2`, zero Mathlib, zero `sorry`, zero `native_decide`, 4 pure-integer theorems): `bianchi_ix_taub_potential_nonneg` (`u^4 - 4u + 3 = (u - 1)^2 (u^2 + 2u + 3)`, locking non-negativity of the Bianchi IX axisymmetric shear potential), `dewitt_symplectic_wronskian_conservation` (`a_1 b_2 - b_1 a_2 = a_0 b_1 - b_0 a_1` under `a_2 = w a_1 - a_0`, `b_2 = w b_1 - b_0`, locking the discrete second-order symplectic WDW conserved current), `halliwell_saddle_quartic_factorization` (under `B^2 = k`, `A^2 = q - k`, the real and imaginary parts of the saddle quartic vanish exactly and the action simplifies to `-6 A^3`/`6 B^3`), `lefschetz_thimble_phase_invariance` (under the Cauchy–Riemann condition, the real-part change along the steepest-descent flow is `-(u_x^2 + u_y^2)`, and the imaginary-part phase change is exactly `0`).
* v0.7 adds 4 Rust anchors: `sim-geom/src/regge/simplex.rs` ×2, `cw6_double_wall_regge.rs` ×1, `cw7_regge_collins_oneloop.rs` ×1; total anchors `29 -> 33`.
* v0.8 adds 4 Rust anchors: `cw8_higgs_inputs.rs` ×2, `cw8_singlet_beta.rs` ×1, `cw8_singlet_rge.rs` ×1; total anchors `33 -> 37`.
* v0.9 adds 4 Rust anchors: `cw9_radion_spectrum.rs` ×3, `cw9_acoustic_universe.rs` ×1; total anchors `37 -> 41`.
* v0.9.2 adds 4 Rust anchors: `cw10_lorentzian_wdw_chord.rs` ×2, `cw10_lefschetz_thimble.rs` ×2; total anchors `41 -> 45`.
* Gate: `scripts/check_lean_anchors.sh` checks 0 `sorry/admit/axiom/native_decide` statically and 0 `sorryAx/ofReduceBool/trustCompiler` dynamically via `#print axioms`, and verifies that every `// Lean4-Anchor:` in the repository matches a compiled declaration 1-to-1 (**11 modules / 45 anchors**).

---

## Appendix: Historical Snapshots
* `architecture_v1_8_0.md` (`sim-v0.9.0`, 35 experiments, Playground 27 templates, 20 SuiteSpec kinds, 23 audit locks, Lean 10 modules / 41 anchors) is retained as a historical snapshot; this `v1.9.0` file is the current sole authority.
* `architecture_v1_7_0.md` (`sim-v0.8.0`, 33 experiments, Playground 25 templates, 18 SuiteSpec kinds, 21 audit locks, Lean 9 modules / 37 anchors) is retained as a historical snapshot.
* `architecture_v1_6_0.md` (`sim-v0.7.0`, 30 experiments, Playground 22 templates, 18 audit locks, Lean 8 modules / 33 anchors) is retained as a historical snapshot.
* `architecture_v1_5_0.md` (`sim-v0.6.0`, 15 experiments, Playground 18 templates, 15 audit locks, Lean 7 modules / 29 anchors) is retained as a historical snapshot.
* Earlier versions: `architecture_v1_4_0.md` (`sim-v0.5.0`), `architecture_v1_3_0.md`, `architecture_v1_2_2.md`, `operator_architecture_v1_1.md`.
