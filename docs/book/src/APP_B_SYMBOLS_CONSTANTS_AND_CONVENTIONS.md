# 附錄 B：全書符號、物理常數、凍結基準常數分區與規約 I 換算總表

> **本附錄用途**：橫跨十二章、三篇補續篇與 37 項實驗，最容易讓人看花眼的往往不是物理思想本身，而是「某個希臘字母在兩章裡意思不同」或是「不同論文對希格斯四次耦合差了一個 $2\times$ 或 $4\times$ 因子」。這篇附錄將全書的**符號防混淆對照**、**嚴格分區的物理常數表**、**規約 I vs. 主流文獻換算表**，以及**單圈衰變寬度與度規簽名約定**全部收齊於一處，隨時供查表核對！

---

## B.1 全書核心符號表（含防混淆紅線標記）

### 1. 三層正則子幾何與算符符號（CH02–CH04）

| 符號 | 精確定義 | 所屬層級 | 防混淆紅線 |
| :---: | :--- | :---: | :--- |
| $\phi,\; \bar{\phi}$ | 黃金比例 $\frac{1+\sqrt{5}}{2}$ 與伽羅瓦共軛 $-\phi^{-1}$ | L1 | 勿與純量場 $\phi(x)$ 或 Radion $\phi$ 混淆（內文皆依上下文清楚區隔） |
| $D_6 \to H_3$ | 6 維偶和整數晶格切投至 3D 二十面體準晶（點群 $I_h / 2I$） | L1 | — |
| $w_{\mathrm{cut}},\; \mathbf{c}_\perp$ | 內空間 $E_\perp$ 切投視窗半徑（正典 `0.80`）與相子偏移向量 | L1 | — |
| $g_{ij},\; S$ | Layer 1 均勻 SPD 應變度規與唯一正定平方根（$g = S^2$） | L1 | — |
| **$\psi_c(\mathbf{x})$** | **Layer 2 空間變化 ADM 共形因子**（$g_{ij} = \psi_c^4\delta_{ij} > 0$） | **L2** | **絕對不是量子波函數 $\psi(\mathbf{x})$！** 它是實數幾何尺規 |
| $R_u^{(3)}$ | 離散 3D ADM 里奇純量曲率 $-8\psi_{c,u}^{-5}(\Delta_{\mathrm{DEC}}\psi_c)_u$ | L2 | 峰值在 $\psi_c^* = \frac{5}{4} = 1.25$ |
| $\mathrm{d}_0,\; \mathrm{d}_1$ | DEC 離散梯度（$0 \to 1$ 形式）與離散旋度（$1 \to 2$ 形式） | L1–L2 | 拓撲恆等式 $\mathrm{d}_1\mathrm{d}_0 \equiv 0$ 永不破缺 |
| $\star_0, \star_1, \star_2$ | 霍奇星對角幾何權重：$V_u,\; w_{uv} = A_{uv}^*/\ell_{uv},\; \ell_f^*/A_f$ | L1–L2 | Layer 2 彎曲電導採幾何平均 $\widetilde{w}_{uv} = \psi_{c,u}\psi_{c,v} w_{uv}$ |
| **$\sigma_e,\; \ell_e,\; s_k$** | **Layer 3 內稟對數邊長** $\sigma_e = \ln\ell_e$ 與平方邊長 $s_k = \ell_{e_k}^2$ | **L3** | **勿與路線 A 實純量單態場 $\sigma(x)$ 混淆！** 邊長一律帶邊指標 $e$ |
| $G_\sigma,\; M_\sigma$ | 四面體 $3\times 3$ 內稟 Gram 矩陣與 $4\times 4$ 內法向矩陣 $M_{ij} = \nabla\lambda_i\cdot\nabla\lambda_j$ | L3 | 同時驅動 Regge 二面角與內稟正定 $P_1$ / Whitney 算符 |
| $\theta_{h,\sigma},\; \epsilon_h$ | 四面體二面角與鉸鏈邊虧角 $\epsilon_h = 2\pi - \sum_{\sigma\supset h}\theta_{h,\sigma}$ | L3 | **必須帶正負號，不可加絕對值 $\lvert\epsilon_h\rvert$** |
| $K^{(0)},\; S^{(1)}$ | 內稟 $P_1$ FEM 純量剛度與 Whitney $1$-形式馬克斯威爾旋度算符 | L3 | 永保半正定，且精確滿足 $S^{(1)}\mathrm{d}_0 \equiv 0$ |

### 2. 四階量子階梯與高能現象學符號（CH05–CH11）

| 符號 | 精確定義 | 所屬階梯 | 備註 |
| :---: | :--- | :---: | :--- |
| $\psi_u,\; \varphi_u$ | Q1 單粒子波函數與對稱體積加權態矢 $\varphi_u = \sqrt{V_u}\psi_u$ | Q1 | 嚴格機率歸一 $\sum_u \lVert\varphi_u\rVert^2 \equiv 1$ |
| $H_{\mathrm{JR}},\; \Sigma$ | 真 $8V$ Wilson–Callias 算符與第五反對易手性算符 $\mathrm{diag}(+I_{4V}, -I_{4V})$ | Q1 | 雙牆鏡像 $H_R = X H_L X$ 構成 $16V$ 系統 |
| $H_u,\; \vec{\Phi}_u,\; q_e$ | Q2 複數希格斯場、$SU(2)$ 三分量伴隨希格斯與單位四元數連桿 $q_e \in S^3$ | Q2 | 巨觀凝聚場，不要求機率歸一 |
| $X_A, P_A,\; \nu_k$ | 子區域高斯協方差矩陣與 Williamson 辛本徵值（$\nu_k \ge \frac{1}{2}$） | Q3 | 計算真空糾纏熵 $S_{\mathrm{EE}}(A)$ 與模第一定律 |
| $\mathcal{C}_{\mathrm{QG}},\; \mathcal{I}_{\mathrm{SD}}$ | BMV 糾纏度（Concurrence，Q4a）與 HMC Schwinger–Dyson 均分指標（Q4c） | Q4 | $\mathcal{C}_{\mathrm{SC}} \equiv 0$；熱平衡下 $\mathcal{I}_{\mathrm{SD}} \equiv 1$ |
| $\lambda_h, \lambda_{h\sigma}, \lambda_\sigma$ | **規約 I** 希格斯–實單態四次耦合常數（路線 A，`v0.8`） | Q3 / Q2 | 見 §B.3 完整換算表 |
| $\theta,\; \kappa_\lambda$ | 希格斯–單態混合角與三希格斯自耦合比 $\kappa_\lambda = c^3 - (v/v_\sigma)s^3$ | Q3 | $\sin\theta > 0 \Rightarrow \kappa_\lambda < 1$；$\sin\theta < 0 \Rightarrow \kappa_\lambda > 1$ |
| $\xi_4,\; \xi_3$ | 共形曲率耦合常數：4D $\xi_4 = \frac{1}{6}$、3D $\xi_3 = \frac{1}{8}$ | L2 / Q3 | 同時出現於 4D/3D 雙維離散 Weyl 與 PS-3 UV 鎖（`H-1B`）與 `v0.9` 無鬼 Radion（$Z^2 \equiv 1$） |
| $\Lambda_\phi,\; \gamma,\; Z^2$ | 路線 B Radion 衰變常數、比值 $\gamma = v/\Lambda_\phi$ 與動能無鬼判別式 | Q3 (EFT) | 截斷於 $\sim 4\pi\Lambda_\phi$，與路線 A 嚴格互斥 |
| $d_s(\Lambda),\; \alpha(d_\perp)$ | 譜維度 $\mathrm{d}\ln\mathcal{Z}/\mathrm{d}\ln\Lambda$ 與高維重力影子歸一化 $\sqrt{\frac{d_\perp}{2(d_\perp+2)}}$ | Q3 | $d_\perp = 3$ 對應 $D_6 \to H_3$ 內空間 $E_\perp$ |
| $r_{\mathrm{flat}},\; \mathrm{rel\_spread}_{O(5)},\; \mu_{\min}$ | 路線 A 母群收斂診斷：$r_{\mathrm{flat}} = -\lambda_{h\sigma}/\sqrt{\lambda_h\lambda_\sigma}$、$O(5)$ 三耦合相對散度與其沿 $\mu$ 的局部極小 | Q3 | `v0.9.3` `OP-MPS-01`（CH10B）：`Neg-1000 r_flat = 0.705303700`；最佳 `rel_spread_O5` `0.03375`–`0.05216` |

---

## B.2 全倉物理常數分區總表（凍結基準常數 vs. 探索性候選目標 vs. 2026-12 IR / UV）

為遵守憲法第 4 條「凍結基準常數（SSOT）與探索假說嚴格分區」，本表依原始碼模組清楚標出每個常數的歸屬：

### 1. 準晶與已封卷論文之凍結基準常數（`sim-core::constants::ssot_papers` & `cw7`/`cw9`）

| 常數符號 | 精確數值 | 物理意義與出處 |
| :--- | ---: | :--- |
| `PHI` ($\phi$) | `1.618033988749895` <!-- num-ok --> | 黃金比例 $\frac{1+\sqrt{5}}{2}$ |
| `OMEGA_LOG` ($\omega_{\log}$) | `13.057005` | 無參數 Pisot 對數角頻率 $2\pi / \ln\phi$（完整 10 位：`13.057005211`） |
| `CANONICAL_W0` ($w_0$) | `0.80` | $D_6 \to H_3$ 內空間正典切投球半徑 |
| $\alpha_{E_8}^{(D_6)}$ | `0.02694` <!-- num-ok --> | 前期基準 [P3B] 糾纏面積律基準斜率（自適應普朗克格距黑洞面積律（`B-4`）實測 `0.027237`，差 `1.1%` <!-- num-ok -->） |
| $M_P$ | `1.22089e19 GeV` <!-- num-ok --> | 全普朗克質量 $G_N^{-1/2}$ |
| $M_{\mathrm{lat}}^{\mathrm{UV}}$ (`M_LAT_UV_GEV`) | `2.255e18 GeV` | $D_6$ 準晶紫外截斷能標（$\approx 0.926\,M_{\mathrm{Pl,red}}$ <!-- num-ok -->） |
| `M_KK_ISLAND1_GEV` / `ISLAND2` | `1.9166e17` / `3.576e17 GeV` | `cw7` 兩座動態雙牆倖存島之 KK 塔基頻 |
| `PS3_M_PS_GEV` / `PS3_M_GUT_GEV` | `1.11e11` / `1.0e16 GeV` | 前期基準 [P4] `PS-3` Pati–Salam 破缺能標與大統一能標 |
| `PS3_ALPHA_GUT_INV` ($\alpha_{\mathrm{GUT}}^{-1}$) | `41.406` | 前期基準 [P4] `PS-3` 兩圈規範統一耦合倒數（$T_i = 9,\; N_W = 81$） |
| `ISLAND1_LAMBDA_UV_GEV` / `ISLAND2` | `8.944141e17` / `1.668823e18 GeV` | `v0.8` 兩座 UV 倖存島上界能標 |
| `UV_LAMBDA_H` 視窗（$n_\nu = 1, 2, 0$） | `0.455237` / `0.509866` / `0.606983` | `H-1B` 單一譜作用量預言之希格斯四次耦合 UV 目標窗 |

### 2. 電弱與 2026-12 LHC Run-3 紅外裁判常數（`cw8_higgs_inputs.rs`, `cw8_ewpo_sobol.rs`, `cw9_radion_spectrum.rs`）

| 常數符號 | 精確數值 | 來源與用途 |
| :--- | ---: | :--- |
| `M_H_POLE_GEV` ($m_H$) | `125.11 ± 0.11 GeV` | 希格斯極點質量（Run-3 合併基準） |
| `M_T_POLE_GEV` ($m_t$) | `172.57 ± 0.29 GeV` | 頂夸克極點質量（PDG 2024–2026） |
| `M_Z_POLE_GEV` / `M_W_POLE_GEV` | `91.1876` / `80.3692 GeV` | 電弱規範玻色子極點質量 |
| `V_EW_GEV` ($v$) | `246.22 GeV` | 電弱真空期望值 |
| `ALPHA_S_MZ` ($\alpha_s(M_Z)$) | `0.1180 ± 0.0009` | 強耦合常數於 $M_Z$ |
| `ALPHA_MZ_INV` / `ALPHA_EM_0_INV` | `127.951` / `137.035999` | 電磁耦合倒數：EWPO 用 $\alpha(M_Z)$、on-shell $\gamma\gamma$ 衰變用 $\alpha(0)$ |
| `MU_H_OBS` ($\mu_H$) | `1.019 ± 0.039` | 2026 ATLAS+CMS 全球希格斯訊號強度 |
| `MU_MUMU_OBS` ($\mu_{\mu\mu}$) | `1.45 +0.37 / -0.35` <!-- num-ok --> | ATLAS Run-2+3 $H \to \mu^+\mu^-$（$4.3\sigma$ <!-- num-ok -->） |
| `KAPPA_LAM` 95% CL / `BR_INV_95_MAX` | `[-0.71, +6.1]` / `0.107` <!-- num-ok --> | 雙希格斯三線耦合與不可見衰變上限 |
| H125 3 通道精測（`cw9`） | $\kappa_g = 1.00 \pm 0.05,\; \kappa_\gamma = 1.01 \pm 0.05,\; \kappa_V = 1.01 \pm 0.03$ | 3 自由度 95% CL 門檻 $\chi^2_{H125} \le 7.815$ |
| PDG 斜交參數 ST 橢圓（$U = 0$） | $\Delta S = -0.04 \pm 0.10,\; \Delta T = +0.01 \pm 0.12,\; \rho_{ST} = 0.93$ <!-- num-ok --> | 2 自由度 95% CL 門檻 $\chi^2_{ST} \le 5.991$ <!-- num-ok --> |

### 3. $\mu = m_t$ 之標準模型費米子 $\overline{\mathrm{MS}}$ 湯川表（`cw9_acoustic_universe.rs`）

| 費米子 | $t$ | $b$ | $\tau$ | $c$ | $\mu$ | $s$ | $d$ | $u$ | $e$ | $\nu_{\mathrm{eff}}$ ($0.05\,\mathrm{eV}$ <!-- num-ok -->) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **$y_f(m_t)$** | `9.328588e-1` | `1.550000e-2` | `1.000000e-2` | `3.200000e-3` | `5.480000e-4` | `2.850000e-4` | `1.500000e-5` | `7.550000e-6` | `2.991000e-6` | `2.870000e-13` |
| **$\Delta y_f/\sigma_w$** | `0.000000` | `2.862661` | `3.011866` | `3.369007` | `3.857391` | `4.023312` | `4.698502` | `4.842409` | `5.029990` | `7.590757` |

*(其中 $t, b, \tau$ 直接取自 Buttazzo 兩圈 $\overline{\mathrm{MS}}$ 匹配 `buttazzo_msbar_at_mt`；其餘帶電費米子為標準一圈演化至 $\mu = m_t$ 之文獻值；$\nu_{\mathrm{eff}}$ 為 $0.05\,\mathrm{eV}$ <!-- num-ok --> 等效狄拉克湯川。)*

---

## B.3 勢能規約換算總表：規約 I（本模擬器；Chamseddine–Connes 勢能係數約定）vs. 主流高能文獻

高能物理論文對「希格斯 $+$ 實單態」四次勢常見三種不同係數寫法，一旦混用立刻會讓 $\beta$ 函數與么正性差上 $2\times$ 或 $4\times$！本表提供一秒無誤換算：

| 規約名稱（代表文獻） | 四次勢能寫法 $V_4(H, \sigma)$ | 與本模擬器**規約 I** 的精確換算 | 純 SM $\lambda_h(m_t)$ | $O(5)$ 退化點條件 |
| :--- | :--- | :--- | :---: | :--- |
| **規約 I（本書與 `e8-simulator` 唯一標準；Chamseddine–Connes 2012 / Buttazzo）** | $\lambda_h (H^\dagger H)^2 + \lambda_{h\sigma}(H^\dagger H)\sigma^2 + \frac{1}{4}\lambda_\sigma\sigma^4$ | $\lambda_h,\; \lambda_{h\sigma},\; \lambda_\sigma$（原樣） | `0.125988` | $\lambda_h = \lambda_{h\sigma} = \lambda_\sigma = \lambda$<br>($\beta^{(1)} = 26\lambda^2,\; \beta^{(2)} = -348\lambda^3$) |
| **規約 II（Gonderinger / Costa / Profumo 常用）** | $\lambda_H (H^\dagger H)^2 + \frac{1}{2}\lambda_{HS}(H^\dagger H)\sigma^2 + \frac{1}{4}\lambda_S\sigma^4$ | $\lambda_H = \lambda_h,\; \lambda_{HS} = 2\lambda_{h\sigma},\; \lambda_S = \lambda_\sigma$ | `0.125988` | $\lambda_H = \frac{1}{2}\lambda_{HS} = \lambda_S$ |
| **規約 III（Luo–Xiao 2003 / Machacek–Vaughn 標準歸一）** | $\frac{1}{2}\lambda_{\mathrm{LX}}(H^\dagger H)^2 + \frac{1}{2}\lambda_{m}(H^\dagger H)\sigma^2 + \frac{1}{4!}\lambda_{4}\sigma^4$ | $\lambda_{\mathrm{LX}} = 2\lambda_h,\; \lambda_m = 2\lambda_{h\sigma},\; \lambda_4 = 6\lambda_\sigma$ | `0.251976` <!-- num-ok --> | $\lambda_{\mathrm{LX}} = \lambda_m = \frac{1}{3}\lambda_4$ |

* **規約 I 下的關鍵無歧義對照式**：
  * 樹階希格斯關係：$m_h^2 = 2\lambda_h v^2$（無混合極限）；
  * 絕對真空穩定條件：$\lambda_h > 0 \;\land\; \lambda_\sigma > 0 \;\land\; \lambda_{h\sigma} > -\sqrt{\lambda_h\lambda_\sigma}$；
  * 精確樹階 $s$-波散射矩陣（$16\pi a_0$）：對角分量為 $6\lambda_h$ 與 $3\lambda_\sigma$，非對角為 $2\lambda_{h\sigma}$；$O(5)$ 本徵值為 $7\lambda, 2\lambda$，上界 $\lambda \le \frac{8\pi}{7}$；純 SM 上界 $\lambda_h \le \frac{4\pi}{3}$；
  * SM 兩圈 $\beta_{\lambda_h}^{(2)}$ 中 $g_1^4 y_t^2$ 精確係數（GUT 歸一化 $g_1 = \sqrt{5/3}\,g_Y$）：$-\frac{19}{4}\times\frac{9}{25} = \mathbf{-\frac{171}{100}}$。

---

## B.4 單圈跡反常、衰變寬度歸一化與時空簽名約定

### 1. 跡反常與單圈寬度標準歸一化（`cw9_radion_spectrum.rs`，`v0.9.1` 對標 Djouadi 教科書）
* **規範 $\beta$ 函數係數**：$b_3 = +7$（QCD，$N_f = 6$ 頂夸克以上 / 低能閾值自動由 $F_{1/2}(\tau_t)$ 補齊至 $b_3^{(5)} = 7 + \frac{2}{3} = \frac{23}{3}$）；$b_{\mathrm{EM}} = -\frac{11}{3}$（低能匹配自動給出 $c_{\gamma\gamma}/\gamma \to \frac{80}{9}$）。
* **精確單圈寬度分母**：
  $$\Gamma(\phi \to gg) = \frac{\alpha_s(m_\phi)^2\,m_\phi^3\,|c_{gg}|^2}{32\pi^3\,v^2}, \qquad \Gamma(\phi \to \gamma\gamma) = \frac{\alpha_{\mathrm{em}}(0)^2\,m_\phi^3\,|c_{\gamma\gamma}|^2}{256\pi^3\,v^2}.$$
  *(在 $m_H = 125.11\,\mathrm{GeV}$ 純 SM 極限精確還原 $\Gamma_{\mathrm{LO}}(h \to gg) \approx 0.195\,\mathrm{MeV}$ 與 $\Gamma(h \to \gamma\gamma) \approx 9.2\,\mathrm{keV}$ <!-- num-ok -->！)*
* **額外維度歸一化係數** $|\alpha(d_\perp)| = \sqrt{\frac{d_\perp}{2(d_\perp + 2)}}$：
  * $d_\perp = 1$: `0.408248290`（$\alpha^2 = 1/6$）；
  * $d_\perp = 3$: `0.547722558`（$\alpha^2 = 3/10$）；
  * $d_\perp = 6$: `0.612372436`（$\alpha^2 = 3/8$）；
  * $d_\perp = 7$: `0.623609564`（$\alpha^2 = 7/18$）。

### 2. 度規簽名與離散方向約定
* **3D 空間切片與歐氏路徑積分**：全倉 3D 空間 DEC（Layer 1–2）與 3D 內稟 Regge（Layer 3）皆採標準**歐氏正定簽名** $(+, +, +)$；4D 光子卡尺與 Pisot 鎖（`C-1`）的 4D 譜作用量亦於歐氏簽名 $(+, +, +, +)$ 下計算熱核跡 $\mathrm{Tr}\,e^{-D^2/\Lambda^2}$。
* **實時洛倫茲演化（Q1 / Q2 / Q4a–b）**：使用時間演化算符 $e^{-i H t}$（$\hbar = c = 1$ 自然單位制）；物理波數與色散關係中 $(-, +, +, +)$ 與 $(+, -, -, -)$ 物理完全等價，真正的數學障礙在於歐氏正權重 $e^{-S_E}$ 與洛倫茲複數振盪權重 $e^{+i S_L}$ 之間的符號問題（見第 8 章）。
* **有向邊與 Peierls 相位**：每條全域無向邊以嚴格升序 `[u, v]`（$u < v$）儲存；沿 $u \to v$ 之 $U(1)$ 連桿相位為 $e^{+i A_{uv}}$，反向 $v \to u$ 自動取共軛 $e^{-i A_{uv}}$，確保哈密頓量嚴格厄米！

---

## B.5 縮寫與實驗名速查

| 縮寫 | 全稱／白話 |
| :--- | :--- |
| GHY | Gibbons–Hawking–York 邊界項（廣義相對論變分的邊界補償） |
| Kuhn 四面體 | 將立方體沿主對角線切成的 6 個全等四面體 |
| BB／Armijo | Barzilai–Borwein 步長與 Armijo 線搜尋（數值最佳化的步長策略） |
| BSSN | Baumgarte–Shapiro–Shibata–Nakamura，3+1 數值相對論常用的雙曲演化系統 |
| CDT | Causal Dynamical Triangulations，因果動態三角剖分 |
| MRRR | Multiple Relatively Robust Representations，高精度對稱本徵值演算法 |
| PSI／ILL | 保羅謝勒研究所／勞厄–朗之萬研究所（超冷中子短程重力測試） |
| PDG | Particle Data Group，全球粒子物理數據彙編 |
| EWPO | Electroweak Precision Observables，電弱精測觀測量（$S$、$T$、$U$、$\Delta m_W$ 等） |
| CERN YR4 | CERN 的 LHC 希格斯截面基準報告 |
| LZ | LUX-ZEPLIN（液態氙暗物質直接探測實驗） |
| Derrick 維里鎖 | Derrick 定理的能量–尺度變分檢核 |
| LISA | 雷射干涉太空天線（太空重力波探測） |
| FCC-ee | Future Circular Collider 的電子–正電子階段 |
| Hyper-K | Hyper-Kamiokande，大型水切倫科夫中微子實驗 |
| HL-LHC | High-Luminosity LHC，高亮度升級 |
| JUNO | 江門中微子實驗 |
| DDD／DOD | Domain-Driven Design（領域驅動設計）／Data-Oriented Design（資料導向設計） |
| KK 塔 | Kaluza–Klein 塔：額外緊緻維度的離散振動模式，從 4D 看是一列越來越重的粒子（見第 10 章） |
| HT+Daisy／1L-Daisy | 早期宇宙有效勢的兩種近似：高溫展開＋Daisy 環圖重求和／完整單圈＋Daisy（見第 9 章） |
| MOTS | Marginally Outer Trapped Surface（最外層閉合陷阱面，即黑洞表觀視界；用於面積律與視界診斷） |
| 三把尺 | 第一把尺＝空間比例尺（光子／費米子）；第二把尺＝物質、核子與電磁拓撲刻度；第三把尺＝量子重力 |

---

## B.6 版本、commit 與 `VERIFIED_TREE_SHA` 對照

| 版本 | commit | `VERIFIED_TREE_SHA` | 對應正文 |
| :--- | :--- | :--- | :--- |
| `sim-v0.9.2` | `44c2d02` | `6b88622fe621bcfbbc09e0e75a70bbbb9f1f7fbf` | 第 8 章・續篇（`QG-4A`／`QG-4B`） |
| `sim-v0.9.3` | `tag sim-v0.9.3` | —（tree SHA 記錄於 annotated tag） | 第 10 章・續篇（`OP-MPS-01`） |

> 較早版本、Lean 模組變化與完整版本年表見第 12 章 §12.7；本表只列本書引用的兩個最新封板版本。

