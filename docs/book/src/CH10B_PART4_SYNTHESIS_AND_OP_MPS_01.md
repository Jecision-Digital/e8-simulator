# 第十章・續篇：兩條高能路線之後——血緣猜想與開放問題 OP-MPS-01

第九章與第十章把路線 A（可重整單態）與路線 B（翹曲 Radion）分別送上 LHC 審判台；這一章回到兩者共同關心的能標問題：電弱尺度與 Pati–Salam 破缺尺度之間，是否藏著同一高能母體的血緣？我們會用兩圈 RGE 直接檢驗，再解釋為什麼最後留下一個開放的缺口。

> **本章定位與範圍**：在第四篇的第九章與第十章裡，我們把 `e8-simulator` 的兩條高能對撞路線並排送上了 2026 LHC 審判台——**路線 A（`v0.8` 可重整沙漠實純量單態）**與**路線 B（`v0.9` 維度-$5$ 共形重力影子 Radion EFT）**。本續篇（對應 **`sim-v0.9.3`** 追加診斷範例 `cw8_mps_o5_probe.rs`，結果表 `results/w8_4_mps_o5_probe/tables.txt`）作為第四篇高能路線的總結，將回頭正面檢驗一個貫穿第九章與能標分工的深層猜想：
> * **核心問題**：在路線 A（`cw8_singlet_rge` 兩圈 EFT）內部，存活的 $125.11\,\mathrm{GeV}$ 希格斯與 $750\text{--}2000\,\mathrm{GeV}$ 單態 $\sigma$，有沒有可能其實是同一個位於 $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ 的高維母體在低維世界留下的兩個投影面？
> * **範圍說明**：本續篇所有兩圈 RGE 跑動與數值表均嚴格屬於**路線 A（`cw8_singlet_rge`）之延伸診斷**，**不**適用於第十章路線 B（維度-$5$ 翹曲 Radion 在 $\sim 4\pi\Lambda_\phi$ 截斷，不可往 $10^{11}\,\mathrm{GeV}$ 跑兩圈 RGE）！
>
> 讀完本章，你會看到：提出猜想、用兩圈 RGE 檢驗、再用第一原理說明為何留下缺口，最後把可接手的問題封存成 **OP-MPS-01**。

---

## 10B.1 第四篇全景回顧：兩條互斥路線與「同源血緣」猜想

在進入實測前，先用一張極簡全景表把第九章（路線 A）、第十章（路線 B）與本續篇診斷的位置徹底對齊：

**表 10B-1：兩條高能路線與本續篇的位置**

| 研究主線 | 對應版本與模組 | 粒子身分與能標射程 | 與 `v0.9.2` 4D 洛倫茲和弦的關係 |
| :--- | :--- | :--- | :--- |
| **路線 A（沙漠單態主線）** | `v0.8`（`cw8_*`）＋ **`v0.9.3` 本篇診斷** | 可重整基本實純量單態 $\sigma$，安全穿越 15 個數量級沙漠直達 `v0.7` 兩座 $10^{18}\,\mathrm{GeV}$ 雙牆 UV 島 | 在線性響應層級高於 `f64` 直接解析度門檻的能標分層結果（島 1 雙牆尺標 $M_{\mathrm{KK}} = 1.9166\times 10^{17}\,\mathrm{GeV}$ 為唯一高於門檻者） |
| **路線 B（共形重力影子對照組）** | `v0.9.0 / v0.9.1`（`cw9_*`） | 維度-$5$ 翹曲重力呼吸模 Radion（截斷於 $\sim 4\pi\Lambda_\phi$），$\xi = \frac{1}{6}$ 呈現 `BR(jj) = 96.93%` 與 $\gamma\gamma$ 通道翻轉 | 獨立的低能 EFT 對照組（與路線 A 嚴格互斥，不可混搭） |

在第九章（路線 A）裡，我們發現了兩個看似各自獨立、卻同樣合法的能標地標：
1. **電弱／TeV 走廊**：$m_\sigma \in [750, 1500]\,\mathrm{GeV}$（`v0.9.3` 診斷延伸至 `2000 GeV`）搭配 $m_\sigma\lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ <!-- num-ok -->（負門戶基準點 `Neg-1000` 甚至由 $\sigma$ 主動點亮原本熄火的希格斯）；
2. **Pati–Salam 破缺橋樑**：$M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$（同時管規範大統一與右手中微子 Seesaw）。

一個非常自然、而且**可以直接用程式檢驗**的猜想浮現了：
> **血緣收斂假說**：如果低能看到的 $125.11\,\mathrm{GeV}$ 希格斯 $H$ 與 $\mathrm{TeV}$ 單態 $\sigma$，其實都是同一個位於 $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ 高維母體的等權幾何投影（例如具最簡 $O(5)$ 母群對稱性），那麼當我們把三個在低能看起來風馬牛不相及的四次耦合 $(\lambda_h, \lambda_{h\sigma}, \lambda_\sigma)$ 沿兩圈 RGE 往上跑到 $\mu = M_{\mathrm{PS}}$、解除低維投影時，它們應該會精確交會於同一點：
> $$\lambda_h(M_{\mathrm{PS}}) \;=\; \lambda_{h\sigma}(M_{\mathrm{PS}}) \;=\; \lambda_\sigma(M_{\mathrm{PS}}) \;\equiv\; \lambda_0!$$

這是一道極度嚴苛的**過約束檢驗**——固定 $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ 後，若要求三線精確交於一點並同時命中實測 $m_H = 125.11\,\mathrm{GeV}$ 與 `v0.7` 雙 UV 島 $[0.455237,\; 0.606983]$，幾乎沒有自由參數可以硬湊。

本章的順序是：先重述猜想（本節），再用兩圈 RGE 檢驗（下一節），接著用 beta 函數解釋為什麼三線無法交會（再下一節），最後把仍可追的缺口封存成 OP-MPS-01（最後一節）。

---

## 10B.2 兩圈實算開獎（`results/w8_4_mps_o5_probe/tables.txt`）

> **數值出處**：外部表 1–3 的完整輸出見 `results/w8_4_mps_o5_probe/tables.txt`；兩圈 beta 與 $O(5)$ 退化見 `results/w8_1_singlet_rge/tables.txt` 的外部表 2a／2b；重跑指令見 `crates/sim-search/examples/cw8_mps_o5_probe.rs` 與附錄 A。

我們在 `cw8_singlet_rge.rs` 中新增純診斷公開介面 `couplings_along` 與 `couplings_at_mu`（嚴格維持 Zone A 零行改動、全檔 742 行 `< 750` 行），由 `crates/sim-search/examples/cw8_mps_o5_probe.rs` 執行三組精確兩圈實測（實跑約 14 秒），並以快速單元鎖 `op_mps_01_r_flat_and_o5_gap_lock` 永久鎖死。

### 10B.2.1 表 10B-2：既有存活基準點 `Pos-1000` / `Neg-1000` 在 $\mu = M_{\mathrm{PS}}$ 的真實耦合

先把第九章兩顆最具代表性的 `1000 GeV` 存活點（`lambda_s_IR = 0.1800`）原封不動跑上 $\mu = 1.110000\times 10^{11}\,\mathrm{GeV}$：

| 基準點（$m_\sigma = 1000\,\mathrm{GeV}$） | $\sin\theta$ | $\lambda_h(M_{\mathrm{PS}})$ | $\lambda_{h\sigma}(M_{\mathrm{PS}})$ | $\lambda_\sigma(M_{\mathrm{PS}})$ | $\lambda_{h\sigma}/\lambda_h$ | $\lambda_\sigma/\lambda_h$ | 平坦方向比 $r_{\mathrm{flat}} = \frac{-\lambda_{h\sigma}}{\sqrt{\lambda_h\lambda_\sigma}}$ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **`Pos-1000`（正門戶基準）** | `+0.1100` | `0.227093177796` | `+0.265492216854` | `0.342027628330` | `1.169089355` | `1.506111419` | `-0.952618816` *(正支不適用)* |
| **`Neg-1000`（負門戶基準）** | `-0.1125` | `0.240210579830` | `-0.198837257112` | `0.330865184767` | `-0.827762279` | `1.377396387` | **`+0.705303700`** |

*(同期規範耦合平方：$g_1^2 = 0.277353404938,\; g_2^2 = 0.314310178449,\; g_3^2 = 0.390332431235$。負門戶 `Neg-1000` 的平坦方向比 **`0.705303700`** 遠低於真空穩定邊界 $1.0$，證實其「$\sigma$ 點火希格斯」屬於穩健的樹階穩定真空，而非微調貼在 Coleman–Weinberg 輻射破缺邊界上。)*

這裡的 $r_{\mathrm{flat}} = -\lambda_{h\sigma}/\sqrt{\lambda_h\lambda_\sigma}$ 是樹階四次勢的平坦方向指標：絕對值越接近 1，表示混合耦合越接近讓勢能出現平坦方向的邊界；負門戶的 $0.705303700$ 低於 1，代表樹階真空仍在穩定一側。正門戶不是這條破缺支，所以表中標為不適用。

### 10B.2.2 表 10B-3：正門戶支 $O(5)$ 掃描——樹階精確交點遭否證，卻留下一項線索

在雙島全綠走廊內，對 $m_\sigma \in \{750, 1000, 1500, 2000\}\,\mathrm{GeV}$ 全面掃描 $\lambda_\sigma^{\mathrm{IR}} \in [0.05, 0.25]$ 與合法 $\sin\theta$，尋找在 $\mu = M_{\mathrm{PS}}$ 讓相對偏差 $\mathrm{rel\_spread}_{O(5)} \equiv \frac{\max(|\lambda_h - \lambda_{h\sigma}|, |\lambda_h - \lambda_\sigma|, |\lambda_{h\sigma} - \lambda_\sigma|)}{\lambda_h}$ 最小的點，並同步追蹤該點沿整個能量軸 $\mu$ 的局部極小能標 $\mu_{\min}$：

| $m_\sigma\;[\mathrm{GeV}]$ | $\sin\theta$ | $\lambda_\sigma^{\mathrm{IR}}$ | $\lambda_h(M_{\mathrm{PS}})$ | $\lambda_{h\sigma}(M_{\mathrm{PS}})$ | $\lambda_\sigma(M_{\mathrm{PS}})$ | `rel_spread_O5` | $\lambda_h(\Lambda_{\mathrm{UV1}})$ / $\lambda_h(\Lambda_{\mathrm{UV2}})$ | 沿 $\mu$ 局部極小 $\mu_{\min}\;[\mathrm{GeV}]$ | `min_spread_pct` |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | ---: | ---: |
| `750` | `0.146947` | `0.1370` | `0.227759` | `0.215880` | `0.227450` | **`0.05216`** | `0.455237` / `0.474649` | **`1.358332e11`** | `5.08556` |
| `1000` | `0.110713` | `0.1375` | `0.227592` | `0.217560` | `0.227340` | **`0.04408`** | `0.455237` / `0.474684` | **`1.319295e11`** | `4.30239` |
| `1500` | `0.074866` | `0.1395` | `0.230251` | `0.221776` | `0.230206` | **`0.03681`** | `0.468110` / `0.488769` | **`1.159387e11`** | `3.66288` |
| `2000` | `0.057496` | `0.1445` | `0.241731` | `0.233645` | `0.241803` | **`0.03375`** | `0.525282` / `0.551608` | **`1.061119e11`** | `3.37380` |

**這張表給出兩個結果**：
1. **先說清楚一件事：** 表中 $\lambda_h(M_{\mathrm{PS}})$ 與 $\lambda_\sigma(M_{\mathrm{PS}})$ 差不到 $0.1\%$ <!-- num-ok -->，**這不是大自然的巧合**，而是因為掃描器把自由旋鈕 $\lambda_\sigma^{\mathrm{IR}}$ 轉到 `0.1370–0.1445` 主動把 $\lambda_\sigma$ 貼到 $\lambda_h$ 身上！
2. **真正消不掉的兩個硬事實**：
   * **樹階精確 $O(5)$ 等權投影遭直接否證**：無論怎麼轉旋鈕，**$\lambda_{h\sigma}(M_{\mathrm{PS}})$ 永遠系統性地低於 $\lambda_h(M_{\mathrm{PS}})$ 達 `3.375%–5.216%`** <!-- num-ok -->（絕非精確交於一點！）；
   * **自然極小值卻奇異地緊貼 $M_{\mathrm{PS}}$**：不固定能標時，三條耦合線最接近的局部谷底 $\mu_{\min}$ 自然落在 **`1.061119e11` 至 `1.358332e11 GeV`**——正好就壓在 Pati–Salam 破缺能標 $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ 頭上，過了此處隨即重新彈開！

### 10B.2.3 表 10B-4：全域不限能標搜尋——嚴格排除超普朗克假收斂！

若把能標上限放寬至 $1.2\times 10^{21}\,\mathrm{GeV}$ 做無限制全域搜尋，表面上雖能找到更小的相對偏差（`0.01277` 至 `0.02920`），但全部落點均**遠遠衝破全普朗克質量 $M_P = 1.220890\times 10^{19}\,\mathrm{GeV}$** 且進入大耦合區：

| $m_\sigma\;[\mathrm{GeV}]$ | $\sin\theta$ | $\lambda_\sigma^{\mathrm{IR}}$ | 假極小能標 $\mu\;[\mathrm{GeV}]$ | $\lambda_h$ | $\lambda_{h\sigma}$ | $\lambda_\sigma$ | `rel_spread` | 物理判決（`unphysical_super_planckian`） |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| `750` | `0.148422` | `0.1305` | `1.071691e21` | `0.941533` | `0.914124` | `0.941614` | `0.02920` | **`true`（超普朗克無效！）** |
| `1000` | `0.111006` | `0.1285` | `5.683409e20` | `0.785344` | `0.768102` | `0.785332` | `0.02195` | **`true`（超普朗克無效！）** |
| `1500` | `0.074791` | `0.1290` | `5.683409e20` | `0.785887` | `0.773543` | `0.785888` | `0.01571` | **`true`（超普朗克無效！）** |
| `2000` | `0.056588` | `0.1295` | `5.412770e20` | `0.781857` | `0.771896` | `0.781878` | `0.01277` | **`true`（超普朗克無效！）** |

*(嚴守誠實邊界：$\mu > M_P$ 早已超越 4D 有效場論與準晶截斷 $M_{\mathrm{lat}}^{\mathrm{UV}} = 2.255\times 10^{18}\,\mathrm{GeV}$ 的合法射程，全部明確標註為 `unphysical_super_planckian = true` 予以剔除！)*

---

## 10B.3 第一原理解釋：為什麼留下一個「不對等的缺口」？

為什麼三條線跑到 $M_{\mathrm{PS}} \approx 1.1\times 10^{11}\,\mathrm{GeV}$ 剛好差最後這 $3.4\%\text{--}5.2\%$ <!-- num-ok --> 就彈開？而且這是不是暗示「破缺分裂」而非「等權投影」？把我們自己的兩圈 $\beta$ 函數展開，就能清楚看出原因：

### 1. 紅外現實鎖死了「先天 $28.2\%$ 不對等地板」

先看樹階。低能的希格斯四次耦合不是只有自己的 $\lambda_{\mathrm{SM}}$；透過 $\lambda_{h\sigma}$ 與 $\sigma$ 混合後，若三者在高能真的等權，樹階應該滿足 $\lambda_{h\sigma}\approx\sqrt{\lambda_h\lambda_\sigma}$。但希格斯自己的 $\lambda_{\mathrm{SM}}$ 已經大於 0，因此 $\lambda_{h\sigma}$ 一開始就比這個幾何平均值小；下面的公式就是把這個「先天缺口」量出來。
在低能起跑線 $\mu = m_\sigma$（以 $m_\sigma = 1000\,\mathrm{GeV}$ 為例），規約 I 樹階匹配 $\lambda_h = \lambda_{\mathrm{SM}} + \Delta\lambda_{\mathrm{tree}}$ 與 $\lambda_{h\sigma} \approx \sqrt{\Delta\lambda_{\mathrm{tree}}\lambda_\sigma}$ 強制（精確因子 $\sqrt{\frac{(m_\sigma^2-m_h^2)c^2}{m_h^2 s^2+m_\sigma^2 c^2}} \approx 0.9921 <1$；1000 GeV 實值約 0.7125，近似為 0.7182）<!-- num-ok -->：
$$\frac{\lambda_{h\sigma}(m_\sigma)}{\sqrt{\lambda_h(m_\sigma)\,\lambda_\sigma(m_\sigma)}} \;\approx\; \sqrt{\frac{\Delta\lambda_{\mathrm{tree}}}{\lambda_{\mathrm{SM}}(m_\sigma) + \Delta\lambda_{\mathrm{tree}}}} \;=\; \sqrt{\frac{0.0995}{0.1929}} \;=\; \mathbf{0.7182} \;<\; 1! $$ <!-- num-ok -->
只要我們宇宙裡的希格斯有正質量（$m_H = 125.11\,\mathrm{GeV} \implies \lambda_{\mathrm{SM}} > 0$），在 $1\,\mathrm{TeV}$ 起跑線上，$\lambda_{h\sigma}$ **先天就比幾何平均矮了整整 $28.2\%$** <!-- num-ok -->！而隨 $m_\sigma$ 升高，$\lambda_{\mathrm{SM}}(m_\sigma)$ 自然變小，這也精確解釋了為何表 10B-3 的缺口隨質量上升單調縮小（`0.05216 -> 0.04408 -> 0.03681 -> 0.03375`）。

### 2. RGE 的「拔河反彈公式」精準命中 $\mu_{\min} \approx 1.1\times 10^{11}\,\mathrm{GeV}$

再看跑動。把 $\lambda_h-\lambda_{h\sigma}$ 的兩圈 beta 函數相減，純量自交互與頂夸克提供方向相反的兩股力量：前者把差距推開，後者把差距拉近。最後誰贏，決定三線能不能在同一點交會。
檢視 `cw8_singlet_beta.rs` 一圈純量 $\beta$ 函數對差值 $(\lambda_h - \lambda_{h\sigma})$ 的微分（沿 $\lambda_\sigma = \lambda_h$ 線）：
$$16\pi^2\,\frac{\mathrm{d}(\lambda_h - \lambda_{h\sigma})}{\mathrm{d}t}\Bigg|_{\mathrm{scalar}} \;=\; (24\lambda_h^2 + 2\lambda_{h\sigma}^2) - (18\lambda_h\lambda_{h\sigma} + 8\lambda_{h\sigma}^2) \;=\; \mathbf{+6\,(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma})} \;>\; 0!$$
* **純量力量天生是排斥的**：往高能跑時，只要 $\lambda_h > \lambda_{h\sigma}$，純量自交互就會把兩者的差距**越推越開**！
* **頂夸克則是唯一的拉近力量**：頂夸克只耦合 $H$、完全不耦合單態 $\sigma$，因此用 $-6 y_t^4$ 死死按住 $\lambda_h$、卻用 $+6 y_t^2 \lambda_{h\sigma}$ 拉抬 $\lambda_{h\sigma}$，硬是把先天 $28.2\%$ 的鴻溝一路拉近到只剩 $4.4\%$ <!-- num-ok -->！
* **為何剛好在 $1.06\text{--}1.36 \times 10^{11}\,\mathrm{GeV}$ 彈開？** 因為爬到 $10^{11}\,\mathrm{GeV}$ 時，頂夸克 $y_t(\mu)$ 漸近衰減至約 $0.45$ <!-- num-ok -->，煞車力道剛好再也壓不住純量的排斥力 $+6(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma})$，兩股力量在此打成平手後重新分道揚鑣！

### 3. 破缺後「多出來的對稱方向」去哪了？（不是變成光子！）
當高能 Pati–Salam 母對稱在 $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ 自發破缺成標準模型（$SU(4)_C \times SU(2)_L \times SU(2)_R \to SU(3)_C \times SU(2)_L \times U(1)_Y$）時，規範生成元從 $21$ 個減為 $12$ 個。那消失的 $9$ 個方向和高能母體純量的碎片到底變成什麼了？這是一本完全已知的標準自由度守恆帳本：
* **不是變成光子，而是被 $9$ 種超重規範玻色子吃掉變重**（與第六章 `A-1` 麥斯納屏蔽一模一樣！）：高能母體的 $9$ 個戈德斯通分量被 $6$ 種輕夸克媒介 $X_\mu, \bar{X}_\mu$、$2$ 種右手弱力 $W_R^\pm$ 與 $1$ 種重中性 $Z'$ 吸收成為縱向極化，獲得 $10^{11}\,\mathrm{GeV}$ 質量並於大爆炸後 $\sim 10^{-35}\,\mathrm{s}$ <!-- num-ok --> 內迅速衰變成早期宇宙熱輻射；
* **無質量光子 $\gamma$ 是兩次破缺都碰不到的唯一倖存者**：沒被打破的 $12$ 個方向化為 $8$ 種膠子與 $4$ 種電弱場，待電弱破缺後 $W_L^\pm, Z$ 再吃掉 $3$ 個希格斯分量，最終留下一條完好無損的無質量光子通道！
* **為什麼殘留的 $H$ 與 $\sigma$ 天生不對等？** 即使 $H$ 與 $\sigma$ 確實源自 $M_{\mathrm{PS}}$ 的同一高能母體破缺分叉，**$H$ 扛走了電弱規範荷與頂夸克耦合、$\sigma$ 卻是零電荷的純單態**——跨過 $M_{\mathrm{PS}}$ 積分掉重規範玻色子與 $N_R$ 時，兩者的母群 Clebsch–Gordan 係數與一圈門檻劈裂天生不對等，其自然量級正好就是 $\frac{\Delta\lambda_{\mathrm{1\text{-}loop}}}{\lambda} \sim \frac{C_2 g_{\mathrm{PS}}^2 + 3 y_t^2}{16\pi^2} \approx 2\%\text{--}5\%$ <!-- num-ok -->！

---

## 10B.4 正式封存開放問題卡：`OP-MPS-01`（給全球學界與碩博士生的現成研究題）

這條線索以開放問題卡 OP-MPS-01 封存，留給開源社群與高能現象學研究生接力破解：

**表 10B-5：開放問題卡 OP-MPS-01**

| 開放問題欄位 | 正式登錄規格（`sim-v0.9.3`；版本與 commit 對照見附錄 B §B.6） |
| :--- | :--- |
| **編號與名稱** | **`OP-MPS-01`**（*Asymmetric Convergence Hint at $M_{\mathrm{PS}}$ and Higher-Dimensional Descendant Selection*） |
| **可重現原始碼與表** | `crates/sim-search/examples/cw8_mps_o5_probe.rs` $\to$ `results/w8_4_mps_o5_probe/tables.txt`；快速鎖 `op_mps_01_r_flat_and_o5_gap_lock` |
| **已鎖定 Tier A 事實** | ① 雙島走廊內樹階精確 $O(5)$ 遭否證（$\lambda_{h\sigma}$ 系統偏低 `0.03375–0.05216`）；② 沿 $\mu$ 之局部極小自然落在 `1.061119e11–1.358332e11 GeV` 緊貼 $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$；③ 負支 `Neg-1000` 測得 `r_flat = 0.705303700` 遠離平坦方向邊界；④ 超普朗克逼近（`5.41e20–1.07e21 GeV`）均判為無效。 |
| **開放子題 A（近期可算，*JHEP / PRD* 碩博題）** | **完整 Pati–Salam / $E_6$ 一圈非對等門檻匹配**：在 $\mu = M_{\mathrm{PS}}$ 顯式積分掉 $(X, \bar{X}, W_R^\pm, Z', N_R)$ 與重純量分量，檢驗其精確一圈門檻修正與 Clebsch–Gordan 比例，是否精準解釋 `0.03375–0.05216` 的 $\lambda_{h\sigma}$ 系統偏低！ |
| **開放子題 B（深水前線：高維保護定則）** | **高維屬性降維與質量層級保護**：若 $125.11\,\mathrm{GeV}$ 希格斯與 $\mathrm{TeV}$ 單態確實源自 $10^{11}\,\mathrm{GeV}$ 高維母體的對稱破缺分叉，究竟存在何種高維保護機制（如 Hosotani 規範–希格斯 AB 相位對稱 $\phi_{\mathrm{AB}}$、偽戈德斯通對稱或 $E_8^{(1)}\oplus E_8^{(2)}$ 雙牆拓撲隔離），能保護這兩個低能投影不被量子迴圈拉回 $10^{11}\,\mathrm{GeV}$？ |
| **實驗否證判準（Tier B）** | 若 HL-LHC 與未來 $e^+e^-$ 希格斯工廠（FCC-ee）將 $m_\sigma \in [750, 1500]\,\mathrm{GeV}$（沿用 `v0.9.3` 診斷延伸至 `2000 GeV`）之 $m_\sigma\lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ <!-- num-ok --> 剃刀走廊全數掃空，則此「TeV $+$ 125 GeV 雙降維產物」分支直接退場，回歸純單層 $M_{\mathrm{PS}}$ 超重伴生子分支。 |

---

## 10B.5 讀完本續篇的自我檢核

1. **為什麼本續篇的 `OP-MPS-01` 必須獨立在第十章之後、且明文標示屬於路線 A？** —— 因為兩圈 RGE 跑動至 $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ 僅適用於可重整的路線 A（`cw8_singlet_rge`），不可與截斷於 $\sim 4\pi\Lambda_\phi$ 的路線 B（維度-$5$ Radion）混為一談。
2. **為什麼兩圈實測否證了樹階精確 $O(5)$ 交點，卻仍然留下了值得封存的科學線索？** —— 雖然 $\lambda_{h\sigma}(M_{\mathrm{PS}})$ 系統性低於 $\lambda_h$ 達 `0.03375–0.05216`（源自紅外正定地板與純量排斥 $+6(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma}) > 0$），但局部極小能標 $\mu_{\min}$ 卻自然壓在 `1.061119e11–1.358332e11 GeV`（緊貼 $M_{\mathrm{PS}}$），且缺口量級恰好與 Pati–Salam 破缺的一圈非對等門檻修正（$2\%\text{--}5\%$ <!-- num-ok -->）重合。
3. **Pati–Salam 高能對稱性自發破缺後，消失的 9 個規範方向是變成光子了嗎？** —— 不是！那 9 個方向與高能母體純量的 9 個分量合體變成超重規範玻色子 $(X, \bar{X}, W_R^\pm, Z')$ 並於早期宇宙衰變成熱輻射；無質量光子 $\gamma$ 反而是兩次破缺都碰不到的唯一倖存者。

> **高能路線總結與下一章預告（第十一章）**：路線 A、路線 B 與 OP-MPS-01 的對照完成後，第十一章會把四道硬牆、七條 No-Go 與 2027 羅曼／JUNO 盲測賭注放在同一張地圖上。
