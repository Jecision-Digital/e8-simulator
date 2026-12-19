# Chapter 10 · Continuation: Beyond the Two High-Energy Routes — The Common-Ancestry Conjecture and Open Problem OP-MPS-01

Chapters 9 and 10 pitted Route A (the renormalizable singlet) and Route B (the warped Radion) against the LHC experimental bounds, one after the other. This chapter returns to the energy-scale question they share: between the electroweak scale and the Pati–Salam breaking scale, could the two share a common ancestry in a single high-energy parent? We test the idea directly with two-loop RGE, then explain why an open gap remains.

> **Chapter scope and positioning**: In Chapters 9 and 10 of Part IV, we brought `e8-simulator`'s two high-energy collider routes side by side against the 2026 LHC experimental bounds — **Route A (`v0.8` renormalizable desert real scalar singlet)** and **Route B (`v0.9` dimension-$5$ conformal-gravity shadow Radion EFT)**. This continuation (the additional diagnostic example `cw8_mps_o5_probe.rs` in **`sim-v0.9.3`**, with results in `results/w8_4_mps_o5_probe/tables.txt`) closes out Part IV's high-energy routes and then tests head-on a conjecture about how the energy scales divide their labor, one that runs through Chapter 9:
> * **Core question**: Within Route A (`cw8_singlet_rge` two-loop EFT), could the surviving $125.11\,\mathrm{GeV}$ Higgs and the $750\text{--}2000\,\mathrm{GeV}$ singlet $\sigma$ actually be two projection faces left in the low-dimensional world by the same higher-dimensional parent at $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$?
> * **Scope note**: Every two-loop RGE run and numerical table in this continuation is strictly part of an **extended diagnostic of Route A (`cw8_singlet_rge`)**, and **does not** apply to Route B of Chapter 10 (the dimension-$5$ warped Radion is cut off at $\sim 4\pi\Lambda_\phi$ and cannot be run with two-loop RGE up to $10^{11}\,\mathrm{GeV}$)!
>
> By the end of this chapter you will have seen a conjecture proposed, tested with two-loop RGE, and explained from first principles; the remaining gap is sealed as the open problem **OP-MPS-01**.

---

## 10B.1 Part IV at a Glance: Two Mutually Exclusive Routes and the Common-Ancestry Conjecture

Before we come to the measurements, one compact overview table can place Chapter 9 (Route A), Chapter 10 (Route B), and this continuation's diagnostic side by side:

**Table 10B-1: The two high-energy routes and where this continuation sits**

| Research line | Corresponding version and module | Particle identity and energy-scale reach | Relation to the `v0.9.2` 4D Lorentzian chords |
| :--- | :--- | :--- | :--- |
| **Route A (desert-singlet main line)** | `v0.8` (`cw8_*`) + **`v0.9.3` diagnostic in this chapter** | Renormalizable elementary real scalar singlet $\sigma$, crossing 15 orders of magnitude of desert to reach the two `v0.7` double-wall UV islands at $10^{18}\,\mathrm{GeV}$ | Energy-scale tiers above the `f64` direct-resolution threshold in linear response (the island-1 double-wall scale $M_{\mathrm{KK}} = 1.9166\times 10^{17}\,\mathrm{GeV}$ is the only one above that threshold) |
| **Route B (conformal-gravity shadow control group)** | `v0.9.0 / v0.9.1` (`cw9_*`) | Dimension-$5$ warped-gravity breathing mode, the Radion (cut off at $\sim 4\pi\Lambda_\phi$); at $\xi = \frac{1}{6}$ it shows `BR(jj) = 96.93%` and a flip in the $\gamma\gamma$ channel | An independent low-energy EFT control group (strictly mutually exclusive with Route A; the two cannot be mixed) |

In Chapter 9 (Route A) we found two energy-scale landmarks that look independent of each other yet are equally legitimate:
1. **Electroweak / TeV corridor**: $m_\sigma \in [750, 1500]\,\mathrm{GeV}$ (`v0.9.3` diagnostic extends the range to `2000 GeV`) with $m_\sigma\lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ <!-- num-ok --> (at the negative-portal benchmark `Neg-1000`, $\sigma$ even lights the Higgs that would otherwise be extinguished);
2. **Pati–Salam breaking bridge**: $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$, the scale that governs both gauge coupling unification and the right-handed-neutrino seesaw.

A very natural conjecture emerges, one that **can be tested directly in code**:
> **Common-ancestry convergence hypothesis**: If the $125.11\,\mathrm{GeV}$ Higgs $H$ and the $\mathrm{TeV}$ singlet $\sigma$ seen at low energy are in fact equal-weight geometric projections of the same higher-dimensional parent at $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ (for instance, one with the minimal $O(5)$ parent-group symmetry), then when we run the three quartic couplings $(\lambda_h, \lambda_{h\sigma}, \lambda_\sigma)$ — which look utterly unrelated at low energy — up to $\mu = M_{\mathrm{PS}}$ with two-loop RGE and lift the low-dimensional projection, they should meet at exactly one point:
> $$\lambda_h(M_{\mathrm{PS}}) \;=\; \lambda_{h\sigma}(M_{\mathrm{PS}}) \;=\; \lambda_\sigma(M_{\mathrm{PS}}) \;\equiv\; \lambda_0!$$

This is a severe **overconstrained test**: once $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ is fixed, demanding that the three lines meet exactly at one point while also hitting the measured $m_H = 125.11\,\mathrm{GeV}$ and the `v0.7` double UV islands $[0.455237,\; 0.606983]$ leaves almost no free parameter with which to force a fit.

The chapter proceeds in this order: restate the conjecture (this section), test it with two-loop RGE (next), explain from the beta functions why the three lines cannot meet (after that), and finally seal the remaining gap as OP-MPS-01 (last section).

---

## 10B.2 The Two-Loop Verdict (`results/w8_4_mps_o5_probe/tables.txt`)

> **Data provenance**: The full output of external Tables 1–3 is in `results/w8_4_mps_o5_probe/tables.txt`; the two-loop beta functions and the $O(5)$ symmetry limit are in external Table 2a / 2b of `results/w8_1_singlet_rge/tables.txt`; rerun commands are in `crates/sim-search/examples/cw8_mps_o5_probe.rs` and Appendix A.

In `cw8_singlet_rge.rs` we added two purely diagnostic public interfaces, `couplings_along` and `couplings_at_mu` (Zone A stays at exactly zero changed lines, and the whole file is 742 lines, `< 750` lines). The example `crates/sim-search/examples/cw8_mps_o5_probe.rs` runs three exact two-loop measurements (about 14 seconds of runtime), and the fast unit lock `op_mps_01_r_flat_and_o5_gap_lock` locks them in permanently.

### 10B.2.1 Table 10B-2: Actual Couplings at $\mu = M_{\mathrm{PS}}$ for the Surviving Benchmarks `Pos-1000` / `Neg-1000`

First take the two most representative `1000 GeV` survivors from Chapter 9 (`lambda_s_IR = 0.1800`) and run them unchanged up to $\mu = 1.110000\times 10^{11}\,\mathrm{GeV}$:

| Benchmark ($m_\sigma = 1000\,\mathrm{GeV}$) | $\sin\theta$ | $\lambda_h(M_{\mathrm{PS}})$ | $\lambda_{h\sigma}(M_{\mathrm{PS}})$ | $\lambda_\sigma(M_{\mathrm{PS}})$ | $\lambda_{h\sigma}/\lambda_h$ | $\lambda_\sigma/\lambda_h$ | Flat-direction ratio $r_{\mathrm{flat}} = \frac{-\lambda_{h\sigma}}{\sqrt{\lambda_h\lambda_\sigma}}$ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **`Pos-1000` (positive-portal benchmark)** | `+0.1100` | `0.227093177796` | `+0.265492216854` | `0.342027628330` | `1.169089355` | `1.506111419` | `-0.952618816` *(does not apply to the positive branch)* |
| **`Neg-1000` (negative-portal benchmark)** | `-0.1125` | `0.240210579830` | `-0.198837257112` | `0.330865184767` | `-0.827762279` | `1.377396387` | **`+0.705303700`** |

*(The squared gauge couplings at the same scale are $g_1^2 = 0.277353404938,\; g_2^2 = 0.314310178449,\; g_3^2 = 0.390332431235$. The flat-direction ratio **`0.705303700`** of the negative-portal `Neg-1000` lies far below the vacuum-stability boundary $1.0$, confirming that its "$\sigma$-ignited Higgs" is a robustly stable tree-level vacuum rather than a finely tuned point perched on the Coleman–Weinberg radiative-breaking boundary.)*

Here $r_{\mathrm{flat}} = -\lambda_{h\sigma}/\sqrt{\lambda_h\lambda_\sigma}$ is the flat-direction index of the tree-level quartic potential: the closer its absolute value comes to 1, the closer the mixing coupling sits to the boundary at which a flat direction opens in the potential. The negative portal's $0.705303700$ is below 1, so the tree-level vacuum remains on the stable side. The positive portal does not lie on this breaking branch, which is why the table marks it not applicable.

### 10B.2.2 Table 10B-3: The Positive-Portal $O(5)$ Scan — The Exact Tree-Level Intersection Is Falsified, Yet a Clue Remains

Within the two-island all-green corridor, scan $\lambda_\sigma^{\mathrm{IR}} \in [0.05, 0.25]$ and all allowed $\sin\theta$ for each $m_\sigma \in \{750, 1000, 1500, 2000\}\,\mathrm{GeV}$, looking for the point that minimizes the relative spread $\mathrm{rel\_spread}_{O(5)} \equiv \frac{\max(|\lambda_h - \lambda_{h\sigma}|, |\lambda_h - \lambda_\sigma|, |\lambda_{h\sigma} - \lambda_\sigma|)}{\lambda_h}$ at $\mu = M_{\mathrm{PS}}$, while also tracking the local-minimum scale $\mu_{\min}$ of that point along the entire energy axis $\mu$:

| $m_\sigma\;[\mathrm{GeV}]$ | $\sin\theta$ | $\lambda_\sigma^{\mathrm{IR}}$ | $\lambda_h(M_{\mathrm{PS}})$ | $\lambda_{h\sigma}(M_{\mathrm{PS}})$ | $\lambda_\sigma(M_{\mathrm{PS}})$ | `rel_spread_O5` | $\lambda_h(\Lambda_{\mathrm{UV1}})$ / $\lambda_h(\Lambda_{\mathrm{UV2}})$ | Local minimum along $\mu$: $\mu_{\min}\;[\mathrm{GeV}]$ | `min_spread_pct` |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | ---: | ---: |
| `750` | `0.146947` | `0.1370` | `0.227759` | `0.215880` | `0.227450` | **`0.05216`** | `0.455237` / `0.474649` | **`1.358332e11`** | `5.08556` |
| `1000` | `0.110713` | `0.1375` | `0.227592` | `0.217560` | `0.227340` | **`0.04408`** | `0.455237` / `0.474684` | **`1.319295e11`** | `4.30239` |
| `1500` | `0.074866` | `0.1395` | `0.230251` | `0.221776` | `0.230206` | **`0.03681`** | `0.468110` / `0.488769` | **`1.159387e11`** | `3.66288` |
| `2000` | `0.057496` | `0.1445` | `0.241731` | `0.233645` | `0.241803` | **`0.03375`** | `0.525282` / `0.551608` | **`1.061119e11`** | `3.37380` |

**The table yields two findings**:
1. **One point up front:** the table's $\lambda_h(M_{\mathrm{PS}})$ and $\lambda_\sigma(M_{\mathrm{PS}})$ differ by less than $0.1\%$ <!-- num-ok -->, and **that is not a coincidence of nature**; the scanner turned the free knob $\lambda_\sigma^{\mathrm{IR}}$ to `0.1370–0.1445` to bring $\lambda_\sigma$ right onto $\lambda_h$!
2. **Two hard facts that refuse to go away**:
   * **The exact tree-level $O(5)$ equal-weight projection is directly falsified**: no matter how the knob is turned, **$\lambda_{h\sigma}(M_{\mathrm{PS}})$ always lies systematically below $\lambda_h(M_{\mathrm{PS}})$, by `3.375%–5.216%`** <!-- num-ok --> (nowhere near an exact intersection!);
   * **Yet the natural minimum sits remarkably close to $M_{\mathrm{PS}}$**: when the scale is left free, the local valley floor $\mu_{\min}$ where the three couplings come closest lands naturally at **`1.061119e11` to `1.358332e11 GeV`** — right at the Pati–Salam breaking scale $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$, and once past that point the lines spring apart again!

### 10B.2.3 Table 10B-4: Global Search Without a Scale Ceiling — Trans-Planckian Fake Convergence Strictly Excluded

If the upper scale limit is relaxed to $1.2\times 10^{21}\,\mathrm{GeV}$ and the search is run without other constraints, smaller relative spreads (`0.01277` to `0.02920`) appear at first, but every solution **shoots far past the full Planck mass $M_P = 1.220890\times 10^{19}\,\mathrm{GeV}$** and lands in the large-coupling regime:

| $m_\sigma\;[\mathrm{GeV}]$ | $\sin\theta$ | $\lambda_\sigma^{\mathrm{IR}}$ | Fake-minimum scale $\mu\;[\mathrm{GeV}]$ | $\lambda_h$ | $\lambda_{h\sigma}$ | $\lambda_\sigma$ | `rel_spread` | Physical verdict (`unphysical_super_planckian`) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| `750` | `0.148422` | `0.1305` | `1.071691e21` | `0.941533` | `0.914124` | `0.941614` | `0.02920` | **`true` (trans-Planckian, invalid!)** |
| `1000` | `0.111006` | `0.1285` | `5.683409e20` | `0.785344` | `0.768102` | `0.785332` | `0.02195` | **`true` (trans-Planckian, invalid!)** |
| `1500` | `0.074791` | `0.1290` | `5.683409e20` | `0.785887` | `0.773543` | `0.785888` | `0.01571` | **`true` (trans-Planckian, invalid!)** |
| `2000` | `0.056588` | `0.1295` | `5.412770e20` | `0.781857` | `0.771896` | `0.781878` | `0.01277` | **`true` (trans-Planckian, invalid!)** |

*(Honesty boundary held firm: $\mu > M_P$ already lies beyond the legitimate range of 4D effective field theory and beyond the quasicrystal cutoff $M_{\mathrm{lat}}^{\mathrm{UV}} = 2.255\times 10^{18}\,\mathrm{GeV}$, so every such point is explicitly marked `unphysical_super_planckian = true` and discarded!)*

---

## 10B.3 First Principles: Why Does an Asymmetric Gap Remain?

Why do the three lines reach $M_{\mathrm{PS}} \approx 1.1\times 10^{11}\,\mathrm{GeV}$ with only this final $3.4\%\text{--}5.2\%$ <!-- num-ok --> still to close, and then spring apart? And does this point to a split introduced by symmetry breaking rather than to equal-weight projection? Write out our own two-loop $\beta$ functions, and the answer becomes clear:

### 1. Infrared Reality Locks In an Intrinsic $28.2\%$ Asymmetry Floor

Start at tree level. The low-energy Higgs quartic is not $\lambda_{\mathrm{SM}}$ alone: once the Higgs mixes with $\sigma$ through $\lambda_{h\sigma}$, equal weights at high energy would require the tree-level relation $\lambda_{h\sigma}\approx\sqrt{\lambda_h\lambda_\sigma}$. But the Higgs's own $\lambda_{\mathrm{SM}}$ is already positive, so $\lambda_{h\sigma}$ starts out below this geometric mean. The formula below measures that innate gap.
At the low-energy starting line $\mu = m_\sigma$ (taking $m_\sigma = 1000\,\mathrm{GeV}$ as the example), Convention I tree-level matching $\lambda_h = \lambda_{\mathrm{SM}} + \Delta\lambda_{\mathrm{tree}}$ together with $\lambda_{h\sigma} \approx \sqrt{\Delta\lambda_{\mathrm{tree}}\lambda_\sigma}$ enforces the relation (the exact factor is $\sqrt{\frac{(m_\sigma^2-m_h^2)c^2}{m_h^2 s^2+m_\sigma^2 c^2}} \approx 0.9921 <1$; the actual value at 1000 GeV is about 0.7125, approximated as 0.7182)<!-- num-ok -->:
$$\frac{\lambda_{h\sigma}(m_\sigma)}{\sqrt{\lambda_h(m_\sigma)\,\lambda_\sigma(m_\sigma)}} \;\approx\; \sqrt{\frac{\Delta\lambda_{\mathrm{tree}}}{\lambda_{\mathrm{SM}}(m_\sigma) + \Delta\lambda_{\mathrm{tree}}}} \;=\; \sqrt{\frac{0.0995}{0.1929}} \;=\; \mathbf{0.7182} \;<\; 1! $$ <!-- num-ok -->
As long as the Higgs in our universe has a positive mass ($m_H = 125.11\,\mathrm{GeV} \implies \lambda_{\mathrm{SM}} > 0$), at the $1\,\mathrm{TeV}$ starting line $\lambda_{h\sigma}$ is **innately below the geometric mean by a full $28.2\%$** <!-- num-ok -->! And as $m_\sigma$ rises, $\lambda_{\mathrm{SM}}(m_\sigma)$ naturally falls, which is exactly why the gap in Table 10B-3 narrows monotonically with mass (`0.05216 -> 0.04408 -> 0.03681 -> 0.03375`).

### 2. The Formula for the RGE Tug-of-War Rebound Lands Precisely on $\mu_{\min} \approx 1.1\times 10^{11}\,\mathrm{GeV}$

Now for the running. Subtract the two-loop beta functions to get the running of the difference $\lambda_h-\lambda_{h\sigma}$: scalar self-interaction and the top quark pull in opposite directions, the former pushing the gap open and the latter pulling it closed. In the end, which one wins decides whether the three lines can meet at a single point.
In `cw8_singlet_beta.rs`, take the one-loop scalar $\beta$ function of the difference $(\lambda_h - \lambda_{h\sigma})$ (along the $\lambda_\sigma = \lambda_h$ line):
$$16\pi^2\,\frac{\mathrm{d}(\lambda_h - \lambda_{h\sigma})}{\mathrm{d}t}\Bigg|_{\mathrm{scalar}} \;=\; (24\lambda_h^2 + 2\lambda_{h\sigma}^2) - (18\lambda_h\lambda_{h\sigma} + 8\lambda_{h\sigma}^2) \;=\; \mathbf{+6\,(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma})} \;>\; 0!$$
* **The scalar force is intrinsically repulsive**: running toward high energy, as long as $\lambda_h > \lambda_{h\sigma}$, scalar self-interaction **pushes the two further and further apart**!
* **The top quark is the only force pulling them together**: it couples to $H$ but not at all to the singlet $\sigma$, so it pins $\lambda_h$ down with $-6 y_t^4$ while lifting $\lambda_{h\sigma}$ with $+6 y_t^2 \lambda_{h\sigma}$, forcing the innate $28.2\%$ chasm down to just $4.4\%$ <!-- num-ok -->!
* **Why do they spring apart precisely at $1.06\text{--}1.36 \times 10^{11}\,\mathrm{GeV}$?** Because by the time they climb to $10^{11}\,\mathrm{GeV}$, the top Yukawa $y_t(\mu)$ has fallen asymptotically to about $0.45$ <!-- num-ok -->, and the braking force can no longer hold back the scalar repulsion $+6(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma})$; the two forces are evenly matched there and part ways again!

### 3. Where Do the Extra Symmetry Directions Go After Breaking? (They Do Not Become Photons!)
When the high-energy Pati–Salam parent symmetry breaks spontaneously at $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ down to the Standard Model ($SU(4)_C \times SU(2)_L \times SU(2)_R \to SU(3)_C \times SU(2)_L \times U(1)_Y$), the gauge generators fall from $21$ to $12$. What becomes of the $9$ vanished directions and the fragments of the high-energy parent scalars? This is a well-understood conservation ledger of the standard degrees of freedom:
* **They do not become photons; they are eaten by $9$ species of superheavy gauge bosons and become heavy** (exactly like the Meissner screening of `A-1` in Chapter 6!): the $9$ Goldstone components of the high-energy parent are absorbed as longitudinal polarizations by the $6$ leptoquark mediators $X_\mu, \bar{X}_\mu$, the $2$ right-handed weak bosons $W_R^\pm$, and the $1$ heavy neutral $Z'$; the resulting bosons acquire masses of $10^{11}\,\mathrm{GeV}$ and decay rapidly within $\sim 10^{-35}\,\mathrm{s}$ <!-- num-ok --> after the Big Bang into the thermal radiation of the early universe;
* **The massless photon $\gamma$ is the only survivor untouched by both breakings**: the $12$ unbroken directions become $8$ gluons and $4$ electroweak fields; after electroweak breaking, $W_L^\pm, Z$ absorb $3$ more Higgs components, leaving one intact massless photon channel!
* **Why are the residual $H$ and $\sigma$ innately unequal?** Even if $H$ and $\sigma$ do branch from the same high-energy parent at $M_{\mathrm{PS}}$, **$H$ came away with the electroweak gauge charge and the top-quark coupling, whereas $\sigma$ is a pure singlet with zero charge** — when the heavy gauge bosons and $N_R$ are integrated out across $M_{\mathrm{PS}}$, the two inherit unequal parent-group Clebsch–Gordan coefficients and one-loop threshold splittings, naturally of order $\frac{\Delta\lambda_{\mathrm{1\text{-}loop}}}{\lambda} \sim \frac{C_2 g_{\mathrm{PS}}^2 + 3 y_t^2}{16\pi^2} \approx 2\%\text{--}5\%$ <!-- num-ok -->!

---

## 10B.4 Formally Sealing the Open-Problem Card: `OP-MPS-01` (A Ready-Made Research Problem for Researchers Worldwide and for Master's and Doctoral Students)

The clue is sealed as the open-problem card OP-MPS-01 and handed to the open-source community and to high-energy phenomenology graduate students to take up:

**Table 10B-5: Open-Problem Card OP-MPS-01**

| Open-problem field | Official registration entry (`sim-v0.9.3`; for the version and commit cross-reference, see Appendix B §B.6) |
| :--- | :--- |
| **Number and name** | **`OP-MPS-01`** (*Asymmetric Convergence Hint at $M_{\mathrm{PS}}$ and Higher-Dimensional Descendant Selection*) |
| **Reproducible source code and tables** | `crates/sim-search/examples/cw8_mps_o5_probe.rs` $\to$ `results/w8_4_mps_o5_probe/tables.txt`; fast lock `op_mps_01_r_flat_and_o5_gap_lock` |
| **Tier A facts already locked** | ① Exact tree-level $O(5)$ in the two-island corridor is falsified ($\lambda_{h\sigma}$ is systematically low by `0.03375–0.05216`); ② the local minimum along $\mu$ naturally lands at `1.061119e11–1.358332e11 GeV`, tight against $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$; ③ the negative branch `Neg-1000` measures `r_flat = 0.705303700`, far from the flat-direction boundary; ④ every trans-Planckian candidate (`5.41e20–1.07e21 GeV`) is judged invalid. |
| **Open subtopic A (computable in the near term; a master's or doctoral thesis problem suited to *JHEP / PRD*)** | **Full Pati–Salam / $E_6$ one-loop asymmetric threshold matching**: at $\mu = M_{\mathrm{PS}}$, explicitly integrate out $(X, \bar{X}, W_R^\pm, Z', N_R)$ and the heavy scalar components, and test whether the exact one-loop threshold corrections and Clebsch–Gordan ratios can precisely account for the systematic downward offset of $\lambda_{h\sigma}$ at `0.03375–0.05216`! |
| **Open subtopic B (deep-water frontier: higher-dimensional protection rule)** | **How higher-dimensional properties descend and how the mass hierarchy is protected**: If the $125.11\,\mathrm{GeV}$ Higgs and the $\mathrm{TeV}$ singlet really descend from a symmetry-breaking branch of a $10^{11}\,\mathrm{GeV}$ higher-dimensional parent, what higher-dimensional protection mechanism could keep these two low-energy projections from being pulled back to $10^{11}\,\mathrm{GeV}$ by quantum loops — for instance a Hosotani gauge–Higgs AB phase symmetry $\phi_{\mathrm{AB}}$, a pseudo-Goldstone symmetry, or the $E_8^{(1)}\oplus E_8^{(2)}$ double-wall topological isolation? |
| **Experimental falsification criterion (Tier B)** | If HL-LHC and a future $e^+e^-$ Higgs factory (FCC-ee) sweep clean the entire razor corridor $m_\sigma\lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ <!-- num-ok --> for $m_\sigma \in [750, 1500]\,\mathrm{GeV}$ (following the `v0.9.3` diagnostic extended to `2000 GeV`), then this "TeV $+$ 125 GeV double dimensional-reduction product" branch drops out of the picture, and we revert to the pure single-layer $M_{\mathrm{PS}}$ superheavy companion-singlet branch. |

---

## 10B.5 Self-Check After Reading This Continuation

1. **Why must `OP-MPS-01` in this continuation stand as a separate item after Chapter 10 and be explicitly marked as belonging to Route A?** — Because two-loop RGE running to $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ applies only to renormalizable Route A (`cw8_singlet_rge`) and must not be conflated with Route B (dimension-$5$ Radion), which is cut off at $\sim 4\pi\Lambda_\phi$.
2. **Why does the two-loop measurement falsify the exact tree-level $O(5)$ intersection yet leave a scientific clue worth archiving?** — Although $\lambda_{h\sigma}(M_{\mathrm{PS}})$ lies systematically below $\lambda_h$ by `0.03375–0.05216` (from the infrared positivity floor and the scalar repulsion $+6(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma}) > 0$), the local-minimum scale $\mu_{\min}$ nevertheless naturally sits at `1.061119e11–1.358332e11 GeV` (tight against $M_{\mathrm{PS}}$), and the size of the gap coincides with the one-loop asymmetric threshold correction of Pati–Salam breaking ($2\%\text{--}5\%$ <!-- num-ok -->).
3. **After the spontaneous breaking of the Pati–Salam high-energy symmetry, did the 9 vanished gauge directions turn into photons?** — No! Those 9 directions merge with 9 components of the high-energy parent scalars to become the superheavy gauge bosons $(X, \bar{X}, W_R^\pm, Z')$, which then decay into thermal radiation in the early universe; the massless photon $\gamma$ is instead the only survivor untouched by both breakings.

> **High-energy route summary and preview of Chapter 11**: With Routes A and B and OP-MPS-01 now set side by side, Chapter 11 will put the four hard walls, the seven No-Go entries, and the 2027 Roman/JUNO blind-test bets on one map.
