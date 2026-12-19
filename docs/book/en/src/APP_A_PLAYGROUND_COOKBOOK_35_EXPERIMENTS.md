# Appendix A: A One-Click Cookbook for 37 Experiments and 29 `.toml` Templates, with a 3D `.vtu` Rendering Guide

> **Purpose of this appendix**: The twelve chapters and three supplementary chapters have already set out the simulator's physics, its unified mathematical language, the four-rung quantum ladder, and its engineering constitution. This appendix is a hands-on manual: whether you are an open-source enthusiast cloning the repository for the first time or a reviewer who wants to check a particular measured table entry by entry, the commands on this page let you reproduce all **37 experiments**, **29 Playground `.toml` templates**, **3D `.vtu` visualizations**, the six automated gates, and the Lean 4 verification. (The OP-MPS-01 diagnostic is not counted in the 37-item index; see A.3, Group 6.)

---

## A.1 Environment Requirements and the 2-Minute Quickstart

### 1. Minimum Environment Requirements
* **Rust toolchain**: `rustc 1.78+` (2021 edition; a standard `rustup` install is enough)<!-- num-ok -->; **the 4 core Zone A crates have zero external dependencies, so the entire workspace compiles and passes the full test suite without installing C, Fortran, or LAPACK!**
* **Optional hardware acceleration (macOS Apple Silicon / Intel)**: enabling `--features sim-search/accel-accelerate` uses the system-native `Accelerate` framework directly (zero third-party crates), speeding up large-scale eigendecompositions and double-wall scans by $5\text{--}20\times$.
* **Optional 3D visualization**: `python3` (the pure `stdlib` alone can print field-wide statistics for a `.vtu` file; installing `numpy` + `matplotlib` produces colored 3D point-cloud PNGs directly; or open high-resolution volume renderings and `.pvd` time animations in the free, open-source **ParaView** / **PyVista**).
* **Optional formal verification**: `leanprover/lean4:v4.36.0` (zero Mathlib; a clean compile takes only seconds)<!-- num-ok -->.

### 2. Get Started with the Playground in Three Commands

```bash
# 1. Check the local environment, hardware backend, and toolchain health
cargo run --release -p sim-cli -- doctor

# 2. List all 29 one-click .toml templates
cargo run --release -p sim-cli -- list

# 3. Pick two representative experiments and run them to get results and lab notebooks (each run < 1 second!)
cargo run --release -p sim-cli -- run --spec experiments/w9_radion_spectrum.toml --out-dir /tmp/e8_radion
cargo run --release -p sim-cli -- run --spec experiments/w8_d6_fopt.toml --out-dir /tmp/e8_fopt
```

After each `sim-cli run` finishes, the output directory (for example `/tmp/e8_radion/`) automatically contains a **complete reproducible lab-notebook packet**:
* `tables.txt`: formatted table of measured values;
* `spec.snapshot.toml`: snapshot of the full input specification used for this run;
* `run_manifest.json`: contains `git_commit`, `spec_sha256`, `backend`, `wall_seconds`, and SHA-256 fingerprints of every output file.

---

## A.2 Quick Reference for All `sim-cli` Subcommands

| Subcommand | Example syntax | Function and use cases |
| :--- | :--- | :--- |
| **`list`** | `sim-cli list` | Lists all **29** official `.toml` templates under `experiments/` and their suite categories |
| **`doctor`** | `sim-cli doctor` | Displays the workspace version (`0.9.3` <!-- num-ok -->), the active linear-algebra backend (PureRust / Accelerate), and system diagnostics |
| **`run`** | `sim-cli run --spec <toml> --out-dir <dir> [--export-vtu]` | Executes the specified template via thin dispatch on its `[experiment] kind` and writes a lab notebook; `w4_spin2_graviton` and others support `--export-vtu` |
| **`inspect`** | `sim-cli inspect <file.e8bin>` | Inspects the contents of the 104-byte binary experiment record file `.e8bin` |
| **`export`** | `sim-cli export --format vtu ...` | Exports computed fields as standard ASCII XML UnstructuredGrid (`.vtu`) for ParaView rendering |
| **`smoke`** | `sim-cli smoke` | Runs a quick end-to-end smoke test of the workspace |
| **`verify-blind-fingerprint`** | `sim-cli verify-blind-fingerprint` | **The only legitimate entry point in the entire repository for opening `sim-oracle/blind-eval`**, using pure-Rust SHA-256 to verify the 2027 blind-test vault fingerprint (see Chapter 11, §11.4.2) |

> **Playground thin dispatch vs. full reruns of long tables (a distinction that matters in practice)**:
> * `sim-cli run --spec experiments/w*.toml` goes through the **lightweight, thin dispatch** in `playground.rs` (typically `< 1 s`), which is suitable for quick exploration, interface acceptance checks, and inspecting the core representative rows;
> * To **regenerate every large table in full from scratch** (for example the 160-row dynamic double-wall full table, the 8192-point Sobol full table, or all four full tables of the Radion spectrum), call the corresponding `cargo run --release -p sim-search --example <example_name>` directly (the master table below marks each one)!

---

## A.3 Complete Operations Table for All 29 `.toml` Templates × 37 Experiments (Plus the OP-MPS-01 Diagnostic)

> This table groups experiments by physics task rather than by version wave; version milestones are collected in Chapter 12, §12.7; raw row-by-row output still lives under the corresponding directories in results/ (directory names keep the development codes), and each row's example command produces `tables.txt`.

### Group 1: Core Foundation and Mathematical Engine (10 Experiments / 7 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder / regulator | Playground `.toml` template (`experiments/`) | Full long-table command / key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **1** | **`C-1`** 4D photon caliper and Pisot lock (CH03, CH07) | L1 + Q3 | `c1_smooth_window_v1_1.toml`<br>`c1_wide_window_v1.toml` | `M_gamma < 1e-12`; $c_{\mathrm{EM}}^2(0.80) = c_{\mathrm{EM}}^2(0.80\phi) = 0.997845$ |
| **2** | **`C-2`** Double-wall 3D harmonic frequency tower and RGE (CH07) | L1 + Q3 | `c2_harmonic_rge.toml` | static `R_wall* = 200.121973 / 79.378490 l_P`, $\omega_{\log} = 13.057005$ |
| **3** | **`C-3` / `C-3b`** $3d/1f$ nuclear orbitals (CH03, CH05) | L1 + Q1 | `c3_dwave.toml` | `D6` $3d$ zero splitting at a single center (`< 1e-12`) vs. the spurious `Z^3` splitting `0.109` <!-- num-ok -->; `.vtu`: `c3.vtu` |
| **4** | **`M-1`** Dirac magnetic monopole and the $2I$ sextet (CH05) | L1 + Q1 | `m1_monopole.toml` | Dirac-string invisibility at integer magnetic charge `< 1e-13`; $n_D = 5$ `D6` sixfold multiplet `< 1e-12` vs. `Z^3` `2+4` |
| **5** | **`G-1` / `G-2`** Uniform SPD strain and weak tidal probes (CH03) | L1 + Q1 | `g1_g2_tidal.toml` | linear tidal slope error `< 1%` over $\epsilon \in [10^{-6}, 10^{-3}]$ |
| **6** | **`G-3`** Newtonian self-gravitating boson star and sparse ground state (CH06) | L1 + Q2 | `g3_self_gravity.toml` | self-gravitating star at $R_{\mathrm{int}} = 15$ ($V = 14{,}281$) and `g3.vtu` |
| **7** | **`H-1A`** Relativistic collapse and Higgs-repulsion rescue (CH06) | L2 + Q2 | *(covered by `w3_collapse_phase.toml` and unit locks)* | collapse at `r_rms < 0.2` $\to$ Higgs rescue rebound to `r_rms > 1.5` |
| **8** | **`H-1B`** 4D / 3D dual-dimension discrete Weyl and the `PS-3` UV lock (CH03, CH06) | L2 + Q2 | *(covered by `numerical_audit_locks` and the `H-1B` suite)* | 4D `2.622e-15` / 3D `5.815e-15`; $\lambda_h^{\mathrm{PS3}} \in [0.455237, 0.606983]$ |
| **9** | **`S-1`** 3D quasicrystal real-time wavepacket light cone (CH02, CH05) | L1 + Q1 | *(covered by `sparse_audit_locks` and `cs1_resonance_lightcone`)* | 128 outward steps plus 128 return steps, Chebyshev time reversal `< 1e-12`, $8\times$ isotropy advantage |
| **10** | **`QG-1` / `QG-2A`** Symplectic spectral area law and BMV gravitational entanglement (CH07, CH08) | L1 + Q3/Q4a | *(covered by `cqg_quantum_gravity` and audit locks)* | global purity `< 1e-11`; BMV $\mathcal{C}_{\mathrm{QG}} = 1.000$ vs. $\mathcal{C}_{\mathrm{SC}} \equiv 0$ |

---

### Group 2: Quantum Dynamics and Gauge Topology (15 Experiments / 11 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` (`experiments/`) | Full long-table `--example` name and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **11** | **`A-6`** Weak-field Zeeman quantum magnetometer (CH05) | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`: `D6` equal spacing of the five lines `0.002%` <!-- num-ok -->, `span/(4B) = 0.6597` |
| **12** | **`B-1`** Bulk-phase $C\text{-}3b$ ten-thousand-point test (CH05) | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`: $L=3.0$ ($V=10{,}353$) `D6` `4.0543e-3` beats `Z^3` by $22.9\sigma$ |
| **13** | **`A-8`** Magnetic-monopole 3D wavepacket scattering animation (CH05) | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`: deflection `-0.157586`, time-reversal error `2.33e-15`, 5-frame `.vtu`/`.pvd` |
| **14** | **`B-7`** Complex-conjugate time reversal ($\psi \to \psi^*$) and discrete probability-current flip (CH05) | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`: `J± = ∓1.695780372`, `r0: 2.490964 -> 2.005177` |
| **15** | **`A-1`** $U(1)$ Meissner screening and the Type-II Higgs (CH06) | Q2 | `w2_gauge_higgs.toml` | `cw2_gauge_monopole_portal`: signed projection tracks the spherical analytic solution, gauge residual $\le 4.44\times 10^{-16}$ <!-- num-ok --> |
| **16** | **`A-7`** True $604/606$ double-wall single-point portal (CH05, CH07) | Q1 + Q3 | `w2_gauge_higgs.toml` | `cw2_gauge_monopole_portal`: `S_full < 5e-11`, Dirac-string invisibility at $n_D=2$ vs. $n_D=0.5$ `> 1e-4` |
| **17** | **`A-4`** $SU(2)$ quaternionic hedgehog magnetic monopole (CH06) | Q2 | `w2_su2_monopole.toml` | `cw2_su2_monopole`: BPS `E_total = 11.599`, gauge residual `1.78e-15`, `.vtu`: `m2_hedgehog.vtu` |
| **18** | **`A-5`** True $8V$ Wilson–Callias topological zero mode (CH05) | Q1 | `w2_jackiw_rebbi.toml` | `cw2_jackiw_rebbi`: `1+3+3+1` spectrum, `E0 = -5.2076e-2`, singlet `0.9995`, chirality `-0.999` |
| **19** | **`B-5`** 3D double-wall cavity, AB flux loop, and 16 fixed points (CH05, CH07) | Q1 + Q3 | `w3_double_wall.toml` | `cw3_double_wall`: $\gamma=10^{-6}$ `2.27e-11`, AB cosine law `0.49992` |
| **20** | **`B-3`** Bidirectional varying-coefficient gravity and the modular first law (CH06, CH07) | Q2 + Q3 | `w3_self_consistent_qg.toml` | `cw3_self_consistent_qg`: $\eta_c \in (0.15, 0.20)$, $\psi_c^*=5/4$, modular first law `9.5e-9..2.3e-6` <!-- num-ok --> |
| **21** | **`B-2`** $R=18$ ten-thousand-point Virial and collapse phase diagram (CH06) | Q2 | `w3_collapse_phase.toml` | `cw3_collapse_phase`: $V=23{,}913$ Virial `0.994782`, $\alpha_c(g)$ and $\lambda_c/\psi_c^6$ |
| **22** | **`B-6`** `C-1` smooth and random window probes (CH07) | Q3 | `w3_c1_window_probe.toml` | `cw3_c1_window_probe`: deterministic No-Go vs. random ensemble lowering DSI `6.11% -> 1.77%` |
| **23** | **`A-2`** $5V$ spin-$2$ graviton and same-mesh speed-of-light lock (CH06) | Q2 | `w4_spin2_graviton.toml` | `cw4_spin2_graviton` (supports `--export-vtu`): $c_{\mathrm{GW}}^2 = 0.934989$ vs $c_{\mathrm{EM}}^2 = 0.963872$, `.vtu`: `qg2b_gw_wavepacket.vtu` |
| **24** | **`A-3`** Zero-point-energy diagnostic and WDW quantum bounce (CH08) | Q4b | `w4_quantum_bounce.toml` | `cw4_quantum_bounce`: bare zero-point energy `355.77 -> 88.94`; WDW `R_bounce = 1.646624 > a_p = 0.261221` |
| **25** | **`B-4`** Black-hole area law at adaptive Planck spacing (CH07) | Q3 | `w4_adaptive_horizon.toml` | `cw4_adaptive_horizon`: slope `0.027237` (`R^2 = 0.990768`), black-hole horizon `psi_H = 2.198657` |

---

### Group 3: Layer 3 Intrinsic Regge and the Four Century-Scale Hard Walls (5 Experiments / 4 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` (`experiments/`) | Full long-table `--example` name and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **26** | **`QG-3A`** 3D Euclidean Regge $+ R^2$ dynamical HMC (CH04, CH08) | L3 + Q4c | `w7_regge_hmc.toml` | `cw5_regge_ensemble`: 5-cell, 9-negative-mode saddle vs. stable basin `sd_eq = 0.9397..1.0190`, $3V_{\mathrm{deep}}$ zero mode |
| **27** | **Hard Wall 1** Dynamically coupled double wall and discrete Csáki (CH05, CH11) | L3 + Q1 | `w7_double_wall_regge.toml` | `cw6_dynamic_double_wall`: 5-cell `eta = 0.120678` vs `0.893657`; $D_6$ `p_L_gs: 0.998658 -> 0.001356` |
| **28** | **Hard Wall 2** True $16V$ $D_6$ double-wall chiral CP quench (CH05, CH11) | Q1 | `w7_chiral_quench.toml` | `cw6_dynamic_double_wall`: `chi_tot(±pi/2) = ∓0.470549`, time-reversal error `1.626e-14`, sign-flipped Yukawa `0.0276` |
| **29** | **Hard Wall 3** 160-row dynamic double-wall frequency-tower RGE (CH07, CH11) | Q3 | `w7_collins_and_tower.toml` | `cw7_regge_collins_and_tower`: $\rho=6.356$ crosses PSI/ILL, zero Landau poles, carves out two UV islands |
| **30** | **Hard Wall 4 / `QG-3B`** Dynamical Regge one-loop Collins (CH04, CH07) | L3 + Q3 | `w7_collins_and_tower.toml` | `cw7_regge_collins_and_tower`: de Rham `3.288975e-15 / 3.227196e-19`, quadratic scaling `4.000000` |

---

### Group 4: Route A and Route B—Higgs Singlet, Gravitational Shadow, and the Acoustic Universe (5 Experiments / 5 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` (`experiments/`) | Full long-table `--example` name and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **31** | **Two-loop $SM + \sigma + N_R$ RGE and the IR experimental constraints** (CH09) | Q3 | `w8_singlet_rge.toml` | `cw8_singlet_rge`: pure SM `mu_inst = 2.684523e10 GeV`, $O(5)$ residual $\le 4.441\times 10^{-16}$ |
| **32** | **$s$-wave unitarity, 3D Sobol, and 1-loop EWPO** (CH09) | Q3 | `w8_sm_bsm_scan.toml` | `cw8_sm_bsm_scan`: two-island all-green fraction `0.5249%`, razor corridor, $M_{\mathrm{PS}}$ critical line $m_t^{\max}(\alpha_s)$ |
| **33** | **Direct LHC $hh/ZZ$ and 3D $D_6$ electroweak bubble walls** (CH06, CH09) | Q3 $\to$ Q2 | `w8_d6_fopt.toml` | `cw8_d6_fopt`: excludes `95/500 GeV`; 1D Derrick `1.00022`; 3D $D_6$ bubble wall (multi-orbit diagnostics and `.vtu` in CH09 §9.4.3) |
| **34** | **Radion trace-anomaly spectral scalpel vs. the 2026 LHC** (CH10) | Q3 (EFT) | `w9_radion_spectrum.toml` | `cw9_radion_and_acoustic`: $\xi=1/6$ `BR(jj) = 0.969348`, $\Lambda_\phi^{\min} = 1.076686\,\mathrm{TeV}$ |
| **35** | **Spectral-dimension flow and 3D $D_6$ double-wall Gaussian filtering** (CH10) | Q1 + Q3 | `w9_acoustic_universe.toml` | `cw9_radion_and_acoustic`: $d_s: 4.000000 \to 6.321107 \to 0.013911$; `nu_eff = 7.590757`; `R_wall_pure = 0` |

---

### Group 5: 4D Lorentzian Dual-Track Quantum Gravity (2 Experiments / 2 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` (`experiments/`) | Full long-table `--example` name and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **36** | **`QG-4A`** Symmetry-reduced 4D Lorentzian Mixmaster WDW coupled chord (CH08B) | Q4b+ | `w10_lorentzian_wdw_chord.toml` | `cw10_lorentzian_4d_qg`: `a_bounce = 0.24003058`, `Q_DW_drift = 1.155e-14`, `E0 = 13.655673` |
| **37** | **`QG-4B`** True-Lorentzian Picard–Lefschetz complex thimble (CH08B) | Q4d | `w10_lefschetz_thimble.toml` | `cw10_lorentzian_4d_qg`: `max res_WDW = 1.716e-9`, phase residual `4.441e-15..8.882e-15`, `G_L(q0=0,q1=6) = 2.399e-3 + 7.280e-4 i` |

### Group 6: Additional Diagnostic OP-MPS-01 (1 Diagnostic / No `.toml`; Not Counted in the 37-Item Index)

> This group is not a new indexed experiment (the 37-item index, the 29 templates, and the 25 centralized audit locks all remain unchanged). It is a two-loop RGE diagnostic added specifically for Route A's $M_{\mathrm{PS}}$ parent-group common-ancestry conjecture; invoke the example directly, and its output is written to `results/w8_4_mps_o5_probe/tables.txt`.

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` | Full long-table command and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **Diagnostic** | **`OP-MPS-01`** $M_{\mathrm{PS}} = 1.11\times10^{11}\,\mathrm{GeV}$ parent-group convergence and $O(5)$ gap audit (CH10B, CH11) | Q3 | *(no `.toml`; call the example directly)* | `cargo run --release -p sim-search --example cw8_mps_o5_probe`: `Neg-1000 r_flat = 0.705303700`; best `rel_spread_O5` `0.03375`–`0.05216`; the trans-Planckian global solution is marked excluded; includes 1 fast lock `op_mps_01_r_flat_and_o5_gap_lock` |

---

## A.4 Hands-On Guide to 3D `.vtu` / `.pvd` Visualization Rendering

The repository produces standard VTK ASCII XML UnstructuredGrid files under `results/vtu/` (drag them directly into **ParaView**, or inspect them with the bundled `scripts/viz_vtu.py`):

```bash
# 1. Pure Python standard-library mode (zero external dependencies): print the vertex count, edge count, and the min / max / mean of each physical field
python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu

# 2. If numpy + matplotlib are installed locally: produce a high-resolution colored 3D point cloud (PNG) in one command
python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu \
  --field wall_energy_density --out /tmp/d6_fopt_bubble.png
```

**The four signature 3D assets we recommend rendering first**:
1. **`results/vtu/w8_fopt_bubble_d6.vtu`**: the early-universe 3D $D_6$ electroweak phase-transition two-field bubble wall (recommended fields: `wall_energy_density`, `h_field`, `s_field`);
2. **`results/vtu/m2_hedgehog.vtu`**: the non-Abelian $SU(2)$ singularity-free hedgehog magnetic monopole (its amplitude vanishes naturally at the center, and the outer shell radiates spherically symmetrically);
3. **`results/vtu/qg2b_gw_wavepacket.vtu`**: the 3D propagating field of a $5V$ spin-$2$ quadrupole tensor gravitational wavepacket on the $D_6$ quasicrystal;
4. **`results/vtu/c3.vtu` and `g3.vtu`**: $3d$ four-leaf-clover nuclear orbital lobes and the ten-thousand-point self-gravitating boson-star density field (plus the 5-frame `.pvd` animation sequence of the `A-8` magnetic-monopole wavepacket).

---

## A.5 Complete Audit, Test, Lean 4, and Handbook Auto-Verification Commands

If you have modified code, added an experiment, or simply want to confirm for yourself that the whole repository is as green as this book says, run the four final verification commands below:

```bash
# 1. Run all 25 centralized numerical audit locks (recommended: enable accelerate on Apple Silicon; all pass in about 10 seconds!)
cargo test --release -p sim-search --features accel-accelerate --test numerical_audit_locks

# 2. Run all 11 Lean 4.36.0 modules, 100 theorems, and 45 Rust anchor checks (verify 0 sorryAx / 0 native_decide)
bash scripts/check_lean_anchors.sh

# 3. Run the full six automated gates (full Gate 1–6 scan, printing the unforgeable VERIFIED_TREE_SHA)
bash scripts/check_zone_a_zero_dep.sh --full

# 4. Verify that every number in this handbook is 100% synchronized with results/*/tables.txt and build the mdBook site
bash scripts/build_book.sh --strict
```
