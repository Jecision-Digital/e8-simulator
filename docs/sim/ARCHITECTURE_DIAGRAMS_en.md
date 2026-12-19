# Architecture and Call-Flow Diagrams Overview

> Version marker: **v1.9.0** (`sim-v0.9.3` public release: the `sim-v0.9.2` architecture + the `v0.9.3` OP-MPS-01 diagnostic and reproducibility revisions); aligned with the sealed `sim-v0.9.3` state; all v0.6 → v0.9.2 releases are signed off, with 29 Playground templates, 22 SuiteSpec kinds, 25 audit locks, Lean 11 modules / 45 anchors, and the OP-MPS-01 diagnostic excluded from the 37-item index. Mermaid can be previewed directly on GitHub and in IDEs.
> Isolation annotations use only "Paper 1 isolated" and "Papers 2–6"; they contain no literature identifiers.

## Figure 1 | Workspace Firewall and Bounded-Context Dependency Graph

```mermaid
flowchart LR
  subgraph ZoneA["Zone A: Pure Core (0 external deps · #![forbid(unsafe_code)] · no stdout)"]
    Core["sim-core<br/>units · constants (SSOT vs Phase14)<br/>params · records · io/solver traits"]
    Geom["sim-geom<br/>Canonical D6 -&gt; H3<br/>Flat Voronoi/DEC · MetricSqrt<br/>regge (v0.7: mod/simplex/complex/action)"]
    Fields["sim-fields<br/>Wilson–Dirac A/B · 2V Chiral<br/>sparse/{csr,lanczos,chebyshev,pcg}"]
    Oracle["sim-oracle<br/>2-loop RGE · proton decay<br/>NuFIT 6.0 · blind vault"]
  end
  subgraph ZoneB["Zone B: Engineering Thin Shell (rayon; external acceleration injected through traits)"]
    Search["sim-search"]
    Backend["backend<br/>ComputeBackend"]
    Pipe["pipeline/*<br/>mod · dedup_keys · canonical_point<br/>stage1_batch · stage2_campaign · stage2_g5_caliper"]
    Suites["suites/* (v0.5 10 lines + v0.6 11 suites + v0.7 9 modules + v0.8 7 modules + v0.9 2 modules + v0.9.2 2 modules)<br/>c2 · c3 · cm1 · cg_metric · cg3<br/>ch1 · ch1b · cs1 · cqg<br/>cw1–cw4 (11 Playground)<br/>cw5_regge_{hmc,hessian,ensemble}<br/>cw6_{double_wall_regge,double_wall_cavity,chiral_quench,chiral_quench_ops}<br/>cw7_{dynamic_tower_rge,regge_collins_oneloop}<br/>cw8_{higgs_inputs,singlet_beta,singlet_rge,ewpo_sobol,sm_bsm_scan,fopt_potential,d6_fopt}<br/>cw9_{radion_spectrum,acoustic_universe}<br/>cw10_{lorentzian_wdw_chord,lefschetz_thimble}"]
    Runtime["runtime<br/>RuntimePools · Checkpoint<br/>StageBudget · ProgressSink"]
    Io["io<br/>.e8bin/.e8meta/.e8mesh<br/>atomic tmp+rename"]
    Hash["hash<br/>SHA-256 (FIPS 180-4)"]
    Accel["accel<br/>Accelerate zheevd/dsyevd<br/>cblas_zgemm · zgesdd"]
    Spec["spec<br/>ExperimentSpec · TomlSubsetLoader"]
  end
  subgraph Cli["sim-cli (Zone B thin shell)"]
    CLI["run --spec<br/>smoke · blind-gate"]
  end
  Core --> Geom
  Core --> Fields
  Geom --> Fields
  Core --> Oracle
  Core --> Search
  Geom --> Search
  Fields --> Search
  Oracle --> Search
  Search --> Backend
  Search --> Pipe
  Search --> Suites
  Search --> Runtime
  Search --> Io
  Search --> Hash
  Search --> Spec
  Search -. "feature accel-accelerate" .-> Accel
  Backend --> CLI
  Pipe --> CLI
  Runtime --> CLI
  Io --> CLI
  CLI -. "sole legal enabler of blind-eval" .-> Oracle
  Accel -. "differential audit vs Zone A golden core" .-> Fields
```

**Design Points**
1. The four Zone A crates depend only on one another, begin with `#![forbid(unsafe_code)]` on their first line, and keep `src/` free of `println!` / `eprintln!`; all external acceleration lives in Zone B.
2. `sim-cli` is the only crate in the workspace that may enable `sim-oracle/blind-eval`; the `sim-search` manifest permanently forbids that feature.
3. `ComputeBackend` is the sole factory through which Zone B obtains the four operator classes; `accel` is only an optional implementation and does not change the calling interface of `pipeline` / `suites`.
4. `pipeline/*` and `suites/*` are bounded contexts within the same crate: the former is the spec-driven execution engine, while the latter includes the 10 v0.5 physics experiments, the 11 v0.6 Playground suites (`cw1` 1, `cw2` 3, `cw3` 4, `cw4` 3), the 9 v0.7 Regge modules (`cw5` 3, `cw6` 4, `cw7` 2, corresponding to 4 newly added Playground suites), the 7 v0.8 phenomenology / FOPT modules (`cw8_higgs_inputs`, `cw8_singlet_beta`, `cw8_singlet_rge`, `cw8_ewpo_sobol`, `cw8_sm_bsm_scan`, `cw8_fopt_potential`, `cw8_d6_fopt`, corresponding to 3 newly added Playground suites), the 2 v0.9 modules (`cw9_radion_spectrum`, `cw9_acoustic_universe`, corresponding to 2 newly added Playground suites), and the 2 v0.9.2 modules (`cw10_lorentzian_wdw_chord`, `cw10_lefschetz_thimble`, corresponding to 2 newly added Playground suites); `sim-fields::sparse` is the five-file sparse engine in Zone A, and `sim-geom::regge` is the v0.7 purely additive Zone A module.
5. Paper 1 is isolated; this framework covers only the discrete geometry and phenomenology of Papers 2–6.

## Figure 2 | `sim-cli run` End-to-End Sequence Diagram

```mermaid
sequenceDiagram
  autonumber
  participant U as User
  participant CLI as sim-cli
  participant L as TomlSubsetLoader
  participant C as ComputeBackend
  participant R as RuntimePools<br/>(geom/sparse/dense)
  participant CK as Checkpoint<br/>(.e8ckpt)
  participant S1 as Stage 1<br/>(Flat Voronoi/DEC)
  participant S2A as Stage 2A<br/>(2V Chiral Gram)
  participant RF as Refine
  participant S2B as Stage 2B<br/>(G5 + Gram/SVD)
  participant S2C as Stage 2C<br/>(2V Caliper + DedupCache)
  participant IO as Atomic I/O
  U->>CLI: run --spec <file.toml> --out-dir <dir>
  CLI->>L: load_file(path)
  L-->>CLI: (ExperimentSpec, text)
  CLI->>CLI: sha256(text) → spec fingerprint
  CLI->>C: select() + with_solver_mode(SolverMode)
  CLI->>CLI: verify_resume_backend_matches(meta)<br/>gemm / solver / solver_mode
  alt backend or solver_mode mismatch
    CLI-->>U: exit 3 (refusing to mix .e8ckpt)
  end
  CLI->>R: build(pool_geom, pool_sparse, pool_dense)
  CLI->>CK: load(out_dir/.e8ckpt, context fingerprint)
  CLI->>S1: evaluate_stage1_dsi_batch(spec)
  S1-->>CK: append completed records
  S1-->>CLI: Stage1Campaign (candidates + hardstep baseline)
  CLI->>S2A: run_stage2_spectral_action(backend)
  S2A->>C: hermitian/gemm via ComputeBackend
  S2A-->>CLI: spectral samples + A1/ptp
  CLI->>RF: select_refined_points_capped(spec)
  RF-->>CLI: refined Top-N
  CLI->>S2B: run_stage2_g5 (2V Gram or direct SVD dual track)
  S2B-->>CLI: G5Point (m_gamma)
  CLI->>S2C: run_stage2_caliper + cross-scheme dedup
  S2C-->>CLI: c_EM² / CaliperPoint
  CLI->>IO: write .e8bin / .e8meta.json / .e8mesh
  IO-->>U: tmp + rename atomic write (run_status written to meta)
```

**Design Points**
1. `verify_resume_backend_matches` runs before configuring the pools and reading the checkpoint; `solver_mode` is now included in the `.e8meta.json` comparison.
2. The three pools are throttled independently (`pool_geom` / `pool_sparse` / `pool_dense`), and the `.e8ckpt` context fingerprint covers GEMM / solver / solver_mode.
3. According to `CHIRAL_GRAM_NORM_THRESHOLD`, G5 switches automatically between the Gram path and direct `ComplexSvdEngine`.
4. All outputs use a same-directory `.tmp` + `fs::rename`; `run_status` / `completed_tasks` / `total_tasks` are injected into meta by `RunReport`.
5. The 10 v0.5 experiment lines, 11 v0.6 suites, 9 v0.7 modules, 7 v0.8 modules, 2 v0.9 modules, and 2 v0.9.2 modules in `suites/*` share the geometry / potential / projection primitives in `suites/common`; v0.6 thinly reuses existing suite primitives (for example, `cw1` reuses `c3_dwave` / `cm1_monopole`, and `cw3_self_consistent_qg` reuses `cg3_self_gravity` / `ch1b_mexican_hat`) rather than duplicating physics code.

## Figure 3 | Trait Dependency Inversion and Callback / Sink Diagram

```mermaid
flowchart TB
  subgraph Callers["Zone B Callers"]
    Pipe["pipeline/*"]
    Suites["suites/*"]
    Cli["sim-cli"]
  end
  subgraph Inversion["Inversion Injection Points"]
    CB["ComputeBackend<br/>select / select_mrrr<br/>with_solver_mode"]
    Spec["ExperimentSpecLoader<br/>(TomlSubsetLoader)"]
    Oracle["TrainingOracle<br/>(sim-oracle)"]
    Vault["BlindHoldoutVault<br/>(blind-eval only)"]
  end
  subgraph Traits["sim-core operator traits"]
    H["HermitianEigensolver"]
    S["SymmetricEigensolver"]
    G["ComplexGemmEngine"]
    V["ComplexSvdEngine"]
    Geo["GeometryEngine"]
  end
  subgraph Impls["Swappable Implementations"]
    AccH["AccelerateHermitianEigensolver"]
    AccS["AccelerateSymmetricEigensolver"]
    AccG["AccelerateComplexGemm"]
    AccV["AccelerateComplexSvd"]
    PureH["PureRustHermitianEigensolver"]
    PureS["PureRustSymmetricEigensolver"]
    PureG["PureRustComplexGemm"]
    PureV["PureRustComplexSvd"]
  end
  subgraph Callbacks["Runtime Callbacks"]
    Prog["ProgressSink<br/>(NoProgress · StderrProgress)"]
    Tele["TelemetryHook"]
    Budget["StageBudget"]
  end
  subgraph Sinks["Output Sinks"]
    CS["CandidateSink<br/>(E8BinWriter · MemorySink)"]
    MS["MeshFrameSink<br/>(MeshBinWriter)"]
  end
  Pipe --> CB
  Suites --> CB
  Cli --> CB
  Cli --> Spec
  Pipe --> Oracle
  Cli --> Vault
  CB -. "&dyn" .-> H
  CB -. "Box<dyn>" .-> S
  CB -. "&dyn" .-> G
  CB -. "Box<dyn>" .-> V
  H --- AccH
  H --- PureH
  S --- AccS
  S --- PureS
  G --- AccG
  G --- PureG
  V --- AccV
  V --- PureV
  Callers -. "GeometryEngine" .-> Geo
  Pipe --> Prog
  Pipe --> Tele
  Pipe --> Budget
  Pipe --> CS
  Pipe --> MS
```

**Design Points**
1. Zone B depends only on `sim-core` trait objects; the Zone A implementations and the Accelerate implementations are both injected at runtime, and business modules contain zero `#[cfg]`.
2. `ComputeBackend` provides `symmetric()` / `hermitian()` / `gemm()` / `svd()` together; `solver_mode()` and `context_fingerprint()` isolate checkpoints.
3. `ProgressSink` / `TelemetryHook` / `StageBudget` are runtime callbacks; `CandidateSink` / `MeshFrameSink` are the sole output interfaces.
4. `BlindHoldoutVault` can be injected only after the `sim-cli` feature `blind-eval` obtains a `BlindUnsealToken`; `sim-search` is isolated at compile time.
5. Paper 1 is isolated; `TrainingOracle` consumes only the benchmark constants of the sealed Papers 2–6.

## Figure 4 | Declarative Specification and Binary Artifact Data Flow

```mermaid
flowchart LR
  T["spec.toml"] --> L["TomlSubsetLoader<br/>unknown fields rejected"]
  L --> E["ExperimentSpec<br/>geometry · stage1 · stage2"]
  E --> FP["spec fingerprint<br/>SHA-256"]
  FP --> BIN[".e8bin<br/>104B CandidateRecord"]
  FP --> META[".e8meta.json<br/>schema · backend+solver_mode<br/>run_status · dedup"]
  E --> M[".e8mesh<br/>SoA frame"]
  E --> CK[".e8ckpt<br/>E8CKPT02 · context fingerprint"]
  E --> TSV["summary.tsv<br/>per-stage table"]
  CK -. "resume: fingerprint mismatch exits 3" .-> E
  subgraph PhaseD["tables.txt / run_manifest.json / .vtu (implemented)"]
    MAN["run_manifest.json"]
    TAB["tables.txt<br/>per-suite tables (Playground)"]
    VTU[".vtu export<br/>ParaView"]
  end
  META --> MAN
  E --> TAB
  M --> VTU
```

**Design Points**
1. `.toml` is the sole input source of truth; the loader rejects unknown fields to prevent silently using the wrong knobs.
2. Both `.e8meta.json` and `.e8ckpt` carry a context fingerprint (GEMM / solver / solver_mode); resuming across backends must exit 3.
3. `.e8bin` is fixed at 104B/record; `.e8mesh` is Little-Endian SoA; `.e8meta.json` is fully escaped by `json_string()`.
4. All disk writes use a same-directory `.tmp` + `fs::rename`; an interruption never leaves a half-written file.
5. `tables.txt` and `run_manifest.json` are produced by the Playground suites via `sim-cli run` (the C-1 pipeline still emits stage summaries); `.vtu` is produced by `--export-vtu` / `sim-cli export` (ASCII UnstructuredGrid).

## Figure 5 | v0.6 / v0.7 / v0.8 / v0.9 / v0.9.2 Suite Layering and Playground Entry Points

```mermaid
flowchart TB
  subgraph ZoneA["Zone A: Pure Core (0 external deps · #![forbid(unsafe_code)] · no stdout)"]
    Core["sim-core<br/>units · constants (SSOT)<br/>params · records · traits"]
    Geom["sim-geom<br/>Canonical D6 -> H3<br/>Voronoi/DEC · snapshot_from_full_dec<br/>regge (v0.7 purely additive: simplex/complex/action)"]
    Fields["sim-fields<br/>Wilson–Dirac · 2V chiral<br/>sparse/*"]
    Oracle["sim-oracle<br/>2-loop RGE · blind vault"]
  end
  subgraph ZoneB["Zone B: Engineering Thin Shell (bounded contexts)"]
    Spec["spec<br/>ExperimentSpec · SuiteSpec<br/>TomlSubsetLoader"]
    Suites05["suites/* (v0.5, 10 lines)<br/>c2 · c3 · cm1 · cg_metric · cg3<br/>ch1 · ch1b · cs1 · cqg"]
    Suites06["suites/cw1–cw4 (11 suites)<br/>cw1: Zeeman/wavepacket<br/>cw2: gauge-Higgs/SU(2)/Jackiw-Rebbi<br/>cw3: double-wall/self-consistent/collapse/window<br/>cw4: spin-2/bounce/adaptive-horizon"]
    Suites07["suites/cw5–cw7 (v0.7, 9 modules)<br/>cw5_regge_{hmc,hessian,ensemble} (QG-3A)<br/>cw6_{double_wall_regge,double_wall_cavity} (wall 1)<br/>cw6_{chiral_quench,chiral_quench_ops} (wall 2)<br/>cw7_dynamic_tower_rge (wall 3)<br/>cw7_regge_collins_oneloop (wall 4 / QG-3B)"]
    Suites08["suites/cw8 (v0.8, 7 modules)<br/>cw8_higgs_inputs (LHC IR SSOT / Buttazzo)<br/>cw8_singlet_beta (O(5) two-loop β decomposition)<br/>cw8_singlet_rge (two-loop SM+σ+N_R RGE)<br/>cw8_ewpo_sobol (exact unitarity / Sobol / EWPO)<br/>cw8_sm_bsm_scan (four-track corridor / FOPT benchmark points)<br/>cw8_fopt_potential (0D Daisy + 1D bounce)<br/>cw8_d6_fopt (3D D6 vs Z3 DEC bubble wall)"]
    Suites09["suites/cw9 (v0.9, 2 modules)<br/>cw9_radion_spectrum (Radion trace-anomaly spectral scalpel / LHC four-channel)<br/>cw9_acoustic_universe (spectral-dimension flow / D6 double-wall Gaussian filter)"]
    Suites10["suites/cw10 (v0.9.2, 2 modules)<br/>cw10_lorentzian_wdw_chord (QG-4A symmetry-reduced Mixmaster WDW coupled chord / Page–Wootters bounce)<br/>cw10_lefschetz_thimble (QG-4B true Lorentzian Picard–Lefschetz complex thimble / FLT honest audit)"]
    Manifest["manifest<br/>RunManifest"]
    Vtu["vtu<br/>write_mesh_vtu"]
  end
  subgraph Playground["CLI Playground (sim-cli)"]
    Cmds["list · run --spec · doctor<br/>inspect · export"]
    Dispatch["playground dispatch<br/>kind -> suite"]
  end
  TOML["experiments/*.toml<br/>7 core templates + 11 v0.6 templates + 4 v0.7 templates + 3 v0.8 templates + 2 v0.9 templates + 2 v0.9.2 templates = 29"] --> Spec
  Spec --> Dispatch
  Cmds --> Dispatch
  Dispatch --> Suites05
  Dispatch --> Suites06
  Dispatch --> Suites07
  Dispatch --> Suites08
  Dispatch --> Suites09
  Dispatch --> Suites10
  Suites05 --> Manifest
  Suites06 --> Manifest
  Suites07 --> Manifest
  Suites08 --> Manifest
  Suites09 --> Manifest
  Suites10 --> Manifest
  Suites06 --> Vtu
  Manifest --> OUT["tables.txt<br/>run_manifest.json"]
  Vtu --> VTU[".vtu"]
  Core --> Geom
  Core --> Fields
  Geom --> Fields
  Core --> Oracle
  Core --> Suites05
  Geom --> Suites05
  Fields --> Suites05
  Oracle --> Suites05
  Core --> Suites06
  Geom --> Suites06
  Geom --> Suites07
  Fields --> Suites06
  Fields --> Suites07
  Core --> Suites08
  Geom --> Suites08
  Fields --> Suites08
  Core --> Suites09
  Geom --> Suites09
  Fields --> Suites09
  Core --> Suites10
  Geom --> Suites10
  Fields --> Suites10
```

**Design Points**
1. v0.6 makes **zero changes** to Zone A: `snapshot_from_full_dec` is the only purely additive wrapper; all 11 new suites reside in `crates/sim-search/src/suites/` and add no Zone A dependency. The v0.7 Zone A change is likewise purely additive: it adds `sim-geom::regge` (4 files: `mod/simplex/complex/action`, with zero changes to the existing `lattice.rs` / `engine.rs` / `snapshot.rs`), and `simplex.rs` only adds 2 lines of `// Lean4-Anchor:` comments.
2. The `cw1` group has 4 items (A-6 / B-1 / A-8 / B-7), `cw2` has 3 suites (A-1 / A-7, A-4, A-5), `cw3` has 4 (B-5 / B-3 / B-2 / B-6), and `cw4` has 3 (A-2 / A-3 / B-4), for a total of 11 suites and 15 experiments. v0.7 adds 9 Zone B modules: `cw5_regge_{hmc,hessian,ensemble}` (QG-3A), `cw6_double_wall_regge` + `cw6_double_wall_cavity` (wall 1), `cw6_chiral_quench` + `cw6_chiral_quench_ops` (wall 2), `cw7_dynamic_tower_rge` (wall 3), and `cw7_regge_collins_oneloop` (wall 4 / QG-3B), for a total of 5 v0.7 experiments. v0.8 adds 7 Zone B modules (`cw8_higgs_inputs` / `cw8_singlet_beta` / `cw8_singlet_rge` under W1, `cw8_ewpo_sobol` / `cw8_sm_bsm_scan` under W2, `cw8_fopt_potential` / `cw8_d6_fopt` under W3), for a total of 3 v0.8 experiments; v0.9 adds 2 Zone B modules (`cw9_radion_spectrum` under W1, `cw9_acoustic_universe` under W2), for a total of 2 v0.9 experiments; v0.9.2 adds 2 Zone B modules (`cw10_lorentzian_wdw_chord` under QG-4A, `cw10_lefschetz_thimble` under QG-4B), for a total of 2 v0.9.2 experiments; Zone A has zero lines changed.
3. `kind` has the same name as the `.toml` filename stem; Playground performs only a thin `kind -> suite` dispatch, while the physics code still comes from existing suite functions with zero copy-paste. The 4 new v0.7 `kind` values: `w7_regge_hmc` (`cw5_regge_ensemble::table1a`), `w7_double_wall_regge` (`cw6_double_wall_regge::table1`), `w7_chiral_quench` (`cw6_chiral_quench::table3a`), and `w7_collins_and_tower` (`cw7_dynamic_tower_rge::table2` + `cw7_regge_collins_oneloop::table4`). The 3 new v0.8 `kind` values: `w8_singlet_rge` (`cw8_singlet_rge::run_pure_sm` baseline rows), `w8_sm_bsm_scan` (`cw8_sm_bsm_scan::w3_fopt_benchmarks`), and `w8_d6_fopt` (`cw8_fopt_potential::zero_d_scan`); the 2 new v0.9 `kind` values: `w9_radion_spectrum` (`cw9_radion_spectrum::radion_playground_rows`) and `w9_acoustic_universe` (`cw9_acoustic_universe::acoustic_playground_rows`); the 2 new v0.9.2 `kind` values: `w10_lorentzian_wdw_chord` (`cw10_lorentzian_wdw_chord::playground_rows`) and `w10_lefschetz_thimble` (`cw10_lefschetz_thimble::playground_rows`).
4. For every Playground suite, `sim-cli run --spec` produces `tables.txt` + `run_manifest.json`; on `--export-vtu`, suites that support 3D additionally write a `.vtu` (atomic writes).
5. The 7 `.toml` template contracts for the 6 existing core lines are unchanged, and the unified entry point is 100% backward compatible with old specifications; after v0.9.2 the repository contains **29 Playground templates** in total (7 core + 11 v0.6 + 4 v0.7 + 3 v0.8 + 2 v0.9 + 2 v0.9.2), and the `V06_SUITES` whitelist expands to 22 SuiteSpec kinds (11 v0.6 + 4 v0.7 + 3 v0.8 + 2 v0.9 + 2 v0.9.2).

## Figure 6 | Lean 4.36.0 Formalization Anchors (11 Modules / 45 Anchors)

```mermaid
flowchart LR
  subgraph Lean["lean/ (Lean 4.36.0, zero Mathlib dependencies)"]
    Entry["E8Simulator.lean<br/>main entry point"]
    M1["HarmonicTower"]
    M2["ChiralHalving"]
    M3["PisotPeriodicity"]
    M4["MetricRuler"]
    M5["GroupRepresentations"]
    M6["MonopoleGauge"]
    M7["QuantumGravity (Module 7)<br/>BMV cancellation · Gaussian symplectic invariant<br/>ADM psi_c*=5/4 global upper bound · spin-2 helicity"]
    M8["ReggeGeometry (Module 8)<br/>regular tetrahedron 2G det · Schläfli symmetry<br/>double-wall characteristic identities · Whitney curl∘grad=0"]
    M9["HiggsSinglet (Module 9, v0.8-W3)<br/>Convention-I mass matrix · tree-level shift<br/>exact κ_λ cancellation · O(5) two-loop β / unitarity"]
    M10["RadionConformal (Module 10, v0.9)<br/>ξ=1/6 ghost-free discriminant · mass-matrix determinant<br/>QCD/QED trace-anomaly matching · higher-dimensional coupling identities"]
    M11["LorentzianChord (Module 11, v0.9.2)<br/>Bianchi IX Taub potential nonnegativity · DeWitt symplectic Wronskian<br/>Halliwell saddle quartic factorization · Lefschetz thimble phase invariance"]
  end
  subgraph Rust["Rust Anchors (45 // Lean4-Anchor)"]
    Pool["Existing anchors<br/>sim-fields · sim-geom · sim-search"]
    QG["QuantumGravity 7 anchors<br/>cqg_quantum_gravity ×2<br/>cw3_self_consistent_qg ×4<br/>cw4_spin2_graviton ×1"]
    RG["ReggeGeometry 4 anchors<br/>sim-geom/regge/simplex ×2<br/>cw6_double_wall_regge ×1<br/>cw7_regge_collins_oneloop ×1"]
    HS["HiggsSinglet 4 anchors<br/>cw8_higgs_inputs ×2<br/>cw8_singlet_beta ×1<br/>cw8_singlet_rge ×1"]
    RC["RadionConformal 4 anchors<br/>cw9_radion_spectrum ×3<br/>cw9_acoustic_universe ×1"]
    LC["LorentzianChord 4 anchors<br/>cw10_lorentzian_wdw_chord ×2<br/>cw10_lefschetz_thimble ×2"]
  end
  Script["scripts/check_lean_anchors.sh"]
  Script --> Entry
  Entry --> M1
  Entry --> M2
  Entry --> M3
  Entry --> M4
  Entry --> M5
  Entry --> M6
  Entry --> M7
  Entry --> M8
  Entry --> M9
  Entry --> M10
  Entry --> M11
  Script -. "machine check: module coverage · theorem existence · zero warnings" .-> Pool
  QG --> M7
  RG --> M8
  HS --> M9
  RC --> M10
  LC --> M11
  Pool -. "1-to-1 anchoring" .-> Entry
```

**Design Points**
1. The Lean 4.36.0 project has **11 modules / 45 Rust anchors**, with zero `sorry`, zero custom `axiom`, zero `native_decide`, and zero `ofReduceBool` / `trustCompiler`.
2. Module 7, `QuantumGravity.lean` (192 lines), proves four groups of core theorems with a purely integer / algebraic kernel: BMV double-arm cancellation and interaction survival, the symplectic similarity invariant of pure Gaussian states and nonnegativity of the real symmetric discriminant, the exact factorization of the ADM curvature `psi_c* = 5/4` and the global upper bound `p >= 0`, and the spin-2 quadrupole helicity rotation laws at 45°/90°; each group comes with explicit nonempty instances.
3. Module 8, `ReggeGeometry.lean` (v0.7-W4, zero Mathlib, zero `sorry`, zero `native_decide`), proves 4 purely integer theorems: `regular_tet_two_gram_det`, `regular_tet_schlafli_symmetry`, `two_wall_characteristic_identities`, and `whitney_tet_curl_annihilates_grad` (locking in `S^(1) d_0 ≡ 0` and `ΔS^(1) d_0 ≡ 0`).
4. Wave 5A adds 7 Rust anchors, raising the total from 22 to 29; v0.7-W4 adds 4 more anchors at `sim-geom/src/regge/simplex.rs` (2 sites), `cw6_double_wall_regge.rs` (1 site), and `cw7_regge_collins_oneloop.rs` (1 site), raising the total from 29 to 33; v0.8-W3 adds 4 anchors at `cw8_higgs_inputs.rs` (2 sites), `cw8_singlet_beta.rs` (1 site), and `cw8_singlet_rge.rs` (1 site), raising the total from 33 to 37; v0.9 adds 4 anchors at `cw9_radion_spectrum.rs` (3 sites) and `cw9_acoustic_universe.rs` (1 site), raising the total from 37 to 41; v0.9.2 adds 4 anchors at `cw10_lorentzian_wdw_chord.rs` (2 sites) and `cw10_lefschetz_thimble.rs` (2 sites), raising the total from 41 to 45.
5. Module 10, `RadionConformal.lean` (v0.9, zero Mathlib, zero `sorry`, zero `native_decide`), proves 4 purely integer theorems: `conformal_xi_six_eliminates_ghost_factor`, `conformal_radion_mass_matrix_det`, `trace_anomaly_low_energy_beta_matching`, and `extra_dim_radion_coupling_identities`.
6. Module 11, `LorentzianChord.lean` (v0.9.2, zero Mathlib, zero `sorry`, zero `native_decide`), proves 4 purely integer theorems: `bianchi_ix_taub_potential_nonneg`, `dewitt_symplectic_wronskian_conservation`, `halliwell_saddle_quartic_factorization`, and `lefschetz_thimble_phase_invariance`.
7. `scripts/check_lean_anchors.sh` verifies one by one that each anchor has a corresponding theorem/lemma, that all 11 modules are covered, that `E8Simulator.lean` imports them all, and that `lake build` emits zero warnings; any failure exits nonzero.
8. The Lean project is a separate Lake project and is not a hard dependency of Gate 6; `check_zone_a_zero_dep.sh --full` still enforces the numerics with the 25 centralized Rust audit locks.

## Figure 7 | v0.7 Regge Intrinsic Geometry + v0.8 / v0.9 / v0.9.2 Phenomenology and the 25 Centralized Audit Locks

```mermaid
flowchart TB
  subgraph Regge["Zone A: sim-geom::regge (v0.7-W1, purely intrinsic · zero ambient coordinates)"]
    Simplex["simplex.rs<br/>simplex_geom · face_gram_m<br/>positive-definite Gram / volume / dihedral angles"]
    Complex["complex.rs<br/>SimplicialComplex<br/>topology / flat_lengths / is_interior_edge"]
    Action["action.rs<br/>ReggeActionParams<br/>evaluate_action(_and_gradient)"]
    Mod["mod.rs<br/>ReggeError · public re-exports"]
    Mod --> Simplex
    Mod --> Complex
    Mod --> Action
    Action --> Complex
    Action --> Simplex
  end
  subgraph Suites07["Zone B: v0.7 Suites"]
    CW5["cw5_regge_{hmc,hessian,ensemble}<br/>HMC ensemble · Hessian stability · D6 vs Z3 vs Poisson"]
    CW6["cw6_{double_wall_regge,double_wall_cavity,chiral_quench,chiral_quench_ops}<br/>wall 1 dynamic double wall · wall 2 chiral quench"]
    CW7a["cw7_dynamic_tower_rge<br/>wall 3 dynamic frequency tower → C-2 fixed point / RGE"]
    CW7b["cw7_regge_collins_oneloop<br/>wall 4 QG-3B one-loop Collins 2004"]
    CW6 --> CW7a
    CW7b --> CW6
  end
  subgraph Suites08["Zone B: v0.8 / v0.9 / v0.9.2 Suites (zero lines changed in Zone A)"]
    CW8["cw8_{higgs_inputs,singlet_beta,singlet_rge,ewpo_sobol,sm_bsm_scan}<br/>W1 two-loop RGE + LHC IR · W2 unitarity / Sobol / EWPO / corridors"]
    CW8F["cw8_{fopt_potential,d6_fopt}<br/>W3 0D Daisy → 1D bounce → 3D D6 vs Z3 bubble wall"]
    CW9["cw9_{radion_spectrum,acoustic_universe}<br/>W1 Radion trace-anomaly spectral scalpel · W2 spectral-dimension flow / D6 Gaussian filter"]
    CW10["cw10_{lorentzian_wdw_chord,lefschetz_thimble}<br/>QG-4A symmetry-reduced Midi-Superspace WDW coupled chord · QG-4B Picard–Lefschetz complex thimble"]
  end
  subgraph Locks["Numerical Audit Locks (numerical_audit_locks.rs)"]
    L1["Existing 15 locks (C-1..W4)"]
    L2["audit_v07_w1_w2_regge_5cell_and_d6_hessian"]
    L3["audit_v07_w3_double_wall_csaki_and_chiral_quench"]
    L4["audit_v07_w4_dynamic_tower_and_regge_collins"]
    L5["audit_v08_w1_o5_and_sm_two_loop_rge"]
    L6["audit_v08_w2_unitarity_ewpo_and_corridors"]
    L7["audit_v08_w3_d6_fopt_bounce_and_direct_lhc"]
    L8["audit_v09_radion_conformal_trace_anomaly_and_lhc_bounds<br/>audit_v09_acoustic_spectral_dimension_and_d6_filter"]
    L9["audit_v092_lorentzian_wdw_chord_and_page_wootters_bounce<br/>audit_v092_lefschetz_thimble_matches_wdw_and_flt_audit"]
  end
  Simplex --> CW5
  Complex --> CW5
  Action --> CW5
  CW5 --> CW6
  CW7a --> L4
  CW7b --> L4
  CW5 --> L2
  CW6 --> L3
  CW8 --> L5
  CW8 --> L6
  CW8F --> L7
  CW9 --> L8
  CW10 --> L9
  L1 --> L2
  L2 --> L3
  L3 --> L4
  L4 --> L5
  L5 --> L6
  L6 --> L7
  L7 --> L8
  L8 --> L9
```

**Design Points**
1. The Zone A module `sim-geom::regge` depends only on `sim-core` and the existing `sim-geom`; the `SimplicialComplex` topology is constructed by `cw5_regge_ensemble::build_mesh`, and all geometric quantities are determined intrinsically by edge lengths (`sigma = ln(ell/ell_0)`), with zero ambient coordinates and zero breakage of the existing 23 golden locks.
2. Zone B has 9 v0.7 modules in total: `cw5_regge_hmc` (logarithmic edge-length HMC + SplitMix64 + measure Jacobian), `cw5_regge_hessian` (`H^(R2)` / `H^(EH)` / diffeomorphism zero modes), `cw5_regge_ensemble` (four tables), `cw6_double_wall_regge` (5-cell two-level / D6 double-wall cavity), `cw6_double_wall_cavity` (true 3D `D_6` cavity `2n=266`), `cw6_chiral_quench` / `cw6_chiral_quench_ops` (16V sparse Callias quench), `cw7_dynamic_tower_rge` (dynamic double-wall frequency-tower RGE, 513 lines), and `cw7_regge_collins_oneloop` (BFS embedding + P1/Whitney + one-loop Collins, 749 lines). Suite locks: 5 for `cw5_regge`, 5 for `cw6_double_wall`, and 4 for `cw7_collins_and_tower` (including 1 `cw7_dynamic_tower_locks`); Lean anchor 4, `whitney_tet_curl_annihilates_grad`, is at line 21 of `cw7_regge_collins_oneloop.rs`.
3. The centralized audit locks rise from 15 to **18** (v0.7 adds 3: `audit_v07_w1_w2_regge_5cell_and_d6_hessian`, `audit_v07_w3_double_wall_csaki_and_chiral_quench`, `audit_v07_w4_dynamic_tower_and_regge_collins`), then to **21** in v0.8 (adding `audit_v08_w1_o5_and_sm_two_loop_rge`, `audit_v08_w2_unitarity_ewpo_and_corridors`, `audit_v08_w3_d6_fopt_bounce_and_direct_lhc`), then to **23** in v0.9 (adding `audit_v09_radion_conformal_trace_anomaly_and_lhc_bounds`, `audit_v09_acoustic_spectral_dimension_and_d6_filter`, each `< 0.3 s`), and then to **25** in v0.9.2 (adding `audit_v092_lorentzian_wdw_chord_and_page_wootters_bounce`, `audit_v092_lefschetz_thimble_matches_wdw_and_flt_audit`, each `< 0.4 s`), on the order of `< 20 s` in pure Rust.
4. Playground has 29 templates = 7 core + 11 v0.6 + 4 v0.7 + 3 v0.8 + 2 v0.9 + 2 v0.9.2; each v0.7 / v0.8 / v0.9 / v0.9.2 `kind` connects directly to the corresponding public table function in `sim_search::suites::*`. The 7 v0.8 modules (`cw8_*`), 2 v0.9 modules (`cw9_*`), and 2 v0.9.2 modules (`cw10_*`) all lie in Zone B, with zero lines changed in Zone A.

## Figure 8 | v0.9.3 Reproducibility and Documentation Publishing Pipeline

```mermaid
flowchart TB
  subgraph Exec["Canonical Long-Table Execution"]
    Specs["experiments/*.toml<br/>+ example binaries"] --> Accel["sim-search --features accel-accelerate<br/>Apple Accelerate backend"]
    Accel --> Results["results/*/tables.txt"]
    Pure["PureRust Zone A reference kernel<br/>golden tests / audit locks"] -.-> Accel
  end
  subgraph Checks["Verification and Provenance"]
    Results --> Gates["tests / ignored / six gates / Lean anchors"]
    Gates --> Provenance["results/README.md<br/>backend provenance · C1W caveat"]
  end
  subgraph Docs["Public Documentation"]
    Results --> Book["docs/book + docs/book/en<br/>12-chapter mdBook"]
    Results --> Mono["docs/monograph<br/>English / Chinese Typst"]
    Book --> Pages["GitHub Pages / and /zh/"]
    Mono --> Pdf["release-assets<br/>EN 57p / ZH 56p"]
    Arch["architecture + diagrams"] --> Pages
    Arch --> Readme["README / docs index"]
  end
  Checks --> Book
  Checks --> Mono
```

**Flow Points**
1. Long tables run on Apple Accelerate; PureRust serves only as the Zone A ground-truth reference and for basic numerical checks.
2. C-1/C-1W long specifications and stored results are likewise saved with the Accelerate baseline, and metadata records the solver.
3. `results/README.md` records backend provenance and the C1W caveat; documentation publication splits into the 12-chapter Chinese/English book on GitHub Pages and the Chinese/English reader-friendly PDF.
4. The bilingual web edition `/monograph/` has been removed and is no longer built.

## v0.7-W4 Measurement Summary (`results/w7_4_regge_collins_and_tower/tables.txt`)

| Wall | Key Measurements |
| :--- | :--- |
| Wall 3 Dynamic Double-Wall Frequency-Tower RGE | The static baseline `(ΔV=0, φ=0)` agrees bit-for-bit with `cw3_double_wall`: `R_wall=200.121973/79.378490 ℓ_P` (ρ=1/6.356, b=0), with maximum `|Δ|=1.14e-13` and `fp_res≤4.07e-14`; Table 1 has 160 rows plus five 5-cell comparison rows; Table 2 has 16 rows with `ω_log=13.057005`; honest Landau-pole reporting: at `ρ=1,b=+4`, static A/B gives `α⁻¹=-15.769`, and mode B at `ρ=1,b=+1` with dynamic `ΔV=-0.8` gives `-16.374`; for `ρ=6.356`, all b_KK remain positive (main-row minimum 25.441, 5-cell-inclusive minimum 16.993); PSI/ILL: all `ρ=1` cases pass, and for `ρ=6.356` only `b=-7.333` (134.460) passes, while the remaining `79.378/75.015/64.433` are false |
| Wall 4 One-Loop Collins (QG-3B) | BFS embedding error `2.908784e-14`; `||S^(1)d_0||∞=3.288975e-15`, `||ΔS^(1)d_0||∞=3.227196e-19`; static flat D6 `c_sc=0.877130` / `c_EM=0.899311` (EM aniso `0.010565`), Z3 `0.940836` / `0.933862` (`0.067354`), Poisson `1.179752` / `1.017232` (`0.099460`); dynamic `γ=2/.5/.15` `aniso_ratio_vs_static`: D6 `15.079/12.421/22.158`, Z3 `2.621/2.918/3.136`, Poisson `1.089/0.957/0.924`; `g_loop=0.4 vs 0.2` quadratic ratio `4.000000` (scalar / EM) |

> All numbers above are copied from `results/w7_4_regge_collins_and_tower/tables.txt` (Table 1 160 rows, Table 2 16 rows, Table 3 12 rows, Table 4 14 rows, 216 rows in total); this figure only mirrors them, without recomputation.

## v0.8-W1 / W2 Measurement Summary (`results/w8_1_singlet_rge/tables.txt`, `results/w8_2_sm_bsm_scan/tables.txt`)

| Wave | Key Measurements |
| :--- | :--- |
| v0.8-W1 Two-Loop `SM+σ+N_R` RGE + LHC IR Benchmarks | Pure SM two-loop baseline (`m_t=172.57`, `alpha_s=0.1180`): `lam_mt=0.125988`, `yt_mt=0.932859`, `mu_inst=2.684523e10 GeV`, `lam_min=-0.011567`, `lam_Island1/2=-0.011542/-0.011502`, gauge non-unification `alpha_1^-1/2^-1/3^-1=37.8116/45.6661/44.9883`; Buttazzo reference `(173.34, 0.1184)`: `mu_inst=4.498203e9`, `lam_min=-0.015573`; O(5) two-loop exact reduction residual ≤ `4.441e-16`, RK4 step-size convergence `|Δlam|≤4.219e-15`; heavy singlet `1.000e10 GeV`, `y_nu=0`: `lam_h_UV1/UV2=0.509336/0.533494`, `uv_hit=true`, while `1.000e11 GeV` gives `stable_all=false` |
| v0.8-W2 Exact Unitarity + 4D Sobol + EWPO + Four-Track Corridors | Table 1A broken-branch exact corridor: `m_sigma=500, lam_s=0.18, sign=+1` gives the two-island intersection `[0.217693, 0.224642]`, and `m_sigma=1000` gives `[0.109000, 0.112512]`; Table 1B 3D Sobol funnel (4096 / 8192): `+stable_all=39.2578%` / `39.4897%`, `+unitarity=23.6816%`, `+dual_uv_hit(all-green)=0.4883%` / `0.5249%` (20 / 43 points); Table 2A at 95 GeV: the Z2-broken mixed case has 0 stable / legal / all-green points (EXCLUDED), while in the Z2-conserving unmixed 2048-point scan, `stable_all=1762`, `legal=493`, `all_green=3`, with corridor `lam_hs∈[0.295315,0.296540]` (SURVIVES); Table 2B at `lam_s=0.05`: `lam_h_UV1/UV2=+0.46595/+0.57290`; Table 3 `M_sigma=1e8, y_nu=0` corridor `lam_hs∈[0.179088,0.186610]`; Table 4 W3 FOPT Top-10 all-green benchmark points |
| v0.8-W3 Direct LHC `hh/ZZ` + `D_6` Two-Field FOPT | Direct LHC at 500 GeV: `direct_lhc_pass=false` (`sigma_hh=55.95 fb > 25`), at 1000 GeV it passes; T=0 global vacuum at 95 GeV: EXCLUDED; 0D at 118 GeV: `v_c/T_c=2.2696` (1L-Daisy `3.7288`); 1D at 125 GeV: `T_n=136.8893 GeV, S3/T_n=140.0000, Derrick=1.00022`; 3D `D6` `wall_aniso_cv=2.5e-16` vs `Z3` `8.167e-3` (modules `cw8_fopt_potential`, `cw8_d6_fopt`, results table `results/w8_3_d6_fopt/tables.txt`, `.vtu` `results/vtu/w8_fopt_bubble_d6.vtu`) |

> The three v0.8 experiments are covered one-to-one by 3 new templates: W1 → `w8_singlet_rge.toml`; W2 → `w8_sm_bsm_scan.toml`; W3 → `w8_d6_fopt.toml`. This figure only mirrors them, without recomputation.

## v0.9-W1 / W2 Measurement Summary (`results/w9_1_radion_and_acoustic/tables.txt`)

| Wave | Key Measurements |
| :--- | :--- |
| v0.9-W1 Radion Trace-Anomaly Spectral Scalpel (`cw9_radion_spectrum`) | `xi=1/6 1000 GeV `BR(jj)=0.9693`, `BR(ZZ)=7.98e-3`, `BR(hh)=6.31e-3`, `all_green=true`; `Lambda_phi^min(1 TeV)=1.146` (xi=0 `6.603`); 125 GeV `chi2=0.1510`; SM `Gamma_LO(h->gg)~0.195 MeV`, `Gamma(h->gammagamma)~9.2 keV`` |
| v0.9-W2 Geometric-Frequency and Acoustic-Universe Spectrum (`cw9_acoustic_universe`) | ``d_s(1e15)=4.0000`, peak `6.355/6.051`, `d_s(1e20)=0.014`; D6 filter `1.843e3`, cross-wall `8.87e-4/3.30e-7/3.30e-11`, R wall `0`; ν `Delta y/sigma_w=7.591`` |

> The two v0.9 experiments are covered one-to-one by 2 new templates: W1 → `w9_radion_spectrum.toml`; W2 → `w9_acoustic_universe.toml`. The v0.9 physics numbers were filled in at seal time; this figure only mirrors them, without recomputation.

## v0.9.2 Measurement Summary (`results/w10_1_lorentzian_4d_qg/tables.txt`)

| Wave | Key Measurements |
| :--- | :--- |
| v0.9.2-QG-4A Symmetry-Reduced Midi-Superspace 4D Lorentzian Mixmaster WDW Coupled Chord (`cw10_lorentzian_wdw_chord`) | 2D `(beta_+, beta_x)` Mixmaster shear coupled-chord spectrum convergence for `M=1,2,4,8` + symplectic DeWitt conserved-current lock; Page–Wootters `D2` clock 4D quantum bounce, hybrid Q3 short-distance vacuum backreaction and five-energy-scale "pluck" comparison table; key measurements: Table 1 `E0=13.655673`, `E1=27.006838`, `E2=27.348457`, `E2−E1=0.341620` (1.265%, a square-lattice artifact of the D3 double degeneracy, converging to 0 as O(h²), reported as measured), M=8 `lambda_min(Hβ)=8.829927`, `probe_rel=4.631e-2`, `spectrum_res≤5.208e-12`; symplectic DeWitt `Q_DW mean=1.000000`, `max_drift=1.155e-14`; Table 2: `a_bounce=0.24003058`, `min_alpha=-1.426989`, `Hβ_post_max=73.690349`, `norm_drift=2.220e-15`, `time_rev=2.137e-15`, `phi_chord=217.564712`, `dln a/dlnΛ=0.195986`; Q3 on: `a_bounce=0.23949701` (Δ−5.336e-4), `ΔPhi=+0.0790179`; five energy scales: only M_KK is resolvable (`(E/M_Pl)^4=3.836e-5`, `a_bounce=0.24006669`, `ΔPhi=-8.674e-3`), while the `(E/M_Pl)^4` values for EW / TeV / PS-3 / R² lie below f64 resolution (`1.045e-64/2.843e-62/4.316e-30/2.303e-20`, honestly reported as the linear response) |
| v0.9.2-QG-4B True Lorentzian Picard–Lefschetz Complex-Thimble Path Integral (`cw10_lefschetz_thimble`) | Zero-Wick-rotation complex-thimble integral, non-oscillatory phase residual, full-order cross-validation of the 4D WDW differential equation against Path I at `res_WDW < 1e-7`; FLT perturbative stability `w_damp(q0, l)` diagnostic across the throat phase transition (the deep-tunneling region `w_damp < 0` is reported honestly and returns to zero after `q0 > 3.0`); key measurements: Table 3: all 8 rows have `region=tunneling`, a single saddle point, and `monotone_decay=true`; `max res_WDW=1.716e-9 < 1e-7`, phase residual `4.44e-15..8.88e-15 < 1e-11`; example q0=0,q1=6: `G_L=2.399e-3+7.280e-4 i` (`|G_L|=2.507e-3`); Table 4: all `q0<3` have `w_damp<0` (e.g. q0=0.05, ℓ=6 → `-19.30`; q0=2.95, ℓ=0 → `-0.3746`), while at `q0=3.50` all three ℓ are `0.0`; the `tunneling` column is reported honestly |

**v0.9.2 Honest Scientific Boundaries (Required Reading)**: `QG-4A` and `QG-4B` are both dual-track 4D Lorentzian quantum-gravity measurements and precise cross-validations at the **symmetry-reduced Midi-Superspace (4D Bianchi IX / I_h reduction)** level; the FLT (2017) perturbative instability in the tunneling region (`w_damp < 0`, which persists in the deep-tunneling region even with a finite `D6` core `q0 > 0`) is **reported honestly and never fabricated as a false green**, and returns to zero only after crossing the classical throat `q0 >= 3k/Lambda = 3.0` into the purely real Lorentzian bounce region; this wave **does not claim** to have solved the unrestricted full-degree-of-freedom 4D Lorentzian path-integral sign problem, 4D Pachner topology flips, or the nonuniform Dirac constraint-algebra anomaly (all of these are left as `v1.0+` open research topics). The two v0.9.2 experiments are covered one-to-one by 2 new templates: QG-4A → `w10_lorentzian_wdw_chord.toml`; QG-4B → `w10_lefschetz_thimble.toml`. This figure only mirrors them, without recomputation.
