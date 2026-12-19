# 第八章：時空也能量子化——疊加、反彈與離散量子幾何

前幾章裡，時空像一座固定舞台：物質在台上運動、凝聚，甚至壓彎舞台；但舞台本身仍只有一個確定的形狀。到了 Q4，我們連舞台都放手讓它量子化：空間可以同時在兩個彎曲方式之間疊加，宇宙半徑可以是一個波包，3D 網格的每一條邊長也可以被統計採樣。這一章按「疊加、反彈、統計」三種方式，走進量子幾何。

> **本章學習目標**：
> 1. **首先要分清的 Q4 分水嶺**：為什麼必須把 **Q4a/b（洛倫茲量子態疊加：BMV 與 WDW）** 與 **Q4c（歐氏統計路徑積分：3D Regge HMC）** 嚴格切開？什麼是 4D 洛倫茲路徑積分的「符號問題（Sign Problem）」？
> 2. **Q4a：BMV 重力誘導量子糾纏實驗（`QG-2A`）**：如何清楚區分「重力是量子化的（$\mathcal{C}_{\mathrm{QG}} \to 1.000$）」與「重力是半古典平均場（$\mathcal{C}_{\mathrm{SC}} \equiv 0$）」？這項判決如何被 Lean 4 `QuantumGravity.lean` 機器證明鎖死？
> 3. **Q4b：固定座標零點能反號診斷與 WDW 量子反彈（`A-3` / `QG-2C`）**：為什麼在固定座標網格上，裸量子零點能會按 $\psi_c^{-2}$ 縮水反而助推黑洞塌縮？而在集體座標 Minisuperspace Wheeler–DeWitt（WDW）方程裡，量子波包如何在奇異點之前精準反彈（$R_{\mathrm{bounce}} = 1.646624 > a_p = 0.261221$）？
> 4. **Q4c：3D 歐氏 Regge $+ R^2$ 動態邊長 HMC 系綜（`QG-3A`）**：我們如何在閉宇宙 5-cell 上觀察到 GHP 不穩定、找出直覺試探點 `(0.5, 0.2)` 的 **9 負模各向異性鞍點**，並在穩定盆地 `(1, 10)` 同時通過 Schwinger–Dyson（`sd_eq ≈ 1.0`）與 Jarzynski（`jarzynski ≈ 1.0`）兩道統計檢查？
> 5. **解析 Hessian、$3 V_{\mathrm{deep}}$ 微分同胚零模與看穿 `Poisson`「薄片卡死（Sliver Jamming）」**：為什麼 $H^{(\mathrm{EH})}$ 的零模數比 $H^{(R^2)}$ 還要多（`97 > 93`、`87 > 81`），以及為什麼不能被隨機網格的假小漲落騙過去？

---

## 8.1 白話直覺：當「舞台本身」也開始處於量子疊加與漲落之中

回顧前面三章的舞台關係：
* **Q1–Q3**：舞台（正則子幾何）要嘛是平直的，要嘛被古典物質場壓成一個**唯一確定的彎曲形狀** $g_{ij}(\mathbf{x})$。
* **Q4（量子幾何）**：我們把舞台本身變成量子物件——**空間可以同時處於「向左彎」與「向右彎」的量子疊加態，宇宙半徑 $R$ 可以變成一個波包 $\Psi(R)$，甚至構成 3D 空間的每一條邊長 $\sigma_e = \ln\ell_e$ 都在劇烈量子／熱漲落！**

### 本章第一條分界：嚴格切開 Q4a/b（洛倫茲疊加）與 Q4c（歐氏統計權重）

在量子重力文獻與科普中，最常被混為一談的就是「**實時間洛倫茲量子態**」與「**虛時間歐氏路徑積分**」。在 `e8-simulator` 裡我們將 Q4 明確拆成三條明確的子通道：

| 子層級 | 物理本體與權重 | 模擬器代表實驗 | 物理定位 |
| :--- | :--- | :--- | :--- |
| **Q4a：分支幾何疊加** | 複數量子態疊加 $\frac{1}{\sqrt{2}}(\lvert L\rangle + \lvert R\rangle)$，相位 $e^{-i E t}$ | **`QG-2A`（BMV 重力糾纏）** | 真實洛倫茲量子疊加，測試的是靜態牛頓約束模 $g_{00}$（非輻射自旋-$2$ 重力子） |
| **Q4b：集體座標量子波包** | Minisuperspace 波函數 $\Psi(R, q)$ 滿足 $\hat{\mathcal{H}}_{\mathrm{WDW}}\Psi = 0$ | **`A-3`（`QG-2C` WDW 量子反彈）** | 1D 有效集體座標的真實量子演化，非無窮維完整 Superspace 解 |
| **Q4c：歐氏統計路徑積分** | 正實數波茲曼權重 $P[\sigma] \propto e^{-\beta S_{\mathrm{eff}}[\sigma]}$（HMC 採樣） | **`QG-3A`（3D Regge $+ R^2$ HMC）** | 3D 歐氏量子幾何統計系綜；**4D 洛倫茲複數權重 $e^{+i S_L}$ 之符號問題（Sign Problem）仍屬未解前沿！** |

### 8.1.1 本章的順序：從疊加到統計

這一章的三組實驗，分別在問「量子幾何」的三種不同問題：

* **先問重力是不是量子化的**（下一節）：在固定幾何下讓兩個質量進入疊加，比較量子與半古典重力預言的糾纏；這是 BMV，屬於 Q4a。
* **再問時空波函數能不能避免奇異點**：先看固定座標零點能的陷阱，再用集體座標 WDW 做量子反彈；這是 Q4b。
* **最後問 3D 量子幾何如何做統計採樣**：用歐氏 Regge HMC 看穩定盆地、鞍點與微分同胚零模；這是 Q4c。
* 4D 洛倫茲版本的雙線互補不在本章，留給 CH08B；本章先守住「疊加、反彈、統計」三種方法的邊界。

---

## 8.2 Q4a：BMV 重力誘導量子糾纏——檢驗重力是否必須量子化的試金石（`QG-2A`）

2017 年，Bose–Marletto–Vedral（BMV）提出了一個桌上型實驗構想：把兩顆微小的奈米鑽石各自送入空間疊加態 $\frac{1}{\sqrt{2}}(\lvert L\rangle + \lvert R\rangle)$，彼此只靠萬有引力隔空相望，徹底屏蔽電磁力。一段時間後量測兩顆鑽石的量子糾纏度（Concurrence $\mathcal{C}(t) \in [0, 1]$）：

* **情境 1（重力是量子化的 —— Q4a 時空疊加）**：
  當鑽石 1 處於 $|L\rangle + |R\rangle$ 疊加態時，它周圍的重力勢場也同步進入 $|\Phi_L\rangle + |\Phi_R\rangle$ 的**幾何疊加態**！四個雙粒子分支 $|LL\rangle, |LR\rangle, |RL\rangle, |RR\rangle$ 各自因不同的粒子間距 $d_{ab}$ 累積不同的重力相位 $\phi_{ab} = -E_{ab} t$：
  $$|\Psi_{\mathrm{QG}}(t)\rangle \;=\; \frac{1}{2}\Big(e^{i\phi_{LL}}|LL\rangle + e^{i\phi_{LR}}|LR\rangle + e^{i\phi_{RL}}|RL\rangle + e^{i\phi_{RR}}|RR\rangle\Big).$$
  只要淨交互作用相位 $\Omega_{\mathrm{BMV}} t \equiv (\phi_{LR} + \phi_{RL} - \phi_{LL} - \phi_{RR}) \neq 0$，兩顆原本獨立的鑽石就會自發長出最大糾纏（貝爾態）：
  $$\mathcal{C}_{\mathrm{QG}}(t) \;=\; \left|\sin\!\left(\frac{\Omega_{\mathrm{BMV}}\,t}{2}\right)\right| \;\xrightarrow{\;t = t_{\mathrm{Bell}}\;}\; \mathbf{1.000000}!$$
* **情境 2（半古典重力 —— 只有唯一古典平均場）**：
  如果重力永遠不量子化、只由量子期望值驅動（Schrödinger–Newton：$\nabla^2\Phi = 4\pi G \langle\hat{\rho}\rangle$），那麼兩顆鑽石各自感受到的只是單一古典平均重力勢，相位因子徹底因式分解為 $(\phi_1^L + \phi_2^R)$：
  $$\phi_{LR}^{\mathrm{SC}} + \phi_{RL}^{\mathrm{SC}} - \phi_{LL}^{\mathrm{SC}} - \phi_{RR}^{\mathrm{SC}} \;\equiv\; 0 \quad\Longrightarrow\quad \mathcal{C}_{\mathrm{SC}}(t) \;\equiv\; \mathbf{0}!$$

### `cqg_quantum_gravity.rs` 實測與 Lean 4 鎖定
我們在真實 3D $D_6 \to H_3$ 準晶（`Geo::d6(12.0)`：以物理空間截斷半徑 $r_{\mathrm{cut}}=12.0$ 建構的 $D_6$ 球腔）上用離散泊松方程（嚴守第 2 章 $\sqrt{V_u}$ 測度校正！）實算四分支離散重力勢能，交出三道硬鎖（`audit_qg_area_law_mots_and_bmv`）：
1. **貝爾態滿糾纏 vs. 半古典精確歸零**：在 $t / t_{\mathrm{Bell}} = 1.0$ 處，實測 **`|c_qg - 1.0| < 1.0e-12`**，而半古典對照組 **`c_sc < 1.0e-14`**；
2. **二十面體空間各向同性優勢**：將兩顆鑽石的對齊軸沿空間多方向旋轉，實測 `D6` 的 BMV 交互作用相速度變異比 **`d6_iso.std_over_mean < z3_iso.std_over_mean`**，也優於正方體 $\mathbb{Z}^3$；
3. **Lean 4 形式化證明**：`QuantumGravity.lean` 中的 `bmv_semiclassical_phase_cancel` 與 `bmv_interaction_phase_survives` 以純整數代數永久鎖死「半古典必零糾纏、量子疊加必生糾纏」的核心定理！

---

## 8.3 Q4b：固定座標零點能反號診斷與 WDW 宇宙量子反彈（`A-3` / `QG-2C`）

第 6 章（相對論塌縮與希格斯排斥救援（`H-1A`） / $R=18$ 大球腔 Virial 與塌縮相圖（`B-2`））我們看到：如果不靠希格斯四次排斥力，強自重力星體在廣義相對論下會失控塌縮成奇異點。一個自然的大哉問隨之而來：**「量子力學本身的真空零點能或時空波函數，能不能阻止重力奇異點塌縮、讓星體或宇宙在普朗克尺度發生『量子反彈（Quantum Bounce）』？」**

`cw4_quantum_bounce.rs`（`A-3`）分兩步給出了實測解答，結果有些出乎意料：

### 8.3.1 為什麼「固定座標裸零點能」反而助推塌縮？


很多直覺會猜：「把空間壓縮，量子零點能 $\frac{1}{2}\sum\hbar\omega_k$ 會暴漲把星體撐開。」但我們在真實 `D6` 準晶上把均勻 ADM 共形因子 $\psi_c$ 拉大（代表實體物理尺度膨脹 $\psi_c^2$ 倍、相當於重力井加深），實測固定背景網格上的裸真空零點能 $\frac{1}{2}\sum_k \omega_k(\psi_c)$ 竟然出現了完全相反的結果：
* 因為固定座標網格上的共形拉普拉斯算符滿足 $\widetilde{K} = \psi_c^{-4} K_{\mathrm{flat}}$，所有簡正頻率精確按 **`omega_k / omega_k(1) = psi_c^(-2)`** 縮水（`audit_w4` 實測誤差 **`< 1.0e-12`**）！
* 隨著 $\psi_c$ 放大，整顆球腔的裸零點能從 **`355.77`** 暴跌到 **`88.94`**（能量反而隨重力加深而降低——**反號助推塌縮**！），唯有對應有限紅外實體能階的 `E_IR` 才如預期從 **`6.67`** 爬升到 **`20.00`**！
* **深刻教訓**：如果不導入像第 7 章自適應普朗克格距黑洞面積律（`B-4`）那樣的自適應普朗克截斷，直接拿「固定座標格點的裸零點能」當反作用源是會算出反號假物理的——這是固定座標診斷的重要限制。

*(原始逐列數值：倉庫 `results/w4b_quantum_bounce/tables.txt` 的外部表 2A；重現指令：`cargo run --release -p sim-search --example cw4_quantum_bounce`，或 CLI 範本 `experiments/w4_quantum_bounce.toml`；模組原始碼：`crates/sim-search/src/suites/cw4_quantum_bounce.rs`。)*

### 8.3.2 集體座標 WDW 量子反彈實測


為了正確處理動態邊界尺度 $R(t)$，我們轉向正統量子宇宙學的 **1D 集體座標（Minisuperspace）Wheeler–DeWitt 模型**，以星體／宇宙有效半徑 $R$ 作為動態量子座標：
1. 先從 $D_6$ 準晶普朗克格距精確校準最小尺度參數 **`a_p = 0.261221`**，並確認古典零排斥塌縮門檻 **`alpha_c(0) = 0.169772`**；
2. 放進一個向內高速塌縮的初始波包 $\Psi(R, 0)$：
   * **古典軌跡**：毫無懸念地一路撞死在 $R = 0$ 奇異點，精確塌縮時間 **`t_sing = 3.435`**；
   * **量子 WDW 波包演化（么正推進，模長漂移僅 `2.2e-16`）**：當波包逼近普朗克尺度時，量子動能壁壘與離散尺度截斷強行煞車，在 **`t = 3.0`** 停在嚴格大於普朗克尺度的最小反彈半徑：
     $$R_{\mathrm{bounce}} \;=\; \mathbf{1.646624} \;>\; a_p \;=\; \mathbf{0.261221},$$
     隨後漂亮反彈向外膨脹至 **`R_rebound = 5.2035`**，徹底規避了古典奇異點！

*(原始逐列數值：倉庫 `results/w4b_quantum_bounce/tables.txt` 的外部表 2B(i)／2B／2C／2C(ii)；重現指令同外部表 2A：`cargo run --release -p sim-search --example cw4_quantum_bounce`。)*

---

## 8.4 Q4c：3D 歐氏 Regge $+ R^2$ 動態邊長 HMC 系綜（`QG-3A`）

現在進入 `e8-simulator` 技術上最重的一段：把第 4 章的 **Zone A Layer 3 純內稟 Regge $+ R^2$ 作用量** 交給無偏 **Hamiltonian Monte Carlo（HMC）** 引擎（`cw5_regge_hmc.rs`, `cw5_regge_hessian.rs`, `cw5_regge_ensemble.rs`），讓數百條 3D 空間邊長 $\sigma_e = \ln\ell_e$ 在量子／熱漲落下自由演化！

### 8.4.1 無偏可逆 HMC、測度雅可比與兩道統計檢查
在對數邊長 $\sigma_e = \ln\ell_e$ 下，冪次路徑積分測度 $\prod_{e \in \mathrm{free}} \ell_e^\alpha\,\mathrm{d}\ell_e = \prod_{e \in \mathrm{free}} e^{(\alpha + 1)\sigma_e}\,\mathrm{d}\sigma_e$ 精確導入雅可比偏移：
$$S_{\mathrm{eff}}(\sigma) \;=\; S_{\mathrm{Regge}+R^2}[\sigma] - (\alpha + 1)\sum_{e \in \mathrm{free}} \sigma_e.$$
我們的 HMC 引擎以反溫度 $\beta > 0$ 對波茲曼分佈 $P(\sigma) \propto e^{-\beta S_{\mathrm{eff}}(\sigma)}$ 採樣，並內建兩道演算法檢查：
* **單純形硬牆精確拒斥**：Leapfrog 任一步只要踩破 Sylvester 正定檢定（四面體壓扁），立刻中止並 100% 拒絕回退初態，嚴格守住時間可逆細緻平衡（6 步時間可逆誤差 `< 1e-12`）；
* **燒機校準、生產凍結**：只在 `burn_in` 調整步長 $\varepsilon$ 逼近目標接受率 `0.75`，進入 `production` 嚴格凍結；
* **兩道無參數統計檢查**（理論精確值皆為 **`1.000`**）：
  1. **Schwinger–Dyson 均分定理**：$\mathcal{I}_{\mathrm{SD}} \equiv \frac{\beta}{N_{\mathrm{free}}}\left\langle \sum_{e \in \mathrm{free}} (\sigma_e - \bar{\sigma}_e)\frac{\partial S_{\mathrm{eff}}}{\partial \sigma_e}\right\rangle \equiv 1$；
  2. **Jarzynski 恆等式**：$\left\langle e^{-\Delta H} \right\rangle \equiv 1$。

### 8.4.2 發現一：閉宇宙 5-cell $S^3$ 的「9 負模各向異性鞍點」
在只有 5 顆頂點、10 條自由邊的閉合球面宇宙 5-cell（$\partial\Delta^4 \cong S^3,\; \chi = 0$，每邊精確虧角 $\epsilon_0 = 2\pi - 3\arccos(1/3) \approx 2.5903$ <!-- num-ok -->）上，我們看到一個清楚的例子：

1. **純愛因斯坦–希爾伯特（$\gamma_{R^2} = \lambda_V = 0$）**：HMC 一放下去，共形模 $\bar{\sigma}$ 立刻單調快速發散——直接顯示歐氏 GHP 不穩定。
2. **一個關鍵發現：直覺試探點 $(\gamma = 0.5, \lambda_V = 0.2)$ 竟是「1 正 9 負」的 10 維大鞍點！**
   * 沿著「1 維均勻共形脹縮」方向看，作用量確實呈現完美的碗底極小值（平衡邊長 $\ell^* \approx 9.55$ <!-- num-ok -->）；
   * 但一放進真實 10 維 HMC，接受率直接崩盤！計算完整 $10\times 10$ 有限差分 Hessian 立刻真相大白：**在 10 個方向裡，只有 1 條均勻方向是正的，其餘 9 條「捏扁拉尖的各向異性變形方向」全部翻負，最小本徵值高達 `lambda_min = -41.4`！**
   * **背後超美的物理標度律**：對對數邊長求二階導，起穩定的 $R^2$ 剛度按 $\gamma / \ell^*$ 衰減，而破壞穩定的 EH 剛度按 $-\kappa \ell^*$ 成長，勝負比值為：
     $$\frac{H^{(R^2)}}{H^{(\mathrm{EH})}} \;\propto\; \frac{\gamma}{\kappa\,(\ell^*)^2}!$$
     因為 $\lambda_V = 0.2$ 太小把宇宙吹得太大（$\ell^* \approx 9.55$ <!-- num-ok -->），$R^2$ 在長距離失去抓地力，壓不住 EH 誘發的自發各向異性坍縮！
3. **穩定盆地 $(\gamma = 1.0, \lambda_V = 10.0, \mu_B = 0.05)$ 通過檢驗**：
   把 $\lambda_V$ 拉高收回平衡邊長（$\ell^* \approx 2.97$ <!-- num-ok -->）後，剛度比瞬間暴漲 $20\times$，全部 10 個本徵值彈回正定碗底！跨溫標跑出穩定的數據：
   * **`sd_eq = 0.9397–1.0190`**（精準命中 $1.000$！）；
   * **`jarzynski = 0.9904–1.0007`**（精準命中 $1.000$！）；
   * **`beta * var = 2.78e-3–3.31e-3`**（漲落方差精確服從 $1/\beta$ 熱平衡標度！）。

### 8.4.3 發現二：平直球腔解析 Hessian 與 $n_{\mathrm{zero}, R^2} = 3 V_{\mathrm{deep}} \le n_{\mathrm{zero, EH}}$
在有邊界的平直 3D 球腔（`D6`、`Z^3`、`Poisson`）中，如果只把純深層內域邊 `is_deep_interior_edge` 設為自由邊，我們不必靠數值有限差分，直接用第 4 章的解析偏導 $J_{ha} \equiv \left.\frac{\partial \epsilon_h}{\partial \sigma_a}\right|_{\mathrm{flat}}$ 精確組裝兩座零雜訊 Hessian：
$$H^{(R^2)}_{\gamma=1} \;=\; 2\,J^{\mathsf{T}}\operatorname{diag}\!\left(\frac{s_h}{V_h^{\mathrm{dual}}}\right) J \;\succeq\; 0, \qquad H^{(\mathrm{EH})}_{ab} \;=\; -\ell_a\,J_{\mathrm{int\_row}[a],\,b}.$$
由此一口氣算出無規範物理子空間 $U_{\mathrm{phys}}$ 與消滅全部平直 GHP 負模的**精確閉合臨界耦合 $\gamma_{\mathrm{crit}}$**（此處 $\Lambda$ 是物理子空間中 $H^{(R^2)}$ 的正本徵值對角矩陣，由 $U_{\mathrm{phys}}^{\mathsf T} H^{(R^2)} U_{\mathrm{phys}}$ 對角化得到）：
$$\gamma_{\mathrm{crit}} \;=\; \max\!\Big(0,\; -\lambda_{\min}\!\big(\Lambda^{-1/2}\,U_{\mathrm{phys}}^{\mathsf{T}} H^{(\mathrm{EH})} U_{\mathrm{phys}}\,\Lambda^{-1/2}\big)\Big).$$

| 網格（`r_cut = 6.0`） | 純深層頂點 $V_{\mathrm{deep}}$ | $H^{(R^2)}$ 零模數 $n_{\mathrm{zero}, R^2}$ | $H^{(\mathrm{EH})}$ 零模數 $n_{\mathrm{zero, EH}}$ | 臨界穩定耦合 $\gamma_{\mathrm{crit}}$ | 解讀 |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **`D6` 二十面體準晶** | $31$ | **`93`** ($= 3 \times 31$) | **`97`** | **`5.388e-2`** | `eh_sym_err < 1e-13` |
| **`Z^3` 正方體 Kuhn** | $27$ | **`81`** ($= 3 \times 27$) | **`87`** | **`4.744e-2`** | `eh_sym_err < 1e-13` |
| **`Poisson` 隨機點雲** | $23$ | **`69`** ($= 3 \times 23$) | **`69`** | **`3.949e-2`** | 薄片使 `eh_sym_err = 2.41e-10` |

**這張表藏著兩個極深的幾何洞見**：
1. **為什麼 $n_{\mathrm{zero}, R^2} \equiv 3 V_{\mathrm{deep}}$ 一顆不差？** —— 因為把任何一顆四周皆自由的純深層頂點沿 $(x, y, z)$ 稍微平移，雖然邊長都變了，整個 3D 空間卻依然完全平直（$\epsilon_h \equiv 0$）！這 $3 V_{\mathrm{deep}}$ 條零模正是廣義相對論在離散網格上的**精確微分同胚規範自由度**！
2. **為什麼 `D6` 與 `Z^3` 的 $n_{\mathrm{zero, EH}}$ 比 $n_{\mathrm{zero}, R^2}$ 還多出 4–6 條？** —— 因為 $H^{(R^2)}$ 看得見**全部內域邊（深層 ＋ 淺層）**，任何淺層彎曲都會罰錢；而 $H^{(\mathrm{EH})}$ 透過 Schläfli 恆等式只耦合深層自身的虧角，對淺層外圈彎曲視而不見，故數學上精確成立 $\ker(H^{(R^2)}) \subseteq \ker(H^{(\mathrm{EH})}) \implies n_{\mathrm{zero, EH}} \ge 3 V_{\mathrm{deep}}$！

### 8.4.4 三網格抗皺縮實測與看穿 `Poisson`「薄片卡死（Sliver Jamming）」


最後，我們用正交投影 $U_{\mathrm{phys}}$ 把 HMC 軌跡上的邊長漲落精準拆成「真物理曲率漲落 $\delta\sigma_{\mathrm{phys}}$」與「純座標平移漲落 $\delta\sigma_{\mathrm{diffeo}}$」，在三網格上同步調降 $\gamma_{R^2}$ 觀察強量子漲落區的表現：
* **`D6` 準晶健康演化**：隨 $\gamma_{R^2}$ 下降，內域均方根虧角平穩單調爬升（**`eps_rms: 0.078 -> 0.277`**），無薄片（初始最差正則度 `0.4120` <!-- num-ok -->），且因 $I_h$ 均勻結構打斷了 `Z^3` 正方體沿 Kuhn 對角面的長程剪切弱面，在強漲落區物理邊長漲落比 `Z^3` 小了近 $2\times$ <!-- num-ok -->！
* **看穿 `Poisson` 假穩定的陷阱（Sliver Jamming）**：隨機點雲 `Poisson` 天生帶有一顆初始正則度僅 `0.0210` <!-- num-ok --> 的致命極扁薄片（緊貼 $\det G = 0$ 懸崖），導致 HMC 一步就撞壁拒斥，被迫把步長壓成針孔大小，整條馬可夫鏈被鎖死在平直點旁動彈不得——這不是「更抗皺縮」，而是經典的**遍歷性薄片卡死**！

*(原始逐列數值：倉庫 `results/w7_2_regge_ensemble/tables.txt` 的外部表 4；重現指令：`cargo run --release -p sim-search --example cw5_regge_ensemble`，或 CLI 範本 `experiments/w7_regge_hmc.toml`；模組原始碼：`crates/sim-search/src/suites/cw5_regge_ensemble.rs`（搭配 `cw5_regge_hmc.rs`、`cw5_regge_hessian.rs`）。)*


> **本章數值出處速查**：BMV（QG-2A）見 `results/cqg_quantum_gravity/tables.txt` 的外部表 3；WDW（A-3）見 `results/w4b_quantum_bounce/tables.txt` 的外部表 2A–2C(ii)；5-cell HMC、解析 Hessian 與三網格（QG-3A）見 `results/w7_2_regge_ensemble/tables.txt` 的外部表 1A–4 與 5-cell stationary-point 區段。重跑指令與實驗條目見附錄 A。

---

## 8.5 本章 Rust 模組、Lean 4 錨點與科學邊界

| Q4 子層級 | Rust 核心模組（Zone B） | 對應 Lean 4 定理 | 集中稽核鎖（`numerical_audit_locks.rs`） |
| :--- | :--- | :--- | :--- |
| **Q4a：BMV 糾纏** | `cqg_quantum_gravity.rs` | `QuantumGravity.lean`（`bmv_semiclassical_phase_cancel`, `bmv_interaction_phase_survives`） | `audit_qg_area_law_mots_and_bmv` |
| **Q4b：WDW 反彈** | `cw4_quantum_bounce.rs` | — | `audit_w4_spin2_and_quantum_bounce` |
| **Q4c：3D Regge HMC** | `cw5_regge_{hmc,hessian,ensemble}.rs` | `ReggeGeometry.lean`（`regular_tet_two_gram_det`, `regular_tet_schlafli_symmetry`） | `audit_v07_w1_w2_regge_5cell_and_d6_hessian` |

---

## 8.6 讀完本章的自我檢核

1. **BMV 實驗如何區分量子重力與半古典重力？** —— 量子重力讓四個分支各自累積不同重力相位，在貝爾時間給出最大糾纏 $\mathcal{C}_{\mathrm{QG}} = 1.000$；半古典平均場的相位嚴格可因式分解，糾纏度恆為 $\mathcal{C}_{\mathrm{SC}} \equiv 0$。
2. **為什麼固定座標網格上的裸量子零點能無法阻止星體塌縮？** —— 因為在固定座標網格下 $\omega_k \propto \psi_c^{-2}$，重力越深裸零點能反而從 `355.77` 掉到 `88.94` 助推塌縮；必須改走動態集體座標 WDW 才能得到 $R_{\mathrm{bounce}} = 1.646624 > a_p = 0.261221$ 的真實量子反彈。
3. **為什麼 5-cell 在 $(\gamma = 0.5, \lambda_V = 0.2)$ 沿 1D 看似極小值、在 10D 卻變成 9 負模大鞍點？** —— 因為剛度比 $H^{(R^2)}/H^{(\mathrm{EH})} \propto \gamma / (\kappa \ell^{*2})$，$\lambda_V$ 過小把宇宙拉得太大，導致 $R^2$ 壓不住 9 條各向異性變形負模；收緊至 `(1, 10)` 後即恢復全正定熱平衡碗（`sd_eq`, `jarzynski ≈ 1.0`）。
4. **為什麼平直 Regge 球腔精確出現 $3 V_{\mathrm{deep}}$ 條零模，而且我們不該把 `Poisson` 的超小漲落誤判成最穩定？** —— $3 V_{\mathrm{deep}}$ 條零模是純深層頂點的 3D 微分同胚規範平移；`Poisson` 則是因為致命薄片觸發 Sliver Jamming 把 HMC 步長卡死，不是物理剛性更強！

> **續篇預告（第 8 章・續篇 `CH08B`）**：如果說本章（CH08）把量子幾何推進到 1D WDW 反彈與 3D 歐氏 Regge 系綜，那麼 **第 8 章・續篇（`CH08B`）** 將正式跨入 **4D 動態洛倫茲量子重力**：對稱約化 4D 洛倫茲 Mixmaster WDW 耦合和弦（`QG-4A`）與真・洛倫茲 Picard–Lefschetz 複數頂針（`QG-4B`）在對稱約化 Minisuperspace 層級各自滿足對應 WDW 方程（雙線互補，`res_WDW <= 1.716e-9`）。帶著本章的 WDW 與 Regge 直覺，下一頁就推開 4D 洛倫茲雙線的門。
