# ARCHITECTURE v1.9.0（FROZEN — `sim-v0.9.3` 公開遊樂場版：37 項實驗＋OP-MPS-01 診斷）：Jecision `e8-simulator` 憲法與核心合約

> **修訂聲明（`v1.8.0` -> `v1.9.0`，2026-12-16）**：本版為 `sim-v0.9.0` 之後 **v0.9.2 單一波次（公開前最後壓軸升級）** 全數封板後之憲法壓縮（Spec Compaction）。納入並鎖死：**(1) Zone A 100% 零行改動**（v0.9.2 全部新碼落在 Zone B）；**(2) Zone B v0.9.2 兩模組 `cw10_lorentzian_wdw_chord`（`QG-4A`）、`cw10_lefschetz_thimble`（`QG-4B`）與 2 項新實驗（對稱約化 Midi-Superspace 4D 洛倫茲 Mixmaster WDW 耦合和弦、真・洛倫茲 Picard–Lefschetz 複數頂針）**；**(3) 集中數字稽核鎖 `23 -> 25`、Lean 4.36.0 `10 模組 / 41 錨點 -> 11 模組 / 45 錨點`（新增 `LorentzianChord.lean` 4 條整數定理）**；**(4) 統一 Playground 入口擴至 **29 份**範本（7 核心＋11 v0.6＋4 v0.7＋3 v0.8＋2 v0.9＋2 v0.9.2）、`V06_SUITES` 白名單 22 kind**；**(5) `Cargo.toml`／`Cargo.lock` 工作區版本 `0.9.0 -> 0.9.2` 與累計 **37 項**實驗索引**；**(6) v0.9.2 誠實科學邊界（對稱約化 Midi-Superspace、FLT 穿隧區微擾不穩定性照實報告）與 Tier A／B／C 分級**。本檔已通過 Gate 4／Gate 5 潔淨檢核，取代 `architecture_v1_8_0.md` 成為全倉唯一權威技術憲法（`architecture_v1_8_0.md`／`v1.7.0`／`v1.6.0`／`v1.5.0`／`v1.4.0` 保留為歷史快照）。

> **v0.9.3 公開版附記（2026-12-19）**：`sim-v0.9.3` 是診斷與重現性修訂波次，不是新的架構波次。新增 OP-MPS-01 route-A 兩圈 RGE 診斷（`cw8_mps_o5_probe` example → `results/w8_4_mps_o5_probe/tables.txt`，附 1 道快速鎖）；37 項實驗索引、29 份範本、25 道集中稽核鎖、Lean 11 模組／45 錨點均不變，Zone A 零改動。公開文件調整為中英 12 章 mdBook＋中英好讀版 PDF（八章中英對照網路版已移除）。`sim-v0.9.3` 的 stored results 重現性修訂與 C-1W 有限尺寸 caveat 見 `CHANGELOG.md`／`results/README.md`。長表 canonical 結果使用 Apple Accelerate；PureRust 是 Zone A 參考核與基本數值檢測路徑。

* **狀態**：**FROZEN v1.9.0；現行公開發佈為 `sim-v0.9.3`（2026-12-19，Cargo `0.9.3`；封板 commit 與 `VERIFIED_TREE_SHA` 以 annotated tag `sim-v0.9.3` 與 `CHANGELOG.md` 為準）**
* **v0.9.2 單一波次 commit 對照**：`QG-4A`＋`QG-4B` 同落於 `sim-v0.9.2` 封板 commit（`cw10_lorentzian_wdw_chord`、`cw10_lefschetz_thimble`、`LorentzianChord.lean`、25 鎖、29 範本）；commit 與 tree SHA 一律以 annotated tag `sim-v0.9.2` 與 `CHANGELOG.md` 為準，不在此杜撰短碼。
* **Errata／歷史修正**：`v1.5.0` 摘要表 Wave 2 的兩個 commit 標籤曾在封板前對調，已由勘誤 commit `b99a328` 修正為 A-1／A-7 `342df43`、A-4 `3d5d679`、A-5 `c8c75b1`（不更動任何實驗數字）；`v1.6.0`／`v1.7.0`／`v1.8.0`／`v1.9.0` 沿用已修正對照。v0.7、v0.8、v0.9 與 v0.9.2 各波忠實偏離與規格勘誤見 `CHANGELOG.md` 與第五節；所有數字一律以 `experiments/EXPERIMENTS_INDEX.md` 為唯一真值（v0.9.2 數值高亮已於封板時自 `results/w10_1_lorentzian_4d_qg/tables.txt` 填入）。
* **專案定位與雙軌倉庫邊界**：
  * **歷史封卷倉（唯讀快照）**：已封卷論文（Papers 2–6）之單檔驗證倉庫為永久歷史重現快照，絕不回溯修改。
  * **現行框架倉（`e8-simulator`，雙授權 `MIT OR Apache-2.0`，聯絡 `dev@jecision.com`）**：承接 Papers 2–6 全部黃金回歸鎖，並工程化為可擴展、資料驅動（`.toml`）、具稀疏動力學與量子重力測試能力之 `v2` 多信使離散幾何模擬框架。
  * **對外命名紀律**：中文內部筆記可沿用「正則子」統稱；**所有英文公開文件、程式碼註解、CLI 說明與論文一律採用標準主流術語**（`Icosahedral Quasicrystal DEC Mesh / Regulator`、`Canonical D6 -> H3 Cell Complex`、`Geometric-Frequency Quasicrystal DEC & Spectral Playground`），嚴禁自創粒子感英文新詞或誇稱終極大一統理論。
* **五條不可妥協之科學與 SSOT 憲法**：
  1. **Paper 1 絕對隔離（Gate 4）**：嚴禁在程式碼、註解、文件、架構圖、票據或腳本中出現任何禁用之 Paper 1 識別字或連結；`e8-simulator` 僅承接 Papers 2–6 之離散幾何與現象學。
  2. **Paper 5 版本鎖死（Gate 5）**：一律鎖定 `v2.0.1`（Version DOI `10.5281/zenodo.24791749`），嚴禁引用已撤回之舊版標記或重力數值。
  3. **`sim-oracle` 抽取紅線**：高能兩圈 RGE、精確 $(\pi/4)$ 質子衰變、NuFIT 6.0 與 $\Delta N_{\mathrm{eff}}$ 嚴格源於 `src/phase13/e8_paper4_t2..t5*.rs`，嚴禁誤用 `phase10` 舊模板。
  4. **SSOT 與假說嚴格分區**：已封卷論文常數（`ssot_papers`）與 Phase 14 探索目標（`phase14_targets`）於模組與命名層級嚴格分離，絕不混標。
  5. **真・編譯期盲測隔離（Gate 3，防 Feature Unification）**：盲測保險箱僅存在於 `sim-oracle` 之可選 feature `blind-eval` 內；**`sim-cli` 為全工作區唯一合法開啟者**，`sim-search` 與其餘 crate 嚴禁啟用該 feature，CI 強制執行獨立 `cargo check -p sim-search --all-targets` 與無 feature `cargo test -p sim-oracle`。

---

## 一、四層優化模型 × 純淨防火牆（Pragmatic DDD + DOD）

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

### 1. 根 `Cargo.toml` Workspace 與建置 Profile 憲法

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

* `[profile.test]` 維持 `opt-level = 2`、`[profile.release]` 維持 `lto = "thin"`；封板數值一律以 release 為準。
* `sim-v0.9.2` 封板時 `Cargo.toml` `[workspace.package].version = "0.9.2"`，全部 6 個 workspace crate 繼承；`Cargo.lock` 六個 `sim-*` 套件版本同步為 `0.9.2`（`cargo update --workspace` 刷新）。
* `[workspace.lints.rust] unsafe_code = "deny"`：Zone A 四 crate 首行強制 `#![forbid(unsafe_code)]`（Gate 2）；Zone B 僅 `src/accel/accelerate_ffi.rs` 經審計局部允許並逐處附 `// SAFETY:`。
* `[workspace.lints.clippy] all = warn`：刻意不開 pedantic／missing_docs，避免迫使改動已驗證物理變數名與浮點運算順序（會破壞同機逐位元回歸鎖）。

### 2. 各 Crate 依賴、Feature 與安全白名單矩陣（CI 強制檢查）

| Crate | 區域 | `unsafe` 權限 | 允許依賴之內部 Crate | 允許外部 Crate / Feature 規範 |
| :--- | :---: | :---: | :--- | :--- |
| `sim-core` | Zone A | **`forbid`** | 無 | **無（嚴格 $0$，含 `normal,dev,build`）** |
| `sim-geom` | Zone A | **`forbid`** | `sim-core` | **無（嚴格 $0$）** |
| `sim-fields` | Zone A | **`forbid`** | `sim-core`, `sim-geom` | **無（嚴格 $0$）** |
| `sim-oracle` | Zone A | **`forbid`** | `sim-core` | **無（嚴格 $0$）**；定義 `[features] blind-eval = []`（預設關閉） |
| `sim-search` | Zone B | `deny`（僅 `accel/accelerate_ffi.rs`） | `sim-core`, `sim-geom`, `sim-fields`, `sim-oracle`（**嚴禁 `blind-eval`**） | `rayon`；可選 `accel-accelerate`（系統 framework，零第三方 crate）與 `accel-cusolver`（骨架） |
| `sim-cli` | Zone B | `deny` | 全部 workspace crates（**唯一合法開啟 `sim-oracle/blind-eval`**） | 僅用 `std`（含純 Rust SHA-256 盲測指紋 gate） |

### 3. 程式碼品質與模組邊界準則（`CODE_QUALITY_BEST_GUIDE` 入憲）
* **單檔行數紅線**：新模組與重構模組一律維持 **`< 1,000` 行**（`v0.6` 全 11 個 `cw*` 套件與 `playground.rs` 均符合）；v0.7 新增的 2 個 `cw7_*` 模組與 v0.8 新增的 `cw8_*` 模組維持 **`< 750` 行**；v0.9.2 新增的 `cw10_*` 模組、example、鎖檔與測試檔一律維持 **`< 750` 行**，library 零 `.unwrap()`／`.expect()`／`println!`。
* **Library 零 Panic**：函式庫熱路徑嚴禁 `.unwrap()`／`.expect()`；輸入驗證、維度不符、非有限值與數值分解一律以型別化 `Error`（`FieldsError`／`SuiteError`／`GeomError`）回傳。CLI 邊界層可 `expect` 於測試與命令入口。
* **統一後端工廠**：所有套件與管線一律經 `sim_search::ComputeBackend::select()`，禁止跨套件複製 `#[cfg(feature = "accel-accelerate")]` 樣板。
* **一等公民對照網格**：`MeshKind::{D6, CubicZ3, PoissonVoronoi}` 統一建構（固定確定性種子）。

---

## 二、三階度規 × 三把尺 × 四信使：`v0.6` → `v0.9.3` 實驗總表

### 1. 三階幾何度規與量子重力底座（層級嚴格區分）

* **Layer 1 — 空間均勻常數 SPD 應變張量 $g_{ij}$**（`MetricBackground::{Flat, Conformal, Diagonal, General}`）：於物理座標 $\mathbf{y}_\parallel = S\mathbf{x}_\parallel$（$g = S^2$）重建正定 3D Voronoi。
* **Layer 2 — 空間變化 ADM 共形度規場 $g_{ij} = \psi_c^4\delta_{ij}$**：離散 3D 里奇曲率 $R_u^{(3)} = -8\psi_{c,u}^{-5}(\Delta_{\mathrm{DEC}}\psi_c)_u$ 驅動 $\tilde{\star}_{0,u} = \psi_{c,u}^6 V_u$、$\tilde{\star}_{1,uv} = \psi_{c,u}\psi_{c,v} w_{uv}$。
* **Layer 3 — 量子重力判據層**：`cqg_quantum_gravity`（`QG-1A/1B`、`QG-2A`）＋ `v0.6` Wave 4 的 `A-2`（`QG-2B` 自旋-2）、`A-3`（`QG-2C` WDW 反彈）、`B-4`（`QG-1B` 自適應視界）＋ `v0.9.2` 的 `QG-4A`（對稱約化 Midi-Superspace 4D 洛倫茲 Mixmaster WDW 耦合和弦）與 `QG-4B`（真・洛倫茲 Picard–Lefschetz 複數頂針）。

### 2. `v0.6` Waves 1–4 全 15 項實驗（Pool A 8/8 ＋ Pool B 7/7）

| Wave | 實驗 | 套件模組 | 核心實測（`results/*/tables.txt` 為唯一真值） | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **A-6** 塞曼等距 | `cw1_zeeman_wavepacket` | D6 五線等距；Z3 假劈裂 0.109；D6 `span/(4B) = 0.6597`（照實非 1.0） | `2c97e33` |
| 1 | **B-1** 內空間 C-3b | 同上 | L=2：D6 `1.972052e-2` < Z3 `2.222118e-2`；L=3：D6 `4.0543e-3` vs Z3 `9.7749e-3`，`gamma_D6 ≈ 4.20` | `2c97e33` |
| 1 | **A-8** 磁單極波包 | 同上 | `n_D=5` 橫向偏折 `-0.157586`（自由 `5e-16`）、反演 `2.33e-15`、5 幀 VTU/PVD | `2c97e33` |
| 1 | **B-7** 反波函數 | 同上 | `|Φ+ - Φ-| = 0`、`|J+ + J-| = 0`、`J± = ∓1.695780372`、量測半徑 `r0 2.490964 -> 2.005177`（收縮）；Table 4 | `2c97e33`＋`5034b4a` |
| 2 | **A-1** U(1) Meissner | `cw2_gauge_higgs` | 磁能 `2 Σ star2 sin²(F/2)` ＋ Kahan；FD 混合 `1.3e-9`／方向 `4.4e-9`、`max_grad < 1e-7`；`B_core/B0` 以 $\Sigma star2 F(v)F(0)/\Sigma star2 F(0)^2$ 定義 | `342df43` |
| 2 | **A-4** SU(2) 刺蝟 | `cw2_su2_monopole` | Wu–Yang 初態 ＋ BB/Armijo；FD `2.65e-9`／`2.69e-10`；D6 λ=0 `E_total = 11.599 < 20`；gauge abs `1.78e-15` | `3d5d679` |
| 2 | **A-5** 8V Wilson–Callias | `cw2_jackiw_rebbi` | 真 `8V × 8V H_JR`；trivial `|E0| = 1.504710/1.512968`；hedge `rW=.05`：`E0 = -5.2076e-2`、sector `-0.999`、singlet `0.9995`、`r_rms = 0.651` | `c8c75b1` |
| 2 | **A-7** 雙準晶門戶 | `cw2_gauge_higgs` | 604 雙腔 ＋ 606 正剛度熵矩陣；`S_full < 5e-11`、`S_L` 單調、`min_nu > 0`、`control_diff > 1e-4`；norm drift `1e-14` | `342df43` |
| 3 | **B-5** 雙牆腔 | `cw3_double_wall` | 16 組固定點 residual $\le 7.1e-15$：`(1,0) R_wall = 200.121973`、`(6.356,0) R_wall = 79.378490`；`gamma=1e-6` rel `2.27e-11`；`ΔZ(π) = -5.981e-6`、AB 餘弦律比值 `0.49992` | `792dc90` |
| 3 | **B-3** 雙向自洽 QG | `cw3_self_consistent_qg` | `η_c ∈ (.15,.20)`；`η ≤ .15` smooth `r_rms 2.908–3.282`、`η = .20/.30` collapsed `.0753/.0617`；模第一定律 rel `9.5e-9–2.3e-6`；$\psi_c^* = 5/4$ Lichnerowicz 峰值 | `0f59815` |
| 3 | **B-2** 大球腔塌縮 | `cw3_collapse_phase` | R=18 virial `0.979605/0.994782`；`alpha_c(16/20/24/28) = 0.271240/0.153687/0.088013/0.048706`；`lambda_c(.20/.24/.28/.32) = 5.466/11.140/17.825/25.630` | `0d74446`→`923d2ca` |
| 3 | **B-6** C-1 隨機視窗 | `cw3_c1_window_probe` | Table 4A HardStep `a_tau* = 1.254128`；Table 4B 系綜 `a1_geom 6.11% -> 5.23% -> 4.54% -> 1.77%`、`a1_spec 14.36% -> 11.28% -> 10.63% -> 5.91%`、`max_div < 1e-14` | `1aa7ddf`→`de2cdbd` |
| 4 | **A-2** 自旋-2 重力子 | `cw4_spin2_graviton` | D6 `c_sq = .985/.985/1.928/1.928/2.243`；`c_GW .934989` vs `c_EM .963872`（diff `.02888`）；同網格 `d1d0 1.6e-29`；12 方向 `ptp_eta2 .005066`；Verlet reversal `3.33e-16`；VTU `qg2b_gw_wavepacket.vtu` | `740248a`＋`4bb2a0f` |
| 4 | **A-3** WDW 量子反彈 | `cw4_quantum_bounce` | 固定座標裸 ZP `355.77 -> 88.94`、實體 `E_IR 6.67 -> 20.00`；`a_p = .261221`、`alpha_c(.0) = .169772`；`R_bounce = 1.646624`、`t = 3.0`、`R_rebound = 5.2035`、古典 `t_sing = 3.435 < 6`；norm `2.2e-16` | `0d9a6eb` |
| 4 | **B-4** 自適應視界 | `cw4_adaptive_horizon` | 3A：`S_adapt .916296 -> 2.733989`、slope `.027237`、R² `.990768`、`GN 9.178708`、`S/A_vor .015255–.017341`、`fixed_ratio .936718`、Pisot `2.983741`；3B：`r_h .3995M`、`r_h_phys 1.931M`、`psi_H 2.198657`、`S 1.1725 -> 2.6510`、比例回歸 R² `.983982/.988941` | `1a8a63c` |

### 2b. `v0.7` Waves 1–4：Zone A Regge 幾何＋5 項新實驗

| Wave | 項目／實驗 | 模組 | 核心實測（`results/*/tables.txt` 為唯一真值） | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Zone A `sim-geom::regge`（基礎，不計入 5 項實驗數） | `sim_geom::regge` | 4 檔純內稟模組；`D6` `V=495,E=2606,E_int=1706,E_deep=734,F=3924,T=1812,χ=1,max|eps|=3.55e-15`；`Z^3` `V=389,E=2044,E_int=1252,E_deep=388,F=3048,T=1392,χ=1,max|eps|=1.78e-15`；6 道黃金鎖 | `b8b1796` |
| 2 | **QG-3A** 動態 Regge＋R² HMC | `cw5_regge_{hmc,hessian,ensemble}` | 5-cell 規範點 `(γ=0.5, λ_V=0.2)` 為鞍點（10 個 FD Hessian 特徵值 9 負，`λ_min=-41.4`）；穩定點 `(γ=1, λ_V=10)`：`sd_eq=.9397–1.0190`、`jarzynski=.9904–1.0007`、`beta*var=2.78e-3–3.31e-3`；Table 2 `n_zero_r2=93/81/69`（D6/Z3/Poisson）、`n_zero_eh=97/87/69`、`gamma_crit=5.388e-2/4.744e-2/3.949e-2`；Table 4 `eps_rms` 隨 γ 下降單調上升（D6 `0.078→0.277`） | `1f69c8f` |
| 3 | **牆 1** 動態耦合雙牆 | `cw6_double_wall_regge`、`cw6_double_wall_cavity` | 5-cell：`ΔV=+3` → `R_w*=3.485603, p_L=0.016217, η=0.120678`；`ΔV=-3` → `R_w*=3.743529, p_L=0.988339, η=0.893657`；D6 腔：`dw` `p_L_gs` 由 `ΔV=-0.8` 之 `0.998658` 塌陷至 `ΔV=+0.8` 之 `0.001356`；`Z_harm(ΔV=0)` 於 `φ=0/π/2/π` = `42.27756/42.43472/42.64407`；joint `grad_norm ≤ 8.72e-11` | `f6f2e2c` |
| 3 | **牆 2** 16V 手性淬火 | `cw6_chiral_quench`、`cw6_chiral_quench_ops` | `θ=0` → `χ_tot=-1.05e-15`；`θ=±π/2` → `χ_tot=∓0.470549`、`P_L=0.7458/0.2542`、`norm_drift=1.8e-14`、`bulk_leakage=0.06375`、`pred_2lvl=-0.5229`；`τ_q=0.2/0.8/2/5/12` → `χ=+0.8186/+0.5164/-0.4705/-0.6012/-0.1389`；反湯川 `χ=0.0276`；時間反演 `1.626e-14`、末態核心機率 `0.968382` | `f6f2e2c` |
| 4 | **牆 3** 動態雙牆頻率塔 RGE | `cw7_dynamic_tower_rge` | 靜態基線 `(ΔV=0, φ=0)` 與 `cw3_double_wall` 逐位一致：`R_wall=200.121973/79.378490 ℓ_P`（ρ=1/6.356、b=0），最大 |Δ| `1.14e-13`、固定點殘差 `fp_res ≤ 4.07e-14`；Table 1 共 160 列（mode A/B × ρ∈{1,6.356} × ΔV∈{0,±0.8} × φ_AB∈{0,π/2,π} × b_KK∈{-7.333,0,1,4}，另含 `A_5cell`／`B_5cell` ΔV∈{-3,0,+3} 對照列）；Table 2 16 列 `ω_log=13.057005`、PSI/ILL 餘裕 `+258.087/+53.560/…/−16.467`。**Landau 誠實**：`ρ=1,b=+4` 之靜態 A/B `α⁻¹(M_lat,UV)=-15.769`；mode B `ρ=1,b=+1` 於 `ΔV=-0.8, φ=0` 為 `-16.374`、`ΔV=+0.8, φ=0` 為 `-15.991`（5-cell 對照 `ΔV=+3` 更負至 `-36.334`）；`ρ=6.356` 全部 b_KK 維持 `α⁻¹>0`（主列最小 `25.441`、含 5-cell 對照最小 `16.993`）。**PSI/ILL**：`ρ=1` 全數通過；`ρ=6.356` 僅 `b=-7.333`（`R_wall=134.460 > 80.9`）通過，`b=0/+1/+4` 之 `R_wall=79.378/75.015/64.433` 為 false。 | v0.7 封板 commit |
| 4 | **牆 4／QG-3B** 動態 Regge 單圈 Collins | `cw7_regge_collins_oneloop` | BFS 嵌入誤差 `2.908784e-14`；`||S^(1)d_0||∞=3.288975e-15`、`||ΔS^(1)d_0||∞=3.227196e-19`（離散 de Rham 精確鎖）；static 平直 `D6` `c_sc=0.877130`、`c_EM=0.899311`（EM aniso `0.010565`、`delta_c2_collins=+2.218072e-2`），`Z^3` `c_sc=0.940836`/`c_EM=0.933862`（EM aniso `0.067354`），`Poisson` `c_sc=1.179752`/`c_EM=1.017232`（EM aniso `0.099460`）；動態 `γ=2/.5/.15` 之 `aniso_ratio_vs_static`：D6 `15.079/12.421/22.158`、Z3 `2.621/2.918/3.136`、Poisson `1.089/0.957/0.924`（照實呈現，D6 動態各向異性顯著放大）；Table 4 `g_loop∈{0,0.2,0.4,0.6}` 之 loop shift 為 `0/1.13e-5/4.54e-5/1.02e-4`（scalar）與 `0/1.38e-5/5.53e-5/1.24e-4`（EM），`g=0.4` vs `0.2` 二次方比精確 `4.000000`。 | v0.7 封板 commit |

* v0.7-W4 新檔行數：`cw7_dynamic_tower_rge.rs` **513 行**、`cw7_regge_collins_oneloop.rs` **749 行**（皆 < 750）；套件鎖：`cw5_regge` 5 道、`cw6_double_wall` 5 道、`cw7_collins_and_tower` 4 道（含 `cw7_dynamic_tower_locks` 1 道），集中稽核鎖 **18 道**；Lean 第 8 模組第 4 錨點 `whitney_tet_curl_annihilates_grad` 位於 `cw7_regge_collins_oneloop.rs` 第 21 行。
* v0.7 的 5 項實驗由 4 份新範本覆蓋：QG-3A → `w7_regge_hmc.toml`；牆 1 → `w7_double_wall_regge.toml`；牆 2 → `w7_chiral_quench.toml`；牆 3 與牆 4 共用 `w7_collins_and_tower.toml`。

### 2c. `v0.8` Waves 1–3：兩圈 RGE、精確么正性／EWPO／走廊、直接 LHC＋`D_6` 雙場 FOPT

| Wave | 項目／實驗 | 模組 | 核心實測（`results/*/tables.txt` 為唯一真值） | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **v0.8-W1** 兩圈 `SM+σ+N_R` RGE＋2026-12 LHC IR 裁判 | `cw8_higgs_inputs`、`cw8_singlet_beta`、`cw8_singlet_rge` | 純 SM 兩圈基準（`m_t=172.57`、`alpha_s=0.1180`）：`lam_mt=0.125988`、`yt_mt=0.932859`、`mu_inst=2.684523e10 GeV`、`lam_min=-0.011567`、`lam_Island1/2=-0.011542/-0.011502`、規範非統一 `alpha_1^-1/2^-1/3^-1=37.8116/45.6661/44.9883`；Buttazzo 參考 `(173.34, 0.1184)`：`mu_inst=4.498203e9`、`lam_min=-0.015573`；O(5) 兩圈精確歸約殘差 ≤ `4.441e-16`、RK4 步長收斂 `|Δlam|≤4.219e-15`；獵區 A：95 GeV 全部 `stable_all=false`、重單態 `1.000e10 GeV`、`y_nu=0`：`lam_h_UV1/UV2=0.509336/0.533494`、`uv_hit=true`，`1.000e11 GeV` 為 `stable_all=false` | `e4b5e50`＋`8a01075` |
| 2 | **v0.8-W2** 精確 s-波么正性＋4D Sobol＋1-loop EWPO＋四軌存活走廊 | `cw8_ewpo_sobol`、`cw8_sm_bsm_scan` | Table 1A 破缺支精確走廊：`m_sigma=500, lam_s=0.18, sign=+1` 雙島交集 `[0.217693, 0.224642]`、`m_sigma=1000` 為 `[0.109000, 0.112512]`；Table 1B 3D Sobol 漏斗（4096／8192）：`+stable_all=39.2578%`／`39.4897%`、`+unitarity=23.6816%`、`+dual_uv_hit(all-green)=0.4883%`／`0.5249%`（20／43 點）；Table 2A 95 GeV：Z2-破缺混合 0 個 stable／legal／all-green（EXCLUDED），Z2-守恆未混合 2048 掃描中 `stable_all=1762`、`legal=493`、`all_green=3`、走廊 `lam_hs∈[0.295315,0.296540]`（SURVIVES）；Table 2B `lam_s=0.05` 之 `lam_h_UV1/UV2=+0.46595/+0.57290`；Table 3 `M_sigma=1e8, y_nu=0` 走廊 `lam_hs∈[0.179088,0.186610]`；Table 4 W3 FOPT Top-10 全綠基準點 | `9581640` |
| 3 | **v0.8-W3** 直接 LHC `hh/ZZ`＋T=0 全局真空＋LZ、0D→1D→3D `D_6` 雙場 FOPT | `cw8_fopt_potential`、`cw8_d6_fopt`（＋Step 0 於 `cw8_ewpo_sobol`、`cw8_sm_bsm_scan`） | 直接 LHC：500 GeV 排除、1000 GeV 通過；95 GeV（混態與 Z2）全排除；0D 強 FOPT 黃金窗 118/120/122 GeV `v_c/T_c=2.2696/1.6112/1.1247`（1L-Daisy `3.7288/2.3398/1.8398`）；1D 125 GeV `T_n=136.8893 GeV, S3/T_n=140.0000, Derrick=1.00022`；3D DEC `D6` vs `Z3` `S3_DEC/T=405.94/599.64`、`wall_aniso_cv=2.5e-16/8.167e-3`（結果表 `results/w8_3_d6_fopt/tables.txt`，3D `.vtu` 為 `results/vtu/w8_fopt_bubble_d6.vtu`） | 本封板 commit |

* v0.8 對 Zone A **100% 零行改動**；7 個新模組全在 Zone B `crates/sim-search/src/suites/cw8_*`。W3 另含 4 道 W3 套件鎖（`w3_direct_lhc_kills_500gev_and_passes_1000gev_plus_global_vac_kills_95gev`、`w3_0d_daisy_fopt_finds_strong_vc_over_tc_and_broken_tev_no_barrier`、`w3_1d_o3_bounce_derrick_virial_and_nucleation_tn`、`w3_3d_d6_vs_z3_dec_bubble_wall_convergence_and_isotropy`，包於 `mod cw8_d6_fopt`、純 Rust `< 5 s`）。
* v0.8 的 3 項實驗由 3 份新範本一對一覆蓋：W1 → `w8_singlet_rge.toml`；W2 → `w8_sm_bsm_scan.toml`；W3 → `w8_d6_fopt.toml`。
* **W3 誠實科學邊界**：只交付強一級電弱相變存在性、`v_c/T_c`、1D `O(3)` 成核 `S_3(T_n)/T_n=140`、LISA `(\alpha_{\mathrm{GW}}, \beta/H_n)` 診斷與 3D `D_6` vs `Z^3` 氣泡壁球對稱度，**明確不承諾完整重子數 `eta_B`**（壁速與量子傳輸方程留待 `v0.9+`）。

### 2d. `v0.9` 單一波次（公開試玩收官）：高維重力影子跡反常光譜刀 × 幾何頻率聲學宇宙

| Wave | 項目／實驗 | 模組 | 核心實測（`results/w9_1_radion_and_acoustic/tables.txt` 為唯一真值） | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **v0.9-W1** 高維重力影子（Radion）跡反常光譜刀對撞 2026 LHC | `cw9_radion_spectrum` | `Table 1–2：xi=1/6 1000 GeV `BR(jj)=0.9693`、`BR(ZZ)=7.98e-3`、`BR(hh)=6.31e-3`、`all_green=true`；`Lambda_phi^min(1 TeV)=1.146 TeV`（xi=0：`6.603 TeV`，hh）；125 GeV `chi2=0.1510`；SM 125 GeV 寬度自檢 `Gamma_LO(h->gg)~0.195 MeV`、`Gamma(h->gammagamma)~9.2 keV`` | `sim-v0.9.0` 封板 commit |
| 1 | **v0.9-W2** 幾何頻率與聲學宇宙譜（譜維度流動＋3D `D_6` 雙牆高斯濾波器） | `cw9_acoustic_universe` | `Table 3–4：`d_s(1e15)=4.0000`→峰值 `6.355`→`d_s(1e20)=0.014`；`same_wall` 壓制 `1.843e3`、`cross_wall` `8.87e-4/3.30e-7/3.30e-11`、R 牆 overlap `0`；ν 有效列 `Delta y/sigma_w=7.590757`（0.05 eV 狄拉克湯川）` | `sim-v0.9.0` 封板 commit |

* v0.9 對 Zone A **100% 零行改動**；2 個新模組全在 Zone B `crates/sim-search/src/suites/cw9_*`；新檔嚴格 `< 750` 行、library 零 `.unwrap()`／`.expect()`／`println!`。
* v0.9 新增 4 道套件快速鎖（`tests/cw9_radion_acoustic_locks.rs`，包於 `mod cw9_radion_acoustic`，純 Rust `< 4 s`）：`w9_conformal_radion_ghost_free_and_low_energy_trace_anomaly`、`w9_radion_trace_anomaly_enhances_gg_and_conformal_suppresses_zz`、`w9_spectral_dimension_unfolds_4_to_7_to_0`、`w9_d6_double_wall_gaussian_filter_hierarchy_and_dark_isolation`。
* v0.9 的 2 項實驗由 2 份新範本一對一覆蓋：W1 → `w9_radion_spectrum.toml`（`radion_playground_rows()`）；W2 → `w9_acoustic_universe.toml`（`acoustic_playground_rows()`）；兩者皆零複製物理碼、走 `sim-cli run --spec` 薄接線。
* v0.9 同步把根 `README.md` 升級為 **Public Playground Edition**（2 分鐘 Quickstart、27 範本、35 項分類實驗地圖、Lean 10 模組／41 錨點徽章、Tier A／B／C 科學邊界與 No-Go 表）並新增 `scripts/viz_vtu.py`（純 stdlib 解析 `.vtu` 並印統計；若可匯入 numpy／matplotlib 則輸出 3D 點雲 PNG）；`Cargo.toml` 與 `Cargo.lock` 同步升版 `0.9.0`。
* **v0.9 誠實科學邊界（Tier A／B／C）**：Tier A＝已實測並由 Lean 4 錨點鎖定之離散幾何／代數恆等式；Tier B＝2026 LHC 與 2027 Roman／JUNO 可檢驗或否證之模型預言（非既成觀測）；Tier C＝翹曲能標鴻溝（離散調節器能標與電弱／蒲朗克能標之間的層級落差）未由本框架解決，不得宣稱為終極統一理論。所有 v0.9 數值已於封板時自 `results/w9_1_radion_and_acoustic/tables.txt` 填入。

### 2e. `v0.9.2` 單一波次（公開前壓軸升級）：對稱約化 Midi-Superspace 4D 洛倫茲量子重力雙線

| Wave | 項目／實驗 | 模組 | 核心實測（`results/w10_1_lorentzian_4d_qg/tables.txt` 為唯一真值） | commit |
| :--- | :--- | :--- | :--- | :--- |
| 1 | **v0.9.2-QG-4A** 對稱約化 Midi-Superspace 4D 洛倫茲 Mixmaster WDW 耦合和弦＋Page–Wootters `D2` 時鐘量子反彈 | `cw10_lorentzian_wdw_chord` | Table 1：2D `(beta_+, beta_x)` Mixmaster 剪力和弦基底 `M=1,2,4,8` 譜收斂與辛 DeWitt 守恆流鎖（`< 1e-12` 目標）；Table 2：Page–Wootters `D2` 物質時鐘 `χ` 4D 量子反彈 `a_bounce`、混合 Q3 短距真空反作用、五能標「撥弦」對照（EW 246.22 GeV／TeV 1000 GeV／3-in-1 PS-3 1.11e11 GeV／R² Inflation 3.0e13 GeV／Double-Wall M_KK 1.9166e17 GeV）；核心實測：Table 1 `E0=13.655673`、`E1=27.006838`、`E2=27.348457`、`E2−E1=0.341620`（1.265%，D3 雙重簡併之方格格點偽影，O(h²) 朝 0 收斂，照實報告）、M=8 `lambda_min(Hβ)=8.829927`、`probe_rel=4.631e-2`、`spectrum_res≤5.208e-12`；辛 DeWitt `Q_DW mean=1.000000`、`max_drift=1.155e-14`；Table 2：`a_bounce=0.24003058`、`min_alpha=-1.426989`、`Hβ_post_max=73.690349`、`norm_drift=2.220e-15`、`time_rev=2.137e-15`、`phi_chord=217.564712`、`dln a/dlnΛ=0.195986`；Q3 on：`a_bounce=0.23949701`（Δ−5.336e-4）、`ΔPhi=+0.0790179`；五能標：僅 M_KK 可辨（`(E/M_Pl)^4=3.836e-5`、`a_bounce=0.24006669`、`ΔPhi=-8.674e-3`），EW/TeV/PS-3/R² 之 `(E/M_Pl)^4` 低於 f64 解析度（`1.045e-64/2.843e-62/4.316e-30/2.303e-20`，線性響應誠實報告） | `sim-v0.9.2` 封板 commit |
| 1 | **v0.9.2-QG-4B** 真・洛倫茲 Picard–Lefschetz 複數頂針路徑積分（零 Wick 旋轉） | `cw10_lefschetz_thimble` | Table 3：Halliwell 精確 4D 洛倫茲作用量之 Picard–Lefschetz 複數頂針積分、頂針相位無震盪殘差（`< 1e-11` 目標）與對路徑 I 4D WDW 微分方程全階交叉驗證 `res_WDW < 1e-7`；Table 4：FLT（2017）微擾穩定性 `w_damp(q0, l)` 隨 `D6` 核心面積 `q0` 跨喉部 `q_neck = 3.0` 之相變診斷表（深穿隧區 `w_damp < 0` 照實報告、`q0 = 3.50 > 3.0` 後歸零）；核心實測：Table 3：8 列皆 `region=tunneling`、單鞍點、`monotone_decay=true`；`max res_WDW=1.716e-9 < 1e-7`、相位殘差 `4.44e-15..8.88e-15 < 1e-11`；例 q0=0,q1=6：`G_L=2.399e-3+7.280e-4 i`（`|G_L|=2.507e-3`）；Table 4：`q0<3` 全 `w_damp<0`（如 q0=0.05, ℓ=6 → `-19.30`；q0=2.95, ℓ=0 → `-0.3746`），`q0=3.50` 三 ℓ 皆 `0.0`，`tunneling` 欄照實 | `sim-v0.9.2` 封板 commit |

* v0.9.2 對 Zone A **100% 零行改動**；2 個新模組全在 Zone B `crates/sim-search/src/suites/cw10_*`；新檔嚴格 `< 750` 行、library 零 `.unwrap()`／`.expect()`／`println!`；測試檔包於 `mod cw10_lorentzian_qg { ... }`、純 Rust `< 4 s`。
* v0.9.2 新增 4 道套件快速鎖（`tests/cw10_lorentzian_qg_locks.rs`，包於 `mod cw10_lorentzian_qg`，純 Rust `< 4 s`）：`w10_mixmaster_chord_spectrum_and_symplectic_dewitt_current_lock`、`w10_page_wootters_4d_quantum_bounce_hybrid_q3_and_five_scale_pluck`、`w10_lefschetz_thimble_zero_oscillation_and_exact_wdw_cross_check`、`w10_flt_perturbation_audit_tunneling_vs_lorentzian_neck`。
* v0.9.2 的 2 項實驗由 2 份新範本一對一覆蓋：QG-4A → `w10_lorentzian_wdw_chord.toml`（`cw10_lorentzian_wdw_chord::playground_rows()`）；QG-4B → `w10_lefschetz_thimble.toml`（`cw10_lefschetz_thimble::playground_rows()`）；兩者皆零複製物理碼、走 `sim-cli run --spec` 薄接線。
* v0.9.2 新增 4 個 `// Lean4-Anchor: E8Simulator.LorentzianChord.*`（`cw10_lorentzian_wdw_chord.rs` ×2：`bianchi_ix_taub_potential_nonneg`、`dewitt_symplectic_wronskian_conservation`；`cw10_lefschetz_thimble.rs` ×2：`halliwell_saddle_quartic_factorization`、`lefschetz_thimble_phase_invariance`），同步於 `lean/E8Simulator/LorentzianChord.lean` 證明 4 條純整數定理，全倉達 **11 模組 / 45 錨點**。
* v0.9.2 同步更新 `experiments/EXPERIMENTS_INDEX.md`（**37 項**）、`docs/sim/ARCHITECTURE_DIAGRAMS.md`（v1.9.0）、`docs/sim/CHANGELOG.md` 與根 `README.md`（升版 `sim-v0.9.2`、11 模組／45 錨點、37 項實驗、29 範本），`Cargo.toml` 與 `Cargo.lock` 同步升版 `0.9.2`。
* **v0.9.2 誠實科學邊界（必讀）**：`QG-4A` 與 `QG-4B` 均屬**對稱約化 Midi-Superspace（4D Bianchi IX／I_h 約化）** 層級的 4D 洛倫茲量子重力雙線實測（Tier A）與精確交叉驗證；FLT（2017）穿隧區微擾不穩定性（`w_damp < 0`，深穿隧區即使有有限 `D6` 核心 `q0 > 0` 仍存在）**照實報告、絕不偽作假綠**，唯有跨過古典喉部 `q0 >= 3k/Lambda = 3.0` 進入純實數洛倫茲反彈區才歸零；本波**不宣稱**已解決無限制全自由度 4D 洛倫茲路徑積分符號問題、4D Pachner 拓撲翻轉或非均勻 Dirac 約束代數反常（上述保留為 `v1.0+` 開放研究題目）；所有 v0.9.2 數值高亮已由封板封裝自 `results/w10_1_lorentzian_4d_qg/tables.txt` 填入，任何未達規格預期之量照實記錄。

### 2f. `v0.9.3` 公開版診斷波次：OP-MPS-01 與重現性修訂

* **OP-MPS-01**：新增 `cw8_mps_o5_probe` example，於 route-A `M_PS = 1.11e11 GeV` 執行兩圈 RGE／O(5) 缺口診斷，輸出 `results/w8_4_mps_o5_probe/tables.txt`，並附 1 道快速鎖。它是診斷，不計入 37 項實驗索引。
* **架構計數不變**：37 項實驗／29 份範本／25 道集中數字稽核鎖／Lean 4.36.0 11 模組／45 錨點；Zone A 零改動。
* **重現性修訂**：以當前 Apple Accelerate 輸出同步 C-1/C-1W、C-3、G-1、B-6 與其餘 stored results；C-1W 的三個大腔體點照實保留於 `m_gamma > 1e-12` caveat；詳見 `CHANGELOG.md` 與 `results/README.md`。
* **公開出版品**：中英 12 章 mdBook（`docs/book`／`docs/book/en`）＋中英好讀版 PDF（`docs/monograph`，57／56 頁）；八章中英對照網路版已移除。長表 canonical 結果由 Apple Accelerate 產生；PureRust 是 Zone A 參考核與基本數值檢測路徑。

### 3. 37 項總實驗索引（`experiments/EXPERIMENTS_INDEX.md` 為滾動總表）

* **`v0.9.2` 2 項**：`QG-4A` 對稱約化 Midi-Superspace 4D 洛倫茲 Mixmaster WDW 耦合和弦（v0.9.2-QG-4A）＋ `QG-4B` 真・洛倫茲 Picard–Lefschetz 複數頂針路徑積分（v0.9.2-QG-4B）。
* **`v0.9` 2 項**：W1 高維重力影子跡反常光譜刀（v0.9-W1）＋ W2 幾何頻率與聲學宇宙譜（v0.9-W2）。
* **`v0.8` 3 項**：W1 兩圈 `SM+σ+N_R` RGE＋LHC IR 裁判（v0.8-W1）＋ W2 精確么正性／Sobol／EWPO／走廊（v0.8-W2）＋ W3 直接 LHC `hh/ZZ`／`D_6` 雙場 FOPT（v0.8-W3）。
* **`v0.7` 5 項**：QG-3A（v0.7-W2）＋ 牆 1、牆 2（v0.7-W3）＋ 牆 3、牆 4／QG-3B（v0.7-W4）。
* **`v0.6` 15 項**：上表 A-1…A-8（Pool A 8）＋ B-1…B-7（Pool B 7）。
* **`v0.5` 及以前 10 項**：C-1／C-1W、C-2、C-3／C-3b、M-1、G-1／G-2、G-3、H-1A、H-1B、S-1、QG-1／QG-2A。
* 所有 `.toml` 範本（7 份核心 ＋ 11 份 `v0.6` ＋ 4 份 `v0.7` ＋ 3 份 `v0.8` ＋ 2 份 `v0.9` ＋ 2 份 `v0.9.2` ＝ 29 份）與 `.vtu`／`.pvd` 3D 檔案路徑見 `experiments/EXPERIMENTS_INDEX.md`；每份範本（檔名 stem＝`kind`）對應總表之一列（v0.9.2：`w10_lorentzian_wdw_chord` → `QG-4A` 列、`w10_lefschetz_thimble` → `QG-4B` 列）。

---

## 三、Zone A 純加法模組與既有引擎（零破壞性；v0.8／v0.9／v0.9.2 零行改動）

> **v0.8／v0.9／v0.9.2 紅線**：v0.8 Waves 1–3、v0.9 單一波次與 v0.9.2 單一波次對 Zone A 100% 零行改動（連註解都不碰，亦絕不觸碰 `sim-oracle/blind-eval`）；v0.8 的 7 個、v0.9 的 2 個與 v0.9.2 的 2 個新模組全部落在 Zone B，沿用既有 Zone A 引擎、`sim-oracle` 兩圈 RGE 常數與 v0.7 `sim-geom::regge` 內稟幾何。以下 v0.7／v0.6 純加法模組維持不變。

### 0. `sim_geom::regge`（`v0.7-W1` 唯一 Zone A 新增，純加法）
* 目的：提供純內稟（僅依邊長）動態 Regge 幾何，不依賴環境座標；`SimplicialComplex` 儲存拓撲、面鄰接與 `flat_lengths`／`flat_sigma`，供 Zone B HMC、Hessian 與雙牆／Collins 套件消費。
* 4 檔（`mod/simplex/complex/action`）：`SimplicialComplex`、`simplex_geom`／`simplex_geom_and_derivs`（回傳 `SimplexGeom{face_gram_m, volume, det_g, ...}`，Sylvester 正定檢查＋型別化 `ReggeError`）、`evaluate_action`／`evaluate_action_and_gradient`（`ReggeActionParams`）。零 `unwrap`、零 `println!`。
* 純加法紅線：不改 `lattice.rs`／`engine.rs`／`snapshot.rs`；既有 23 條黃金鎖與 29 條 `sim-geom` 鎖逐位元不動；新增 6 道 v0.7-W1 黃金鎖（`D6`／`Z^3` 拓撲計數、Schläfli、深層 EH 梯度、四項全開 FD）。`simplex.rs` 僅補 2 行 `// Lean4-Anchor: E8Simulator.ReggeGeometry.*`。
* 消費端：`cw5_regge_ensemble::build_mesh` 以 `SimplicialComplex` 建 `D6`／`Z^3`／`Poisson` 網格（`r_cut=6.0`）；`cw7_regge_collins_oneloop` 直接消費 `simplex_geom(s_tet)` 之 `volume`／`face_gram_m` 與 3×3 Gram。

### 1. `sim_geom::snapshot_from_full_dec`（`v0.6` 唯一 Zone A 改動，純加法）
* 目的：讓 Zone B 實驗能在**任意已接受點雲**（加權窗、挖心、自訂 DEC 核心）上取得 `DecMeshSnapshot`，而不必觸碰 Voronoi 建構器。
* 合約：`snapshot_from_full_dec(&FullDecComplex, &[[f64; 3]], &[f64]) -> Result<DecMeshSnapshot, GeomError>`；`perp_rel` 與 `weights` 必與 `full.points` 同長；若 `diag_sum_weighted` 尚未計算，則僅接受 `weights ≡ 1` 並以裸 `diag_sum` 作 weighted diag override，否則回 `DegenerateVoronoiCell`。
* 零破壞性：既有 23 條黃金鎖（`golden_locks` 17/17、`flat_voronoi_equivalence` 3/3 等）逐位元不動；新增 2 支防呆單測（長度不符、權重非 1 且無 weighted diag）。

### 2. 全線扁平零配置 Voronoi（`sim-geom/src/lattice.rs`，`v0.5.1` 定案，`v0.6` 不動）
* `VoronoiScratch`（雙緩衝 `FlatConvexPoly`、零寫入早退、AABB 拒斥、5 區間無 `atan2` 蓋面排序、CSR 3D 均勻網格）同時接線 Stage 1 與 `build_dec_complex`。
* 基準：`V=10,489` 的 `build_dec_complex` 僅 `0.091 s`；`V=14,281` 僅 `0.120 s`。

### 3. Zone A 零依賴稀疏引擎（`sim-fields/src/sparse/`，5 檔 < 800 行）
* `CsrReal`／`CsrComplex`（`u32` CSR、`spmv`、`spmm_block`、`spmv_on_complex_soa`、`gershgorin_bounds`）；預條件 Block Davidson／Thick-Restart Lanczos；零配置 Chebyshev 實時演化器（`ChebyshevPlanReal`，步進內圈 0 次堆配置、負 $\Delta t$ 即精確時間反演）；熱啟動 Jacobi-PCG。
* 四道稀疏差分審計鎖（`sparse_audit_locks.rs`）維持 `v0.5.1` 門檻不變。

---

## 四、核心 Trait、CLI Playground、實驗紀錄本與視覺化合約

### 1. 量綱型別、分區常數與 Trait 矩陣
* `units.rs`／`constants.rs`（`ssot_papers` 與 `phase14_targets` 嚴格分區）維持凍結語意。
* 核心 Trait：`HermitianEigensolver`、`SymmetricEigensolver`、`ComplexGemmEngine`、`ComplexSvdEngine`，全部經 `ComputeBackend` 注入；FP64 生產特徵分解預設 `zheevd_`／`dsyevd_`，MRRR 永久 opt-in。

### 2. `sim-cli` 統一入口與 `v0.6／v0.7／v0.8／v0.9／v0.9.2` Playground 薄接線
* 子命令：`run --spec <toml> --out-dir <dir> [--export-vtu]`（依 `[experiment] kind` 分派；缺省 `c1` 100% 向後相容）、`list`、`doctor`、`inspect`、`export`、`smoke`、`verify-blind-fingerprint`。
* **`v0.6／v0.7／v0.8／v0.9／v0.9.2` 薄接線**：`SuiteSpec::V06(V06Spec)` 以 `kind` 即套件 id 分派 **22** 個 `cw*` 套件（11 個 v0.6 ＋ 4 個 v0.7 ＋ 3 個 v0.8 ＋ 2 個 v0.9 ＋ 2 個 v0.9.2）；`sim-cli/src/playground.rs` 只呼叫既有 `sim_search::suites::*` 公開函式並排版，**零複製物理碼**；輸出 `tables.txt`、`spec.snapshot.toml`、`run_manifest.json`（`--export-vtu` 時 `w4_spin2_graviton` 另出 `gw_wavepacket.vtu`）。`spec::V06_SUITES` 白名單擴為 `[&str; 22]`（歷史名稱保留，兼容舊 `w*_*.toml`）。
* **v0.7 新 kind 與薄映射**：`w7_regge_hmc` → `cw5_regge_ensemble::table1a()`；`w7_double_wall_regge` → `cw6_double_wall_regge::table1()`；`w7_chiral_quench` → `cw6_chiral_quench::table3a()`；`w7_collins_and_tower` → `cw7_dynamic_tower_rge::table2()`＋`cw7_regge_collins_oneloop::table4()`。四者皆零 `unwrap`、走 `rows(...)` 表頭輔助。
* **v0.8 新 kind 與薄映射**：`w8_singlet_rge` → `cw8_singlet_rge::run_pure_sm(...)` 之 Buttazzo 基準列（`cw8_higgs_inputs` 常數）；`w8_sm_bsm_scan` → `cw8_sm_bsm_scan::w3_fopt_benchmarks()`；`w8_d6_fopt` → `cw8_fopt_potential::zero_d_scan()`。三者皆零 `unwrap`、走 `rows(...)` 表頭輔助，單次執行保持 < 1 s 級（僅薄接線，不重跑四張長表）。
* **v0.9 新 kind 與薄映射**：`w9_radion_spectrum` → `cw9_radion_spectrum::radion_playground_rows()`；`w9_acoustic_universe` → `cw9_acoustic_universe::acoustic_playground_rows()`。兩者皆零 `unwrap`、走 `rows(...)` 表頭輔助，單次執行保持 < 1 s 級（僅薄接線，不重跑四張長表）。
* **v0.9.2 新 kind 與薄映射**：`w10_lorentzian_wdw_chord` → `cw10_lorentzian_wdw_chord::playground_rows()`；`w10_lefschetz_thimble` → `cw10_lefschetz_thimble::playground_rows()`（QG-4A／QG-4B 對稱約化 Midi-Superspace 4D 洛倫茲雙線）。兩者皆零 `unwrap`、走 `rows(...)` 表頭輔助，單次執行保持薄接線級（不重跑四張長表）。
* 範本：`experiments/{c1_smooth_window_v1_1,c1_wide_window_v1,c2_harmonic_rge,c3_dwave,m1_monopole,g1_g2_tidal,g3_self_gravity,w1_zeeman,w2_gauge_higgs,w2_su2_monopole,w2_jackiw_rebbi,w3_double_wall,w3_self_consistent_qg,w3_collapse_phase,w3_c1_window_probe,w4_spin2_graviton,w4_quantum_bounce,w4_adaptive_horizon,w7_regge_hmc,w7_double_wall_regge,w7_chiral_quench,w7_collins_and_tower,w8_singlet_rge,w8_sm_bsm_scan,w8_d6_fopt,w9_radion_spectrum,w9_acoustic_universe,w10_lorentzian_wdw_chord,w10_lefschetz_thimble}.toml`；`sim-cli list` 一次列出全部 **29** 份。
* 單元紅線：`sim-cli --test tools` 只驗證清單、`.toml` 解析與輕量套件端到端（`w4_quantum_bounce`＋四份 v0.7 範本＋三份 v0.8 範本＋兩份 v0.9 範本＋兩份 v0.9.2 範本），嚴禁把 200 s 級長掃描塞進 CLI 單元測試。

### 3. 實驗紀錄本與零依賴 VTK `.vtu`
* 自動輸出 `spec.snapshot.toml`、`run_manifest.json`（`git_commit`、`spec_sha256`、`backend`、`wall_seconds`、輸出檔案 SHA-256）、`tables.txt`。
* `sim-search::vtu` 以標準 ASCII XML UnstructuredGrid 輸出頂點、DEC 線段與逐點物理場，相容 ParaView／PyVista／`scripts/viz_vtu.py`（純 stdlib 解析與逐場 min/max/mean 統計；若可匯入 numpy／matplotlib 則以 `--field <name>`／`--out <png>` 輸出 3D 點雲著色圖）與 `sim-cli export --format vtu`；挖點套件必依全域保留索引回填原長度 $V$（原點密度精確 `0.0`）。

---

## 五、25 道集中數字稽核鎖與 v0.6／v0.7／v0.8／v0.9／v0.9.2／v0.9.3 誠實科學邊界

### 1. 集中數字稽核鎖（`crates/sim-search/tests/numerical_audit_locks.rs`：10 -> 15 -> 18 -> 21 -> 23 -> 25）
* 既有 10 道（C-1／C-2／C-3／M-1／G-1..3／H-1A／H-1B／S-1／QG）門檻不變。
* v0.6 新增 5 道：`audit_w1_zeeman_wavepacket_and_antiflow`、`audit_w2_meissner_su2_callias_and_portal`、`audit_w3_double_wall_modular_virial_and_stochastic`、`audit_w4_spin2_and_quantum_bounce`、`audit_w4_adaptive_horizon_area_law`。
* **v0.7 新增 3 道（總數 18）**：`audit_v07_w1_w2_regge_5cell_and_d6_hessian`、`audit_v07_w3_double_wall_csaki_and_chiral_quench`、`audit_v07_w4_dynamic_tower_and_regge_collins`；release＋accel 全套目標 `< 15 s`（A-5 鎖以 `hedge_spectrum` 零模對輕量化，完整 $y \to -y$ 掃描仍由 `cw2_jackiw_rebbi` 單元測試獨立鎖死）。
* **v0.8 新增 3 道（總數 21，每條 < 0.5 s）**：`audit_v08_w1_o5_and_sm_two_loop_rge`、`audit_v08_w2_unitarity_ewpo_and_corridors`、`audit_v08_w3_d6_fopt_bounce_and_direct_lhc`。
* **v0.9 新增 2 道（總數 23，每條 < 0.3 s）**：`audit_v09_radion_conformal_trace_anomaly_and_lhc_bounds`、`audit_v09_acoustic_spectral_dimension_and_d6_filter`。
* **v0.9.2 新增 2 道（總數 25，每條 < 0.4 s）**：`audit_v092_lorentzian_wdw_chord_and_page_wootters_bounce`、`audit_v092_lefschetz_thimble_matches_wdw_and_flt_audit`。

### 2. 誠實科學邊界（v0.6 5 條＋v0.7＋v0.8＋v0.9＋v0.9.2 新增；不得被引用為更強主張）
1. **`A-2`（`QG-2B`）**：同網格樹階 1-form Maxwell 與 5V 自旋-2 的蘋果對蘋果對照，與 `C-1` 單圈歐氏卡尺屬**不同迴圈層級**，不宣稱完成單圈引力–電磁統一。
2. **`A-3`（`QG-2C`）**：固定座標 ADM 裸零點能按 $\psi_c^{-2}$ 反號助推塌縮；反彈模型屬 **1D 集體座標（Minisuperspace）WDW**，非 full superspace 非微擾解。
3. **`B-4`（`QG-1B`）**：Table 3B MOTS 面積律採**過原點比例回歸**（$S = kA$，R² `.983982 / .988941`），並誠實並列含截距診斷 OLS（`.857753 / .931844`）；小質量處離散球殼階梯使含截距 OLS 偏低，不得以比例回歸 R² 宣稱更高精度。
4. **`B-6`（`C-1` 隨機視窗）**：Table 4B 的 `a1_geom_single`（及 `delta = 0` 列）是 $s=1$、單一種子之**絕對幾何比標高** `geom_q ≈ 6.0`；`delta > 0` 的 `a1_geom_ens`（`0.052 -> 0.045 -> 0.018`）才是 16 seeds × 8 Pisot 尺度的**無量綱** `ptp/mean`。與正典 HardStep `0.0611` 對比壓低約 $3.4\times$（譜 DSI `0.144 -> 0.059` 約 $2.4\times$）；**切勿跨口徑把 6.0 與 0.018 相除**。
5. **`A-7`（雙準晶門戶）**：驗證全局么正、單側偏跡熵增與單點門戶（$B^3 \vee B^3$）內部磁荷選擇定則；**不宣稱**解決黑洞 Page 曲線或暗能量。
6. **`QG-3A`（v0.7-W2）**：規格點 `(γ=0.5, λ_V=0.2)` 的 5-cell 駐點為**鞍點**（FD Hessian 10 特徵值 9 負、`λ_min=-41.4`），Table 1A 保留鞍點列為證據、系綜以實測穩定點 `(γ=1, λ_V=10)` 為主；Table 2 因邊界網格之 `H^(EH)` 另含僅 deep 列不約束的零模，`n_zero_eh >= n_zero_r2`（D6 97 vs 93、Z3 87 vs 81、Poisson 69=69），不可寫成相等；Poisson sliver 使 `eh_sym_err=2.41e-10`（仍遠低於門檻）。
7. **牆 1／牆 2（v0.7-W3）**：3D D6 雙牆腔採核准偏離 `r_int=2.9`（原規格 3.5 實測 `V_w=193`）；16V 手性淬火採 `relaxed_d6_monopole(1.0)`（`R_INT=4.5`，`V=303, 8V=2424, 16V=4848`；原規格 `R_int=3.5` 不可得）；`post_quench_drift=7.10e-2` 非 `<1e-3`（真實 16V 動力學有 6.4% 體連續譜洩漏），改斷言 `<1e-1` 並另立零模投影手性 `<5e-4` 鎖；`τ_q` 排序與規格預期相反（`|χ(0.2)|=0.8186 > |χ(2.0)|=0.4705`），鎖改為「5 個 τ_q 全與有符號二能階預言同號且 `max|χ-pred|<0.16`」。
8. **牆 3／牆 4（v0.7-W4）**：動態雙牆頻率塔的 `κ_R`／`ζ_Z` 對接與 Regge 單圈 Collins 的 `D6` vs `Z^3` vs `Poisson` 對比均**照實記錄**，不預設動態壓制或固定點結論；未達規格預期之量一律在 `CHANGELOG.md` 與 `results/w7_4_regge_collins_and_tower/tables.txt` 標為 honest deviation，不調整數據。
9. **v0.8-W1／W2／W3**：W1 純 SM 兩圈 RGE 照實呈現 `lambda_h` 於電弱以上轉負（`mu_inst≈2.7e10 GeV`），非數值假象；W2 的 95 GeV Z2-守恆未混合解在 Sobol 與精確走廊中存活（`all_green=3`、`lam_hs∈[0.295315,0.296540]`），W3 再以 T=0 全局電弱真空與直接 LHC `hh/ZZ` 裁判複核（結果以 `results/w8_3_d6_fopt/tables.txt` 為準）；**W3 只交付強一級電弱相變存在性、`v_c/T_c`、1D `O(3)` 成核 `S_3(T_n)/T_n=140`、LISA `(\alpha_{\mathrm{GW}}, \beta/H_n)` 診斷與 3D `D_6` vs `Z^3` 氣泡壁球對稱度，明確不承諾完整重子數 `eta_B`**（壁速與量子傳輸方程留待 `v0.9+`）。
10. **v0.9-W1／W2（Tier A／B／C 分級）**：Tier A＝已實測並由 Lean 4 錨點鎖定之離散幾何／代數恆等式；Tier B＝2026 LHC 與 2027 Roman／JUNO 可檢驗或否證之模型預言（非既成觀測）；Tier C＝翹曲能標鴻溝（離散調節器能標與電弱／蒲朗克能標之層級落差）未解，**不得宣稱終極統一理論或預測新粒子**；v0.9 全部數值已於封板時自 `results/w9_1_radion_and_acoustic/tables.txt` 填入，任何未達規格預期之量照實記錄。
11. **v0.9.2-QG-4A／QG-4B（對稱約化 Midi-Superspace 誠實邊界）**：`QG-4A`（正則 WDW 耦合和弦）與 `QG-4B`（Picard–Lefschetz 複數頂針）皆於**對稱約化 Midi-Superspace（4D Bianchi IX／I_h 約化）** 層級實作與交叉驗證，屬 Tier A 對稱約化結果；**不宣稱**已解決無限制全自由度 4D 洛倫茲路徑積分符號問題、4D Pachner 拓撲翻轉或非均勻 Dirac 約束代數反常（保留為 `v1.0+` 開放研究題目）；FLT（2017）穿隧區微擾不穩定性於深穿隧創生區（`q0 < 3k/Lambda`）即使有有限 `D6` 核心 `q0 > 0` 仍照實呈現 `w_damp < 0`，唯有跨過古典喉部 `q0 >= 3.0` 進入純實數洛倫茲反彈區才歸零（`w_damp = 0`），絕不偽造穩定綠燈；v0.9.2 數值高亮已於封板自 `results/w10_1_lorentzian_4d_qg/tables.txt` 填入。

12. **C-1W 有限尺寸 caveat**：canonical C-1 與 B-6 隨機視窗維持嚴格 `m_gamma < 1e-12`；三個大有限尺寸掃描點 `c1w_fs_050_r900` = `2.745359e-12`、`c1w_fs_060_r900` = `3.362643e-12`、`c1w_fs_080_r820` = `1.056932e-12` 超過嚴格閘門，如實保留為 FP64 條件數地板，不列為 G5 通過。

---

## 六、六道自動化門禁、Tree-SHA 合約與 Lean 4.36.0 形式化

### 1. 六道自動化門禁（`scripts/check_zone_a_zero_dep.sh`）
支援 `--static-only`、`--only-gate <1..6>`、`--delta <base>` 與預設 `--full`（印出 `VERIFIED_TREE_SHA = git rev-parse HEAD^{tree}`）：
1. **Gate 1 — Zone A 零外部依賴**（`cargo tree --edges normal,dev,build`）；
2. **Gate 2 — Zone A 嚴格無 `unsafe`**；
3. **Gate 3 — 真・盲測編譯期隔離四重鎖**；
4. **Gate 4 — Paper 1 絕對隔離掃描**；
5. **Gate 5 — 撤回文獻防呆 ＋ Zone A 禁輸出**；
6. **Gate 6 — 品質與全回歸鎖**：`fmt`、`RUSTDOCFLAGS=-D warnings cargo doc`、`cargo test --doc`、`clippy --workspace --all-targets -D warnings`、`cargo test --workspace`（含 25 道集中稽核鎖與 4 道稀疏差分鎖）、`sim-oracle` 無 feature／開 `blind-eval` 雙態測試。

### 2. Tree-SHA 單次驗算合約
* 共用 `CARGO_TARGET_DIR`，開發期走 `--delta <base>`；`sim-v0.6.0`、`sim-v0.7.0`、`sim-v0.8.0`、`sim-v0.9.0`、`sim-v0.9.2` 與 `sim-v0.9.3` 封板各執行唯一一次 `--full`，`VERIFIED_TREE_SHA` 為封板 commit 的 tree SHA，記錄於 annotated tag `sim-v0.6.0`／`sim-v0.7.0`／`sim-v0.8.0`／`sim-v0.9.0`／`sim-v0.9.2`／`sim-v0.9.3`。

### 3. Lean 4.36.0 零 `sorry` 形式化（`lean/E8Simulator/`，11 模組 / 45 錨點）
* `leanprover/lean4:v4.36.0`，零 Mathlib、零 `sorry`、零自訂 `axiom`、零 `native_decide`；clean `lake build` 0 error / 0 warning。
* 模組：`HarmonicTower`、`ChiralHalving`、`PisotPeriodicity`、`MetricRuler`、`GroupRepresentations`、`MonopoleGauge`、`QuantumGravity`（`v0.6` 新增）、**`ReggeGeometry`**（`v0.7-W4` 新增）、**`HiggsSinglet`**（`v0.8-W3` 新增）、**`RadionConformal`**（`v0.9` 新增）、**`LorentzianChord`**（`v0.9.2` 新增）。
* `QuantumGravity.lean`（192 行，4 定理群，每群附顯式非空實例）：`bmv_semiclassical_phase_cancel`＋`bmv_interaction_phase_survives`；`pure_gaussian_symplectic_similarity`＋`symmetric_2x2_real_discriminant`（含非負性）；`adm_ricci_peak_factorization`＋`adm_ricci_peak_five_fourths`＋`adm_ricci_peak_global_bound`（$p \ge 0$ 全域上界）；`spin2_helicity_45_and_90`。
* `ReggeGeometry.lean`（`v0.7-W4`，零 Mathlib、零 `sorry`、零 `native_decide`，4 條純整數定理）：`regular_tet_two_gram_det`（det(2G)=4）、`regular_tet_schlafli_symmetry`（det = (a+2b)(a-b)²）、`two_wall_characteristic_identities`（`λ_±² - ΔV λ_± - 4(tc)² = 0` 與 `ΔV² + 16(tc)² = (λ_+ - λ_-)²`）、`whitney_tet_curl_annihilates_grad`（6 條 Whitney 常數旋度向量加權梯度差分精確為 0，鎖死 `S^(1) d_0 ≡ 0` 與 `ΔS^(1) d_0 ≡ 0`）。
* `HiggsSinglet.lean`（`v0.8-W3`，零 Mathlib、零 `sorry`、零 `native_decide`，用 `c*c + s*s = 1` 與純整數多項式，4 條定理）：`convention_i_mass_matrix_identities`（`M11 + M22 = m_h² + m_σ²`、`M11 M22 - M12² = m_h² m_σ²`）、`convention_i_tree_shift_and_cauchy_sign`（`M11 - m_h² = (m_σ² - m_h²) s²` 與樹階門檻恆等式 `(M11 - m_h²) M22 - M12² = (m_σ² - m_h²) m_h² s²`）、`convention_i_kappa_lambda_exact_cancellation`（`v_σ c²(c M11 - s M12) + v s²(c M12 - s M22) = m_h²(v_σ c³ - v s³)`）、`o5_two_loop_beta_and_unitarity_identities`（`26`、`-348` 與散射矩陣 `[[6,2],[2,3]]` 跡 `7+2`、行列式 `7·2`）。
* `RadionConformal.lean`（`v0.9`，零 Mathlib、零 `sorry`、零 `native_decide`，4 條純整數定理）：`conformal_xi_six_eliminates_ghost_factor`（`q = 6p` 時無鬼判別式 `Z^2 = 1`）、`conformal_radion_mass_matrix_det`（清分母後 `det M^2 = L^4 m_h^2 m_phi^2`）、`trace_anomaly_low_energy_beta_matching`（`3·7 + 2 = 23` 與 `-33 + 16 - 63 = -80`）、`extra_dim_radion_coupling_identities`（`2(d_perp+2)N = d_perp D`，`d_perp ∈ {1,3,6,7}`）。
* `LorentzianChord.lean`（`v0.9.2`，零 Mathlib、零 `sorry`、零 `native_decide`，4 條純整數定理）：`bianchi_ix_taub_potential_nonneg`（`u^4 - 4u + 3 = (u - 1)^2 (u^2 + 2u + 3)`，鎖死 Bianchi IX 軸對稱剪力勢非負）、`dewitt_symplectic_wronskian_conservation`（`a_2 = w a_1 - a_0`、`b_2 = w b_1 - b_0` 下 `a_1 b_2 - b_1 a_2 = a_0 b_1 - b_0 a_1`，鎖死離散二階辛 WDW 守恆流）、`halliwell_saddle_quartic_factorization`（`B^2 = k`、`A^2 = q - k` 下鞍點四次式實虛部精確歸零與作用量簡化為 `-6 A^3`／`6 B^3`）、`lefschetz_thimble_phase_invariance`（Cauchy–Riemann 條件下沿最速下降流實部變化 `-(u_x^2 + u_y^2)`、虛部相位變化精確為 `0`）。
* v0.7 新增 4 個 Rust 錨點：`sim-geom/src/regge/simplex.rs` ×2、`cw6_double_wall_regge.rs` ×1、`cw7_regge_collins_oneloop.rs` ×1，總錨點 `29 -> 33`。
* v0.8 新增 4 個 Rust 錨點：`cw8_higgs_inputs.rs` ×2、`cw8_singlet_beta.rs` ×1、`cw8_singlet_rge.rs` ×1，總錨點 `33 -> 37`。
* v0.9 新增 4 個 Rust 錨點：`cw9_radion_spectrum.rs` ×3、`cw9_acoustic_universe.rs` ×1，總錨點 `37 -> 41`。
* v0.9.2 新增 4 個 Rust 錨點：`cw10_lorentzian_wdw_chord.rs` ×2、`cw10_lefschetz_thimble.rs` ×2，總錨點 `41 -> 45`。
* 門禁：`scripts/check_lean_anchors.sh` 靜態 0 `sorry/admit/axiom/native_decide`、動態 `#print axioms` 0 `sorryAx/ofReduceBool/trustCompiler`，並驗證全倉每處 `// Lean4-Anchor:` 與已編譯宣言 1-to-1 吻合（**11 模組 / 45 錨點**）。

---

## 附錄、歷史快照
* `architecture_v1_8_0.md`（`sim-v0.9.0` 35 項實驗、Playground 27 範本、20 個 SuiteSpec kind、23 道稽核鎖、Lean 10 模組 / 41 錨點）保留為歷史快照；本檔 `v1.9.0` 為現行唯一權威。
* `architecture_v1_7_0.md`（`sim-v0.8.0` 33 項實驗、Playground 25 範本、18 個 SuiteSpec kind、21 道稽核鎖、Lean 9 模組 / 37 錨點）保留為歷史快照。
* `architecture_v1_6_0.md`（`sim-v0.7.0` 30 項實驗、Playground 22 範本、18 道稽核鎖、Lean 8 模組 / 33 錨點）保留為歷史快照。
* `architecture_v1_5_0.md`（`sim-v0.6.0` 15 項實驗、Playground 18 範本、15 道稽核鎖、Lean 7 模組 / 29 錨點）保留為歷史快照。
* 更早版本：`architecture_v1_4_0.md`（`sim-v0.5.0`）、`architecture_v1_3_0.md`、`architecture_v1_2_2.md`、`operator_architecture_v1_1.md`。
