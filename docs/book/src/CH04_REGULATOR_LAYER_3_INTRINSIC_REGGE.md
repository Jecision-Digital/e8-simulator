# 第四章：正則子 Layer 3——純內稟動態 Regge 單純形幾何與精確離散 de Rham

第三章的 Layer 1 與 Layer 2 把空間放在 $(x, y, z)$ 的背景舞台上；這一章要把這座舞台本身拆掉，只留下「誰和誰相鄰」與「那條邊有多長」兩件事。這聽起來像把建築圖撕到只剩骨架，但正是這份骨架，讓時空能夠真正彎曲、呼吸，甚至在量子漲落下改變形狀。

> **本章學習目標**：在第三章的 Layer 1 與 Layer 2 裡，雖然空間可以被均勻拉伸（$g = S^2$）或放上空間變化的共形因子（$g_{ij} = \psi_c^4\delta_{ij}$），但所有頂點本質上仍然「釘在外部背景座標 $(x, y, z)$ 上」。如果要讓時空本身自由彎曲、呼吸甚至發生量子漲落，我們必須徹底丟掉外部座標！讀完本章後，你將徹底看懂：
> 1. **什麼是純內稟幾何（Intrinsic Geometry）與 Regge 微積分？**——為什麼只要把 3D 空間拆成四面體積木、只記錄每條邊的長度 $\{\ell_e\}$，不需要任何 $(x, y, z)$ 座標也能精確定義體積、二面角與愛因斯坦時空曲率（虧角 $\epsilon_h$）？
> 2. **零消去 $3\times 3$ Gram 幾何與 Schläfli 恆等式**：如何把單一四面體的幾何全部壓縮進一個 $3\times 3$ 矩陣 $G_\sigma$，並推導出在極扁四面體下仍保留完整 53-bit 精度的零減法 `atan2` 二面角？
> 3. **共球多面體的 Canonical Pulling 剖分**：為什麼立方體 $\mathbb{Z}^3$ 與準晶 $D_6$ 的對偶常出現超過 4 顆點共球的情況？Edelsbrunner 的「拉扯剖分」怎麼保證切出 100% 合法無重疊的 3D 流形（歐拉特徵數 $\chi = 1$）？
> 4. **化解歐氏量子重力的兩大難題**：如何用「對數邊長 $\sigma_e = \ln\ell_e$ ＋ 體積屏障」防止四面體翻面，又如何用「正交 $R^2$ 通道」兜住愛因斯坦–希爾伯特作用量跌向 $-\infty$ 的 GHP 懸崖，再用 4-Pass Adjoint 算出 $O(T)$ 精確解析梯度？
> 5. **避開動態網格的「負 $\star_1$ 陷阱」**：當邊長自由漲落出現鈍角四面體時，傳統 Voronoi 電導可能翻負！我們如何用內稟正定 $P_1$ FEM 與 **Whitney $1$-形式**（配 6 條純整數旋度向量）永久守住半正定性與精確離散 de Rham 恆等式 $S^{(1)}\mathrm{d}_0 \equiv 0$？

---

## 4.1 白話直覺：把尺子縫進布料裡——不需要外部座標的「紙片宇宙」

想像你是一隻只能爬行在二維曲面上的螞蟻，完全看不到第三維：
* **用外部座標（Layer 1 / 2 思維）**：必須有個站在高維空間的「上帝」拿著三支互相垂直的尺 $(x, y, z)$，逐一報出每個點的空間位置，才能算出點與點的距離。
* **用純內稟幾何（Layer 3 / Regge 思維）**：義大利物理學家 Tullio Regge 在 1961 年提出了一個美到極致的想法——**根本不需要外部座標，把彎曲空間用許多平直的小三角形（在 3D 是小四面體）像拼布一樣縫起來，只要記住「誰連著誰（拓撲）」跟「每條縫線有多長（邊長 $\ell_e$）」就夠了！**

### 曲率藏在哪裡？——「剪掉一塊披薩再黏起來」的虧角直覺

拿一張平平的圓形白紙（2D 平面），在圓心貼著一圈拼滿 $6$ 個正三角形。每個正三角形的頂角是 $60^\circ$，六個加起來剛好是 $360^\circ$（$2\pi$），整張紙平平貼在桌上——**零曲率**。

現在，拿剪刀剪掉其中一個三角形（只剩 $5$ 個，總角度只剩 $300^\circ$），然後把剪開的兩邊硬黏起來：
* 紙張立刻被迫向上隆起，變成一座**圓錐山峰**！
* 雖然每個三角形的紙片內部依然完全是平的，但整座空間卻在圓心這個頂點上集中了**正曲率**，它的大小就是「欠缺的角度」——物理學上稱為**虧角（Deficit Angle）**：
  $$\epsilon \;=\; 2\pi - \sum \theta \;=\; 360^\circ - 300^\circ \;=\; +60^\circ \;>\; 0.$$
* 反之，如果硬塞進第 $7$ 個三角形（總角度 $420^\circ$），紙張就會扭成一個波浪馬鞍面，虧角為負（$\epsilon = -60^\circ < 0$，負曲率）！

把這個 2D 畫面往上推一維，就是我們 **3D Regge 幾何** 的全部秘密：
* 拼布積木從「2D 三角形」升級成 **3D 四面體（3-Simplex）**；
* 曲率不再集中在「0D 頂點」，而是濃縮在每個四面體彼此相接的 **1D 內域邊（鉸鏈，Hinge $h$）** 上！
* 繞著任何一條內域鉸鏈邊 $h$，把所有共享這條邊的四面體在該處夾出的**二面角（Dihedral Angle $\theta_{h, \sigma}$）** 全部加起來：
  $$\epsilon_h \;=\; 2\pi - \sum_{\sigma \supset h} \theta_{h, \sigma}.$$
  * 若 $\epsilon_h = 0$：繞這條邊一圈剛好 $360^\circ$，空間在此平直；
  * 若 $\epsilon_h \neq 0$：空間沿著這條鉸鏈邊產生了真實的 3D 里奇曲率！愛因斯坦–希爾伯特重力作用量 $\int \sqrt{g}\,R\,\mathrm{d}^3 x$ 在離散世界裡竟直接簡化成一條優雅的單行求和：
    $$S_{\mathrm{EH}}[\{\ell_e\}] \;=\; -\kappa_{\mathrm{EH}}\sum_{h \in \mathrm{int}} \ell_h\,\epsilon_h(\ell)!$$

---

## 4.2 統一數學推導（上）：單一四面體的 $3\times 3$ Gram 幾何與零消去二面角

> **速讀導引**：若你主要關心程式操作與數值判決，本節的 Gram／角度推導可以快速掃過；直接看 §4.3.3 的建構基準與附錄 A 的重跑入口。


現在我們把直覺寫成 `crates/sim-geom/src/regge/simplex.rs` 裡逐位精確的數學引擎。

### 4.2.1 固定局域邊序與 $3\times 3$ 內稟 Gram 矩陣 $G_\sigma$

對任一四面體 $\sigma = (v_0, v_1, v_2, v_3)$，我們永久鎖定其 6 條局域邊的唯一編號順序：
$$e_0 = (0, 1),\quad e_1 = (0, 2),\quad e_2 = (0, 3),\quad e_3 = (1, 2),\quad e_4 = (1, 3),\quad e_5 = (2, 3),$$
並以**平方邊長** $s_k \equiv \ell_{e_k}^2 > 0$（$k = 0,\dots,5$）作為唯一輸入。

先把它想成一張「三條箭頭兩兩內積」的表：對角線是各箭頭自己的長度平方，非對角線則是兩條箭頭的內積。每一格都只用到三條邊的平方長度（$s_a$、$s_b$ 與第三邊 $s_{ab}$），也就是中學幾何的「邊—邊—邊（side-side-side, SSS）」構造；所以只要六條邊的平方長度在手，這張表就完全確定了。


想像把頂點 $v_0$ 暫時當作局域原點，三條發射邊向量為 $\mathbf{e}_1 = \mathbf{p}_1 - \mathbf{p}_0$、$\mathbf{e}_2 = \mathbf{p}_2 - \mathbf{p}_0$、$\mathbf{e}_3 = \mathbf{p}_3 - \mathbf{p}_0$。根據國中學過的餘弦定理 $\mathbf{e}_a \cdot \mathbf{e}_b = \frac{1}{2}\big(\|\mathbf{e}_a\|^2 + \|\mathbf{e}_b\|^2 - \|\mathbf{e}_a - \mathbf{e}_b\|^2\big)$，這三條邊的內積矩陣——**$3\times 3$ 內稟 Gram 矩陣 $G_\sigma$**——完全只由 6 個平方邊長決定：
$$G_\sigma(s) \;=\; \begin{pmatrix} s_0 & \frac{1}{2}(s_0 + s_1 - s_3) & \frac{1}{2}(s_0 + s_2 - s_4) \\[4pt] \frac{1}{2}(s_0 + s_1 - s_3) & s_1 & \frac{1}{2}(s_1 + s_2 - s_5) \\[4pt] \frac{1}{2}(s_0 + s_2 - s_4) & \frac{1}{2}(s_1 + s_2 - s_5) & s_2 \end{pmatrix}.$$

**幾何合法性檢定（Sylvester 正定準則）**：
並非任意 6 個正數都能拼出一顆真實的 3D 四面體（可能踩破三角形兩邊之和大於第三邊，或者 4 個點壓扁成一張 2D 紙片）。在線性代數中，一組平方邊長 $s$ 對應合法非退化 3D 四面體的**充要條件**是 $G_\sigma$ 嚴格正定（Sylvester 準則）：
$$G_{00} > 0, \qquad G_{00} G_{11} - G_{01}^2 > 0, \qquad \det G_\sigma > \epsilon_{\mathrm{det}}\cdot\big(\max_k s_k\big)^3 \quad (\epsilon_{\mathrm{det}} = 10^{-15}).$$
只要通過這三關，四面體的 3-體積精確為（完全不碰 Cayley–Menger 5×5 行列式，計算更精簡且數值更穩！）：
$$V_\sigma \;=\; \frac{1}{6}\sqrt{\det G_\sigma}.$$
*(範例：對邊長皆為 $1$ 的正四面體，$G_\sigma$ 的三個對角元素都是 $1$、三個非對角元素都是 $\frac{1}{2}$；因此 $\det G_\sigma = \frac{1}{2}$、$V_\sigma = \frac{\sqrt{2}}{12}$——這條整數行列式已由 `ReggeGeometry.lean::regular_tet_two_gram_det` 機器鎖死！)*

### 4.2.2 一物兩用的關鍵矩陣：內法向 Gram 矩陣 $M_\sigma = \mathrm{Expand}(G_\sigma^{-1})$

求取 $3\times 3$ 精確逆矩陣 $K \equiv G_\sigma^{-1}$（用伴隨矩陣除以 $\det G_\sigma$，完全閉合無迭代），再將其行和與列和補成零，擴展為 $4\times 4$ 對稱矩陣 $M_\sigma$（索引 $i, j \in \{0, 1, 2, 3\}$ 代表「對面於頂點 $i$ 的三角形面」）：
$$M_{ab} = K_{ab}\;\;(a, b \in \{1, 2, 3\}), \qquad M_{0b} = M_{b0} = -\sum_{c=1}^{3} K_{cb}, \qquad M_{00} = \sum_{c=1}^{3}\sum_{d=1}^{3} K_{cd}.$$

為什麼我們特地把 $M_\sigma$ 永久保存在 `SimplexGeom` 裡？因為它在幾何上精確等於四面體四個**重心座標函數（Barycentric Coordinates）$\lambda_i$ 之梯度內積**：
$$M_{ij} \;=\; \nabla\lambda_i \cdot \nabla\lambda_j, \qquad \sum_{i=0}^{3} \nabla\lambda_i \equiv \mathbf{0}!$$
它同時撐起了整個 Layer 3 的**兩座大殿**：
1. **面面積與內法向角度**：每個三角形面 $i$ 的面積精確為 $A_i = \frac{1}{2}\sqrt{\det G_\sigma \cdot M_{ii}}$，而面 $i$ 與面 $j$ 的內二面角餘弦精確為 $-\frac{M_{ij}}{\sqrt{M_{ii} M_{jj}}}$；
2. **內稟有限元與電磁場（見 §4.5）**：等一下組裝 $P_1$ 純量剛度矩陣與 Whitney $1$-形式質量矩陣時，公式直接就是把 $V_\sigma M_{ij}$ 往裡疊加，完全不用回頭找頂點座標！

### 4.2.3 零消去誤差的 53-bit 全精度 `atan2` 二面角

對面 $i$ 與面 $j$ 夾著的對邊 $e_k$（例如 $e_0 = (0,1)$ 對應面 $(2, 3)$），若照一般教科書寫 $\sin\theta_k = \sqrt{1 - \cos^2\theta_k}$，當四面體非常尖或非常扁（$\cos\theta_k \to \pm 1$）時，$1 - \cos^2\theta_k$ 會因兩個幾乎相等的浮點數相減而發生**災難性有效位數消去**（損失一半精度，從 $10^{-16}$ 惡化到 $10^{-8}$）。

我們利用初等立體幾何的一條寶藏恆等式——四面體體積等於兩相鄰面面積乘積與夾角正弦除以對邊長：$V_\sigma = \frac{2 A_i A_j \sin\theta_k}{3\ell_k}$。把 $V_\sigma = \frac{1}{6}\sqrt{\det G_\sigma}$ 與 $A_i = \frac{1}{2}\sqrt{\det G_\sigma M_{ii}}$ 代進去消去公因式，竟推導出**全程零減法、只有乘法除法與開根號**的精確正弦與全精度二面角：
$$\cos\theta_k \;=\; -\frac{M_{ij}}{\sqrt{M_{ii} M_{jj}}}, \qquad \sin\theta_k \;=\; \sqrt{\frac{s_k}{\det G_\sigma \cdot M_{ii} M_{jj}}}, \qquad \theta_k \;=\; \mathrm{atan2}\big(\sin\theta_k,\; \cos\theta_k\big) \in (0, \pi)!$$

### 4.2.4 單趟精確偏導數與 Schläfli 恆等式自檢

因為 $\frac{\partial G_\sigma}{\partial s_m}$ 對每條局域邊 $m \in \{0,\dots,5\}$ 都是只含 $0, \pm\frac{1}{2}, 1$ 的常數矩陣，矩陣微積分一次吐出全部解析偏導：
$$\frac{\partial \ln\det G_\sigma}{\partial s_m} = \mathrm{Tr}\!\left(K\,\frac{\partial G_\sigma}{\partial s_m}\right), \qquad \frac{\partial V_\sigma}{\partial s_m} = \frac{1}{2}\,V_\sigma\,\frac{\partial\ln\det G_\sigma}{\partial s_m}, \qquad \frac{\partial K}{\partial s_m} = -K\,\frac{\partial G_\sigma}{\partial s_m}\,K \;\longrightarrow\; \dot{M}^{(m)},$$
$$\frac{\partial \cos\theta_k}{\partial s_m} = -\frac{\dot{M}^{(m)}_{ij}}{\sqrt{M_{ii}M_{jj}}} - \frac{\cos\theta_k}{2}\left(\frac{\dot{M}^{(m)}_{ii}}{M_{ii}} + \frac{\dot{M}^{(m)}_{jj}}{M_{jj}}\right), \qquad \frac{\partial\theta_k}{\partial s_m} = -\frac{1}{\sin\theta_k}\,\frac{\partial\cos\theta_k}{\partial s_m}.$$

**高精度自檢（Schläfli 恆等式）**：在任何 3D 歐氏四面體中，6 條邊長乘上對應二面角微分的加權和**永遠精確為零**：
$$\sum_{k=0}^{5} \ell_k\,\frac{\partial\theta_k}{\partial s_m} \;\equiv\; 0 \qquad (\forall m \in \{0,\dots,5\}).$$
在 `v0.7` 的黃金回歸鎖中，我們隨機生成 20 顆極不對稱的四面體測試此式，最大殘差僅 **`2.22e-16`** <!-- num-ok -->（精確卡死在 IEEE-754 最後一個位元！）。

---

## 4.3 統一數學推導（中）：Canonical Pulling 剖分與 3D 流形複形建構

要從 $D_6 \to H_3$ 準晶點雲（以及對照用的正方體 $\mathbb{Z}^3$ 與隨機 `Poisson` 點雲）建出合法的 3D 四面體複形 `SimplicialComplex`，會撞見一個經典的計算幾何大坑——**共球退化（Cospherical Degeneracy）**！

### 4.3.1 為什麼普通 Delaunay 剖分會在 $\mathbb{Z}^3$ 與 $D_6$ 上出錯？

Delaunay 三角剖分的定義是「每顆四面體的外接球內部不含其他任何格點」。在完全隨機的點雲裡，幾乎不會有 5 顆以上的點剛好落在同一顆球面上。

**但高度對稱的晶體偏偏到處都是共球點！**
* 在正方體 $\mathbb{Z}^3$ 裡，每個單位正方體的 **$8$ 個頂點** 全部完美共球！
* 在二十面體準晶 $D_6 \to H_3$ 裡，因為具有 120 階 $I_h$ 對稱，也經常出現 $5, 6, 8$ 甚至 $12$ 顆點精確共球！

如果對一個 $8$ 頂點共球正方體隨便把對角線切開，隔壁那顆正方體可能會切出方向相反的對角線——兩邊共用正方形面上的對角線交叉打架，直接破壞 3D 流形拓撲（出現非流形面，歐拉特徵數 $\chi \neq 1$）！

### 4.3.2 Edelsbrunner 正典拉扯剖分（Canonical Pulling Triangulation）

`crates/sim-geom/src/regge/complex.rs` 採用了計算幾何裡最優雅、**完全確定且數學上保證不衝突**的解法——**Canonical Pulling 剖分**：
1. **全域頂點預先正典排序**：先把所有格點按 `(x, y, z)` 字典序排定唯一的全域編號 $0, 1, 2, \dots$。
2. **從對偶 Voronoi 頂點找共球組 $S(q)$**：對每顆內域點建構 Voronoi 胞腔，收集全部 Voronoi 頂點 $q$，用緊空球容差 $10^{-7}$ 找出每個 $q$ 對應的共球站點集合 $S(q)$（直接以排序後的點集去重）。
3. **單一規則無縫剖分**：
   * 若 $|S(q)| = 4$：已經是一顆獨一無二的四面體，直接收錄！
   * 若 $|S(q)| > 4$：這群共球點構成一顆嚴格凸多面體。找出整個集合裡**全域編號最小的頂點** $v_{\min} = \min S(q)$；對於多面體上所有**不包含 $v_{\min}$ 的表面多邊形 $F$**，再找出面 $F$ 上全域編號最小的頂點 $f_{\min} = \min F$，從 $f_{\min}$ 做扇形三角切分，最後再全部拉回 $v_{\min}$ 構成四面體 $[v_{\min}, f_{\min}, c_k, c_{k+1}]$！
   * **為什麼隔壁兩個多面體共用同一個面 $F$ 時永遠不會衝突？**——因為不論從哪一側看面 $F$，面 $F$ 上編號最小的頂點 $f_{\min}$ 是**全域唯一**的，所以兩側切出的表面對角線自動 $100\%$ 重合！
4. **頂點保序壓縮與雙層內域標記**：
   * 把沒有進入任何四面體的環境外圍點剃除，只對實際入網的頂點做保序壓縮重編號，確保實測歐拉特徵數精確為 $\chi = V - E + F - T = \mathbf{1}$（實心 3D 球拓撲），且每片三角形面被共享次數嚴格 $\in \{1, 2\}$！
   * 把邊標記成三圈：
     * **邊界邊**：接觸任何只出現 1 次的邊界三角形；
     * **內域鉸鏈邊（`is_interior_edge`）**：完全被四面體 360° 包圍，其虧角 $\epsilon_h = 2\pi - \sum\theta$ 有精確意義；
     * **深層內域邊（`is_deep_interior_edge`）**：所有包含它的四面體之全部 $6$ 條邊都是內域邊——這使得深層邊上的愛因斯坦–希爾伯特變分完全不沾染邊界項（GHY 邊界效應＝Gibbons–Hawking–York 邊界項），精確滿足 Schläfli 消去律！

### 4.3.3 實測建構基準（`sim-v0.7.0` 黃金鎖驗收表）

| 複形類型 | 頂點 $V$ | 總邊 $E$ | 內域邊 $E_{\mathrm{int}}$ | 深層邊 $E_{\mathrm{deep}}$ | 三角面 $F$ | 四面體 $T$ | 歐拉數 $\chi$ | 平直最大虧角 $\max\lvert\epsilon_h\rvert$ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :---: | ---: |
| **5-cell ($S^3$ 閉宇宙)** | $5$ | $10$ | $10$ | $10$ | $10$ | $5$ | **$0$** | $2.5903$ *(正曲率 $S^3$)* <!-- num-ok --> |
| **$D_6 \to H_3$ 準晶** | $495$ | $2{,}606$ | $1{,}706$ | $734$ | $3{,}924$ | $1{,}812$ | **$1$** | **$3.55\times 10^{-15}$** <!-- num-ok --> |
| **$\mathbb{Z}^3$ 正方體** | $389$ | $2{,}044$ | $1{,}252$ | $388$ | $3{,}048$ | $1{,}392$ | **$1$** | **$1.78\times 10^{-15}$** <!-- num-ok --> |

*(一個漂亮的細節：正方體 $\mathbb{Z}^3$ 在 Canonical Pulling 下恰好將 $232$ 顆單位立方體自動切成 $232 \times 6 = \mathbf{1{,}392}$ 顆標準 Kuhn 四面體（將立方體沿主對角線切成的 6 個四面體），總體積精確為 $232.000000000$ <!-- num-ok -->！)*

---

## 4.4 統一數學推導（下）：Regge $+ R^2$ 作用量與零漏項 4-Pass Adjoint 梯度

### 4.4.1 對數邊長 $\sigma_e = \ln\ell_e$ 與破解歐氏 GHP 懸崖

現在我們放開邊長讓幾何動起來。如果只放純愛因斯坦–希爾伯特作用量 $S_{\mathrm{EH}} = -\kappa_{\mathrm{EH}}\sum_h \ell_h \epsilon_h$，歐氏量子重力會立刻撞上著名的 **Gibbons–Hawking–Perry（GHP）共形不穩定性**：把所有邊長同時放大或劇烈起伏，作用量會一路跌進 $-\infty$，根本沒有穩定基態！

借鏡真 $8V$ Wilson–Callias 拓撲零模（`A-5`）把穩定項放進**正交正定平方通道**的思路（這同時精確對應譜作用量熱核展開的 $a_4 \sim R^2$ 項！），`crates/sim-geom/src/regge/action.rs` 定義四項完整內稟作用量，並以無約束對數邊長 $\sigma_e \equiv \ln\ell_e \in (-\infty, +\infty)$（使 $\ell_e = e^{\sigma_e} > 0$ 天生恆正）作為動力變數：
$$S_{\mathrm{Regge}+R^2}[\sigma] \;=\; \underbrace{-\kappa_{\mathrm{EH}}\sum_{h \in \mathrm{int}} \ell_h\,\epsilon_h(\ell)}_{\text{3D 愛因斯坦–希爾伯特}} \;+\; \underbrace{\gamma_{R^2}\sum_{h \in \mathrm{int}} \frac{\ell_h^2}{V_h^{\mathrm{dual}}(\ell)}\,\epsilon_h(\ell)^2}_{\text{正定 } R^2 \text{ 曲率平方（UV 擋牆）}} \;+\; \underbrace{\lambda_V\sum_{\sigma} V_\sigma(\ell)}_{\text{宇宙常數體積（IR 擋牆）}} \;-\; \underbrace{\mu_B\sum_{\sigma} \ln\det G_\sigma(\ell)}_{\text{對數正定體積壁壘}},$$
其中每條鉸鏈邊的對偶體積採重心配分 $V_h^{\mathrm{dual}}(\ell) \equiv \frac{1}{6}\sum_{\sigma \supset h} V_\sigma(\ell)$（精確滿足體積守恆 $\sum_{\text{all } h} V_h^{\mathrm{dual}} \equiv V_{\mathrm{tot}}$！）。

* **尺度伸縮規律（黃金鎖 4 驗證至 $< 10^{-13}$）**：當全部邊長均勻縮放 $\sigma_e \to \sigma_e + c$（$\ell_e \to e^c \ell_e$）時，無量綱角度 $\epsilon_h$ 不變，而 $V_\sigma \propto e^{3c}$，因此：
  $$S_{\mathrm{EH}} \propto e^{+c}, \qquad S_{R^2} \propto e^{-c}, \qquad S_{\mathrm{vol}} \propto e^{+3c}!$$
  這一行就解釋了整個相圖的結構：$\gamma_{R^2} > 0$ 用 $e^{-c}$ 擋住短距離（$\ell \to 0^+$）紫外崩潰，$\lambda_V > 0$ 用 $e^{+3c}$ 擋住長距離（$\ell \to \infty$）紅外膨脹，兩者合力把純 EH 的 GHP 懸崖兜出一座健康的有限能量碗！

### 4.4.2 零漏項 $O(T)$ 4-Pass Adjoint 精確解析梯度

要跑 HMC（第 8 章）或耦合雙牆鬆弛，每步都需要精確梯度 $\frac{\partial S}{\partial \sigma_e}$。如果用有限差分，每步要重算 $2E$ 次全網格，慢上數千倍！我們設計了一套只掃四趟、複雜度僅 $O(T)$ 的 **4-Pass Adjoint（反向自動微分）配方**，保證連 $V_h^{\mathrm{dual}}$ 對鄰居四面體邊長的隱藏耦合項都一項不漏：

先說白話：4-Pass Adjoint 就像訓練神經網路時的反向傳播（backpropagation）。前向掃描時，我們沿著四面體把每個局部貢獻記錄下來；反向掃描時，再把作用量對每條邊的敏感度沿著同一條依賴鏈傳回去。差別只在於這裡的「網路」是四面體複形，而且每一步都要精確到沒有漏項。

1. **Pass 1（前向掃四面體 $\sigma$）**：對每顆四面體算 `simplex_geom_and_derivs`，累計各邊二面角總和 $\Theta[h] \mathrel{+}= \theta_{k,\sigma}$、對偶體積 $V_h \mathrel{+}= \frac{1}{6} V_\sigma$，並算 $S_{\mathrm{vol}}, S_{\mathrm{barrier}}$。
2. **Pass 2（掃內域邊 $h \in \mathrm{int}$）**：算 $\epsilon_h = 2\pi - \Theta[h]$、$S_{\mathrm{EH}}, S_{R^2}$，並準備兩個伴隨權重與對自身 $s_h$ 的直接導數：
   $$w_\epsilon[h] = -\kappa_{\mathrm{EH}}\ell_h + \gamma_{R^2}\frac{2 s_h \epsilon_h}{V_h}, \qquad w_V[h] = -\gamma_{R^2}\frac{s_h \epsilon_h^2}{V_h^2}, \qquad \mathrm{grad\_s}[h] = -\kappa_{\mathrm{EH}}\frac{\epsilon_h}{2\ell_h} + \gamma_{R^2}\frac{\epsilon_h^2}{V_h}.$$
3. **Pass 3（反向回傳掃四面體 $\sigma$）**：對每條局域邊 $m \in \{0,\dots,5\}$（對應全域邊 $e = \mathrm{tet\_edges}[\sigma][m]$）：
   $$\mathrm{grad\_s}[e] \;\mathrel{+}=\; \left(\lambda_V + \frac{1}{6}\sum_{k=0}^{5} w_V[e_k]\right)\frac{\partial V_\sigma}{\partial s_m} \;-\; \mu_B\,\frac{\partial \ln\det G_\sigma}{\partial s_m} \;-\; \sum_{k=0}^{5} w_\epsilon[e_k]\,\frac{\partial \theta_{k,\sigma}}{\partial s_m}.$$
4. **Pass 4（鏈鎖律轉回對數邊長 $\sigma_e$）**：因 $s_e = e^{2\sigma_e} \implies \frac{\mathrm{d}s_e}{\mathrm{d}\sigma_e} = 2 s_e$，全邊乘上 $2 s_e$：
   $$\frac{\partial S}{\partial \sigma_e} \;=\; 2\,s_e\,\mathrm{grad\_s}[e].$$

**實測檢核**：在隨機擾動非平直 `D6` 上四項全開，此 4-Pass 梯度與中心有限差分逐分量吻合 `< 1e-7`、方向導數 `< 1e-8`；僅開純 EH 時，全部深層內域邊精確吻合 Schläfli 簡式 $-\kappa_{\mathrm{EH}}\ell_e\epsilon_e$ 至 **`2.43e-14`** <!-- num-ok -->！

---

## 4.5 避開動態網格的「負 $\star_1$ 陷阱」：內稟正定 $P_1$ FEM 與 Whitney $1$-形式

現在來看動態 Regge 幾何上放置物質場與光子場（`v0.7` 硬牆 4：`cw7_regge_collins_oneloop.rs`）的最大難題！

在靜態 Layer 1 裡，Voronoi 對偶面面積 $A_{uv}^*$ 永遠大於 $0$，所以電導 $\star_1 = A_{uv}^*/\ell_{uv} > 0$。但一旦進入 Layer 3 讓邊長隨機大幅漲落，相鄰兩顆四面體的二面角之和很容易超過 $180^\circ$（鈍角 Delaunay 破壞），導致外接球心對偶邊「反折」，傳統 DEC 的 $\star_1$ 權重會**翻成負數**——哈密頓量出現假負能階，整個波動模擬立刻失穩。

**純內稟正定解法（完全只吃 `simplex_geom` 的 $G_\sigma, M_\sigma, V_\sigma$）**：

1. **樹階純量場（$P_1$ 線性有限元，維度 $V \times V$）**：
   直接把 §4.2.2 算好的重心梯度內積 $M_{ij} = \nabla\lambda_i \cdot \nabla\lambda_j$ 拿來組裝剛度矩陣：
   $$M^{(0)}_{uu} = \frac{1}{4}\sum_{\sigma \supset u} V_\sigma \succ 0, \qquad K^{(0)}_{v_i, v_j} \mathrel{+}= V_\sigma\,M_{ij} \succeq 0.$$
   因為每顆合法四面體的 $M_\sigma$ 皆半正定且 $V_\sigma > 0$，無論邊長怎麼扭曲，$K^{(0)}$ **永遠嚴格半正定**！

先補兩句白話：**重心座標** $\lambda_i$ 就是四面體內一點對四個頂點的線性內插權重（在頂點 $i$ 為 1、對面為 0）；**Whitney $1$-形式**則是把邊上的電磁場線性鋪滿整個四面體的標準積木——妙在它的旋度在每顆四面體內剛好是常數，所以不必怕鈍角網格讓剛度翻負。

2. **樹階電磁場（Whitney $1$-形式馬克斯威爾算符，維度 $E \times E$）**：
   在每顆四面體內，連接局域頂點 $(a, b)$ 的邊 $e_m$ 對應一條標準 **Whitney $1$-形式基函數**：
   $$\boldsymbol{\psi}_m(\mathbf{x}) \;=\; \lambda_a\nabla\lambda_b - \lambda_b\nabla\lambda_a, \qquad \nabla\times\boldsymbol{\psi}_m \;=\; 2\,\nabla\lambda_a \times \nabla\lambda_b \;=\; \text{四面體內精確常數！}$$
   關鍵在於：把 6 條局域邊的常數旋度寫在邊向量基底 $\frac{1}{6 V_\sigma} E_\sigma$ 下時，係數竟然是 **6 條與邊長完全無關的純整數常數向量**：
   $$c_0 = (0,-2,2),\;\; c_1 = (2,0,-2),\;\; c_2 = (-2,2,0),\;\; c_3 = (0,0,2),\;\; c_4 = (0,-2,0),\;\; c_5 = (2,0,0)!$$
   於是整個旋度–旋度馬克斯威爾剛度矩陣與嚴格正定質量矩陣完全由內稟 $G_\sigma, M_\sigma$ 閉合組出：
   $$S^{(1)}_{e_m, e_n} \;\mathrel{+}=\; \frac{1}{36\,V_\sigma}\,c_m^{\mathsf{T}}\,G_\sigma\,c_n \;\succeq\; 0,$$
   $$M^{(1)}_{e_m, e_n} \;\mathrel{+}=\; \frac{V_\sigma}{20}\Big[(1+\delta_{ac})M_{bd} - (1+\delta_{ad})M_{bc} - (1+\delta_{bc})M_{ad} + (1+\delta_{bd})M_{ac}\Big] \;\succ\; 0.$$

3. **永不破缺的精確離散 de Rham 恆等式（$S^{(1)}\mathrm{d}_0 \equiv 0$）**：
   對任意四面體頂點勢 $(f_0, f_1, f_2, f_3)$，6 條邊的梯度差分 $(f_1-f_0, f_2-f_0, f_3-f_0, f_2-f_1, f_3-f_1, f_3-f_2)$ 加權乘上 $c_0, \dots, c_5$ 後，**每個分量逐項精確抵銷為零**！
   * 這條純整數恆等式已被 `ReggeGeometry.lean::whitney_tet_curl_annihilates_grad` 機器證明鎖死；
   * 在隨機擾動非平直 `D6` 上實測，`cw7_regge_collins_oneloop.rs` 測出：
     $$\|S^{(1)}\mathrm{d}_0\|_\infty \;=\; \mathbf{3.288975 \times 10^{-15}}, \qquad \|\Delta S^{(1)}\mathrm{d}_0\|_\infty \;=\; \mathbf{3.227196 \times 10^{-19}}!$$
   * 甚至在靜態平直對照下，我們直接用這套內稟 Whitney 光子算符比較三種網格的 12 方向光速各向異性：`D6` 測得 **`0.010565`**，以 **$6.38\times$** 完勝正方體 $\mathbb{Z}^3$（**`0.067354`**，因 Kuhn 斜切面露出強烈光子各向異性）並以 **$9.41\times$** 明顯優於隨機 `Poisson`（**`0.099460`**）！

*(註：當 Zone B 需要在不改動 Zone A `SimplicialComplex` 的前提下為波包構造參考座標時，`cw7_regge_collins_oneloop.rs` 透過 45 行純內稟面鄰接 **BFS 剛體嵌入**，僅由 `flat_lengths` 就能把整顆平直球腔座標精確還原至 **`2.908784e-14`**！)*

---

## 4.6 本章 Rust 模組、Lean 4 錨點與誠實科學邊界

### 1. 程式碼與形式化錨點對照
| 模組與路徑 | 區域與行數 | 鎖定的核心內容 | Lean 4 錨點（`ReggeGeometry.lean`） |
| :--- | :---: | :--- | :--- |
| `sim-geom/src/regge/mod.rs` | Zone A（0 依賴） | `ReggeError` 型別化錯誤與公開匯出 | — |
| `sim-geom/src/regge/simplex.rs` | Zone A（0 依賴） | $3\times 3$ Gram、Sylvester 正定、$M_\sigma$、零消去 `atan2` 與解析偏導 | `regular_tet_two_gram_det`<br>`regular_tet_schlafli_symmetry` |
| `sim-geom/src/regge/complex.rs` | Zone A（0 依賴） | 5 建構器、Edelsbrunner Canonical Pulling、保序壓縮、雙層內域標記 | — |
| `sim-geom/src/regge/action.rs` | Zone A（0 依賴） | 對數邊長 $\sigma_e$、Regge $+ R^2 + \lambda_V - \mu_B$ 與 4-Pass Adjoint 梯度 | — |
| `sim-search/src/suites/cw7_regge_collins_oneloop.rs` | Zone B（749 行） | BFS 剛體嵌入、內稟 $P_1$ FEM / Whitney $1$-形式與方向解析 1-Loop 真空極化 | `whitney_tet_curl_annihilates_grad` |

### 2. 誠實科學邊界（Layer 3 已做到 vs. 還沒做到的事）
1. **Layer 3 本體仍是 3D 歐氏內稟 Regge（固定拓撲、自由邊長）**：`sim-geom::regge` 嚴格實作了 3D 歐氏空間的純內稟 Regge 單純形幾何（供 Q4c 歐氏 HMC 系綜、平直 Hessian $3 V_{\mathrm{deep}}$ 微分同胚零模分離與硬牆 1 / 硬牆 4 實測）；它採用**固定拓撲、自由邊長**，尚未實作 4D Pachner 拓撲翻轉，也沒有把 4D 洛倫茲路徑積分直接建在 Layer 3 的單純形複形上。
2. **對稱約化層級的 4D 洛倫茲雙線互補已完成，但不是 Layer 3 的 4D 動態拓撲**：正則 4D Mixmaster WDW 耦合和弦（`QG-4A`）與零 Wick 旋轉的 Picard–Lefschetz 複數頂針（`QG-4B`）在 4D Bianchi IX／$I_h$ 約化的 Minisuperspace 層級各自滿足對應 WDW 方程；**仍未解**的是無限制全自由度 4D 洛倫茲路徑積分符號問題、4D Pachner 拓撲翻轉與非均勻 Dirac 約束代數反常；深穿隧區的微擾穩定性仍待完整處理。詳見 `CH08B` 與 `CH11`。
3. **純加法零破壞**：整個 Layer 3 以 100% 純加法掛入 Zone A，未改動 Layer 1 / 2 任何一行程式碼，既有幾何與數值鎖（含 `cw5_regge_locks.rs` 的五道 HMC／Hessian 鎖）全部逐位綠燈。
4. **平直背景下 `Poisson` 的薄片警訊**：Canonical Pulling 雖保證 $\chi = 1$ 與平直虧角 $< 10^{-12}$，但隨機撒點本身仍會生出初始正則度僅 **`0.0210`** 的極扁薄片（對比 `D6` 的 **`0.4120`** 差了 20 倍），這將在第 8 章引發 `Poisson` 的 HMC 遍歷性卡死（Sliver Jamming）。

---

## 4.7 讀完本章的自我檢核

1. **在 3D Regge 幾何裡，時空曲率濃縮在哪裡？** —— 濃縮在每條內域 1D 鉸鏈邊 $h$ 上，大小等於 $2\pi$ 減去繞該邊一圈所有四面體的二面角總和（虧角 $\epsilon_h = 2\pi - \sum_{\sigma\supset h}\theta_{h,\sigma}$）。
2. **為什麼我們不直接用 $\sqrt{1 - \cos^2\theta}$ 算二面角？** —— 在極尖／極扁四面體處會因相減損失一半精度；改用體積恆等式 $\sin\theta_k = \sqrt{s_k / (\det G_\sigma M_{ii} M_{jj})}$ 配 `atan2` 全程零減法、保持 53-bit 全精度。
3. **為什麼正方體與準晶必須使用 Canonical Pulling 剖分？** —— 高度對稱點雲到處都是 $> 4$ 點共球的多面體；以全域最小頂點編號做唯一扇形切分，能保證相鄰多面體在共用面上切出完全相同的對角線，嚴格守住流形拓撲 $\chi = 1$。
4. **為什麼動態 Regge 上要改用 Whitney $1$-形式而非傳統 Voronoi $\star_1$？** —— 大幅邊長漲落會觸發鈍角翻負 $\star_1$ 陷阱；而 Whitney $1$-形式直接吃內稟正定 $G_\sigma, M_\sigma$，永遠半正定且由純整數旋度向量 $c_0\dots c_5$ 精確鎖死 $S^{(1)}\mathrm{d}_0 \equiv 0$！

> **下一篇預告（CH04B 補篇與第五章）**：至此，我們已經把 **三層無尺度正則子底座（Layer 1 均勻 SPD 準晶 $\to$ Layer 2 空間變化 ADM 共形尺規 $\to$ Layer 3 純內稟動態 Regge）** 的舞台徹底蓋好了！在翻進第五章之前，先讀緊接在後的補篇 **CH04B**：它會回答「為什麼叫 `e8-simulator`？」以及「雙牆究竟是什麼？」這兩個貫穿後半冊的問題。之後從第五章開始，正式進入第三篇——把「演員」請上台，從 **Q1 第一量子化（單粒子波函數）** 一路演到 **Q4 量子幾何**！
