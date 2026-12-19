# 架構與呼叫圖總覽（Architecture & Call-Flow Diagrams）

> 版本標記：**v1.9.0**（`sim-v0.9.3` 公開版：`sim-v0.9.2` 架構＋`v0.9.3` OP-MPS-01 診斷與重現性修訂）；對齊 `sim-v0.9.3` 封板狀態；v0.6 → v0.9.2 全數簽收、Playground 29 範本、22 個 SuiteSpec kind、25 道稽核鎖、Lean 11 模組 / 45 錨點、OP-MPS-01 診斷不計入 37 項索引。Mermaid 可直接於 GitHub／IDE 預覽。
> 隔離標註僅使用「Paper 1 isolated」「Papers 2–6」，不含任何文獻識別字。

## 圖 1｜Workspace 防火牆與限界上下文依賴圖

```mermaid
flowchart LR
  subgraph ZoneA["Zone A：純淨核心（0 external deps・#![forbid(unsafe_code)]・禁 stdout）"]
    Core["sim-core<br/>units・constants(SSOT vs Phase14)<br/>params・records・io/solver traits"]
    Geom["sim-geom<br/>Canonical D6 -&gt; H3<br/>Flat Voronoi/DEC・MetricSqrt<br/>regge（v0.7：mod/simplex/complex/action）"]
    Fields["sim-fields<br/>Wilson–Dirac A/B・2V Chiral<br/>sparse/{csr,lanczos,chebyshev,pcg}"]
    Oracle["sim-oracle<br/>2-loop RGE・proton decay<br/>NuFIT 6.0・blind vault"]
  end
  subgraph ZoneB["Zone B：工程薄殼（rayon；外部加速經 trait 注入）"]
    Search["sim-search"]
    Backend["backend<br/>ComputeBackend"]
    Pipe["pipeline/*<br/>mod・dedup_keys・canonical_point<br/>stage1_batch・stage2_campaign・stage2_g5_caliper"]
    Suites["suites/*（v0.5 10 線＋v0.6 11 套件＋v0.7 9 模組＋v0.8 7 模組＋v0.9 2 模組＋v0.9.2 2 模組）<br/>c2・c3・cm1・cg_metric・cg3<br/>ch1・ch1b・cs1・cqg<br/>cw1–cw4（11 Playground）<br/>cw5_regge_{hmc,hessian,ensemble}<br/>cw6_{double_wall_regge,double_wall_cavity,chiral_quench,chiral_quench_ops}<br/>cw7_{dynamic_tower_rge,regge_collins_oneloop}<br/>cw8_{higgs_inputs,singlet_beta,singlet_rge,ewpo_sobol,sm_bsm_scan,fopt_potential,d6_fopt}<br/>cw9_{radion_spectrum,acoustic_universe}<br/>cw10_{lorentzian_wdw_chord,lefschetz_thimble}"]
    Runtime["runtime<br/>RuntimePools・Checkpoint<br/>StageBudget・ProgressSink"]
    Io["io<br/>.e8bin/.e8meta/.e8mesh<br/>atomic tmp+rename"]
    Hash["hash<br/>SHA-256 (FIPS 180-4)"]
    Accel["accel<br/>Accelerate zheevd/dsyevd<br/>cblas_zgemm・zgesdd"]
    Spec["spec<br/>ExperimentSpec・TomlSubsetLoader"]
  end
  subgraph Cli["sim-cli（Zone B 薄殼）"]
    CLI["run --spec<br/>smoke・blind-gate"]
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
  CLI -. "唯一合法開啟 blind-eval" .-> Oracle
  Accel -. "差分審計 vs Zone A 黃金核" .-> Fields
```

**設計要點**
1. Zone A 四 crate 只依賴彼此、首行 `#![forbid(unsafe_code)]`、`src/` 禁 `println!`／`eprintln!`；所有外部加速都在 Zone B。
2. `sim-cli` 是 workspace 唯一可開啟 `sim-oracle/blind-eval` 的 crate；`sim-search` manifest 永久禁止該 feature。
3. `ComputeBackend` 是 Zone B 取得四類算子的唯一工廠；`accel` 只是可選實作，不改變 `pipeline`／`suites` 的呼叫介面。
4. `pipeline/*` 與 `suites/*` 為同 crate 內的限界上下文：前者是 spec 驅動執行引擎，後者包含 v0.5 10 條物理實驗、v0.6 11 個 Playground 套件（`cw1` 1 個、`cw2` 3 個、`cw3` 4 個、`cw4` 3 個）、v0.7 9 個 Regge 模組（`cw5` 3 個、`cw6` 4 個、`cw7` 2 個，對應 4 個新增 Playground 套件）、v0.8 7 個現象學／FOPT 模組（`cw8_higgs_inputs`、`cw8_singlet_beta`、`cw8_singlet_rge`、`cw8_ewpo_sobol`、`cw8_sm_bsm_scan`、`cw8_fopt_potential`、`cw8_d6_fopt`，對應 3 個新增 Playground 套件）、v0.9 2 個模組（`cw9_radion_spectrum`、`cw9_acoustic_universe`，對應 2 個新增 Playground 套件）與 v0.9.2 2 個模組（`cw10_lorentzian_wdw_chord`、`cw10_lefschetz_thimble`，對應 2 個新增 Playground 套件）；`sim-fields::sparse` 為 Zone A 五檔稀疏引擎；`sim-geom::regge` 為 v0.7 純加法 Zone A 模組。
5. Paper 1 isolated；本框架只承接 Papers 2–6 的離散幾何與現象學。

## 圖 2｜`sim-cli run` 端到端時序圖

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
  alt backend 或 solver_mode 不一致
    CLI-->>U: exit 3（拒絕混用 .e8ckpt）
  end
  CLI->>R: build(pool_geom, pool_sparse, pool_dense)
  CLI->>CK: load(out_dir/.e8ckpt, context fingerprint)
  CLI->>S1: evaluate_stage1_dsi_batch(spec)
  S1-->>CK: append completed records
  S1-->>CLI: Stage1Campaign（candidates + hardstep baseline）
  CLI->>S2A: run_stage2_spectral_action(backend)
  S2A->>C: hermitian/gemm via ComputeBackend
  S2A-->>CLI: spectral samples + A1/ptp
  CLI->>RF: select_refined_points_capped(spec)
  RF-->>CLI: refined Top-N
  CLI->>S2B: run_stage2_g5 (2V Gram 或 direct SVD 雙軌)
  S2B-->>CLI: G5Point（m_gamma）
  CLI->>S2C: run_stage2_caliper + cross-scheme dedup
  S2C-->>CLI: c_EM² / CaliperPoint
  CLI->>IO: write .e8bin / .e8meta.json / .e8mesh
  IO-->>U: tmp + rename 原子落盤（run_status 寫入 meta）
```

**設計要點**
1. `verify_resume_backend_matches` 在配置 pools 與讀 checkpoint 之前執行；`solver_mode` 已納入 `.e8meta.json` 比對。
2. 三池各自限流（`pool_geom`／`pool_sparse`／`pool_dense`），`.e8ckpt` context 指紋含 GEMM／solver／solver_mode。
3. G5 依 `CHIRAL_GRAM_NORM_THRESHOLD` 在 Gram 路徑與 direct `ComplexSvdEngine` 間自動切換。
4. 所有輸出採「同目錄 `.tmp`＋`fs::rename`」；`run_status`／`completed_tasks`／`total_tasks` 由 `RunReport` 注入 meta。
5. `suites/*` 的 v0.5 10 條實驗線、v0.6 11 個套件、v0.7 9 個模組、v0.8 7 個模組、v0.9 2 個模組與 v0.9.2 2 個模組共用 `suites/common` 的幾何／位能／投影原語；v0.6 以薄重用既有 suite 原語（例如 `cw1` 重用 `c3_dwave`／`cm1_monopole`、`cw3_self_consistent_qg` 重用 `cg3_self_gravity`／`ch1b_mexican_hat`），不複製物理碼。

## 圖 3｜Trait 依賴反轉與 Callback / Sink 圖

```mermaid
flowchart TB
  subgraph Callers["Zone B 呼叫端"]
    Pipe["pipeline/*"]
    Suites["suites/*"]
    Cli["sim-cli"]
  end
  subgraph Inversion["反轉注入點"]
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
  subgraph Impls["可替換實作"]
    AccH["AccelerateHermitianEigensolver"]
    AccS["AccelerateSymmetricEigensolver"]
    AccG["AccelerateComplexGemm"]
    AccV["AccelerateComplexSvd"]
    PureH["PureRustHermitianEigensolver"]
    PureS["PureRustSymmetricEigensolver"]
    PureG["PureRustComplexGemm"]
    PureV["PureRustComplexSvd"]
  end
  subgraph Callbacks["執行期 Callback"]
    Prog["ProgressSink<br/>(NoProgress・StderrProgress)"]
    Tele["TelemetryHook"]
    Budget["StageBudget"]
  end
  subgraph Sinks["輸出 Sink"]
    CS["CandidateSink<br/>(E8BinWriter・MemorySink)"]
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

**設計要點**
1. Zone B 只依賴 `sim-core` 的 trait 物件；Zone A 實作與 Accelerate 實作都在 runtime 注入，業務模組零 `#[cfg]`。
2. `ComputeBackend` 同時提供 `symmetric()`／`hermitian()`／`gemm()`／`svd()`；`solver_mode()` 與 `context_fingerprint()` 供 checkpoint 隔離。
3. `ProgressSink`／`TelemetryHook`／`StageBudget` 是執行期 callback；`CandidateSink`／`MeshFrameSink` 是唯一輸出介面。
4. `BlindHoldoutVault` 僅能由 `sim-cli` 的 `blind-eval` feature 取得 `BlindUnsealToken` 後注入；`sim-search` 編譯期隔離。
5. Paper 1 isolated；`TrainingOracle` 只吃已封卷 Papers 2–6 的裁判常數。

## 圖 4｜宣告式規格與二進位產物資料流

```mermaid
flowchart LR
  T["spec.toml"] --> L["TomlSubsetLoader<br/>未知欄位拒收"]
  L --> E["ExperimentSpec<br/>geometry・stage1・stage2"]
  E --> FP["spec fingerprint<br/>SHA-256"]
  FP --> BIN[".e8bin<br/>104B CandidateRecord"]
  FP --> META[".e8meta.json<br/>schema・backend+solver_mode<br/>run_status・dedup"]
  E --> M[".e8mesh<br/>SoA frame"]
  E --> CK[".e8ckpt<br/>E8CKPT02・context fingerprint"]
  E --> TSV["summary.tsv<br/>per-stage 表"]
  CK -. "resume: 指紋不符即 exit 3" .-> E
  subgraph PhaseD["tables.txt / run_manifest.json / .vtu（已實作）"]
    MAN["run_manifest.json"]
    TAB["tables.txt<br/>per-suite 表（Playground）"]
    VTU[".vtu export<br/>ParaView"]
  end
  META --> MAN
  E --> TAB
  M --> VTU
```

**設計要點**
1. `.toml` 是唯一輸入真值；載入器拒絕未知欄位，避免靜默吃錯旋鈕。
2. `.e8meta.json` 與 `.e8ckpt` 都帶 context 指紋（GEMM／solver／solver_mode）；跨後端 resume 必須 exit 3。
3. `.e8bin` 固定 104B/record；`.e8mesh` 為 Little-Endian SoA；`.e8meta.json` 由 `json_string()` 全轉義。
4. 所有寫盤為同目錄 `.tmp`＋`fs::rename`；中斷不會留下半截檔。
5. `tables.txt` 與 `run_manifest.json` 由 Playground 套件的 `sim-cli run` 產生（C-1 管線仍輸出 stage summary）；`.vtu` 由 `--export-vtu`／`sim-cli export` 產生（ASCII UnstructuredGrid）。

## 圖 5｜v0.6／v0.7／v0.8／v0.9／v0.9.2 套件分層與 Playground 入口

```mermaid
flowchart TB
  subgraph ZoneA["Zone A：純淨核心（0 external deps・#![forbid(unsafe_code)]・禁 stdout）"]
    Core["sim-core<br/>units・constants(SSOT)<br/>params・records・traits"]
    Geom["sim-geom<br/>Canonical D6 -> H3<br/>Voronoi/DEC・snapshot_from_full_dec<br/>regge（v0.7 純加法：simplex/complex/action）"]
    Fields["sim-fields<br/>Wilson–Dirac・2V chiral<br/>sparse/*"]
    Oracle["sim-oracle<br/>2-loop RGE・blind vault"]
  end
  subgraph ZoneB["Zone B：工程薄殼（限界上下文）"]
    Spec["spec<br/>ExperimentSpec・SuiteSpec<br/>TomlSubsetLoader"]
    Suites05["suites/*（v0.5 10 線）<br/>c2・c3・cm1・cg_metric・cg3<br/>ch1・ch1b・cs1・cqg"]
    Suites06["suites/cw1–cw4（11 套件）<br/>cw1: Zeeman/wavepacket<br/>cw2: gauge-Higgs/SU(2)/Jackiw-Rebbi<br/>cw3: double-wall/self-consistent/collapse/window<br/>cw4: spin-2/bounce/adaptive-horizon"]
    Suites07["suites/cw5–cw7（v0.7，9 模組）<br/>cw5_regge_{hmc,hessian,ensemble}（QG-3A）<br/>cw6_{double_wall_regge,double_wall_cavity}（牆 1）<br/>cw6_{chiral_quench,chiral_quench_ops}（牆 2）<br/>cw7_dynamic_tower_rge（牆 3）<br/>cw7_regge_collins_oneloop（牆 4／QG-3B）"]
    Suites08["suites/cw8（v0.8，7 模組）<br/>cw8_higgs_inputs（LHC IR SSOT／Buttazzo）<br/>cw8_singlet_beta（O(5) 兩圈 β 分解）<br/>cw8_singlet_rge（兩圈 SM+σ+N_R RGE）<br/>cw8_ewpo_sobol（精確么正性／Sobol／EWPO）<br/>cw8_sm_bsm_scan（四軌走廊／FOPT 基準點）<br/>cw8_fopt_potential（0D Daisy＋1D bounce）<br/>cw8_d6_fopt（3D D6 vs Z3 DEC 氣泡壁）"]
    Suites09["suites/cw9（v0.9，2 模組）<br/>cw9_radion_spectrum（Radion 跡反常光譜刀／LHC 四通道）<br/>cw9_acoustic_universe（譜維度流動／D6 雙牆高斯濾波器）"]
    Suites10["suites/cw10（v0.9.2，2 模組）<br/>cw10_lorentzian_wdw_chord（QG-4A 對稱約化 Mixmaster WDW 耦合和弦／Page–Wootters 反彈）<br/>cw10_lefschetz_thimble（QG-4B 真・洛倫茲 Picard–Lefschetz 複數頂針／FLT 誠實審計）"]
    Manifest["manifest<br/>RunManifest"]
    Vtu["vtu<br/>write_mesh_vtu"]
  end
  subgraph Playground["CLI Playground（sim-cli）"]
    Cmds["list・run --spec・doctor<br/>inspect・export"]
    Dispatch["playground dispatch<br/>kind -> suite"]
  end
  TOML["experiments/*.toml<br/>7 核心範本＋11 v0.6 範本＋4 v0.7 範本＋3 v0.8 範本＋2 v0.9 範本＋2 v0.9.2 範本＝29"] --> Spec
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

**設計要點**
1. v0.6 對 Zone A **零改動**：`snapshot_from_full_dec` 是唯一純加法封裝；11 個新套件全部落在 `crates/sim-search/src/suites/`，不新增 Zone A 依賴。v0.7 的 Zone A 改動同為純加法：新增 `sim-geom::regge`（`mod/simplex/complex/action` 4 檔，既有 `lattice.rs`／`engine.rs`／`snapshot.rs` 零改動），`simplex.rs` 僅補 2 行 `// Lean4-Anchor:` 註解。
2. `cw1` 群組 4 項（A-6／B-1／A-8／B-7）、`cw2` 3 個套件（A-1／A-7、A-4、A-5）、`cw3` 4 個（B-5／B-3／B-2／B-6）、`cw4` 3 個（A-2／A-3／B-4）；合計 11 套件、15 項實驗。v0.7 新增 9 個 Zone B 模組：`cw5_regge_{hmc,hessian,ensemble}`（QG-3A）、`cw6_double_wall_regge`＋`cw6_double_wall_cavity`（牆 1）、`cw6_chiral_quench`＋`cw6_chiral_quench_ops`（牆 2）、`cw7_dynamic_tower_rge`（牆 3）、`cw7_regge_collins_oneloop`（牆 4／QG-3B），共 5 項 v0.7 實驗。v0.8 新增 7 個 Zone B 模組（`cw8_higgs_inputs`／`cw8_singlet_beta`／`cw8_singlet_rge` 承 W1，`cw8_ewpo_sobol`／`cw8_sm_bsm_scan` 承 W2，`cw8_fopt_potential`／`cw8_d6_fopt` 承 W3），共 3 項 v0.8 實驗；v0.9 新增 2 個 Zone B 模組（`cw9_radion_spectrum` 承 W1、`cw9_acoustic_universe` 承 W2），共 2 項 v0.9 實驗；v0.9.2 新增 2 個 Zone B 模組（`cw10_lorentzian_wdw_chord` 承 QG-4A、`cw10_lefschetz_thimble` 承 QG-4B），共 2 項 v0.9.2 實驗；Zone A 零行改動。
3. `kind` 與 `.toml` 檔名 stem 同名；Playground 只做 `kind -> suite` 薄分派，物理碼仍由既有 suite 函式提供，零複製貼上。v0.7 的 4 個新 `kind`：`w7_regge_hmc`（`cw5_regge_ensemble::table1a`）、`w7_double_wall_regge`（`cw6_double_wall_regge::table1`）、`w7_chiral_quench`（`cw6_chiral_quench::table3a`）、`w7_collins_and_tower`（`cw7_dynamic_tower_rge::table2`＋`cw7_regge_collins_oneloop::table4`）。v0.8 的 3 個新 `kind`：`w8_singlet_rge`（`cw8_singlet_rge::run_pure_sm` 基準列）、`w8_sm_bsm_scan`（`cw8_sm_bsm_scan::w3_fopt_benchmarks`）、`w8_d6_fopt`（`cw8_fopt_potential::zero_d_scan`）；v0.9 的 2 個新 `kind`：`w9_radion_spectrum`（`cw9_radion_spectrum::radion_playground_rows`）、`w9_acoustic_universe`（`cw9_acoustic_universe::acoustic_playground_rows`）；v0.9.2 的 2 個新 `kind`：`w10_lorentzian_wdw_chord`（`cw10_lorentzian_wdw_chord::playground_rows`）、`w10_lefschetz_thimble`（`cw10_lefschetz_thimble::playground_rows`）。
4. 每個 Playground 套件的 `sim-cli run --spec` 都產出 `tables.txt`＋`run_manifest.json`；支援 3D 的套件在 `--export-vtu` 時另寫 `.vtu`（原子落盤）。
5. 既有 6 條核心線的 7 份 `.toml` 範本契約不變，統一入口對舊規格 100% 向後相容；v0.9.2 後全倉共 **29 份 Playground 範本**（7 核心＋11 v0.6＋4 v0.7＋3 v0.8＋2 v0.9＋2 v0.9.2），`V06_SUITES` 白名單擴為 22 個 SuiteSpec kind（11 個 v0.6 + 4 個 v0.7 + 3 個 v0.8 + 2 個 v0.9 + 2 個 v0.9.2）。

## 圖 6｜Lean 4.36.0 形式化對錨（11 模組 / 45 錨點）

```mermaid
flowchart LR
  subgraph Lean["lean/（Lean 4.36.0，零 Mathlib 依賴）"]
    Entry["E8Simulator.lean<br/>總入口"]
    M1["HarmonicTower"]
    M2["ChiralHalving"]
    M3["PisotPeriodicity"]
    M4["MetricRuler"]
    M5["GroupRepresentations"]
    M6["MonopoleGauge"]
    M7["QuantumGravity（第 7 模組）<br/>BMV 相消・Gaussian 辛不變量<br/>ADM psi_c*=5/4 全域上界・spin-2 螺旋度"]
    M8["ReggeGeometry（第 8 模組）<br/>正四面體 2G det・Schläfli 對稱<br/>雙牆特徵恆等式・Whitney curl∘grad=0"]
    M9["HiggsSinglet（第 9 模組，v0.8-W3）<br/>Convention-I 質量矩陣・樹階位移<br/>κ_λ 精確相消・O(5) 兩圈 β／么正性"]
    M10["RadionConformal（第 10 模組，v0.9）<br/>ξ=1/6 無鬼判別式・質量矩陣行列式<br/>QCD/QED 跡反常匹配・高維耦合恆等式"]
    M11["LorentzianChord（第 11 模組，v0.9.2）<br/>Bianchi IX Taub 勢非負・DeWitt 辛 Wronskian<br/>Halliwell 鞍點四次式分解・Lefschetz 頂針相位不變"]
  end
  subgraph Rust["Rust 對錨（45 個 // Lean4-Anchor）"]
    Pool["既有錨點<br/>sim-fields・sim-geom・sim-search"]
    QG["QuantumGravity 7 錨點<br/>cqg_quantum_gravity ×2<br/>cw3_self_consistent_qg ×4<br/>cw4_spin2_graviton ×1"]
    RG["ReggeGeometry 4 錨點<br/>sim-geom/regge/simplex ×2<br/>cw6_double_wall_regge ×1<br/>cw7_regge_collins_oneloop ×1"]
    HS["HiggsSinglet 4 錨點<br/>cw8_higgs_inputs ×2<br/>cw8_singlet_beta ×1<br/>cw8_singlet_rge ×1"]
    RC["RadionConformal 4 錨點<br/>cw9_radion_spectrum ×3<br/>cw9_acoustic_universe ×1"]
    LC["LorentzianChord 4 錨點<br/>cw10_lorentzian_wdw_chord ×2<br/>cw10_lefschetz_thimble ×2"]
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
  Script -. "機器檢查：模組覆蓋・theorem 存在・零 warning" .-> Pool
  QG --> M7
  RG --> M8
  HS --> M9
  RC --> M10
  LC --> M11
  Pool -. "1-to-1 對錨" .-> Entry
```

**設計要點**
1. Lean 4.36.0 專案共 **11 模組 / 45 個 Rust 錨點**，零 `sorry`、零自訂 `axiom`、零 `native_decide`、零 `ofReduceBool`／`trustCompiler`。
2. 第 7 模組 `QuantumGravity.lean`（192 行）以純整數／代數 kernel 證明四組核心定理：BMV 雙臂相消與互動存活、純高斯態辛相似不變量與實對稱判別式非負、ADM 曲率 `psi_c* = 5/4` 精確因式分解與 `p >= 0` 全域上界、自旋-2 四極螺旋度 45°/90° 旋轉律；每組附顯式非空實例。
3. 第 8 模組 `ReggeGeometry.lean`（v0.7-W4，零 Mathlib、零 `sorry`、零 `native_decide`）證明 4 條純整數定理：`regular_tet_two_gram_det`、`regular_tet_schlafli_symmetry`、`two_wall_characteristic_identities`、`whitney_tet_curl_annihilates_grad`（鎖死 `S^(1) d_0 ≡ 0` 與 `ΔS^(1) d_0 ≡ 0`）。
4. Wave 5A 在 Rust 端新增 7 個錨點使總數由 22 升至 29；v0.7-W4 再於 `sim-geom/src/regge/simplex.rs`（2 處）、`cw6_double_wall_regge.rs`（1 處）、`cw7_regge_collins_oneloop.rs`（1 處）新增 4 個錨點，使總數由 29 升至 33；v0.8-W3 於 `cw8_higgs_inputs.rs`（2 處）、`cw8_singlet_beta.rs`（1 處）、`cw8_singlet_rge.rs`（1 處）新增 4 個錨點，使總數由 33 升至 37；v0.9 於 `cw9_radion_spectrum.rs`（3 處）、`cw9_acoustic_universe.rs`（1 處）新增 4 個錨點，使總數由 37 升至 41；v0.9.2 於 `cw10_lorentzian_wdw_chord.rs`（2 處）、`cw10_lefschetz_thimble.rs`（2 處）新增 4 個錨點，使總數由 41 升至 45。
5. 第 10 模組 `RadionConformal.lean`（v0.9，零 Mathlib、零 `sorry`、零 `native_decide`）證明 4 條純整數定理：`conformal_xi_six_eliminates_ghost_factor`、`conformal_radion_mass_matrix_det`、`trace_anomaly_low_energy_beta_matching`、`extra_dim_radion_coupling_identities`。
6. 第 11 模組 `LorentzianChord.lean`（v0.9.2，零 Mathlib、零 `sorry`、零 `native_decide`）證明 4 條純整數定理：`bianchi_ix_taub_potential_nonneg`、`dewitt_symplectic_wronskian_conservation`、`halliwell_saddle_quartic_factorization`、`lefschetz_thimble_phase_invariance`。
7. `scripts/check_lean_anchors.sh` 逐一驗證每個錨點對應的 theorem/lemma 存在、11 個模組全被覆蓋、`E8Simulator.lean` 匯入齊全，且 `lake build` 輸出零 warning；任一項失敗即非零退出。
8. Lean 專案是獨立 Lake 專案，不列入 Gate 6 的硬依賴；`check_zone_a_zero_dep.sh --full` 仍以 Rust 端 25 道集中稽核鎖把關數值。

## 圖 7｜v0.7 Regge 內稟幾何＋v0.8／v0.9／v0.9.2 現象學與 25 道集中稽核鎖

```mermaid
flowchart TB
  subgraph Regge["Zone A：sim-geom::regge（v0.7-W1，純內稟・零環境座標）"]
    Simplex["simplex.rs<br/>simplex_geom・face_gram_m<br/>正定 Gram／體積／二面角"]
    Complex["complex.rs<br/>SimplicialComplex<br/>拓撲／flat_lengths／is_interior_edge"]
    Action["action.rs<br/>ReggeActionParams<br/>evaluate_action(_and_gradient)"]
    Mod["mod.rs<br/>ReggeError・公開 re-export"]
    Mod --> Simplex
    Mod --> Complex
    Mod --> Action
    Action --> Complex
    Action --> Simplex
  end
  subgraph Suites07["Zone B：v0.7 套件"]
    CW5["cw5_regge_{hmc,hessian,ensemble}<br/>HMC 系綜・Hessian 穩定性・D6 vs Z3 vs Poisson"]
    CW6["cw6_{double_wall_regge,double_wall_cavity,chiral_quench,chiral_quench_ops}<br/>牆 1 動態雙牆・牆 2 手性淬火"]
    CW7a["cw7_dynamic_tower_rge<br/>牆 3 動態頻率塔 → C-2 固定點／RGE"]
    CW7b["cw7_regge_collins_oneloop<br/>牆 4 QG-3B 單圈 Collins 2004"]
    CW6 --> CW7a
    CW7b --> CW6
  end
  subgraph Suites08["Zone B：v0.8／v0.9／v0.9.2 套件（Zone A 零行改動）"]
    CW8["cw8_{higgs_inputs,singlet_beta,singlet_rge,ewpo_sobol,sm_bsm_scan}<br/>W1 兩圈 RGE＋LHC IR・W2 么正性／Sobol／EWPO／走廊"]
    CW8F["cw8_{fopt_potential,d6_fopt}<br/>W3 0D Daisy→1D bounce→3D D6 vs Z3 氣泡壁"]
    CW9["cw9_{radion_spectrum,acoustic_universe}<br/>W1 Radion 跡反常光譜刀・W2 譜維度流動／D6 高斯濾波器"]
    CW10["cw10_{lorentzian_wdw_chord,lefschetz_thimble}<br/>QG-4A 對稱約化 Midi-Superspace WDW 耦合和弦・QG-4B Picard–Lefschetz 複數頂針"]
  end
  subgraph Locks["數值稽核鎖（numerical_audit_locks.rs）"]
    L1["既有 15 道（C-1..W4）"]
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

**設計要點**
1. Zone A `sim-geom::regge` 只依賴 `sim-core` 與既有 `sim-geom`；`SimplicialComplex` 拓撲由 `cw5_regge_ensemble::build_mesh` 建構，幾何量全由邊長（`sigma = ln(ell/ell_0)`）內稟決定，零環境座標、零破壞既有 23 條黃金鎖。
2. Zone B v0.7 共 9 個模組：`cw5_regge_hmc`（對數邊長 HMC＋SplitMix64＋測度雅可比）、`cw5_regge_hessian`（`H^(R2)`／`H^(EH)`／微分同胚零模）、`cw5_regge_ensemble`（四表）、`cw6_double_wall_regge`（5-cell 兩能階／D6 雙牆腔）、`cw6_double_wall_cavity`（真 3D `D_6` 腔 `2n=266`）、`cw6_chiral_quench`／`cw6_chiral_quench_ops`（16V 稀疏 Callias 淬火）、`cw7_dynamic_tower_rge`（動態雙牆頻率塔 RGE，513 行）、`cw7_regge_collins_oneloop`（BFS 嵌入＋P1/Whitney＋單圈 Collins，749 行）。套件鎖：`cw5_regge` 5 道、`cw6_double_wall` 5 道、`cw7_collins_and_tower` 4 道（含 `cw7_dynamic_tower_locks` 1 道）；Lean 第 4 錨點 `whitney_tet_curl_annihilates_grad` 於 `cw7_regge_collins_oneloop.rs` 第 21 行。
3. 集中稽核鎖由 15 道升為 **18 道**（v0.7 新增 3 道：`audit_v07_w1_w2_regge_5cell_and_d6_hessian`、`audit_v07_w3_double_wall_csaki_and_chiral_quench`、`audit_v07_w4_dynamic_tower_and_regge_collins`），v0.8 再升為 **21 道**（新增 `audit_v08_w1_o5_and_sm_two_loop_rge`、`audit_v08_w2_unitarity_ewpo_and_corridors`、`audit_v08_w3_d6_fopt_bounce_and_direct_lhc`），v0.9 再升為 **23 道**（新增 `audit_v09_radion_conformal_trace_anomaly_and_lhc_bounds`、`audit_v09_acoustic_spectral_dimension_and_d6_filter`，每條 `< 0.3 s`），v0.9.2 再升為 **25 道**（新增 `audit_v092_lorentzian_wdw_chord_and_page_wootters_bounce`、`audit_v092_lefschetz_thimble_matches_wdw_and_flt_audit`，每條 `< 0.4 s`），純 Rust `< 20 s` 量級。
4. Playground 29 份範本 = 7 核心 + 11 v0.6 + 4 v0.7 + 3 v0.8 + 2 v0.9 + 2 v0.9.2；每個 v0.7／v0.8／v0.9／v0.9.2 `kind` 直接接上對應 `sim_search::suites::*` 公開表函式。v0.8 的 7 個模組（`cw8_*`）、v0.9 的 2 個模組（`cw9_*`）與 v0.9.2 的 2 個模組（`cw10_*`）全在 Zone B，Zone A 零行改動。

## 圖 8｜v0.9.3 重現性與文件出版管線

```mermaid
flowchart TB
  subgraph Exec["Canonical 長表執行"]
    Specs["experiments/*.toml<br/>+ example binaries"] --> Accel["sim-search --features accel-accelerate<br/>Apple Accelerate 後端"]
    Accel --> Results["results/*/tables.txt"]
    Pure["PureRust Zone A 參考核<br/>golden tests / audit locks"] -.-> Accel
  end
  subgraph Checks["驗證與來源"]
    Results --> Gates["tests / ignored / six gates / Lean anchors"]
    Gates --> Provenance["results/README.md<br/>backend provenance・C1W caveat"]
  end
  subgraph Docs["公開文件"]
    Results --> Book["docs/book + docs/book/en<br/>12 章 mdBook"]
    Results --> Mono["docs/monograph<br/>English / Chinese Typst"]
    Book --> Pages["GitHub Pages / and /zh/"]
    Mono --> Pdf["release-assets<br/>EN 57p / ZH 56p"]
    Arch["architecture + diagrams"] --> Pages
    Arch --> Readme["README / docs index"]
  end
  Checks --> Book
  Checks --> Mono
```

**流程要點**
1. 長表以 Apple Accelerate 執行；PureRust 只作 Zone A 真值參考與基本數值檢測。
2. C-1/C-1W 長規格與 stored results 同樣以 Accelerate 基準保存，metadata 記錄 solver。
3. `results/README.md` 記錄 backend provenance 與 C1W caveat；文件出版分成 Git Page 中英 12 章書與中英好讀版 PDF。
4. 中英對照網路版 `/monograph/` 已移除，不再建置。

## v0.7-W4 實測摘要（`results/w7_4_regge_collins_and_tower/tables.txt`）

| 牆 | 核心實測 |
| :--- | :--- |
| 牆 3 動態雙牆頻率塔 RGE | 靜態基線 `(ΔV=0, φ=0)` 與 `cw3_double_wall` 逐位一致：`R_wall=200.121973/79.378490 ℓ_P`（ρ=1/6.356、b=0），最大 `|Δ|=1.14e-13`、`fp_res≤4.07e-14`；Table 1 160 列＋五項 5-cell 對照列；Table 2 16 列 `ω_log=13.057005`；Landau 誠實：`ρ=1,b=+4` 靜態 A/B `α⁻¹=-15.769`、mode B `ρ=1,b=+1` 動態 `ΔV=-0.8` 為 `-16.374`，`ρ=6.356` 全部 b_KK 維持正值（主列最小 25.441、含 5-cell 最小 16.993）；PSI/ILL：`ρ=1` 全通過，`ρ=6.356` 僅 `b=-7.333`（134.460）通過，其餘 `79.378/75.015/64.433` false |
| 牆 4 單圈 Collins（QG-3B） | BFS 嵌入誤差 `2.908784e-14`；`||S^(1)d_0||∞=3.288975e-15`、`||ΔS^(1)d_0||∞=3.227196e-19`；static 平直 D6 `c_sc=0.877130`／`c_EM=0.899311`（EM aniso `0.010565`）、Z3 `0.940836`／`0.933862`（`0.067354`）、Poisson `1.179752`／`1.017232`（`0.099460`）；動態 `γ=2/.5/.15` 之 `aniso_ratio_vs_static`：D6 `15.079/12.421/22.158`、Z3 `2.621/2.918/3.136`、Poisson `1.089/0.957/0.924`；`g_loop=0.4 vs 0.2` 二次方比 `4.000000`（scalar／EM） |

> 以上數字均抄自 `results/w7_4_regge_collins_and_tower/tables.txt`（Table 1 160 列、Table 2 16 列、Table 3 12 列、Table 4 14 列，共 216 行）；本圖僅鏡射，不重算。

## v0.8-W1／W2 實測摘要（`results/w8_1_singlet_rge/tables.txt`、`results/w8_2_sm_bsm_scan/tables.txt`）

| Wave | 核心實測 |
| :--- | :--- |
| v0.8-W1 兩圈 `SM+σ+N_R` RGE＋LHC IR 裁判 | 純 SM 兩圈基準（`m_t=172.57`、`alpha_s=0.1180`）：`lam_mt=0.125988`、`yt_mt=0.932859`、`mu_inst=2.684523e10 GeV`、`lam_min=-0.011567`、`lam_Island1/2=-0.011542/-0.011502`、規範非統一 `alpha_1^-1/2^-1/3^-1=37.8116/45.6661/44.9883`；Buttazzo 參考 `(173.34, 0.1184)`：`mu_inst=4.498203e9`、`lam_min=-0.015573`；O(5) 兩圈精確歸約殘差 ≤ `4.441e-16`、RK4 步長收斂 `|Δlam|≤4.219e-15`；重單態 `1.000e10 GeV`、`y_nu=0`：`lam_h_UV1/UV2=0.509336/0.533494`、`uv_hit=true`，`1.000e11 GeV` 為 `stable_all=false` |
| v0.8-W2 精確么正性＋4D Sobol＋EWPO＋四軌走廊 | Table 1A 破缺支精確走廊：`m_sigma=500, lam_s=0.18, sign=+1` 雙島交集 `[0.217693, 0.224642]`、`m_sigma=1000` 為 `[0.109000, 0.112512]`；Table 1B 3D Sobol 漏斗（4096／8192）：`+stable_all=39.2578%`／`39.4897%`、`+unitarity=23.6816%`、`+dual_uv_hit(all-green)=0.4883%`／`0.5249%`（20／43 點）；Table 2A 95 GeV：Z2-破缺混合 0 個 stable／legal／all-green（EXCLUDED），Z2-守恆未混合 2048 掃描中 `stable_all=1762`、`legal=493`、`all_green=3`、走廊 `lam_hs∈[0.295315,0.296540]`（SURVIVES）；Table 2B `lam_s=0.05` 之 `lam_h_UV1/UV2=+0.46595/+0.57290`；Table 3 `M_sigma=1e8, y_nu=0` 走廊 `lam_hs∈[0.179088,0.186610]`；Table 4 W3 FOPT Top-10 全綠基準點 |
| v0.8-W3 直接 LHC `hh/ZZ`＋`D_6` 雙場 FOPT | 直接 LHC 500 GeV `direct_lhc_pass=false`（`sigma_hh=55.95 fb > 25`）／1000 GeV pass；T=0 全局真空 95 GeV EXCLUDED；0D 118 GeV `v_c/T_c=2.2696`（1L-Daisy `3.7288`）；1D 125 GeV `T_n=136.8893 GeV, S3/T_n=140.0000, Derrick=1.00022`；3D `D6` `wall_aniso_cv=2.5e-16` vs `Z3` `8.167e-3`（模組 `cw8_fopt_potential`、`cw8_d6_fopt`，結果表 `results/w8_3_d6_fopt/tables.txt`，`.vtu` `results/vtu/w8_fopt_bubble_d6.vtu`） |

> v0.8 的三項實驗由 3 份新範本一對一覆蓋：W1 → `w8_singlet_rge.toml`；W2 → `w8_sm_bsm_scan.toml`；W3 → `w8_d6_fopt.toml`。本圖僅鏡射，不重算。

## v0.9-W1／W2 實測摘要（`results/w9_1_radion_and_acoustic/tables.txt`）

| Wave | 核心實測 |
| :--- | :--- |
| v0.9-W1 Radion 跡反常光譜刀（`cw9_radion_spectrum`） | `xi=1/6 1000 GeV `BR(jj)=0.9693`、`BR(ZZ)=7.98e-3`、`BR(hh)=6.31e-3`、`all_green=true`；`Lambda_phi^min(1 TeV)=1.146`（xi=0 `6.603`）；125 GeV `chi2=0.1510`；SM `Gamma_LO(h->gg)~0.195 MeV`、`Gamma(h->gammagamma)~9.2 keV`` |
| v0.9-W2 幾何頻率與聲學宇宙譜（`cw9_acoustic_universe`） | ``d_s(1e15)=4.0000`、峰值 `6.355/6.051`、`d_s(1e20)=0.014`；D6 濾波器 `1.843e3`、跨牆 `8.87e-4/3.30e-7/3.30e-11`、R 牆 `0`；ν `Delta y/sigma_w=7.591`` |

> v0.9 的兩項實驗由 2 份新範本一對一覆蓋：W1 → `w9_radion_spectrum.toml`；W2 → `w9_acoustic_universe.toml`。v0.9 物理數字已於封板時填入；本圖僅鏡射，不重算。

## v0.9.2 實測摘要（`results/w10_1_lorentzian_4d_qg/tables.txt`）

| Wave | 核心實測 |
| :--- | :--- |
| v0.9.2-QG-4A 對稱約化 Midi-Superspace 4D 洛倫茲 Mixmaster WDW 耦合和弦（`cw10_lorentzian_wdw_chord`） | 2D `(beta_+, beta_x)` Mixmaster 剪力和弦譜收斂 `M=1,2,4,8`＋辛 DeWitt 守恆流鎖；Page–Wootters `D2` 時鐘 4D 量子反彈、混合 Q3 短距真空反作用與五能標「撥弦」對照表；核心實測：Table 1 `E0=13.655673`、`E1=27.006838`、`E2=27.348457`、`E2−E1=0.341620`（1.265%，D3 雙重簡併之方格格點偽影，O(h²) 朝 0 收斂，照實報告）、M=8 `lambda_min(Hβ)=8.829927`、`probe_rel=4.631e-2`、`spectrum_res≤5.208e-12`；辛 DeWitt `Q_DW mean=1.000000`、`max_drift=1.155e-14`；Table 2：`a_bounce=0.24003058`、`min_alpha=-1.426989`、`Hβ_post_max=73.690349`、`norm_drift=2.220e-15`、`time_rev=2.137e-15`、`phi_chord=217.564712`、`dln a/dlnΛ=0.195986`；Q3 on：`a_bounce=0.23949701`（Δ−5.336e-4）、`ΔPhi=+0.0790179`；五能標：僅 M_KK 可辨（`(E/M_Pl)^4=3.836e-5`、`a_bounce=0.24006669`、`ΔPhi=-8.674e-3`），EW/TeV/PS-3/R² 之 `(E/M_Pl)^4` 低於 f64 解析度（`1.045e-64/2.843e-62/4.316e-30/2.303e-20`，線性響應誠實報告） |
| v0.9.2-QG-4B 真・洛倫茲 Picard–Lefschetz 複數頂針路徑積分（`cw10_lefschetz_thimble`） | 零 Wick 旋轉複數頂針積分、相位無震盪殘差、對路徑 I 4D WDW 微分方程全階交叉驗證 `res_WDW < 1e-7`；FLT 微擾穩定性 `w_damp(q0, l)` 跨喉部相變診斷（深穿隧區 `w_damp < 0` 照實報告、`q0 > 3.0` 後歸零）；核心實測：Table 3：8 列皆 `region=tunneling`、單鞍點、`monotone_decay=true`；`max res_WDW=1.716e-9 < 1e-7`、相位殘差 `4.44e-15..8.88e-15 < 1e-11`；例 q0=0,q1=6：`G_L=2.399e-3+7.280e-4 i`（`|G_L|=2.507e-3`）；Table 4：`q0<3` 全 `w_damp<0`（如 q0=0.05, ℓ=6 → `-19.30`；q0=2.95, ℓ=0 → `-0.3746`），`q0=3.50` 三 ℓ 皆 `0.0`，`tunneling` 欄照實 |

**v0.9.2 誠實科學邊界（必讀）**：`QG-4A` 與 `QG-4B` 均屬**對稱約化 Midi-Superspace（4D Bianchi IX／I_h 約化）** 層級的 4D 洛倫茲量子重力雙線實測與精確交叉驗證；FLT（2017）穿隧區微擾不穩定性（`w_damp < 0`，深穿隧區即使有有限 `D6` 核心 `q0 > 0` 仍存在）**照實報告、絕不偽作假綠**，唯有跨過古典喉部 `q0 >= 3k/Lambda = 3.0` 進入純實數洛倫茲反彈區才歸零；本波**不宣稱**已解決無限制全自由度 4D 洛倫茲路徑積分符號問題、4D Pachner 拓撲翻轉或非均勻 Dirac 約束代數反常（上述保留為 `v1.0+` 開放研究題目）。v0.9.2 的兩項實驗由 2 份新範本一對一覆蓋：QG-4A → `w10_lorentzian_wdw_chord.toml`；QG-4B → `w10_lefschetz_thimble.toml`。本圖僅鏡射，不重算。
