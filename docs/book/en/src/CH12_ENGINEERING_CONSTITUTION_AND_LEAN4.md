# Chapter 12: Let the Program Prove Itself — Zero-Dependency Engineering Discipline and Lean 4 Formalization

The preceding chapters persuade through numbers, equations, and experiments. This chapter answers a different question: what makes these results re-runnable, auditable, and safe from quietly going bad? We will open the hood and see how the zero-dependency boundary, automated gates, version fingerprints, and Lean 4 formalization work together.

> **Learning objectives for this chapter**:
> 1. **The Zone A / Zone B purity firewall and dependency inversion**: Why do the 4 core crates strictly require **0 external dependencies** and **`#![forbid(unsafe_code)]`**, yet still achieve native BLAS/LAPACK speed on Apple Silicon?
> 2. **The zero-dependency high-performance computing base**: How do flat zero-allocation Voronoi ($23{,}913$ points in only `0.212 s` <!-- num-ok -->), the 5-file zero-dependency sparse engine, and the 29 thin-wiring `.toml` Playgrounds work together?
> 3. **The six automated gates (`check_zone_a_zero_dep.sh`) and the `VERIFIED_TREE_SHA` contract**: How does the computer automatically block dependency contamination, blind-test leakage, unsafe code, and numerical drift on every commit?
> 4. **The Lean 4.36.0 zero-Mathlib / zero-`sorry` formalization philosophy (11 modules / 100 theorems / 45 anchors)** <!-- num-ok -->: Why does avoiding the huge Mathlib and proving only with pure-integer polynomials and `decide` / `grind` give floating-point physics code its strongest safeguard?
> 5. **Even this manual has automatic tripwires**: How do `mdBook` and `check_book_numbers.py --strict` keep the entire manuscript permanently in sync with the 37 measured-experiment tables!

---

## 12.1 Plain Intuition: Why Must a Theoretical-Physics Simulator Be Built on an Aerospace-Grade Software Constitution?

Writing a 10-page numerical-experiment script is easy: throw together 300 lines of Python, and half a day later you have pretty plots. But if you want to pack **37 experiments spanning atomic nuclei, magnetic monopoles, dynamical Regge gravity, two-loop Higgs RGE, and higher-dimensional gravitational shadows** into one repository, and have any demanding physicist or engineer anywhere reproduce them to the 14th decimal place with one click three years later, you immediately run into four common engineering risks:

1. **Dependency hell and supply-chain drift**: The moment a third-party scientific-computing package bumps a minor version and the underlying linear algebra or random-number order changes slightly, the bit-level locks of a dozen golden experiments all shatter.
2. **Regression: "fix experiment B while quietly breaking experiment A"**: While developing the `v0.8` Higgs or the `v0.9` Radion, an accidental change to the underlying Voronoi or sparse matrix might go unnoticed; no one may realize that the photon mass of the 4D photon caliper and Pisot lock (`C-1`), or the Dirac magnetic monopole and 2I sextet (`M-1`), had already drifted off half a year earlier.
3. **Unconscious "tuning parameters while looking at the answer" (peeking bias)**: If blind-test data and search algorithms live in the same compilation unit, developers can be contaminated by Cargo Feature Unification without even realizing it.
4. **Copying a formula with the wrong sign**: When a Lagrangian is copied from the blackboard into Rust code, a dropped minus sign, a wrong $2\times$ factor, or a negative-kinetic-energy ghost accidentally introduced in some limit (for example, $Z^2 \le 0$) is often very hard to catch with purely numerical tests.

The engineering constitution of `e8-simulator` (frozen at `docs/sim/source/architecture_v1_9_0.md`, corresponding to Cargo workspace `0.9.3` <!-- num-ok -->) was written to handle precisely these four risks.

### 12.1.1 The Order of This Chapter: Boundaries, Gates, Formalization

This chapter adds no new physics experiments; it walks through three layers of checking:

* **Boundaries first** (next section): what Zone A and Zone B each own, why the core dependencies must be zero, and how hardware acceleration stays outside the boundary through trait inversion.
* **Gates next** (the section after): how the six automated checks block dependency contamination, blind-test leakage, and regression drift, and how `VERIFIED_TREE_SHA` pins a version once it passes.
* **Formalization and manuscript checks last**: how the 11 Lean modules, 100 theorems/lemmas, and 45 Rust anchors line up; `check_book_numbers.py` then ties the prose back to the original results tables.
* **The version chronology and self-check** close the chapter.

---

## 12.2 The Zone A / Zone B Purity Firewall and Dependency Inversion (Pragmatic DDD + DOD: Domain-Driven Design and Data-Oriented Design)

The full Cargo workspace (requiring Rust `1.78+`, `edition = "2021"` <!-- num-ok -->) comprises **6 crates**, with a **Zone A / Zone B firewall** drawn through the middle and guarded by automated gates:

```text
+---------------------------------------------------------------------------------------------------------------------------------+
|  Zone A: pure auditable physics core (strictly 0 external deps, #![forbid(unsafe_code)], no stdout/stderr I/O)                  |
|  ├── sim-core     : dimension types, partition constants (frozen constants vs. exploration targets), parameters, 104B .e8bin,   |
|  │                   solver Traits (Hermitian/Symmetric/Gemm/Svd)                                                               |
|  ├── sim-geom     : D6->H3 cut-and-project, flat zero-allocation Voronoi, SPD MetricSqrt (g=S^2),                               |
|  │                  Flat/Conformal/Diagonal/General DEC, purely intrinsic Layer 3 regge/                                        |
|  ├── sim-fields   : Wilson-Dirac (2V chiral halving), 4D photon caliper, pure Rust reference solver,                              |
|  │                  5-file zero-dependency sparse engine sparse/{mod,csr,lanczos,chebyshev,pcg}.rs                              |
|  └── sim-oracle   : two-loop RGE reference, exact (pi/4) proton decay, NuFIT 6.0,                                               |
|                     optional blind-test safe feature `blind-eval` (strictly off by default!)                                    |
+----------------------------------------------------------------+----------------------------------------------------------------+
                                                                 | dependency inversion (ComputeBackend Trait injection)
+----------------------------------------------------------------v----------------------------------------------------------------+
|  Zone B: declarative executor, bounded parallelism, precise hardware acceleration, 37 experiments and 29 Playground templates   |
|  ├── sim-search   : ComputeBackend, zero-dependency TOML parser, SuiteSpec (22-entry whitelist),                                |
|  │                  3 bounded thread pools, .e8ckpt, Accelerate FFI acceleration, .vtu export,                                  |
|  │                  suites/ (29 physics suite modules, covering all experiments from v0.5 -> v0.9.3)                            |
|  └── sim-cli      : thin-shell command line (run/list/doctor/inspect/export/smoke/blind-gate);                                  |
|                     the only legal workspace location enabling `sim-oracle/blind-eval`, with a SHA-256 fingerprint lock         |
+---------------------------------------------------------------------------------------------------------------------------------+
```

### 12.2.1 Safety and Dependency Whitelist Matrix for Each Crate

| Crate | Zone | `unsafe` permission | Internal crates allowed as dependencies | External crate and feature red lines |
| :--- | :---: | :---: | :--- | :--- |
| **`sim-core`** | Zone A | **`forbid`** | None | **Strictly `0` external dependencies (including `normal, dev, build`)** |
| **`sim-geom`** | Zone A | **`forbid`** | `sim-core` | **Strictly `0` external dependencies** |
| **`sim-fields`** | Zone A | **`forbid`** | `sim-core`, `sim-geom` | **Strictly `0` external dependencies** |
| **`sim-oracle`** | Zone A | **`forbid`** | `sim-core` | **Strictly `0` external dependencies**; defines `[features] blind-eval = []` (off by default) |
| **`sim-search`** | Zone B | `deny` (locally allowed only in the audited `accel/accelerate_ffi.rs`) | `sim-core`, `sim-geom`, `sim-fields`, `sim-oracle` (**strictly forbidden to enable `blind-eval`**) | Only `rayon` allowed; optional `accel-accelerate` (system framework, zero third-party crates) and the `accel-cusolver` skeleton |
| **`sim-cli`** | Zone B | `deny` | all workspace crates (**the only place in the entire repository legally enabling `sim-oracle/blind-eval`**) | Uses Rust `std` only (including a pure-Rust SHA-256 blind-test fingerprint lock) |

### 12.2.2 Trait-Based Dependency Inversion: How Do We Get Both Auditable Pure Rust and Full Native BLAS/LAPACK Speed?

The moment a scientific code plugs in a C/Fortran LAPACK accelerator library, its whole core is glued to `unsafe` FFI and platform dependence, and it will not compile on another machine.

The `e8-simulator` solution is clean and direct:
1. In Zone A, `sim-core` defines four purely mathematical traits: `HermitianEigensolver`, `SymmetricEigensolver`, `ComplexGemmEngine`, `ComplexSvdEngine`;
2. In Zone A, `sim-fields` provides 100% pure-Rust, zero-dependency golden reference implementations (Jacobi / QR / matrix multiplication), ensuring that **the whole system compiles directly and passes every test on any machine without BLAS (even in a future WebAssembly browser!)**;
3. In Zone B, `sim-search` uses the single unified factory `ComputeBackend::select()`; when `--features accel-accelerate` is enabled, it injects Apple's system-native `Accelerate` FP64 `zheevd_` / `dsyevd_` / `zgemm_` / `zgesdd_` (MRRR = Multiple Relatively Robust Representations, a high-precision symmetric-eigenvalue algorithm; permanently opt-in, with a robust divide-and-conquer default) seamlessly into the Zone A algorithms. Zone B has only one audited `unsafe` site, `src/accel/accelerate_ffi.rs`, annotated line by line with `// SAFETY:` invariants!

### 12.2.3 Code Hygiene and the Purely Additive Evolution Iron Rule

To keep the project from bloating out of control as versions accumulate, the constitution sets four hard quality red lines:
* **Single-file line-count red line**: Early modules were held strictly to `< 1,000` lines, and every module added in `v0.7`, `v0.8`, and `v0.9` must remain at **`< 750` lines** after `cargo fmt` (forcing a clean split of responsibilities, as when `cw8` was divided into `higgs_inputs` / `singlet_beta` / `singlet_rge` / `ewpo_sobol` / `sm_bsm_scan` / `fopt_potential` / `d6_fopt`).
* **No panics, no unexpected stdout/stderr printing in library code**: All library hot paths forbid `.unwrap()` / `.expect()` and `println!` / `eprintln!`; every numerical anomaly, dimension mismatch, or simplex degeneracy is returned as a typed error (`GeomError` / `FieldsError` / `SuiteError` / `ReggeError`).
* **First-class comparison meshes**: `MeshKind::{D6, CubicZ3, PoissonVoronoi}` variants are constructed through a unified interface (with deterministic seeds), so every experiment that claims a quasicrystal advantage has a fair comparison.
* **Zone A zero-breakage evolution record**:
  * `v0.6`, across all 15 experiments, added only 1 wrapper `snapshot_from_full_dec` to Zone A, purely additively;
  * `v0.7` added only 4 files `sim-geom::regge` to Zone A, purely additively (without changing a single line of the existing `lattice.rs` / `engine.rs`);
  * **`v0.8` in all three waves (7 modules), the `v0.9` public closing wave (2 modules), and `v0.9.2` (the 4D Lorentzian double line) all stayed at strictly 0 changed lines in Zone A; the `v0.9.3` `OP-MPS-01` diagnostic likewise keeps Zone A at 0 changed lines and adds no new templates!**

---

## 12.3 The High-Performance Base and the Unified Playground Experiment Logbook

### 12.3.1 Three Core Engineering Weapons
1. **Fully flat zero-allocation Voronoi (`sim-geom/src/lattice.rs`)**: Using the double-buffered `VoronoiScratch` + `FlatConvexPoly`, a CSR 3D spatial hash grid, AABB bounding-box rejection, the `!any_outside` zero-write early exit, and 5-interval `atan2`-free cap-face sorting, it achieves in pure safe Rust:
   * $V = 10{,}489$: `0.091 s`; $V = 14{,}281$: `0.120 s`; $V = 23{,}913$: `0.212 s` <!-- num-ok -->, with `voronoi_divergence_error < 1e-14`.
2. **Zone A zero-dependency sparse engine (`sim-fields/src/sparse/`)**: 5 files (`< 800` lines) covering `u32` CSR (`CsrReal` / `CsrComplex`), preconditioned Block Davidson / Thick-Restart Lanczos, a zero-allocation SoA Chebyshev real-time evolver, and warm-start Jacobi-PCG; 4 independent sparse-difference audit locks (`sparse_audit_locks.rs`) lock bit-for-bit consistency with the dense reference solution.
3. **Deterministic experiment logbook and zero-dependency 3D visualization**:
   * Each time an experiment runs through `sim-cli run --spec <toml> --out-dir <dir>`, the system automatically writes a complete reproducible package: `tables.txt` (measured data), `spec.snapshot.toml` (input-parameter snapshot), and `run_manifest.json` (containing `git_commit`, `spec_sha256`, `backend`, `wall_seconds`, and SHA-256 fingerprints of the output files);
   * `sim-search::vtu` uses only the standard library to write ParaView / PyVista-compatible ASCII XML UnstructuredGrid files (`.vtu` and time-series `.pvd`), accompanied by `scripts/viz_vtu.py`, which has no required dependencies (pure Python `stdlib` can print field-wide statistics; once `numpy/matplotlib` is installed, it automatically outputs 3D point-cloud color plots).

### 12.3.2 The 29 Thin-Wiring `.toml` Playgrounds (Zero Duplicated Physics Code)
`crates/sim-cli/src/playground.rs` strictly follows the "Thin Dispatch" principle — it contains **not a single line of physics formulas**; it only parses `experiments/*.toml` (the repository holds **29 templates**: 7 core + 11 `v0.6` + 4 `v0.7` + 3 `v0.8` + 2 `v0.9` + 2 `v0.9.2`, dispatched through `V06_SUITES`, the 22-entry suite-whitelist constant of the `v0.6` generation), directly calls the public functions of `sim_search::suites::*`, and formats the output. The complete quick-reference procedure for all 37 experiments and 29 templates will be listed in full in **Appendix A**.

---

## 12.4 The Six Automated Gates (`check_zone_a_zero_dep.sh`) and the `VERIFIED_TREE_SHA` Contract

Verbal promises alone do not maintain engineering quality. `e8-simulator` has written all constitutional rules into a single automated gate script, **`scripts/check_zone_a_zero_dep.sh`**, supporting a fast incremental development mode (`--delta <base>`), a static-only mode (`--static-only`), and a full sealing mode (`--full`):

| Gate | Name | Automated checks and safeguard purpose |
| :---: | :--- | :--- |
| **Gate 1** | **Zone A zero-external-dependency lock** | Runs `cargo tree --edges normal,dev,build` on `sim-core/geom/fields/oracle`; it fails immediately if any non-workspace external crate appears! |
| **Gate 2** | **Zone A strict no-`unsafe` lock** | Verifies that the root file of each of the four Zone A crates begins with `#![forbid(unsafe_code)]`, and scans the whole of Zone A for zero `unsafe` keywords. |
| **Gate 3** | **True blind-test compile-time isolation, fourfold lock** | Guards completely against Cargo Feature Unification: scans to confirm that only `sim-cli` may enable `sim-oracle/blind-eval`; independently runs `cargo check -p sim-search --all-targets` to ensure it compiles without `blind-eval`; runs `cargo test -p sim-oracle` without the feature; then confirms that the closed and opened configurations agree. |
| **Gate 4** | **Clean historical-isolation scan** | Statically scans all repository code, comments, documentation, and templates to ensure absolute isolation from identifiers of previously archived, unrelated old work, keeping the project boundary clean. |
| **Gate 5** | **Retracted-literature safeguards + Zone A no-printing lock** | Locks the early benchmark [P5] to the current `v2.0.1` (DOI `10.5281/zenodo.24791749`)<!-- num-ok -->, intercepts any misquotation of retracted old-version numbers, and scans Zone A for zero `println!`/`eprintln!`. |
| **Gate 6** | **Quality and whole-workspace regression locks** | In order, forces passing of `cargo fmt --check`, `RUSTDOCFLAGS=-D warnings cargo doc`, `cargo test --doc`, `cargo clippy --workspace --all-targets -D warnings` (0 warnings), and the whole-workspace test suite (including the **25 centralized numerical audit locks** `numerical_audit_locks.rs`, 4 sparse-difference locks, all suite unit locks, and `sim-cli --test tools`)! |

**The `VERIFIED_TREE_SHA` single-verification contract**:
Every time `--full` passes 6/6 green, the script prints the unforgeable fingerprint `VERIFIED_TREE_SHA = git rev-parse HEAD^{tree}` of the current Git tree snapshot and records it permanently in the annotated tags (`sim-v0.1.0–sim-v0.5.0, sim-v0.6.0` $\to$ `sim-v0.7.0` $\to$ `sim-v0.8.0` $\to$ `sim-v0.9.0` $\to$ `sim-v0.9.2` $\to$ `sim-v0.9.3`) and in `docs/sim/CHANGELOG.md`. Anyone who checks the tree fingerprint can be 100% certain that the source code in hand is the original version that passed all six gates!

---

## 12.5 Lean 4.36.0 Formal Verification: 11 Modules, 100 Theorems, and 45 Rust Anchors

This is the signature design of `e8-simulator`, the one that most impresses formal-verification researchers and theoretical physicists: in `lean/E8Simulator/` we built, with **`leanprover/lean4:v4.36.0`** <!-- num-ok -->, a machine-proof library of **11 independent modules, 100 theorem/lemma declarations, and 45 Rust anchor markers (corresponding to 43 distinct theorem names)**.

### 12.5.1 Why Deliberately Zero Mathlib, Zero `sorry`, Zero `native_decide`?

Many developers seeing our Lean files for the first time wonder: "*Why not import Mathlib and write proofs using the real numbers `Real`, instead of deliberately using only `Std` and pure-integer polynomials?*"

Three carefully weighed engineering and mathematical reasons underlie this:
1. **Very fast compilation and zero dependency lock-in**: Free of Mathlib, with its millions of lines and tens of minutes of compilation, a clean `lake build` from scratch takes only seconds, fully aligned with the Zone A zero-dependency philosophy!
2. **Eliminating the circular argument of "using floating point to prove floating point," and closing the `native_decide` compiler-trust loophole**:
   * Our proofs deliberately forbid `sorry`, `admit`, custom `axiom`, and `native_decide`, the last of which hands computation to an unverified compiler;
   * Instead, we clear denominators in the key physical equations and use algebraic constraints such as $c^2 + s^2 = 1$ to turn them into **pure-integer polynomial identities**, from which Lean 4's built-in `decide` and `grind` tactics produce ironclad proofs that rely only on the three standard foundational axioms (`propext`, `Classical.choice`, `Quot.sound`)!
3. **1-to-1 source anchoring against drift (`scripts/check_lean_anchors.sh`)**:
   If a proof is written in file A and the code in file B, then after half a year the two will have drifted apart. So directly above each protected Rust physics expression we place an exact comment anchor:
   ```rust
   // Lean4-Anchor: E8Simulator.RadionConformal.conformal_xi_six_eliminates_ghost_factor
   ```
   The automated script `scripts/check_lean_anchors.sh` does the following on every run: (1) statically confirms 0 `sorry/admit/axiom/native_decide`; (2) dynamically runs `#print axioms` through `CheckAxioms.lean` to confirm **0 `sorryAx` / 0 `ofReduceBool` / 0 `trustCompiler`**; (3) cross-checks every `// Lean4-Anchor:` in the repository's Rust code against the compiled Lean theorem names for an **exact 1-to-1 match**!

### 12.5.2 Overview Table of All 11 Modules, 100 Theorems, and 45 Rust Anchors (a plain-language index of every theorem is in Appendix C)

| # | Lean 4 module | Introduced in | Core physical and mathematical structure locked | Theorems/lemmas |
| :---: | :--- | :---: | :--- | ---: |
| **1** | `HarmonicTower.lean` | `v0.5` | 3D double-wall harmonic-tower degeneracy $(n+1)(n+2)/2$ and the integer tower invariant linking the double-wall 3D harmonic frequency tower to the two-loop RGE (`C-2`) | 5 |
| **2** | `ChiralHalving.lean` | `v0.5` | $4V \to 2V$ chiral-block off-diagonal transformation and the $H_W^2 = \mathrm{diag}(A^\dagger A, A A^\dagger)$ spectral duality | 24 |
| **3** | `PisotPeriodicity.lean` | `v0.5` | $D_6$ parity conservation, invertibility of the golden dilation $M_\phi \in GL(6,\mathbb{Z})$, and orthogonal-norm conservation | 10 |
| **4** | `MetricRuler.lean` | `v0.5` | SPD square-root covariance, conformal DEC scaling laws, and the **dual-dimension discrete Weyl identity** (handling $\xi_4 = \frac{1}{6}$ and $\xi_3 = \frac{1}{8}$ at once) | 10 |
| **5** | `GroupRepresentations.lean` | `v0.5` | $O/I/2O/2I$ conjugacy-class sum-of-squares, $I_h$ forbidding $2p$–$1f$ mixing, and the six-dimensional $j = 5/2$ irreducibility of $2I$ | 11 |
| **6** | `MonopoleGauge.lean` | `v0.5` | Dirac magnetic-monopole $U(1)$ gauge equivalence and the topological condition for integer magnetic-charge string invisibility | 5 |
| **7** | `QuantumGravity.lean` | `v0.6` | Exact cancellation of the BMV semiclassical phase vs. survival of quantum entanglement, the Williamson positive-definiteness discriminant, the $\psi_c^* = \frac{5}{4}$ global peak, and spin-$2$ $45^\circ$ helicity | 19 |
| **8** | `ReggeGeometry.lean` | `v0.7` | Regular tetrahedron $\det(2G) = 4$, Schläfli symmetry determinant, double-wall characteristic polynomial, and the **exact Whitney tetrahedral $\mathrm{curl}(\mathrm{grad}) \equiv 0$** | 4 |
| **9** | `HiggsSinglet.lean` | `v0.8` | Convention I trace/determinant, Cauchy interlacing sign law (locking the `95 GeV` negative shift), $\kappa_\lambda$ with exact $m_\sigma^2$ cancellation, the $O(5)$ two-loop `26 / -348`, and the unitarity eigenvalues `7, 2` | 4 |
| **10** | `RadionConformal.lean` | `v0.9` | **Exact ghost elimination at $\xi = \frac{1}{6}$ ($Z^2 = 1$)**, cleared-denominator determinant, the QCD/QED trace-anomaly low-energy lock `23 / -80`, and the higher-dimensional normalization $2(d_\perp+2)N = d_\perp D$ | 4 |
| **11** | `LorentzianChord.lean` | `v0.9.2` | Bianchi IX Taub potential non-negativity, DeWitt symplectic Wronskian conservation, Halliwell saddle-point quartic factorization, and **Lefschetz thimble phase invariance** | 4 |

The theorem/lemma counts of the 11 modules sum to **100**. The 45 Rust anchor markers found by `scripts/check_lean_anchors.sh` correspond to **43** distinct theorem names: `E8Simulator.QuantumGravity.pure_gaussian_symplectic_similarity` and `E8Simulator.ChiralHalving.caliper_gamma4_diag_and_beta_offdiag` are each anchored twice, while the other 41 appear once each.

---

## 12.6 The Manual Itself Has Automatic Checks: `mdBook` + `check_book_numbers.py`

To keep this `e8-simulator` manual from ever becoming a stale document where "the code changed but the book still prints the old numbers," we have also installed a set of automated quality tripwires for the manuscript itself (located in `docs/book/` and `scripts/`):

1. **`mdBook` e-book build (`docs/book/book.toml`)**: With `language = "en" (or "zh-TW" for the Traditional Chinese edition)` and `mathjax-support = true`, one `mdbook build docs/book` compiles all 12 main chapters, 3 standalone companion chapters, and 4 appendices into a static website with instant full-text search and LaTeX math rendering.
2. **Automated numerical-consistency tripwire (`scripts/check_book_numbers.py`)**:
   * **Single source of truth**: Automatically loads the 28 `results/*/tables.txt` files across the repository and 225 Rust `pub const f64` physical constants;
   * **Dual-syntax scanning**: Parses ordinary decimals, scientific notation (`3.23e-19`), and LaTeX scientific notation (`3.23\times 10^{-19}`) in the manuscript, skipping fenced code blocks and low-precision integers, and checks the magnitudes against them with a relative error $\le 0.5\%$ <!-- num-ok -->;
   * **One-click strict mode (`scripts/build_book.sh --strict`)**: If any measured number in the book has a mistyped digit (and is not in `docs/book/number_whitelist.txt` or exempted by an inline num-ok HTML comment), the script immediately aborts the build with a nonzero exit code!
3. **Engineering boundaries (tripwires are not formal proofs)**:
   * Lean 4 proves **exact algebraic/topological identities**; it does not guarantee that IEEE-754 floating-point rounding will not overflow — that is covered by the 25 centralized Rust numerical audit locks and hundreds of suite unit tests;
   * `check_book_numbers.py` is an efficient **transcription-error tripwire** (it compares magnitudes across repository tables while ignoring signs, and cannot replace a physics reviewer's checks on units and physical conventions), but combined with our five-stage writing discipline it greatly reduces manuscript typos!

---

## 12.7 Development History and Version Chronology (v0.1 → v0.9.3)

The book's content grew step by step with the versions: first the foundation of discrete geometry and the four-rung quantum ladder, then Standard Model high-energy phenomenology, and finally 4D Lorentzian quantum gravity. The table below collects the development waves of every version in one place (when version numbers such as `v0.8` or `v0.9.2` appear in the prose, they refer to the milestones in this table; the prose is primarily physical narrative, while Appendix A and some code-reference tables still retain the original work-package labels (such as `v0.8-W1`) for traceability):

| Version | Main content (physics and engineering) | Representative experiments / codes | Corresponding chapters |
| :--- | :--- | :--- | :--- |
| `v0.1`–`v0.5` | Two-layer scale-free regulator (Layers 1–2) and the four-rung quantum ladder (Q1–Q4a/b); the first three mathematical engines (DEC, sparse spectral evolution, and Gaussian symplectic geometry); Lean 4 foundational 6 modules | `C-1`, `C-2`, `C-3`, `M-1`, `G-1`–`G-3`, `H-1A`, `H-1B`, `S-1`, `QG-1`, `QG-2A` | Chapters 1–8 |
| `v0.6` | Advanced suites: Meissner screening, hedgehog magnetic monopole, Callias topological zero mode, spin-2 graviton, 1D WDW quantum bounce, BMV gravitational entanglement; Lean adds `QuantumGravity.lean` | `A-1`–`A-8`, `B-1`–`B-7` | Chapters 5–8 |
| `v0.7` | Layer 3 intrinsic dynamical Regge and the four open hard walls (Hard Walls 1–4): dynamical double wall, chiral CP quench, frequency-tower RGE, one-loop Collins; Lean adds `ReggeGeometry.lean` | `QG-3A`, `QG-3B` | Chapters 4, 7, 11 |
| `v0.8` | Route A: renormalizable fundamental real scalar singlet — two-loop RGE and the IR experimental constraints, s-wave unitarity, 3D Sobol and 1-loop EWPO, direct LHC $hh/ZZ$ and the 3D $D_6$ electroweak bubble wall; Lean adds `HiggsSinglet.lean` | Two-loop singlet RGE / validation scan / electroweak phase-transition suites | Chapter 9 |
| `v0.8.1` (refinement patch) | Recalculation of the LZ nucleon reduced mass and the CERN YR4 heavy-Higgs table; does not change the `sim-v0.8.0` tag; updates the Chapter 9 truth values and No-Go verdicts | — | Chapter 9 |
| `v0.9` (`v0.9.1` refinement) | Route B: the trace-anomaly spectral scalpel and geometric-frequency acoustic universe of the warped gravitational-shadow Radion (spectral-dimension flow, double-wall Gaussian filtering); Lean adds `RadionConformal.lean` | Trace-anomaly spectrum / acoustic-universe suites | Chapter 10 |
| `v0.9.2` | 4D Lorentzian dual-track quantum gravity: canonical WDW coupled chord (`QG-4A`) × zero-Wick-rotation Picard–Lefschetz complex thimble (`QG-4B`), complementary on the two tracks (the 4-DOF canonical chord and the 1-DOF isotropic complex thimble each satisfy their corresponding WDW equation, `res_WDW <= 1.716e-9`); Lean adds `LorentzianChord.lean` (11 modules, 100 theorems, 45 anchors) | `QG-4A`, `QG-4B` | Chapter 8 · Continuation |
| `v0.9.3` | Route A $M_{\mathrm{PS}}$ parent-group ancestry diagnostic: the `OP-MPS-01` two-loop RGE audit (`O(5)` best gap `0.03375`–`0.05216`, trans-Planckian solutions excluded); no new Lean modules (stays at 11 modules / 45 anchors), no new indexed experiments (37) | `OP-MPS-01` | Chapter 10 · Continuation (`CH10B`), Chapter 11 |

---

## 12.8 Self-Check After Reading This Chapter

1. **Why does Zone A strictly keep 0 external dependencies and `#![forbid(unsafe_code)]`, yet still enjoy hardware acceleration?** — Through trait-based dependency inversion in `sim-core`, the optional `Accelerate` FFI is isolated in Zone B's single audited file `accelerate_ffi.rs`, keeping the core physics engine forever pure, free of supply-chain risk, and compilable across platforms.
2. **In the six automated gates, what exactly does Gate 3's "anti-Feature-Unification" prevent?** — It prevents Cargo from accidentally spreading `sim-oracle/blind-eval` to `sim-search` when compiling the whole workspace, ensuring that all physics search algorithms literally "cannot see" the blind-test target values at compile time.
3. **Why does Lean 4 choose zero Mathlib, pure-integer polynomials, and zero `native_decide`?** — It buys second-scale compilation and zero external dependencies, and ensures that every physical algebraic lock (such as discrete Weyl, Whitney $\mathrm{curl}(\mathrm{grad})\equiv 0$, the $\kappa_\lambda$ cancellation, and $Z^2 \equiv 1$) depends only on Lean's minimal foundational axioms and is permanently locked 1-to-1 to the Rust code through `// Lean4-Anchor:`.

> **Closing of Part V and preview of the four hands-on appendices**: Congratulations on finishing all **twelve main chapters and three standalone companion chapters** of *Regulators, Wavefunctions, and the Geometric-Frequency Universe: A Complete Mathematical and Physical Manual with Machine-Checked Algebraic Invariants in Lean 4 for `e8-simulator`*! The final four tool appendices will put the whole simulator in your hands:
> * **Appendix A**: One-click operating manual for the 37 experiments and 29 `.toml` files, plus a 3D `.vtu` rendering guide;
> * **Appendix B**: Master tables of the book's notation, physical constants, the frozen-benchmark versus exploratory-candidate-target partition, and Convention I conversions;
> * **Appendix C**: Lean 4.36.0 formalization index — 11 modules, 100 theorems, and 45 Rust anchors;
> * **Appendix D**: The 15 questions most often put to us by computational physics, high-energy phenomenology, quantum gravity, and the open-source community!
