# 第二章：統一數學語言總覽——全模擬器共用的四大數學引擎

第一章把整座交響樂廳的配置圖交到我們手上：舞台是三層正則子，演員是四階量子階梯。現在要問的是——這些演員究竟用什麼語言寫譜、用什麼節拍排練？這一章只介紹四架工具，也就是往後每一章都會反覆用到的四具數學引擎。第一次讀，不必記住所有公式；先看清每具工具解決什麼問題、什麼時候登場，需要時再翻回來查對。

> **本章學習目標**：很多讀者看到物理論文裡的 $\mathrm{d}_0, \star_1, \mathrm{Tr}\,e^{-D^2/\Lambda^2}, X_A P_A, G_\sigma, S^{(1)}\mathrm{d}_0 \equiv 0$ 就會瞬間頭暈，覺得像在讀外星語。其實整個 `e8-simulator` 橫跨 $37$ 項實驗、看似五花八門的方程式，底層真正用到的**只有四具數學引擎**。讀完本章，你將徹底看懂：
> 1. **引擎一（離散外微積分 DEC）**：為什麼不用 $(x, y, z)$ 座標軸也能定義精確的梯度、旋度、散度與拉普拉斯算子，而且天生保證光子質量精確為零（$\mathrm{d}_1\mathrm{d}_0 \equiv 0$）？
> 2. **引擎二（稀疏線性代數與譜演化）**：電腦怎麼在不爆記憶體的前提下，一口氣算出 $V = 23{,}913$ 顆頂點的量子能階，並用零堆配置的 Chebyshev 演算法精確倒轉時間？
> 3. **引擎三（辛幾何與高斯真空態）**：為什麼「空無一物的量子真空」切出一半就會長出熵？什麼是 Williamson 辛譜與模哈密頓量第一定律？
> 4. **引擎四（純內稟單純形微積分與流形更新）**：如何徹底丟掉外部空間座標，只靠每條邊的長度 $\{\ell_e\}$ 就算出 3D 體積、二面角、時空曲率，以及永不翻面的流形演化？

---

## 2.1 全景鳥瞰：四具數學引擎如何掛在三層正則子上？

在第一章我們學到：`e8-simulator` 是由「三層無尺度正則子（Layer 1–3）」乘上「四階量子階梯（Q1–Q4）」組成的。如果把正則子比喻成建築結構，那麼本章的四具數學引擎就是**工地裡所有工人共同使用的四套標準量測與施工工具**：

| 數學引擎 | 解決的物理痛點 | 核心數學物件 | 在 `e8-simulator` 中的主戰場 |
| :--- | :--- | :--- | :--- |
| **引擎一：離散外微積分（DEC）** | 在不規則準晶格上做微積分，且絕不破壞拓撲守恆律 | $k$-鏈、上邊界算子 $\mathrm{d}_0, \mathrm{d}_1$、霍奇星 $\star_0, \star_1, \star_2$ | Layer 1–2 的主力：光子卡尺（`C-1`）、原子核軌域（`C-3`）、磁單極（`M-1`）、均勻應變與潮汐（`G-1`／`G-2`）、自重力玻色星（`G-3`）、希格斯排斥救援（`H-1A`）、離散 Weyl 鎖（`H-1B`）、麥斯納屏蔽與刺蝟磁單極（`A-1`／`A-4`）、拓撲零模（`A-5`）與 3D 電弱氣泡壁 |
| **引擎二：稀疏算子與譜演化** | 避免 $O(V^3)$ 算力爆炸，精確抓取低能譜與實時量子演化 | `u32` CSR、Block Davidson、Chebyshev 展開、Jacobi-PCG、$4V \to 2V$ 手性減半 | `sim-fields::sparse`（5 檔零依賴）、光子卡尺（`C-1`）、自重力星體（`G-3`）、3D 實時光錐（`S-1`）、磁單極波包散射（`A-8`）、Virial 與塌縮相圖（`B-2`）、雙牆手性淬火 |
| **引擎三：辛幾何與高斯真空** | 把多體量子場論真空壓縮成可精確計算的協方差矩陣，量測糾纏熵 | 協方差 $(X, P)$、Williamson 辛譜 $\nu_k \ge \frac{1}{2}$、模哈密頓量 $\hat{K}_{\mathrm{mod}}$ | 高斯真空糾纏與面積律（`QG-1A`）、黑洞視界附近的量子幾何（`QG-1B`）、雙牆單點門戶（`A-7`）、雙向變係數重力與模第一定律（`B-3`）、自適應黑洞面積律（`B-4`） |
| **引擎四：內稟單純形與流形微積分** | 脫離固定座標軸做動態 Regge 重力，並防止角度／規範場更新時跑出流形 | Gram 矩陣 $G_\sigma$、內法向矩陣 $M_\sigma$、流形指數映射、Whitney $1$-形式 | Layer 3 `sim-geom::regge`、四元數更新（`A-4`）、3D 歐氏 Regge HMC（`QG-3A`）、硬牆 1 與硬牆 4（單圈 Collins） |

接下來，我們把這四具引擎一具一具拆開，從最直覺的生活畫面講到最嚴格的程式實作。

---

## 2.2 引擎一：離散外微積分（DEC）——不用座標軸也能做微積分的藝術

### 2.2.1 白話直覺：把物理量放回它「天生該住的家」

傳統數值模擬（有限差分法）的習慣，是把溫度、電場、磁場、電荷密度全部硬塞在「頂點 $(i, j, k)$」上，再用 $(f_{i+1} - f_{i-1})/(2a)$ 去硬湊導數。一旦網格不是正方體（例如我們的 $D_6 \to H_3$ 二十面體準晶），這種硬湊的導數立刻亂掉，連最基本的物理定律 $\nabla \cdot \mathbf{B} = 0$（沒有孤立磁通洩漏）與 $\nabla \times (\nabla f) \equiv 0$（靜電場旋度為零）都會出現明顯誤差，最後直接讓無質量的光子長出「假質量」！

**離散外微積分（Discrete Exterior Calculus, DEC）** 的核心哲學美得令人屏息：**每種物理量天生就住在不同維度的幾何元素上，不應該全部擠在頂點！**

| 微分形式 | 住在什麼幾何元素上？ | 物理意義（一聽就懂的例子） | 在 `e8-simulator` 裡的化身 |
| :---: | :--- | :--- | :--- |
| **$0$-形式** | **頂點（$0$-胞，Vertex $u$）** | 某一點的「純量數值」：溫度、重力勢 $\Phi_u$、波函數 $\psi_u$、希格斯場 $H_u$ | 重力勢、希格斯場、ADM 共形因子 |
| **$1$-形式** | **有向邊（$1$-胞，Edge $e = u \to v$）** | 沿著一條路徑的「線積分」：兩點之間的電壓差、規範連桿相位 $A_e = \int_u^v \mathbf{A}\cdot\mathrm{d}\mathbf{l}$ | 規範連桿與 Peierls 相位 $e^{iA_{uv}}$ |
| **$2$-形式** | **有向面（$2$-胞，Face $f$）** | 穿過一面窗戶的「面積分」：穿過多邊形面的磁通量 $F_f = \iint_f \mathbf{B}\cdot\mathrm{d}\mathbf{S}$ | 磁通量（麥斯納屏蔽、$SU(2)$ 磁通） |
| **$3$-形式** | **胞腔（$3$-胞，Cell $V_u$）** | 裝在一個房間裡的「體積分」：房間內的總電荷、總機率 $P_u = V_u \lvert\psi_u\rvert^2$ | 電荷密度、總機率 |

### 2.2.2 拓撲導數：$\mathrm{d}_0, \mathrm{d}_1$ 與永不破缺的恆等式 $\mathrm{d}_1\mathrm{d}_0 \equiv 0$

一旦把物理量放回各自的家，微積分裡最令學生頭痛的「梯度、旋度、散度」全部退化成**只做加減法（甚至不需要知道邊有多長！）的純拓撲邊界運算**：

1. **離散梯度 $\mathrm{d}_0$（$0$-形式 $\to$ $1$-形式）**：
   對一條從 $u$ 指向 $v$ 的有向邊 $e = (u \to v)$，頂點函數 $f$ 的梯度就是終點減起點：
   $$(\mathrm{d}_0 f)_{u \to v} \;=\; f_v - f_u.$$
   *(完全符合微積分基本定理 $\int_u^v \nabla f \cdot \mathrm{d}\mathbf{l} = f(v) - f(u)$，零近似誤差！)*

2. **離散旋度 $\mathrm{d}_1$（$1$-形式 $\to$ $2$-形式）**：
   對一個被邊界邊繞一圈圍起來的 $2$-面 $f$，邊上向量場 $A_e$ 的旋度就是沿著面邊界繞一圈的總和：
   $$(\mathrm{d}_1 A)_f \;=\; \sum_{e \in \partial f} \sigma_{f, e}\,A_e, \qquad \sigma_{f, e} \in \{+1, -1\}$$
   （其中 $\sigma_{f, e} = +1$ 代表邊 $e$ 與面 $f$ 的逆時針邊界同向，$-1$ 代表反向；在 `sim-geom` 中由 `decode_face_edge` 讀出）。
   *(完全符合斯托克斯定理 $\iint_f (\nabla \times \mathbf{A})\cdot\mathrm{d}\mathbf{S} = \oint_{\partial f} \mathbf{A}\cdot\mathrm{d}\mathbf{l}$！)*

3. **精確消去：為什麼 $\mathrm{d}_1 (\mathrm{d}_0 f) \equiv 0$ 精確至機器零？**
   把梯度 $A = \mathrm{d}_0 f$ 代進旋度 $\mathrm{d}_1$ 繞任何一個閉合多邊形面 $u_0 \to u_1 \to u_2 \to \dots \to u_0$ 走一圈：
   $$\big(\mathrm{d}_1(\mathrm{d}_0 f)\big)_f = (f_{u_1} - f_{u_0}) + (f_{u_2} - f_{u_1}) + \dots + (f_{u_0} - f_{u_{k-1}}) \;\equiv\; \mathbf{0}!$$
   頭尾精確相消！這代表**不管你的網格是正方體、準晶、還是歪七扭八的彎曲空間，規範變換 $A \to A + \mathrm{d}_0 \chi$ 永遠精確不改變任何一個面的磁通量 $F_f$**！這正是我們在 `C-1` 量出光子質量 $M_\gamma < 10^{-12}$、在 `A-1` 測出規範誤差 $\le 4.44\times 10^{-16}$、以及在 5V 自旋-2 重力子與同網格光速鎖（`A-2`）以同網格馬克斯威爾量出 $\|\mathrm{d}_1\mathrm{d}_0\| \approx 1.6\times 10^{-29}$ 的根本原因！

### 2.2.3 幾何尺規住在哪裡？——霍奇星算子（Hodge Star: $\star_0, \star_1, \star_2$）

剛才說 $\mathrm{d}_0, \mathrm{d}_1$ 只管「誰連著誰」（純拓撲），那「距離有多長、面積有多大、空間有沒有彎曲」這些**真實幾何資訊**藏在哪裡？答案全部集中在三組純對角的幾何權重——**霍奇星算子（Hodge Star）**：

在我們的 3D 空間裡，存在兩張彼此垂直對偶的網格：
* **原網格（Primal / Delaunay）**：頂點是準晶格點 $u$、邊是連心線 $\ell_{uv} = \|\mathbf{x}_v - \mathbf{x}_u\|$；
* **對偶網格（Dual / Voronoi）**：每個頂點 $u$ 霸佔「離自己最近的所有空間」，形成一顆凸多面體房間（Voronoi 胞腔，體積 $V_u$）；每條原邊 $(u, v)$ 垂直穿過兩顆房間之間共用的牆面（Voronoi 2-面，面積 $A_{uv}^*$）。

DEC 的霍奇星算子就是「**對偶幾何尺寸 $\div$ 原幾何尺寸**」：

$$\star_{0, u} = V_u \;\;(\text{房間體積}), \qquad \star_{1, uv} \equiv w_{uv} = \frac{A_{uv}^*}{\ell_{uv}} \;\;(\text{牆面積} \div \text{邊長}), \qquad \star_{2, f} = \frac{\ell_f^*}{A_f} \;\;(\text{對偶邊長} \div \text{原面積}).$$

* **物理直覺（為何 $w_{uv} = A_{uv}^*/\ell_{uv}$ 像電導率？）**：想像熱流或機率流從房間 $u$ 經過共用牆面流向房間 $v$——牆面面積 $A_{uv}^*$ 越大越好流、兩點距離 $\ell_{uv}$ 越遠越難流，所以「電導權重」（Cotangent / Voronoi weight）天然就是 $w_{uv} = A_{uv}^* / \ell_{uv} > 0$！
* **散度定理自檢（`voronoi_divergence_error < 1e-14`）**：對任何一顆封閉的 Voronoi 凸多面體房間，全部牆面的有號面積向量加起來必須精確為零：
  $$\sum_{v \sim u} A_{uv}^*\,\hat{\mathbf{n}}_{uv} = \mathbf{0} \quad\Longleftrightarrow\quad \sum_{v \sim u} w_{uv}\,(\mathbf{x}_v - \mathbf{x}_u) = \mathbf{0}.$$
  只要這個殘差 $< 10^{-14}$，就保證線性函數 $f(\mathbf{x}) = \mathbf{k}\cdot\mathbf{x}$ 的離散拉普拉斯精確為零（一階精確一致性），這也是我們全倉 `sim-geom` 最硬的幾何守門鎖之一！

### 2.2.4 離散拉普拉斯算符與「對稱相似變換」的數值陷阱

把拓撲 $\mathrm{d}_0$ 跟幾何 $\star_0, \star_1$ 接在一起，就誕生了全模擬器最常出現的 **離散拉普拉斯算符（Laplacian）**：
$$(-\Delta_{\mathrm{DEC}}\psi)_u \;=\; \frac{1}{V_u}\sum_{v \sim u} w_{uv}\,(\psi_u - \psi_v) \;=\; \frac{1}{V_u}\Big(D_u\,\psi_u - \sum_{v \sim u} w_{uv}\,\psi_v\Big), \qquad D_u \equiv \sum_{v \sim u} w_{uv}.$$

**關鍵數值陷阱（為什麼程式碼裡永遠出現 $\sqrt{V_u V_v}$？）**：
因為 $D_6 \to H_3$ 準晶的每個 Voronoi 房間體積 $V_u$ 並不完全相等，直接寫出來的矩陣 $L_{uv} = V_u^{-1}(D_u\delta_{uv} - w_{uv})$ **不是對稱矩陣**（$L_{uv} \neq L_{vu}$）！如果直接丟進實對稱本徵分解器會當場算出錯的結果。

**優雅的精確解法（體積權重基底變換）**：定義歸一化場矢 $\varphi_u \equiv \sqrt{V_u}\,\psi_u$，內積就變成標準歐氏內積 $\sum_u V_u \psi_u^* \chi_u = \sum_u \varphi_u^* \widetilde{\chi}_u$，而拉普拉斯算符搖身一變成**嚴格實對稱（加 $U(1)$ 磁場後嚴格厄米）半正定矩陣** $K$：
$$K_{uu} = \frac{D_u}{V_u}, \qquad K_{uv} = -\frac{w_{uv}}{\sqrt{V_u V_v}}\,e^{i\theta_{uv}} \quad (u \sim v).$$
*(註：當我們在 BMV 重力誘導量子糾纏（`QG-2A`）中解離散泊松方程 $(-\Delta_{\mathrm{DEC}})\Phi = -g\rho$ 時（$\Phi<0$ 為吸引勢，對應實碼 `cg3_self_gravity.rs`），轉換到 $\varphi$ 基底右端項**必須**乘上 $\sqrt{V_u}$，即 $K \widetilde{\Phi} = -g\sqrt{V}\rho$——忘記這個 $\sqrt{V_u}$ 就會在非均勻準晶胞腔上生出致命的假雜訊，這就是我們在 `v0.5` `QG-2A` 特別焊進憲法的測度校正！)*

---

## 2.3 引擎二：稀疏線性代數、手性減半與實時譜演化

### 2.3.1 為什麼必須從稠密矩陣跨進零依賴稀疏引擎（`sim-fields::sparse`）？

當我們把準晶球腔放大到 $R_{\mathrm{int}} = 18$（$V = 23{,}913$ 顆頂點，用於 `B-2` 驗證 Virial `0.9948`）時：
* **稠密矩陣**：儲存 $23{,}913 \times 23{,}913$ 個 `f64` 需要 **$4.57\,\mathrm{GB}$ 記憶體**，做一次完整本徵分解（$O(V^3)$）要花幾小時！
* **真實鄰居數**：在 3D Voronoi 網格裡，每顆頂點平均只連著 **$13\text{--}15$ 顆鄰居**！矩陣裡高達 **$99.94\%$ 的元素全是零**！

因此我們在 Zone A 打造了 5 個檔案、嚴格零外部依賴、零 `unsafe` 的稀疏引擎 `crates/sim-fields/src/sparse/`：

1. **緊湊 `u32` CSR 格式（`csr.rs`）**：只存非零值 `values`、欄索引 `col_idx: Vec<u32>` 與每列起點 `row_ptr: Vec<u32>`。$V = 23{,}913$ 整張矩陣只佔 **約 $4\,\mathrm{MB}$**（縮小上千倍！），做一次矩陣向量乘法 `spmv`（$O(V)$）只需不到 $1$ 毫秒！
2. **熱啟動 Jacobi-PCG（`pcg.rs`）**：解大型正定線性方程 $K x = b$（例如 `G-3` / `H-1A` / `B-2` 每一步自重力疊代的泊松方程）。共軛梯度法（CG）搭配對角預條件子 $M = \operatorname{diag}(K)$，再加上「熱啟動（拿上一輪迭代的重力勢當初猜）」，十幾步就能收斂到相對誤差 `< 1e-15`！
3. **預條件 Block Davidson / Thick-Restart Block Lanczos（`lanczos.rs`）**：
   物理上解 3d/1f 原子核軌域（萬點體相）（`C-3b`）或自重力星體基態（`G-3`），我們往往只需要最低的 $k = 1\text{--}15$ 條能階，根本不需要把 $10{,}000$ 條高能雜訊全算出來。
   * 核心直覺：把「巨大的 $V \times V$ 問題」投影到一個由殘差動態擴張的小型 Krylov 子空間（維度僅 $m \approx 30\text{--}60$）上解小矩陣本徵值；
   * 為什麼用 **Block（區塊大小 $b = 6$）**？因為 $D_6$ 準晶擁有精確的 $5$ 重（$d$-波）與 $6$ 重（$2I$ 磁單極）簡併！單向量 Lanczos 很容易漏掉簡併態，而 $b = 6$ 區塊版一次能把全部 $5$ 重或 $6$ 重簡併花瓣完美抓齊，在 $V = 10{,}489$ 上只花 **`1.166 s`**、僅佔 **`1.59 MB`** 記憶體，簡併劈裂精度達 **`9.33e-15`**！

### 2.3.2 零堆配置（zero-allocation）Chebyshev 實時演化器（`chebyshev.rs`）——為何時間反演能精準到 $10^{-14}$？

在量子力學（Q1）裡，波函數隨時間演化的精確解是矩陣指數：
$$\psi(t + \Delta t) \;=\; e^{-i H \Delta t}\,\psi(t).$$
如果用普通的歐拉法或 RK4 硬算，波函數總機率 $\sum |\psi_u|^2$ 會隨步數慢慢飄掉（破壞么正性）；而直接算稠密矩陣指數在 $V = 7{,}039$（`S-1` 光錐）又完全不可能。

**Chebyshev 多項式展開的魔法**：
先用 12 步 Lanczos 估出 $H$ 的上下譜界 $[E_{\min}, E_{\max}]$，把 $H$ 線性縮放回標準區間 $[-1, +1]$：
$$H_{\mathrm{scaled}} = \frac{H - \bar{E} I}{\Delta E}, \qquad \bar{E} = \frac{E_{\max} + E_{\min}}{2}, \qquad \Delta E = \frac{E_{\max} - E_{\min}}{2}.$$
接著利用數學上著名的 **Jacobi–Anger 精確展開式**：
$$e^{-i H \Delta t} \;=\; e^{-i \bar{E}\Delta t}\,\left[J_0(\alpha)\,T_0(H_{\mathrm{scaled}}) + 2\sum_{k=1}^{M} (-i)^k J_k(\alpha)\,T_k(H_{\mathrm{scaled}})\right], \qquad \alpha = \Delta E\,\Delta t,$$
其中 $J_k(\alpha)$ 是第一類貝索函數（在 Zone A 用純 Rust Miller 後向遞推算至 $< 10^{-14}$），$T_k$ 滿足超簡單的二項遞迴 $T_{k+1}(x) = 2x T_k(x) - T_{k-1}(x)$！

這帶來三個關鍵性質：
1. **超指數收斂**：當項數 $M$ 稍微超過 $\alpha = \Delta E\,\Delta t$ 後，$J_k(\alpha)$ 以階乘速度掉到 $< 10^{-16}$（機器精度），因此每步演化幾乎是**精確么正的**（`S-1` 去程 128 步＋回程 128 步，共 256 步，模長漂移僅 **`-3.48e-14`**！）；
2. **零堆記憶體配置（Zero-Allocation）**：所有暫存陣列都在 `ChebyshevWorkspace` 裡事先配好，時間步進內圈 **0 次 `malloc`**，並用分離實虛陣列（SoA）做單趟 `spmv_on_complex_soa`；
3. **精確時間反演**：把 $\Delta t$ 換成 $-\Delta t$ 倒著走相同步數，波包就會分毫不差地縮回原點（`S-1` 測得 $2.98\times 10^{-14}$、`A-8` 磁單極波包測得 $2.33\times 10^{-15}$、`v0.7` 硬牆 2 真 $16V$ 手性淬火測得 $1.63\times 10^{-14}$）！

### 2.3.3 手性維度減半（$4V \to 2V$）與 Lean 4 證明

對於 3D 空間中的 4 分量狄拉克費米子（`C-1` 譜作用量熱核），原本的 Wilson–Dirac 矩陣 $H_W$ 維度高達 $4V \times 4V$。但我們發現存在一個精確么正變換 $U_\Sigma$（把 $\gamma_5$ 對角化），能把 $H_W$ 變成**精確塊反對角矩陣**：
$$U_\Sigma^\dagger\, H_W\, U_\Sigma \;=\; \begin{pmatrix} 0 & A^\dagger \\ A & 0 \end{pmatrix}, \qquad A \;=\; W \otimes I_2 + i K \;\in\; \mathbb{C}^{2V \times 2V}.$$
取平方後立刻變成塊對角：
$$U_\Sigma^\dagger\, H_W^2\, U_\Sigma \;=\; \begin{pmatrix} A^\dagger A & 0 \\ 0 & A A^\dagger \end{pmatrix}!$$
因為 $A^\dagger A$ 與 $A A^\dagger$ 具有完全相同的非零本徵值，我們只需要對角化一半維度（$2V \times 2V$）的矩陣，就能還原全部 $4V$ 條能階與波函數——對 $O(N^3)$ 本徵分解來說直接省下 **$2^3 = 8$ 倍算力與 $4$ 倍記憶體**！這整段塊代數已經由 `lean/E8Simulator/ChiralHalving.lean` 的 **24 條零 `sorry` 定理**完全鎖死。

---

## 2.4 引擎三：辛幾何與高斯真空態（Q3 量子糾纏熵怎麼算？）

很多非本科讀者最疑惑的問題是：**「空間裡連一顆粒子都沒有（真空），為什麼會有熵？你們的程式到底怎麼算黑洞面積律的？」**

### 2.4.1 白話直覺：把真空想像成一張由 $V$ 顆彈簧球連成的立體彈簧床

在第二量子化（Q3）裡，一個自由純量場 $\hat{\phi}(\mathbf{x})$ 放在有 $V$ 顆頂點的準晶網格上，數學上完全等價於 **$V$ 顆彼此用彈簧（矩陣 $K$）連在一起的量子簡諧振子**：
$$\hat{H}_{\mathrm{field}} \;=\; \frac{1}{2}\sum_{u=1}^V \hat{\pi}_u^2 \;+\; \frac{1}{2}\sum_{u, v = 1}^V \hat{\phi}_u\,K_{uv}\,\hat{\phi}_v.$$
雖然在基態（真空 $|0\rangle$）裡「一顆激發粒子也沒有」，但根據海森堡不確定性原理，每一顆彈簧球都在做**量子零點震動**；而且因為 $u$ 跟鄰居 $v$ 之間有彈簧 $K_{uv}$ 拉著，**左邊球往上跳的瞬間，右邊球也被拉著一起動——這就是真空裡天然存在的空間量子糾纏！**

### 2.4.2 兩塊神奇矩陣 $(X, P)$ 完整打包整個無窮維真空態

對這種二次型哈密頓量，真空基態 $|0\rangle$ 是一個**純高斯波泛函**。高斯態有一個超棒的數學性質（Wick 定理）：你不需要記住天量維度的希爾伯特空間態矢，**只需要記住兩個 $V \times V$ 實對稱正定「協方差矩陣」$X$ 和 $P$**，就能 $100\%$ 無損描述整個真空態：
$$X_{uv} \;\equiv\; \langle 0 | \hat{\phi}_u \hat{\phi}_v | 0 \rangle \;=\; \frac{1}{2}\big(K^{-1/2}\big)_{uv}, \qquad P_{uv} \;\equiv\; \langle 0 | \hat{\pi}_u \hat{\pi}_v | 0 \rangle \;=\; \frac{1}{2}\big(K^{+1/2}\big)_{uv}.$$
注意整個宇宙合起來時，$X P = \frac{1}{4} I_V$（每個簡正模都精確卡在海森堡不確定性下界 $\Delta x \Delta p = \frac{1}{2}$，所以全宇宙是純態，總熵精確為 $0$！）。

### 2.4.3 切出一顆球（子區域 $A$）$\implies$ Williamson 辛譜 $\implies$ 糾纏熵與面積律！

現在，像拿一把隱形剪刀在空間裡畫出一顆半徑 $R_A$ 的球（或黑洞視界 $r_H$），把裡面的頂點叫做區域 $A$（共 $N_A$ 顆），外面的叫區域 $B$。如果觀察者只能量測 $A$ 內部、看不見 $B$（量子力學裡叫做「對 $B$ 取偏跡」），對高斯態而言操作簡單到不可思議——**直接把 $X$ 和 $P$ 各自切出對應 $A$ 的 $N_A \times N_A$ 左上角子矩陣 $X_A, P_A$！**

神奇的事發生了：因為跨越邊界 $\partial A$ 的彈簧被剪斷了，$X_A P_A$ **不再等於 $\frac{1}{4} I_{N_A}$**！根據 **Williamson 辛對角化定理**，取乘積矩陣 $C_A = X_A^{1/2} P_A X_A^{1/2}$（對稱正定相似形，保留與 $X_A P_A$ 完全相同的實正本徵值）之開根號：
$$\nu_k \;=\; \sqrt{\mathrm{eig}_k\big(X_A^{1/2} P_A X_A^{1/2}\big)} \;\ge\; \frac{1}{2} \qquad (k = 1, \dots, N_A).$$
* **物理意義**：每個 $\nu_k$ 就是區域 $A$ 裡第 $k$ 個有效模的「海森堡不確定度」。遠離邊界、深藏球心內部的模幾乎沒跟外面糾纏，$\nu_k \approx \frac{1}{2}$；唯有**緊貼在邊界表面 $\partial A$ 上、彈簧被剪斷的模**，其 $\nu_k$ 會嚴格大於 $\frac{1}{2}$！
* **精確馮諾依曼糾纏熵公式**：
  $$S_{\mathrm{EE}}(A) \;=\; \sum_{k=1}^{N_A} s(\nu_k), \qquad s(\nu) \;\equiv\; \left(\nu + \tfrac{1}{2}\right)\ln\left(\nu + \tfrac{1}{2}\right) - \left(\nu - \tfrac{1}{2}\right)\ln\left(\nu - \tfrac{1}{2}\right).$$
  因為只有「邊界上被剪斷的彈簧」才讓 $\nu_k > \frac{1}{2}$ 貢獻非零熵，所以總糾纏熵 $S_{\mathrm{EE}}(A)$ 天然正比於邊界**表面積 $A$**（而不是體積 $V$）——這就是著名的 **糾纏面積律**（$S_{\mathrm{EE}} = \alpha\, A / a^2$）與黑洞 Bekenstein–Hawking 熵 $S_{\mathrm{BH}} = A / (4 G_N)$ 的微觀起點！

* **工程細節：IEEE-754 FP64 的精確理論地板**：
  當全系統 $A = \text{全部}$ 時，理論上 $\nu_k \equiv \frac{1}{2}$，但浮點對角化會帶來 $\delta_k \sim 10^{-15}$ 的微小正捨入誤差。把 $\nu = \frac{1}{2} + \delta$ 代入 $s(\nu)$ 會遇到對數奇異導數：
  $$s\!\left(\tfrac{1}{2} + \delta\right) \;\approx\; \delta\,(1 - \ln\delta) \;\approx\; 10^{-15} \times 35.5 \;\approx\; 3.55\times 10^{-14}\;\text{（每模）}.$$
  所以在 `A-7` 的 $N = 606$ 維雙牆純態檢驗裡，不作弊 clamp 的真實 FP64 純態熵地板正好是 $\sim 303 \times 3.55\times 10^{-14} \approx 1.1\text{--}3.0\times 10^{-11}$！在 `e8-simulator` 裡，`full_entropy` 一律照實算完整矩陣，不硬寫短路回傳 `0`；如此一來，全系統的純態熵會穩定落在這個理論地板附近。

* **精確高斯模哈密頓量第一定律（`B-3` 實測誤差 $9.5\times 10^{-9}\text{--}2.3\times 10^{-6}$）**：
  對任何微小幾何或質量微擾 $\delta K \implies (\delta X_A, \delta P_A)$，糾纏熵的一階變分精確等於模哈密頓量 $\hat{K}_{\mathrm{mod}} = -\ln\hat{\rho}_A$ 的期望值變化：
  $$\delta S_{\mathrm{EE}}(A) \;=\; \delta\langle \hat{K}_{\mathrm{mod}} \rangle \;=\; \frac{1}{2}\mathrm{Tr}\!\left(H_X\,\delta X_A + H_P\,\delta P_A\right),$$
  其中 $H_X, H_P$ 由 Williamson 辛變換反組得出（其 $2\times 2$ 代數正定性亦由 `QuantumGravity.lean` 鎖定）。這正是 Jacobson（1995）「時空熱力學 $\implies$ 愛因斯坦場方程」在離散準晶上的直接數值檢驗！

---

## 2.5 引擎四：純內稟單純形微積分與流形更新（徹底丟掉 $(x, y, z)$！）

前面三個引擎大多還建立在「頂點有一個 $(x, y, z)$ 座標」上。但一旦進入 **Layer 3 動態 Regge 量子重力**（時空本身的邊長都在自由漲落）或是 **非阿貝爾 $SU(2)$ 規範場（`A-4`）**，外部背景座標 $(x, y, z)$ 根本不再存在！我們需要第四具引擎。

### 2.5.1 流形指數更新：為什麼不能對 $SU(2)$ 或邊長做簡單加減法？

* **非阿貝爾 $SU(2)$ 連桿（`A-4` 刺蝟磁單極）**：每條邊的連桿 $U_e \in SU(2)$ 其實是一個**單位四元數 $q_e = (q_0, \mathbf{q}) \in S^3$**（住在四維單位球面上，$\|q_e\|_2 = 1$）。如果像普通數字一樣做 $q_e \leftarrow q_e - \eta g$，一步就掉出球面外了；正確做法是沿切空間李代數 $\mathfrak{su}(2)$ 做**精確指數映射**：
  $$q_e^{\mathrm{new}} \;=\; \exp(-\eta\,\mathbf{g}_e)\cdot q_e, \qquad \exp(\mathbf{v}) \equiv \left(\cos\|\mathbf{v}\|,\;\frac{\sin\|\mathbf{v}\|}{\|\mathbf{v}\|}\mathbf{v}\right) \in S^3,$$
  保證永遠嚴格停在 $SU(2)$ 群流形上、零漂移！
* **動態 Regge 邊長（`sim-geom::regge`）**：邊長 $\ell_e$ 必須嚴格為正（$\ell_e > 0$）。我們改用**對數邊長變數** $\sigma_e \equiv \ln\ell_e \in (-\infty, +\infty)$，讓 $\ell_e = e^{\sigma_e}$ 天生恆正，再用對數體積屏障 $-\mu_B \sum_\sigma \ln\det G_\sigma$ 與 Sylvester 正定檢定守住四面體絕不翻面！

### 2.5.2 從 6 條邊長到四面體幾何：概念圖景

這裡的核心觀念是：四面體的完整 3D 幾何由 6 條邊長決定，不需要外部直角座標。把邊長平方排成 $3\times 3$ 內稟 Gram 矩陣 $G_\sigma$，就能用 Sylvester 準則判斷四面體是否合法、用 $\frac{1}{6}\sqrt{\det G_\sigma}$ 得到體積；再從 $G_\sigma^{-1}$ 擴成 $4\times 4$ 內法向矩陣 $M_\sigma$，便能讀出二面角、Regge 虧角與 Schläfli 恆等式。完整矩陣推導、零消去 atan2 與數值檢核都在第 4 章 §4.2；本手冊只留下查表所需的骨架。

* **$G_\sigma$**：合法性、體積；
* **$M_\sigma$**：二面角、虧角與曲率；
* **數值鎖**：單四面體 Schläfli 殘差 2.22e-16；全域深層邊 EH 梯度吻合度 2.43e-14。

### 2.5.3 P1 FEM 與 Whitney 1-形式：架構索引

動態邊長會讓傳統 Voronoi 對偶權重翻負。第 4 章 §4.5 的作法是直接從 $G_\sigma \succ 0$ 組裝 $P_1$ 剛度 $K^{(0)}$ 與 Whitney 1-形式 $S^{(1)}$：兩者天然半正定，且精確保持 $S^{(1)}\mathrm{d}_0 \equiv 0$。這裡只記住接口與保證；完整構造、Lean 錨點與程式路徑見第 4 章 §4.5。

---

## 2.6 本章程式碼、Lean 4 錨點與稽核鎖對照總表

| 數學引擎 | 核心 Rust 檔案（Zone A / B） | 對應 Lean 4 定理（零 `sorry`） | 關鍵自動化數值鎖 |
| :--- | :--- | :--- | :--- |
| **引擎一：DEC** | `sim-geom/src/{lattice,engine,snapshot}.rs` | `MetricRuler.lean`（10 定理：含雙維離散 Weyl `discrete_weyl_edge_identity`） | 23 條幾何鎖（`voronoi_divergence_error < 1e-14`）、`A-1` 規範 $\le 4.4\times 10^{-16}$ |
| **引擎二：稀疏與手性** | `sim-fields/src/sparse/{csr,lanczos,chebyshev,pcg}.rs`、`chiral.rs` | `ChiralHalving.lean`（24 定理：$4V \to 2V$ 塊反對角與平方對偶） | `sparse_audit_locks` 4/4（`< 1e-12`）、`S-1` 時間反演 `2.98e-14`、`A-8` 時間反演 `2.33e-15` |
| **引擎三：辛幾何與熵** | `sim-search/src/suites/cqg_quantum_gravity.rs`, `cw3_self_consistent_qg.rs`, `cw4_adaptive_horizon.rs` | `QuantumGravity.lean`（`pure_gaussian_symplectic_similarity`, `symmetric_2x2_real_discriminant`） | `QG-1A` 純態歸零 `< 1e-11`、`B-3` 模第一定律 `9.5e-9..2.3e-6`、`B-4` 斜率誤差 `1.1%` |
| **引擎四：內稟單純形** | `sim-geom/src/regge/{simplex,complex,action}.rs`、`cw2_su2_monopole.rs`、`cw7_regge_collins_oneloop.rs` | `ReggeGeometry.lean`（`regular_tet_two_gram_det`, `regular_tet_schlafli_symmetry`, `whitney_tet_curl_annihilates_grad`） | `regge_golden_locks` 6/6（Schläfli `2.22e-16`）、`cw7` de Rham `3.29e-15` / `3.23e-19` |

---

## 2.7 讀完本章的自我檢核（4 句話確認你真的懂了！）

1. **為什麼 DEC 天生能守住光子零質量？** —— 因為電場／規範勢住在邊上（$1$-形式）、磁通住在面上（$2$-形式），$\mathrm{d}_1\mathrm{d}_0 \equiv 0$ 是純加減頭尾相消的拓撲恆等式，與網格形狀無關。
2. **為什麼 `e8-simulator` 的拉普拉斯矩陣裡總是出現 $\sqrt{V_u V_v}$？** —— 為了把非均勻 Voronoi 胞腔的非對稱算子，無損轉成嚴格對稱／厄米矩陣 $K$。
3. **為什麼「真空」切出一半就會長出糾纏熵？** —— 因為跨邊界 $\partial A$ 的量子零點彈簧被剪斷，讓子區域的 Williamson 辛譜出現 $\nu_k > \frac{1}{2}$ 的邊界模，總熵天然正比於邊界面積。
4. **為什麼動態 Regge 要改用對數邊長 $\sigma_e = \ln\ell_e$ 與 Whitney $1$-形式？** —— 對數邊長確保 $\ell_e > 0$ 永不翻負；Whitney $1$-形式直接吃內稟 $G_\sigma \succ 0$，永不觸發鈍角負 $\star_1$ 陷阱，且精確保留 $S^{(1)}\mathrm{d}_0 \equiv 0$。

> **下一章預告（第三章）**：手握這四具統一數學引擎後，我們將正式走進第二篇，親手把 **6 維 $D_6$ 整數晶格切投出 3D 二十面體準晶 $H_3$（Layer 1）**，再鋪上 **空間變化 ADM 共形尺規（Layer 2）**，看看二十面體群 $I_h/2I$ 究竟是怎麼施展魔法、把離散誤差從 $O(a^2)$ 一舉壓進 $O(a^4)$ 的！
