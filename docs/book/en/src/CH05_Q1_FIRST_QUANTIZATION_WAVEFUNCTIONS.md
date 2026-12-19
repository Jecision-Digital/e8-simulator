# Chapter 5: The Single-Particle World — Wavefunctions, Symmetry, Magnetic Monopoles, and Double-Wall Interference

The word "wavefunction" appears so often in physics books that it is easy to forget the very specific demands behind it: probability must be conserved, phase must be observable, and the background spacetime must not vibrate along with it. Here, for the first time, we place a particle on the purely intrinsic stage built earlier and see how those demands turn into discrete computations.

> **Learning objectives for this chapter**:
> 1. **What is a genuine Q1 wavefunction, in the strict sense?**—strict probability normalization $\sum_u V_u|\psi_u|^2 \equiv 1$, unitary evolution, phase interference and probability current, and the fundamental boundary between it and the Q2 semiclassical condensate field of Chapter 6.
> 2. **Tests from conventional computational physics: 3d/1f nuclear orbitals (`C-3`), 3d/1f nuclear orbitals (ten-thousand-vertex bulk) (`C-3b`), the bulk C-3b ten-thousand-vertex test (`B-1`), and the weak-field Zeeman quantum magnetometer (`A-6`)**: Why, in a 3D spherical cavity with $V = 10{,}353$ vertices, do the $3d$ nuclear orbitals of the icosahedral quasicrystal $D_6 \to H_3$ converge as $O(a^4)$ and clearly outperform the cubic lattice $\mathbb{Z}^3$ by $22.9\sigma$, and serve as a high-precision Zeeman magnetometer with an equidistance accuracy of $0.002\%$?
> 3. **Single-particle wavefunctions in gauge fields: the Dirac magnetic monopole and the 2I sixfold degeneracy (`M-1`), the monopole 3D wavepacket scattering animation (`A-8`), the 3D quasicrystal real-time wavepacket light cone (`S-1`), complex-conjugate time reversal ($\psi \to \psi^*$), and the discrete probability-current flip (`B-7`)**: How does the Peierls phase link $e^{i\theta_{uv}}$ make the Dirac monopole's string exactly invisible (error $< 10^{-13}$), how does the double-cover group $2I$ protect the growth of a sixfold degenerate state, and why does conjugating the wavefunction $\psi \to \psi^*$ instantaneously turn an "accretion flow" into an "ejection flow"?
> 4. **The fermion-topology trap: true $8V$ Wilson–Callias topological zero modes (`A-5`)**: Why does stuffing the Wilson doubler-removal term directly into the $4V$ Dirac operator trigger the Aoki gap collapse, while moving it into a fifth anticommuting orthogonal channel (the true $8V$ Wilson–Callias operator) yields `1+3+3+1` topological zero modes and a $99.95\%$ pure singlet?
> 5. **Single-particle interference and a baryogenesis prototype in the double-wall world: true 604/606 double-wall single-point portals (`A-7`), the 3D double-wall cavity, the AB flux ring, and the 16 fixed points (`B-5`), and `v0.7` hard wall 1 & hard wall 2; the four open hard walls are treated in Chapter 11**: the gauge selection rule of the single-point portal ($B^3 \vee B^3$), the four-sided Aharonov–Bohm flux ring, the discrete Csáki asymmetric collapse, and how the true $16V = 4{,}848$-dimensional double-wall nonequilibrium CP quench uses exact Strang–Chebyshev evolution to measure Sakharov's three microscopic ingredients!

---

## 5.1 Plain-Language Intuition: What Is a True "Q1 Wavefunction"?

In Chapter 1 we laid down an iron rule for the whole book: **not every function that varies with space deserves to be called a wavefunction.** At the **Q1 (first quantization)** level, a wavefunction is the **complex probability-amplitude state vector** of one quantum particle (or a single degree of freedom), $\psi \in \mathbb{C}^{d V}$ (where $d = 1$ is a spinless scalar particle, $d = 4$ a Dirac fermion, $d = 8$ a Callias fermion carrying $SU(2)$ isospin, and $d = 16$ a double-wall mirror Callias fermion).

Three checks let you recognize a genuine Q1 wavefunction at a glance:

1. **Total probability is always exactly $1$, with nothing lost or gained**:
   Multiply the vertex value $\psi_u$ by the square root of the Voronoi room volume, $\varphi_u \equiv \sqrt{V_u}\,\psi_u$ (the symmetric similarity-transform basis of Chapter 2); then, however time evolves:
   $$\sum_{u=1}^{V} \|\varphi_u(t)\|_2^2 \;=\; \sum_{u=1}^{V} V_u\,\|\psi_u(t)\|_2^2 \;\equiv\; 1.$$
2. **Linear superposition and complex phase interference**:
   The governing equation is always a **linear** stationary eigenvalue equation $H\varphi = E\varphi$ or a **linear unitary** Schrödinger/Dirac evolution equation:
   $$i\,\frac{\partial\varphi}{\partial t} \;=\; H(t)\,\varphi \quad\Longrightarrow\quad \varphi(t + \Delta t) = \mathcal{T}\exp\!\left(-i\int_t^{t+\Delta t} H(\tau)\,\mathrm{d}\tau\right)\varphi(t).$$
   Changing only the overall phase $\varphi \to e^{i\alpha}\varphi$ leaves observables unchanged, but the **relative phase difference between different spatial points or between two paths** determines where the particle flows (probability current $J_{uv}$) and whether the two paths add constructively or cancel destructively (Aharonov–Bohm interference and CP-violating quench)!
3. **A fixed background stage (it does not bend space in response)**:
   In pure Q1 experiments, the external potential $V_{\mathrm{ext}}(u)$, the magnetic link $e^{i\theta_{uv}}$, or the hedgehog background $(\vec{\Phi}_u, U_e)$ are all fixed in advance; the particle only has to resonate as a standing wave there or propagate and scatter across it. Once the field itself begins to condense through nonlinear self-interaction or to bend spacetime in response, we have entered Q2, the domain of Chapter 6.

### 5.1.1 Why These Five Sets of Experiments? — A Single Progression from Simple to Complex

The five sections that follow look like five independent topics, but they are the same particle with one more condition imposed at each step:

* **First, test only whether the stage is symmetric** (next section): no gauge field and no time evolution, only a spherically symmetric potential and a lattice; orbital splittings test whether $D_6$ truly has icosahedral symmetry.
* **Then add gauge fields and time** (the section after): let the particle loop around a magnetic monopole with the Peierls phase on its links, then set the wavepacket in motion; finally, use complex conjugation to check what "time reversal" reverses.
* **Then add spin, isospin, and lattice fermions** (a later section): on a lattice the same particle meets doublers; the Aoki gap collapse and Wilson–Callias zero modes are the trap and its cure.
* **Finally, turn one stage into two**: set two $D_6$ quasicrystals side by side and let the wavefunction tunnel between the walls; the gauge selection rule, AB phase, discrete Csáki, and chiral quench all play out at this double-wall interface.
* **The last section** maps these experiments back to the code, Lean anchors, and honest boundaries; raw readings and further detail go in Appendix A.

The order is set not by difficulty but by the conditions added: each section adds exactly one kind of physics and asks how the original wavefunction responds.

---

## 5.2 Tests from Conventional Computational Physics: $3d / 1f$ Nuclear Orbitals and the $0.002\%$ Zeeman Quantum Magnetometer

With the Q1 conditions of the previous section in hand, the first question to ask is the simplest: switch off the gauge field and leave only a spherically symmetric potential; is the energy spectrum of the particle on this $D_6$ quasicrystal stage cleaner than on a cubic lattice? This is precisely the kind of test conventional computational physics is best at, and it carries no high-energy-theory baggage.

### 5.2.1 Single-Center Orbital Test (`C-3`): Why Must the Cubic Lattice Split `2+3`, While the Quasicrystal Locks `5` and `4+3` Exactly?

In a 3D spherical cavity of radius $R_{\mathrm{int}} = 4.5$ (`r_cut = 7.5`), we place a completely spherically symmetric quartic-oscillator potential $V_{\mathrm{HO4}}(r) = \frac{1}{2} r^2 + \frac{1}{20} r^4$ <!-- num-ok --> (the quartic term breaks the accidental $SU(3)$ degeneracy of the pure harmonic oscillator, cleanly separating $2s$ from $1d$ and $2p$ from $1f$, and leaving only the pure $SO(3)$ spherical degeneracy!).

Writing down the discrete symmetric Hamiltonian (reusing the DEC Laplacian $K$ of Chapter 2):
$$H_{uu} = \frac{D_u}{V_u} + V_{\mathrm{HO4}}(r_u), \qquad H_{uv} = -\frac{w_{uv}}{\sqrt{V_u V_v}} \quad (u \sim v).$$

Placing the same central potential on three grids of equal density ($\rho = 1.000$) and solving the low-energy spectra (`sim_search::c3_dwave::analyze`) yields strikingly different results:

| Grid type | Retained point-group symmetry | $3d$ ($\ell = 2$, 5-dimensional) level pattern and splitting | $1f$ ($\ell = 3$, 7-dimensional) level pattern | Agreement with group-theory predictions |
| :--- | :---: | :--- | :--- | :---: |
| **$D_6 \to H_3$ icosahedral quasicrystal** | $I_h$ (order 120) | **`"5"`** ($H_g$ strictly fivefold, splitting **`< 1e-12`**) | **`"4+3"`** ($G_u \oplus T_{2u}$, forbids $2p$–$1f$ mixing!) | **100% exact** |
| **$\mathbb{Z}^3$ cubic lattice** | $O_h$ (order 48) | **`"2+3"`** ($E_g \oplus T_{2g}$, spurious splitting **`0.109`**) <!-- num-ok --> | `1+3+3` (contains $T_{1u}$, spuriously mixes with $2p$) | **100% exact** |
| **`PoissonVoronoi` random grid** | None ($C_1$) | All split into 5 separate spurious lines (splitting **`> 1e-2`**) | All split into 7 spurious lines | No symmetry protection |

### 5.2.2 Unbiased Bulk-Space Test (`C-3b` / `B-1`): Move the Nucleus Off the Origin, and $D_6$ Still Clearly Beats $\mathbb{Z}^3$ by $22.9\sigma$!

A natural question follows: "*We just placed the nucleus exactly at the icosahedral symmetry center of the $D_6$ quasicrystal, $\mathbf{r}_0 = (0,0,0)$, so of course there was no splitting! If in a real physical setting the nucleus moves freely through space, away from the symmetry center (equivalent to randomly shifting the internal-space phason $\mathbf{c}_\perp$), will $D_6$ still beat the cubic lattice?*"

This is the ultimate test that `B-1` (`cw1_zeeman_wavepacket.rs`) answers head-on with sparse Block-6 Davidson on a **ten-thousand-vertex bulk spherical cavity**! We push the cavity scale up to $L \in \{2.0, 2.5, 3.0\}$ (with the vertex count climbing to $V = 10{,}353$) and collect statistics on the $3d$ fivefold splitting over 16 off-origin random phason shifts $\mathbf{c}_\perp$:

* **$L = 2.0$**: the `D6` mean **`1.972052e-2`** is already below the `Z3` value **`2.222118e-2`**;
* **$L = 3.0$ ($V = 10{,}353$)**:
  * the measured `D6` splitting plunges to **`4.0543e-3`**, with a convergence exponent of **$\gamma_{D_6} \approx 4.20$** (precisely realizing the **$O(a^4)$** predicted by the group theory of Chapter 3!);
  * while `Z3` stays stuck at **`9.7749e-3`** (converging at a glacial pace of only $O(a^2)$);
  * even the **worst single sample** among the 16 `D6` samples lies more than $40\%$ below `Z3`, with an overall statistical significance of **$22.9\sigma$**! <!-- num-ok -->

This proves that **the icosahedral quasicrystal's advantage is no artifact of origin symmetry; it is a genuine bulk $O(a^4)$ rotational-fidelity advantage!**

### 5.2.3 Weak-Field Zeeman Quantum Magnetometer (`A-6`): `0.002%` Five-Line Equidistance and Honest Finite-Lattice-Spacing Renormalization

Since the $3d$ orbitals of $D_6$ have zero spurious splitting at zero magnetic field, let us apply an extremely weak uniform magnetic field along the $z$ axis, $B \in [10^{-4}, 10^{-2}]$ (adding the Peierls magnetic phase $\theta_{uv} = \frac{B}{2}(x_u y_v - y_u x_v)$ through the edge links); continuum quantum mechanics predicts that the five levels with magnetic quantum numbers $m = -2, -1, 0, +1, +2$ should split into **5 strictly equidistant Zeeman lines**!

`cw1_zeeman_wavepacket::zeeman_scan` produces two measured results of great pedagogical value:
1. **Five-line equidistance accuracy advantage**: at $B = 10^{-3}$, the adjacent spacings of the five `D6` lines are highly uniform, with a relative equidistance error of **`equidist_rel < 1e-3`** (measured to **`0.002%`** <!-- num-ok -->); by contrast, the cubic `Z3` carries a spurious cubic splitting of `0.109` <!-- num-ok --> already at zero field, so the weak-field Zeeman signal is completely drowned out!
2. **Finite-lattice-spacing orbital $g$-factor renormalization**: under the unit-density HO4 potential, the measured total D6 Zeeman span divided by $4B$ is not the continuum value $1.000$ but **`span / (4B) = 0.6597`**. The deviation comes from the finite-lattice-spacing suppression of the tight-binding momentum operator, $\frac{\sin(k\ell)}{k\ell} \approx 1 - \frac{1}{6}\langle k^2\rangle\ell^2$ (the $t_{2g}$ triplet of Z3 shows a similar suppression); it is not a bug but a lesson in discrete quantum mechanics worth recording.

---

## 5.3 Gauge Topology and Real-Time Wavepackets: The Dirac Magnetic Monopole, the 3D Light Cone, and "Complex-Conjugate Time Reversal"

The previous section looked only at static spectra without gauge fields; now we add gauge fields and time: first place a Dirac magnetic monopole, then set a wavepacket in motion, and finally ask what conjugation changes.

### 5.3.1 Dirac Magnetic Monopole and $2I$ Non-Crystalline Sixfold Degeneracy (`M-1`)

Place a Dirac magnetic monopole of magnetic charge $g_m = \frac{n_D}{2}$ at the center of the sphere. Its magnetic vector potential $\mathbf{A}(\mathbf{r})$ cannot be smoothly defined over the whole sphere and inevitably carries a singular line shooting from the origin in some arbitrary direction $\hat{\mathbf{n}}$—the **Dirac string**!

In `sim-search/src/cm1_monopole.rs`, we excise the single origin vertex and integrate the magnetic vector potential into the Peierls phase $\theta_{uv}(\hat{\mathbf{n}})$ on every edge, directly testing the most famous topological quantization condition in quantum mechanics (**Dirac quantization**):
* **When $n_D \in \{1, 2, 5\}$ (integer magnetic charge)**: swing the Dirac string abruptly from direction $\hat{\mathbf{n}}_1 = (0.17, 0.29, 0.94)$ to the completely different direction $\hat{\mathbf{n}}_2 = (-0.61, 0.53, -0.59)$, and the entire spectrum of the $D_6$ Hamiltonian shifts by **`< 1e-13`**! This proves that the Dirac string is **completely unobservable and exactly invisible** on the discrete quasicrystal (corresponding to the $U(1)$ gauge-equivalence lock of `MonopoleGauge.lean`)!
* **Counter-test (half-integer $n_D = 0.5$)**: as soon as the magnetic charge is changed to the disallowed half-integer value, rotating the Dirac string direction immediately produces a huge spectral jump of **`> 1e-2`**—the Dirac string shows itself at once!
* **$2I$ double-cover-group protection ($n_D = 5$, total angular momentum $j = 5/2$, sixfold degenerate state)**: the cubic lattice's double-cover group $2O$ has a maximum irreducible dimension of only 4, so it necessarily splits the sixfold state into **`2 + 4`** (splitting **`> 1e-3`**); by contrast, the icosahedral quasicrystal's double-cover group $2I$ possesses the unique **6-dimensional irreducible representation $I_{5/2}$**, locking the 6 levels within **`< 1e-12`** in the `M-1` measurements!

### 5.3.2 A Complex Wavepacket Hitting the Monopole (`A-8`) and the 3D Quasicrystal Light Cone (`S-1`)

Using the zero-allocation Chebyshev real-time evolver of Chapter 2, we turn static eigenstates into a genuine 3D quantum animation:
* **3D real-time light cone (`S-1`: `cs1_resonance_lightcone.rs`)**: releasing a compact wavepacket from the origin, evolving 128 steps forward and reversing 128 steps back, gives a measured `D6` time-reversal L2 error of **`< 1e-12`** (with axial vs. diagonal anisotropy far below that of `Z3`, showing an $8\times$ advantage at `V = 7,039` <!-- num-ok -->).
* **Wavepacket scattering off the monopole (`A-8`: `cw1_zeeman_wavepacket::monopole_scatter`)**: we fire a 3D complex wavepacket sideways at the $n_D = 5$ monopole. The magnetic Lorentz force (the monopole's radial field $\mathbf{B} \propto \hat{\mathbf{r}}/r^2$) produces a clear transverse deflection of **`-0.157586`** (versus only **`5e-16`** <!-- num-ok --> for the field-free wavepacket); after the run, reversing time returns the wavepacket exactly to its starting point, to within **`2.33e-15`**, and the run exports a 5-frame `.vtu` / `.pvd` animation sequence for 3D visualization!

### 5.3.3 Does Conjugating the Wavefunction Produce Antigravity? — Phase Reversal and Probability Current (`B-7`)

The answer first: **complex conjugation reverses the phase, not the mass; it does not produce antigravity.** It is like running a video backwards: the motion reverses, but the weight of the objects in the film does not turn negative.

Write the wavefunction of a single particle as

$$\psi(\mathbf{x},t)=\sqrt{\rho(\mathbf{x},t)}\,e^{i\theta(\mathbf{x},t)},$$

where $\rho=|\psi|^2$ is the **probability density** and $\theta$ is the **phase**. Complex conjugation gives $\psi^*=\sqrt{\rho}\,e^{-i\theta}$: the squared modulus $\rho$ is completely unchanged and only the phase changes sign. In quantum mechanics the probability current is proportional to the phase gradient, so reversing the phase reverses the direction of the flow.

**What does gravity see?** In the Newtonian limit, the source of the static gravitational potential is the mass–energy density; for a single-particle wavefunction, that is $|\psi|^2$. After conjugation,

$$|\psi^*(\mathbf{x})|^2 \equiv |\psi(\mathbf{x})|^2,$$

so the static mass density, total mass, and Newtonian gravitational potential are all unchanged. The `B-7` measurement directly compares the potential before and after conjugation: the difference is `max|ΔΦ| < 1e-13` (exactly `0` in practice). Nothing turns into negative mass, nor does attractive gravity become repulsive antigravity.

**What actually flips?** The **probability current** carried by the phase gradient, that is, where the particle flows. Consider a one-dimensional radial wave: an inward-converging phase can be written $\psi_+ \propto e^{-ikr}$, and the outward-diverging phase is its conjugate $\psi_- = \psi_+^* \propto e^{+ikr}$; the two phases propagate in opposite directions. The measured probability currents are

$$J_+ = -1.695780372, \qquad J_- = +1.695780372, \qquad |J_+ + J_-| < 10^{-13},$$

one inward and one outward, equal in magnitude and opposite in direction. In the B-7 setup, `ψ_+` evolves forward in time and `ψ_-` backward; the mean radii of both wavepackets contract from `2.490964` to `2.005177` (raw table `r+(T)=r-(T)=2.005177`), differing only in the direction of the radial current. This is what "time reversal" concretely means for a wavefunction: if the direction of phase rotation originally tracked time forward, conjugation plays time backwards.

**A black hole/white hole is only an analogy.** In toy models of fluid gravity, the fluid velocity field can be written as the phase gradient $\mathbf v = \nabla\theta$; an inward flow mimics black-hole accretion, an outward flow mimics white-hole ejection. What is verified here is the reversal of the same phase flow on a discrete grid, and that it is independent of the static gravitational source. This is not a claim to have created a white hole in a laboratory, much less that conjugation produces antigravity.

In other words: **conjugation turns "inward" into "outward" without turning "positive mass" into "negative mass."**

> **Where the numbers come from (verifiable)**: the values in this section—`max|Phi+ - Phi-| = 0.000e0`, `J_r(+) = -1.695780372`, `J_r(-) = +1.695780372`, `|J+ + J-| = 0.000e0`, and the radii `r0 = 2.490964`, `r+(T) = 2.005177`, `r-(T) = 2.005177`, `|r+ - r-| = 0.000e0`—all come from external Table 4 of `results/w1_zeeman_wavepacket/tables.txt`. The implementation is `cw1_zeeman_wavepacket::conjugate_flow` (`crates/sim-search/src/suites/cw1_zeeman_wavepacket.rs`); the rerun entry is the row-14 `B-7` entry of Appendix A (`w1_zeeman.toml`); `scripts/check_book_numbers.py --strict` checks these numbers against the raw table.

---

## 5.4 Bypassing the Aoki Gap Collapse: True $8V$ Wilson–Callias Topological Zero Modes (A-5)

> **An analogy first**: think of the Wilson term and the Yukawa mass as the two legs of a right triangle. If they land in the same channel, Aoki gap collapse occurs: the two forces cancel and the hypotenuse is crushed to zero; move the Wilson term into an orthogonal channel and the two add as a sum of squares, so the hypotenuse cannot vanish.


The previous two sections dealt with a scalar or a $U(1)$-charged single particle; now we give it spin and isospin and step into lattice fermions. In computational high-energy physics, placing fermions on a discrete lattice coupled to a non-Abelian $SU(2)$ hedgehog monopole (the relaxed solution $(\vec{\Phi}_u, U_e)$ of `A-4` in Chapter 6) and capturing the "topologically protected fractional-charge zero mode" predicted by the **Jackiw–Rebbi / Callias index theorem** is a stringent test, notoriously hard to get right.

A word of background first: writing the Dirac equation directly on a discrete lattice produces extra ghost copies (doublers) at the momentum-space boundary; the traditional remedy is to add a Wilson penalty term that pushes the doublers up, but if it is squeezed into the same diagonal channel as the Yukawa mass, the two cancel to zero (Aoki gap collapse). The cure is to move the penalty term into a new orthogonal dimension so that the two add as squares—this is the key to $4V \to 8V$ below.

### 5.4.1 A Classic Trap: Why Does the $4V$ Operator Suffer Aoki Gap Collapse?

In the first attempt, suppose the positive-definite Wilson Laplacian term $W_{SU(2)}$, meant to kill fermion doublers, is stuffed directly into the **same $\beta$ channel** as the Yukawa mass $y\vec{\Phi}\cdot\boldsymbol{\tau}$:
* on the trivial vacuum or a hedgehog background, the positive-definite $W_{SU(2)}$ cancels directly against the negative mass component $-y v$ in the same diagonal channel;
* the result is that the trivial-vacuum gap collapses to zero spontaneously (the famous **Aoki phase gap collapse** of lattice QCD), leaving no way to tell which mode is a true topological zero mode and which is a spurious doubler!

### 5.4.2 The Cure: A Fifth Anticommuting Orthogonal Channel (the True $8V \times 8V$ Wilson–Callias Operator)

Since the 4-component Dirac matrices have already used up $\alpha_1, \alpha_2, \alpha_3, \beta$, we enlarge the space to the full **$8V \times 8V$ chiral block structure**, letting $W_{SU(2)}$ live independently on the **fifth orthogonal diagonal channel $\Sigma = \mathrm{diag}(+I_{4V}, -I_{4V})$** that anticommutes with $D_0$:
$$H_{\mathrm{JR}}(+y) \;=\; \begin{pmatrix} +W_{SU(2)}(r_W) & D_0^\dagger(+y) \\ D_0(+y) & -W_{SU(2)}(r_W) \end{pmatrix} \in \mathbb{C}^{8V \times 8V}, \qquad D_0(y) = i\,K_{SU(2)} + y\,(\vec{\Phi}\cdot\boldsymbol{\tau})\otimes I_2.$$

Squaring the operator immediately reveals the key point: because $W_{SU(2)}$ sits in the diagonal channel and $D_0$ in the off-diagonal channel, as long as the two nearly anticommute, the squared energy in the trivial vacuum becomes **the sum of two positive-definite terms** $E^2 \approx W^2 + D_0^\dagger D_0 \ge (y v)^2$—**completely curing the Aoki gap collapse**!

The results of `cw2_jackiw_rebbi.rs` on an actual $D_6$ hedgehog monopole are remarkably clean:
1. **The trivial-vacuum gap is rock solid**: the lowest eigenvalue $|E_0| = \mathbf{1.504710}$ / **`1.512968`** (fully preserves the $y v = 1.5$ bulk gap!);
2. **An isolated topological zero mode emerges on the hedgehog background (`rW = 0.05`)**:
   * the lowest-state energy plunges to **`E0 = -5.2076e-2`** (more than 25 times smaller than the bulk gap!);
   * **chiral purity**: $\langle\Sigma\rangle = \mathbf{-0.999}$ (strictly locked into a single chiral sector!);
   * **spin–isospin singlet overlap**: overlap with the analytically predicted singlet $|\chi_0\rangle = \frac{1}{\sqrt{2}}(|\uparrow\downarrow\rangle - |\downarrow\uparrow\rangle)$ reaches **`0.9995`** ($99.95\%$!);
   * **strongly localized at the monopole core**: the wavepacket radius is only **`r_rms = 0.651`** (far smaller than the cavity radius $R_{\mathrm{int}} = 4.5$);
   * **finite-cavity `1+3+3+1` fine spectrum and exact chiral flip**: when the Yukawa coupling changes sign, $y \to -y$, the operator satisfies the exact anti-chiral symmetry $X H_{\mathrm{JR}}(+y) X + H_{\mathrm{JR}}(-y) = 0$, and the zero-mode chirality flips instantaneously from $-0.999$ to $+0.999$!

---

## 5.5 Q1 Quantum Mechanics in the Double-Wall World: Portal Selection Rule, AB Ring, Discrete Csáki, and the True $16V$ CP Quench

We have now made sense of the wavefunction on a single stage; the final step is to duplicate the stage and let the particle tunnel between the walls. In this final section we place two identical $D_6 \to H_3$ quasicrystal cavities (left wall $L$ and right wall $R$) side by side, letting a single-particle wavefunction tunnel and interfere between two parallel walls—this opens up four major experiments at once: `A-7`, `B-5`, and `v0.7` hard wall 1 / hard wall 2!

### 5.5.1 The "Gauge-Topological Selection Rule" of the Double-Quasicrystal Inter-Wall Portal (`A-7`)

Dimensions first: each $D_6 \to H_3$ quasicrystal wall has $V = 303$ vertices, so the two together span 606 dimensions; a single-point core portal removes one vertex at each wall's origin, so the real-time evolution lives in 604 dimensions. That is what "604/606" means later in the text.

If we place a Dirac magnetic monopole of $n_D = 2$ on wall $L$ and then connect walls $L$ and $R$ with weak tunneling $\gamma$, what happens?
* **The gauge selection rule**: if you open bare inter-wall bridges without gauge links at two spatially separated vertices $u_1, u_2$, a particle can "cross from $u_1$ to wall $R$ $\to$ travel along wall $R$ to $u_2$ $\to$ cross back to wall $L$"; this inter-wall closed loop bypasses the magnetic gauge transformation of wall $L$ and **immediately breaks the $U(1)$ gauge invariance of wall $L$, exposing the Dirac string**!
* **The only admissible bare inter-wall topology**: the **single-point core portal** (topologically the wedge sum $B^3 \vee B^3$, which creates no new nontrivial inter-wall loop)!
* **The three-in-one lock measured by `cw2_gauge_higgs::dual_scan`** ($604$-dimensional real-time complex Chebyshev evolution):
  1. the combined global probability of the two walls is strictly conserved (`norm_drift < 1e-13`);
  2. wall $L$ alone shows a genuine apparent probability-current loss (the wavepacket flows through the core portal to wall $R$);
  3. even while inter-wall loss is underway, rotating the direction of the $n_D = 2$ Dirac string inside wall $L$ changes the evolution trajectory of the whole double-wall system by only **`< 1e-12`** (measured `2.40e-14` <!-- num-ok -->), whereas the half-integer control $n_D = 0.5$ gives **`control_diff > 1e-4`**!

### 5.5.2 The 3D Double-Wall Aharonov–Bohm Flux Ring (`B-5`) and Discrete Csáki Asymmetric Self-Tuning (`v0.7` Hard Wall 1)

If we switch on two-channel tunneling carrying the flux phase $\phi_{\mathrm{AB}}$ between the two nearest-neighbor core vertices $u_0, u_1$, $-t(R_w)\big(|u_0\rangle\langle u_0| + e^{i\phi_{\mathrm{AB}}}|u_1\rangle\langle u_1|\big)$:
* **Analytic precision at extremely weak tunneling (`B-5`)**: in the 606-dimensional double-wall cavity, even when tunneling is suppressed to $\gamma = 10^{-6}$, the numerical splitting still agrees with analytic perturbation theory to **`2.27e-11`**;
* **Four-sided AB flux-ring interference (`B-5`)**: rotating the phase from $\phi_{\mathrm{AB}} = 0$ to $\pi$ produces strong destructive interference between the two inter-wall paths; the full-spectrum partition-sum modulation $\Delta Z(\pi) = \mathbf{-5.981\times 10^{-6}}$ precisely matches the cosine law $\frac{1 - \cos\phi}{2}$ (measured ratio **`0.49992`**!);
* **The "discrete Csáki asymmetry law" of dynamically coupled double walls (`v0.7` hard wall 1: `cw6_double_wall_regge` & `cw6_double_wall_cavity`)**:
  When we apply a vacuum-energy shift $\Delta V$ to wall $L$ and simultaneously relax the Q1 inter-wall ground-state wavefunction together with the Layer 3 Regge geometry (see `ReggeGeometry.lean::two_wall_characteristic_identities`), the system reveals a striking physical asymmetry:
  * **Positive shift ($\Delta V > 0$, energy increase)**: the Q1 ground-state wavefunction actively escapes the high-energy $L$ wall and migrates to the $R$ wall—on the 5-cell the $L$-wall weight drops to **`p_L = 0.016217`** and the curvature penetration is suppressed to **`eta = 0.120678`** (in the 3D $D_6$ cavity, $\Delta V = +0.8$ pushes `p_L_gs` down to **`0.001356`**), demonstrating powerful self-tuning screening!
  * **Negative shift ($\Delta V < 0$, e.g. energy lowering by Higgs condensation)**: because the quantum ground state is naturally drawn into a "deeper potential well," the wavefunction collapses entirely back onto the $L$ wall—on the 5-cell **`p_L = 0.988339`**, **`eta = 0.893657`** (in the 3D $D_6$ cavity, $\Delta V = -0.8$ drives it up to **`p_L_gs = 0.998658`**)! This **precisely reproduces, on a discrete quasicrystal, the famous Csáki self-tuning No-Go of high-energy physics**: a passive ground-state double wall can screen positive energy shifts but cannot screen symmetry-breaking negative vacuum energy!
  * Meanwhile, at $\Delta V = 0$, $\phi_{\mathrm{AB}} = 0 \to \pi/2 \to \pi$ acts as a clean pure-quantum switch, smoothly tuning the 3D $D_6$ double-wall partition sum $Z_{\mathrm{harm}}$ from **`42.27756`** to **`42.43472`** and **`42.64407`** (simultaneous gradient residual $\le \mathbf{8.72\times 10^{-11}}$)!

### 5.5.3 Nonequilibrium CP Quench of the True $16V$ Double-Wall $8V$ Callias Zero Mode (v0.7 Hard Wall 2)

> **A quick analogy**: think of the $16V$ double-wall system as a piece of red-hot iron: the CP phase sets the direction of heat treatment, and the rate at which the wall separation $R_w(t)$ opens is the quench rate. The three checks below confirm that no net chirality is generated without CP violation, that a net chirality appears once CP is violated, and that the left and right mirrors do not quietly bias the result.


Why does the universe contain more matter than antimatter? The Soviet physicist Sakharov (1967) proposed three necessary conditions: **baryon/chiral number violation**, **CP violation**, and **departure from thermal equilibrium**. In `cw6_chiral_quench.rs`, we assemble the $8V$ Callias operator $H_L$ of wall $L$ ($V = 303 \implies 8V = 2{,}424$) and its strictly isospectral mirror on wall $R$, $H_R \equiv X H_L X$, into a huge **$16V = 4{,}848$-dimensional true double-wall fermion system**:
$$H_{\mathrm{DW}}^{16V}(t) \;=\; \begin{pmatrix} H_L & 0 \\ 0 & X H_L X \end{pmatrix} + \gamma(t)\,V_{\mathrm{port}}^{(u_0)}(\theta_{\mathrm{CP}}), \qquad \gamma(t) = \gamma_0\,e^{-R_w(t)/\xi_w}.$$

* **Strictly isospectral, zero bias**: the measured `mirror_operator_error < 1e-12`, and the chiralities of the left and right wall topological zero modes are exactly opposite, $|\chi_{0,L} + \chi_{0,R}| < 10^{-12}$ (and $|\chi_{0,L}| > 0.95$).
* **Initial-state chirality strictly zero**: $|\Psi(0)\rangle = \frac{1}{\sqrt{2}}(|\psi_{0,L}\rangle + |\psi_{0,R}\rangle)$, with total net chirality $\chi_{\mathrm{tot}}(0) \equiv 0$ and $50\%$ probability on each wall.
* **Zero-rebuild second-order Strang–Chebyshev evolution**: because $H_L, H_R$ are time-independent, only 1 sparse `ChebyshevPlanComplex` needs to be prebuilt; each step sandwiches the within-wall evolution between $4$ exactly closed $2\times 2$ CP rotation portals at the single core vertex $u_0$, while the wall separation $R_w(t)$ opens smoothly (quench timescale $\tau_q$) until the two walls decouple and freeze completely!

**The measurements lay out all three of Sakharov's conditions**:
1. **CP-conserving null control ($\theta_{\mathrm{CP}} = 0$)**: the final-state total net chirality is **`chi_tot = -1.05e-15`** (with no CP violation, no net chirality is produced);
2. **Turning on the CP-violating phase ($\theta_{\mathrm{CP}} = \pm\pi/2$)**:
   * a large frozen net chirality of exactly opposite signs emerges, **`chi_tot = ∓0.470549`** (compare the two-level analytic prediction **`pred_2lvl = -0.5229`**; the discrepancy comes entirely from the real $16V$ bulk continuum leakage **`bulk_leakage = 0.06375`**!);
   * the left/right wall probabilities become unbalanced, with **`P_L = 0.7458 / 0.2542`**, while the final state remains strongly locked to the monopole core (core probability **`0.968382`**);
   * the global norm drift is only **`1.8e-14`**, and the L2 error from time-reversing the quench is only **`1.626e-14`**!
3. **Nonequilibrium quench-rate response**: scanning $\tau_q \in \{0.2, 0.8, 2, 5, 12\}$, the net chirality shows clear Rabi quench oscillations as a function of the accumulated rotation angle: **`+0.8186 / +0.5164 / -0.4705 / -0.6012 / -0.1389`**;
4. **Sign-flipped Yukawa control ($H_R = H_L(-y)$)**: once the left and right walls lose strict isospectral resonance because of the finite Wilson splitting, the net chirality is immediately suppressed by $17\times$ to **`0.0276`**—precisely confirming the crucial amplifying role of resonant isospectrality in inter-wall chirality transfer!

---

## 5.6 Rust Modules, Lean 4 Anchors, Audit Locks, and Honest Scientific Boundaries for This Chapter

### 1. Code and Formalization Anchor Cross-Reference Table

| Q1 experiment line | Core Rust module (Zone B) | Corresponding Lean 4 module and locked theorem | Centralized audit lock (`numerical_audit_locks.rs`) |
| :--- | :--- | :--- | :--- |
| **`C-3` / `B-1` / `A-6`** | `c3_dwave.rs`, `cw1_zeeman_wavepacket.rs` | `GroupRepresentations.lean` ($O/I$ group irreducible representations, forbidding $2p$–$1f$ mixing) | `audit_c3_dwave_fwave_and_poisson`<br>`audit_w1_zeeman_wavepacket_and_antiflow` |
| **`M-1` / `A-8` / `S-1` / `B-7`** | `cm1_monopole.rs`, `cs1_resonance_lightcone.rs`, `cw1_zeeman_wavepacket.rs` | `GroupRepresentations.lean` ($2I$ 6-dimensional), `MonopoleGauge.lean` (magnetic-flux gauge lock) | `audit_m1_monopole_string_and_sixfold`<br>`audit_s1_lightcone_reversal_and_isotropy` |
| **`A-5` / `A-7`** | `cw2_jackiw_rebbi.rs`, `cw2_gauge_higgs.rs` | `ChiralHalving.lean` (chiral block algebra) | `audit_w2_meissner_su2_callias_and_portal` |
| **`B-5` / `v0.7` hard wall 1 & hard wall 2** | `cw3_double_wall.rs`, `cw6_double_wall_{regge,cavity}.rs`, `cw6_chiral_quench{,_ops}.rs` | `ReggeGeometry.lean` (`two_wall_characteristic_identities`) | `audit_w3_double_wall_modular_virial_and_stochastic`<br>`audit_v07_w3_double_wall_csaki_and_chiral_quench` |

### 2. Honest Scientific Boundaries (What Q1 Can Prove vs. What It Cannot Claim)
1. **Complex-conjugate time reversal (`B-7`) does not produce antigravity**: $\psi \to \psi^*$ strictly leaves the static density and gravitational potential unchanged (`max|ΔΦ| < 1e-13`); what it flips is the phase velocity and probability current (time reversal); it has nothing to do with antigravity.
2. **The double-wall single-point portal (`A-7`) is not the black-hole Page curve**: it cleanly demonstrates global unitarity, one-sided current loss, and the gauge selection rule of the single-point portal ($B^3 \vee B^3$), but finite-dimensional linear systems exhibit Poincaré recurrence over long times, and it does not resolve the Page curve of a dynamically evaporating black hole.
3. **The $16V$ chiral quench (`v0.7` hard wall 2) is a microscopic-principle verification, not $\eta_B = 6.1\times 10^{-10}$**: in pure FP64 it verifies the three Sakharov ingredients in the double-wall topological zero-mode quench (CP-odd symmetry, nonequilibrium freeze-out, and bulk continuum leakage `6.38%`), but it does not incorporate the Standard Model electroweak sphaleron rate, bubble-wall velocity, or many-body quantum transport equations (the further thermal phase-transition tests of this part are taken up in Chapter 9, Q3 $\to$ Q2).

---

## 5.7 Self-Check After Reading This Chapter

1. **Why must `C-3b` (`B-1`) move the nucleus away from the origin to truly prove that $D_6$ beats $\mathbb{Z}^3$?** — Because the origin has exact $I_h$ point symmetry; only when the ten-thousand-vertex bulk with 16 random off-origin phason shifts still yields $O(a^4)$ ($\gamma \approx 4.20$) and clearly outperforms $\mathbb{Z}^3$ by $22.9\sigma$ is the bulk rotational-fidelity advantage established.
2. **Why must `A-5` put the Wilson doubler-removal term into the fifth orthogonal channel $\Sigma$ of the $8V$ space?** — Leaving it in the original $4V$ mass channel would cancel against the negative Yukawa mass and trigger Aoki gap collapse; once moved to the anticommuting $\Sigma$ channel, the trivial-vacuum gap becomes a positive-definite sum of squares, fully preserving the gap and producing a $99.95\%$ pure-singlet topological zero mode.
3. **Why does connecting two bare inter-wall points on the double quasicrystal break the monopole gauge invariance?** — Because the two points form an inter-wall closed loop that bypasses the one-sided $U(1)$ gauge transformation and exposes the Dirac string; only the single-point wedge-sum portal $B^3 \vee B^3$ (or gauge-covariant inter-wall links) can strictly preserve internal magnetic-charge quantization.
4. **Why is `v0.7` hard wall 1 called the "discrete Csáki asymmetry law"?** — Because the Q1 ground-state wavefunction escapes to the $R$ wall under a positive shift ($\Delta V > 0$) to screen its own wall's curvature ($\eta \to 0.12$), but under a negative shift ($\Delta V < 0$) it drops back to the bottom of the deeper $L$-wall well ($\eta \to 0.89$); it cannot hide symmetry-breaking negative vacuum energy with a passive ground state alone.

> **Preview of the next chapter (Chapter 6)**: After leaving the linear single-particle world (Q1), which strictly obeys $\sum|\varphi_u|^2 = 1$, in Chapter 6 we climb onto **Q2 semiclassical condensate fields and topological solitons**—and see what magnificent physical wonders occur when countless bosons condense into a macroscopic classical field, hold their own against gravity through nonlinear self-interaction, give photons a Meissner mass, grow a nonsingular $SU(2)$ hedgehog magnetic monopole in a quasicrystal, and even propel $5V$ spin-$2$ gravitational wavepackets!
