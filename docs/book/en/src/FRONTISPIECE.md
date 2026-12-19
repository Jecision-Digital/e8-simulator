# The Grand Frontispiece Formula: The Underlying Laws of This Simulated Universe

> This page is the book in miniature: first look at the whole, then turn back to the chapters.
>
> Role: high-level theoretical motivation and an overview of the implementation architecture at each layer; each experiment is implemented in the main text as its own independent effective model.

## ① Unified Microscopic Master Action (Spectral-Geometry Pillar: Gravity, Gauge, Higgs, and Fermions from a Common Origin)

$$
\boxed{\;
\underbrace{S_{\mathrm{master}}[g, A, H, \Psi]}_{\textbf{common-origin microscopic action}}
\;=\;
\underbrace{Z_{\mathrm{DW}}(\Lambda)\,\mathrm{Tr}_4\,e^{-D_4[g, A, H]^2/\Lambda^2}}_{\textbf{spectral action expansion: gravity} \;+\; \textbf{gauge} \;+\; \textbf{Higgs}\;(\xi_4 = \frac{1}{6})}
\;+\;
\underbrace{\big\langle \Psi,\; D[g, A, H]\,\Psi \big\rangle}_{\textbf{chiral matter fields}}
\;}
$$

(Here we take the exponential heat kernel $e^{-D_4^2/\Lambda^2}$ as an example; for a general $f$, the total trace should be written as the unfactorized $\mathrm{Tr}\,f(D_{\mathrm{tot}}^2/\Lambda^2)$. This page gives only the skeleton; each experiment in the main text is implemented as its own explicit effective model.)

## ② Discrete Regulator Base (Three-Layer Scale-Free Geometric Skeleton: DEC → ADM → Intrinsic Regge)

$$
\begin{aligned}
\text{Layer 1–2 (DEC / ADM):}\quad
& \mathcal{M}_{\mathrm{DEC}} = \mathrm{Voronoi}\!\big(S\cdot\pi_\parallel(D_6 \cap W_\perp[S^{-1}])\big),\qquad
  g_{ij}(\mathbf{x}) = \psi_c(\mathbf{x})^4\delta_{ij},\\
& E_{\mathrm{gauge+Higgs}} = \sum_{e=(u\to v)} w_e\,|H_v - U_e H_u|^2 + \sum_u V_u\,V(H_u) + \frac{2}{g^2}\sum_{f\in F}\star_{2,f}\,\mathcal{F}_f,\\[4pt]
\text{Layer 3 (3D Euclidean intrinsic Regge):}\quad
& \mathcal{Z}_{\mathrm{Regge}}^{3\mathrm{D}}(\beta) = \int\!\!\prod_{e\in\mathrm{free}}\!\!\mathrm{d}\sigma_e\;\exp\!\big(-\beta\,S_{\mathrm{eff}}[\sigma]\big),\qquad \ell_e = e^{\sigma_e},\quad \epsilon_h = 2\pi - \sum_{\sigma\supset h}\theta_{h,\sigma},\\
& S_{\mathrm{Regge}+R^2}[\sigma] = -\kappa_{\mathrm{EH}}\sum_{h\in\mathrm{int}}\ell_h\,\epsilon_h + \gamma_{R^2}\sum_{h\in\mathrm{int}}\frac{\ell_h^2}{V_h^{\mathrm{dual}}}\epsilon_h^2 + \lambda_V\sum_\sigma V_\sigma - \mu_B\sum_\sigma\ln\det G_\sigma.
\end{aligned}
$$

## ③ The Strictly Layered, Never Mixed Four-Rung Quantum Ladder (Q1 → Q4)

$$
\boxed{\;
\begin{aligned}
&\textbf{Q1 (single-particle wavefunction)} && H\psi = E\psi,\;\; i\partial_t\psi = H\psi && \Big(\sum_u V_u\lVert\psi_u\rVert^2 \equiv 1\Big)\\
&\textbf{Q2 (semiclassical condensates and waves)} && \frac{\delta E[\Phi]}{\delta \Phi} = 0,\;\; \partial_t^2 h^{\mathrm{TT}} + K\,h^{\mathrm{TT}} = 0 && \big(\Phi = \langle\hat{\Phi}\rangle\text{, background solitons and gravitational waves}\big)\\
&\textbf{Q3 (many-body vacuum and loops)} && S_{\mathrm{EE}}(X_A, P_A),\;\; \mathrm{Tr}\,e^{-D^2/\Lambda^2},\;\; \frac{\mathrm{d}c_i}{\mathrm{d}\ln\mu} = \beta_i^{(1)} + \beta_i^{(2)} && \big(\text{entanglement area law, spectral tower, and two-loop RGE}\big)\\
&\textbf{Q4 (quantum geometry)} && \underbrace{\mathcal{C}_{\mathrm{QG}}(t),\;\; \hat{\mathcal{H}}_{\mathrm{WDW}}\Psi = 0}_{\text{Q4a/b: Lorentzian geometric superposition and bounce}} \;\Big\|\; \underbrace{P[\sigma] \propto e^{-\beta S_{\mathrm{eff}}[\sigma]}}_{\text{Q4c: 3D Euclidean Regge ensemble}} && \big(\text{strictly distinguishing between Lorentzian and Euclidean weights}\big)\\
&\textbf{Q4b+/Q4d (dual-track complementarity)} && \underbrace{\text{4D Lorentzian WDW coupled chord (QG-4A)}}_{\text{4-DOF canonical chord}} \;\times\; \underbrace{\text{zero-Wick-rotation complex thimble (QG-4B)}}_{\text{1-DOF isotropic}} && \big(\text{each satisfies the corresponding WDW equation,}\;\mathrm{res}_{\mathrm{WDW}} \le 1.716\times 10^{-9}\big)
\end{aligned}
\;}
$$

## ④ One-Sentence Overview (One Line)

$$
\boxed{\;
\underbrace{\mathcal{M}_{D_6\to H_3}\;\text{(three-layer scale-free regulator)}}_{\text{Layer 1 SPD DEC}\;\to\;\text{Layer 2 ADM }\psi_c\;\to\;\text{Layer 3 intrinsic Regge}}
\;\times\;
\underbrace{\big(\text{Q1 single particle}\;\to\;\text{Q2 condensate}\;\to\;\text{Q3 vacuum loops}\;\to\;\text{Q4 quantum geometry}\big)}_{\text{strictly layered, zero-mixing four-rung quantum ladder}}
\;\longrightarrow\;
\underbrace{37\text{ reproducible physics experiments}}_{\text{strong, weak, electromagnetic, and gravitational}\;\times\;45\text{ Lean 4 anchors}}
\;}
$$

> **Frontispiece motto**: "One and the same quasicrystal regulator base, a common-origin spectral action, and a strictly layered four-rung quantum ladder—from atomic orbitals and the magnetic monopole, through dynamical Regge, to the Higgs and the shadow of gravity, we spell out what can be compiled, rerun, and formally verified; where we cannot prove it, we mark the boundary and leave the verdict to experiment and the scholarly community."
