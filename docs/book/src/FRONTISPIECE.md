# 門面大公式：這個模擬宇宙的底層法則

> 這一頁是全書的縮圖：先看全局，再翻回各章。
>
> 定位：高層理論動機與各層實碼架構總覽；各實驗在正文中各自以獨立有效模型實作。

## ① 統一微觀母作用量（譜幾何支柱：重力・規範・希格斯・費米子同源）

$$
\boxed{\;
\underbrace{S_{\mathrm{master}}[g, A, H, \Psi]}_{\textbf{同源微觀作用量}}
\;=\;
\underbrace{Z_{\mathrm{DW}}(\Lambda)\,\mathrm{Tr}_4\,e^{-D_4[g, A, H]^2/\Lambda^2}}_{\textbf{譜作用量展開：重力} \;+\; \textbf{規範} \;+\; \textbf{希格斯}\;(\xi_4 = \frac{1}{6})}
\;+\;
\underbrace{\big\langle \Psi,\; D[g, A, H]\,\Psi \big\rangle}_{\textbf{手性物質場}}
\;}
$$

（這裡以指數熱核 $e^{-D_4^2/\Lambda^2}$ 為例；對一般的 $f$，總跡應寫成未分解的 $\mathrm{Tr}\,f(D_{\mathrm{tot}}^2/\Lambda^2)$。這一頁只畫骨架，每個實驗在正文中都各自以明確的有效模型實作。）

## ② 離散正則子底座（三層無尺度幾何骨架：DEC → ADM → 內稟 Regge）

$$
\begin{aligned}
\text{Layer 1–2（DEC / ADM）：}\quad
& \mathcal{M}_{\mathrm{DEC}} = \mathrm{Voronoi}\!\big(S\cdot\pi_\parallel(D_6 \cap W_\perp[S^{-1}])\big),\qquad
  g_{ij}(\mathbf{x}) = \psi_c(\mathbf{x})^4\delta_{ij},\\
& E_{\mathrm{gauge+Higgs}} = \sum_{e=(u\to v)} w_e\,|H_v - U_e H_u|^2 + \sum_u V_u\,V(H_u) + \frac{2}{g^2}\sum_{f\in F}\star_{2,f}\,\mathcal{F}_f,\\[4pt]
\text{Layer 3（3D 歐氏內稟 Regge）：}\quad
& \mathcal{Z}_{\mathrm{Regge}}^{3\mathrm{D}}(\beta) = \int\!\!\prod_{e\in\mathrm{free}}\!\!\mathrm{d}\sigma_e\;\exp\!\big(-\beta\,S_{\mathrm{eff}}[\sigma]\big),\qquad \ell_e = e^{\sigma_e},\quad \epsilon_h = 2\pi - \sum_{\sigma\supset h}\theta_{h,\sigma},\\
& S_{\mathrm{Regge}+R^2}[\sigma] = -\kappa_{\mathrm{EH}}\sum_{h\in\mathrm{int}}\ell_h\,\epsilon_h + \gamma_{R^2}\sum_{h\in\mathrm{int}}\frac{\ell_h^2}{V_h^{\mathrm{dual}}}\epsilon_h^2 + \lambda_V\sum_\sigma V_\sigma - \mu_B\sum_\sigma\ln\det G_\sigma.
\end{aligned}
$$

## ③ 嚴格分層、絕不混層的四階量子階梯（Q1 → Q4）

$$
\boxed{\;
\begin{aligned}
&\textbf{Q1（單粒子波函數）} && H\psi = E\psi,\;\; i\partial_t\psi = H\psi && \Big(\sum_u V_u\lVert\psi_u\rVert^2 \equiv 1\Big)\\
&\textbf{Q2（半古典凝聚與波）} && \frac{\delta E[\Phi]}{\delta \Phi} = 0,\;\; \partial_t^2 h^{\mathrm{TT}} + K\,h^{\mathrm{TT}} = 0 && \big(\Phi = \langle\hat{\Phi}\rangle\text{，背景孤子與重力波}\big)\\
&\textbf{Q3（多體真空與迴圈）} && S_{\mathrm{EE}}(X_A, P_A),\;\; \mathrm{Tr}\,e^{-D^2/\Lambda^2},\;\; \frac{\mathrm{d}c_i}{\mathrm{d}\ln\mu} = \beta_i^{(1)} + \beta_i^{(2)} && \big(\text{糾纏面積律、譜塔與兩圈 RGE}\big)\\
&\textbf{Q4（量子幾何）} && \underbrace{\mathcal{C}_{\mathrm{QG}}(t),\;\; \hat{\mathcal{H}}_{\mathrm{WDW}}\Psi = 0}_{\text{Q4a/b：洛倫茲幾何疊加與反彈}} \;\Big\|\; \underbrace{P[\sigma] \propto e^{-\beta S_{\mathrm{eff}}[\sigma]}}_{\text{Q4c：3D 歐氏 Regge 系綜}} && \big(\text{嚴格區分洛倫茲與歐氏權重}\big)\\
&\textbf{Q4b+/Q4d（雙線互補）} && \underbrace{\text{4D 洛倫茲 WDW 耦合和弦（QG-4A）}}_{\text{4-DOF 正則和弦}} \;\times\; \underbrace{\text{零 Wick 旋轉複數頂針（QG-4B）}}_{\text{1-DOF 各向同性}} && \big(\text{各自滿足對應 WDW 方程，}\;\mathrm{res}_{\mathrm{WDW}} \le 1.716\times 10^{-9}\big)
\end{aligned}
\;}
$$

## ④ 一句話總覽（一行）

$$
\boxed{\;
\underbrace{\mathcal{M}_{D_6\to H_3}\;\text{（三層無尺度正則子）}}_{\text{Layer 1 SPD DEC}\;\to\;\text{Layer 2 ADM }\psi_c\;\to\;\text{Layer 3 內稟 Regge}}
\;\times\;
\underbrace{\big(\text{Q1 單粒子}\;\to\;\text{Q2 凝聚}\;\to\;\text{Q3 真空迴圈}\;\to\;\text{Q4 量子幾何}\big)}_{\text{嚴格分層、零混層的四階量子階梯}}
\;\longrightarrow\;
\underbrace{37\text{ 項可重現物理實驗}}_{\text{強・弱・電・重}\;\times\;45\text{ 條 Lean 4 錨點}}
\;}
$$

> **配圖標語**：「同一個準晶正則子底座、同源譜作用量、嚴格分層的四階量子階梯——從原子軌域、磁單極、動態 Regge 到希格斯與重力影子，我們把能編譯、能重跑、能形式化驗證的部分寫清楚；不能證明的地方，標明邊界，留給實驗與學界裁決。」
