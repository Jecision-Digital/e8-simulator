# 第九章：當希格斯遇見新單態——路線 A 的兩圈跑動與電弱相變

前八章把舞台、四階量子階梯與量子幾何都搭好了；這一章第一次拿著它們去對撞真實世界。我們先問一個很具體的問題：如果標準模型之外只多加一顆可重整的實純量單態 σ，它能不能同時接上高能的 UV 邊界條件、通過 2026 年 LHC 的篩選，並在早期宇宙留下可檢驗的電弱相變訊號？這條路徑就是路線 A。

> **本章學習目標**：
> 1. **純標準模型的「雙向剪刀衝突」**：為何從實測希格斯 $125.11\,\mathrm{GeV}$ 往上跑會在 $\mu_{\mathrm{inst}} = 2.684523\times 10^{10}\,\mathrm{GeV}$ 跌破零、與 `v0.7` UV 島目標 $[0.455237,\; 0.606983]$ 徹底斷鏈？
> 2. **規約 I、$O(5)$ 兩圈精確退化與斬掉「兩圈偽固定點」**：我們如何在實碼裡抓出鑽過 $4\pi$ 的假微擾點 $\lambda_{\mathrm{FP}} \approx 11.7981$，並以精確 $s$-波樹階么正性排除？
> 3. **2026 LHC 四軌存活地圖**：為何 `95 GeV`（破缺與守恆雙雙出局）與 `500 GeV` 混態都被排除？為何 **`750–1500 GeV` 剃刀走廊**（滿足 $m_\sigma \lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$）與 $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ 超重伴生子「三個作用」雙雙存活？
> 4. **主從關係大翻轉（負門戶基準解 `Neg-1000` 的 $\sigma \to H$ 拖曳）**：在全綠存活的負門戶支（$m_\sigma = 1000\,\mathrm{GeV},\; \sin\theta = -0.1125$）裡，為什麼說「希格斯原本沒有墨西哥帽，是交界單態 $\sigma$ 先凝結才把它拖出真空」？
> 5. **Q3 $\to$ Q2 早期宇宙電弱相變流水線（0D $\to$ 1D $\to$ 3D）**：為什麼 TeV 破缺支沒有強一級相變，而 $116\text{--}125\,\mathrm{GeV}$ $\mathbb{Z}_2$ 黃金窗卻撞上「強過冷受困」與 LZ 夾擊？以及 3D 氣泡壁的多軌道球對稱診斷（原點 $I_h$ 單軌道自檢 `2.528e-16`、跨 62 方向 D6 `7.760e-2` 與 Z3 `7.935e-2` 相當）與 1D 自由雙場基準 `S3/T = 770.33`！

---

## 9.1 白話直覺：從「紙上模型」走向「兩頭夾擊的條件命題」

在粒子物理裡，隨便猜一顆新粒子很容易——只要把它的質量設得無限重、耦合設得無限小，實驗就永遠抓不到，這種說法毫無科學價值。

`v0.8` 採取的是相反的「雙向夾擊」策略，檢驗一條極度鋒利、隨時可能被實驗直接否證的**條件命題**：
* **上端紅線（高能 UV 起跑島，來自第 6–7 章 4D/3D 雙維離散 Weyl 與 PS-3 UV 鎖（`H-1B`） ＋ `sim-v0.7.0` 硬牆 3）**：
  在兩座通過 PSI/ILL 與零朗道極點檢驗的動態雙牆倖存島——**島 1**（$\Lambda_{\mathrm{UV}} = 8.944141\times 10^{17}\,\mathrm{GeV}$）與**島 2**（$\Lambda_{\mathrm{UV}} = 1.668823\times 10^{18}\,\mathrm{GeV}$）上，單一譜作用量把希格斯四次耦合死鎖在狹窄視窗：
  $$\lambda_h(\Lambda_{\mathrm{UV}}) \;\in\; \big[\mathbf{0.455237},\;\; \mathbf{0.606983}\big] \qquad (n_\nu = 2 \text{ 對應 } \mathbf{0.509866}).$$
* **下端紅線（2026-12 LHC Run-3 ＋ PDG（Particle Data Group，粒子數據彙編）紅外裁判所）**：
  在電弱尺度上，我們死鎖全部最新實測基準：$m_H = \mathbf{125.11}\,\mathrm{GeV}$、$v = \mathbf{246.22}\,\mathrm{GeV}$、$m_t = \mathbf{172.57} \pm \mathbf{0.29}\,\mathrm{GeV}$、$\alpha_s(M_Z) = \mathbf{0.1180} \pm \mathbf{0.0009}$、全球希格斯訊號強度 $\mu_H = 1.019 \pm 0.039$、ATLAS $4.3\sigma$ $H \to \mu^+\mu^-$、雙希格斯 $\kappa_\lambda \in [-0.71, +6.1]$，再加上 1-loop EWPO（電弱精測觀測量）$(S, T, U, \Delta m_W)$ 與直接共振搜尋 $pp \to \sigma \to hh / ZZ$！

### 純標準模型的兩圈真空不穩定判決（`cw8_singlet_rge`外部表 1）

我們先不加任何新粒子，只用 Buttazzo 兩圈 $\overline{\mathrm{MS}}$ 閾值匹配（嚴禁誤用樹階值！）算出 $\mu_0 = m_t$ 的精確初值：**`lam_mt = 0.125988`**、**`yt_mt = 0.932859`**，再用兩圈 RGE 一路往上跑至 $10^{18}\,\mathrm{GeV}$：
1. **真空在半路翻負**：在中心值 $(m_t = 172.57,\; \alpha_s = 0.1180)$ 下，因超重頂夸克的 $-6 y_t^4$ 向下拉扯，$\lambda_h(\mu)$ 在 **`mu_inst = 2.684523e10 GeV`** 處跌破零，最低探至 **`lam_min = -0.011567`**！（對照 Buttazzo 文獻基準點 $(173.34, 0.1184)$ 精確重現 **`mu_inst = 4.498203e9 GeV`**、**`lam_min = -0.015573`**！）
2. **與 `v0.7` UV 島徹底斷鏈**：抵達島 1 與島 2 時，純 SM 只剩 **`lam_Island1 = -0.011542`** 與 **`lam_Island2 = -0.011502`**，距離目標 $+0.455237\text{--}+0.606983$ 還差了幾乎 $+0.5$ 的天塹！
3. **規範耦合非統一對帳**：純 SM 在 $10^{16}\,\mathrm{GeV}$ 處之三條規範耦合為 **`alpha_1^-1 = 37.8116`**、**`alpha_2^-1 = 45.6661`**、**`alpha_3^-1 = 44.9883`**（擦肩而過，必須靠下方 `PS3_bridge` 才能大統一）。

**結論**：在 `sim-v0.7.0` 的 UV 邊界條件下，純標準模型無法接上——**新純量場 $\sigma$ 不是憑空猜出來的，而是由上下邊界共同逼出的最小解。**

### 9.1.1 本章的順序：先看到斷鏈，再找最小解

這一章的五節沿著同一條推論前進：

* **先看標準模型自己的麻煩**（本節）：純標準模型的希格斯四次耦合會在高能段翻負，與第 7 章的 UV 島目標完全接不上；這說明新粒子不是裝飾，而是要補這個斷鏈。
* **再建立嚴格的計算規則**（下一節）：用規約 I 鎖定勢能慣例，驗證 $O(5)$ 兩圈退化，並用 $s$-波么正性排除偽固定點；沒有這些檢查，後面的存活點不能算數。
* **把 2026 LHC 的篩子疊上去**（之後一節）：把 RGE、電弱精確觀測量、雙希格斯與雙 $Z$ 共振、暗物質與全局真空條件放在一起，看哪幾條分支能活下來。
* **最後問早期宇宙**（再下一節）：把存活點放進有限溫有效勢，依序做 0D 相變掃描、1D 成核與 3D 氣泡壁；同時說清楚哪些點被強過冷或 LZ 排除。
* **最後一節**整理程式、Lean 錨點與邊界；完整逐列數值見對應的 results 表。

這條順序的重點是：每一層篩選都會讓候選參數變少，而不是把很多實驗並排貼成一面牆。

---

## 9.2 統一數學推導：規約 I、$O(5)$ 兩圈退化與斬掉兩圈偽固定點

> **速讀導引**：若你主要關心程式操作與數值判決，本節的規約與兩圈代數可以快速掃過；直接看 §9.3 的四軌存活地圖。


### 9.2.1 鎖定唯一勢能規約（規約 I）與精確閉合反演

> **先給一個二維山谷比喻**：把 $(\lambda_h,\lambda_{h\sigma})$ 想成山谷的兩個方向，質量矩陣的特徵值決定谷底在哪、混合角決定我們沿哪個方向切。Cauchy 交錯符號律說的是：若新粒子比希格斯輕，這個谷會沿著某一軸塌下去；下面正式把這句話寫成代數。


全書與全程式碼庫嚴格鎖死 **規約 I（Chamseddine–Connes 譜作用量慣例）**，避免不同文獻間的 $2\times / 4\times$ 因子混用：
$$V(H, \sigma) \;=\; \lambda_h\,(H^\dagger H)^2 + \lambda_{h\sigma}\,(H^\dagger H)\,\sigma^2 + \frac{1}{4}\lambda_\sigma\,\sigma^4 - \mu_h^2\,H^\dagger H - \frac{1}{2}\mu_\sigma^2\,\sigma^2.$$

在 **$\mathbb{Z}_2$ 破缺相**（$\langle\sigma\rangle = v_\sigma \neq 0$）中，$2\times 2$ 質量平方矩陣為 $\mathcal{M}^2 = 2\begin{pmatrix} \lambda_h v^2 & \lambda_{h\sigma} v v_\sigma \\ \lambda_{h\sigma} v v_\sigma & \lambda_\sigma v_\sigma^2 \end{pmatrix}$。由物理質量 $(m_h, m_\sigma)$ 與混合角 $\theta$（記 $c = \cos\theta,\; s = \sin\theta$）可直接閉合反演：
$$\lambda_h = \frac{m_h^2 c^2 + m_\sigma^2 s^2}{2 v^2}, \qquad \lambda_\sigma = \frac{m_h^2 s^2 + m_\sigma^2 c^2}{2 v_\sigma^2}, \qquad \lambda_{h\sigma} = \frac{(m_\sigma^2 - m_h^2)\,s\,c}{2 v v_\sigma},$$
$$\Delta\lambda_{\mathrm{tree}} \;\equiv\; \lambda_h - \frac{m_h^2}{2 v^2} \;=\; \frac{(m_\sigma^2 - m_h^2)\,s^2}{2 v^2}, \qquad \kappa_\lambda \;\equiv\; \frac{\lambda_{hhh}}{\lambda_{hhh}^{\mathrm{SM}}} \;=\; c^3 - \frac{v}{v_\sigma}\,s^3.$$

從這兩行公式立刻讀出兩條已由 **`HiggsSinglet.lean`** 機器證明鎖定的性質：
1. **Cauchy 交錯符號律**：只有當新粒子**比希格斯重**（$m_\sigma > m_h$）時，樹階混合才會提供正的門檻抬升 $\Delta\lambda_{\mathrm{tree}} > 0$ 救回真空；若新粒子**比希格斯輕**（如 $m_\sigma = 95\,\mathrm{GeV}$），$\Delta\lambda_{\mathrm{tree}} < 0$ 反而會把真空往懸崖推得更深！
2. **$\pm\sin\theta$ 符號不對稱**：$\kappa_\lambda$ 含奇次項 $s^3$，且兩圈 $\beta$ 函數含奇次項 $-\lambda_{h\sigma}^3$，因此正負混合角（$\sin\theta > 0$ vs. $\sin\theta < 0$）是兩條物理性質截然不同的分支！

### 9.2.2 $O(5)$ 精確兩圈退化鎖（Machacek–Vaughn 11 係數零差錯）

因為 $H^\dagger H = \frac{1}{2}\sum_{a=1}^{4} \phi_a^2$、$\sigma = \phi_5$，當 $\lambda_h = \lambda_{h\sigma} = \lambda_\sigma = \lambda$ 且關閉規範與湯川耦合時，四次勢精確具備 $O(5)$ 球對稱性 $V_4 = \frac{\lambda}{4}(\sum_{a=1}^{5}\phi_a^2)^2$！我們在 `cw8_singlet_beta.rs` 實作完整 10 耦合兩圈 $\beta$ 函數（$(g_1, g_2, g_3, y_t, y_b, y_\tau, y_\nu, \lambda_h, \lambda_{h\sigma}, \lambda_\sigma)$，並經第一原理驗算鎖定 SM $g_1^4 y_t^2$ 係數為精確的 $-\frac{171}{100}$），在 $O(5)$ 極限下三條純量 $\beta$ 函數同時精確退回：
$$\beta_\lambda^{(1),O(5)} \;=\; 2(5 + 8)\lambda^2 \;=\; \mathbf{26}\,\lambda^2, \qquad \beta_\lambda^{(2),O(5)} \;=\; -12(3\cdot 5 + 14)\lambda^3 \;=\; \mathbf{-348}\,\lambda^3,$$
實測數值殘差 $\le \mathbf{4.441\times 10^{-16}}$（RK4 步長收斂 $|\Delta\lambda| \le \mathbf{4.219\times 10^{-15}}$）！

### 9.2.3 排除兩圈偽 UV 固定點（$\lambda_{\mathrm{FP}} \approx 11.80$）

在 `v0.8` 初期偵察跑完第一批表時，我們抓到了一個容易誤判的情況：某些大混合角點（如 $1000\,\mathrm{GeV}, \sin\theta = +0.20$）跑上去居然全部停在 $\lambda \approx 11.80$ 附近，落在 $4\pi = 12.566$ <!-- num-ok --> 以下，因此單看門檻會以為合法！

檢查 $O(5)$ 兩圈方程即可看出原因。先說白話：`s-波么正性` 就是「兩個粒子迎面相撞的散射機率不能算到超過 100%」；耦合太大時微擾公式會把這個上限算爆，因此我們用 $s$-波散射矩陣最大本徵值 $\lvert \mathrm{Re}\,a_0\rvert \le \frac{1}{2}$ 當護欄。
$$\frac{\mathrm{d}\lambda}{\mathrm{d}t} = \frac{26\lambda^2}{16\pi^2} - \frac{348\lambda^3}{(16\pi^2)^2} = 0 \quad\Longrightarrow\quad \lambda_{\mathrm{FP}}^{\mathrm{spurious}} = \frac{26\times 16\pi^2}{348} = \mathbf{11.7981} < 4\pi! $$ <!-- num-ok -->
在 $\lambda \approx 11.80$ 處，兩圈項已經 $100\%$ 抵銷一圈項，微擾論早已徹底失效！因此我們在 `v0.8` 立刻補上規約 I 精確樹階 $J = 0$ **$s$-波微擾么正性矩陣**（最大本徵值 $|\mathrm{Re}\,a_0| \le \frac{1}{2}$）：
$$16\pi\,a_0 \;=\; \begin{pmatrix} 6\lambda_h & 2\lambda_{h\sigma} \\ 2\lambda_{h\sigma} & 3\lambda_\sigma \end{pmatrix} \;\Longrightarrow\; a_0^{\max} = \frac{1}{32\pi}\left(6|\lambda_h| + 3|\lambda_\sigma| + \sqrt{(6|\lambda_h| - 3|\lambda_\sigma|)^2 + 16\lambda_{h\sigma}^2}\right) \le \frac{1}{2}.$$
*(附帶檢查：純 SM 自動還原 Lee–Quigg–Thacker 上界 $\lambda_h \le \frac{4\pi}{3} \approx 4.189$；$O(5)$ 極限本徵值精確為 $7\lambda, 2\lambda \implies \lambda \le \frac{8\pi}{7} \approx 3.590$ <!-- num-ok -->，可排除所有偽固定點！)*

---

## 9.3 2026 LHC 全景四軌存活地圖（`v0.8` ＋ `v0.8.1` 精校總結算）

> **命名與表號說明**：本節所稱 `Pos-1000`／`Neg-1000`，即原始掃描 `results/w8_2_sm_bsm_scan/tables.txt` 的第 5、6 列（舊稱 `Row #5`／`Row #6`），分別是 1000 GeV 正、負門戶基準解（`Pos-1000`：$\sin\theta=+0.1100$；`Neg-1000`：$\sin\theta=-0.1125$），亦重列於 `results/w8_4_mps_o5_probe/tables.txt` 的外部表 1。文中的外部表 1A、外部表 4 等均為 `results/.../tables.txt` 的外部表號，本書不重印大型掃描表。


將兩圈 RGE、精確 $s$-波么正性、確定性 3D Sobol 掃描（`4096` vs `8192` 點全 9 階段偏差 $\le 0.23\,\mathrm{pp}$ <!-- num-ok -->）、閉式 1-loop EWPO（16 點 Gauss–Legendre 無支切 $\Delta S, \Delta T, \Delta U, \Delta m_W$）、**直接 LHC 共振 $pp \to \sigma \to hh / ZZ$**（CERN YR4 表〔LHC 希格斯截面基準報告〕於 `v0.8.1` 精校）、$T = 0$ 全局電弱真空與 LUX-ZEPLIN（LZ，液態氙暗物質直接探測實驗）核子散射全部疊在一起，得到整座參數空間的篩選漏斗：

* **3D Sobol 全域篩選漏斗（參數維度：$m_\sigma$、$\lambda_\sigma$、$\sin\theta$；$N = 8{,}192$，`cw8_sm_bsm_scan`外部表 1B）**：
  `total (100%)` $\to$ `ir&&ewpo (79.9072%)` $\to$ `+stable_all (39.4897%)` $\to$ `+pert_pass (36.6577%)` $\to$ **`+unitarity_pass (23.7793%)`**（排除 35% 假微擾點！）$\to$ **`+dual_uv_hit (0.5249%，僅 43/8192 點！)`**。

### 9.3.1 四條候選軌跡的精確生死判決表

先分清這裡所說的「分支」。$\langle\sigma\rangle\neq0$ 是 $\mathbb{Z}_2$ 破缺支，單態 $\sigma$ 與希格斯混合；$\langle\sigma\rangle=0$ 是守恆支，$\sigma$ 不取得真空期望值。混合角 $\sin\theta$ 的正負又是兩條不同分支，因為兩圈 $\beta$ 函數含有奇次項；至於超重的 $M_{\mathrm{PS}}$ 解，則是用一顆很重的伴生子，把規範統一、中微子質量與 UV 邊界條件一起接起來。


| 候選伴生粒子分支 | 精確存活走廊 / 關鍵實測數值 | 最終判決 | 關鍵物理機制與殺手通道 |
| :--- | :--- | :---: | :--- |
| **1. `95 GeV` 輕伴生子**<br>（破缺混態 ＋ $\mathbb{Z}_2$ 守恆） | 破缺支 $N=2048$ 得 **`0`** 個穩定點；守恆支雖在 $\lambda_{h\sigma} \in [0.295315, 0.296540]$ 過 RGE，但 `global_ew_vac_ok = false` | **雙雙出局** | 破缺支受 Cauchy 交錯給負 $\Delta\lambda_{\mathrm{tree}} < 0$；守恆支違反 $T = 0$ 全局電弱真空（需 $m_\sigma > \mathbf{114.34}\,\mathrm{GeV}$！） |
| **2. `150–500 GeV` 破缺混態** | `500 GeV (+0.22)`：$\sigma_{hh} = \mathbf{55.95}\,\mathrm{fb}$ vs 上限 `25.00 fb`；$\sigma_{ZZ} = \mathbf{49.14}\,\mathrm{fb}$ vs 上限 `50.00 fb` | **遭 LHC 排除** | $200\text{--}300\,\mathrm{GeV}$ 撞死 $\mu_H$（$\chi^2_{\mathrm{IR}} = 22\text{--}163$）；`500 GeV` 遭直接雙希格斯共振超標 $2.2\times$ 直接排除！ |
| **3. `750–3000 GeV` 掃描（`results/w8_2_sm_bsm_scan/tables.txt` 的外部表 1A 求根；主推薦 `750–1500 GeV`）**<br>（對撞機黃金獵區） | `750 GeV (+0.1475)`：$\sigma_{hh} = \mathbf{3.2527}\,\mathrm{fb}$ (`< 12`)、$\sigma_{ZZ} = \mathbf{3.4844}\,\mathrm{fb}$ (`< 15`)；<br>`1000 GeV (+0.1100)`：$\sigma_{hh} = \mathbf{0.4035}\,\mathrm{fb}$ (`< 7`)、$\sigma_{ZZ} = \mathbf{0.5057}\,\mathrm{fb}$ (`< 10`)；<br>`1500 GeV (+0.0750)`：$\sigma_{hh} = \mathbf{0.0692}\,\mathrm{fb}$、$\sigma_{ZZ} = \mathbf{0.0912}\,\mathrm{fb}$ | **全門檻存活** | 緊貼雙曲線 $m_\sigma \lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ <!-- num-ok -->；以 $1000\,\mathrm{GeV}$ 精確走廊為例：`+1` 支 $[0.109000, 0.112512]$、`-1` 支 $[0.111157, 0.114835]$；極窄寬度 $\Gamma/m_\sigma \approx 1\%$，專待 Run-3 完整版與 HL-LHC 直接檢驗！ |
| **4. `10^8–1.11e11 GeV` 超重伴生子**<br>（Pati–Salam / Seesaw 橋） | `1.00e10 GeV (y_nu=0)`：$\lambda_{h\sigma} \in [0.195387, 0.204869]$ 全綠；<br>`PS3_bridge` $M_{\mathrm{PS}} = 1.110\times 10^{11}\,\mathrm{GeV}$ 臨界 $m_t^{\max}$：$\alpha_s = 0.1180 \to \mathbf{172.175901}$ (`-1.36σ`)、$\alpha_s = 0.1189 \to \mathbf{172.501843}$ (`-0.24σ`)、$\alpha_s = 0.1195 \to \mathbf{172.719181}$ (`+0.51σ`) | **聯合 $1\sigma$ 存活** | **一石三鳥**：同一顆位於 $M_{\mathrm{PS}}$ 的超重單態同時將三條規範力精準統一至 `0.06%` <!-- num-ok -->、賦予 $N_R$ 質量透過 Seesaw 壓出 $0.05\,\mathrm{eV}$ 中微子，並在懸崖邊把希格斯真空穩穩送進 `v0.7` UV 島！ |

### 9.3.2 視角大翻轉：負門戶基準解 `Neg-1000`（$1000\,\mathrm{GeV}, \sin\theta = -0.1125$）裡的「$\sigma$ 生出希格斯」！

將全綠存活點 `Neg-1000`（`v_sigma = 1656.2523 GeV`、`lam_h = 0.231843`、`lam_hs = -0.134913`、`lam_s = 0.1800`、`lam_h_UV1 = 0.494751`、`lam_h_UV2 = 0.516664`）代回原始裸質量平方公式 $m_{H,0}^2 = -\lambda_h v^2 - \lambda_{h\sigma} v_\sigma^2$ 與 $m_{\sigma,0}^2 = -\lambda_\sigma v_\sigma^2 - \lambda_{h\sigma} v^2$，得到一個清楚的代數結果 <!-- num-ok -->：
* **單態 $\sigma$ 的裸質量平方為負**：$m_{\sigma,0}^2 = -(696.8\,\mathrm{GeV})^2 < 0$（它才是宇宙冷卻時主動破缺的唯一原動機！）； <!-- num-ok -->
* **希格斯的裸質量平方卻是正的**：$m_{H,0}^2 = +(596.7\,\mathrm{GeV})^2 > 0$（原本是一個完全穩定的普通碗底，根本沒有墨西哥帽！）； <!-- num-ok -->
* 當 $\sigma$ 先凝結出 $v_\sigma = 1656.2523\,\mathrm{GeV}$ 後，負門戶項 $\lambda_{h\sigma} v_\sigma^2 = -370{,}090\,\mathrm{GeV}^2$ 硬把希格斯有效質量平方拉翻為 $-14{,}055\,\mathrm{GeV}^2 < 0$，這才長出 $v = 246.22\,\mathrm{GeV}$ 電弱真空！ <!-- num-ok -->

這代表在 `Neg-1000` 的數學世界裡，**與其說 $\sigma$ 是希格斯的伴生粒子，不如說 $125.11\,\mathrm{GeV}$ 希格斯反而是交界幾何單態 $\sigma$ 拖出水面的伴生影子！**

---

## 9.4 Q3 $\to$ Q2 早期宇宙電弱相變流水線：0D $\to$ 1D $\to$ 3D $D_6$ 氣泡壁（`v0.8`）

在第五章（`v0.7` 硬牆 2）我們於 $16V$ Callias 零模實證了非平衡 CP 手性淬火；要讓整個早期宇宙真正「脫離熱平衡」完成電弱重子生成，就需要一場**強一級電弱相變（Strong FOPT，$v_c / T_c > 1$）**。`cw8_fopt_potential.rs` 與 `cw8_d6_fopt.rs` 沿著 **Q3（Daisy 有效勢）$\to$ 1D $O(3)$ 成核 $\to$ Q2（3D $D_6$ 氣泡壁）** 完整跑通三層檢驗：

### 9.4.1 0D 含 Daisy 熱重整相變掃描（`HT+Daisy` vs. 完整 `1L-Daisy`）


先說兩個近似名詞：HT+Daisy 指在高溫展開下加上 Daisy 環圖重求和；1L-Daisy 則使用完整單圈有限溫有效勢再加上 Daisy 重求和。兩者都是早期宇宙有效勢的近似，差別在於保留了多少有限溫單圈項。

$S_3/T$ 是「成核作用量除以溫度」：$S_3$ 是 3D 歐氏空間中從假真空穿隧到真真空的臨界氣泡作用量；$S_3/T$ 越大，成核越困難，熱成核通常要求 $S_3/T \lesssim 140$，數百以上就代表強過冷或受困。表中的 $T_c$ 是兩極小等能的臨界溫度，$v_c$ 是 $T_c$ 時的真真空期望值；$v_c/T_c>1$ 表示強一級相變。

1. **TeV 破缺支的結果是 `NO_STRONG_FOPT`**：對於 `750 / 1000 GeV` 破缺存活點，正定質量行列式強制 $\lambda_{h\sigma}^2 < \lambda_h\lambda_\sigma$，在無顯式立方項下不存在兩極小樹階位能山脊，故無強一級相變。
2. **$\mathbb{Z}_2$ 守恆黃金 FOPT 窗（$m_\sigma \in [116, 125]\,\mathrm{GeV},\; \lambda_\sigma = 0.05,\; \lambda_{h\sigma} = 0.296$）**：
   此處恰好滿足「$m_\sigma > 114.34\,\mathrm{GeV}$（$T=0$ 電弱真空為真基態）」與「$\mu_\sigma^2 = \lambda_{h\sigma} v^2 - m_\sigma^2 > 0$（$m_\sigma < 133.96\,\mathrm{GeV}$ 存在兩步相變山脊）」 <!-- num-ok -->，隨降溫發生兩步相變 $(0,0) \to (0, w_s(T)) \to (v(T), 0)$：

| 基準點 | 退化溫度 $T_c\;[\mathrm{GeV}]$ | $v_c\;[\mathrm{GeV}]$ | $v_c / T_c$ (`HT+Daisy`) | $v_c / T_c$ (`1L-Daisy`) | 1D 成核與過冷診斷（外部表 3） |
| :--- | ---: | ---: | ---: | ---: | :--- |
| **golden `116 GeV`** | `64.081` | `226.446` | **`3.5337`** | `0.0000` *(1L 假真空更低)* | 無 $S_3/T = 140$ 根（強過冷受困） |
| **golden `118 GeV`** | `88.683` | `201.273` | **`2.2696`** | **`3.7288`** | $S_3/T_{\mathrm{ref}} = 10867.2715$、Derrick **`1.00014`**（受困） |
| **golden `120 GeV`** | `106.951` | `172.322` | **`1.6112`** | **`2.3398`** | $S_3/T_{\mathrm{ref}} = 2572.0548$、Derrick **`1.00053`**（受困） |
| **golden `122 GeV`** | `121.940` | `137.140` | **`1.1247`** | **`1.8398`** | $S_3/T_{\mathrm{ref}} = 739.2012$、Derrick **`1.00010`**（受困） |
| **golden `125 GeV`** | `139.594` | `49.973` | `0.3580` | `1.4740` | **唯一熱成核根**：$T_n = \mathbf{136.8893}\,\mathrm{GeV}$、$v_n/T_n = \mathbf{0.5414}$、$S_3/T_n = \mathbf{140.0000}$、Derrick **`1.00022`**、$\alpha_{\mathrm{GW}} = \mathbf{0.002460}$、$\beta/H_n = \mathbf{9935.45}$ |

### 9.4.2 兩項重要結果（No-Go 榮譽榜第 7 條）

1. **經典「強過冷受困（Vacuum Trapping）」精準復現**：1D 徑向打靶以 $10^{-4}$ 精度通過 3D Derrick 維里鎖（Derrick 定理的尺度變分檢核）（$T_{\mathrm{kin}}/(-3 U_{\mathrm{pot}}) = 1.00010\text{--}1.00053$），同時顯示：在 $116\text{--}122\,\mathrm{GeV}$ 強 FOPT 點上，因 $\lambda_\sigma = 0.05$ 偏小導致假真空距離原點極遠，$S_3(T)/T$ 全程高於 `720 >> 140`，宇宙會受困於假真空無法完成標準熱成核！
2. **LZ 暗物質直接探測夾擊（`v0.8.1` 精校核子約化質量）**：在 $120\,\mathrm{GeV},\; \lambda_{h\sigma} = 0.296$ 處，精校後的自旋無關核子散射截面為 **`sigma_SI = 2.1204e-43 cm²`**，仍超標 LZ 上限 **`1.3351e-47 cm²`** 逾 $1.5\times 10^4$ 倍 <!-- num-ok -->——若 $\mathbb{Z}_2$ 嚴格守恆使其充當 $100\%$ 暗物質將遭 LZ 排除（這也直接呼應第 10 章的洞見：真實暗物質必須遠離希格斯頻帶！）。

### 9.4.3 3D $D_6$ vs. $\mathbb{Z}^3$ 體積約束 DEC 電弱氣泡壁（外部表 4）

將代表點 `122 GeV`（`T_ref = 40 GeV, R_lat = 3.2`）放入真實 3D 球腔，施加固定核心體積荷約束 $Q[h] = \sum_u V_u h_u^2 = Q_{\mathrm{init}}$ 將臨界氣泡鞍點轉為嚴格約束極小值，以投影梯度鬆弛至切向殘差 **`< 1e-7`**：

這裡的 $\mu_Q$ 是固定核心體積荷約束 $Q[h]=Q_{\mathrm{init}}$ 的拉格朗日乘子：$\mu_Q=0$ 才對應無約束的臨界鞍點，$\mu_Q<0$ 表示鬆弛解被體積荷推離鞍點，落在超臨界一側。
* **場空間主動抄近路**：擺脫 1D 單參數路徑限制（`S3_1D/T = 1088.9`）後，3D 雙場氣泡在 $(h, s)$ 平面主動彎向原點避開 $\frac{1}{2}\lambda_{h\sigma} h^2 s^2$ 高山，使 `D6`（$V = 1{,}727$）歐氏作用量降至 **`S3_DEC/T = 405.9378`**（`rel_to_1d = -0.6272`、`grad_res = 9.880e-8`），對照 `Z3`（$V = 1{,}791$）為 **`599.6443`**（`rel_to_1d = -0.4493`、`grad_res = 9.595e-8`）；
* **多軌道球對稱診斷**：原點 D6 沿正二十面體 12 方向（單一 $I_h$ 頂點軌道）的壁能密度變異係數 `cv_5fold = 2.528e-16` 只是 $I_h$ 對稱自檢；改量 5／3／2 折三個不等價軌道共 62 方向後，`D6` 的 `cv_all = 7.760e-2` 與 `Z3` 的 `cv_all = 7.935e-2` 相當（偏離原點相子 $\mathbf{c}_\perp=[0.17,-0.23,0.31]$ 的 `D6_shift` 為 `1.292e-1`）。三組固定體積荷鬆弛皆停在非零 $\mu_Q$ 的約束極小態（`mu_Q = -0.1559`／`-0.1114`／`-0.1090`）；真正自由雙場的 1D 連續體基準為 `S3/T = 770.33`（路徑限制 `1088.9` 高出約 41%）。並已匯出 `results/vtu/w8_fopt_bubble_d6.vtu` 供 3D 賞圖！
* **約束態的正確判讀**：僅當掃描至 $Q = Q^* = 0.608057\,Q_0$ 使 $\mu_Q = 0$ 時才對應真正臨界鞍點；單點 $Q_{\mathrm{init}} = Q_0 > Q^*$ 實為超臨界約束態（故 $\mu_Q < 0$ 且 $S_3/T < 770.33$）。
* **離心 `D6_shift` 的雜訊來源**：離心 `D6_shift` 變異係數（`12.92%`）高於正方體（`7.94%`），係因粗半徑 `R_lat = 3.2`（壁寬僅約 3 個格距）下非均勻準晶胞腔體積與離散球殼取樣雜訊主導了局部壁能方差。<!-- num-ok -->


> **本章數值出處速查**：純 SM 兩圈、$O(5)$ 退化與 RGE 輸入見 `results/w8_1_singlet_rge/tables.txt` 的外部表 1–4；LHC 掃描、Sobol 漏斗與四軌存活地圖見 `results/w8_2_sm_bsm_scan/tables.txt` 的外部表 1A–4B；有限溫相變、1D 成核與 3D 氣泡壁見 `results/w8_3_d6_fopt/tables.txt` 的外部表 1–4；$M_{\mathrm{PS}}$ 與 $O(5)$ 探針見 `results/w8_4_mps_o5_probe/tables.txt` 的外部表 1–3。重跑指令與實驗條目見附錄 A。

---

## 9.5 本章 Rust 模組、Lean 4 模組 `HiggsSinglet.lean` 與科學邊界

| 模組 / 檔案 | 區域與職責 | Lean 4 模組（`HiggsSinglet.lean`，4 條純整數定理） |
| :--- | :--- | :--- |
| `cw8_higgs_inputs.rs` | 2026-12 LHC Run-3 凍結基準（SSOT）、Buttazzo 兩圈匹配、規約 I 閉合反演與 3 通道 $\chi^2_{\mathrm{IR}}$ | `convention_i_mass_matrix_identities`<br>`convention_i_tree_shift_and_cauchy_sign`<br>`convention_i_kappa_lambda_exact_cancellation` |
| `cw8_singlet_beta.rs`、`cw8_singlet_rge.rs` | 10 耦合兩圈 $\beta$、分段 RK4、$O(5)$ 精確退化、`PS3_bridge` 與精確 $s$-波么正性 | `o5_two_loop_beta_and_unitarity_identities` |
| `cw8_ewpo_sobol.rs`、`cw8_sm_bsm_scan.rs` | 3D Gray-code Sobol、1-loop EWPO、CERN YR4 直接 LHC $hh/ZZ$、$T=0$ 全局真空與 LZ 裁判 | —（由 `audit_v08_w2_unitarity_ewpo_and_corridors` 鎖死） |
| `cw8_fopt_potential.rs`、`cw8_d6_fopt.rs` | 0D `HT+Daisy` / `1L-Daisy`、1D $O(3)$ 打靶＋Derrick 鎖、3D $D_6$ vs `Z^3` DEC 氣泡壁與 `.vtu` | —（由 `audit_v08_w3_d6_fopt_bounce_and_direct_lhc` 鎖死） |

**科學邊界（三件事）**：
1. **Zone A 零行改動**：全 7 個 `cw8_*` 模組均在 Zone B，未觸碰 `sim-oracle/blind-eval`；
2. **不承諾完整宇宙重子不對稱 $\eta_B$**：`v0.8` 只交付強 FOPT 存在性、$v_c/T_c$、1D 成核、LISA（太空重力波探測）診斷與 3D 氣泡壁球對稱度；氣泡壁速與量子傳輸方程留待未來工作；
3. **路線 A 專屬能標**：本章全部 15 數量級沙漠跑動與 UV 島對接僅適用於可重整基本單態（路線 A），**不可**與下一章的維度-$5$ 翹曲重力 Radion（路線 B）無代價混搭！

---

## 9.6 讀完本章的自我檢核

1. **為什麼純標準模型接不上 `sim-v0.7.0` 的 UV 島？** —— 兩圈跑動下 $\lambda_h$ 在 `2.684523e10 GeV` 跌破零、抵達 UV 島僅剩 `-0.0115`，遠低於譜作用量要求之 `[0.455237, 0.606983]`。
2. **為什麼不能只用 $|\lambda| < 4\pi$ 當作兩圈微擾判據？** —— 因為規約 I $O(5)$ 兩圈在 $\lambda \approx 11.7981 < 4\pi$ 有一個非微擾偽固定點；必須套用精確 $s$-波么正性 $a_0^{\max} \le 1/2$ 才能斬除。 <!-- num-ok -->
3. **為什麼 `95 GeV` 與 `500 GeV` 單態出局，而 `1000 GeV`（特別是負門戶 `Neg-1000`）與 $M_{\mathrm{PS}}$ 雙雙存活？** —— `95 GeV` 受 Cauchy 交錯負位移與 $T = 0$ 全局真空雙殺；`500 GeV` 遭直接 $pp \to \sigma \to hh$ 超標 $2.2\times$ 排除；`1000 GeV` 完美全綠（且 `Neg-1000` 呈現 $\sigma$ 先凝結拖出希格斯），$M_{\mathrm{PS}}$ 則於聯合 $1\sigma$ 內一石三鳥！
4. **3D 氣泡壁的作用量下降與多軌道球對稱診斷要怎麼讀？** —— 3D 雙場鬆弛讓路徑在 $(h,s)$ 平面繞開位能山脊，`D6`／`Z3` 作用量 `405.9378`／`599.6443` 都低於 1D 路徑限制 `1088.9`（自由雙場連續體基準 `770.33`）；但三格皆處於 $\mu_Q \neq 0$ 的固定體積荷約束極小態，且 47.7% 的差距主要來自約束偏置與粗網格離散化。原點 D6 的 12 方向 `cv_5fold = 2.528e-16` 只是 $I_h$ 對稱自檢；跨 62 方向 `cv_all` 為 `7.760e-2`（`Z3` `7.935e-2`）相當，不再宣稱勝出。

> **下一章預告（第十章）**：路線 A 把 $1000\,\mathrm{GeV}$ 粒子視為「安靜的可重整基本單態」。但如果它其實是高維度規投影下來的「**自旋-$0$ 重力呼吸模（Radion，路線 B）**」呢？第十章將揮下最鋒利的 **跡反常光譜刀（`v0.9` / `v0.9.1`）**，見證我們 `H-1B` 的共形耦合 $\xi = \frac{1}{6}$ 如何把 LHC 主導排除通道從 $hh/ZZ$ 劇烈翻轉成 $gg/\gamma\gamma$，並親眼看見整個「幾何頻率聲學宇宙」如何同時收束光速上限、譜維度 $4 \to 6.32 \to 0$、費米子世代殼層與純 $R$ 牆暗物質零重疊！
