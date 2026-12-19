# 第三章：正則子 Layer 1 & 2——從 6 維 $D_6$ 準晶切投到空間變化 ADM 共形尺規

> **本章學習目標**：前面兩章我們建立了世界觀與四具數學引擎，現在正式走進 `e8-simulator` 的核心舞台——**無尺度正則子的第一層（Layer 1）與第二層（Layer 2）**。讀完本章後，你將徹底看懂：
>
> 1. **6 維切投法的真實魔法**：電腦怎麼把一張規整的 6 維整數格子 $D_6$，斜切投影成 3D 二十面體準晶 $H_3$？為什麼這座晶體天生擁有黃金比例 $\phi$ 的自相似性？
>
> 2. 群論揭秘（$O_h$ vs. $I_h$ vs. $2I$）：為什麼正方體格子 $\mathbb{Z}^3$ 一定會把 $3d$ 軌域劈成 `2+3`、讓 $2p$ 與 $1f$ 混在一起，而二十面體準晶卻在數學上**嚴格禁止** $d$-波劈裂、把旋轉誤差一口氣推進到 $O(a^4)$？
>
> 3. Layer 1 均勻應變度規（$g = S^2$）：當重力波或潮汐場把空間拉長 $4:1$ 時，為什麼不能直接硬扯頂點，而必須搭配「反變內空間視窗 $S^{-1}$」來維持物理密度 $\rho_{\mathrm{phys}} \approx 1.00$？
>
> 4. Layer 2 空間變化 ADM 共形尺規（$g_{ij}(\mathbf{x}) = \psi_c(\mathbf{x})^4\delta_{ij}$）：如何在靜止準晶點雲上長出真實的 3D 里奇曲率 $R_u^{(3)}$、為什麼 ADM 曲率必在 $\psi_c^* = \frac{5}{4}$ 達峰，以及一條純整數的**離散 Weyl 恆等式**如何同時統吃 4D（$\xi_4 = \frac{1}{6}$）與 3D（$\xi_3 = \frac{1}{8}$）？
>
> 5. **零堆配置（zero-allocation）的扁平 Voronoi 工程**：我們怎麼把 $V = 23{,}913$ 顆頂點的 3D 準晶 Voronoi 複合體壓縮到 `0.212 s` 內建完，且維持發散誤差 $< 10^{-14}$？

## 3.1 白話直覺：如何在 3D 空間造出「沒有方向偏心、又絕不塌成薄片」的完美骨架？

想像你要幫一座球形游泳池鋪設均勻的感測器陣列來量測水波：

* 方法 A（正方體網格 $\mathbb{Z}^3$）：沿著長寬高整齊排列。優點是點距極均勻；致命缺點是「東南西北」跟「對角線」天生不同，水波往斜角跑就會出現 $O(a^2)$ 變形。

* **方法 B（隨機撒點 Poisson）**：把感測器隨便撒進水裡。優點是統計平均沒有偏心方向；致命缺點是局部一定會出現「四個點幾乎貼在同一張紙上」的極扁空隙（薄片），導致微積分算子出現極端病態數值。

* 方法 C（高維切投準晶 $D_6 \to H_3$）：這是大自然在 1982 年（Shechtman 諾貝爾化學獎）展示的第三條路——先到 6 維空間排好一座絕對整齊的晶體，再用一個無理數斜率（黃金比例 $\phi$）的 3D 切片去切它！

用一個「2 維切出 1 維」的日常畫面就能秒懂切投法：

1. 在平面（2D）畫一張整齊的方格紙 $\mathbb{Z}^2$；

2. 畫一條斜率為無理數 $1/\phi$ 的斜線（代表我們的物理空間 $E_\parallel$）；

3. 沿著這條斜線上下各開出一條固定寬度的「帶狀視窗」（代表內空間視窗 $W_\perp$）；

4. 凡是掉進這條視窗裡的方格點，全部垂直投影到斜線上！

結果是：斜線上得到的點陣**永遠不會重複（非週期）**，但因為原來的 2D 方格點彼此隔開固定距離，投影後的點**既不會撞成一團、也不會空出大洞**（數學上稱為 **Delone 均勻離散集合**），而且把整串點放大 $\phi$ 倍後，竟然跟原來的結構自相似！把這個 2D $\to$ 1D 的操作升級成 **6D** $\to$ **3D**，就是我們整個模擬器的幾何母親——$D_6 \to H_3$ 二十面體準晶。

## 3.2 統一數學推導（上）：$D_6 \to H_3$ 切投、Pisot 自相似與群論特性

### 3.2.1 6 維 $D_6$ 格點與正交分解 $\mathbb{R}^6 = E_\parallel \oplus E_\perp$

6 維面心超立方晶格 $D_6$（它正好是 $E_8$ 根晶格在二十面體投影下的核心 6D 子結構）的定義極其簡潔——所有座標和為偶數的 6 維整數向量：

$$
D_6 \;=\; \left\{\,\mathbf{n} = (n_1, n_2, n_3, n_4, n_5, n_6) \in \mathbb{Z}^6 \;\middle\vert\; \sum_{i=1}^{6} n_i \equiv 0 \pmod{2}\,\right\}.
$$

我們引入黃金比例 $\phi \equiv \frac{1 + \sqrt{5}}{2} \approx 1.6180339887$ 與其伽羅瓦共軛（Galois conjugate）$\bar{\phi} \equiv -\phi^{-1} = \frac{1 - \sqrt{5}}{2} \approx -0.6180339887$，滿足 $\phi^2 = \phi + 1$。將正二十面體的 6 組對蹠頂點方向排成兩塊 $3\times 6$ 正交投影矩陣 $\Pi_\parallel$（映至我們居住的 3D 物理空間 $E_\parallel$）與 $\Pi_\perp$（映至 3D 隱藏內空間 $E_\perp$）：

$$
\mathbf{x}_\parallel(\mathbf{n}) \;=\; \Pi_\parallel\,\mathbf{n} \;\in\; E_\parallel \cong \mathbb{R}^3, \qquad \mathbf{x}_\perp(\mathbf{n}) \;=\; \Pi_\perp\,\mathbf{n} \;\in\; E_\perp \cong \mathbb{R}^3.
$$

先打個比方：把那條 2D 帶狀視窗往旁邊平移一點，切到的就是同一塊高維晶體的另一個截面——這個平移量就是「相子偏移（phason shift）」$\mathbf{c}_\perp$。而 Galois 共軛 $\bar{\phi}$ 是黃金比例的另一面：同一個整數向量在物理空間與內空間裡，分別用 $\phi$ 與 $\bar{\phi}$ 量長度；兩把尺一起出現，才會讓下面的二次型精確落在整數上。

這組投影具有一條極優雅的 $\mathbb{Q}(\sqrt{5})$ 純整數 Galois 跡二次型恆等式（已由 `PisotPeriodicity.lean` 鎖定）：

$$
4\left(\Vert\mathbf{x}_\parallel\Vert^2 + \Vert\mathbf{x}_\perp\Vert^2\right) \;=\; \sum_{k} \left(2 a_k^2 + 2 a_k b_k + 3 b_k^2\right) \;\in\; \mathbb{Z}_{\ge 0}.
$$


這裡 $a_k, b_k \in \mathbb{Z}$ 是 $2\mathbf{x}_\parallel$ 在二十面體整數基底下的 $\mathbb{Z}[\phi]$ 代數整數分量；上式是 $\mathbb{Q}(\sqrt{5})$ 的 Galois 域跡正整數二次型恆等式（$\phi+\bar{\phi}=1$、$\phi^2+\bar{\phi}^2=3$），**不是**原始 6D 歐氏長度平方。

現在，在內空間 $E_\perp$ 裡以相子偏移（phason shift）$\mathbf{c}_\perp \in \mathbb{R}^3$ 為中心，切出一顆半徑為 $w_{\mathrm{cut}}$（正典值 `CANONICAL_W0 = 0.80`）的球形視窗 $W_\perp$：

$$
\mathcal{P}(w_{\mathrm{cut}}, \mathbf{c}_\perp) \;=\; \Big\{\, a_0\,\mathbf{x}_\parallel(\mathbf{n}) \;\Big\vert\; \mathbf{n} \in D_6,\;\; \big\Vert\mathbf{x}_\perp(\mathbf{n}) - \mathbf{c}_\perp\big\Vert_2 \le w_{\mathrm{cut}} \,\Big\},
$$


其中歸一化尺度 $a_0 = \rho_0^{+1/3}$ 精確鎖定體積平均數密度 $\rho_0 = \frac{16\pi}{15\sqrt{5}}\,w_{\mathrm{cut}}^3 \implies \rho_{\mathrm{phys}} \equiv 1.000$（實碼 `engine.rs` 以倒數 $a_{\mathrm{norm}} = \rho_0^{-1/3}$ 傳入、於 `lattice.rs` 以 $\mathbf{x}_{\mathrm{phys}} = \mathbf{x}_{\mathrm{raw}}/a_{\mathrm{norm}}$ 實作，等價於 $\mathbf{y} = a_0\mathbf{x}_{\parallel}$）（平均每顆 Voronoi 房間體積剛好為 $1$！）。

### 3.2.2 Pisot 黃金比例自相似與 $\omega_{\log} = 13.057005211$

為什麼我們模擬器裡不斷出現一個無參數神祕數字 $\omega_{\log} = 13.057005211$？它直接來自 $D_6$ 上唯一的整數單模膨脹矩陣 $M_\phi \in GL(6, \mathbb{Z})$（$\det M_\phi = -1$）：

$$
M_\phi\Big\vert_{E_\parallel} \;=\; +\phi\,I_3, \qquad M_\phi\Big\vert_{E_\perp} \;=\; -\phi^{-1}\,I_3.
$$


這條算式說明了關鍵：

* 當你對整張 6D $D_6$ 晶格施以一次 $M_\phi$ 整數變換（雙射回 $D_6$ 自身，一顆點都不增不減！）：

  * 在我們看到的 3D 物理空間 $E_\parallel$，所有格點精確放大 $\phi$ 倍；

  * 與此同時，在隱藏的 3D 內空間 $E_\perp$，所有格點精確反方向縮小 $\phi^{-1}$ 倍！

* 換言之，把視窗半徑 $w_{\mathrm{cut}}$ 放大 $\phi$ 倍（$w_{\mathrm{cut}} \to \phi\,w_{\mathrm{cut}}$）再把物理空間歸一化回單位密度，得到的點陣與原本的點陣**精確全等**！

* 因此，任何依賴無量綱截斷尺度的物理量（如 4D 光子卡尺與 Pisot 鎖（`C-1`）的光速 $c_{\mathrm{EM}}^2(w)$ 或雙牆 3D 諧振頻率塔與兩圈 RGE（`C-2`）的對數週期振盪），在對數尺度 $\ln\Lambda$ 上必呈現精確的離散尺度不變性（DSI），其唯一無參數角頻率為：
  

  $$
  \omega_{\log} \;=\; \frac{2\pi}{\ln\phi} \;=\; \mathbf{13.057005211\dots}
  $$

  
  （`C-1` 實測 $c_{\mathrm{EM}}^2(0.80) = c_{\mathrm{EM}}^2(0.80\phi) = 0.997845$，誤差 $< 10^{-12}$！這也是 2027 年羅曼太空望遠鏡 $P(k)$ 盲測的核心鎖定頻率。）

### 3.2.3 群論特性：為什麼 $I_h / 2I$ 能把旋轉誤差從 $O(a^2)$ 壓進 $O(a^4)$？

這是離散幾何最漂亮的優勢，也是 3d/1f 類原子軌域、塞曼效應與狄拉克磁單極能在 $D_6$ 上完勝正方體 $\mathbb{Z}^3$ 的數學根源。在連續 3D 空間裡，角動量 $\ell$ 的球諧函數 $Y_{\ell m}$ 構成旋轉群 $SO(3)$ 的 $(2\ell + 1)$ 維不可約表示（能量完全簡併）。一旦把空間換成離散網格，就只能看它保留了哪個有限點群子群：

先給一個白話錨點：**不可約表示**可以想成「在某種幾何對稱下，一組不能再被拆散的駐波花瓣家族」。正方體的對稱不夠高，塞不下完整 5 朵 $d$-波花瓣，所以硬劈成 `2+3` 兩族；正二十面體的對稱夠高，剛好容得下完整的 5 朵花瓣。下表就是各角動量家族的拆分方式。

| 角動量態（維度） | 立方群 $O_h$（$\mathbb{Z}^3$，48 階）分解 | 二十面體群 $I_h$（$D_6 \to H_3$，120 階）分解 | 物理實測後果（`e8-simulator` 實證） | 
| ----- | ----- | ----- | ----- | 
| $\ell = 0$（$s$-波，1 維） | $A_{1g}(1)$ | $A_g(1)$ | 兩者皆不劈裂 | 
| $\ell = 1$（$p$-波，3 維） | $T_{1u}(3)$ | $T_{1u}(3)$ | 兩者皆不劈裂 | 
| $\ell = 2$（$d$-波，5 維） | $E_g(2) \oplus T_{2g}(3)$（強制劈成 `2+3`！） | $H_g(5)$（嚴格不可約，零劈裂！） | `C-3` 單中心：`D6` 劈裂 `< 1e-12` vs. `Z^3` 假劈裂 `0.109`；`A-6` 塞曼 `D6` 5 線等距 `0.002%`！ | 
| $\ell = 3$（$f$-波，7 維） | $A_{2u}(1) \oplus \mathbf{T_{1u}(3)} \oplus T_{2u}(3)$ | $G_u(4) \oplus T_{2u}(3)$（無 $T_{1u}$！） | `Z^3` 的 $f$-波混入 $T_{1u}$ 與 $2p$ 發生假混疊；`D6` 嚴格保持 `4+3`、群論禁絕 $2p$–$1f$ 混疊！ | 
| $j = 5/2$（磁單極旋量，6 維） | 雙覆蓋群 $2O$（48 階）：$E_{5/2}(2) \oplus G_{3/2}(4)$（`2+4`！） | 雙覆蓋群 $2I$（120 階）：$I_{5/2}(6)$（嚴格 6 重不可約！） | `M-1`（$n_D = 5$）：`D6` 6 重態劈裂 `< 1e-12` vs. `Z^3` 劈成 `2+4`（誤差大 $1.9\times 10^{13}\times$）！ | 

為什麼體相收斂直接跳到 $O(a^4)$？
在動量展開（泰勒展開）離散拉普拉斯算符時，破壞球對稱性的最低階各向異性張量出現在四階（$k_x^4 + k_y^4 + k_z^4$，對應 $\ell = 4$ 立方諧波，產生 $O(a^2 k^4)$ 誤差）。

* 正方體群 $O_h$ 允許 $\ell = 4$ 的不變量，所以誤差死卡在 $O(a^2)$；

* 二十面體群 $I_h$ 的最低階非平庸球諧不變量要一路等到 $\ell = 6$ 才第一次出現！所有 $\ell = 2, 4$ 的各向異性張量在 $I_h$ 對稱平均下**精確歸零**，因此離散誤差直接跳兩階變成 $O(a^4)$！（在 `B-1` / `C-3b` $L = 3.0,\; V = 10{,}353$ 體相實測中，`D6` 實測冪次 $\gamma_{D_6} = 4.197$，以 $22.9\sigma$ 明顯優於 `Z^3` 的 $\gamma_{\mathbb{Z}^3} = 2.029$！）

## 3.3 統一數學推導（中）：Layer 1 均勻 SPD 應變度規（$g = S^2$）

現在把空間從「平直歐氏空間」升級到 **Layer 1：均勻常數對稱正定（SPD）應變度規** $g_{ij}$（例如一束長波長線性引力波或均勻四極潮汐場流過我們的實驗腔）。

### 3.3.1 為什麼不能只拉扯物理空間？——反變視窗 $S^{-1}$ 與換算律

給定任意 $3\times 3$ 對稱正定度規矩陣 $g = g^{\mathsf{T}} \succ 0$，它存在唯一的對稱正定平方根矩陣 $S = g^{1/2}$（滿足 $S^{\mathsf{T}} = S,\; S^2 = g$，在 `sim-geom` 中由 `MetricSqrt` 精確計算）。

物理上，度規 $g$ 意味著兩點間的真實物理距離變為 $\mathrm{d}s^2 = \mathrm{d}\mathbf{x}^{\mathsf{T}} g\,\mathrm{d}\mathbf{x} = \|S\,\mathrm{d}\mathbf{x}\|_2^2$。因此我們只要把物理座標做主動線性映射：

$$
\mathbf{y}_\parallel \;=\; S\,\mathbf{x}_\parallel,
$$


在新的 $\mathbf{y}_\parallel$ 座標裡距離就變回標準歐氏距離，可以直接拿來建絕對正定（所有 $\star_1 > 0$）的 3D Voronoi 複合體！

**但是有個致命陷阱**：如果你把物理空間沿 $x$ 軸拉長 $2$ 倍、沿 $y$ 軸壓縮 $0.5$ 倍，或者整體放大 $s$ 倍（$\det S \neq 1$），單純拉扯頂點會讓局部點密度變稀或變擠、且各方向格子密度不再均勻！

**Layer 1 的精妙解法（反變內空間視窗）**：我們同步在 3D 內空間 $E_\perp$ 施加逆變換 $S^{-1}$ 來切投視窗：

$$
\big\|S^{-1}(\mathbf{x}_\perp - \mathbf{c}_\perp)\big\|_2 \;\le\; w_{\mathrm{cut}}.
$$


因為 $\det(S)\cdot\det(S^{-1}) \equiv 1$，無論你把物理空間拉成 $4:1$（`Diagonal([2.0, 0.5, 1.0])`）或任意一般剪力張量（`General([[1.2, 0.35, -0.15], ...])`），**每個物理單位體積裡抽到的準晶點數嚴格守恆於** $\rho_{\mathrm{phys}} \approx 1.000$，且 Voronoi 散度誤差全程鎖死在 `< 1e-14`（實測 $\sim 2.3\times 10^{-15}$）！

### 3.3.2 歷史相容與標準換算律（`Conformal` vs. `Diagonal`）

在 `sim-geom` 中，`MetricBackground` 支援四種模式：`Flat`、`Conformal(s)`、`Diagonal { stretches }` 與 `General([[f64; 3]; 3])`。其中 `Conformal(s)` 保留歷史主動縮放口徑以維持既有 17 條黃金鎖，而 `Diagonal` / `General` 輸出於標準物理單位；兩者之間嚴格服從 4 條由 `MetricRuler.lean` 與 `metric_ruler_locks` 鎖死的換算律：

$$
\big(\mathbf{y}^{\mathrm{D}},\; \star_0^{\mathrm{D}},\; \star_1^{\mathrm{D}},\; \star_2^{\mathrm{D}}\big) \;=\; \left(\frac{\mathbf{x}^{\mathrm{C}}}{s},\;\; \frac{\star_0^{\mathrm{C}}}{s^3},\;\; \frac{\star_1^{\mathrm{C}}}{s},\;\; \star_2^{\mathrm{C}}\cdot s\right).
$$

在 **均勻 SPD 應變（`G-1`）與弱潮汐探針（`G-2`）** 的微弱潮汐重力波實測中，對四極應變 $S = \operatorname{diag}(1+\epsilon,\; 1-\epsilon,\; (1-\epsilon^2)^{-1})$（保體積 $\det S = 1$）在 $\epsilon \in [10^{-6}, 10^{-3}]$ 掃描 $3d$ 軌域潮汐劈裂：`D6` 展現長達 3 個數量級、誤差 `< 1%` 的精確線性潮汐響應（斜率跨 $\epsilon = 10^{-5} \to 10^{-4}$ 精準不變），而 `Z^3` 卻在零潮汐時就自帶 `> 0.05` 的巨大假底噪，根本測不到微弱重力波！

## 3.4 統一數學推導（下）：Layer 2 空間變化 ADM 共形尺規與雙維離散 Weyl

Layer 1 的度規 $g_{ij}$ 處處相等，因此黎曼曲率張量 $R^i{}_{jkl} \equiv 0$（空間還是平的，只是被均勻拉伸）。要模擬真正彎曲周遭時空的牛頓自重力玻色星與稀疏基態（`G-3`）、黑洞視界附近的量子幾何（`QG-1B`）、自適應普朗克格距黑洞面積律（`B-4`）、強曲率星核上的希格斯場與希格斯排斥救援（`H-1A`）、雙向變係數重力（`B-3`），以及 4D/3D 雙維離散 Weyl 與 Pati–Salam 高能鎖（`H-1B`）——我們進入 **Layer 2：空間變化的 ADM 共形度規**！

### 3.4.1 共形因子 $\psi_c(\mathbf{x})$、離散 3D 里奇曲率與幾何平均電導

先給一個畫面：$\psi_c(\mathbf{x})$ 像一張逐點縮放的「局部比例尺地圖」——你在地圖某一點把空間放大 $\psi_c^2$ 倍，那一點附近的真實距離也跟著放大；不同點的放大率不同，空間就長出曲率。它不是機率振幅，而是純幾何的尺度。

在廣義相對論的時間對稱初始值切片（ADM 形式）裡，3D 空間度規由單一處處為正的實數場——**ADM 共形因子** $\psi_c(\mathbf{x}) > 0$ 決定：

$$
g_{ij}(\mathbf{x}) \;=\; \psi_c(\mathbf{x})^4\,\delta_{ij}.
$$


（再次強調第一章防混層鐵律 1：$\psi_c(\mathbf{x})$ 是幾何尺規，代表該點局部空間長度被放大了 $\psi_c^2$ 倍、局部體積被放大了 $\psi_c^6$ 倍，絕不是量子波函數！）

把 $g_{ij} = \psi_c^4\delta_{ij}$ 放進我們的 DEC 複合體，三個核心幾何量瞬間落地：

1. 彎曲體積測度（$\sqrt{g} = \psi_c^6$）：
   

   $$
   \widetilde{\star}_{0, u} \;=\; \widetilde{V}_u \;=\; \psi_{c, u}^6\,V_u.
   $$

2. 彎曲邊電導（$\sqrt{g}\,g^{ij} = \psi_c^6\cdot\psi_c^{-4} = \psi_c^2$，採精確幾何平均！）：
   

   $$
   \widetilde{\star}_{1, uv} \;=\; \widetilde{w}_{uv} \;=\; \psi_{c, u}\,\psi_{c, v}\,w_{uv}.
   $$

   
   （為什麼必須用幾何平均 $\psi_{c, u}\psi_{c, v}$ 而不是算術平均 $\frac{1}{2}(\psi_{c,u}^2 + \psi_{c,v}^2)$？正是這個幾何平均，在下方創造了精確的離散 Weyl 恆等式！）

3. **精確離散 3D 里奇純量曲率（Lichnerowicz 方程）**：
   在連續體中，共形平坦 3-度規的里奇曲率精確為 $R^{(3)} = -8\,\psi_c^{-5}\nabla^2\psi_c$。直接套用 DEC 拉普拉斯算符，立刻得到每顆頂點的局域時空曲率：
   

   $$
   R_u^{(3)} \;=\; -\frac{8}{\psi_{c, u}^5}\,(\Delta_{\mathrm{DEC}}\psi_c)_u \;=\; \frac{8}{\psi_{c, u}^5\,V_u}\sum_{v \sim u} w_{uv}\,(\psi_{c, u} - \psi_{c, v}).
   $$

   * 內建幾何上界（在 $\psi_c^* = \frac{5}{4}$ 達到最高點）：對於球對稱質量源產生的共形因子 $\psi_c(r) \approx 1 + \frac{\alpha}{r}$，因為分母有 $\psi_c^5$，曲率標度函數 $f(\psi_c) = \frac{\psi_c - 1}{\psi_c^5}$ 並不是重力越強曲率越大，而是精確在 $\psi_c^* = \frac{5}{4} = 1.25$ 處達到全域最大值 $\frac{256}{3125}$ 後開始下降！這條純代數全域上界已經被 `QuantumGravity.lean` 機器證明鎖死，並在 `B-3` 雙向重力閉環裡真實觸發了星核希格斯場的回彈現象！

### 3.4.2 雙維精確離散 Weyl 恆等式（單一純整數公式統吃 4D $\xi_4 = \frac{1}{6}$ 與 3D $\xi_3 = \frac{1}{8}$！）

在彎曲時空中，一個與曲率共形耦合的純量場（如希格斯場 $H$）之作用量為：

$$
S_{\mathrm{Weyl}}[g, H] \;=\; \int \mathrm{d}^d x\,\sqrt{g}\left(\,g^{\mu\nu}\partial_\mu H\,\partial_\nu H + \xi_d\,R^{(d)}\,H^2\,\right), \qquad \xi_d \;=\; \frac{d - 2}{4(d - 1)}.
$$


在 $4\mathrm{D}$ 時空裡 $\xi_4 = \frac{1}{6}$，在 $3\mathrm{D}$ 空間切片裡 $\xi_3 = \frac{1}{8}$。當度規做任意空間變化的共形縮放 $g_{\mu\nu} \to \Omega(x)^2 g_{\mu\nu}$、同時場縮放 $H \to \Omega(x)^{-(d-2)/2}\hat{H}$ 時，連續體微積分告訴我們總作用量 $S_{\mathrm{Weyl}}$ 應該嚴格不變。

**關鍵發現（`H-1B` 與 `MetricRuler.lean`）**：在我們的離散準晶 DEC 上，只要邊電導採用上述幾何平均 $\Omega_u \Omega_v w_{uv}$，把任意一條邊 $(u, v)$ 的平方展開，就自動成立一條**無分母、零近似的純整數恆等式**：

$$
\big(\Omega_u H_u - \Omega_v H_v\big)^2 \;=\; \Omega_u\Omega_v\big(H_u - H_v\big)^2 \;+\; \Omega_u(\Omega_u - \Omega_v)H_u^2 \;+\; \Omega_v(\Omega_v - \Omega_u)H_v^2.
$$


把這條恆等式乘上 $w_{uv}$ 並對全網格所有邊求和：

* 左邊就是**平直場** $\hat{H}_u = \Omega_u H_u$ 的動能 $\sum_{u<v} w_{uv}(\hat{H}_u - \hat{H}_v)^2$；

* 右邊第一項是**彎曲空間裡的幾何平均動能** $\sum_{u<v} \Omega_u\Omega_v w_{uv}(H_u - H_v)^2$；

* 右邊後兩項合併起來，竟然**精確等於離散共形曲率項** $\sum_u \widetilde{V}_u\,\xi_d\,R_u^{(d)}\,H_u^2$（在 4D 取 $\Omega_u = \Omega_{\mathrm{4D}}(u)$ 精確配 $\xi_4 = \frac{1}{6}$；在 3D ADM 切片（度規縮放 $\Omega_{\mathrm{metric}}=\psi_c^2$）中，代入上述邊恆等式的場縮放權重為 $\Omega_{\mathrm{field},u} = \Omega_{\mathrm{metric},u}^{(3-2)/2} = \psi_{c,u}$，配體積測度 $\widetilde{V}_u = \psi_{c,u}^6 V_u$ 精確配 $\xi_3 = \frac{1}{8}$）！`MetricRuler.lean` 採用的是此恆等式清分母後的等價代數形式。

**實測精度**：在 `H-1B` 實測中，4D 離散 Weyl 相對誤差 **`2.622e-15`**、3D ADM 切片離散 Weyl 相對誤差 **`5.815e-15`**——不是 $O(a^2)$ 近似，而是直達 IEEE-754 雙精度機器零！而且正是這個 $\xi_4 = \frac{1}{6}$，將在第 10 章（`v0.9`）直接與高維重力影子（Radion）無鬼態條件 $Z^2 \equiv 1$ 精準合流！

### 3.4.3 雙向變係數普朗克剛度（`B-3` 閉環升級）

當希格斯場 $h_u$ 與曲率存在非最小耦合 $\xi R h^2$ 時，有效普朗克質量平方會隨空間位置改變：$M_{P,\mathrm{eff}}^2(u) = M_P^2(1 - \eta h_u^2)$。在 Layer 2 中只需把泊松算符的邊權重升級為局部算術平均剛度 $\mu_{uv} = \frac{1}{2}(\mu_u + \mu_v)$（其中 $\mu_u = 1 - \eta h_u^2 > 0$），即可在 `B-3` 跑通「物質 $\to$ 彎曲時空 $\psi_c$ $\to$ 曲率拉扯希格斯 $h$ $\to$ 希格斯削弱普朗克剛度 $\mu_u$ $\to$ 回灌泊松方程」的完整雙向自洽閉環，並精確測得剛度崩潰塌縮臨界值 $\eta_c \in (0.15, 0.20)$！

## 3.5 Rust 工程實作：全線扁平、零堆配置的 Voronoi 引擎

對 3D 空間中上萬顆不規則準晶頂點逐一建構 3D Voronoi 凸多面體（計算每個胞腔的體積 $\star_0$、共用牆面積 $\star_1$ 與對偶 2-面 $\star_2$），如果用教科書裡常見的 `Vec<Vec<[f64; 3]>>` 巢狀動態陣列，光是數百萬次 `malloc/free` 就會把程式拖慢幾十倍。

在 `crates/sim-geom/src/lattice.rs` 中，我們打造了零外部依賴、零 `unsafe` 的**全線扁平、零堆配置的 Voronoi 引擎**（同時驅動第一階段參數搜尋與通用 `build_dec_complex`）：

1. **CSR 3D 均勻空間雜湊網格（`GRID_H = 2.75`）**：先把全部頂點放進扁平 3D 空間格子裡（$O(V)$ 預建），查詢鄰居只需掃描緊鄰格箱並搭配初篩半徑平方 `R1_SQ = 7.5` 與確定性破平手鍵 `(d2, j)`（距離相同時按索引排，保證 100% 跨平台確定性！）；遇到邊界大胞腔則自動安全回退擴大搜尋半徑。

2. **雙緩衝 `VoronoiScratch` ＋ `FlatConvexPoly`**：整顆 3D 凸多面體的所有面頂點全部扁平存進連續 `Vec<[f64; 3]>` 搭配 `face_offsets: Vec<usize>`，用一個外層可重用工作區 `VoronoiScratch` 在兩塊緩衝之間 ping-pong 切半空間——**內圈幾乎零堆記憶體配置**！

3. **三道極速微優化（保證同機逐位元不變！）**：

   * **AABB 盒拒斥**：若待切半空間完全在當前多面體外包盒外部，1 奈秒直接跳過；

   * **`!any_outside` 零寫入早退**：若多面體所有頂點都在半空間內側，連複製都不做直接保留原緩衝；

   * **5 區間無 `atan2` 蓋面排序**：切出新平面蓋面時，用象限與斜率比值直接完成逆時針排序，避開昂貴的三角函數 `atan2` 呼叫！

4. **純加法通用封裝 `snapshot_from_full_dec`**：允許 Zone B 在任意合法點雲（例如 C-1 平滑與隨機視窗探針（`B-6`）的隨機接受視窗點雲）上先建完 `FullDecComplex`，再無痛轉換為標準 `DecMeshSnapshot` 餵給整個 `sim-fields` 稀疏引擎，同時不碰既有一行 Voronoi 核心碼！

**實測效能基準（Apple M2 純單核／標準執行）**：

* $V = 10{,}489$：`build_dec_complex` 僅耗 **`0.091 s`**；

* $V = 14{,}281$（`G-3` $R_{\mathrm{int}} = 15$）：僅耗 **`0.120 s`**；

* $V = 23{,}913$（R=18 的 Virial 與塌縮相圖（`B-2`）；$R_{\mathrm{int}} = 18$）：僅耗 **`0.212 s`**；

* 所有規模下 `voronoi_divergence_error < 1e-14`、`flat_voronoi_equivalence` 3/3 與 `golden_locks` 17/17 逐位元一致！

## 3.6 本章 Lean 4 形式化錨點、自動化鎖與誠實邊界

### 1. Lean 4.36.0 機器證明錨點對照

| Lean 4 模組（零 Mathlib / 零 `sorry`） | 鎖定的核心幾何定理 | 對應 Rust 實碼 | 
| ----- | ----- | ----- | 
| **`PisotPeriodicity.lean`**（10 定理） | 6D $D_6$ 宇稱守恆、$M_\phi$ 可逆性、$(\phi, -\phi^{-1})$ 本徵作用與正交範數整數恆等式 | `sim-geom/src/lattice.rs` | 
| **`GroupRepresentations.lean`**（11 定理） | $O/I/2O/2I$ 共軛類平方和、正交歸一鎖、$I_h$ 禁 $2p$–$1f$ 混疊與 $2I$ 6 維 $j=5/2$ 不可約性 | `sim-search/src/c3_dwave.rs`, `cm1_monopole.rs` | 
| **`MetricRuler.lean`**（10 定理） | SPD 平方根 $S$ 正交協變、$T_h$ 循環置換、共形 DEC 縮放相消、**`discrete_weyl_edge_identity`**（雙維統吃 $\xi_4 = 1/6$ 與 $\xi_3 = 1/8$） | `sim-geom/src/engine.rs`, `ch1b_mexican_hat.rs` | 
| **`QuantumGravity.lean`**（部分） | `adm_ricci_peak_factorization`, `adm_ricci_peak_five_fourths`, `adm_ricci_peak_global_bound`（$\psi_c^* = 5/4$ 全域上界） | `cw3_self_consistent_qg.rs` | 

### 2. 誠實科學邊界（Tier A 實碼 vs. 物理限制）

1. **Layer 1 是嚴格零曲率應變**：`Diagonal` 與 `General` 對應空間均勻度規（$R^i{}_{jkl} \equiv 0$），只能探測長波長潮汐與各向異性，不能取代彎曲時空。

2. **Layer 2 僅限共形平坦切片**：$g_{ij}(\mathbf{x}) = \psi_c(\mathbf{x})^4\delta_{ij}$ 足以精確處理球對稱靜態星體、時間對稱黑洞初始切片與共形耦合，但還不是具有自由橫向無跡度規漲落的完整非線性動態 3D 重力——這正是我們必須在下一章引入 **Layer 3（純內稟動態 Regge）** 的原因！

3. **固定硬切點雲上的軟窗 No-Go**：`C-1` / `B-6` 實測發現，在固定硬切視窗 $w_{\mathrm{cut}}$ 上硬加確定性徑向平滑權重，會因 6D Galois 反相關反而放大 $\ln\phi$-DSI；唯有改採無權重的「隨機機率接受視窗系綜平均」（見第 7 章）才能將幾何與譜 DSI 壓低 $3.4\times / 2.4\times$。

## 3.7 讀完本章的自我檢核

1. 為什麼 3D 空間找不到五重旋轉對稱的週期晶體，卻能從 6D $D_6$ 切投出來？ —— 因為 $I_h$ 群可以在 6D 整數格子上以整數矩陣精確實現；以黃金比例 $\phi$ 斜率切出有限內空間視窗後，投影回 3D 成為處處均勻且具 $I_h/2I$ 對稱的非週期準晶。

2. 為什麼 $D_6$ 在萬點體相上能用 $O(a^4)$ 打敗正方體 $\mathbb{Z}^3$ 的 $O(a^2)$？ —— 因為 $I_h$ 群論嚴格消滅了 $\ell = 2, 4$ 的各向異性張量，最低階網格偏心要等到 $\ell = 6$ 才出現。

3. 為什麼 Layer 1 拉伸度規 $S$ 時，內空間視窗必須套上逆矩陣 $S^{-1}$？ —— 因為 $\det(S)\det(S^{-1}) = 1$，才能在任意 $4:1$ 拉伸或剪力下保持物理點密度 $\rho_{\mathrm{phys}} \approx 1.00$。

4. 為什麼 Layer 2 彎曲電導 $\widetilde{w}_{uv} = \psi_{c,u}\psi_{c,v} w_{uv}$ 必須用幾何平均？ —— 因為幾何平均讓每條邊滿足精確純整數的離散 Weyl 恆等式，一次把 4D（$\xi_4 = \frac{1}{6}$）與 3D（$\xi_3 = \frac{1}{8}$）共形不變性鎖死到 $10^{-15}$！

> **下一章預告（第四章）**：在 Layer 1 與 Layer 2 中，頂點仍然住在外部背景座標 $(x, y, z)$ 上。第四章我們將徹底丟掉外部座標，走進 **正則子 Layer 3（`sim-geom::regge`）**——看看如何只靠每條邊的長度 $\{\ell_e\}$ 建起完整的動態彎曲時空，以及避開負 $\star_1$ 陷阱的 Whitney 1-形式電磁場。
