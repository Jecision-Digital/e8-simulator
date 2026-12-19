# Chapter 10: Gravity Gains a Breathing Mode — Route B's Radion Spectrum and the Acoustic Universe

Chapter 9 connected the Standard Model to the high-energy boundary with one renormalizable singlet. This chapter asks a completely different question: if that 1000 GeV particle is not an elementary singlet but the breathing mode of higher-dimensional gravity itself (the Radion), what trace would it leave at the LHC? The second half of the chapter returns to the unwarped double-wall base to inspect the spectral dimension of the quantum vacuum and the fermion mass shells.

> **Learning objectives for this chapter**:
> 1. **Wave causality and the "geometric-frequency acoustic universe"**: Why do ultra-high-frequency double-wall standing waves never exceed the speed of light ($v_\parallel^2 + v_\perp^2 = c^2$, $v_p \cdot v_g = c^2$)? How do we read electromagnetism, the weak force, the strong force, tensor gravity, and the Higgs together as one geometric spectrum through **vacuum metric elasticity** — and not through a rigid solid aether?
> 2. **The structural fork (Route A vs. Route B)**: Why are "the renormalizable singlet that runs up to $10^{18}\,\mathrm{GeV}$" and "the $\mathrm{TeV}$-scale dimension-$5$ gravitational breathing mode (Radion)" **mutually exclusive and impossible to mix** in quantum field theory?
> 3. **The trace-anomaly spectral scalpel and the $\xi = \frac{1}{6}$ conformal reversal (`cw9_radion_spectrum.rs`)**: Why does the conformal coupling $\xi_4 = \frac{1}{6}$ established by the 4D/3D dual-dimensional discrete Weyl and PS-3 UV lock (`H-1B`) happen to normalize the gravitational shadow's ghost factor exactly ($Z^2 \equiv 1$) and produce a stark contrast at `1000 GeV`? The $\xi = 0$ minimal Radion is excluded with $hh/ZZ$ dominant ($\Lambda_\phi^{\min} = 6.603318\,\mathrm{TeV}$), whereas the $\xi = \frac{1}{6}$ conformal gravitational shadow raises $\mathrm{BR}(jj)$ to **`96.93%`**, flips the verdict to survival, and at high energy shifts entirely to exclusion dominated by the $\gamma\gamma$ channel!
> 4. **The all-scale spectral-dimension flow $d_s(\Lambda): 4 \to 6.32 \to 0$ (`cw9_acoustic_universe.rs`)**: How do we directly "count out," from the logarithmic slope of the heat-kernel trace, the full curve by which the universe unfolds its higher-dimensional internal space as the probe scale rises and then drops to zero dimensions at the quasicrystal cutoff?
> 5. **The Higgs narrow-band filter and the exact zero overlap of pure $R$-wall dark matter**: Why do all 9 charged fermions, spanning a mass range of $3\times 10^5$, land on three concentric shells inside $[0.000000,\; 5.029990]$, with the real $0.05\,\mathrm{eV}$ neutrino falling outside at `7.590757`, while in the real $606$-dimensional 3D $D_6$ double-wall cavity the overlap of the pure $R$-wall mirror dark-matter mode with the $L$-wall Higgs equals exactly **`0.000000`**!

---

## 10.1 Plain-Language Intuition: The Geometric-Frequency Acoustic Universe, Wave Causality, and the Route A/B Fork

### 10.1.1 Why Ultra-High-Frequency Double-Wall Bridges Never Exceed the Speed of Light — The "Total Speed Budget" and the Secret of Waves

When we say that a higher-dimensional cross-wall mode has an ultra-high mass (for example, $M \sim 10^{11}\,\mathrm{GeV}$ corresponds to a frequency $\omega_0 \sim 10^{35}\,\mathrm{Hz}$), many people's first instinct is to ask: "*With a frequency this high and vibrations this fast, doesn't it exceed the speed of light?*"

The answer is exactly the opposite — **the wave is the ultimate guardian of the speed-of-light ceiling!** Picture a beam of light forever flying at speed $c$, confined between two parallel walls a distance $R_w$ apart. Its total speed budget $c$ must be divided between "the 3D horizontal space $E_\parallel$ we inhabit (speed $v_\parallel$)" and "the internal space perpendicular to the two walls, $E_\perp$ (speed $v_\perp$)":
$$v_\parallel^2 + v_\perp^2 \;=\; c^2 \quad\Longrightarrow\quad v_\parallel \;=\; \sqrt{c^2 - v_\perp^2} \;<\; c.$$
* **Massless photon ($M = 0$)**: it does not bounce between the walls at all ($v_\perp = 0$), and $100\%$ of its speed goes to flying forward in 3D space ($v_\parallel = c$).
* **Massive cross-wall mode ($M > 0$)**: it spends almost its entire speed budget bouncing back and forth between the two walls (standing-wave oscillation $\omega_0 = M c^2 / \hbar$), so in our 3D space it actually moves extremely slowly! Its dispersion relation is $\omega(k) = \sqrt{c^2 k^2 + \omega_0^2}$:
  * The sweep speed of the wave crests, which carries no signal (**phase velocity**), does satisfy $v_p = \omega/k > c$;
  * but the **group velocity** of the wave packet that actually carries energy and causal signals strictly obeys:
    $$v_g \;=\; \frac{\mathrm{d}\omega}{\mathrm{d}k} \;=\; \frac{c^2 k}{\sqrt{c^2 k^2 + \omega_0^2}} \;<\; c, \qquad v_p \cdot v_g \;\equiv\; c^2!$$
  * When the applied energy falls below the cutoff frequency ($\omega < \omega_0$), the wave number $k = i\kappa$ becomes purely imaginary, and the field becomes an exponentially decaying **evanescent wave** — which is the **short-range Yukawa force** $e^{-M r}/r$ of particle physics!

### 10.1.2 Block Decomposition of the Higher-Dimensional Metric and the Full-Spectrum Comparison of the "Acoustic Universe"

In $(4 + d_\perp)$-dimensional spacetime, split the full gravity metric tensor $g_{MN}$ into four blocks according to the $4\mathrm{D}$ physical dimensions ($\mu, \nu$) and the $d_\perp$ hidden internal-space dimensions ($a, b$):
$$g_{MN} \;=\; \begin{pmatrix} g_{\mu\nu}(x) & g_{\mu a}(x) \\ g_{a\mu}(x) & g_{ab}(x) \end{pmatrix} \;\xrightarrow{\;\text{projecting to } 4\mathrm{D}\;}\; \underbrace{h_{\mu\nu}}_{\text{spin } 2\text{: tensor graviton}} \;\oplus\; \underbrace{A_\mu^a}_{\text{spin } 1\text{: gauge boson}} \;\oplus\; \underbrace{\phi_{ab}\;(\text{Radion})}_{\text{spin } 0\text{: dimensional breathing mode}}.$$

When we reread the Standard Model and gravity in the language of waves and frequency bands, the whole edifice of physics takes on a clear correspondence (strictly following the Chapter 1 principle: tensor gravity is described by Sakharov's **vacuum metric elasticity**, never by a rigid solid aether!):

**Table 10-1: The full spectrum of the acoustic universe**

| Physical sector | Geometric frequency / acoustic correspondence | Exact field-theory mechanism (dispersion and gap) | `e8-simulator` verification module |
| :--- | :--- | :--- | :--- |
| **Electromagnetism $U(1)_{\mathrm{EM}}$** | **Zero-gap baseband** | Gauge symmetry unbroken, $m_\gamma = 0$, $\omega = c k$ | 4D photon caliper and Pisot lock (`C-1`) / C-1 smooth and stochastic window probes (`B-6`) ($M_\gamma < 10^{-12}$), `v0.7` hard wall 4 ($S^{(1)}\mathrm{d}_0 \equiv 0$) |
| **Weak force $SU(2)_L$** | **High-pass cutoff waveguide (gapped band)** | Higgs Meissner screening produces the cutoff mass $m_{W,Z}$, and low frequencies turn into evanescent waves $e^{-m_W r}/r$ | `A-1` ($D_6$ true $U(1)$ Meissner screening + type-II Higgs suppression) |
| **Strong force $SU(3)_C$** | **Nonlinear confining resonant cavity** | Non-Abelian self-interaction ($b_3 = +7$) and dimensional transmutation lock in $\Lambda_{\mathrm{QCD}}$ | `A-4` ($SU(2)$ hedgehog soliton), `v0.8` two-loop $\alpha_s$ |
| **Tensor gravity (Spin-$2$)** | **Massless quadrupole waves of vacuum metric elasticity** | $4\mathrm{D}$ transverse-traceless tensor mode $h_{\mu\nu}^{\mathrm{TT}}$ ($+,\times$ two polarizations), no rest frame | `A-2` ($5V$ graviton, $45^\circ$ helicity, $c_{\mathrm{GW}}^2 \approx c_{\mathrm{EM}}^2$) |
| **Higgs $H$ ($125.11\,\mathrm{GeV}$)** | **High-$Q$ narrow-band impedance-matched diaphragm** | Quality factor $Q_H = m_H/\Gamma_H \approx 3.074\times 10^4$ <!-- num-ok -->; the internal-space Gaussian envelope filters fermion masses | Relativistic collapse and Higgs-repulsion rescue (`H-1A`) / `H-1B` ($\xi_4 = \frac{1}{6}$), all `v0.8` lines, **this chapter's `cw9_acoustic_universe`** |
| **Dimensional breathing mode $\phi$ (Spin-$0$)** | **Low-frequency breathing mode of the double-wall cavity (Radion)** | Couples to the energy-momentum tensor trace $\frac{\phi}{\Lambda_\phi} T^\mu{}_\mu$, carrying the QCD/QED trace anomaly | **This chapter's `cw9_radion_spectrum`** (`RadionConformal.lean` lock) |

**One more term before we go on: what is a KK tower?** If the universe has extra spatial dimensions curled up very small beyond the 4 we know, fields propagating along those dimensions cannot carry continuous momentum and instead have only discrete wave numbers, like standing waves in a pipe. From 4D, these extra vibrations look like a series of ever-heavier particles, and the whole mass spectrum is called the **Kaluza–Klein (KK) tower**. They are not additional new particles introduced by hand; they are different vibration modes of the same higher-dimensional field along the extra dimensions. In our double-wall geometry that extra dimension is the internal space between the two quasicrystal walls: the first characteristic mass is written $M_{\mathrm{KK}}$, and the $n$-th level sits at roughly $nM_{\mathrm{KK}}$. The high-energy scan of Chapter 7 already used this tower, so here we make its name and physical meaning clear; it also bears on how the Radion and the spin-$2$ KK gravitons are warped down together in Route B.

### 10.1.3 Route A vs. Route B: Two Mutually Exclusive Theoretical Branches

Before we replace the $1000\,\mathrm{GeV}$ particle with a higher-dimensional gravitational breathing mode (Radion) and confront it with the 2026 LHC, we must first state a **structural constraint** in quantum field theory:
1. **The Radion is a dimension-$5$ non-renormalizable operator ($\frac{\phi}{\Lambda_\phi} T^\mu{}_\mu$)**: its perturbative unitarity cuts off at $4\pi \Lambda_\phi \sim \text{tens of TeV}$, so it **cannot** run along the 4D two-loop RGE across 15 orders of magnitude of desert to meet the $10^{18}\,\mathrm{GeV}$ UV island of `v0.7` the way the renormalizable fundamental singlet of Route A in Chapter 9 does!
2. **Warping cannot lower the Radion alone without moving the KK tower**: if exponential warping $e^{-k R_{\mathrm{wall}}}$ pushes the double-wall breathing mode from $10^{17}\,\mathrm{GeV}$ down to $\mathrm{TeV}$, the spin-$2$ KK gravitons on the same IR wall also drop to $\text{few TeV}$ in step; if on the other hand we keep the unwarped flat double wall ($\Lambda_\phi \sim M_P$), with its double-wall 3D harmonic frequency tower and two-loop RGE (`C-2`), the Radion coupling is $10^{16}$ times weaker and completely invisible at the LHC.

Therefore **Route A (`v0.8` desert singlet)** and **Route B (`v0.9` warped gravitational-shadow EFT)** are **two mutually exclusive, individually self-consistent theoretical branches** — we place the signature predictions of both branches side by side on the 2026 LHC experimental testbed, and use the trace-anomaly spectrum to lay out where the two branches diverge.

### 10.1.4 How This Chapter Proceeds: Two Routes, Two Stages

The chapter has two groups of material, deliberately using different benchmarks:

* **Define the stages first** (this section): wave causality, geometric-frequency acoustics, and the structural fork between Routes A and B.
* **The protagonist of Route B** (next section): make the Radion–Higgs mixing exact and check the difference between $\xi=0$ and $\xi=1/6$ at the LHC; this uses the warped TeV Radion.
* **Return to the shared unwarped base** (the section after): use the spectral dimension to see how 4D unfolds into higher dimensions and how the quasicrystal UV cutoff closes it down.
* **A filter on the same base** (the following section): use the Higgs Gaussian envelope to examine fermion generations, neutrinos, and pure $R$-wall dark matter; this part is not a prediction of the warped Radion but a geometric test on the shared base.
* **Finally**: cross-reference the code, Lean modules, and boundaries.

---

## 10.2 The Trace-Anomaly Spectral Scalpel: Exact GRW Mixing, the $\xi = \frac{1}{6}$ Conformal Property, and the 2026 LHC Reversal

> **Speed-read guide**: if you mainly care about code operation and numerical verdicts, you can skim this section's 1-loop formulas and go straight to the three-way showdown table in §10.2.3.

> **Intuition first**: Think of $\phi$ as the Higgs's "heavy cousin": part of it shares the $WW/ZZ/ff$ couplings through mixing with $h$, and part of it talks directly to gluons and photons through the trace anomaly. The collider looks only at three kinds of numbers: $\sigma$ is the production rate, $\mathrm{BR}$ is the fraction of produced events that go through a given channel, and $jj$ is the dijet final state (here mainly from $gg$); read them together with the verdict in the last column.


### 10.2.1 Exact Giudice–Rattazzi–Wells (2000) Mixing and the `H-1B` Conformal Point $\xi = \frac{1}{6}$

Two terms need defining first: a ghost is a pathological field whose kinetic term has the wrong sign, so that the more it oscillates the lower its energy falls; it must be ruled out by $Z^2 > 0$. The trace anomaly, by contrast, is why massless gluons, untouched by the gravitational breathing mode in the classical theory, acquire a strong coupling to the Radion once quantum loops break scale invariance ($b_3 = +7$).

When the higher-dimensional gravitational breathing mode $\phi_0$ (decay constant $\Lambda_\phi$, with the dimensionless ratio $\gamma \equiv v / \Lambda_\phi$) coexists with the Higgs $h_0$ carrying the curvature coupling $\xi R |H|^2$, the kinetic matrix and ghost-free discriminant $Z^2 \equiv \det K$ in the original basis $(h_0, \phi_0)$ are exactly:
$$K_{(h_0, \phi_0)} \;=\; \begin{pmatrix} 1 & 6\xi\gamma \\ 6\xi\gamma & 1 + 6\xi\gamma^2 \end{pmatrix}, \qquad Z^2 \;=\; 1 + 6\xi(1 - 6\xi)\,\gamma^2 \;>\; 0, \qquad a \;\equiv\; (1 - 6\xi)\,\gamma.$$

**A striking cross-chapter convergence (linking directly to the `H-1B` of Chapters 3 and 6 and to `MetricRuler.lean`!)**:
For a general $\xi$, $Z^2$ can fall to zero or even turn negative as $\gamma$ grows (a fatal negative-kinetic ghost!). It is only at the **exact conformal point $\xi_4 = \frac{1}{6}$**, which we locked down long ago in `H-1B` from the single spectral action and the discrete Weyl identity, that we find:
$$1 - 6\xi \;=\; 0 \quad\Longrightarrow\quad a \;\equiv\; 0, \qquad Z^2 \;\equiv\; \mathbf{1} \quad\text{(strictly ghost-free for any }\Lambda_\phi\text{!)}$$
This purely integer identity has been machine-locked by the Lean 4 module **`RadionConformal.lean::conformal_xi_six_eliminates_ghost_factor`**!

After canonical normalization $h_0 = h_c - \frac{6\xi\gamma}{Z}\phi_c,\; \phi_0 = \frac{1}{Z}\phi_c$, the mass-squared matrix is $\mathcal{M}^2_{\mathrm{can}} = \begin{pmatrix} m_{h0}^2 & -\frac{6\xi\gamma}{Z}m_{h0}^2 \\ -\frac{6\xi\gamma}{Z}m_{h0}^2 & \frac{m_{\phi 0}^2 + (6\xi\gamma)^2 m_{h0}^2}{Z^2} \end{pmatrix}$. From the exact trace and determinant conditions ($\det \mathcal{M}^2_{\mathrm{can}} = \frac{m_{h0}^2 m_{\phi 0}^2}{Z^2} = m_h^2 m_\phi^2$), the bare mass squared $m_{h0}^2$ satisfies the exact quadratic equation (eigenvalue reconstruction residual `< 1e-15`):
$$\big(Z^2 + (6\xi\gamma)^2\big)\,(m_{h0}^2)^2 \;-\; Z^2(m_h^2 + m_\phi^2)\,m_{h0}^2 \;+\; Z^2 m_h^2 m_\phi^2 \;=\; 0.$$
Diagonalization gives the mixing angle $\theta$ and the conversion coefficients $d_h = c_\theta + \frac{6\xi\gamma}{Z}s_\theta,\; d_\phi = s_\theta - \frac{6\xi\gamma}{Z}c_\theta,\; e_h = -\frac{s_\theta}{Z},\; e_\phi = \frac{c_\theta}{Z}$, while the tree-level and trace-anomaly couplings of the physical state $X \in \{h, \phi\}$ are exactly:
$$\kappa_V^h = \kappa_f^h = c_\theta - \frac{a}{Z}s_\theta, \qquad \kappa_{\mathrm{anom}}^h = -\frac{\gamma s_\theta}{Z}, \qquad \kappa_V^\phi = \kappa_f^\phi = s_\theta + \frac{a}{Z}c_\theta, \qquad \kappa_{\mathrm{anom}}^\phi = \frac{\gamma c_\theta}{Z}.$$

**The conformal protection is immediately visible**:
* At minimal coupling $\xi = 0$: $\theta = 0$, and the heavy state carries both the full tree-level coupling $\kappa_V^\phi = \gamma$ and the full trace anomaly $\kappa_{\mathrm{anom}}^\phi = \gamma$;
* At conformal coupling $\xi = \frac{1}{6}$: because $a = 0, Z = 1$, the exact unitarity sum rule $(\kappa_V^h)^2 + (\kappa_V^\phi)^2 \equiv 1$ holds, and the heavy state's tree-level couplings to $W, Z, t$ shrink to $\kappa_V^\phi = s_\theta \approx -\gamma \frac{m_h^2}{m_\phi^2}$ (a sudden **$64\times$** collapse at $1000\,\mathrm{GeV}$, with the width shrinking by $4{,}096\times$!), while the $m_\phi^2$ leading term of $\phi \to hh$ cancels exactly because $(1 - 6\xi) = 0$ — **only the quantum trace anomaly $\kappa_{\mathrm{anom}}^\phi \approx \gamma$ survives completely intact!**

### 10.2.2 Exact Complex One-Loop Trace Anomaly, Textbook Normalization, and Exact $g_{\phi hh}$

Two loop functions need defining first: let $\tau_X \equiv 4 m_X^2 / m_\phi^2$. $F_{1/2}(\tau)$ is the standard fermion-loop function and $F_1(\tau)$ the standard vector-boson-loop function; the code takes $F_{1/2}(\tau)=-2\tau[1+(1-\tau)f(\tau)]$ and $F_1(\tau)=2+3\tau+3\tau(2-\tau)f(\tau)$, where $f(\tau)$ is the usual complex loop function (evaluated piecewise for $\tau<1$ and $\tau\ge1$; see `loop_f`). $A_g^{\mathrm{SM}} = -\tfrac12 F_{1/2}(\tau_t)$ is shorthand for the Standard Model gluon loop.

In `cw9_radion_spectrum.rs`, using the full complex 1-loop functions $F_{1/2}(\tau), F_1(\tau)$ together with the QCD trace anomaly $b_3 = +7$ and the QED trace anomaly $b_{\mathrm{EM}} = -\frac{11}{3}$:
$$c_{gg}(X) = \kappa_f^X A_g^{\mathrm{SM}}(m_X) + \kappa_{\mathrm{anom}}^X\,b_3, \qquad c_{\gamma\gamma}(X) = \kappa_V^X F_1(\tau_W) + \kappa_f^X\frac{4}{3}F_{1/2}(\tau_t) - \kappa_{\mathrm{anom}}^X\,b_{\mathrm{EM}},$$
$$\Gamma(\phi \to gg) = \frac{\alpha_s(m_\phi)^2\,m_\phi^3\,|c_{gg}(\phi)|^2}{32\pi^3\,v^2}, \qquad \Gamma(\phi \to \gamma\gamma) = \frac{\alpha_{\mathrm{em}}(0)^2\,m_\phi^3\,|c_{\gamma\gamma}(\phi)|^2}{256\pi^3\,v^2},$$
$$g_{\phi hh} = \frac{1}{\Lambda_\phi}\Big[e_\phi d_h^2\big(-(1-6\xi)m_\phi^2 + 2 m_h^2 - 4 m_{h0}^2\big) + 2 e_h d_h d_\phi\big(m_\phi^2 + 6\xi m_h^2 - 4 m_{h0}^2\big)\Big] - \frac{3 m_{h0}^2}{v}\,d_\phi d_h^2.$$
* **Two exact self-check locks (verified by `cw9_radion_acoustic_locks.rs`)**:
  1. **Low-energy threshold matching**: for $m_\phi \to 0,\; \xi = 0$, $c_{gg}/\gamma \to \frac{23}{3}$ and $c_{\gamma\gamma}/\gamma \to \frac{80}{9}$ (this is the simulator's convention; the integer locks $3\cdot 7 + 2 = 23$ and $-33 + 16 - 63 = -80$ in `RadionConformal.lean::trace_anomaly_low_energy_beta_matching` carry an overall opposite sign, so the two differ by a sign convention);
  2. **125.11 GeV pure-SM widths benchmarked against textbooks**: using $\alpha_{\mathrm{em}}(0)^{-1} = 137.035999$ and the exact denominators `32π³ / 256π³`, we reproduce $\Gamma_{\mathrm{LO}}(h \to gg) \approx 0.195\,\mathrm{MeV}$ and $\Gamma(h \to \gamma\gamma) \approx 9.2\,\mathrm{keV}$ <!-- num-ok --> precisely!

### 10.2.3 The Measured Three-Way Showdown (Table 10-2: `m_phi = 1000 GeV, Lambda_phi = 5 TeV`)

**Table 10-2: Three-way showdown (1000 GeV)**

| Model branch | $\kappa_V^\phi$ | $\kappa_g^\phi$ | $\sigma(gg \to \phi)\;[\mathrm{fb}]$ | $\mathrm{BR}(jj)$ | $\mathrm{BR}(\gamma\gamma)$ | $\mathrm{BR}(ZZ)$ | $\mathrm{BR}(hh)$ | $\Gamma_{\mathrm{tot}}/m_\phi$ | 125 GeV $\chi^2_{H125}$ | Final verdict (`dominant`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| **Route A: Pure Singlet (`v0.8`)** | `+1.100000e-1` | `0.110000` | `1.9360` | `0.000054` | `2.461719e-7` | `2.612029e-1` | `2.084222e-1` | `9.890668e-3` | `0.4049` | **`all_green`** (`none`) |
| **Route B: Minimal Radion ($\xi = 0$)** | `+4.924400e-2` | `0.609545` | **`59.4473`** | `0.008178` | `3.347949e-6` | **`2.595260e-1`** | **`2.053764e-1`** | `1.995005e-3` | `0.1511` | **Excluded** (`hh` & `ZZ`) |
| **Route B: Conformal Radion ($\xi = \frac{1}{6}$)** | **`-7.830794e-4`** | `0.601855` | **`57.9568`** | **`0.969348`** | **`2.173764e-4`** | **`7.979161e-3`** | **`6.255070e-3`** | `1.640864e-5` | `0.1510` | **Verdict reversed: survives!** (`none`) |

**The table compresses the difference into a few clear numbers**:
1. **The QCD trace anomaly gives a $153\times$ boost**: at `1000 GeV`, the $\xi = 0$ minimal Radion has $\kappa_g^\phi / \kappa_V^\phi = 0.609545 / 0.049244 = 12.378\times$ <!-- num-ok -->, boosting the gluon-fusion cross section by $153\times$ <!-- num-ok --> to **`59.4473 fb`**; because the tree level is still dominated by $WW/ZZ/hh$ ($\mathrm{BR}(jj)$ is only `0.82%` <!-- num-ok -->), the huge cross section pours entirely into $hh$ (`20.54%`) and $ZZ$ (`25.95%`), exceeding the bounds and thus excluding it at the LHC!
2. **The conformal point $\xi = \frac{1}{6}$ radically changes the decay branching**: at the same `5 TeV` scale, $\kappa_V^\phi$ is squashed by $63\times$ <!-- num-ok --> to `-7.830794e-4`, shrinking $WW/ZZ/t\bar{t}/hh$ all by thousands of times, and **$\mathrm{BR}(jj)$ rockets to `96.93%`** (**`0.969348`**), while $\mathrm{BR}(ZZ)$ drops to `0.80%` and $\mathrm{BR}(hh)$ to `0.63%`; not only does it survive handsomely at `5 TeV`, even its $125\,\mathrm{GeV}$ Higgs coupling is nearly indistinguishable from the Standard Model value ($\kappa_g^h = \mathbf{1.000392},\; \chi^2_{H125} = \mathbf{0.1510}$)!

### 10.2.4 Survival Lines Across the Full Mass Range $\Lambda_\phi^{\min}(m_\phi, \xi)$ and the Extra-Dimension $d_\perp$ Scan (Table 10-3)

By log-bisection search over 5 joint thresholds (`h125_pass && direct_jj && direct_gg && direct_zz && direct_hh`), `v0.9.1` yields two sharply different LHC survival lines:

**Table 10-3: Survival lines across the full mass range and killer channels**

| Mass $m_\phi\;[\mathrm{GeV}]$ | $\xi = 0$ (minimal Radion) $\Lambda_\phi^{\min}\;[\mathrm{TeV}]$ / killer channel | $\xi = \frac{1}{6}$ (conformal gravitational shadow) $\Lambda_\phi^{\min}\;[\mathrm{TeV}]$ / killer channel | Conformal-protection relaxation factor and channel flip |
| ---: | :---: | :---: | :--- |
| `250` | `8.248717` (`ZZ`) | `6.407450` (`ZZ`) | Still below the $hh$ threshold, dominated by $ZZ$ |
| `500` | `11.432418` (`hh`) | `5.532039` (`hh`) | Conformal protection begins to show (relaxed by $2.07\times$ <!-- num-ok -->) |
| `750` | `7.923083` (`hh`) | `2.123232` (`hh`) | $\mathrm{BR}(jj)$ has already surged to **`0.918494`** |
| **`1000`** | **`6.603318`** (`hh`) | **`1.076686`** (`ZZ`) | Relaxed by **`6.13×`** <!-- num-ok -->; $\mathrm{BR}(jj) = \mathbf{0.970424}$ |
| **`1500`** | `10.019743` (`ZZ`) | **`1.514867`** (**`gamma gamma`**) | **A major channel flip!** $\mathrm{BR}(jj) = \mathbf{0.993348}$, excluded with $\gamma\gamma$ dominant |
| **`2000`** | `12.018328` (`ZZ`) | **`2.099631`** (**`gamma gamma`**) | $\mathrm{BR}(jj) = \mathbf{0.997587}$, relaxed by $5.72\times$ <!-- num-ok --> |
| **`3000`** | `17.615085` (`ZZ`) | **`2.671603`** (**`gamma gamma`**) | $\mathrm{BR}(jj) = \mathbf{0.999262}$, relaxed by $6.59\times$ <!-- num-ok --> |

At $\Lambda_\phi \sim 1\,\mathrm{TeV}$ ($\gamma \approx 0.23$), the linear GRW truncation carries an $O(\gamma^2)$ higher-order effective-field-theory uncertainty.

**Coupling imprints of the number of extra dimensions $d_\perp \in \{1, 3, 6, 7\}$ (external Table 2b)**:
When we canonically normalize the $(4 + d_\perp)$-dimensional volume mode, its coupling coefficient records the number of extra dimensions precisely as $|\alpha(d_\perp)| = \sqrt{\frac{d_\perp}{2(d_\perp + 2)}}$:
* $d_\perp = 1$ (5D single-axis double wall): $|\alpha| = \mathbf{0.408248290}$ ($\alpha^2 = 1/6$);
* **$d_\perp = 3$ (our $D_6 \to H_3$ internal space $E_\perp$!)**: $|\alpha| = \mathbf{0.547722558}$ ($\alpha^2 = 3/10$, enhancement factor `1.341641`); at $m_\phi = 1000\,\mathrm{GeV},\; \xi = \frac{1}{6}$, $\Lambda_\phi^{\min} = \mathbf{1.444526}\,\mathrm{TeV}$ (still `ZZ` dominated);
* $d_\perp = 6$ (10D superstring): $|\alpha| = \mathbf{0.612372436}$ ($\alpha^2 = 3/8$, `1.615029 TeV`, still `ZZ` dominated);
* $d_\perp = 7$ (11D M-theory): $|\alpha| = \mathbf{0.623609564}$ ($\alpha^2 = 7/18$, `1.644665 TeV`, still `ZZ` dominated).
All four exact rational-number locks $2(d_\perp + 2) N = d_\perp D$ have been machine-proved and locked by **`RadionConformal.lean::extra_dim_radion_coupling_identities`**! Here $|\alpha(d_\perp)|$ is only the **volume-mode reference factor for a flat product space $M_4 \times T^{d_\perp}$**, serving as a coupling-strength sensitivity reference at fixed $\Lambda_\phi$; the unwarped $T^3$ alone cannot generate a TeV-scale Radion.

---

## 10.3 The All-Scale Spectral-Dimension Flow $d_s(\Lambda): 4 \to 6.32 \to 0$ (`cw9_acoustic_universe.rs`)

In spectral geometry, we do not have to guess how many spacetime dimensions a quantum field actually feels at probe energy $\Lambda$; we read it directly from the logarithmic slope of the total heat-kernel trace $\mathcal{Z}_{\mathrm{tot}}(\Lambda) = \mathcal{Z}_{4\mathrm{D}}(\Lambda)\cdot Z_{\mathrm{KK}}(\Lambda)$ — the **spectral dimension**:
$$d_s(\Lambda) \;\equiv\; \frac{\mathrm{d}\ln\mathcal{Z}_{\mathrm{tot}}(\Lambda)}{\mathrm{d}\ln\Lambda} \;=\; d_{4\mathrm{D}}(\Lambda) + d_\perp(\Lambda).$$

This section and §10.4 use the **shared unwarped double-wall base of Route A** ($M_{\mathrm{KK}} \sim 10^{17}\,\mathrm{GeV}$), independent of the warped TeV Radion of §10.2; the 4D heat-kernel term here is an analytic Brillouin-zone proxy (`erf` form). In `cw9_acoustic_universe.rs` we combine the $4\mathrm{D}$ discrete Brillouin-zone heat kernel $\mathcal{Z}_{4\mathrm{D}}(\Lambda) = \big[\sqrt{\pi}\,\Lambda\,\mathrm{erf}(\pi M_{\mathrm{lat}}^{\mathrm{UV}} / \Lambda)\big]^4$ (UV cutoff $M_{\mathrm{lat}}^{\mathrm{UV}} = 2.255\times 10^{18}\,\mathrm{GeV}$) with the 3D harmonic towers $Z_{\mathrm{KK}}(\Lambda) = \sum_{n=0}^{n_{\max}}\frac{(n+1)(n+2)}{2} e^{-n^2 M_{\mathrm{KK}}^2 / \Lambda^2}$ of the two dynamical double-wall survivor islands from Chapter 7 (`cw7`) (Island 1: $M_{\mathrm{KK}} = 1.9166\times 10^{17}\,\mathrm{GeV},\; n_{\max} = 11$; Island 2: $M_{\mathrm{KK}} = 3.576\times 10^{17}\,\mathrm{GeV},\; n_{\max} = 6$), and obtain the complete three-stage "**dimension-unfolding and UV-closure curve**" (Table 10-4):

**Table 10-4: The spectral dimension as a function of probe scale**

| Probe scale $\Lambda\;[\mathrm{GeV}]$ | $d_{4\mathrm{D}}(\Lambda)$ | Island 1 internal dimension $d_\perp$ | **Island 1 total spectral dimension $d_s$** | Island 2 internal dimension $d_\perp$ | **Island 2 total spectral dimension $d_s$** | Reading of the physical regime |
| ---: | ---: | ---: | ---: | ---: | ---: | :--- |
| `1.0000e15` – `2.1544e16` | `4.000000` | `0.000000` | **`4.000000`** | `0.000000` | **`4.000000`** | Macroscopic low-energy limit: internal space frozen, pure 4D spacetime |
| `1.0000e17` | `4.000000` | `0.520080` | `4.520080` | `0.000214` | `4.000214` | Island 1 crosses $M_{\mathrm{KK}}$ first and opens the extra dimensions |
| `4.6416e17` | `4.000000` | `2.025812` | `6.025812` | `1.578212` | `5.578212` | The 3D internal-space harmonic tower wakes up en masse |
| **`1.0000e18`** | `4.000000` | `2.321107` | **`6.321107`** | `2.050837` | **`6.050837`** | **The peak of higher-dimensional unfolding** (continuum peaks `6.355 / 6.051` <!-- num-ok -->) |
| `4.6416e18` | `3.308024` | `0.245450` | `3.553474` | `0.257252` | `3.565276` | Crossing the quasicrystal UV cutoff $M_{\mathrm{lat}}^{\mathrm{UV}}$; the state count begins to saturate |
| `1.0000e19` | `1.168261` | `0.054192` | `1.222453` | `0.057091` | `1.225352` | Entering the Planck extreme-UV dimensional-reduction region |
| **`1.0000e20`** | `0.013365` | `0.000545` | **`0.013911`** | `0.000575` | **`0.013941`** | **Approaching `0.000`**: the discrete regulator cancels the UV divergence automatically! |

*(Detail: because $M_{\mathrm{lat}}^{\mathrm{UV}}$ lies only 6–11 times above $M_{\mathrm{KK}}$, the 3D internal space touches the quasicrystal UV cutoff before it can saturate fully to $4 + 3 = 7.0$; the exact peaks measured are therefore `6.355` (Island 1) and `6.051` (Island 2) <!-- num-ok -->, strictly $> 6.0$ and falling cleanly to `0.0139` at $10^{20}\,\mathrm{GeV}$!)*

---

## 10.4 The Higgs Narrow-Band Gaussian Filter: Fermion-Generation Shells, Cross-Wall Neutrinos, and Pure $R$-Wall Dark Matter

Finally, in external Table 4 of `cw9_acoustic_universe.rs`, we put the core intuition of the entire "acoustic universe" to a direct test (this section uses the Route A unwarped double-wall base, independent of the §10.2 warped Radion; Part A is the Yukawa log-distance map, and `R_wall_pure = 0` is the decoupled zero-baseline reference at $\gamma = 0$): **With the $L$-wall Higgs field treated as a narrow-band Gaussian resonant antenna and gravity as a full-bandwidth broadcast receiver, can one and the same geometric filter ruler make sense of the Standard Model mass hierarchy, the puzzle of the neutrino's extreme lightness, and dark matter that "shows only gravity and never interacts with light or the Higgs" all at once?**

### 10.4.1 Part A: The Standard Model Interface-Distance Spectrum ($\mu = m_t$) — All 9 Charged Fermions Line Up within $5$ Steps!

In the internal-space wave-packet overlap model, a fermion's effective Yukawa coupling is set by a Gaussian distance offset: $y_f = y_t \exp\!\big(-\Delta y_f^2 / (2\sigma_w^2)\big) \implies \frac{\Delta y_f}{\sigma_w} = \sqrt{2\ln(y_t / y_f)}$. We substitute the $\overline{\mathrm{MS}}$ Yukawa couplings at $\mu = m_t$ directly (`t, b, tau` from the Buttazzo two-loop matching, the rest from literature values, with the real $0.05\,\mathrm{eV}$ Dirac neutrino `y_nu = 2.870000e-13` restored in `v0.9.1`):

**Table 10-5: Fermion-generation shells**

| Generation shell | Fermion and $y_f(m_t)$ | Interface offset distance $\Delta y_f / \sigma_w$ | Generation-shell interval and mean (external Table 4 Part A(ii)) |
| :--- | :--- | ---: | :--- |
| **3rd generation (core shell)** | `t` (`9.328588e-1`), `b` (`1.550000e-2`), `tau` (`1.000000e-2`) | `0.000000` / `2.862661` / `3.011866` | `[0.000000, 3.011866]` (mean `1.958176`) |
| **2nd generation (middle shell)** | `c` (`3.200000e-3`), `mu` (`5.480000e-4`), `s` (`2.850000e-4`) | `3.369007` / `3.857391` / `4.023312` | `[3.369007, 4.023312]` (mean `3.749903`) |
| **1st generation (outer shell)** | `d` (`1.500000e-5`), `u` (`7.550000e-6`), `e` (`2.991000e-6`) | `4.698502` / `4.842409` / `5.029990` | `[4.698502, 5.029990]` (mean `4.856967`) |
| **Cross-wall ghost (neutrino)** | `nu_eff` ($0.05\,\mathrm{eV}$-equivalent Dirac `2.870000e-13`) | **`7.590757`** | **Clearly outside the charged-fermion `[0, 5.03]` shells!** |

The geometric-distance shells of the three generations of charged fermions **do not interleave or overlap at all** — a huge mass span of $3.1\times 10^5$ <!-- num-ok --> is, in the eyes of the higher-dimensional wavefunction filter, merely "$5.03$ wave-packet widths farther into internal space than the top quark"!

### 10.4.2 Part B: The Gaussian Filter Measured in the Real 3D $D_6$ Double-Wall Cavity (606 Dimensions)

So that this picture does not stay a 1D analytic formula, we place a Gaussian Higgs wave packet of width $w_H = 1.0$, $\Psi_H(u) = e^{-r_u^2 / (2 w_H^2)}$ ($\Psi_H \equiv 0$ at the $R$ wall), on the **$L$-wall origin core** of the real 3D $D_6$ double-wall cavity (`Geo::d6(7.5)`: a $D_6$ ball cavity with physical-space cutoff radius $r_{\mathrm{cut}}=7.5$, $R_{\mathrm{int}} = 4.5,\; V = 303$, a $606$-dimensional Hamiltonian for the two walls, $L$-wall offset $\Delta = 1.0$), and actually compute the normalized overlap integral $Y_{\mathrm{ov}} = \frac{\sum_u V_u \Psi_H(u) |\psi_u|^2}{\sum_u V_u |\psi_u|^2}$:

**Table 10-6: The 3D $D_6$ double-wall Gaussian filter**

| Physical mode (external Table 4 Part B) | Scan parameter ($r_0$ or tunneling $\gamma$) | Measured overlap $Y_{\mathrm{ov}}$ | Suppression factor | $L$-wall weight `weight_L` | $R$-wall weight `weight_R` | Physical correspondence |
| :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| **`same_wall`** (same-wall offset) | `r0 = 0.000000` | `1.000000e0` | `1.000000e0` | `1.000000e0` | `0.000000e0` | Top quark (sits at the $L$-wall Higgs center) |
| **`same_wall`** | `r0 = 1.000000` / `2.000000` | `3.340674e-1` / `1.202913e-1` | `2.993408e0` / `8.313150e0` | `1.000000e0` | `0.000000e0` | Same-wall shells of medium-heavy fermions |
| **`same_wall`** | `r0 = 3.000000` / `3.500000` | `5.494087e-2` / **`5.424926e-4`** | `1.820139e1` / **`1.843343e3`** | `1.000000e0` | `0.000000e0` | Light-fermion outer shells (more than $1{,}800\times$ suppression!) |
| **`cross_wall`** (cross-wall tunneling) | `gamma = 0.500000` | `8.867991e-4` | `1.127651e3` | `9.885425e-4` | `9.990115e-1` | Strongly tunneling cross-wall state |
| **`cross_wall`** | `gamma = 0.010000` | `3.303337e-7` | `3.027242e6` | `3.683835e-7` | `9.999996e-1` | Weakly tunneling cross-wall state (exact $\gamma^2$ scaling!) |
| **`cross_wall`** | **`gamma = 0.000100`** | **`3.303245e-11`** | **`3.027326e10`** | `3.683735e-11` | `1.000000e0` | **Neutrino-grade ultra-strong cross-wall suppression ($3\times 10^{10}\times$!)** |
| **`R_wall_pure`** (pure opposite wall) | `gamma = 0.000000` | **`0.000000e0`** | **`inf`** | **`0.000000e0`** | **`1.000000e0`** | **Pure $R$-wall dark matter (exactly zero overlap with the $L$-wall Higgs!)** |

This table turns our geometric picture of dark matter into checkable numbers: each wall closes off its own photon and Higgs band (the pure $R$ wall's overlap with the $L$-wall Higgs is exactly `0.000000e0`), and the two feel each other's gravity only through the shared spacetime geometry — like a two-story stage divided by a partition that is perfectly soundproof and light-tight, with both levels resting on one and the same floor!


> **Where this chapter's numbers come from**: the full output of external Tables 1a–4 is in `results/w9_1_radion_and_acoustic/tables.txt`; rerun entry points are in the module table of §10.5 and in Appendix A.

---

## 10.5 This Chapter's Rust Modules, the Lean 4 Module `RadionConformal.lean`, and Scientific Boundaries

### 1. Code and Formal-Anchor Cross-Reference Table

**Table 10-7: This chapter's Rust and Lean cross-reference**

| Module / file | Zone and line count | Core function | Lean 4 module (`RadionConformal.lean`, 4 theorems) |
| :--- | :---: | :--- | :--- |
| `cw9_radion_spectrum.rs` | Zone B (`< 750` lines) | Exact GRW mixing, complex 1-loop trace anomaly, exact $32\pi^3 / 256\pi^3$ and $g_{\phi hh}$, $\Lambda_\phi^{\min}$ bisection, and the $d_\perp$ scan | `conformal_xi_six_eliminates_ghost_factor`<br>`conformal_radion_mass_matrix_det`<br>`trace_anomaly_low_energy_beta_matching` |
| `cw9_acoustic_universe.rs` | Zone B (`594` lines) | All-scale spectral dimension $d_s(\Lambda)$, $d_\perp$ normalization, the SM interface-distance spectrum, and the 606-dimensional 3D $D_6$ double-wall Gaussian filter | `extra_dim_radion_coupling_identities` |
| `tests/cw9_radion_acoustic_locks.rs` | Zone B (`4` locks) | 4 pure-Rust locks (`0.02 s`) including `w9_conformal_radion_ghost_free...` (with the SM 125 GeV width lock) | Corresponding centralized audit locks |


### 2. Scientific Boundaries (Tier A / B / C)

1. **Routes A and B are strictly mutually exclusive**: the Radion trace-anomaly spectrum of this chapter (Route B) is an independent EFT branch cut off at $4\pi\Lambda_\phi$, and **must not** be mixed with the renormalizable singlet of Chapter 9 (Route A) into a single particle (full comparison in §10.1.3).
2. **Dark-matter mass origin and cosmological gaps (Tier C)**: the exact zero overlap of the pure $R$-wall mode with the $L$-wall Higgs explains why it is invisible and evades LZ direct detection, but it still needs a source of its own mass (such as the $R$ wall's own Higgs condensate or an internal-space geometric mass $n M_{\mathrm{KK}}$), and this version of the simulator has not yet completed a full thermal history for the relic abundance $\Omega_{\mathrm{DM}} h^2 = 0.120$ and the CMB extra radiation $\Delta N_{\mathrm{eff}}$.
3. **The warp-scale gap remains unsolved (Tier C)**: this framework has not yet derived from first principles how warped geometry pushes the double-wall breathing mode from $10^{17}\,\mathrm{GeV}$ down to $\mathrm{TeV}$, and we make no claim that it is a final theory of everything.

---

## 10.6 Self-Check After Reading This Chapter

1. **Why do ultra-high-frequency cross-wall modes ($10^{35}\,\mathrm{Hz}$) never exceed the speed of light?** — The speed budget is locked by $v_\parallel^2 + v_\perp^2 = c^2$; higher frequency means more of the budget spent bouncing in the cross-wall standing wave, so the 3D group velocity $v_g = c^2/v_p < c$ is actually slower.
2. **Why did the `H-1B` conformal coupling $\xi = \frac{1}{6}$ flip the channels in the `1000 GeV` LHC search?** — Because at $\xi = \frac{1}{6}$, $a \equiv 0,\; Z^2 \equiv 1$, so $\kappa_V^\phi$ is suppressed by $64\times$ and the leading $m_\phi^2$ term of $g_{\phi hh}$ cancels; the $WW/ZZ/hh$ widths collapse together, $\mathrm{BR}(jj)$ surges to **`96.93%`**, the survival lower bound relaxes from `6.603318 TeV` ($hh$ dominated) to `1.076686 TeV` (`ZZ` dominated), and the `1500–3000 GeV` high-energy region flips to $\gamma\gamma$ dominance (`1.514867–2.671603 TeV`)!
3. **Why does the all-scale spectral dimension $d_s(\Lambda)$ trace a mountain-shaped curve $4.000000 \to 6.321107 \to 0.013911$?** — At low energy the internal space is frozen and only 4D is seen; after crossing $M_{\mathrm{KK}}$ the 3D double-wall harmonic tower wakes up and lifts the dimension past 6; after crossing the quasicrystal UV cutoff $M_{\mathrm{lat}}^{\mathrm{UV}}$ the total state count saturates, and the slope smoothly returns to zero, automatically canceling the UV divergence.
4. **How does the 3D $D_6$ double-wall Gaussian filter mirror charged fermions, neutrinos, and dark matter at once?** — Same-wall offsets give exponential suppression ($1{,}843\times$), matching the three-generation shells `[0, 5.03]`; weak cross-wall tunneling gives $\gamma^2$ suppression (up to $3.03\times 10^{10}\times$), matching the neutrino (`7.590757`); the pure $R$ wall's overlap with the $L$-wall Higgs is exactly `0.000000`, giving the geometric picture of dark matter that communicates only through gravity.

> **Continuation and next-chapter preview (`CH10B` → Chapter 11)**: Before turning to Chapter 11, read the high-energy summary continuation that comes immediately after, **CH10B (`OP-MPS-01` ancestry probe)** — it closes out the high-energy routes with a Route A two-loop RGE diagnostic, testing the scale division of labor between Routes A and B and the $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ parent-group convergence hypothesis; then in Chapter 11 we will raise our vantage point for a full panoramic review — **"Drawing the Boundaries — The Four Great Hard Walls, Seven No-Go Entries, and the 2027 Blind-Test Bets"**!
