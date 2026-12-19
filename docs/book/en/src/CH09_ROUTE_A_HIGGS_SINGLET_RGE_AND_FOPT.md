# Chapter 9: When the Higgs Meets a New Singlet — Route A's Two-Loop Running and the Electroweak Phase Transition

The previous eight chapters built the stage, the four-rung quantum ladder, and the quantum geometry. This chapter takes them into the real world for the first time. We start with a concrete question: if the Standard Model is extended by nothing more than one renormalizable real scalar singlet σ, can it simultaneously meet the high-energy UV boundary conditions, survive the 2026 LHC filters, and leave a testable electroweak phase-transition signal in the early universe? That route is Route A.

> **Learning objectives for this chapter**:
> 1. **The pure Standard Model's two-sided scissors conflict**: Why does running upward from the measured Higgs mass $125.11\,\mathrm{GeV}$ drive the quartic coupling below zero at $\mu_{\mathrm{inst}} = 2.684523\times 10^{10}\,\mathrm{GeV}$ and sever the link to the `v0.7` UV-island target $[0.455237,\; 0.606983]$ completely?
> 2. **Convention I, the exact $O(5)$ two-loop symmetry limit, and eliminating the two-loop spurious fixed point**: How did we catch, in the code itself, the fake perturbative point $\lambda_{\mathrm{FP}} \approx 11.7981$ that slips under the $4\pi$ threshold, and rule it out with exact $s$-wave tree-level unitarity?
> 3. **The 2026 LHC four-track survival map**: Why are both `95 GeV` (out on the broken and conserved branches alike) and the `500 GeV` mixed state excluded? Why do both the **`750–1500 GeV` razor corridor** (satisfying $m_\sigma \lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$) and the $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ superheavy companion that does three jobs at once survive?
> 4. **The great master–servant reversal (the $\sigma \to H$ dragging of the negative-portal benchmark `Neg-1000`)**: In the all-green negative-portal branch ($m_\sigma = 1000\,\mathrm{GeV},\; \sin\theta = -0.1125$), why do we say that "the Higgs had no Mexican hat to begin with; the interface singlet $\sigma$ condensed first and dragged it out of the vacuum"?
> 5. **The Q3 $\to$ Q2 early-universe electroweak phase-transition pipeline (0D $\to$ 1D $\to$ 3D)**: Why does the TeV broken branch have no strong first-order transition, while the $116\text{--}125\,\mathrm{GeV}$ $\mathbb{Z}_2$ golden window runs into "strong supercooling trapping" and an LZ pincer? It also covers the 3D bubble wall's multi-orbit spherical-symmetry diagnostic (the origin $I_h$ single-orbit self-check `2.528e-16`, and the 62-direction D6 `7.760e-2` comparable to Z3 `7.935e-2`) and the 1D free two-field baseline `S3/T = 770.33`!

---

## 9.1 Plain-Language Intuition: From a "Paper Model" to a "Conditional Proposition Squeezed from Both Sides"

In particle physics, guessing a new particle is easy: make it infinitely heavy and its couplings infinitely small, and no experiment will ever catch it. Such a claim has no scientific value.

`v0.8` takes the opposite approach: a two-sided pincer on a razor-sharp **conditional proposition** that experiment could falsify at any moment:
* **The upper red line (the high-energy UV starting islands, from the 4D/3D dual-dimensional discrete Weyl and PS-3 UV lock (`H-1B`) of Chapters 6–7 together with `sim-v0.7.0` hard wall 3)**:
  On the two dynamical double-wall survivor islands that pass the PSI/ILL and zero-Landau-pole tests — **Island 1** ($\Lambda_{\mathrm{UV}} = 8.944141\times 10^{17}\,\mathrm{GeV}$) and **Island 2** ($\Lambda_{\mathrm{UV}} = 1.668823\times 10^{18}\,\mathrm{GeV}$) — a single spectral action pins the Higgs quartic coupling to a narrow window:
  $$\lambda_h(\Lambda_{\mathrm{UV}}) \;\in\; \big[\mathbf{0.455237},\;\; \mathbf{0.606983}\big] \qquad (n_\nu = 2 \text{ corresponds to } \mathbf{0.509866}).$$
* **The lower red line (the 2026-12 LHC Run-3 and PDG (Particle Data Group) infrared experimental bounds)**:
  At the electroweak scale we lock in all the latest measured benchmarks: $m_H = \mathbf{125.11}\,\mathrm{GeV}$, $v = \mathbf{246.22}\,\mathrm{GeV}$, $m_t = \mathbf{172.57} \pm \mathbf{0.29}\,\mathrm{GeV}$, $\alpha_s(M_Z) = \mathbf{0.1180} \pm \mathbf{0.0009}$, the global Higgs signal strength $\mu_H = 1.019 \pm 0.039$, ATLAS $4.3\sigma$ $H \to \mu^+\mu^-$, the di-Higgs $\kappa_\lambda \in [-0.71, +6.1]$, plus the 1-loop EWPO (electroweak precision observables) $(S, T, U, \Delta m_W)$ and the direct resonance search $pp \to \sigma \to hh / ZZ$!

### The Pure Standard Model's Two-Loop Vacuum-Instability Verdict (`cw8_singlet_rge` External Table 1)

We add no new particles yet. Using only Buttazzo two-loop $\overline{\mathrm{MS}}$ threshold matching (tree-level values must never be substituted here!), we compute the exact initial values at $\mu_0 = m_t$: **`lam_mt = 0.125988`**, **`yt_mt = 0.932859`**, then run upward with the two-loop RGE all the way to $10^{18}\,\mathrm{GeV}$:
1. **The vacuum turns negative halfway up**: at the central values $(m_t = 172.57,\; \alpha_s = 0.1180)$, the heavy top quark's $-6 y_t^4$ pull drags $\lambda_h(\mu)$ below zero at **`mu_inst = 2.684523e10 GeV`**, and it bottoms out at **`lam_min = -0.011567`**! (At the Buttazzo benchmark point $(173.34, 0.1184)$ we reproduce **`mu_inst = 4.498203e9 GeV`** and **`lam_min = -0.015573`** exactly!)
2. **The connection to the `v0.7` UV islands is severed completely**: by the time the running reaches Island 1 and Island 2, the pure SM has only **`lam_Island1 = -0.011542`** and **`lam_Island2 = -0.011502`** left, still short of the target $+0.455237\text{--}+0.606983$ by a chasm of almost $+0.5$!
3. **Gauge non-unification, reconciled honestly**: at $10^{16}\,\mathrm{GeV}$ the three gauge couplings of the pure SM are **`alpha_1^-1 = 37.8116`**, **`alpha_2^-1 = 45.6661`**, **`alpha_3^-1 = 44.9883`** (near misses; grand unification requires the `PS3_bridge` below).

**Conclusion**: Under the UV boundary conditions of `sim-v0.7.0`, the pure Standard Model cannot make the connection — **the new scalar field $\sigma$ is not a guess pulled from thin air but the minimal solution jointly dictated by the upper and lower boundaries.**

### 9.1.1 How This Chapter Proceeds: See the Break, Then Find the Minimal Solution

The five sections of this chapter follow one chain of reasoning:

* **First, face the Standard Model's own trouble** (this section): the pure SM Higgs quartic coupling turns negative at high energy and misses the UV-island target of Chapter 7 completely, so the new particle is not decoration; it is what repairs the broken link.
* **Then establish exact computational rules** (next section): fix the potential convention to Convention I, verify the $O(5)$ two-loop symmetry limit, and rule out the spurious fixed point with $s$-wave unitarity; without these checks no later surviving point counts.
* **Stack on the 2026 LHC filters** (the section after): put the RGE, electroweak precision observables, di-Higgs and di-$Z$ resonances, dark matter, and global vacuum conditions together and see which branches survive.
* **Finally, ask the early universe** (the section after that): feed the surviving points into the finite-temperature effective potential and work through the 0D phase-transition scan, 1D nucleation, and 3D bubble wall in turn, making clear which points fall to strong supercooling or to LZ.
* **The last section** gathers the code, Lean anchors, and boundaries; complete row-by-row values are in the corresponding results tables.

The point of this order is that each filter layer narrows the candidate parameter space; we are not lining up many experiments side by side into a wall.

---

## 9.2 Unified Mathematical Derivation: Convention I, the $O(5)$ Two-Loop Symmetry Limit, and Eliminating the Two-Loop Spurious Fixed Point

> **Speed-read guide**: if you mainly care about code operation and numerical verdicts, you can skim this section's convention and two-loop algebra and go straight to the four-track survival map (§9.3).


### 9.2.1 Locking the One Potential Convention (Convention I) and Exact Closed-Form Inversion

> **First, a two-dimensional valley analogy**: Think of $(\lambda_h,\lambda_{h\sigma})$ as two directions of a valley. The eigenvalues of the mass matrix determine where the valley floor lies, and the mixing angle determines which direction we cut along. The Cauchy interlacing sign law says that if the new particle is lighter than the Higgs, this valley collapses along one axis; below we turn that statement into algebra.


The whole book and the entire codebase lock **Convention I (the Chamseddine–Connes spectral-action convention)**, avoiding the $2\times / 4\times$ factor confusion between conventions in the literature:
$$V(H, \sigma) \;=\; \lambda_h\,(H^\dagger H)^2 + \lambda_{h\sigma}\,(H^\dagger H)\,\sigma^2 + \frac{1}{4}\lambda_\sigma\,\sigma^4 - \mu_h^2\,H^\dagger H - \frac{1}{2}\mu_\sigma^2\,\sigma^2.$$

In the **$\mathbb{Z}_2$ broken phase** ($\langle\sigma\rangle = v_\sigma \neq 0$), the $2\times 2$ mass-squared matrix is $\mathcal{M}^2 = 2\begin{pmatrix} \lambda_h v^2 & \lambda_{h\sigma} v v_\sigma \\ \lambda_{h\sigma} v v_\sigma & \lambda_\sigma v_\sigma^2 \end{pmatrix}$. From the physical masses $(m_h, m_\sigma)$ and the mixing angle $\theta$ (writing $c = \cos\theta,\; s = \sin\theta$) we can invert these directly in closed form:
$$\lambda_h = \frac{m_h^2 c^2 + m_\sigma^2 s^2}{2 v^2}, \qquad \lambda_\sigma = \frac{m_h^2 s^2 + m_\sigma^2 c^2}{2 v_\sigma^2}, \qquad \lambda_{h\sigma} = \frac{(m_\sigma^2 - m_h^2)\,s\,c}{2 v v_\sigma},$$
$$\Delta\lambda_{\mathrm{tree}} \;\equiv\; \lambda_h - \frac{m_h^2}{2 v^2} \;=\; \frac{(m_\sigma^2 - m_h^2)\,s^2}{2 v^2}, \qquad \kappa_\lambda \;\equiv\; \frac{\lambda_{hhh}}{\lambda_{hhh}^{\mathrm{SM}}} \;=\; c^3 - \frac{v}{v_\sigma}\,s^3.$$

Two properties, both machine-proved and locked in **`HiggsSinglet.lean`**, follow directly from these two formulas:
1. **The Cauchy interlacing sign law**: Only when the new particle is **heavier than the Higgs** ($m_\sigma > m_h$) does tree-level mixing supply the positive threshold lift $\Delta\lambda_{\mathrm{tree}} > 0$ that rescues the vacuum; if the new particle is **lighter than the Higgs** (such as $m_\sigma = 95\,\mathrm{GeV}$), $\Delta\lambda_{\mathrm{tree}} < 0$ instead pushes the vacuum deeper toward the cliff!
2. **The $\pm\sin\theta$ sign asymmetry**: $\kappa_\lambda$ contains the odd term $s^3$, and the two-loop $\beta$ function contains the odd term $-\lambda_{h\sigma}^3$, so positive and negative mixing angles ($\sin\theta > 0$ vs. $\sin\theta < 0$) are two branches whose physics differs sharply!

### 9.2.2 The Exact $O(5)$ Two-Loop Symmetry-Limit Lock (Machacek–Vaughn 11 Coefficients, Zero Discrepancies)

Because $H^\dagger H = \frac{1}{2}\sum_{a=1}^{4} \phi_a^2$ and $\sigma = \phi_5$, when $\lambda_h = \lambda_{h\sigma} = \lambda_\sigma = \lambda$ and the gauge and Yukawa couplings are switched off, the quartic potential has exact $O(5)$ spherical symmetry: $V_4 = \frac{\lambda}{4}(\sum_{a=1}^{5}\phi_a^2)^2$! In `cw8_singlet_beta.rs` we implement the complete 10-coupling two-loop $\beta$ functions ($(g_1, g_2, g_3, y_t, y_b, y_\tau, y_\nu, \lambda_h, \lambda_{h\sigma}, \lambda_\sigma)$), with a first-principles check that pins the SM $g_1^4 y_t^2$ coefficient to exactly $-\frac{171}{100}$; in the $O(5)$ limit all three scalar $\beta$ functions reduce exactly to:
$$\beta_\lambda^{(1),O(5)} \;=\; 2(5 + 8)\lambda^2 \;=\; \mathbf{26}\,\lambda^2, \qquad \beta_\lambda^{(2),O(5)} \;=\; -12(3\cdot 5 + 14)\lambda^3 \;=\; \mathbf{-348}\,\lambda^3,$$
The measured numerical residual is $\le \mathbf{4.441\times 10^{-16}}$ (RK4 step-size convergence $|\Delta\lambda| \le \mathbf{4.219\times 10^{-15}}$)!

### 9.2.3 Ruling Out the Two-Loop Spurious UV Fixed Point ($\lambda_{\mathrm{FP}} \approx 11.80$)

When the early `v0.8` reconnaissance finished its first batch of tables, we caught a case that is easy to misjudge: some large-mixing-angle points (such as $1000\,\mathrm{GeV}, \sin\theta = +0.20$) run upward and all stall near $\lambda \approx 11.80$, below $4\pi = 12.566$ <!-- num-ok -->, so a naive threshold check would call them legitimate!

The reason is visible at once in the $O(5)$ two-loop equation. In plain terms, `s-wave unitarity` says that "the scattering probability for two particles colliding head-on cannot come out above 100%"; at large coupling the perturbative formula blows past this ceiling, so we use the largest eigenvalue of the $s$-wave scattering matrix, $\lvert \mathrm{Re}\,a_0\rvert \le \frac{1}{2}$, as a guardrail.
$$\frac{\mathrm{d}\lambda}{\mathrm{d}t} = \frac{26\lambda^2}{16\pi^2} - \frac{348\lambda^3}{(16\pi^2)^2} = 0 \quad\Longrightarrow\quad \lambda_{\mathrm{FP}}^{\mathrm{spurious}} = \frac{26\times 16\pi^2}{348} = \mathbf{11.7981} < 4\pi! $$ <!-- num-ok -->
At $\lambda \approx 11.80$ the two-loop term already cancels the one-loop term by $100\%$, so perturbation theory has long since failed completely! We therefore immediately added, in `v0.8`, the exact Convention I tree-level $J = 0$ **$s$-wave perturbative unitarity matrix** (largest eigenvalue $|\mathrm{Re}\,a_0| \le \frac{1}{2}$):
$$16\pi\,a_0 \;=\; \begin{pmatrix} 6\lambda_h & 2\lambda_{h\sigma} \\ 2\lambda_{h\sigma} & 3\lambda_\sigma \end{pmatrix} \;\Longrightarrow\; a_0^{\max} = \frac{1}{32\pi}\left(6|\lambda_h| + 3|\lambda_\sigma| + \sqrt{(6|\lambda_h| - 3|\lambda_\sigma|)^2 + 16\lambda_{h\sigma}^2}\right) \le \frac{1}{2}.$$
*(As a side check, the pure SM automatically recovers the Lee–Quigg–Thacker bound $\lambda_h \le \frac{4\pi}{3} \approx 4.189$; the $O(5)$-limit eigenvalues are exactly $7\lambda, 2\lambda \implies \lambda \le \frac{8\pi}{7} \approx 3.590$ <!-- num-ok -->, which removes every spurious fixed point!)*

---

## 9.3 The 2026 LHC Panoramic Four-Track Survival Map (`v0.8` Plus the `v0.8.1` Finely Calibrated Final Tally)

> **A note on names and table numbers**: `Pos-1000`/`Neg-1000` in this section are rows 5 and 6 of the original scan `results/w8_2_sm_bsm_scan/tables.txt` (formerly `Row #5`/`Row #6`), the positive- and negative-portal 1000 GeV benchmark solutions (`Pos-1000`: $\sin\theta=+0.1100$; `Neg-1000`: $\sin\theta=-0.1125$), also relisted as external Table 1 in `results/w8_4_mps_o5_probe/tables.txt`. External Table 1A, external Table 4, and the like in the text are external table numbers from `results/.../tables.txt`; this book does not reprint the large scan tables.


We stack the two-loop RGE, exact $s$-wave unitarity, a deterministic 3D Sobol scan (`4096` vs `8192` points with all 9 stages differing by $\le 0.23\,\mathrm{pp}$ <!-- num-ok -->), the closed-form 1-loop EWPO (branch-cut-free 16-point Gauss–Legendre $\Delta S, \Delta T, \Delta U, \Delta m_W$), the **direct LHC resonance $pp \to \sigma \to hh / ZZ$** (CERN YR4 tables, the LHC Higgs cross-section benchmark report, finely calibrated in `v0.8.1`), the $T = 0$ global electroweak vacuum, and LUX-ZEPLIN (LZ) nucleon scattering into one filter, and obtain the selection funnel across the entire parameter space:

* **The 3D Sobol global selection funnel (parameter dimensions: $m_\sigma$, $\lambda_\sigma$, $\sin\theta$; $N = 8{,}192$, `cw8_sm_bsm_scan` external Table 1B)**:
  `total (100%)` $\to$ `ir&&ewpo (79.9072%)` $\to$ `+stable_all (39.4897%)` $\to$ `+pert_pass (36.6577%)` $\to$ **`+unitarity_pass (23.7793%)`** (a 35% cut of the fake perturbative points!) $\to$ **`+dual_uv_hit (0.5249%, only 43/8192 points!)`**.

### 9.3.1 Exact Life-or-Death Verdicts for the Four Candidate Tracks

First, a word on what "branch" means here. $\langle\sigma\rangle\neq0$ is the $\mathbb{Z}_2$ broken branch, in which the singlet $\sigma$ mixes with the Higgs; $\langle\sigma\rangle=0$ is the conserved branch, in which $\sigma$ does not acquire a vacuum expectation value. The sign of the mixing angle $\sin\theta$ defines two further branches, because the two-loop $\beta$ functions contain odd terms. The superheavy $M_{\mathrm{PS}}$ solution, finally, uses one very heavy companion to tie together gauge unification, neutrino mass, and the UV boundary conditions.


| Candidate companion branch | Exact survival corridor / key measured values | Final verdict | Key physical mechanism and killer channel |
| :--- | :--- | :---: | :--- |
| **1. `95 GeV` light companion**<br>(broken mixed state + $\mathbb{Z}_2$ conserved) | The broken branch with $N=2048$ gives **`0`** stable points; the conserved branch passes the RGE at $\lambda_{h\sigma} \in [0.295315, 0.296540]$ but reports `global_ew_vac_ok = false` | **Out on both branches** | The broken branch receives a negative Cauchy-interlacing shift $\Delta\lambda_{\mathrm{tree}} < 0$; the conserved branch violates the $T = 0$ global electroweak vacuum (which needs $m_\sigma > \mathbf{114.34}\,\mathrm{GeV}$!) |
| **2. `150–500 GeV` broken mixed state** | `500 GeV (+0.22)`: $\sigma_{hh} = \mathbf{55.95}\,\mathrm{fb}$ vs the bound `25.00 fb`; $\sigma_{ZZ} = \mathbf{49.14}\,\mathrm{fb}$ vs the bound `50.00 fb` | **Excluded by the LHC** | The $200\text{--}300\,\mathrm{GeV}$ region collides with $\mu_H$ ($\chi^2_{\mathrm{IR}} = 22\text{--}163$); `500 GeV` overshoots the direct di-Higgs resonance by $2.2\times$ and is excluded outright! |
| **3. `750–3000 GeV` scan (root-finding in external Table 1A of `results/w8_2_sm_bsm_scan/tables.txt`; main recommendation `750–1500 GeV`)**<br>(the collider's golden hunting ground) | `750 GeV (+0.1475)`: $\sigma_{hh} = \mathbf{3.2527}\,\mathrm{fb}$ (`< 12`), $\sigma_{ZZ} = \mathbf{3.4844}\,\mathrm{fb}$ (`< 15`);<br>`1000 GeV (+0.1100)`: $\sigma_{hh} = \mathbf{0.4035}\,\mathrm{fb}$ (`< 7`), $\sigma_{ZZ} = \mathbf{0.5057}\,\mathrm{fb}$ (`< 10`);<br>`1500 GeV (+0.0750)`: $\sigma_{hh} = \mathbf{0.0692}\,\mathrm{fb}$, $\sigma_{ZZ} = \mathbf{0.0912}\,\mathrm{fb}$ | **Survives every threshold** | Hugs the hyperbola $m_\sigma \lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ <!-- num-ok -->; taking the exact $1000\,\mathrm{GeV}$ corridor as an example: the `+1` branch is $[0.109000, 0.112512]$ and the `-1` branch is $[0.111157, 0.114835]$; with an extremely narrow width $\Gamma/m_\sigma \approx 1\%$, it awaits direct testing by the full Run-3 dataset and HL-LHC! |
| **4. `10^8–1.11e11 GeV` superheavy companion**<br>(Pati–Salam / Seesaw bridge) | `1.00e10 GeV (y_nu=0)`: $\lambda_{h\sigma} \in [0.195387, 0.204869]$ all green;<br>`PS3_bridge` $M_{\mathrm{PS}} = 1.110\times 10^{11}\,\mathrm{GeV}$ critical $m_t^{\max}$: $\alpha_s = 0.1180 \to \mathbf{172.175901}$ (`-1.36σ`), $\alpha_s = 0.1189 \to \mathbf{172.501843}$ (`-0.24σ`), $\alpha_s = 0.1195 \to \mathbf{172.719181}$ (`+0.51σ`) | **Joint $1\sigma$ survival** | **Three birds with one stone**: the same superheavy singlet at $M_{\mathrm{PS}}$ unifies the three gauge forces to `0.06%` precision <!-- num-ok -->, gives $N_R$ its mass and, through the seesaw, yields a $0.05\,\mathrm{eV}$ neutrino, and settles the Higgs vacuum securely into the `v0.7` UV island at the cliff edge! |

### 9.3.2 A Reversal of Perspective: "$\sigma$ Gives Birth to the Higgs" in the Negative-Portal Benchmark `Neg-1000` ($1000\,\mathrm{GeV}, \sin\theta = -0.1125$)

Plugging the all-green survival point `Neg-1000` (`v_sigma = 1656.2523 GeV`, `lam_h = 0.231843`, `lam_hs = -0.134913`, `lam_s = 0.1800`, `lam_h_UV1 = 0.494751`, `lam_h_UV2 = 0.516664`) back into the original bare-mass-squared formulas $m_{H,0}^2 = -\lambda_h v^2 - \lambda_{h\sigma} v_\sigma^2$ and $m_{\sigma,0}^2 = -\lambda_\sigma v_\sigma^2 - \lambda_{h\sigma} v^2$ gives a clean algebraic result <!-- num-ok -->:
* **The singlet $\sigma$'s bare mass squared is negative**: $m_{\sigma,0}^2 = -(696.8\,\mathrm{GeV})^2 < 0$ (it is the only engine that actively breaks the symmetry as the universe cools!); <!-- num-ok -->
* **The Higgs's bare mass squared, however, is positive**: $m_{H,0}^2 = +(596.7\,\mathrm{GeV})^2 > 0$ (originally just a completely stable, ordinary bowl-shaped minimum, with no Mexican hat at all!); <!-- num-ok -->
* Once $\sigma$ condenses first to $v_\sigma = 1656.2523\,\mathrm{GeV}$, the negative portal term $\lambda_{h\sigma} v_\sigma^2 = -370{,}090\,\mathrm{GeV}^2$ drags the Higgs effective mass squared down to $-14{,}055\,\mathrm{GeV}^2 < 0$, and only then does the $v = 246.22\,\mathrm{GeV}$ electroweak vacuum grow! <!-- num-ok -->

In the mathematics of `Neg-1000`, then, **it is not so much $\sigma$ that is the Higgs's companion; rather, the $125.11\,\mathrm{GeV}$ Higgs is the companion shadow that the interface geometric singlet $\sigma$ has dragged out of the vacuum!**

---

## 9.4 The Q3 $\to$ Q2 Early-Universe Electroweak Phase-Transition Pipeline: 0D $\to$ 1D $\to$ 3D $D_6$ Bubble Wall (`v0.8`)

In Chapter 5 (`v0.7` hard wall 2) we demonstrated nonequilibrium CP chiral quenching in the $16V$ Callias zero mode; for the whole early universe to actually leave thermal equilibrium and complete electroweak baryogenesis, a **strong first-order electroweak phase transition (Strong FOPT, $v_c / T_c > 1$)** is required. `cw8_fopt_potential.rs` and `cw8_d6_fopt.rs` run the full three-layer check along **Q3 (Daisy effective potential) $\to$ 1D $O(3)$ nucleation $\to$ Q2 (3D $D_6$ bubble wall)**:

### 9.4.1 The 0D Thermally Resummed Phase-Transition Scan with Daisy (`HT+Daisy` vs. Full `1L-Daisy`)


Two names need defining first: HT+Daisy denotes adding Daisy ring resummation to the high-temperature expansion, whereas 1L-Daisy uses the complete one-loop finite-temperature effective potential plus Daisy resummation. Both approximate the early-universe effective potential; they differ in how many finite-temperature one-loop terms are kept.

$S_3/T$ is "the nucleation action divided by temperature": $S_3$ is the critical-bubble action for tunneling from the false vacuum to the true vacuum in 3D Euclidean space. Nucleation becomes harder the larger $S_3/T$ is; thermal nucleation usually requires $S_3/T \lesssim 140$, and values of several hundred or more mean strong supercooling or trapping. In the table, $T_c$ is the critical temperature at which the two minima have equal energy, and $v_c$ is the true-vacuum expectation value at $T_c$; $v_c/T_c>1$ indicates a strong first-order transition.

1. **The TeV broken branch gives `NO_STRONG_FOPT`**: for the surviving broken-branch points at `750 / 1000 GeV`, a positive-definite mass determinant forces $\lambda_{h\sigma}^2 < \lambda_h\lambda_\sigma$; without an explicit cubic term there is no tree-level potential ridge between two minima, hence no strong first-order transition.
2. **The $\mathbb{Z}_2$-conserved golden FOPT window ($m_\sigma \in [116, 125]\,\mathrm{GeV},\; \lambda_\sigma = 0.05,\; \lambda_{h\sigma} = 0.296$)**:
   Here both conditions happen to hold — "$m_\sigma > 114.34\,\mathrm{GeV}$ (the $T=0$ electroweak vacuum is the true ground state)" and "$\mu_\sigma^2 = \lambda_{h\sigma} v^2 - m_\sigma^2 > 0$ (a two-step transition ridge exists for $m_\sigma < 133.96\,\mathrm{GeV}$)" <!-- num-ok --> — and as the temperature drops a two-step transition $(0,0) \to (0, w_s(T)) \to (v(T), 0)$ occurs:

| Benchmark point | Critical temperature $T_c\;[\mathrm{GeV}]$ | $v_c\;[\mathrm{GeV}]$ | $v_c / T_c$ (`HT+Daisy`) | $v_c / T_c$ (`1L-Daisy`) | 1D nucleation and supercooling diagnostic (external Table 3) |
| :--- | ---: | ---: | ---: | ---: | :--- |
| **golden `116 GeV`** | `64.081` | `226.446` | **`3.5337`** | `0.0000` *(1L false vacuum lower)* | No root for $S_3/T = 140$ (strong-supercooling trapping) |
| **golden `118 GeV`** | `88.683` | `201.273` | **`2.2696`** | **`3.7288`** | $S_3/T_{\mathrm{ref}} = 10867.2715$, Derrick **`1.00014`** (trapped) |
| **golden `120 GeV`** | `106.951` | `172.322` | **`1.6112`** | **`2.3398`** | $S_3/T_{\mathrm{ref}} = 2572.0548$, Derrick **`1.00053`** (trapped) |
| **golden `122 GeV`** | `121.940` | `137.140` | **`1.1247`** | **`1.8398`** | $S_3/T_{\mathrm{ref}} = 739.2012$, Derrick **`1.00010`** (trapped) |
| **golden `125 GeV`** | `139.594` | `49.973` | `0.3580` | `1.4740` | **The only thermal-nucleation root**: $T_n = \mathbf{136.8893}\,\mathrm{GeV}$, $v_n/T_n = \mathbf{0.5414}$, $S_3/T_n = \mathbf{140.0000}$, Derrick **`1.00022`**, $\alpha_{\mathrm{GW}} = \mathbf{0.002460}$, $\beta/H_n = \mathbf{9935.45}$ |

### 9.4.2 Two Important Results (Item 7 on the No-Go Honor Roll)

1. **Classic "vacuum trapping under strong supercooling" reproduced precisely**: 1D radial shooting passes the 3D Derrick virial lock (the scale-variation check of Derrick's theorem) to $10^{-4}$ accuracy ($T_{\mathrm{kin}}/(-3 U_{\mathrm{pot}}) = 1.00010\text{--}1.00053$), while also showing that at the $116\text{--}122\,\mathrm{GeV}$ strong-FOPT points, the small value $\lambda_\sigma = 0.05$ leaves the false vacuum extremely far from the origin, so $S_3(T)/T$ stays above `720 >> 140` throughout and the universe would be trapped in the false vacuum and unable to complete standard thermal nucleation!
2. **The LZ dark-matter direct-detection pincer (`v0.8.1` finely calibrated nucleon reduced mass)**: at $120\,\mathrm{GeV},\; \lambda_{h\sigma} = 0.296$ the finely calibrated spin-independent nucleon scattering cross section is **`sigma_SI = 2.1204e-43 cm²`**, still exceeding the LZ upper bound **`1.3351e-47 cm²`** by more than a factor of $1.5\times 10^4$ <!-- num-ok --> — if strict $\mathbb{Z}_2$ conservation made it $100\%$ of dark matter, LZ would exclude it (which also echoes the Chapter 10 insight: real dark matter must stay far from the Higgs band!).

### 9.4.3 The 3D $D_6$ vs. $\mathbb{Z}^3$ Volume-Constrained DEC Electroweak Bubble Wall (External Table 4)

Placing the representative point `122 GeV` (`T_ref = 40 GeV, R_lat = 3.2`) in a real 3D spherical cavity, we impose the fixed core volume-charge constraint $Q[h] = \sum_u V_u h_u^2 = Q_{\mathrm{init}}$, which turns the critical bubble saddle point into a strict constrained local minimum, and relax with projected gradients until the tangential residual is **`< 1e-7`**:

Here $\mu_Q$ is the Lagrange multiplier for the fixed core volume-charge constraint $Q[h]=Q_{\mathrm{init}}$: only $\mu_Q=0$ corresponds to the unconstrained critical saddle point, while $\mu_Q<0$ means the relaxed solution has been pushed off the saddle by the volume charge and lies on the supercritical side.
* **Taking a shortcut through field space**: once freed from the 1D single-parameter path restriction (`S3_1D/T = 1088.9`), the 3D two-field bubble bends toward the origin in the $(h, s)$ plane, avoiding the $\frac{1}{2}\lambda_{h\sigma} h^2 s^2$ mountain and lowering the Euclidean action of `D6` ($V = 1{,}727$) to **`S3_DEC/T = 405.9378`** (`rel_to_1d = -0.6272`, `grad_res = 9.880e-8`), versus **`599.6443`** for `Z3` ($V = 1{,}791$) (`rel_to_1d = -0.4493`, `grad_res = 9.595e-8`);
* **Multi-orbit spherical-symmetry diagnostic**: the wall-energy-density coefficient of variation `cv_5fold = 2.528e-16` of the origin D6 along the 12 icosahedral directions (one single $I_h$ vertex orbit) is only an $I_h$ symmetry self-check; after measuring three inequivalent orbits of 5/3/2-fold symmetry, 62 directions in total, `D6`'s `cv_all = 7.760e-2` is comparable to `Z3`'s `cv_all = 7.935e-2` (the `D6_shift` for the off-origin phason $\mathbf{c}_\perp=[0.17,-0.23,0.31]$ is `1.292e-1`). All three fixed-volume-charge relaxations stop at constrained minima with nonzero $\mu_Q$ (`mu_Q = -0.1559`/`-0.1114`/`-0.1090`); the truly free two-field 1D continuum baseline is `S3/T = 770.33` (the path-restricted `1088.9` is about 41% higher). We have also exported `results/vtu/w8_fopt_bubble_d6.vtu` for 3D viewing!
* **Reading the constrained state correctly**: only when the scan reaches $Q = Q^* = 0.608057\,Q_0$ so that $\mu_Q = 0$ does one recover the true critical saddle point; the single point $Q_{\mathrm{init}} = Q_0 > Q^*$ is actually a supercritical constrained state (hence $\mu_Q < 0$ and $S_3/T < 770.33$).
* **Where the off-center `D6_shift` noise comes from**: the off-center `D6_shift` coefficient of variation (`12.92%`) exceeds that of the cube (`7.94%`) because at the coarse radius `R_lat = 3.2` (the wall is only about 3 lattice spacings wide), the nonuniform volumes of the quasicrystal cell cavities and the noise of discrete spherical-shell sampling dominate the variance of the local wall energy. <!-- num-ok -->


> **Where this chapter's numbers come from**: pure-SM two-loop inputs, the $O(5)$ symmetry limit, and the RGE inputs are in external Tables 1–4 of `results/w8_1_singlet_rge/tables.txt`; the LHC scan, the Sobol funnel, and the four-track survival map are in external Tables 1A–4B of `results/w8_2_sm_bsm_scan/tables.txt`; the finite-temperature transition, 1D nucleation, and 3D bubble wall are in external Tables 1–4 of `results/w8_3_d6_fopt/tables.txt`; the $M_{\mathrm{PS}}$ and $O(5)$ probes are in external Tables 1–3 of `results/w8_4_mps_o5_probe/tables.txt`. Rerun commands and experiment entries are in Appendix A.

---

## 9.5 This Chapter's Rust Modules, the Lean 4 Module `HiggsSinglet.lean`, and Scientific Boundaries

| Module / file | Zone and responsibility | Lean 4 module (`HiggsSinglet.lean`, 4 purely integer theorems) |
| :--- | :--- | :--- |
| `cw8_higgs_inputs.rs` | 2026-12 LHC Run-3 frozen benchmarks (SSOT), Buttazzo two-loop matching, Convention I closed-form inversion, and 3-channel $\chi^2_{\mathrm{IR}}$ | `convention_i_mass_matrix_identities`<br>`convention_i_tree_shift_and_cauchy_sign`<br>`convention_i_kappa_lambda_exact_cancellation` |
| `cw8_singlet_beta.rs`, `cw8_singlet_rge.rs` | 10-coupling two-loop $\beta$, piecewise RK4, exact $O(5)$ symmetry limit, `PS3_bridge`, and exact $s$-wave unitarity | `o5_two_loop_beta_and_unitarity_identities` |
| `cw8_ewpo_sobol.rs`, `cw8_sm_bsm_scan.rs` | 3D Gray-code Sobol, 1-loop EWPO, CERN YR4 direct LHC $hh/ZZ$, $T=0$ global vacuum, and the LZ verdict | — (locked by `audit_v08_w2_unitarity_ewpo_and_corridors`) |
| `cw8_fopt_potential.rs`, `cw8_d6_fopt.rs` | 0D `HT+Daisy` / `1L-Daisy`, 1D $O(3)$ shooting + Derrick lock, 3D $D_6$ vs `Z^3` DEC bubble wall and `.vtu` | — (locked by `audit_v08_w3_d6_fopt_bounce_and_direct_lhc`) |

**Scientific boundaries (three points)**:
1. **Zero lines changed in Zone A**: all 7 `cw8_*` modules reside in Zone B, and `sim-oracle/blind-eval` is untouched;
2. **No claim of the full cosmic baryon asymmetry $\eta_B$**: `v0.8` delivers only the existence of a strong FOPT, the value of $v_c/T_c$, 1D nucleation, LISA (space-based gravitational-wave detection) diagnostics, and the 3D bubble-wall spherical symmetry; the bubble-wall velocity and quantum transport equations are left to future work;
3. **An energy scale exclusive to Route A**: all 15 orders of magnitude of desert running and UV-island matching in this chapter apply only to the renormalizable fundamental singlet (Route A), and must **never** be mixed with the dimension-$5$ warped-gravity Radion (Route B) of the next chapter as if the combination were cost-free!

---

## 9.6 Self-Check After Reading This Chapter

1. **Why can't the pure Standard Model connect to the `sim-v0.7.0` UV islands?** — Under two-loop running, $\lambda_h$ falls below zero at `2.684523e10 GeV` and arrives at the UV islands with only `-0.0115` left, far below the spectral-action requirement `[0.455237, 0.606983]`.
2. **Why can't $|\lambda| < 4\pi$ alone serve as the two-loop perturbativity criterion?** — Because Convention I $O(5)$ at two loops has a nonperturbative spurious fixed point at $\lambda \approx 11.7981 < 4\pi$; only exact $s$-wave unitarity $a_0^{\max} \le 1/2$ removes it. <!-- num-ok -->
3. **Why are the `95 GeV` and `500 GeV` singlets out, while `1000 GeV` (especially the negative-portal `Neg-1000`) and $M_{\mathrm{PS}}$ both survive?** — `95 GeV` is killed twice over, by the negative Cauchy shift and by the $T = 0$ global vacuum; `500 GeV` is excluded because direct $pp \to \sigma \to hh$ overshoots by $2.2\times$; `1000 GeV` is perfectly all-green (and `Neg-1000` shows $\sigma$ condensing first and dragging out the Higgs), while $M_{\mathrm{PS}}$ solves three problems at once inside the joint $1\sigma$ region!
4. **How should we read the 3D bubble wall's action drop and its multi-orbit spherical-symmetry diagnostic?** — 3D two-field relaxation lets the path bend around the potential ridge in the $(h,s)$ plane; the `D6` and `Z3` actions `405.9378` and `599.6443` both lie below the 1D path restriction `1088.9` (the free two-field continuum baseline is `770.33`); but all three grids sit at fixed-volume-charge constrained minima with $\mu_Q \neq 0$, and the 47.7% gap mainly comes from constraint bias and coarse-grid discretization. The origin D6's 12-direction `cv_5fold = 2.528e-16` is only an $I_h$ symmetry self-check; across 62 directions `cv_all` is `7.760e-2` (`Z3` `7.935e-2`), comparable, and we no longer claim victory.

> **Preview of the next chapter (Chapter 10)**: Route A treats the $1000\,\mathrm{GeV}$ particle as a "quiet, renormalizable fundamental singlet." But what if it is actually the "**spin-$0$ gravitational breathing mode (Radion, Route B)**" projected down from higher dimensions? Chapter 10 will bring down the sharpest **trace-anomaly spectral scalpel (`v0.9` / `v0.9.1`)**, show how our `H-1B` conformal coupling $\xi = \frac{1}{6}$ dramatically flips the LHC's dominant exclusion channel from $hh/ZZ$ to $gg/\gamma\gamma$, and let us see for ourselves how the whole "geometric-frequency acoustic universe" ties together the speed-of-light bound, the spectral dimension $4 \to 6.32 \to 0$, the fermion-generation shells, and the zero overlap of pure $R$-wall dark matter all at once!
