# 附錄 C：Lean 4.36.0 形式化索引——11 模組、100 條定理與 45 處 Rust 錨點

這篇附錄把 `lean/E8Simulator/` 內的 11 個 Lean 4 模組、100 條定理／引理與 45 處 Rust 原始碼錨點逐一對帳，也說明每條機器證明在守護哪一個物理結構。

> **本附錄用途**：在開源社群與學術界裡，「我們用了 Lean 4 形式化驗證」很容易被懷疑只是掛名口號。這篇附錄直接把 `e8-simulator` 倉內 `lean/E8Simulator/` 全部 **11 個獨立 Lean 4.36.0 模組**、**100 條定理／引理宣告**、**45 處 Rust 原始碼錨點標記（43 條不同定理名）**（`// Lean4-Anchor:`）的數學內容、白話意義與防呆價值全部攤開，讓任何開發者或審稿人都能在一分鐘內親自複驗每一條機器證明！

---

## C.1 核心驗證哲學與一鍵複驗指令

* **版本與零依賴紅線**：工具鏈鎖定 `leanprover/lean4:v4.36.0` <!-- num-ok -->；**零 Mathlib**、**零 `sorry`**、**零 `admit`**、**零自訂 `axiom`**、**零 `native_decide`**；乾淨執行 `lake build` 必須達 `0 error / 0 warning`。
* **雙重靜態＋動態公理門禁（`scripts/check_lean_anchors.sh`）**：
  1. 靜態掃描全 `lean/` 目錄，確認零禁用逃生門關鍵字；
  2. 透過 `lean/CheckAxioms.lean` 動態執行 `#print axioms`，驗證每一條定理僅依賴 Lean 4 最小標準公理集（`propext`、`Classical.choice`、`Quot.sound`），嚴格做到 **0 `sorryAx` / 0 `ofReduceBool` / 0 `trustCompiler`**；
  3. 掃描全倉 Rust 檔案中的全部 `// Lean4-Anchor: E8Simulator.<Module>.<theorem>` 註解，逐一核對其宣告名稱是否為已編譯通過的 Lean 定理；同一條定理可以有多個錨點。

> **對帳口徑**：45 處 Rust 錨點標記對應 43 條不同定理名；兩條定理各在兩處原始碼被錨定。腳本要求每個錨點都能找到已編譯的 Lean 定理，但不要求每條 Lean 定理都恰好有一個錨點。

```bash
# 1. 一鍵執行完整 Lean 4 編譯、公理審計與 45 處 Rust 錨點（43 條不同定理）核對
bash scripts/check_lean_anchors.sh

# 2. 直接在終端機列出全倉 Rust 內全部 45 處錨點之精確檔案與行號
grep -rn "// Lean4-Anchor:" crates/
```

---

## C.2 全 11 模組演進總覽表（`v0.5` $\to$ `sim-v0.9.3`）

| 編號 | Lean 4 模組 | 引入版本 | Rust 錨點數 | Lean 定理／引理數 | 核心策略 | 守護的關鍵物理結構 |
| :---: | :--- | :---: | :---: | :---: | :---: | :--- |
| **1** | `HarmonicTower.lean` | `v0.5` | 3 | 5 | 整數算術 / `decide` | 3D 雙牆諧振塔簡併度 $(n+1)(n+2)/2$ 與雙牆 3D 諧振頻率塔與兩圈 RGE（`C-2`）整數鎖 |
| **2** | `ChiralHalving.lean` | `v0.5` | 5 | 24 | 塊矩陣代數 | $4V \to 2V$ 手性塊反對角變換與 $H_W^2 = \mathrm{diag}(A^\dagger A, A A^\dagger)$ 譜對偶 |
| **3** | `PisotPeriodicity.lean` | `v0.5` | 5 | 10 | 整數矩陣 / `decide` | $D_6$ 偶和宇稱守恆、$M_\phi \in GL(6,\mathbb{Z})$ 可逆性與正交範數守恆 |
| **4** | `MetricRuler.lean` | `v0.5` | 3 | 10 | 多項式代數 | SPD $S$ 協變、共形 DEC 縮放律、**雙維離散 Weyl（$\xi_4 = \frac{1}{6}, \xi_3 = \frac{1}{8}$）** |
| **5** | `GroupRepresentations.lean` | `v0.5` | 4 | 11 | 特徵表整數鎖 | $O/I/2O/2I$ 共軛類平方和、$I_h$ 禁 $2p$–$1f$ 混疊、$2I$ 六維 $j=\frac{5}{2}$ 不可約性 |
| **6** | `MonopoleGauge.lean` | `v0.5` | 2 | 5 | 整數相消 | 狄拉克磁單極 $U(1)$ 規範等價與整數磁荷弦隱身條件 |
| **7** | `QuantumGravity.lean` | `v0.6` | 7 | 19 | 純整數多項式 | BMV 相位對決、Williamson 判別式、$\psi_c^* = \frac{5}{4}$ 全域峰值、自旋-$2$ $45^\circ$ 螺旋度 |
| **8** | `ReggeGeometry.lean` | `v0.7` | 4 | 4 | `decide` / `grind` | 正四面體 $\det(2G)=4$、Schläfli 對稱、雙牆特徵式、**Whitney $\mathrm{curl}(\mathrm{grad})\equiv 0$** |
| **9** | `HiggsSinglet.lean` | `v0.8` | 4 | 4 | `c^2+s^2=1` / `grind` | 規約 I 跡/行列式、Cauchy 交錯符號律、$\kappa_\lambda$ 相消、$O(5)$ `26 / -348` 與 `7, 2` |
| **10** | `RadionConformal.lean` | `v0.9` | 4 | 4 | `decide` / `grind` | $\xi = \frac{1}{6}$ 消鬼態 $Z^2=1$、清分母行列式、跡反常 `23 / -80`、高維 $d_\perp$ 歸一化 |
| **11** | `LorentzianChord.lean` | `v0.9.2` | 4 | 4 | `decide` / `grind` | Bianchi IX Taub 勢非負、DeWitt 辛 Wronskian 守恆、Halliwell 鞍點四次式分解、Lefschetz 頂針相位不變 |
| **合計** | **11 個獨立模組** | **v0.5–v0.9.2** | **45 個 Rust 錨點** | **100 條定理／引理** | **0 Mathlib / 0 `sorry`** | **覆蓋三層正則子 × Q1–Q4 × 路線 A / B 全核心代數！** |

> **`v0.9.3` 更新**：新增的 `OP-MPS-01` 診斷（CH10B）純為兩圈 RGE 數值審計，不新增 Lean 4 模組；Lean 仍為 11 模組、100 條定理／引理與 45 處 Rust 錨點（43 條不同定理名），`check_lean_anchors.sh` 與 0 `sorry` / 0 `native_decide` 不變。

---

## C.3 第一階段基礎 6 模組白話索引（v0.5，22 個 Rust 錨點、65 條定理／引理）

### 模組 1：`HarmonicTower.lean`（雙牆 3D 諧振塔，5 條定理）
* **鎖定什麼**：證明 3D 各向同性諧振能階簡併度公式 $g_n = \frac{(n+1)(n+2)}{2}$ 的組合恆等式與三角數遞迴性質，並鎖定雙牆配分和與 `C-2` 頻率塔固定點方程中的整數係數結構。
* **白話意義**：保證 `C-2`、3D 雙牆腔、AB 磁通環與 16 固定點（`B-5`）、`cw7_dynamic_tower_rge` 與 `cw9_acoustic_universe` 譜維度計算中，高維內空間每一層 KK 激發態的狀態數絕不會少數或多算！

### 模組 2：`ChiralHalving.lean`（$4V \to 2V$ 手性減半，24 條定理）
* **鎖定什麼**：證明 4 分量 Wilson–Dirac 算符在手性基底變換 $U_\Sigma$ 下精確化為塊反對角矩陣（左上、右下為零，右上為 $A^\dagger$，左下為 $A$），其平方精確塊對角化為 $\mathrm{diag}(A^\dagger A, A A^\dagger)$，且兩塊具有完全相同的非零本徵值譜。
* **白話意義**：這 24 條定理直接授權 `sim-fields` 把 4D 光子卡尺與 Pisot 鎖（`C-1`）與 C-1 平滑與隨機視窗探針（`B-6`）的矩陣維度砍半（算力省 $8\times$、記憶體省 $4\times$），並保證砍半後的數值結果與原始 $4V$ 算符數學上 $100\%$ 等價！

### 模組 3：`PisotPeriodicity.lean`（$D_6 \to H_3$ 切投與黃金比例自相似，10 條定理）
* **鎖定什麼**：證明 6D $D_6$ 格點座標偶和宇稱在整數膨脹矩陣 $M_\phi$ 作用下嚴格封閉、$M_\phi$ 行列式為 $-1$（全域雙射可逆，一顆格點都不會漏掉！）、在物理空間與內空間分別精確呈現 $+\phi$ 與 $-\phi^{-1}$ 本徵伸縮，以及 $\mathbb{Q}(\sqrt{5})$ 純整數 Galois 跡二次型恆等式 $4(\|\mathbf{x}_\parallel\|^2 + \|\mathbf{x}_\perp\|^2) = \sum (2 a_k^2 + 2 a_k b_k + 3 b_k^2)$。
* **白話意義**：從代數根源鎖死「為何把視窗放大黃金比例 $\phi$ 倍後整座準晶精確全等」，直接保護 `C-1` 光速自相似與 2027 羅曼望遠鏡 $\omega_{\log} = 13.057005$ 盲測頻率！

### 模組 4：`MetricRuler.lean`（SPD 度規與雙維離散 Weyl，10 條定理）
* **鎖定什麼**：證明 Layer 1 SPD 平方根 $S$ 的正交協變性、$T_h$ 循環置換不變性、`Conformal(s)` vs. `Diagonal([s,s,s])` 的 DEC 縮放換算律，以及全倉最具代表性的純整數恆等式 **`discrete_weyl_edge_identity`**：
  $$(\Omega_u H_u - \Omega_v H_v)^2 = \Omega_u\Omega_v(H_u - H_v)^2 + \Omega_u(\Omega_u - \Omega_v)H_u^2 + \Omega_v(\Omega_v - \Omega_u)H_v^2.$$
  （平直場 $\hat{H}_u=\Omega_u H_u$ 的動能 = 彎曲動能 + 正號曲率項；Lean 4 採清分母等價代數形式）
* **白話意義**：一條沒有分母的純整數展開式，同時鎖死了 4D（$\xi_4 = \frac{1}{6}$）與 3D ADM（$\xi_3 = \frac{1}{8}$）在任意彎曲準晶上的 $10^{-15}$ 級精確共形不變性！

### 模組 5：`GroupRepresentations.lean`（$O_h/I_h/2O/2I$ 不可約表示，11 條定理）
* **鎖定什麼**：以純整數特徵表驗證 $O, I, 2O, 2I$ 四個有限群的維度平方和恆等式（如 $1^2 + 3^2 + 3^2 + 4^2 + 5^2 = 60$）、不可約表示正交歸一性、$I_h$ 中 $\ell = 2$ 為 5 維不可約 $H_g$ 且 $\ell = 3$ 分解 $G_u \oplus T_{2u}$ 不含 $T_{1u}$（禁絕 $2p$–$1f$ 混疊），以及 $2I$ 擁有唯一 6 維不可約旋量表示 $I_{5/2}$。
* **白話意義**：用機器證明背書「為什麼二十面體準晶天生不會像正方體那樣把 $3d$ 軌域劈成 `2+3`、也不會把 $j=5/2$ 磁單極六重態劈成 `2+4`」！

### 模組 6：`MonopoleGauge.lean`（$U(1)$ 狄拉克磁單極規範等價，5 條定理）
* **鎖定什麼**：鎖定離散球殼上 $U(1)$ 規範變換對閉合 2-面磁通的精確不變性，以及整數磁荷 $n_D \in \mathbb{Z}$ 時跨越狄拉克弦之相位差為 $2\pi n_D$ 的等價條件。
* **白話意義**：替狄拉克磁單極與 2I 六重態（`M-1`）、真 604/606 雙牆單點門戶（`A-7`）與磁單極 3D 波包散射動畫（`A-8`）的狄拉克弦隱身（`< 1e-13`）提供拓撲代數保證。

---

## C.4 進階五模組逐條定理白話全索引（v0.6–v0.9.2，23 個 Rust 錨點、35 條定理／引理）

這五個模組覆蓋了從量子重力、內稟動態 Regge、兩圈希格斯單態一路到共形重力影子與 4D 洛倫茲和弦／頂針的全部高階代數核心，**以下列出與 Rust 錨點直接對應的定理，並標明同一證明群裡的輔助定理**：

### 模組 7：`QuantumGravity.lean`（v0.6，192 行，7 個 Rust 錨點、19 條定理／引理）

| 定理名稱 | 數學本質（零 Mathlib / 純整數） | 白話意義與鎖定的物理防呆 |
| :--- | :--- | :--- |
| **`bmv_semiclassical_phase_cancel`** | 任意可分相位 $\phi_{ab} = \alpha_a + \beta_b$ 必滿足 $\phi_{LR} + \phi_{RL} - \phi_{LL} - \phi_{RR} = 0$ | 永久證明：在半古典平均場重力下，兩顆鑽石的 BMV 淨糾纏相位精確為零（$\mathcal{C}_{\mathrm{SC}} \equiv 0$）！ |
| **`bmv_interaction_phase_survives`** | 具非可分距離交互項的量子分支相位總和必非零（附顯式非空實例） | 永久證明：重力幾何疊加態（Q4a）必定長出非零 BMV 量子糾纏！ |
| **`pure_gaussian_symplectic_similarity`** | 純高斯態滿足 $4 X P = I$ 時之辛相似恆等式 | 鎖死高斯真空協方差矩陣 $(X, P)$ 在純態時辛本徵值必精確等於 $\frac{1}{2}$！ |
| **`symmetric_2x2_real_discriminant`** | 任意實對稱 $2\times 2$ 矩陣本徵多項式判別式 $(a - d)^2 + 4 b^2 \ge 0$ | 確保高斯模哈密頓量與辛對角化永遠只產出實數本徵值、絕不爆出虛數鬼模！ |
| **`adm_ricci_peak_factorization`**<br>**`adm_ricci_peak_five_fourths`**<br>**`adm_ricci_peak_global_bound`** | 證明對任意 $p \ge 0$，多項式分解保證 $\frac{p - 1}{p^5} \le \frac{256}{3125}$ 且唯一等號在 $p = \frac{5}{4}$ 成立！ | 鎖死第 3、6 章 `B-3` 雙向重力閉環中 3D ADM 里奇曲率在 $\psi_c^* = \frac{5}{4}$ 達峰的全域上界定理！ |
| **`spin2_helicity_45_and_90`** | 無跡對稱張量旋轉 $45^\circ$（$\pi/4$）將 $+$ 偏振映為 $\times$ 偏振；轉 $90^\circ$ 反號 | 鎖死 5V 自旋-2 重力子與同網格光速鎖（`A-2`）真正量到的是自旋-$2$ 張量波，而非自旋-$1$ 向量波！ |


> **錨點對帳**：模組 7 的 7 個 Rust 錨點指向 6 個不同定理名（`pure_gaussian_symplectic_similarity` 重複兩次）；表中 `bmv_interaction_phase_survives` 與 `adm_ricci_peak_five_fourths` 屬於同一證明群的輔助定理，沒有獨立的 Rust 錨點。模組 7 共有 19 條定理／引理，其餘 11 條是內部建構與實例。

---

### 模組 8：`ReggeGeometry.lean`（`v0.7`，89 行，4 個 Rust 錨點）

| 定理名稱 | 釘在 Rust 哪個檔案？ | 數學本質與白話意義 |
| :--- | :--- | :--- |
| **`regular_tet_two_gram_det`** | `sim-geom/src/regge/simplex.rs` | 證正四面體的 $2G$ 矩陣（對角線為 2、非對角線為 1）滿足 $\det(2G) = 4$，鎖死 $3\times 3$ 內稟 Gram 體積歸一化！ |
| **`regular_tet_schlafli_symmetry`** | `sim-geom/src/regge/simplex.rs` | 證對稱矩陣（對角 $a$、非對角 $b$）的行列式精確等於 $(a + 2b)(a - b)^2$，驗證正四面體對稱變分之本徵分解結構！ |
| **`two_wall_characteristic_identities`** | `cw6_double_wall_regge.rs` | 證雙牆兩能階本徵根滿足 $\lambda_\pm^2 - \Delta V\lambda_\pm - 4(tc)^2 = 0$ 與 $\Delta V^2 + 16(tc)^2 = (\lambda_+ - \lambda_-)^2$，鎖死離散 Csáki 不對稱根式！ |
| **`whitney_tet_curl_annihilates_grad`** | `cw7_regge_collins_oneloop.rs` | 證四面體 6 條常數整數旋度向量 $c_0\dots c_5$ 對任意頂點勢 $(f_0, f_1, f_2, f_3)$ 的梯度差分加權和**精確為 $(0, 0, 0)$**——直接從整數根源鎖死動態 Regge 光子的精確離散 de Rham 恆等式 $S^{(1)}\mathrm{d}_0 \equiv 0 \equiv \Delta S^{(1)}\mathrm{d}_0$！ |

---

### 模組 9：`HiggsSinglet.lean`（`v0.8`，84 行，4 個 Rust 錨點）

| 定理名稱 | 釘在 Rust 哪個檔案？ | 數學本質與白話意義 |
| :--- | :--- | :--- |
| **`convention_i_mass_matrix_identities`** | `cw8_higgs_inputs.rs` | 在 $c^2 + s^2 = 1$ 下證規約 I 反演之 $M_{11} + M_{22} = m_h^2 + m_\sigma^2$ 且 $M_{11} M_{22} - M_{12}^2 = m_h^2 m_\sigma^2$，保證質量反演零代數誤差！ |
| **`convention_i_tree_shift_and_cauchy_sign`** | `cw8_higgs_inputs.rs` | 證 $M_{11} - m_h^2 = (m_\sigma^2 - m_h^2) s^2$ 與 $(M_{11} - m_h^2) M_{22} - M_{12}^2 = (m_\sigma^2 - m_h^2) m_h^2 s^2$——機器證明為何重單態給正門檻位移、而 **`95 GeV` 輕單態必給負位移**！ |
| **`convention_i_kappa_lambda_exact_cancellation`** | `cw8_singlet_beta.rs` / `cw8_higgs_inputs.rs` | 證清分母恆等式 $v_\sigma c^2(c M_{11} - s M_{12}) + v s^2(c M_{12} - s M_{22}) = m_h^2(v_\sigma c^3 - v s^3)$——鎖死全部含 $m_\sigma^2$ 項於三希格斯耦合 $\kappa_\lambda$ 中精確相消！ |
| **`o5_two_loop_beta_and_unitarity_identities`** | `cw8_singlet_beta.rs` / `cw8_singlet_rge.rs` | 證規約 I $O(5)$ 兩圈退化純整數鎖 `24+2 = 12+6+8 = 18+8 = 26`、`-312-20-16 = -60-30-144-72-42 = -204-80-64 = -348`，以及 $s$-波散射矩陣（對角 6、3，非對角 2）的跡為 $7+2$、行列式為 $7\cdot 2$！ |

---

### 模組 10：`RadionConformal.lean`（`v0.9`，59 行，4 個 Rust 錨點）

| 定理名稱 | 釘在 Rust 哪個檔案？ | 數學本質與白話意義 |
| :--- | :--- | :--- |
| **`conformal_xi_six_eliminates_ghost_factor`** | `cw9_radion_spectrum.rs` | 證當 $q = 6 p$（即 $\xi = \frac{1}{6}$）時，$q^2 + 6 p(q - 6 p) g^2 = q^2$——機器鎖死共形重力影子恆無鬼態（$Z^2 \equiv 1$）！ |
| **`conformal_radion_mass_matrix_det`** | `cw9_radion_spectrum.rs` | 證清分母後 $(L^2 m_h^2)(L^2 m_\phi^2 + v^2 m_h^2) - (-L v m_h^2)^2 = L^4 m_h^2 m_\phi^2$，鎖死共形 Radion 質量矩陣精確行列式！ |
| **`trace_anomaly_low_energy_beta_matching`** | `cw9_radion_spectrum.rs` | 證低能閾值匹配整數鎖 $3\cdot 7 + 2 = 23$（QCD $c_{gg}/\gamma \to \frac{23}{3}$）與 $-33 + 16 - 63 = -80$（QED $c_{\gamma\gamma}/\gamma \to \frac{80}{9}$；整體反號約定，詳見 CH10 §10.2.2）！ |
| **`extra_dim_radion_coupling_identities`** | `cw9_acoustic_universe.rs` | 證 $d_\perp \in \{1, 3, 6, 7\}$ 之高維重力影子歸一化 $2(d_\perp + 2) N = d_\perp D$（鎖死 $\alpha^2 = \frac{1}{6}, \frac{3}{10}, \frac{3}{8}, \frac{7}{18}$）！ |

### 模組 11：`LorentzianChord.lean`（`v0.9.2`，68 行，4 個 Rust 錨點）

| 定理名稱 | 釘在 Rust 哪個檔案？ | 數學本質與白話意義 |
| :--- | :--- | :--- |
| **`bianchi_ix_taub_potential_nonneg`** | `cw10_lorentzian_wdw_chord.rs` | 證 $u^4 - 4u + 3 = (u-1)^2(u^2+2u+3)$——Bianchi IX 軸對稱 Taub 剪力勢全域非負，鎖死 $V_{\mathrm{BIX}}\ge 0$！ |
| **`dewitt_symplectic_wronskian_conservation`** | `cw10_lorentzian_wdw_chord.rs` | 證 $a_2 = w a_1 - a_0,\ b_2 = w b_1 - b_0 \Rightarrow a_1 b_2 - b_1 a_2 = a_0 b_1 - b_0 a_1$——離散二階辛 DeWitt 守恆流（`Q_DW_drift = 1.155e-14`）！ |
| **`halliwell_saddle_quartic_factorization`** | `cw10_lefschetz_thimble.rs` | 證 Halliwell 鞍點四次式實虛部精確歸零，鞍點作用量實虛部簡化為 $-6A^3$ 與 $6B^3$！ |
| **`lefschetz_thimble_phase_invariance`** | `cw10_lefschetz_thimble.rs` | 證最速下降流上 $u_x\dot x + u_y\dot y = -(u_x^2+u_y^2)$、$v_x\dot x + v_y\dot y = 0$——頂針相位無震盪（實測殘差 `<= 8.882e-15`）！ |
