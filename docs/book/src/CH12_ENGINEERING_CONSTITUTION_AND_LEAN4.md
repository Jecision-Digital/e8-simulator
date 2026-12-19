# 第十二章：讓程式自己證明自己——零依賴工程的紀律與 Lean 4 形式化

前面的章節靠數字、方程與實驗說服人；這一章要回答另一個問題：這些結果憑什麼可以被重跑、被檢查、被防止悄悄改壞？我們會打開引擎蓋，看零依賴分界、自動化門禁、版本指紋與 Lean 4 形式化如何一起工作。

> **本章學習目標**：
> 1. **Zone A / Zone B 純淨防火牆與依賴反轉**：為什麼核心 4 個 crate 嚴格要求 **0 外部依賴**與 **`#![forbid(unsafe_code)]`**，卻依然能在 Apple Silicon 上跑出 BLAS/LAPACK 原生滿速？
> 2. **零依賴高性能計算底座**：扁平零堆配置 Voronoi（$23{,}913$ 點僅 `0.212 s` <!-- num-ok -->）、5 檔零依賴稀疏引擎與 29 份 `.toml` 薄接線 Playground 如何協同運作？
> 3. **六道自動化門禁（`check_zone_a_zero_dep.sh`）與 `VERIFIED_TREE_SHA` 合約**：電腦如何在每次 commit 自動擋掉依賴污染、盲測洩漏、不安全程式碼與數字漂移？
> 4. **Lean 4.36.0 零 Mathlib / 零 `sorry` 形式化哲學（11 模組 / 100 條定理 / 45 處錨點）** <!-- num-ok -->：為什麼不引入龐大的 Mathlib、只用純整數多項式與 `decide` / `grind` 證明，反而能為浮點物理程式提供最強防呆護盾？
> 5. **連這本說明書本身都有自動絆線**：`mdBook` 與 `check_book_numbers.py --strict` 如何讓整份書稿與 37 項實測表永久同步！

---

## 12.1 白話直覺：為什麼理論物理模擬器必須用「航太級軟體憲法」來蓋？

寫一篇 10 頁的數值實驗腳本，用 Python 拼湊 300 行程式半天就能跑出漂亮的圖；但如果要把 **37 項橫跨原子核、磁單極、動態 Regge 重力、兩圈希格斯 RGE 到高維重力影子的實驗** 塞進同一座倉庫裡，而且要讓全球任何一位挑剔的物理學家或工程師在三年後一鍵重現到小數點後第 14 位，你立刻會撞上四個常見的工程風險：

1. **依賴地獄與供應鏈漂移**：第三方科學計算套件只要升一個小版本，底層線性代數或亂數順序稍微改動，十幾個黃金實驗的位元鎖就全部碎掉。
2. **「修好實驗 B 卻悄悄弄壞實驗 A」的回歸退化**：在開發 `v0.8` 希格斯或 `v0.9` Radion 時，如果不小心動到底層 Voronoi 或稀疏矩陣，可能沒人發現半年前的 4D 光子卡尺與 Pisot 鎖（`C-1`）的光子質量或狄拉克磁單極與 2I 六重態（`M-1`）其實已經歪掉了。
3. **無意識的「看答案調參數」（偷窺偏誤）**：如果盲測數據和搜尋演算法住在同一個編譯單元裡，開發者甚至可能不知不覺被 Cargo Feature Unification 污染。
4. **紙上公式抄錯符號**：從黑板上的拉格朗日量抄進 Rust 程式碼時，漏掉一個負號、寫錯一個 $2\times$ 因子、或者在某個極限下不小心導入負動能鬼態（例如 $Z^2 \le 0$），純數值測試往往很難察覺。

`e8-simulator` 的工程憲法（現行凍結版為 `docs/sim/source/architecture_v1_9_0.md`，對應 Cargo 工作區 `0.9.3` <!-- num-ok -->）正是為了處理這四類風險而設計的。

### 12.1.1 本章的順序：邊界、門禁、形式化

這一章不新增物理實驗，而是沿著三層檢查走一圈：

* **先看邊界**（下一節）：Zone A 與 Zone B 各自負責什麼、為什麼核心依賴必須是零，以及硬體加速如何透過 Trait 反轉留在邊界外。
* **再看門禁**（之後一節）：六道自動化檢查如何擋住依賴污染、盲測洩漏與回歸漂移，`VERIFIED_TREE_SHA` 如何把一次通過的版本固定下來。
* **最後看形式化與書稿檢查**：11 個 Lean 模組、100 條定理／引理與 45 處 Rust 錨點如何對上；`check_book_numbers.py` 再把正文拉回原始 results 表。
* **版本年表與自我檢核**收在章末。

---

## 12.2 Zone A / Zone B 純淨防火牆與依賴反轉（Pragmatic DDD + DOD：領域驅動設計與資料導向設計）

整座 Cargo workspace（要求 Rust `1.78+`，`edition = "2021"` <!-- num-ok -->）共由 **6 個 crate** 組成，中間劃了一道由自動化門禁死守的「**Zone A / Zone B 防火牆**」：

```text
+-------------------------------------------------------------------------------------+
|  Zone A：純淨可審計物理核心（嚴格 0 外部依賴、#![forbid(unsafe_code)]、零終端輸出（無 stdout/stderr））       |
|  ├── sim-core     : 量綱型別、分區常數（凍結常數 vs 探索目標）、參數、104B .e8bin、 |
|  │                  求解器 Trait（Hermitian/Symmetric/Gemm/Svd）                    |
|  ├── sim-geom     : D6->H3 切投、扁平零堆配置 Voronoi、SPD MetricSqrt (g=S^2)、        |
|  │                  Flat/Conformal/Diagonal/General DEC、純內稟 Layer 3 regge/       |
|  ├── sim-fields   : Wilson-Dirac (2V 手性減半)、4D 光子卡尺、純 Rust 基準求解器、    |
|  │                  5 檔零依賴稀疏引擎 sparse/{mod,csr,lanczos,chebyshev,pcg}.rs     |
|  └── sim-oracle   : 兩圈 RGE 基準、精確 (pi/4) 質子衰變、NuFIT 6.0、                 |
|                     可選盲測保險箱 feature `blind-eval`（預設嚴格關閉！）            |
+------------------------------------------+------------------------------------------+
                                           | 依賴反轉（ComputeBackend Trait 注入）
+------------------------------------------v------------------------------------------+
|  Zone B：聲明式執行器、有界平行化、精準硬體加速、37 項實驗與 29 份 Playground 範本    |
|  ├── sim-search   : ComputeBackend、零依賴 TOML 解析器、SuiteSpec（22 種白名單）、   |
|  │                  3 條有界執行緒池、.e8ckpt、Accelerate FFI 加速、.vtu 匯出、      |
|  │                  suites/（29 支物理套件模組，涵蓋 v0.5 -> v0.9.3 全部實驗）       |
|  └── sim-cli      : 薄殼命令列（run/list/doctor/inspect/export/smoke/blind-gate）；  |
|                     全工作區唯一合法開啟 `sim-oracle/blind-eval` 並具 SHA-256 指紋鎖 |
+-------------------------------------------------------------------------------------+
```

### 12.2.1 各 Crate 安全與依賴白名單矩陣

| Crate | 分區 | `unsafe` 權限 | 允許依賴之內部 Crate | 允許外部 Crate 與 Feature 紅線 |
| :--- | :---: | :---: | :--- | :--- |
| **`sim-core`** | Zone A | **`forbid`** | 無 | **嚴格 `0` 外部依賴（含 `normal, dev, build`）** |
| **`sim-geom`** | Zone A | **`forbid`** | `sim-core` | **嚴格 `0` 外部依賴** |
| **`sim-fields`** | Zone A | **`forbid`** | `sim-core`, `sim-geom` | **嚴格 `0` 外部依賴** |
| **`sim-oracle`** | Zone A | **`forbid`** | `sim-core` | **嚴格 `0` 外部依賴**；定義 `[features] blind-eval = []`（預設關閉） |
| **`sim-search`** | Zone B | `deny`（僅 `accel/accelerate_ffi.rs` 經審計局部允許） | `sim-core`, `sim-geom`, `sim-fields`, `sim-oracle`（**嚴禁開 `blind-eval`**） | 僅允許 `rayon`；可選 `accel-accelerate`（系統 framework，零第三方 crate）與 `accel-cusolver` 骨架 |
| **`sim-cli`** | Zone B | `deny` | 全部 workspace crates（**全倉唯一合法開啟 `sim-oracle/blind-eval`**） | 僅用 Rust `std`（含純 Rust SHA-256 盲測指紋鎖） |

### 12.2.2 依賴反轉（Trait Dependency Inversion）：如何同時做到「純 Rust 可審計」與「原生 BLAS/LAPACK 滿速」？

許多科學軟體一旦接上 C/Fortran 的 LAPACK 加速庫，整個核心就黏死了 `unsafe` FFI 與平台相依性，換台機器就編不過。

`e8-simulator` 的解法乾淨俐落：
1. 在 Zone A 的 `sim-core` 定義四個純數學 Trait：`HermitianEigensolver`、`SymmetricEigensolver`、`ComplexGemmEngine`、`ComplexSvdEngine`；
2. 在 Zone A 的 `sim-fields` 提供 100% 純 Rust、零依賴的黃金參考實作（Jacobi / QR / 矩陣乘法），確保**在任何沒有 BLAS 的電腦上（甚至未來的 WebAssembly 瀏覽器裡！）全系統都能直接編譯並通過每一道測試**；
3. 在 Zone B 的 `sim-search` 透過唯一統一工廠 `ComputeBackend::select()`，在啟用 `--features accel-accelerate` 時，把蘋果系統原生 `Accelerate` 的 FP64 `zheevd_` / `dsyevd_` / `zgemm_` / `zgesdd_`（MRRR＝Multiple Relatively Robust Representations，高精度對稱本徵值演算法；永久 opt-in，預設穩健分治法）無縫注入進 Zone A 演算法裡——Zone B 僅有 `src/accel/accelerate_ffi.rs` 一處受審計的 `unsafe`，且逐條標註 `// SAFETY:` 不變量！

### 12.2.3 程式碼衛生與「純加法演進」鐵律

為了不讓專案隨版本膨脹而失控，憲法寫死了四條硬性品質紅線：
* **單檔行數紅線**：早期模組嚴格 `< 1,000` 行，`v0.7`、`v0.8` 與 `v0.9` 新增模組一律在 `cargo fmt` 後維持 **`< 750` 行**（迫使職責乾淨拆分，例如將 `cw8` 拆成 `higgs_inputs` / `singlet_beta` / `singlet_rge` / `ewpo_sobol` / `sm_bsm_scan` / `fopt_potential` / `d6_fopt`）。
* **函式庫零 Panic、零靜默印出**：所有 library 熱路徑嚴禁 `.unwrap()` / `.expect()` 與 `println!` / `eprintln!`，全部數值異常、維度錯配或單純形退化一律以型別化錯誤（`GeomError` / `FieldsError` / `SuiteError` / `ReggeError`）回傳。
* **一等公民對照網格**：`MeshKind::{D6, CubicZ3, PoissonVoronoi}` 由統一介面建構（確定性種子），確保每一項聲稱準晶優勢的實驗都能做公平對照。
* **Zone A 零破壞演進紀錄**：
  * `v0.6` 全 15 項實驗僅在 Zone A 純加法新增 1 支封裝 `snapshot_from_full_dec`；
  * `v0.7` 僅在 Zone A 純加法新增 4 檔 `sim-geom::regge`（未改既有 `lattice.rs` / `engine.rs` 任何一行）；
  * **`v0.8` 全三波（7 模組）、`v0.9` 公開收官波（2 模組）與 `v0.9.2`（4D 洛倫茲雙線）對 Zone A 嚴格 0 行改動；`v0.9.3` 的 `OP-MPS-01` 診斷亦維持 Zone A 0 行改動、不新增範本！**

---

## 12.3 高性能底座與統一 Playground 實驗紀錄本

### 12.3.1 三大核心工程武器
1. **全線扁平零堆配置 Voronoi（`sim-geom/src/lattice.rs`）**：以雙緩衝 `VoronoiScratch` + `FlatConvexPoly`、CSR 3D 空間雜湊網格、AABB 外包盒拒斥、`!any_outside` 零寫入早退與 5 區間無 `atan2` 蓋面排序，在純安全 Rust 下達成：
   * $V = 10{,}489$：`0.091 s`；$V = 14{,}281$：`0.120 s`；$V = 23{,}913$：`0.212 s` <!-- num-ok -->，且 `voronoi_divergence_error < 1e-14`。
2. **Zone A 零依賴稀疏引擎（`sim-fields/src/sparse/`）**：5 個檔案（`< 800` 行）涵蓋 `u32` CSR（`CsrReal` / `CsrComplex`）、預條件 Block Davidson / Thick-Restart Lanczos、零堆配置 SoA Chebyshev 實時演化器與熱啟動 Jacobi-PCG，並由 4 道獨立稀疏差分審計鎖（`sparse_audit_locks.rs`）鎖死與稠密參考解的逐位一致性。
3. **確定性實驗紀錄本與零依賴 3D 視覺化**：
   * 每次透過 `sim-cli run --spec <toml> --out-dir <dir>` 執行實驗，系統自動寫出完整可重現封包：`tables.txt`（實測數據）、`spec.snapshot.toml`（輸入參數快照）、`run_manifest.json`（含 `git_commit`、`spec_sha256`、`backend`、`wall_seconds` 與輸出檔案 SHA-256 指紋）；
   * `sim-search::vtu` 以純標準庫寫出相容 ParaView / PyVista 的 ASCII XML UnstructuredGrid（`.vtu` 與時間序列 `.pvd`），並隨附零強制依賴的 `scripts/viz_vtu.py`（純 Python `stdlib` 即可列印全場統計；安裝 `numpy/matplotlib` 後自動輸出 3D 點雲著色圖）。

### 12.3.2 29 份 `.toml` 薄接線 Playground（零複製物理碼）
`crates/sim-cli/src/playground.rs` 嚴格遵守「薄分派（Thin Dispatch）」原則——它內部**一行物理公式都不寫**，只負責解析 `experiments/*.toml`（全倉共 **29 份範本**：7 核心 ＋ 11 `v0.6` ＋ 4 `v0.7` ＋ 3 `v0.8` ＋ 2 `v0.9` ＋ 2 `v0.9.2`，由 `V06_SUITES`（`v0.6` 世代的 22 種套件白名單常數）分派），直接呼叫 `sim_search::suites::*` 的公開函式並格式化輸出。所有 37 項實驗與 29 份範本的完整速查操作將於**附錄 A**逐一列出。

---

## 12.4 六道自動化門禁（`check_zone_a_zero_dep.sh`）與 `VERIFIED_TREE_SHA` 合約

口頭承諾在工程上不足以維持品質。`e8-simulator` 把全部憲法規則寫進了單一自動化門禁腳本 **`scripts/check_zone_a_zero_dep.sh`**，支援開發期快速增量模式（`--delta <base>`）、純靜態模式（`--static-only`）與封板完整模式（`--full`）：

| 門禁 | 名稱 | 自動化檢查內容與防呆目的 |
| :---: | :--- | :--- |
| **Gate 1** | **Zone A 零外部依賴鎖** | 對 `sim-core/geom/fields/oracle` 執行 `cargo tree --edges normal,dev,build`，只要出現任何非工作區外部 crate 立刻失敗！ |
| **Gate 2** | **Zone A 嚴格無 `unsafe` 鎖** | 驗證 Zone A 四 crate 根檔首行皆有 `#![forbid(unsafe_code)]`，並掃描全 Zone A 零 `unsafe` 關鍵字。 |
| **Gate 3** | **真・盲測編譯期隔離四重鎖** | 徹底防範 Cargo Feature Unification：掃描確認僅 `sim-cli` 允許啟用 `sim-oracle/blind-eval`、獨立執行 `cargo check -p sim-search --all-targets` 確保無 `blind-eval` 可編譯、無 feature 跑 `cargo test -p sim-oracle`、再確認開箱模式雙態一致。 |
| **Gate 4** | **歷史隔離潔淨掃描** | 靜態掃描全倉程式碼、註解、文件與範本，確保絕對隔離已封存之前期不相關舊作識別字，保持專案邊界純淨。 |
| **Gate 5** | **撤回文獻防呆 ＋ Zone A 禁輸出** | 鎖定 前期基準 [P5] 為現行 `v2.0.1`（DOI `10.5281/zenodo.24791749`）<!-- num-ok -->，攔截任何誤引已撤回舊版數值，同時掃描 Zone A 零 `println!`/`eprintln!`。 |
| **Gate 6** | **品質與全工作區回歸鎖** | 依序強制通過 `cargo fmt --check`、`RUSTDOCFLAGS=-D warnings cargo doc`、`cargo test --doc`、`cargo clippy --workspace --all-targets -D warnings`（0 警告），以及全工作區測試（包含 **25 道集中數值稽核鎖** `numerical_audit_locks.rs`、4 道稀疏差分鎖、全部套件單元鎖與 `sim-cli --test tools`）！ |

**`VERIFIED_TREE_SHA` 單次驗算合約**：
每次 `--full` 6/6 全綠時，腳本會印出當下 Git 樹狀快照的不可偽造指紋 `VERIFIED_TREE_SHA = git rev-parse HEAD^{tree}`，並永久寫入帶註解標籤（`sim-v0.1.0–sim-v0.5.0、sim-v0.6.0` $\to$ `sim-v0.7.0` $\to$ `sim-v0.8.0` $\to$ `sim-v0.9.0` $\to$ `sim-v0.9.2` $\to$ `sim-v0.9.3`）與 `docs/sim/CHANGELOG.md` 裡。任何人只要核對樹狀指紋，就能 100% 確認自己手上的原始碼就是通過全部六道門禁的原裝版本！

---

## 12.5 Lean 4.36.0 形式化驗證：11 模組、100 條定理與 45 處 Rust 錨點

這是 `e8-simulator` 最讓形式化驗證社群與理論物理學者眼睛發亮的獨門設計：我們在 `lean/E8Simulator/` 中用 **`leanprover/lean4:v4.36.0`** <!-- num-ok --> 建起了一套 **11 個獨立模組、100 條定理／引理宣告、45 處 Rust 錨點標記（對應 43 條不同定理名）** 的機器證明庫。

### 12.5.1 為什麼刻意「零 Mathlib、零 `sorry`、零 `native_decide`」？

許多初次看到我們 Lean 檔案的開發者會好奇：「*為什麼不直接匯入 Mathlib 用實數 `Real` 寫證明，反而刻意只用 `Std` 和純整數多項式？*」

背後有三個極深思熟慮的工程與數學理由：
1. **編譯極速、零依賴鎖定**：不綁動輒數百萬行、數十分鐘編譯的 Mathlib，整個 `lake build` 從零乾淨編譯只需幾秒鐘，完全對齊 Zone A 零依賴哲學！
2. **杜絕「拿浮點數證明浮點數」的循環論證，也杜絕 `native_decide` 信任編譯器漏洞**：
   * 我們的證明刻意禁用 `sorry`、`admit`、自訂 `axiom` 以及把計算丟給未驗證編譯器的 `native_decide`；
   * 改採把關鍵物理方程清分母、以 $c^2 + s^2 = 1$ 等代數約束轉化為**純整數多項式恆等式**，由 Lean 4 核心內建的 `decide` 與 `grind` 策略直接給出只依賴三大標準基礎公理（`propext`, `Classical.choice`, `Quot.sound`）的鐵證！
3. **1-to-1 原始碼錨定防脫節（`scripts/check_lean_anchors.sh`）**：
   如果論文證明寫在 A 檔案、程式碼寫在 B 檔案，半年後兩邊早就對不起來了。因此我們在每一段受保護的 Rust 物理算式正上方，都標記精確的註解錨點：
   ```rust
   // Lean4-Anchor: E8Simulator.RadionConformal.conformal_xi_six_eliminates_ghost_factor
   ```
   自動化腳本 `scripts/check_lean_anchors.sh` 每次執行都會：(1) 靜態確認 0 `sorry/admit/axiom/native_decide`；(2) 動態透過 `CheckAxioms.lean` 執行 `#print axioms` 確認 **0 `sorryAx` / 0 `ofReduceBool` / 0 `trustCompiler`**；(3) 交叉比對全倉 Rust 的每一條 `// Lean4-Anchor:` 是否與已編譯通過的 Lean 定理名稱 **1-to-1 精確吻合**！

### 12.5.2 全 11 模組、100 條定理與 45 處 Rust 錨點總覽表（逐條白話索引見附錄 C）

| # | Lean 4 模組 | 引入版本 | 鎖定的核心物理與數學結構 | 定理／引理數 |
| :---: | :--- | :---: | :--- | ---: |
| **1** | `HarmonicTower.lean` | `v0.5` | 3D 雙牆諧振塔簡併度 $(n+1)(n+2)/2$ 與雙牆 3D 諧振頻率塔與兩圈 RGE（`C-2`）的頻率塔整數不變量 | 5 |
| **2** | `ChiralHalving.lean` | `v0.5` | $4V \to 2V$ 手性塊反對角變換與 $H_W^2 = \mathrm{diag}(A^\dagger A, A A^\dagger)$ 譜對偶 | 24 |
| **3** | `PisotPeriodicity.lean` | `v0.5` | $D_6$ 宇稱守恆、黃金膨脹 $M_\phi \in GL(6,\mathbb{Z})$ 可逆性與正交範數守恆 | 10 |
| **4** | `MetricRuler.lean` | `v0.5` | SPD 平方根協變、共形 DEC 縮放律、**雙維離散 Weyl 恆等式**（統吃 $\xi_4 = \frac{1}{6}$ 與 $\xi_3 = \frac{1}{8}$） | 10 |
| **5** | `GroupRepresentations.lean` | `v0.5` | $O/I/2O/2I$ 共軛類平方和、$I_h$ 禁 $2p$–$1f$ 混疊與 $2I$ 六維 $j = 5/2$ 不可約性 | 11 |
| **6** | `MonopoleGauge.lean` | `v0.5` | 狄拉克磁單極 $U(1)$ 規範等價與整數磁荷弦隱身拓撲條件 | 5 |
| **7** | `QuantumGravity.lean` | `v0.6` | BMV 半古典相位精確相消 vs. 量子糾纏存活、Williamson 正定判別式、$\psi_c^* = \frac{5}{4}$ 全域峰值、自旋-$2$ $45^\circ$ 螺旋度 | 19 |
| **8** | `ReggeGeometry.lean` | `v0.7` | 正四面體 $\det(2G) = 4$、Schläfli 對稱行列式、雙牆本徵多項式、**Whitney 四面體精確 $\mathrm{curl}(\mathrm{grad}) \equiv 0$** | 4 |
| **9** | `HiggsSinglet.lean` | `v0.8` | 規約 I 跡/行列式、Cauchy 交錯符號律（鎖死 `95 GeV` 負位移）、$\kappa_\lambda$ 精確 $m_\sigma^2$ 相消、$O(5)$ 兩圈 `26 / -348` 與么正本徵值 `7, 2` | 4 |
| **10** | `RadionConformal.lean` | `v0.9` | **$\xi = \frac{1}{6}$ 精確消滅鬼態（$Z^2 = 1$）**、清分母行列式、QCD/QED 跡反常低能鎖 `23 / -80`、高維歸一化 $2(d_\perp+2)N = d_\perp D$ | 4 |
| **11** | `LorentzianChord.lean` | `v0.9.2` | Bianchi IX Taub 勢非負、DeWitt 辛 Wronskian 守恆、Halliwell 鞍點四次式分解、**Lefschetz 頂針相位不變** | 4 |

11 個模組的定理／引理數合計 **100** 條。`scripts/check_lean_anchors.sh` 掃到的 45 處 Rust 錨點標記對應 **43** 條不同定理名：`E8Simulator.QuantumGravity.pure_gaussian_symplectic_similarity` 與 `E8Simulator.ChiralHalving.caliper_gamma4_diag_and_beta_offdiag` 各被錨定兩次，其餘 41 條各出現一次。

---

## 12.6 說明書本身也有自動檢查：`mdBook` ＋ `check_book_numbers.py`

為了讓這本《`e8-simulator` 手冊》永遠不會淪為「程式改了、書還寫著舊數字」的過期文件，我們替書稿本身也裝上了一套自動化品質絆線（位於 `docs/book/` 與 `scripts/`）：

1. **`mdBook` 電子書建置（`docs/book/book.toml`）**：設定 `language = "zh-TW"` 與 `mathjax-support = true`，一條 `mdbook build docs/book` 即可把全部 12 章正文、3 篇獨立補／續篇與 4 篇附錄編成具即時全文檢索與 LaTeX 數學渲染的靜態網站。
2. **自動化數值一致性絆線（`scripts/check_book_numbers.py`）**：
   * **唯一真值庫**：自動載入全倉 28 份 `results/*/tables.txt` 與 225 個 Rust `pub const f64` 物理常數；
   * **雙語法掃描**：同時解析書稿中一般小數、科學記號（`3.23e-19`）與 LaTeX 科學記號（`3.23\times 10^{-19}`），略過圍籬程式碼區塊與低精度整數，逐一對照幅度相對誤差 $\le 0.5\%$ <!-- num-ok -->；
   * **嚴格模式一鍵把關（`scripts/build_book.sh --strict`）**：只要書裡有任何一個實測數值抄錯位數（且不在 `docs/book/number_whitelist.txt` 或行內 num-ok HTML 註解豁免中），腳本立刻以非零碼中止建置！
3. **工程邊界（絆線不是形式化證明）**：
   * Lean 4 證明的是**精確代數／拓撲恆等式**，並不保證 IEEE-754 浮點捨入不溢位——後者由 Rust 25 道集中數值稽核鎖與數百道套件單元測試補齊；
   * `check_book_numbers.py` 是一條高效**防手滑絆線**（跨全倉表忽略正負號比對幅度，無法取代物理審稿人對單位與物理口徑的把關），但搭配我們的五階寫作紀律，大幅降低書稿筆誤！

---

## 12.7 開發歷程與版本年表（v0.1 → v0.9.3）

本書的內容是隨著版本一步步長出來的：先有離散幾何與四階量子階梯的地基，再推進到標準模型高能現象學，最後走到 4D 洛倫茲量子重力。下表把各版本的開發波次一次收齊（正文若出現 `v0.8`、`v0.9.2` 等版本號，指的就是這張表的里程碑；正文以物理敘述為主；附錄 A 與部分程式碼對照表仍保留原始工作包標籤（如 `v0.8-W1`）以便追溯）：

| 版本 | 主要內容（物理與工程） | 代表實驗／代號 | 對應章節 |
| :--- | :--- | :--- | :--- |
| `v0.1`–`v0.5` | 兩層無尺度正則子（Layer 1–2）與四階量子階梯（Q1–Q4a/b）；前三具數學引擎（DEC、稀疏譜演化與高斯辛幾何）；Lean 4 基礎 6 模組 | `C-1`、`C-2`、`C-3`、`M-1`、`G-1`–`G-3`、`H-1A`、`H-1B`、`S-1`、`QG-1`、`QG-2A` | 第 1–8 章 |
| `v0.6` | 進階套件：麥斯納屏蔽、刺蝟磁單極、Callias 拓撲零模、自旋-2 重力子、1D WDW 量子反彈、BMV 重力糾纏；Lean 新增 `QuantumGravity.lean` | `A-1`–`A-8`、`B-1`–`B-7` | 第 5–8 章 |
| `v0.7` | Layer 3 內稟動態 Regge 與四大開放硬牆（硬牆 1–4）：動態雙牆、手性 CP 淬火、頻率塔 RGE、單圈 Collins；Lean 新增 `ReggeGeometry.lean` | `QG-3A`、`QG-3B` | 第 4、7、11 章 |
| `v0.8` | 路線 A：可重整基本實純量單態——兩圈 RGE 與 IR 裁判、s-波么正性、3D Sobol 與 1-loop EWPO、直接 LHC $hh/ZZ$ 與 3D $D_6$ 電弱氣泡壁；Lean 新增 `HiggsSinglet.lean` | 兩圈單態 RGE／驗證掃描／電弱相變套件 | 第 9 章 |
| `v0.8.1`（精校補丁） | LZ 核子約化質量與 CERN YR4 重希格斯表重算；不改 `sim-v0.8.0` tag；更新第 9 章真值與 No-Go 判定 | — | 第 9 章 |
| `v0.9`（`v0.9.1` 精校） | 路線 B：翹曲重力影子 Radion 的跡反常光譜刀與幾何頻率聲學宇宙（譜維度流動、雙牆高斯濾波）；Lean 新增 `RadionConformal.lean` | 跡反常光譜／聲學宇宙套件 | 第 10 章 |
| `v0.9.2` | 4D 洛倫茲雙線量子重力：正則 WDW 耦合和弦（`QG-4A`）× 零 Wick 旋轉 Picard–Lefschetz 複數頂針（`QG-4B`），雙線互補（4-DOF 正則和弦與 1-DOF 各向同性複數頂針各自滿足對應 WDW 方程，`res_WDW <= 1.716e-9`）；Lean 新增 `LorentzianChord.lean`（11 模組、100 條定理、45 處錨點） | `QG-4A`、`QG-4B` | 第 8 章・續篇 |
| `v0.9.3` | 路線 A $M_{\mathrm{PS}}$ 母群血緣診斷：`OP-MPS-01` 兩圈 RGE 審計（`O(5)` 最佳缺口 `0.03375`–`0.05216`、超普朗克解排除）；無新增 Lean 模組（維持 11 模組 / 45 錨點）、無新增索引實驗（37 項） | `OP-MPS-01` | 第 10 章・續篇（`CH10B`）、第 11 章 |

---

## 12.8 讀完本章的自我檢核

1. **為什麼 Zone A 要嚴格維持 0 外部依賴與 `#![forbid(unsafe_code)]`，卻又能享受硬體加速？** —— 透過 `sim-core` 的 Trait 依賴反轉，把可選的 `Accelerate` FFI 隔離在 Zone B 單一受審計檔案 `accelerate_ffi.rs` 內，讓核心物理引擎永遠純淨、零供應鏈風險且可跨平台編譯。
2. **六道自動化門禁裡，Gate 3「防 Feature Unification」到底在防什麼？** —— 防止 Cargo 在編譯整個工作區時不小心把 `sim-oracle/blind-eval` 傳染給 `sim-search`，確保所有物理搜尋演算法在編譯期根本「看不見」盲測靶值。
3. **為什麼 Lean 4 選擇零 Mathlib、純整數多項式與零 `native_decide`？** —— 既換得秒級編譯與零外部依賴，又確保每條物理代數鎖（如離散 Weyl、Whitney $\mathrm{curl}(\mathrm{grad})\equiv 0$、$\kappa_\lambda$ 相消與 $Z^2 \equiv 1$）僅依賴 Lean 最小基礎公理，並透過 `// Lean4-Anchor:` 與 Rust 程式碼 1-to-1 永久鎖死。

> **第五篇正文結語與四大實戰附錄預告**：恭喜你讀完了《正則子、波函數與幾何頻率宇宙：`e8-simulator` 計算物理原理、統一數學語言與可驗證工程全書》的全部 **十二章正文與三篇補續篇**！接下來最後的四篇工具附錄將讓你把整座模擬器真正拿在手上玩起來：
> * **附錄 A**：37 項實驗與 29 份 `.toml` 一鍵操作手冊與 3D `.vtu` 渲染指南；
> * **附錄 B**：全書符號、物理常數、凍結基準常數 vs. 探索性候選目標分區與規約 I 換算總表；
> * **附錄 C**：Lean 4.36.0 形式化索引——11 模組、100 條定理與 45 處 Rust 錨點；
> * **附錄 D**：面對計算物理、高能現象學、量子重力與開源社群最常被問到的 15 個問題！
