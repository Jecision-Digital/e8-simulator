# 附錄 A：37 項實驗與 29 份 `.toml` 一鍵操作手冊與 3D `.vtu` 渲染指南

> **本附錄用途**：前面十二章與三篇補續篇已把整座模擬器的物理原理、統一數學語言、四階量子階梯與工程憲法講透。這篇附錄是實戰操作手冊：不論你是第一次 clone 倉庫的開源同好，還是想逐項覆核某張實測表的審稿學者，都能照著本頁指令重現全部 **37 項實驗**、**29 份 Playground `.toml` 範本**、**3D `.vtu` 視覺化圖像**，以及六道自動化門禁與 Lean 4 驗證。（OP-MPS-01 診斷不計入 37 項索引，見 A.3 第六組。）

---

## A.1 環境需求與 2 分鐘極速開箱（Quickstart）

### 1. 最低環境需求
* **Rust 工具鏈**：`rustc 1.78+`（2021 edition，標準 `rustup` 安裝即可）<!-- num-ok -->；**核心 4 個 Zone A crate 零外部依賴、免裝 C/Fortran/LAPACK 即可全工作區編譯並通過全套測試！**
* **可選硬體加速（macOS Apple Silicon / Intel）**：開啟 `--features sim-search/accel-accelerate` 即無縫呼叫系統原生 `Accelerate` 框架（零第三方 crate），將大規模本徵分解與雙牆掃描提速 $5\text{--}20\times$。
* **可選 3D 視覺化**：`python3`（純 `stdlib` 即可列印 `.vtu` 全場統計；安裝 `numpy` ＋ `matplotlib` 可直接出 3D 點雲 PNG；或以免費開源軟體 **ParaView** / **PyVista** 開啟高解析體渲染與 `.pvd` 時間動畫）。
* **可選形式化驗證**：`leanprover/lean4:v4.36.0`（零 Mathlib，乾淨編譯僅數秒）<!-- num-ok -->。

### 2. 三行指令立刻上手 Playground

```bash
# 1. 檢查本機環境、硬體後端與工具鏈健康狀態
cargo run --release -p sim-cli -- doctor

# 2. 列出全部 29 份一鍵 .toml 範本
cargo run --release -p sim-cli -- list

# 3. 挑兩組代表性實驗直接跑出結果與實驗紀錄本（單次皆 < 1 秒！）
cargo run --release -p sim-cli -- run --spec experiments/w9_radion_spectrum.toml --out-dir /tmp/e8_radion
cargo run --release -p sim-cli -- run --spec experiments/w8_d6_fopt.toml --out-dir /tmp/e8_fopt
```

每次透過 `sim-cli run` 執行完畢後，輸出目錄（例如 `/tmp/e8_radion/`）都會自動生成一份**完整可重現實驗紀錄本封包**：
* `tables.txt`：格式化實測數值表；
* `spec.snapshot.toml`：本次執行所用的完整輸入規格快照；
* `run_manifest.json`：含 `git_commit`、`spec_sha256`、`backend`、`wall_seconds` 與全部輸出檔案之 SHA-256 指紋。

---

## A.2 `sim-cli` 全部子命令速查表

| 子命令 | 範例語法 | 功能與適用情境 |
| :--- | :--- | :--- |
| **`list`** | `sim-cli list` | 列出 `experiments/` 下全部 **29 份**官方 `.toml` 範本與套件分類 |
| **`doctor`** | `sim-cli doctor` | 顯示工作區版本（`0.9.3` <!-- num-ok -->）、啟動之線性代數後端（PureRust / Accelerate）與系統診斷 |
| **`run`** | `sim-cli run --spec <toml> --out-dir <dir> [--export-vtu]` | 依 `[experiment] kind` 薄分派執行指定範本並輸出紀錄本；`w4_spin2_graviton` 等支援 `--export-vtu` |
| **`inspect`** | `sim-cli inspect <file.e8bin>` | 檢視 104 位元組二進位實驗紀錄檔 `.e8bin` 內容 |
| **`export`** | `sim-cli export --format vtu ...` | 將計算場匯出為標準 ASCII XML UnstructuredGrid（`.vtu`）供 ParaView 渲染 |
| **`smoke`** | `sim-cli smoke` | 快速執行工作區端到端冒煙自檢 |
| **`verify-blind-fingerprint`** | `sim-cli verify-blind-fingerprint` | **全倉唯一合法開啟 `sim-oracle/blind-eval` 之入口**，以純 Rust SHA-256 核對 2027 盲測保險箱指紋（見第 11 章 §11.4.2） |

> **Playground 薄分派 vs. 完整重跑長表（使用上的區分）**：
> * `sim-cli run --spec experiments/w*.toml` 走的是 `playground.rs` 的**輕量薄分派**（通常 `< 1 s`），適合快速試玩、驗收介面與觀察核心代表列；
> * 若要**從零重新產出全部完整大表**（例如 160 列動態雙牆完整表、8192 點 Sobol 全表、Radion 光譜的四張完整表），請直接呼叫對應的 `cargo run --release -p sim-search --example <example_name>`（下方總表已逐一標示）！

---

## A.3 全 29 份 `.toml` 範本 × 37 項實驗（＋ OP-MPS-01 診斷）完整操作總表

> 本表按物理任務分組，不用版本波次當標題；版本里程碑統一見第 12 章 §12.7。原始逐列輸出仍放在 results/ 的對應目錄（目錄名沿用開發代號），每列的 example 指令會產生 `tables.txt`。

### 第一組：核心底座與數學引擎（10 項實驗 / 7 份 `.toml`）

| 編號 | 實驗名稱與對應章節 | 量子階梯 / 正則子 | Playground `.toml` 範本（`experiments/`） | 完整長表指令 / 核心關鍵產出 |
| :---: | :--- | :---: | :--- | :--- |
| **1** | **`C-1`** 4D 光子卡尺與 Pisot 鎖（CH03, CH07） | L1 + Q3 | `c1_smooth_window_v1_1.toml`<br>`c1_wide_window_v1.toml` | `M_gamma < 1e-12`；$c_{\mathrm{EM}}^2(0.80) = c_{\mathrm{EM}}^2(0.80\phi) = 0.997845$ |
| **2** | **`C-2`** 雙牆 3D 諧振頻率塔與 RGE（CH07） | L1 + Q3 | `c2_harmonic_rge.toml` | 靜態 `R_wall* = 200.121973 / 79.378490 l_P`、$\omega_{\log} = 13.057005$ |
| **3** | **`C-3` / `C-3b`** $3d/1f$ 原子核軌域（CH03, CH05） | L1 + Q1 | `c3_dwave.toml` | `D6` $3d$ 單中心零劈裂（`< 1e-12`）vs. `Z^3` 假劈裂 `0.109` <!-- num-ok -->；`.vtu`: `c3.vtu` |
| **4** | **`M-1`** 狄拉克磁單極與 $2I$ 六重態（CH05） | L1 + Q1 | `m1_monopole.toml` | 整數磁荷弦隱身 `< 1e-13`；$n_D = 5$ `D6` 6 重態 `< 1e-12` vs. `Z^3` `2+4` |
| **5** | **`G-1` / `G-2`** 均勻 SPD 應變與弱潮汐探針（CH03） | L1 + Q1 | `g1_g2_tidal.toml` | $\epsilon \in [10^{-6}, 10^{-3}]$ 線性潮汐斜率誤差 `< 1%` |
| **6** | **`G-3`** 牛頓自重力玻色星與稀疏基態（CH06） | L1 + Q2 | `g3_self_gravity.toml` | $R_{\mathrm{int}} = 15$（$V = 14{,}281$）自重力星體與 `g3.vtu` |
| **7** | **`H-1A`** 相對論塌縮與希格斯排斥救援（CH06） | L2 + Q2 | *(由 `w3_collapse_phase.toml` 與單元鎖涵蓋)* | `r_rms < 0.2` 塌縮 $\to$ 希格斯救援回彈 `r_rms > 1.5` |
| **8** | **`H-1B`** 4D / 3D 雙維離散 Weyl 與 `PS-3` UV 鎖（CH03, CH06） | L2 + Q2 | *(由 `numerical_audit_locks` 與 `H-1B` 套件涵蓋)* | 4D `2.622e-15` / 3D `5.815e-15`；$\lambda_h^{\mathrm{PS3}} \in [0.455237, 0.606983]$ |
| **9** | **`S-1`** 3D 準晶實時波包光錐（CH02, CH05） | L1 + Q1 | *(由 `sparse_audit_locks` 與 `cs1_resonance_lightcone` 涵蓋)* | 去程 128 步＋回程 128 步 Chebyshev 時間反演 `< 1e-12`、$8\times$ 各向同性優勢 |
| **10** | **`QG-1` / `QG-2A`** 辛譜面積律與 BMV 重力糾纏（CH07, CH08） | L1 + Q3/Q4a | *(由 `cqg_quantum_gravity` 與稽核鎖涵蓋)* | 全域純態 `< 1e-11`；BMV $\mathcal{C}_{\mathrm{QG}} = 1.000$ vs. $\mathcal{C}_{\mathrm{SC}} \equiv 0$ |

---

### 第二組：量子動力與規範拓撲（15 項實驗 / 11 份 `.toml`）

| 編號 | 實驗名稱與對應章節 | 量子階梯 | Playground `.toml`（`experiments/`） | 完整長表 `--example` 名稱與核心產出 |
| :---: | :--- | :---: | :--- | :--- |
| **11** | **`A-6`** 微弱磁場塞曼量子磁力計（CH05） | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`：`D6` 5 線等距 `0.002%` <!-- num-ok -->、`span/(4B) = 0.6597` |
| **12** | **`B-1`** 體相 $C\text{-}3b$ 萬點測試（CH05） | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`：$L=3.0$ ($V=10{,}353$) `D6` `4.0543e-3` 勝 `Z^3` $22.9\sigma$ |
| **13** | **`A-8`** 磁單極 3D 波包散射動畫（CH05） | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`：偏折 `-0.157586`、時間反演 `2.33e-15`、5 幀 `.vtu`/`.pvd` |
| **14** | **`B-7`** 複共軛時間反演（$\psi \to \psi^*$）與離散機率流翻轉（CH05） | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`：`J± = ∓1.695780372`、`r0: 2.490964 -> 2.005177` |
| **15** | **`A-1`** $U(1)$ 麥斯納屏蔽與第 II 類希格斯（CH06） | Q2 | `w2_gauge_higgs.toml` | `cw2_gauge_monopole_portal`：有號投影追蹤球面解析、規範 $\le 4.44\times 10^{-16}$ <!-- num-ok --> |
| **16** | **`A-7`** 真 $604/606$ 雙牆單點門戶（CH05, CH07） | Q1 + Q3 | `w2_gauge_higgs.toml` | `cw2_gauge_monopole_portal`：`S_full < 5e-11`、$n_D=2$ 弦隱身 vs $n_D=0.5$ `> 1e-4` |
| **17** | **`A-4`** $SU(2)$ 四元數刺蝟磁單極（CH06） | Q2 | `w2_su2_monopole.toml` | `cw2_su2_monopole`：BPS `E_total = 11.599`、規範 `1.78e-15`、`.vtu`: `m2_hedgehog.vtu` |
| **18** | **`A-5`** 真 $8V$ Wilson–Callias 拓撲零模（CH05） | Q1 | `w2_jackiw_rebbi.toml` | `cw2_jackiw_rebbi`：`1+3+3+1` 譜、`E0 = -5.2076e-2`、單態 `0.9995`、手性 `-0.999` |
| **19** | **`B-5`** 3D 雙牆腔、AB 磁通環與 16 固定點（CH05, CH07） | Q1 + Q3 | `w3_double_wall.toml` | `cw3_double_wall`：$\gamma=10^{-6}$ `2.27e-11`、AB 餘弦律 `0.49992` |
| **20** | **`B-3`** 雙向變係數重力與模第一定律（CH06, CH07） | Q2 + Q3 | `w3_self_consistent_qg.toml` | `cw3_self_consistent_qg`：$\eta_c \in (0.15, 0.20)$、$\psi_c^*=5/4$、模第一定律 `9.5e-9..2.3e-6` <!-- num-ok --> |
| **21** | **`B-2`** $R=18$ 萬點 Virial 與塌縮相圖（CH06） | Q2 | `w3_collapse_phase.toml` | `cw3_collapse_phase`：$V=23{,}913$ Virial `0.994782`、$\alpha_c(g)$ 與 $\lambda_c/\psi_c^6$ |
| **22** | **`B-6`** `C-1` 平滑與隨機視窗探針（CH07） | Q3 | `w3_c1_window_probe.toml` | `cw3_c1_window_probe`：確定性 No-Go vs. 隨機系綜壓低 DSI `6.11% -> 1.77%` |
| **23** | **`A-2`** $5V$ 自旋-$2$ 重力子與同網格光速鎖（CH06） | Q2 | `w4_spin2_graviton.toml` | `cw4_spin2_graviton`（支援 `--export-vtu`）：$c_{\mathrm{GW}}^2 = 0.934989$ vs $c_{\mathrm{EM}}^2 = 0.963872$、`.vtu`: `qg2b_gw_wavepacket.vtu` |
| **24** | **`A-3`** 零點能診斷與 WDW 量子反彈（CH08） | Q4b | `w4_quantum_bounce.toml` | `cw4_quantum_bounce`：裸 ZP `355.77 -> 88.94`；WDW `R_bounce = 1.646624 > a_p = 0.261221` |
| **25** | **`B-4`** 自適應普朗克格距黑洞面積律（CH07） | Q3 | `w4_adaptive_horizon.toml` | `cw4_adaptive_horizon`：斜率 `0.027237`（`R^2 = 0.990768`）、黑洞視界 `psi_H = 2.198657` |

---

### 第三組：Layer 3 內稟 Regge 與四大世紀硬牆（5 項實驗 / 4 份 `.toml`）

| 編號 | 實驗名稱與對應章節 | 量子階梯 | Playground `.toml`（`experiments/`） | 完整長表 `--example` 名稱與核心產出 |
| :---: | :--- | :---: | :--- | :--- |
| **26** | **`QG-3A`** 3D 歐氏 Regge $+ R^2$ 動態 HMC（CH04, CH08） | L3 + Q4c | `w7_regge_hmc.toml` | `cw5_regge_ensemble`：5-cell 9 負模鞍點 vs 穩定盆地 `sd_eq = 0.9397..1.0190`、$3V_{\mathrm{deep}}$ 零模 |
| **27** | **硬牆 1** 動態耦合雙牆與離散 Csáki（CH05, CH11） | L3 + Q1 | `w7_double_wall_regge.toml` | `cw6_dynamic_double_wall`：5-cell `eta = 0.120678` vs `0.893657`；$D_6$ `p_L_gs: 0.998658 -> 0.001356` |
| **28** | **硬牆 2** 真 $16V$ $D_6$ 雙牆手性 CP 淬火（CH05, CH11） | Q1 | `w7_chiral_quench.toml` | `cw6_dynamic_double_wall`：`chi_tot(±pi/2) = ∓0.470549`、時間反演 `1.626e-14`、反湯川 `0.0276` |
| **29** | **硬牆 3** 160 列動態雙牆頻率塔 RGE（CH07, CH11） | Q3 | `w7_collins_and_tower.toml` | `cw7_regge_collins_and_tower`：$\rho=6.356$ 越過 PSI/ILL、零朗道極點、切出兩座 UV 島 |
| **30** | **硬牆 4 / `QG-3B`** 動態 Regge 單圈 Collins（CH04, CH07） | L3 + Q3 | `w7_collins_and_tower.toml` | `cw7_regge_collins_and_tower`：de Rham `3.288975e-15 / 3.227196e-19`、二次標度 `4.000000` |

---

### 第四組：路線 A 與路線 B——Higgs 單態、重力影子與聲學宇宙（5 項實驗 / 5 份 `.toml`）

| 編號 | 實驗名稱與對應章節 | 量子階梯 | Playground `.toml`（`experiments/`） | 完整長表 `--example` 名稱與核心產出 |
| :---: | :--- | :---: | :--- | :--- |
| **31** | **兩圈 $SM + \sigma + N_R$ RGE 與 IR 裁判**（CH09） | Q3 | `w8_singlet_rge.toml` | `cw8_singlet_rge`：純 SM `mu_inst = 2.684523e10 GeV`、$O(5)$ 殘差 $\le 4.441\times 10^{-16}$ |
| **32** | **$s$-波么正性、3D Sobol 與 1-loop EWPO**（CH09） | Q3 | `w8_sm_bsm_scan.toml` | `cw8_sm_bsm_scan`：雙島全綠率 `0.5249%`、剃刀走廊、$M_{\mathrm{PS}}$ 臨界線 $m_t^{\max}(\alpha_s)$ |
| **33** | **直接 LHC $hh/ZZ$ 與 3D $D_6$ 電弱氣泡壁**（CH06, CH09） | Q3 $\to$ Q2 | `w8_d6_fopt.toml` | `cw8_d6_fopt`：排除 `95/500 GeV`；1D Derrick `1.00022`；3D $D_6$ 氣泡壁（多軌道診斷與 `.vtu` 見 CH09 §9.4.3） |
| **34** | **Radion 跡反常光譜刀對撞 2026 LHC**（CH10） | Q3 (EFT) | `w9_radion_spectrum.toml` | `cw9_radion_and_acoustic`：$\xi=1/6$ `BR(jj) = 0.969348`、$\Lambda_\phi^{\min} = 1.076686\,\mathrm{TeV}$ |
| **35** | **譜維度流動與 3D $D_6$ 雙牆高斯濾波**（CH10） | Q1 + Q3 | `w9_acoustic_universe.toml` | `cw9_radion_and_acoustic`：$d_s: 4.000000 \to 6.321107 \to 0.013911$；`nu_eff = 7.590757`；`R_wall_pure = 0` |

---

### 第五組：4D 洛倫茲雙線量子重力（2 項實驗 / 2 份 `.toml`）

| 編號 | 實驗名稱與對應章節 | 量子階梯 | Playground `.toml`（`experiments/`） | 完整長表 `--example` 名稱與核心產出 |
| :---: | :--- | :---: | :--- | :--- |
| **36** | **`QG-4A`** 對稱約化 4D 洛倫茲 Mixmaster WDW 耦合和弦（CH08B） | Q4b+ | `w10_lorentzian_wdw_chord.toml` | `cw10_lorentzian_4d_qg`：`a_bounce = 0.24003058`、`Q_DW_drift = 1.155e-14`、`E0 = 13.655673` |
| **37** | **`QG-4B`** 真・洛倫茲 Picard–Lefschetz 複數頂針（CH08B） | Q4d | `w10_lefschetz_thimble.toml` | `cw10_lorentzian_4d_qg`：`max res_WDW = 1.716e-9`、相位殘差 `4.441e-15..8.882e-15`、`G_L(q0=0,q1=6) = 2.399e-3 + 7.280e-4 i` |

### 第六組：追加診斷 OP-MPS-01（1 項診斷 / 無 `.toml`；不計入 37 項）

> 這一組不是新的索引實驗（37 項索引、29 份範本、25 道集中稽核鎖全部不變），而是專門為路線 A 的 $M_{\mathrm{PS}}$ 母群血緣猜想追加的兩圈 RGE 診斷；直接以 example 執行，輸出寫入 `results/w8_4_mps_o5_probe/tables.txt`。

| 編號 | 實驗名稱與對應章節 | 量子階梯 | Playground `.toml` | 完整長表指令與核心產出 |
| :---: | :--- | :---: | :--- | :--- |
| **診斷** | **`OP-MPS-01`** $M_{\mathrm{PS}} = 1.11\times10^{11}\,\mathrm{GeV}$ 母群收斂與 $O(5)$ 缺口審計（CH10B, CH11） | Q3 | *(無 `.toml`；直接呼叫 example)* | `cargo run --release -p sim-search --example cw8_mps_o5_probe`：`Neg-1000 r_flat = 0.705303700`；`rel_spread_O5` 最佳 `0.03375`–`0.05216`；超普朗克全域解已標記排除；附 1 道快速鎖 `op_mps_01_r_flat_and_o5_gap_lock` |

---

## A.4 3D `.vtu` / `.pvd` 視覺化渲染實戰指南

全倉於 `results/vtu/` 產出標準 VTK ASCII XML UnstructuredGrid 檔案（可直接拖進 **ParaView**，或用隨附的 `scripts/viz_vtu.py` 檢視）：

```bash
# 1. 純 Python 標準庫模式（零外部依賴）：列印頂點數、邊數與每個物理場的 min / max / mean
python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu

# 2. 若本機已裝 numpy + matplotlib：一鍵輸出高解析 3D 點雲著色圖（PNG）
python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu \
  --field wall_energy_density --out /tmp/d6_fopt_bubble.png
```

**最推薦優先渲染的 4 份 3D 招牌視覺資產**：
1. **`results/vtu/w8_fopt_bubble_d6.vtu`**：早期宇宙 3D $D_6$ 電弱相變雙場氣泡壁（推薦欄位：`wall_energy_density`, `h_field`, `s_field`）；
2. **`results/vtu/m2_hedgehog.vtu`**：非阿貝爾 $SU(2)$ 無奇異點刺蝟磁單極（球心振幅自然歸零、外殼呈球面對稱放射）；
3. **`results/vtu/qg2b_gw_wavepacket.vtu`**：$5V$ 自旋-$2$ 四極張量重力波包於 $D_6$ 準晶之 3D 傳播場；
4. **`results/vtu/c3.vtu` 與 `g3.vtu`**：$3d$ 四葉草原子核軌域波瓣與萬點自重力玻色星密度場（另含 `A-8` 磁單極波包 5 幀 `.pvd` 動畫序列）。

---

## A.5 完整審計、測試、Lean 4 與本說明書自動驗證指令

如果你修改了程式碼、新增了實驗，或想親眼確認整座倉庫是否真如本書所述「全部綠燈」，請直接執行以下四條終極驗證指令：

```bash
# 1. 跑完全部 25 道集中數字稽核鎖（建議在 Apple Silicon 開 accelerate，約 10 秒全過！）
cargo test --release -p sim-search --features accel-accelerate --test numerical_audit_locks

# 2. 跑完 Lean 4.36.0 全部 11 模組、100 條定理與 45 處 Rust 錨點檢查（驗證 0 sorryAx / 0 native_decide）
bash scripts/check_lean_anchors.sh

# 3. 跑完完整六道自動化門禁（Gate 1–6 全掃，並印出不可偽造 VERIFIED_TREE_SHA）
bash scripts/check_zone_a_zero_dep.sh --full

# 4. 驗證本說明書全部數值與 results/*/tables.txt 100% 同步並建置 mdBook 網站
bash scripts/build_book.sh --strict
```
