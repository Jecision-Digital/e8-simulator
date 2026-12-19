# Appendix B: Master Table of Book-Wide Symbols, Physical Constants, Frozen Benchmark Constant Zones, and Convention I Conversions

> **Purpose of this appendix**: Across twelve chapters, three supplementary chapters, and 37 experiments, what most often trips a reader up is not the physics itself but "a Greek letter that means different things in two chapters" or "papers that differ by a factor of $2\times$ or $4\times$ in the Higgs quartic coupling." This appendix brings together the book's **anti-confusion symbol cross-reference**, **strictly partitioned table of physical constants**, **Convention I vs. mainstream-literature conversion table**, and **one-loop decay-width and metric-signature conventions** in one place, ready to consult and verify at any time.

---

## B.1 Book-Wide Core Symbol Table (with Anti-Confusion Red-Line Markers)

### 1. Three-Layer Regulator Geometry and Operator Symbols (CH02–CH04)

| Symbol | Exact definition | Layer | Anti-confusion red line |
| :---: | :--- | :---: | :--- |
| $\phi,\; \bar{\phi}$ | Golden ratio $\frac{1+\sqrt{5}}{2}$ and Galois conjugate $-\phi^{-1}$ | L1 | Do not confuse with the scalar field $\phi(x)$ or the Radion $\phi$ (the text distinguishes them clearly by context) |
| $D_6 \to H_3$ | Cut-and-project from the 6-dimensional even-sum integer lattice to a 3D icosahedral quasicrystal (point group $I_h / 2I$) | L1 | — |
| $w_{\mathrm{cut}},\; \mathbf{c}_\perp$ | Internal-space $E_\perp$ cut-and-project window radius (canonical `0.80`) and phason shift vector | L1 | — |
| $g_{ij},\; S$ | Layer 1 uniform SPD strain metric and unique positive-definite square root ($g = S^2$) | L1 | — |
| **$\psi_c(\mathbf{x})$** | **Layer 2 spatially varying ADM conformal factor** ($g_{ij} = \psi_c^4\delta_{ij} > 0$) | **L2** | **Absolutely not the quantum wavefunction $\psi(\mathbf{x})$!** It is a real-valued geometric ruler |
| $R_u^{(3)}$ | Discrete 3D ADM Ricci scalar curvature $-8\psi_{c,u}^{-5}(\Delta_{\mathrm{DEC}}\psi_c)_u$ | L2 | Peak at $\psi_c^* = \frac{5}{4} = 1.25$ |
| $\mathrm{d}_0,\; \mathrm{d}_1$ | DEC discrete gradient ($0 \to 1$-form) and discrete curl ($1 \to 2$-form) | L1–L2 | Topological identity $\mathrm{d}_1\mathrm{d}_0 \equiv 0$ holds exactly |
| $\star_0, \star_1, \star_2$ | Hodge-star diagonal geometric weights: $V_u,\; w_{uv} = A_{uv}^*/\ell_{uv},\; \ell_f^*/A_f$ | L1–L2 | Layer 2 curved conductance uses the geometric mean $\widetilde{w}_{uv} = \psi_{c,u}\psi_{c,v} w_{uv}$ |
| **$\sigma_e,\; \ell_e,\; s_k$** | **Layer 3 intrinsic logarithmic edge length** $\sigma_e = \ln\ell_e$ and squared edge lengths $s_k = \ell_{e_k}^2$ | **L3** | **Do not confuse with the Route A real scalar singlet field $\sigma(x)$!** Edge lengths always carry an edge index $e$ |
| $G_\sigma,\; M_\sigma$ | Tetrahedron $3\times 3$ intrinsic Gram matrix and $4\times 4$ intrinsic normal matrix $M_{ij} = \nabla\lambda_i\cdot\nabla\lambda_j$ | L3 | Simultaneously drives the Regge dihedral angles and the intrinsic positive-definite $P_1$ / Whitney operators |
| $\theta_{h,\sigma},\; \epsilon_h$ | Tetrahedron dihedral angle and hinge-edge deficit angle $\epsilon_h = 2\pi - \sum_{\sigma\supset h}\theta_{h,\sigma}$ | L3 | **It must keep its sign; never take the absolute value $\lvert\epsilon_h\rvert$** |
| $K^{(0)},\; S^{(1)}$ | Intrinsic $P_1$ FEM scalar stiffness and Whitney $1$-form Maxwell curl operator | L3 | Always positive semidefinite, and exactly satisfies $S^{(1)}\mathrm{d}_0 \equiv 0$ |

### 2. Four-Rung Quantum Ladder and High-Energy Phenomenology Symbols (CH05–CH11)

| Symbol | Exact definition | Ladder rung | Remarks |
| :---: | :--- | :---: | :--- |
| $\psi_u,\; \varphi_u$ | Q1 single-particle wavefunction and symmetric volume-weighted state vector $\varphi_u = \sqrt{V_u}\psi_u$ | Q1 | Strict probability normalization $\sum_u \lVert\varphi_u\rVert^2 \equiv 1$ |
| $H_{\mathrm{JR}},\; \Sigma$ | True $8V$ Wilson–Callias operator and fifth anticommuting chirality operator $\mathrm{diag}(+I_{4V}, -I_{4V})$ | Q1 | The double-wall mirror $H_R = X H_L X$ forms a $16V$ system |
| $H_u,\; \vec{\Phi}_u,\; q_e$ | Q2 complex Higgs field, $SU(2)$ three-component adjoint Higgs, and unit-quaternion link $q_e \in S^3$ | Q2 | Macroscopic condensate fields; probability normalization is not required |
| $X_A, P_A,\; \nu_k$ | Subregion Gaussian covariance matrix and Williamson symplectic eigenvalues ($\nu_k \ge \frac{1}{2}$) | Q3 | Computes the vacuum entanglement entropy $S_{\mathrm{EE}}(A)$ and the modular first law |
| $\mathcal{C}_{\mathrm{QG}},\; \mathcal{I}_{\mathrm{SD}}$ | BMV entanglement concurrence (Q4a) and HMC Schwinger–Dyson equipartition index (Q4c) | Q4 | $\mathcal{C}_{\mathrm{SC}} \equiv 0$; in thermal equilibrium $\mathcal{I}_{\mathrm{SD}} \equiv 1$ |
| $\lambda_h, \lambda_{h\sigma}, \lambda_\sigma$ | **Convention I** Higgs–real-singlet quartic coupling constants (Route A, `v0.8`) | Q3 / Q2 | See §B.3 for the complete conversion table |
| $\theta,\; \kappa_\lambda$ | Higgs–singlet mixing angle and triple-Higgs self-coupling ratio $\kappa_\lambda = c^3 - (v/v_\sigma)s^3$ | Q3 | $\sin\theta > 0 \Rightarrow \kappa_\lambda < 1$; $\sin\theta < 0 \Rightarrow \kappa_\lambda > 1$ |
| $\xi_4,\; \xi_3$ | Conformal curvature coupling constants: 4D $\xi_4 = \frac{1}{6}$, 3D $\xi_3 = \frac{1}{8}$ | L2 / Q3 | Appears in the 4D/3D dual-dimension discrete Weyl, the PS-3 UV lock (`H-1B`), and the `v0.9` ghost-free Radion ($Z^2 \equiv 1$) |
| $\Lambda_\phi,\; \gamma,\; Z^2$ | Route B Radion decay constant, ratio $\gamma = v/\Lambda_\phi$, and kinetic ghost-free discriminant | Q3 (EFT) | Cut off at $\sim 4\pi\Lambda_\phi$; strictly mutually exclusive with Route A |
| $d_s(\Lambda),\; \alpha(d_\perp)$ | Spectral dimension $\mathrm{d}\ln\mathcal{Z}/\mathrm{d}\ln\Lambda$ and higher-dimensional gravity shadow normalization $\sqrt{\frac{d_\perp}{2(d_\perp+2)}}$ | Q3 | $d_\perp = 3$ corresponds to the $D_6 \to H_3$ internal space $E_\perp$ |
| $r_{\mathrm{flat}},\; \mathrm{rel\_spread}_{O(5)},\; \mu_{\min}$ | Route A parent-group convergence diagnostics: $r_{\mathrm{flat}} = -\lambda_{h\sigma}/\sqrt{\lambda_h\lambda_\sigma}$, relative spread of the three couplings at $O(5)$, and its local minimum in $\mu$ | Q3 | `v0.9.3` `OP-MPS-01` (CH10B): `Neg-1000 r_flat = 0.705303700`; best `rel_spread_O5` `0.03375`–`0.05216` |

---

## B.2 Repository-Wide Partitioned Master Table of Physical Constants (Frozen Benchmark Constants vs. Exploratory Candidate Targets vs. 2026-12 IR / UV)

To comply with Article 4 of the constitution — "frozen benchmark constants (SSOT) and exploratory hypotheses are strictly partitioned" — this table assigns each constant to its source-code module:

### 1. Frozen Benchmark Constants of the Quasicrystal and Archived Papers (`sim-core::constants::ssot_papers` & `cw7`/`cw9`)

| Constant symbol | Exact value | Physical meaning and source |
| :--- | ---: | :--- |
| `PHI` ($\phi$) | `1.618033988749895` <!-- num-ok --> | Golden ratio $\frac{1+\sqrt{5}}{2}$ |
| `OMEGA_LOG` ($\omega_{\log}$) | `13.057005` | Parameter-free Pisot logarithmic angular frequency $2\pi / \ln\phi$ (full 10-digit value: `13.057005211`) |
| `CANONICAL_W0` ($w_0$) | `0.80` | Canonical cut-and-project ball radius of the $D_6 \to H_3$ internal space |
| $\alpha_{E_8}^{(D_6)}$ | `0.02694` <!-- num-ok --> | Earlier benchmark [P3B] entanglement area-law slope (the adaptive Planck-spacing black-hole area law (`B-4`) measured `0.027237`, a difference of `1.1%` <!-- num-ok -->) |
| $M_P$ | `1.22089e19 GeV` <!-- num-ok --> | Full Planck mass $G_N^{-1/2}$ |
| $M_{\mathrm{lat}}^{\mathrm{UV}}$ (`M_LAT_UV_GEV`) | `2.255e18 GeV` | $D_6$ quasicrystal UV cutoff energy scale ($\approx 0.926\,M_{\mathrm{Pl,red}}$ <!-- num-ok -->) |
| `M_KK_ISLAND1_GEV` / `ISLAND2` | `1.9166e17` / `3.576e17 GeV` | Fundamental KK-tower frequencies of the two surviving dynamical double-wall islands of `cw7` |
| `PS3_M_PS_GEV` / `PS3_M_GUT_GEV` | `1.11e11` / `1.0e16 GeV` | Earlier benchmark [P4] `PS-3` Pati–Salam breaking scale and grand-unification scale |
| `PS3_ALPHA_GUT_INV` ($\alpha_{\mathrm{GUT}}^{-1}$) | `41.406` | Earlier benchmark [P4] `PS-3` two-loop gauge-unification inverse coupling ($T_i = 9,\; N_W = 81$) |
| `ISLAND1_LAMBDA_UV_GEV` / `ISLAND2` | `8.944141e17` / `1.668823e18 GeV` | `v0.8` upper-bound energy scales of the two UV survivor islands |
| `UV_LAMBDA_H` window ($n_\nu = 1, 2, 0$) | `0.455237` / `0.509866` / `0.606983` | `H-1B` Higgs quartic coupling UV target window predicted by the single spectral action |

### 2. Electroweak and 2026-12 LHC Run-3 Observational Benchmark Constants (`cw8_higgs_inputs.rs`, `cw8_ewpo_sobol.rs`, `cw9_radion_spectrum.rs`)

| Constant symbol | Exact value | Source and use |
| :--- | ---: | :--- |
| `M_H_POLE_GEV` ($m_H$) | `125.11 ± 0.11 GeV` | Higgs pole mass (Run-3 combined benchmark) |
| `M_T_POLE_GEV` ($m_t$) | `172.57 ± 0.29 GeV` | Top-quark pole mass (PDG 2024–2026) |
| `M_Z_POLE_GEV` / `M_W_POLE_GEV` | `91.1876` / `80.3692 GeV` | Electroweak gauge-boson pole masses |
| `V_EW_GEV` ($v$) | `246.22 GeV` | Electroweak vacuum expectation value |
| `ALPHA_S_MZ` ($\alpha_s(M_Z)$) | `0.1180 ± 0.0009` | Strong coupling constant at $M_Z$ |
| `ALPHA_MZ_INV` / `ALPHA_EM_0_INV` | `127.951` / `137.035999` | Inverse electromagnetic couplings: $\alpha(M_Z)$ for EWPO, $\alpha(0)$ for on-shell $\gamma\gamma$ decay |
| `MU_H_OBS` ($\mu_H$) | `1.019 ± 0.039` | 2026 ATLAS+CMS global Higgs signal strength |
| `MU_MUMU_OBS` ($\mu_{\mu\mu}$) | `1.45 +0.37 / -0.35` <!-- num-ok --> | ATLAS Run-2+3 $H \to \mu^+\mu^-$ ($4.3\sigma$ <!-- num-ok -->) |
| `KAPPA_LAM` 95% CL / `BR_INV_95_MAX` | `[-0.71, +6.1]` / `0.107` <!-- num-ok --> | Di-Higgs trilinear coupling and invisible-decay upper limit |
| H125 3-channel precision measurements (`cw9`) | $\kappa_g = 1.00 \pm 0.05,\; \kappa_\gamma = 1.01 \pm 0.05,\; \kappa_V = 1.01 \pm 0.03$ | 3 degrees of freedom, 95% CL threshold $\chi^2_{H125} \le 7.815$ |
| PDG oblique-parameter ST ellipse ($U = 0$) | $\Delta S = -0.04 \pm 0.10,\; \Delta T = +0.01 \pm 0.12,\; \rho_{ST} = 0.93$ <!-- num-ok --> | 2 degrees of freedom, 95% CL threshold $\chi^2_{ST} \le 5.991$ <!-- num-ok --> |

### 3. Standard Model Fermion $\overline{\mathrm{MS}}$ Yukawa Table at $\mu = m_t$ (`cw9_acoustic_universe.rs`)

| Fermion | $t$ | $b$ | $\tau$ | $c$ | $\mu$ | $s$ | $d$ | $u$ | $e$ | $\nu_{\mathrm{eff}}$ ($0.05\,\mathrm{eV}$ <!-- num-ok -->) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **$y_f(m_t)$** | `9.328588e-1` | `1.550000e-2` | `1.000000e-2` | `3.200000e-3` | `5.480000e-4` | `2.850000e-4` | `1.500000e-5` | `7.550000e-6` | `2.991000e-6` | `2.870000e-13` |
| **$\Delta y_f/\sigma_w$** | `0.000000` | `2.862661` | `3.011866` | `3.369007` | `3.857391` | `4.023312` | `4.698502` | `4.842409` | `5.029990` | `7.590757` |

*(Here $t, b, \tau$ are taken directly from the Buttazzo two-loop $\overline{\mathrm{MS}}$ matching `buttazzo_msbar_at_mt`; the remaining charged fermions are documented values from standard one-loop running to $\mu = m_t$; $\nu_{\mathrm{eff}}$ is the $0.05\,\mathrm{eV}$ <!-- num-ok --> equivalent Dirac Yukawa.)*

---

## B.3 Master Potential-Convention Conversion Table: Convention I (This Simulator; Chamseddine–Connes Potential-Coefficient Convention) vs. Mainstream High-Energy Literature

High-energy physics papers commonly use three different coefficient conventions for the "Higgs $+$ real singlet" quartic potential; mixing them up immediately throws the $\beta$ function and unitarity off by $2\times$ or $4\times$! This table gives error-free conversions in one second:

| Convention name (representative literature) | Quartic-potential notation $V_4(H, \sigma)$ | Exact conversion to this simulator's **Convention I** | Pure-SM $\lambda_h(m_t)$ | $O(5)$ symmetry-limit condition |
| :--- | :--- | :--- | :---: | :--- |
| **Convention I (the sole standard of this book and `e8-simulator`; Chamseddine–Connes 2012 / Buttazzo)** | $\lambda_h (H^\dagger H)^2 + \lambda_{h\sigma}(H^\dagger H)\sigma^2 + \frac{1}{4}\lambda_\sigma\sigma^4$ | $\lambda_h,\; \lambda_{h\sigma},\; \lambda_\sigma$ (as is) | `0.125988` | $\lambda_h = \lambda_{h\sigma} = \lambda_\sigma = \lambda$<br>($\beta^{(1)} = 26\lambda^2,\; \beta^{(2)} = -348\lambda^3$) |
| **Convention II (commonly used by Gonderinger / Costa / Profumo)** | $\lambda_H (H^\dagger H)^2 + \frac{1}{2}\lambda_{HS}(H^\dagger H)\sigma^2 + \frac{1}{4}\lambda_S\sigma^4$ | $\lambda_H = \lambda_h,\; \lambda_{HS} = 2\lambda_{h\sigma},\; \lambda_S = \lambda_\sigma$ | `0.125988` | $\lambda_H = \frac{1}{2}\lambda_{HS} = \lambda_S$ |
| **Convention III (Luo–Xiao 2003 / Machacek–Vaughn standard normalization)** | $\frac{1}{2}\lambda_{\mathrm{LX}}(H^\dagger H)^2 + \frac{1}{2}\lambda_{m}(H^\dagger H)\sigma^2 + \frac{1}{4!}\lambda_{4}\sigma^4$ | $\lambda_{\mathrm{LX}} = 2\lambda_h,\; \lambda_m = 2\lambda_{h\sigma},\; \lambda_4 = 6\lambda_\sigma$ | `0.251976` <!-- num-ok --> | $\lambda_{\mathrm{LX}} = \lambda_m = \frac{1}{3}\lambda_4$ |

* **Key unambiguous conversion formulas under Convention I**:
  * Tree-level Higgs relation: $m_h^2 = 2\lambda_h v^2$ (no-mixing limit);
  * Absolute vacuum-stability conditions: $\lambda_h > 0 \;\land\; \lambda_\sigma > 0 \;\land\; \lambda_{h\sigma} > -\sqrt{\lambda_h\lambda_\sigma}$;
  * Exact tree-level $s$-wave scattering matrix ($16\pi a_0$): the diagonal entries are $6\lambda_h$ and $3\lambda_\sigma$, the off-diagonal entry is $2\lambda_{h\sigma}$; the $O(5)$ eigenvalues are $7\lambda, 2\lambda$, giving the upper bound $\lambda \le \frac{8\pi}{7}$; the pure-SM bound is $\lambda_h \le \frac{4\pi}{3}$;
  * Exact coefficient of $g_1^4 y_t^2$ in the SM two-loop $\beta_{\lambda_h}^{(2)}$ (GUT normalization $g_1 = \sqrt{5/3}\,g_Y$): $-\frac{19}{4}\times\frac{9}{25} = \mathbf{-\frac{171}{100}}$.

---

## B.4 One-Loop Trace Anomaly, Decay-Width Normalization, and Spacetime Signature Conventions

### 1. Trace Anomaly and Standard One-Loop Width Normalizations (`cw9_radion_spectrum.rs`, `v0.9.1` Benchmarked Against Djouadi's Textbook)
* **Gauge $\beta$-function coefficients**: $b_3 = +7$ (QCD, $N_f = 6$ above the top quark; low-energy thresholds are supplied automatically by $F_{1/2}(\tau_t)$ to $b_3^{(5)} = 7 + \frac{2}{3} = \frac{23}{3}$); $b_{\mathrm{EM}} = -\frac{11}{3}$ (low-energy matching automatically gives $c_{\gamma\gamma}/\gamma \to \frac{80}{9}$).
* **Exact one-loop width denominators**:
  $$\Gamma(\phi \to gg) = \frac{\alpha_s(m_\phi)^2\,m_\phi^3\,|c_{gg}|^2}{32\pi^3\,v^2}, \qquad \Gamma(\phi \to \gamma\gamma) = \frac{\alpha_{\mathrm{em}}(0)^2\,m_\phi^3\,|c_{\gamma\gamma}|^2}{256\pi^3\,v^2}.$$
  *(In the pure-SM limit at $m_H = 125.11\,\mathrm{GeV}$, this exactly reproduces $\Gamma_{\mathrm{LO}}(h \to gg) \approx 0.195\,\mathrm{MeV}$ and $\Gamma(h \to \gamma\gamma) \approx 9.2\,\mathrm{keV}$ <!-- num-ok -->!)*
* **Extra-dimension normalization coefficients** $|\alpha(d_\perp)| = \sqrt{\frac{d_\perp}{2(d_\perp + 2)}}$:
  * $d_\perp = 1$: `0.408248290` ($\alpha^2 = 1/6$);
  * $d_\perp = 3$: `0.547722558` ($\alpha^2 = 3/10$);
  * $d_\perp = 6$: `0.612372436` ($\alpha^2 = 3/8$);
  * $d_\perp = 7$: `0.623609564` ($\alpha^2 = 7/18$).

### 2. Metric Signature and Discrete Orientation Conventions
* **3D spatial slice and Euclidean path integral**: Throughout the repository, the 3D spatial DEC (Layer 1–2) and the 3D intrinsic Regge (Layer 3) both use the standard **Euclidean positive-definite signature** $(+, +, +)$; the 4D photon caliper and Pisot lock (`C-1`) likewise compute the 4D spectral action in Euclidean signature $(+, +, +, +)$ via the heat-kernel trace $\mathrm{Tr}\,e^{-D^2/\Lambda^2}$.
* **Real-time Lorentzian evolution (Q1 / Q2 / Q4a–b)**: Uses the time-evolution operator $e^{-i H t}$ (natural units $\hbar = c = 1$); for physical wavenumbers and dispersion relations, $(-, +, +, +)$ and $(+, -, -, -)$ are completely equivalent physically; the real mathematical obstacle is the sign problem between the Euclidean positive weight $e^{-S_E}$ and the Lorentzian complex oscillatory weight $e^{+i S_L}$ (see Chapter 8).
* **Oriented edges and Peierls phases**: Each global undirected edge is stored as the strictly ascending pair `[u, v]` ($u < v$); the $U(1)$ link phase along $u \to v$ is $e^{+i A_{uv}}$, and the reverse $v \to u$ automatically takes the conjugate $e^{-i A_{uv}}$, ensuring the Hamiltonian is strictly Hermitian!

---

## B.5 Quick Reference for Abbreviations and Experiment Names

| Abbreviation | Full name / plain language |
| :--- | :--- |
| GHY | Gibbons–Hawking–York boundary term (the boundary compensation in the variational principle of general relativity) |
| Kuhn tetrahedron | The 6 congruent tetrahedra obtained by cutting a cube along a body diagonal |
| BB / Armijo | Barzilai–Borwein step size and Armijo line search (step-size strategy for numerical optimization) |
| BSSN | Baumgarte–Shapiro–Shibata–Nakamura, a hyperbolic evolution system commonly used in 3+1 numerical relativity |
| CDT | Causal Dynamical Triangulations (a Lorentzian lattice-gravity framework) |
| MRRR | Multiple Relatively Robust Representations, a high-precision symmetric eigenvalue algorithm |
| PSI / ILL | Paul Scherrer Institute / Institut Laue–Langevin (ultracold-neutron short-range gravity tests) |
| PDG | Particle Data Group, the global particle-physics data compilation |
| EWPO | Electroweak Precision Observables ($S$, $T$, $U$, $\Delta m_W$, etc.) |
| CERN YR4 | CERN's LHC Higgs cross-section benchmark report |
| LZ | LUX-ZEPLIN: liquid-xenon dark-matter direct-detection experiment |
| Derrick virial lock | Energy–scale variation check of Derrick's theorem |
| LISA | Laser Interferometer Space Antenna (space-based gravitational-wave detection) |
| FCC-ee | The electron–positron stage of the Future Circular Collider |
| Hyper-K | Hyper-Kamiokande, a large water Cherenkov neutrino experiment |
| HL-LHC | High-Luminosity LHC |
| JUNO | Jiangmen Underground Neutrino Observatory |
| DDD / DOD | Domain-Driven Design / Data-Oriented Design |
| KK tower | The discrete vibrational modes of extra compact dimensions, which, seen from 4D, look like a succession of ever heavier particles (see Chapter 10) |
| HT+Daisy / 1L-Daisy | Two approximations to the early-universe effective potential: high-temperature expansion plus Daisy loop resummation / full one-loop plus Daisy (see Chapter 9) |
| MOTS | Marginally outer trapped surface: the outermost closed trapped surface, i.e., the black-hole apparent horizon (used for the area law and horizon diagnostics) |
| Three rulers | First ruler = the spatial scale (photons / fermions); second ruler = the matter, nucleon, and electromagnetic-topology scale; third ruler = quantum gravity |

---

## B.6 Version, Commit, and `VERIFIED_TREE_SHA` Cross-Reference

| Version | commit | `VERIFIED_TREE_SHA` | Corresponding text |
| :--- | :--- | :--- | :--- |
| `sim-v0.9.2` | `44c2d02` | `6b88622fe621bcfbbc09e0e75a70bbbb9f1f7fbf` | Chapter 8 · Continuation (`QG-4A` / `QG-4B`) |
| `sim-v0.9.3` | `tag sim-v0.9.3` | — (tree SHA recorded in the annotated tag) | Chapter 10 · Continuation (`OP-MPS-01`) |

> Earlier versions, Lean module changes, and the full version chronology are in Chapter 12, §12.7; this table lists only the two latest sealed versions cited in this book.

