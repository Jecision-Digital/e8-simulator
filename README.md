# e8-simulator — Geometric-Frequency Quasicrystal DEC & Spectral Playground

![e8-simulator overview banner](docs/assets/showcase/hero_showcase_banner.png)

![release](https://img.shields.io/badge/release-sim--v0.9.3-blue)
[![CI](https://github.com/Jecision-Digital/e8-simulator/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Jecision-Digital/e8-simulator/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](LICENSE-MIT)
[![Docs](https://img.shields.io/badge/docs-CC%20BY--NC--SA%204.0-lightgrey)](LICENSE-DOCS)
![Lean 4](https://img.shields.io/badge/Lean-4.36.0-9cf)
![Lean anchors](https://img.shields.io/badge/Lean%20anchors-11%20modules%20%2F%2045%20anchors-brightgreen)
![Lean theorems](https://img.shields.io/badge/Lean%20theorems-100-brightgreen)
![experiments](https://img.shields.io/badge/experiments-37-orange)
![templates](https://img.shields.io/badge/templates-29-yellow)

`e8-simulator` is a Rust workspace for specification-driven, bit-reproducible simulations of photons, gravity and tidal fields, chiral fermions, and topological matter on one shared discrete exterior calculus (DEC) mesh derived from an icosahedral quasicrystal regulator (canonical D6 → H3 cell complex).

**Current release: `sim-v0.9.3` (Public Playground Edition).**

> **Not a theory of everything.** e8-simulator is a verified computational laboratory for a discrete, finite-regulator formulation of known physics and falsifiable extensions; it does not claim final unification.

The cumulative experiment index holds **37 items** across the core geometry lines, v0.5, v0.6, v0.7, v0.8, v0.9, and the v0.9.2 final wave. The unified Playground lists **29 templates** (7 core + 11 v0.6 + 4 v0.7 + 3 v0.8 + 2 v0.9 + 2 v0.9.2) over **22 SuiteSpec kinds**; the centralized numerical-audit suite has **25 locks**; the Lean 4.36.0 project has **11 modules / 100 theorem-lemma declarations / 45 Rust anchors**; the workspace version is `0.9.3`. v0.9.2 adds the symmetry-reduced Midi-Superspace 4D Lorentzian quantum-gravity double track: `QG-4A` (4D Lorentzian Mixmaster WDW coupled-chord spectrum, symplectic DeWitt current, Page–Wootters `D_2` clock bounce, hybrid Q3 feedback, five-scale pluck test) and `QG-4B` (true Lorentzian Picard–Lefschetz complex thimble integral with zero Wick rotation, cross-checked against the 4D WDW equation, plus an honest FLT tunneling-region instability audit). v0.9.3 adds the OP-MPS-01 diagnostic (route-A `cw8_singlet_rge` at `M_PS = 1.11e11 GeV`: `crates/sim-search/examples/cw8_mps_o5_probe.rs` -> `results/w8_4_mps_o5_probe/tables.txt` + 1 fast lock); the 37-item index, 29 templates, 25 audit locks, 11 Lean modules / 100 theorem-lemma declarations / 45 anchors are unchanged.

> **Technical constitution (FROZEN v1.9.0):** [English](docs/sim/source/architecture_v1_9_0_en.md) · [中文](docs/sim/source/architecture_v1_9_0.md). Current documentation map: [`docs/README.md`](docs/README.md).
> **Experiment index:** [`experiments/EXPERIMENTS_INDEX.md`](experiments/EXPERIMENTS_INDEX.md)

## Monographs and online editions

**Release PDFs** (also attached to the GitHub `sim-v0.9.3` release; the monographs are archived in the companion Zenodo Book record):

- [English monograph — 57 pages](https://github.com/Jecision-Digital/e8-simulator/releases/download/sim-v0.9.3/e8_monograph_en.pdf)
- [中文專著 — 56 頁](https://github.com/Jecision-Digital/e8-simulator/releases/download/sim-v0.9.3/e8_monograph_zh.pdf)

Zenodo Book record: [10.5281/zenodo.25707690](https://doi.org/10.5281/zenodo.25707690) (concept: [10.5281/zenodo.25707689](https://doi.org/10.5281/zenodo.25707689)).

**Online editions:**

- [English twelve-chapter full book (mdBook)](https://jecision-digital.github.io/e8-simulator/)
- [中文完整書（mdBook）](https://jecision-digital.github.io/e8-simulator/zh/)

Citation metadata is in [`CITATION.cff`](CITATION.cff). Zenodo records: [Software DOI 10.5281/zenodo.25708334](https://doi.org/10.5281/zenodo.25708334) · [Book DOI 10.5281/zenodo.25707690](https://doi.org/10.5281/zenodo.25707690).

## 2-minute Quickstart

Requirements: a Rust toolchain (workspace MSRV 1.78), Python 3 for the 3D viewer, and optionally `numpy` + `matplotlib` for PNG rendering. The macOS Accelerate backend is optional (`--features sim-search/accel-accelerate`). On Linux, PureRust needs no system library; the optional fast path uses `libopenblas-dev` with `--features sim-search/accel-openblas`.

```bash
# 0) List every template (file / kind / name / description)
cargo run --release -p sim-cli -- list

# 1) Run any template; writes tables.txt, spec.snapshot.toml and run_manifest.json
cargo run --release -p sim-cli -- run --spec experiments/w1_zeeman.toml --out-dir /tmp/w1

# 2) Run a v0.9 template (the two final-wave suites)
cargo run --release -p sim-cli -- run --spec experiments/w9_radion_spectrum.toml --out-dir /tmp/w9a
cargo run --release -p sim-cli -- run --spec experiments/w9_acoustic_universe.toml --out-dir /tmp/w9b

# 2b) Run a v0.9.2 template (symmetry-reduced 4D Lorentzian QG double track)
cargo run --release -p sim-cli -- run --spec experiments/w10_lorentzian_wdw_chord.toml --out-dir /tmp/w10a
cargo run --release -p sim-cli -- run --spec experiments/w10_lefschetz_thimble.toml --out-dir /tmp/w10b

# 3) Optional: enable the Accelerate backend on macOS
cargo run --release -p sim-cli --features sim-search/accel-accelerate -- run --spec experiments/w8_d6_fopt.toml --out-dir /tmp/w8

# 3b) Optional on Linux: install OpenBLAS and select the OpenBLAS backend
sudo apt-get install -y libopenblas-dev
cargo run --release -p sim-cli --features sim-search/accel-openblas -- run --spec experiments/w8_d6_fopt.toml --out-dir /tmp/w8-linux

# 4) Inspect/summarise a stored 3D .vtu (always works, stdlib only)
python3 scripts/viz_vtu.py results/vtu/m2_hedgehog.vtu

# 5) Render a 3D PNG if numpy + matplotlib are importable
python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu --field wall_energy_density --out /tmp/bubble.png

# 6) Export your own 3D frames for the spin-2 gravitational-wave suite, then view them
cargo run --release -p sim-cli -- run --spec experiments/w4_spin2_graviton.toml --out-dir /tmp/w4 --export-vtu
python3 scripts/viz_vtu.py /tmp/w4/gw_wavepacket.vtu --field gw_energy_density --out /tmp/gw.png
```

`sim-cli run` always requires `--spec <file.toml>` and `--out-dir <dir>`. `scripts/viz_vtu.py` parses the ASCII XML UnstructuredGrid `.vtu` files emitted by `sim-search::vtu`: it prints mesh statistics and per-field min/max/mean with the standard library; if `numpy` and `matplotlib` are installed it also draws a 3D point cloud coloured by `--field` into `--out <png>` (otherwise it prints a clear note and exits 0). See [`results/vtu/README.md`](results/vtu/README.md) for the canonical stored exports.

After `cargo build --release -p sim-cli`, the same commands can be run directly as `./target/release/sim-cli ...`.

## Release highlights

| Area | Result | Evidence |
| :--- | :--- | :--- |
| **37-item experiment index** | core 6 + v0.5 4 + v0.6 **15/15** (Pool A 8/8 + Pool B 7/7) + v0.7 5 + v0.8 3 + v0.9 2 + v0.9.2 2; every line backed by a stored `tables.txt` | [`experiments/EXPERIMENTS_INDEX.md`](experiments/EXPERIMENTS_INDEX.md) |
| **v0.9.2 symmetry-reduced Midi-Superspace QG-4A (WDW coupled chord)** | `cw10_lorentzian_wdw_chord`: 2D Mixmaster chord eigenstates `M=1,2,4,8`, symplectic DeWitt current, Page–Wootters `D_2` clock bounce, hybrid Q3 feedback and five-scale pluck test | `crates/sim-search/src/suites/cw10_lorentzian_wdw_chord.rs`, `results/w10_1_lorentzian_4d_qg/tables.txt` |
| **v0.9.2 symmetry-reduced Midi-Superspace QG-4B (Picard–Lefschetz thimble)** | `cw10_lefschetz_thimble`: true Lorentzian complex thimble integral (no Wick rotation), cross-check of the 4D WDW operator to `res_WDW < 1e-7`, honest FLT tunneling-region instability audit `w_damp(q0, l)` | `crates/sim-search/src/suites/cw10_lefschetz_thimble.rs`, `results/w10_1_lorentzian_4d_qg/tables.txt` |
| **v0.9 radion trace-anomaly spectrum knife** | `cw9_radion_spectrum`: conformal radion–Higgs mixing at ξ = 1/6 (ghost-free kinetic matrix), exact 1-loop QCD/QED trace anomalies, 125 GeV Higgs precision plus four heavy-resonance channels vs 2026 LHC bounds | `xi=1/6` ghost-free (`Z^2=1`); conformal radion at 1000 GeV: `kappa_g^phi=0.6019`, `BR(jj)=0.9693`, `BR(ZZ)=7.98e-3`, `BR(hh)=6.31e-3`, `all_green=true`; `Lambda_phi^min(1 TeV)=1.146 TeV` (xi=0: `6.603 TeV`, hh); 125 GeV `chi2=0.1510`; SM 125 GeV widths `Gamma_LO(h->gg)~0.195 MeV`, `Gamma(h->gammagamma)~9.2 keV`; `crates/sim-search/src/suites/cw9_radion_spectrum.rs`, `results/w9_1_radion_and_acoustic/tables.txt` |
| **v0.9 geometric-frequency acoustic universe** | `cw9_acoustic_universe`: spectral-dimension flow d_s(Λ) from 4 to ~7 to 0 with the D6 ultraviolet cutoff, and the 3D D6 double-wall Gaussian filter hierarchy | `d_s(1e15)=4.0000`, peak `6.355`/`6.051` (islands 1/2) near `1e18 GeV`, `d_s(1e20)=0.014`; D6 Gaussian filter `r0=3.5` suppression `1.843e3`, cross-wall `8.87e-4/3.30e-7/3.30e-11` (gamma=0.5/1e-2/1e-4), R-wall overlap `0`; neutrino interface distance `Delta y_nu/sigma_w=7.591` (0.05 eV effective Dirac Yukawa); `crates/sim-search/src/suites/cw9_acoustic_universe.rs`, `results/w9_1_radion_and_acoustic/tables.txt` |
| **v0.8 SM + BSM phenomenology & FOPT** | Zone B `cw8_*`: two-loop `SM + σ + N_R` RGE engine with 2026-12 LHC IR oracle, exact s-wave unitarity + 4D Sobol + 1-loop EWPO survival corridors, direct LHC `hh/ZZ` + 0D→1D→3D `D_6` two-field FOPT | `crates/sim-search/src/suites/cw8_*` |
| **v0.7 intrinsic Regge layer** | Zone A `sim-geom::regge` (`mod/simplex/complex/action`) plus 9 Zone B v0.7 modules covering HMC/Hessian/ensemble, dynamic double walls, 16V chiral quench, dynamic frequency-tower RGE and one-loop Collins | `crates/sim-geom/src/regge/`, `crates/sim-search/src/suites/cw5*`–`cw7*` |
| **Formal verification** | Lean **4.36.0**, **11 modules / 45 Rust anchors**, zero `sorry`, zero custom axioms; `RadionConformal.lean` (v0.9) proves 4 integer theorems (conformal ξ = 1/6 ghost-free factor, radion mass-matrix determinant, QCD/QED trace-anomaly threshold matching, extra-dimensional radion coupling identities); `LorentzianChord.lean` (v0.9.2) proves 4 integer theorems (Bianchi IX Taub potential non-negativity, DeWitt symplectic Wronskian conservation, Halliwell saddle quartic factorization, Lefschetz thimble phase invariance) | `lean/`, `scripts/check_lean_anchors.sh` |
| **Centralized numerical audit** | **25/25 PASS** in `numerical_audit_locks.rs` (v0.9 adds 2 fast locks for the radion trace-anomaly/LHC bounds and the acoustic spectral-dimension/D6 filter; v0.9.2 adds 2 fast locks for the Lorentzian WDW chord/Page–Wootters bounce and the Lefschetz thimble/WDW cross-check plus FLT audit) | `crates/sim-search/tests/numerical_audit_locks.rs` |
| **Public Playground tooling** | 29 templates share one CLI; zero-dependency `.vtu` writer and `scripts/viz_vtu.py` viewer; atomic run manifests and spec snapshots | `experiments/*.toml`, `scripts/viz_vtu.py`, `crates/sim-cli/` |

### Release waves

| Wave | Scope | Commit |
| :--- | :--- | :--- |
| `v0.9.3` (diagnostic wave) | OP-MPS-01 route-A two-loop RGE probe at `M_PS = 1.11e11 GeV` (`cw8_mps_o5_probe` example -> `results/w8_4_mps_o5_probe/tables.txt`, +1 fast lock); 37 items / 29 templates / 25 audit locks / 11 modules / 45 anchors unchanged | `sim-v0.9.3` seal |
| `v0.9.2` (single wave) | Symmetry-reduced Midi-Superspace 4D Lorentzian QG double track (`cw10_lorentzian_wdw_chord` QG-4A, `cw10_lefschetz_thimble` QG-4B), Lean 11th module `LorentzianChord.lean` (11 modules / 45 anchors), 25 audit locks, 2 new templates (29 total), workspace version `0.9.2` | `sim-v0.9.2` sealing commit |
| `v0.9` (single wave) | Radion trace-anomaly spectrum knife + acoustic universe spectrum (`cw9_radion_spectrum`, `cw9_acoustic_universe`), Lean 10th module `RadionConformal.lean` (10 modules / 41 anchors), 23 audit locks, 2 new templates (27 total), public-playground README + `scripts/viz_vtu.py` | `sim-v0.9.0` sealing commit |
| `v0.8-W1` | Two-loop `SM + σ + N_R` RGE engine + 2026-12 LHC IR oracle (`cw8_higgs_inputs`, `cw8_singlet_beta`, `cw8_singlet_rge`) + 4 tables + 4 locks | `e4b5e50` + `8a01075` |
| `v0.8-W2` | Exact s-wave unitarity, 4D Sobol scan, 1-loop EWPO, four survival corridors (`cw8_ewpo_sobol`, `cw8_sm_bsm_scan`) + 4 tables + 4 locks | `9581640` |
| `v0.8-W3` | Direct LHC `hh/ZZ` + T=0 global vacuum + LZ diagnostics, 0D→1D→3D `D_6` two-field FOPT (`cw8_fopt_potential`, `cw8_d6_fopt`), `HiggsSinglet.lean` (9 modules / 37 anchors), 21 audit locks, 3 new templates, `sim-v0.8.0` seal | `f88bcee` (+ errata `9ecc1bc`) |
| `v0.7` (4 waves) | Zone A `sim-geom::regge`; Zone B `cw5`–`cw7` Regge ensembles, dynamic double walls, chiral quench, frequency-tower RGE, one-loop Collins; `ReggeGeometry.lean`; 18 audit locks | `b8b1796`, `1f69c8f`, `f6f2e2c`, `sim-v0.7.0` seal |
| `v0.6` (5 waves) | Pool A 8/8 + Pool B 7/7, 11 Playground suites, Lean 7th module, 15 audit locks | `2c97e33`, Wave 2–4 commits, `sim-v0.6.0` seal |

## 37-item classified experiment map

| Class | Count | Items | Playground / evidence |
| :--- | ---: | :--- | :--- |
| Core geometry & caliper | 6 | C-1 / C-1W, C-2, C-3 / C-3b, M-1, G-1 / G-2, G-3 | 7 core templates: `experiments/c1_smooth_window_v1_1.toml`, `experiments/c1_wide_window_v1.toml`, `experiments/c2_harmonic_rge.toml`, `experiments/c3_dwave.toml`, `experiments/m1_monopole.toml`, `experiments/g1_g2_tidal.toml`, `experiments/g3_self_gravity.toml` |
| v0.5 messengers, star, conic & entanglement | 4 | H-1A, H-1B, S-1, QG-1 / QG-2A | example binaries; stored `results/` and `results/vtu/` |
| v0.6 Pool A (photons, gauge, Higgs, spin-2) | 8 | A-1, A-2, A-3, A-4, A-5, A-6, A-7, A-8 | `w1_zeeman`, `w2_gauge_higgs`, `w2_su2_monopole`, `w2_jackiw_rebbi`, `w4_spin2_graviton`, `w4_quantum_bounce` |
| v0.6 Pool B (walls, collapse, quantum gravity) | 7 | B-1, B-2, B-3, B-4, B-5, B-6, B-7 | `w3_double_wall`, `w3_self_consistent_qg`, `w3_collapse_phase`, `w3_c1_window_probe`, `w4_adaptive_horizon` |
| v0.7 intrinsic Regge geometry | 5 | QG-3A, Wall 1, Wall 2, Wall 3, Wall 4 / QG-3B | `w7_regge_hmc`, `w7_double_wall_regge`, `w7_chiral_quench`, `w7_collins_and_tower` |
| v0.8 SM + BSM phenomenology & FOPT | 3 | v0.8-W1 two-loop RGE + LHC IR; v0.8-W2 unitarity/Sobol/EWPO corridors; v0.8-W3 direct LHC + `D_6` FOPT | `w8_singlet_rge`, `w8_sm_bsm_scan`, `w8_d6_fopt` |
| v0.9 final wave: radion & acoustic universe | 2 | v0.9-W1 radion trace-anomaly spectrum knife; v0.9-W2 spectral-dimension flow + 3D D6 Gaussian filter | `w9_radion_spectrum`, `w9_acoustic_universe`; `results/w9_1_radion_and_acoustic/tables.txt` |
| v0.9.2 symmetry-reduced 4D Lorentzian QG | 2 | v0.9.2-QG-4A Mixmaster WDW coupled chord + Page–Wootters bounce; v0.9.2-QG-4B Lorentzian Picard–Lefschetz thimble + WDW cross-check + FLT audit | `w10_lorentzian_wdw_chord`, `w10_lefschetz_thimble`; `results/w10_1_lorentzian_4d_qg/tables.txt` |
| **Total** | **37** | | **29 templates**, **22 SuiteSpec kinds** |

Core items are counted as six experiment lines (C-1/C-1W and G-1/G-2 each count once); the authoritative per-experiment rows, template→row mapping, caveats and reproducibility commands live in [`experiments/EXPERIMENTS_INDEX.md`](experiments/EXPERIMENTS_INDEX.md).

The physical stack is organized around four messenger sectors on one metric background: U(1) photons and the 4D electromagnetic caliper, metric/tidal gravity with DEC Poisson and ADM backreaction, chiral Wilson–Dirac fermions with a two-loop RGE tower, and topological charge with monopole and quasicrystal representations.

## Unified Playground CLI

```bash
cargo build --release -p sim-cli
cargo build --release -p sim-cli --features sim-search/accel-accelerate   # macOS
cargo build --release -p sim-cli --features sim-search/accel-openblas     # Linux, needs libopenblas-dev

sim-cli list [--dir experiments] [--all]          # list templates (file / kind / name / description)
sim-cli doctor                                    # OS, arch, threads, backend, Lean probe
sim-cli inspect results/c1_wide_window_v1/stage1_geom.e8bin
sim-cli run --spec experiments/w1_zeeman.toml --out-dir /tmp/w1
sim-cli run --spec experiments/w4_spin2_graviton.toml --out-dir /tmp/w4 --export-vtu
sim-cli run --spec experiments/w9_radion_spectrum.toml --out-dir /tmp/w9a
sim-cli run --spec experiments/w10_lorentzian_wdw_chord.toml --out-dir /tmp/w10a
sim-cli run --spec experiments/w10_lefschetz_thimble.toml --out-dir /tmp/w10b
sim-cli export --input results/c1_wide_window_v1/stage1_geom.e8bin --format csv --out /tmp/records.csv
```

Each Playground suite run writes `tables.txt`, `run_manifest.json` and `spec.snapshot.toml`; the canonical C-1 pipeline keeps its per-stage summaries, and suites that support 3D output also honor `--export-vtu` (for example `w4_spin2_graviton` writes `gw_wavepacket.vtu`). The existing `c1`, `c2`, `c3`, `m1`, `g2` and `g3` templates remain valid without edits.

## Playground templates (29)

| Template | `kind` | Suite module | Experiments |
| :--- | :--- | :--- | :--- |
| `experiments/w1_zeeman.toml` | `w1_zeeman` | `cw1_zeeman_wavepacket` | A-6, A-8, B-7, B-1 |
| `experiments/w2_gauge_higgs.toml` | `w2_gauge_higgs` | `cw2_gauge_higgs` | A-1, A-7 |
| `experiments/w2_su2_monopole.toml` | `w2_su2_monopole` | `cw2_su2_monopole` | A-4 |
| `experiments/w2_jackiw_rebbi.toml` | `w2_jackiw_rebbi` | `cw2_jackiw_rebbi` | A-5 |
| `experiments/w3_double_wall.toml` | `w3_double_wall` | `cw3_double_wall` | B-5 |
| `experiments/w3_self_consistent_qg.toml` | `w3_self_consistent_qg` | `cw3_self_consistent_qg` | B-3 |
| `experiments/w3_collapse_phase.toml` | `w3_collapse_phase` | `cw3_collapse_phase` | B-2 |
| `experiments/w3_c1_window_probe.toml` | `w3_c1_window_probe` | `cw3_c1_window_probe` | B-6 |
| `experiments/w4_spin2_graviton.toml` | `w4_spin2_graviton` | `cw4_spin2_graviton` | A-2 |
| `experiments/w4_quantum_bounce.toml` | `w4_quantum_bounce` | `cw4_quantum_bounce` | A-3 |
| `experiments/w4_adaptive_horizon.toml` | `w4_adaptive_horizon` | `cw4_adaptive_horizon` | B-4 |
| `experiments/w7_regge_hmc.toml` | `w7_regge_hmc` | `cw5_regge_ensemble` | v0.7-W2 QG-3A |
| `experiments/w7_double_wall_regge.toml` | `w7_double_wall_regge` | `cw6_double_wall_regge` | v0.7-W3 Wall 1 |
| `experiments/w7_chiral_quench.toml` | `w7_chiral_quench` | `cw6_chiral_quench` | v0.7-W3 Wall 2 |
| `experiments/w7_collins_and_tower.toml` | `w7_collins_and_tower` | `cw7_dynamic_tower_rge`, `cw7_regge_collins_oneloop` | v0.7-W4 Walls 3–4 |
| `experiments/w8_singlet_rge.toml` | `w8_singlet_rge` | `cw8_singlet_rge` | v0.8-W1 two-loop RGE + LHC IR oracle |
| `experiments/w8_sm_bsm_scan.toml` | `w8_sm_bsm_scan` | `cw8_sm_bsm_scan` | v0.8-W2 unitarity/Sobol/EWPO corridors + W3 FOPT benchmarks |
| `experiments/w8_d6_fopt.toml` | `w8_d6_fopt` | `cw8_fopt_potential` | v0.8-W3 `D_6` two-field FOPT 0D scan |
| `experiments/w9_radion_spectrum.toml` | `w9_radion_spectrum` | `cw9_radion_spectrum` | v0.9-W1 radion trace-anomaly spectrum knife |
| `experiments/w9_acoustic_universe.toml` | `w9_acoustic_universe` | `cw9_acoustic_universe` | v0.9-W2 spectral-dimension flow + 3D D6 Gaussian filter |
| `experiments/w10_lorentzian_wdw_chord.toml` | `w10_lorentzian_wdw_chord` | `cw10_lorentzian_wdw_chord` | v0.9.2-QG-4A Midi-Superspace Mixmaster WDW coupled chord + Page–Wootters bounce |
| `experiments/w10_lefschetz_thimble.toml` | `w10_lefschetz_thimble` | `cw10_lefschetz_thimble` | v0.9.2-QG-4B Lorentzian Picard–Lefschetz thimble + WDW cross-check + FLT audit |

B-1 (the C-3b L-scaling study) is included in the `w1_zeeman` template via `c3b_scan`. The remaining templates are the 7 core ones listed in the experiment map above (total 29). All templates are executed with `sim-cli run --spec experiments/<template>.toml --out-dir <dir>`. For example:

```bash
sim-cli run --spec experiments/w1_zeeman.toml             --out-dir results/w1_zeeman_wavepacket
sim-cli run --spec experiments/w3_double_wall.toml        --out-dir results/w3a_double_wall
sim-cli run --spec experiments/w4_adaptive_horizon.toml   --out-dir results/w4c_adaptive_horizon
sim-cli run --spec experiments/w7_regge_hmc.toml          --out-dir results/w7_2_regge_ensemble
sim-cli run --spec experiments/w7_double_wall_regge.toml  --out-dir results/w7_3_dynamic_double_wall
sim-cli run --spec experiments/w8_d6_fopt.toml            --out-dir results/w8_3_d6_fopt
sim-cli run --spec experiments/w9_radion_spectrum.toml    --out-dir results/w9_1_radion_and_acoustic
sim-cli run --spec experiments/w10_lorentzian_wdw_chord.toml --out-dir results/w10_1_lorentzian_4d_qg
```

The long-form example binaries remain available for development and per-table reproduction, for example `cargo run --release -p sim-search --features accel-accelerate --example cw1_pool_ab_wave1`.

## Lean 4 formal verification (11 modules / 45 Rust anchors)

The Lean 4.36.0 project under `lean/` is a zero-Mathlib, zero-`sorry`, zero-custom-axiom development. Each Rust `// Lean4-Anchor:` annotation is checked one-to-one against a compiled theorem/lemma:

- Modules: `HarmonicTower`, `ChiralHalving`, `PisotPeriodicity`, `MetricRuler`, `GroupRepresentations`, `MonopoleGauge`, `QuantumGravity`, `ReggeGeometry`, `HiggsSinglet`, `RadionConformal`, and **`LorentzianChord`** (v0.9.2, 11th module).
- `RadionConformal.lean` proves four integer theorems: `conformal_xi_six_eliminates_ghost_factor` (at ξ = 1/6 the ghost discriminant satisfies Z² = 1), `conformal_radion_mass_matrix_det` (cleared-denominator mass-matrix determinant = L⁴ m_h² m_φ²), `trace_anomaly_low_energy_beta_matching` (3·7 + 2 = 23 and −33 + 16 − 63 = −80), and `extra_dim_radion_coupling_identities` (2(d⊥ + 2)N = d⊥ D for d⊥ ∈ {1, 3, 6, 7}).
- `LorentzianChord.lean` proves four integer theorems: `bianchi_ix_taub_potential_nonneg` (u⁴ − 4u + 3 = (u − 1)²(u² + 2u + 3)), `dewitt_symplectic_wronskian_conservation` (discrete second-order symplectic WDW conservation flow), `halliwell_saddle_quartic_factorization` (saddle quartic real/imaginary parts vanish exactly and the action simplifies to −6A³ / 6B³), and `lefschetz_thimble_phase_invariance` (along the steepest-descent flow the real part changes by −(u_x² + u_y²) and the imaginary phase is invariant).
- Rust anchors: 45 in total (v0.9 adds 3 anchors in `cw9_radion_spectrum.rs` and 1 in `cw9_acoustic_universe.rs`; v0.9.2 adds 2 anchors in `cw10_lorentzian_wdw_chord.rs` and 2 in `cw10_lefschetz_thimble.rs`).

```bash
bash scripts/check_lean_anchors.sh    # 11 modules / 45 anchors / PASS
```

## Honest science boundaries and No-Go table

**This is not a theory of everything (TOE).** The project is a discrete-geometry laboratory with explicit No-Go boundaries, not a final unified theory.

In one line: **three rulers** (spatial scale; matter/topology scale; quantum gravity) × **four quantum ladders** (Q1 single-particle waves, Q2 semiclassical fields, Q3 many-body vacuum, Q4 quantum geometry) × **seven honest science No-Go claims**, with two additional engineering guardrails kept separate.

Results are classified into three evidence tiers:

- **Tier A — measured and machine-checked.** Values reproduced by the Rust suites and stored in `results/*/tables.txt`, with algebraic/integer identities locked by Lean 4 anchors and fast numerical-audit locks.
- **Tier B — falsifiable model predictions.** Benchmarks and projections that 2026 LHC measurements and 2027 Roman/JUNO data can test or exclude (for example the radion trace-anomaly spectrum and heavy-resonance channels). These are predictions of a model study, not established observations or discoveries.
- **Tier C — open scale hierarchy.** The gap between the discrete regulator scale and the electroweak/Planck scales (the `warped energy-scale gap`) is not resolved by this framework; it is documented honestly and not hidden behind a claim of completion.

**Route A vs Route B (mutually exclusive branches — do not mix):** Route A is the `v0.8` renormalizable real-singlet sigma (+ N_R) running to the `v0.7` UV islands at ~1e18 GeV; Route B is the `v0.9` dimension-5 warped radion EFT truncated at ~4 pi Lambda_phi with TeV spin-2 KK companions. These are two distinct branches, not one model. Spin-2 gravity is described via vacuum metric elasticity, not a literal rigid lattice.

**v0.9.2 symmetry-reduced Lorentzian QG boundary:** `QG-4A` (canonical WDW coupled chord) and `QG-4B` (Picard–Lefschetz complex thimble) are both implemented and cross-validated at the **symmetry-reduced Midi-Superspace level** (4D Bianchi IX / I_h reduction), not in the full superspace. The FLT (2017) tunneling-region perturbative instability is reported honestly: in the deep tunneling region (`q0 < 3k/Λ`) even with a finite D6 core (`q0 > 0`) the audit finds `w_damp < 0`, and it vanishes only once the core crosses the classical neck (`q0 ≥ 3k/Λ = 3.0`) into the real Lorentzian bounce region. No claim is made to solve the unrestricted 4D Lorentzian path-integral sign problem, 4D Pachner moves, or the full non-uniform Dirac constraint-algebra anomaly; these remain open `v1.0+` research questions.

| No-Go claim | Status in this repository |
| :--- | :--- |
| A complete unified theory | **No.** The framework is a discrete-geometry simulation and phenomenology playground; it does not claim a final unification. |
| First-principles derivation of Standard Model parameters | **No.** SM inputs are data-matched; no parameter-free derivation is claimed. |
| Discovery of new particles or new dimensions | **No.** The radion / gravity-shadow and extra-dimension spectra are effective 4D model benchmarks confronted with LHC bounds, not discovery claims. |
| Full baryon asymmetry η_B from the v0.8 FOPT program | **No.** v0.8 delivers FOPT existence, v_c/T_c, bounce diagnostics and 3D D6 vs Z3 bubble-wall isotropy; wall velocity and quantum transport are explicitly deferred. |
| Resolution of quantum gravity, black-hole information/Page curve, or dark energy | **No.** The v0.5–v0.7 tests are finite-lattice, minisuperspace and intrinsic-regge benchmarks, not resolutions of those problems. |
| Unrestricted 4D Lorentzian path-integral sign problem / 4D Pachner topology changes / full Dirac constraint-algebra anomaly | **No.** v0.9.2 `QG-4A`/`QG-4B` are symmetry-reduced Midi-Superspace results (4D Bianchi IX / I_h); the FLT tunneling-region instability `w_damp < 0` is reported honestly, not hidden. These problems remain open. |
| Solving the Tier C scale hierarchy | **No.** It is an explicitly open boundary. |
| Modifying the Zone A kernel in v0.8/v0.9 | **No.** v0.8 and v0.9 make zero line changes to Zone A; the kernel keeps zero external dependencies, `#![forbid(unsafe_code)]` and no stdout. |
| Reference to withdrawn literature values or forbidden identifiers | **No.** Gate 4/5 scans block them; the framework only carries the settled discrete-geometry and phenomenology program. |

See the [English](docs/sim/source/architecture_v1_9_0_en.md) / [中文](docs/sim/source/architecture_v1_9_0.md) architecture, Section 5, for the full per-experiment caveat list and honest deviations.

## Build and verification gates

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --features sim-search/accel-accelerate -- -D warnings
VECLIB_MAXIMUM_THREADS=1 cargo test --release -p sim-search --features accel-accelerate --test numerical_audit_locks  # 25/25
cargo clippy --workspace --all-targets --features sim-search/accel-openblas -- -D warnings
cargo test --release -p sim-search --features accel-openblas --test numerical_audit_locks
cargo test --release -p sim-search --features accel-openblas --test openblas_differential
cargo test --release -p sim-cli --test tools
bash scripts/check_lean_anchors.sh                                                       # 11 modules / 45 anchors
bash scripts/check_zone_a_zero_dep.sh --full                                            # 6/6 PASS
python3 scripts/viz_vtu.py results/vtu/m2_hedgehog.vtu                                  # VTU stats smoke check
```

CI runs the Linux verification path. The macOS Accelerate audit is available as a manually dispatched optional workflow at `.github/workflows/macos-accelerate.yml`; GitHub-hosted macOS runner capacity can delay it, so it is not part of the main CI badge.

A merge is accepted only when all six gates pass. Zone A crates have zero external dependencies and start with `#![forbid(unsafe_code)]`; external accelerators are injected through Zone B traits, so no physics module needs a `#[cfg]` branch.

## Repository layout

```text
crates/sim-core/       Zone A: units, SSOT constants, parameters, records, solver traits
crates/sim-geom/       Zone A: canonical D6 -> H3, Voronoi/DEC, SPD MetricSqrt, snapshots, regge
crates/sim-fields/     Zone A: Wilson–Dirac schemes, chiral halving, photon caliper, sparse solvers
crates/sim-oracle/     Zone A: two-loop RGE, proton decay, NuFIT 6.0, blind vault
crates/sim-search/     Zone B: ExperimentSpec, runtime pools, backends, v0.5–v0.9.2 suites
crates/sim-cli/        Zone B: unified CLI (list / run --spec / doctor / inspect / export)
experiments/           Declarative templates (29) and EXPERIMENTS_INDEX.md
lean/                  Lean 4.36.0 project (11 modules, zero Mathlib dependency)
scripts/               Six automated gates, Lean anchor verification, viz_vtu.py, e8bin_reader.py
docs/sim/              Architecture, architecture diagrams, and release changelog
results/               Canonical tables.txt outputs and results/vtu 3D exports
```

## Documentation

- Current documentation map: [`docs/README.md`](docs/README.md)
- Reproducibility matrix: [`docs/REPRODUCIBILITY.md`](docs/REPRODUCIBILITY.md)
- Technical constitution (FROZEN v1.9.0): [English](docs/sim/source/architecture_v1_9_0_en.md) · [中文](docs/sim/source/architecture_v1_9_0.md)
- Experiment index: [`experiments/EXPERIMENTS_INDEX.md`](experiments/EXPERIMENTS_INDEX.md)
- Architecture and call-flow diagrams: [English](docs/sim/ARCHITECTURE_DIAGRAMS_en.md) · [中文](docs/sim/ARCHITECTURE_DIAGRAMS.md)
- Release notes: [`CHANGELOG.md`](CHANGELOG.md)
- Full development changelog: [`docs/sim/CHANGELOG.md`](docs/sim/CHANGELOG.md)
- Stored-result backend provenance and caveats: [`results/README.md`](results/README.md)
- Twelve-chapter book manuscript (mdBook source, 12 chapters + 4 appendices): [`docs/book/README.md`](docs/book/README.md) — build with `mdbook build docs/book`; number consistency check: `python3 scripts/check_book_numbers.py`
- English edition (mdBook source + single file): [`docs/book/en/README.md`](docs/book/en/README.md) and [`docs/book/E8_SIMULATOR_BOOK_v0.9.3_EN.md`](docs/book/E8_SIMULATOR_BOOK_v0.9.3_EN.md) — check/build with `bash scripts/build_book.sh --strict --en`
- Stored 3D exports: [`results/vtu/README.md`](results/vtu/README.md)
- Visual audit notebook (VTU gallery + monopole wavepacket animation): [`notebooks/e8_visual_audit.ipynb`](notebooks/e8_visual_audit.ipynb)

## License and citation

- **Code:** `MIT OR Apache-2.0` — see [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
- **Documentation, book manuscripts, showcase figures, and numerical result tables/field-data exports:** `CC BY-NC-SA 4.0` — see [`LICENSE-DOCS`](LICENSE-DOCS).
- **Trademarks and names:** see [`NOTICE`](NOTICE).
- **Governance and AI collaboration:** see [`GOVERNANCE.md`](GOVERNANCE.md), [`AI_COLLABORATION.md`](AI_COLLABORATION.md), and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
- **Citation:** see [`CITATION.cff`](CITATION.cff).
- **Zenodo:** [Software DOI 10.5281/zenodo.25708334](https://doi.org/10.5281/zenodo.25708334) · [Book DOI 10.5281/zenodo.25707690](https://doi.org/10.5281/zenodo.25707690) — concept DOIs: [software 10.5281/zenodo.25708333](https://doi.org/10.5281/zenodo.25708333) · [book 10.5281/zenodo.25707689](https://doi.org/10.5281/zenodo.25707689).
- **Contributing:** see [`CONTRIBUTING.md`](CONTRIBUTING.md). Contact: `dev@jecision.com`.

## Maintainer, support, and commercial inquiries

Maintained by [Jecision Digital Co., Ltd. (銡策數位有限公司)](https://jecision.com).

- **Community support:** best-effort for reproducible bug reports and pull requests; there is no SLA.
- **Commercial licensing and collaboration:** for commercial licensing of the monographs or visual assets beyond CC BY-NC-SA 4.0, custom Rust/Lean scientific computing, or research collaboration, visit [jecision.com](https://jecision.com) or contact [dev@jecision.com](mailto:dev@jecision.com).
- **Scope:** the software and documentation are provided "AS IS", without warranties of any kind; this is a computational research tool, not engineering certification or a commercial warranty. See the license files for the full terms.
