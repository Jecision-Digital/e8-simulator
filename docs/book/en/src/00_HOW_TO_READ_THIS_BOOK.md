# Reading Map: Three Shortcuts, Prior Research, and a Quick Code Reference

This book links twelve main chapters, three companion chapters, and four practical appendices into a single path: from discrete geometry and computational physics through 4D Lorentzian quantum gravity, all the way to high-energy phenomenology, Rust engineering, and Lean 4 formalization. You do not have to slog through the whole book; first find your own starting point, then decide where to stop.

> **How to Use This Book**: This is an open-source handbook that combines a theoretical white paper with a guided code tour, not a popular-science book meant to be read from cover to cover. The core derivations in the main text are there so that physicists can check them item by item against the source code and Lean 4 proofs; engineers and self-learners can start with each chapter's "Plain-Language Intuition" and conclusion tables, then jump straight to Appendix A to run the code themselves. When you encounter a subsection labeled "Speed-read guide," you may skip the derivation for now and go straight to the numerical verdict table. Table notation: in-book tables are numbered "Table X-Y"; tables in the original results files are always labeled "external Table" (for example, external Table 3B, results/...).


### 1. Three Reading Shortcuts by Audience

| Your Background and Goal | Recommended Reading Path | Expected Takeaway |
| :--- | :--- | :--- |
| **Reader Path 1: Self-learners / popular-science readers curious about physics** | `Preface` $\to$ `CH01` (worldview and Q1–Q4) $\to$ each chapter's first section, "Plain-Language Intuition," $\to$ `CH04B` (why it is called e8-simulator and what the double wall is) $\to$ `CH08 Continuation` (the 4D Lorentzian chord and complex thimble) $\to$ `CH10` (the acoustic universe and dark matter) $\to$ `CH10B` (the OP-MPS-01 common-ancestry probe) $\to$ `CH11` (Honest No-Go) $\to$ `Appendix D` (the 15-question FAQ) | Skip the heavy formulas and grasp at a glance what quasicrystal space and the four-rung quantum ladder are, how to compute 4D quantum gravity without Wick rotation, why high frequencies do not exceed the speed of light, and why we dare to publicly overturn our own results. |
| **Reader Path 2: Rust / HPC / Lean 4 and computational science engineers** | `Appendix A` (get running in 2 minutes and view a 3D plot) $\to$ `CH12` (Zone A/B zero-dependency architecture and six gates) $\to$ `CH02`–`CH04` (DEC, flat Voronoi, and intrinsic Regge) $\to$ `CH04B` (double-wall geometry) $\to$ `Appendix C` ($11$ modules / $45$ Lean 4 anchors) | Learn firsthand how to build a twenty-thousand-point 3D Voronoi in `0.212 s`, carry out $4V \to 2V$ chiral halving, construct the Newton level-set projection thimble, use compile-time blind testing to guard against Feature Unification, and follow a zero-Mathlib Lean 4 workflow. |
| **Reader Path 3: Physics graduate students, postdocs, and scholarly reviewers** | `Grand Frontispiece Formula` $\to$ `CH04B` (the double-wall blueprint) $\to$ `CH05`–`CH08` and `CH08 Continuation` (Q1–Q4 measurement locks, the $22.9\sigma$ bulk-phase benchmark, and 4D Lorentzian dual-track complementarity) $\to$ `CH09`–`CH10` (the 2026 LHC Route A / Route B showdown) $\to$ `CH10B` (the OP-MPS-01 common-ancestry diagnosis) $\to$ `CH11` (the four hard walls and the 2027 blind tests) $\to$ `Appendix B` (constant partitioning and Convention I conversion; Convention I is this project's convention for potential coefficients) | Quickly check the mathematical conventions of every equation, the numerical controls ($D_6$ vs. $\mathbb{Z}^3$ vs. `Poisson`), the honest FLT deep-tunneling audit, and the book's capability boundaries, then identify paper topics you can derive from it. |

> **Companion-chapter reminder**: `CH04B` and `CH10B` follow Chapter 4 and Chapter 10, respectively; whichever path you take, please do not skip them when you get there.

---

### 2. Cross-Reference Table of Prior Public Research (Sources of Benchmark Constants and Earlier Preprints Mentioned in the Text)

`e8-simulator` is a second-generation unified simulation platform that turns a series of earlier single-file validation studies (all permanently archived on Zenodo) into an engineered, modular system. Wherever an earlier preprint is identified by a short label (for example, "benchmark references [P3B] / [P4] / [P5]"), that label corresponds to a public archive in the table below:

| Short Name in This Book | Public Archive Version and Zenodo DOI | Core Topic (One-Line Plain-Language Summary) | Benchmark Inherited by This Simulator |
| :--- | :--- | :--- | :--- |
| **Prior Benchmark [P2]** | `v1.0.1`<br>`10.5281/zenodo.24734895` | Real-time gauge–Higgs–fermion field theory on the 3D $D_6 \to H_3$ icosahedral quasicrystal and the $\ell = 4$ isotropy audit | Canonical $D_6 \to H_3$ cut-and-project geometric base (`w_0 = 0.80`) |
| **Prior Benchmark [P3A]** | `v1.0.1`<br>`10.5281/zenodo.24750508` | Nonlinear Regge gravity on the quasicrystal, spin-$2$ polarization stability, and near-horizon echo upper-bound screening | The Layer 3 intrinsic Regge and spin-$2$ comparison approach |
| **Prior Benchmark [P3B]** | `v1.0.1`<br>`10.5281/zenodo.24759523` | Quasicrystal multi-spin entanglement area law, boost isotropy, and $4\mathrm{D}$ black-hole one-loop entropy audit | Canonical area-law benchmark $\alpha_{E_8}^{(D_6)} = 0.02694$ and cutoff scaling $\kappa_{\mathrm{SM}} = 3.566$ |
| **Prior Benchmark [P4]** | `v1.0.0`<br>`10.5281/zenodo.24889292` | $E_6$ Pati–Salam three-generation unification (abbreviated **PS-3**), $A_5^\perp$ golden-ratio neutrino mixing, and double-wall mirror constraints | Two-loop grand-unification benchmark ($\alpha_{\mathrm{GUT}}^{-1} = 41.406$, $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$), PSI/ILL double-wall lower bound ($80.9\,\ell_P$), and the NuFIT 6.0 benchmark table |
| **Prior Benchmark [P5]** | **`v2.0.1`** (mandatory version lock)<br>**`10.5281/zenodo.24791749`** | Group-theoretic protection of the one-loop gauge and spin-$2$ counterterms on the quasicrystal ($\mathrm{Sym}^2: 3 \to 2$) and fixed-lattice boundaries *(Note: the old `v1.0.x` gravity data have been voluntarily withdrawn; this project adheres strictly to `v2.0.1`)* | $4V \to 2V$ spectral-action heat kernel and the photon zero-mass $M_\gamma$ gate |
| **Prior Benchmark [P6]** | `v1.0.0`<br>`10.5281/zenodo.24858803` | Contravariant internal-space cut-and-project window, discrete metric automorphism torus, and strong-field horizon regularization audit | Layer 1 contravariant window ($S^{-1}$), Pisot periodicity, and the $4\mathrm{D}$ photon caliper |

---

### 3. Experiment Code Quick Reference (for Quick Lookup, Not for Reading Straight Through)

So that every measurement table in the book maps one-to-one back to the source code and `.toml` file names, the book keeps short experiment codes, with the naming rules below (the complete list of 37 experiments and 29 `.toml` files is in Appendix A):

* **Core foundational experiments (`v0.1`–`v0.5`)**:
  * **`C-1 / C-2 / C-3`** (Core): the three core tests—`C-1` photon caliper and Pisot window, `C-2` double-wall 3D harmonic tower, and `C-3 / C-3b` $3d/1f$ nuclear orbitals;
  * **`M-1`** (Monopole): the Dirac magnetic monopole and $2I$ sixfold degeneracy;
  * **`G-1 / G-2 / G-3`** (Gravity): SPD metric, weak tidal probe, and self-gravity boson star;
  * **`H-1A / H-1B`** (Higgs): Higgs anti-collapse and 4D/3D discrete Weyl;
  * **`S-1`** (Spacetime / Spectral): 3D quasicrystal real-time wave-packet light cone;
  * **`QG-1 / QG-2A / QG-3A`** (Quantum Gravity): entanglement area law, BMV gravity-induced entanglement, and 3D Euclidean Regge HMC.
* **Advanced package codes (`v0.6`–`v0.9.3`)**:
  * **`A-1`–`A-8` / `B-1`–`B-7` (`v0.6`)**: 15 advanced experiments that push deeper into physics and field theory (covering Meissner screening, the $SU(2)$ hedgehog magnetic monopole, $8V$ Callias zero modes, the $5V$ graviton, the 1D WDW quantum bounce, the adaptive black-hole area law, and more);
  * **`QG-3A / QG-3B` and the four-hard-wall package (`v0.7`)**: 3D Euclidean Regge $+ R^2$ dynamical HMC (`QG-3A`), dynamical Regge one-loop Collins (`QG-3B`), and the dynamic double wall / chiral quench / frequency-tower RGE for Hard Walls 1–4;
  * **Route A package (`v0.8`, see Chapter 9)**: two-loop `SM + σ + N_R` RGE and IR experimental constraints, $s$-wave unitarity / 3D Sobol / 1-loop EWPO scans, direct LHC $hh/ZZ$, and the 3D $D_6$ electroweak bubble wall (strong first-order phase transition);
  * **Route B package (`v0.9` / `v0.9.1` precision-tuned, see Chapter 10)**: the radion trace-anomaly spectral scalpel and the geometric-frequency acoustic universe (spectral-dimension flow, 3D $D_6$ double-wall Gaussian filter);
  * **`QG-4A` / `QG-4B` (`sim-v0.9.2`, 4D Lorentzian dual-track quantum gravity, see CH08 Continuation)**: QG-4A is the canonical WDW coupled chord, and QG-4B is the complex thimble; the two routes are complementary, and the full criteria and numerical values are given in CH08B.
  * **High-energy UV Island 1 / Island 2**: two dynamical-double-wall starting regions at the high-energy cutoff that pass the PSI/ILL neutron red line and zero-Landau-pole screening ($\Lambda_{\mathrm{UV}} \approx 8.94\times 10^{17}$ and $1.67\times 10^{18}\,\mathrm{GeV}$; Island 1's double-wall scale $M_{\mathrm{KK}} = 1.9166\times 10^{17}\,\mathrm{GeV}$ is also the only physical energy scale at which `QG-4A` can directly pluck the 4D Planck chord in double precision);
  * **Route A vs. Route B**: two strictly mutually exclusive branches of BSM phenomenology—**Route A** (`v0.8`) is a renormalizable fundamental real scalar singlet (running up to the $10^{18}\,\mathrm{GeV}$ UV island, in tandem with the `v0.9.2` unwarped high-energy double wall), and **Route B** (`v0.9.0/1`) is a dimension-$5$ warped-gravity breathing-mode EFT (the radion trace-anomaly spectral scalpel).
  * **Legacy work-package aliases (still used in the source code)**: `H-1C` = `A-1`, `M-2` = `A-4`, `QG-2C` = `A-3`; they appear only in some source-code comments, and the main text uses the primary codes.

---

### 4. Engineering Codes and Plain-Language Equivalents (Check Here First When Stuck)

This book grew out of a simulator that is still running. So that every number can be traced back to the source code and original data tables, the main text retains some engineering codes; the table below translates them into plain language and notes where each comes from. In addition, the book does not reprint large scan tables: in-book tables are numbered "Table X-Y," and tables in the original results/*.txt files are always labeled "external Table" (for example, external Table 3B; the path is given at the end of each section). Each section names its corresponding file at the end, and everyday abbreviations are collected in Appendix B §B.5.

| Term in the Book | Plain-Language Explanation | See Also |
| :--- | :--- | :--- |
| **Prior benchmarks [P2]–[P6]** | Prior public preprints inherited by this project; earlier drafts abbreviated them as `Paper 3B`, `Paper 4`, and `Paper 5`—that is, **[P3B], [P4], [P5]** | "2. Cross-Reference Table of Prior Public Research" on this page |
| **SSOT (frozen benchmark constants)** | Single Source of Truth: benchmark constants that are frozen and can no longer be changed, strictly partitioned from "exploratory candidate targets" | Appendix B §B.2 |
| **The three rulers** | First ruler = the spatial scale (photons / fermions, `C-1`); second ruler = matter, nucleon, and electromagnetic-topology scales (`C-3` / `C-3b`, `M-1`); third ruler = quantum gravity (the Layer 3 `QG` series, including the `QG-4A` / `QG-4B` dual tracks) | Chapters 1, 5, 7, 8B; this page |
| **Exploratory candidate targets** | Parameters or target regions that are not yet frozen and remain exploratory | Appendix B §B.2 |
| **`Pos-1000` / `Neg-1000`** | The two 1000 GeV benchmark solutions in Chapter 9 §9.3 (rows 5 and 6 of the original results file `results/w8_2_sm_bsm_scan/tables.txt`, formerly called `Row #5` / `Row #6`; also listed again in external Table 1 of `results/w8_4_mps_o5_probe/tables.txt`): `Pos-1000` is the positive portal ($m_\sigma=1000$ GeV, $\sin\theta=+0.1100$), `Neg-1000` is the negative portal ($m_\sigma=1000$ GeV, $\sin\theta=-0.1125$), and both have $\lambda_\sigma=0.18$ | Chapter 9 §9.3 |
| **Convention I** | This project's sole convention for the Higgs–singlet potential coefficients (the Chamseddine–Connes convention); for the $2\times$ / $4\times$ conversion relative to the mainstream literature, see Appendix B | Appendix B §B.3 |
| **Zone A / Zone B** | Zone A = the physics core with zero external dependencies and `unsafe` forbidden (`sim-core`, `sim-geom`, `sim-fields`, `sim-oracle`); Zone B = the execution and search layer (`sim-search`, `sim-cli`) | Chapter 12 §12.2 |
| **Gate 1–6** | Six automated gates: 1, zero dependencies; 2, `unsafe` forbidden; 3, compile-time isolation of blind tests; 4, historical-isolation scan; 5, safeguards against retracted literature; 6, quality regression lock | Chapter 12 §12.4 |
| **Hard Walls 1–4** | The four open hard walls: Hard Wall 1, dynamically coupled double wall; Hard Wall 2, chiral CP quench; Hard Wall 3, frequency-tower RGE; Hard Wall 4, 4D Lorentzian sign problem and electroweak hierarchy (not to be confused with the geometric double-wall branes) | Chapter 11 |
| **Island 1 / Island 2** | Two starting regions at the high-energy UV boundary that pass the PSI/ILL neutron red line and zero-Landau-pole screening | Section 3 on this page, Chapters 7, 9, and 10 |
| **Tier A / B / C** | Evidence grading: A = measured numerical values + Lean 4 machine proofs; B = conditional predictions falsifiable by 2026–2035 experiments; C = open conceptual hypotheses | Chapter 1 §1.5, Appendix D |
| **`v0.8-W1` etc. / Wave** | Development-wave labels: `v0.8` Route A, `v0.9` Route B, `v0.9.2` 4D Lorentzian; `W1` / `W2` are only sub-work-package numbers within that wave, not physical quantities | Chapter 12, Appendix A |
| **False green / tripwire / thin wiring** | False green = a false-positive result in which a test appears to pass but the physics is distorted; tripwire = an automated error-prevention check; thin wiring = a thin wrapper layer that only dispatches parameters and does not duplicate the physics formulas | Chapter 12 |
