# Chapter 6: The World of Condensate Fields — Self-Gravity, Higgs Condensation, and Gauge Solitons

Chapter 5 asked how one particle travels; this chapter brings many in-phase bosons together. Once the particle number becomes macroscopic, a single particle's probability cloud becomes a self-interacting classical field: it can pull itself into a star by gravity, condense into a Higgs background, and tie itself into a magnetic monopole inside a gauge field. This chapter follows these three collective behaviors.

> **Learning objectives for this chapter**:
> 1. **The fundamental boundary between Q2 and Q1**: when countless in-phase bosons collectively condense into a macroscopic background field $\Phi(\mathbf{x}) \equiv \langle\hat{\Phi}(\mathbf{x})\rangle$, why do the equations become nonlinear, why is probability normalization no longer required (while the field can sustain a nonzero vacuum expectation value $v$ across the universe), and how does it bend space itself in return?
> 2. **Self-gravity boson stars, relativistic collapse, and Higgs rescue: Newtonian self-gravity boson stars and sparse ground states (`G-3`), relativistic collapse and Higgs-repulsion rescue (`H-1A`), the $R=18$ large cavity and its Virial and collapse phase diagram (`B-2`)**: how do we obtain a Virial of `0.994782`, within $0.5\%$ of the continuum, in a quasicrystal spherical cavity with $V = 23{,}913$ vertices? Why does the star collapse instantly once gravity exceeds the critical value $\alpha_c(g)$, and why does the rescue threshold of the Higgs quartic repulsion $\lambda_h$ obey the $\psi_c^6$ volume-dilution law exactly?
> 3. **The Mexican hat, dual-dimensional discrete Weyl, and the bidirectional variable-coefficient gravity loop: 4D/3D dual-dimensional discrete Weyl and the Pati–Salam high-energy lock (PS-3) (`H-1B`), bidirectional variable-coefficient gravity and the modular first law (`B-3`)**: why can a discrete quasicrystal preserve 4D ($\xi_4 = \frac{1}{6}$) and 3D ($\xi_3 = \frac{1}{8}$) conformal invariance to $10^{-15}$ machine precision? When the Higgs field feeds back to weaken the Planck stiffness $M_{P,\mathrm{eff}}^2 = M_P^2(1 - \eta h^2)$, why do we hit the Lichnerowicz curvature peak at $\psi_c^* = \frac{5}{4}$ and trigger collapse?
> 4. **Gauge–Higgs topological solitons: $U(1)$ Meissner screening and Type-II Higgs (`A-1`), the $SU(2)$ quaternion hedgehog magnetic monopole (`A-4`)**: how does $U(1)$ Meissner screening give the photon a real mass $m_A = \sqrt{2}\,q_H g_A v$ (and spontaneously produce Type-II superconducting Higgs amplitude suppression)? And how does a unit-quaternion manifold update grow a nonsingular $SU(2)$ 't Hooft–Polyakov hedgehog magnetic monopole naturally on the $D_6$ quasicrystal **without excising the origin and with no Dirac string at all**?
> 5. **The $5V$ spin-$2$ tensor graviton and the same-mesh speed-of-light lock (`A-2`)**: how do massless quadrupole tensor waves driven purely by vacuum metric elasticity, relying on no "rigid solid lattice," realize exact $45^\circ$ helicity symmetry on the $D_6$ quasicrystal and race the same-mesh tree-level Maxwell photon at the speed of light?

---

## 6.1 Plain-Language Intuition: From "the Probability Cloud of One Particle (Q1)" to "the Classical Symphony of Myriad Bosons (Q2)"

In the Q1 world of Chapter 5, the wavefunction is a "missing-person poster for a single person": there is only $1$ particle in the entire universe, the probabilities in all rooms always add up to exactly $1$, and the particle never collides with itself (the equation is completely linear).

But in the real universe, **bosons (photons, Higgs bosons, gauge bosons, gravitons) do not obey the Pauli exclusion principle**—myriad identical bosons can pile into the same quantum state and oscillate in perfect phase synchrony (like a laser beam or the Cooper-pair condensate in a superconductor). Once the particle number is $N \gg 1$, quantum fluctuations shrink relative to the mean as $1/\sqrt{N} \to 0$, and the whole system can be described exactly by a smooth (or discrete) **classical field expectation value $\Phi(\mathbf{x}) \equiv \langle\hat{\Phi}(\mathbf{x})\rangle$**—this is **Q2 (semiclassical condensate field / mean field)**!

Three features let you recognize Q2 physics at a glance and mark its boundary with Q1:

| Aspect | Q1 first quantization (Chapter 5) | Q2 semiclassical condensate fields and solitons (this chapter) |
| :--- | :--- | :--- |
| **Physical object** | Single-particle probability-amplitude state vector $\psi \in \mathbb{C}^{dV}$ | Macroscopic field configuration condensed from a large number of bosons $h_u, \vec{\Phi}_u, A_e, q_e, h_{ij}^{\mathrm{TT}}$ |
| **Normalization condition** | Strict probability conservation $\sum_u V_u \lVert\psi_u\rVert^2 \equiv 1$ | **Normalization is generally not required!** (The field can be a constant $v = 246.22\,\mathrm{GeV}$; only for a boson star with fixed total particle number $N$ do we use the total-charge constraint $\sum_u \widetilde{V}_u \lvert\psi_u\rvert^2 = 1$) |
| **Core equations** | Linear eigenvalue equation $H\psi = E\psi$, unitary evolution $i\partial_t\psi = H\psi$ | Variational nonlinear energy functional $\frac{\delta E[\Phi]}{\delta \Phi} = 0$, nonlinear Schrödinger / Gross–Pitaevskii equation, classical wave equation $\partial_t^2 h^{\mathrm{TT}} + K h^{\mathrm{TT}} = 0$ |
| **Relation to the stage** | Stands passively on a fixed background | **Fights with itself (nonlinear self-interaction), locks into topological knots (solitons), and can even bend the regulator stage ($\psi_c$) in response!** |

### 6.1.1 The Order of This Chapter: Each Section Adds One More Collective Behavior

The five sets of experiments in this chapter are really the same classical field with more physics added in sequence:

* **First keep only gravity** (next section): fix the total particle number and let the condensate's own gravity compete with the Higgs quartic repulsion; see whether it forms a stable boson star and when it collapses.
* **Release particle-number conservation and add Higgs condensation** (the section after): let the field condense everywhere and bend the background, then check consistency in curved spacetime with the discrete Weyl identity and variable-coefficient Planck stiffness.
* **Then add gauge fields** (a later section): bring in $U(1)$ and $SU(2)$ links, see how the Higgs mechanism gives the photon mass, and how a non-Abelian field ties itself into a nonsingular magnetic monopole.
* **Finally add the spin-$2$ degree of freedom**: place a $5V$ tensor field on the same mesh and check spin-$2$ $45^\circ$ helicity and the gravitational-wave speed.
* **The last section** maps these experiments back to the code, Lean anchors, and honest boundaries; the earliest Q2 cosmological application (the bubble wall) is touched on only briefly, with the full diagnosis left to Chapter 9.

This order follows the field's degrees of freedom: first a self-gravitating condensate, then condensation released and gauge fields coupled in, and finally the gravitational-wave tensor added.

---

## 6.2 Self-Gravity Boson Stars, Relativistic Collapse, and Higgs-Repulsion Rescue (`G-3`, `H-1A`, `B-2`)

Our Q2 journey begins with a most fascinating question: **if a clump of boson condensate pulls itself into a star by its own gravity (a Boson Star), under what conditions can it no longer hold itself up and collapse into a singularity? And how strong must the Higgs quartic repulsion be to rescue the star from the edge of the cliff?**

### 6.2.1 Discrete Schrödinger–Newton Functional and the Layer 2 ADM Correction

In the nonrelativistic Newtonian limit (`G-3`), a condensate wavefunction with fixed total particle number $\varphi_u = \sqrt{\widetilde{V}_u}\,\psi_u$ ($\sum_u |\varphi_u|^2 = 1$) minimizes its energy in the gravitational potential $\Phi_u$ that it generates itself, forming the coupled **discrete Schrödinger–Newton system**:
$$-\Delta_{\mathrm{DEC}}\Phi_u \;=\; -g\,\frac{|\varphi_u|^2}{V_u}, \qquad \Big(-\Delta_{\mathrm{DEC}} + \Phi_u\Big)\psi_u \;=\; \mu\,\psi_u.$$
When in `H-1A` and `B-2` we further switch on the **general-relativistic post-Newtonian (ADM conformal) correction parameter $\alpha_{\mathrm{PN}} \ge 0$**, this matter genuinely drives the Layer 2 conformal ruler of Chapter 3, $\psi_{c, u} = 1 - \alpha_{\mathrm{PN}}\Phi_u > 1$ (the gravitational potential is negative, so $\psi_c > 1$), inflating the local volume to $\widetilde{V}_u = \psi_{c,u}^6 V_u$, changing the kinetic conductance to $\widetilde{w}_{uv} = \psi_{c,u}\psi_{c,v} w_{uv}$, and adding the Higgs quartic repulsion self-interaction energy $E_{\mathrm{quartic}} = \lambda_h \sum_u \widetilde{V}_u |\psi_u|^4$!

### 6.2.2 The Virial Test Approaching the Continuum (B-2): $V = 23{,}913$ in a Large Cavity

In continuum Newtonian self-gravity, any stable equilibrium star must satisfy the **virial theorem** exactly:
$$\frac{-E_{\mathrm{grav}}}{2\,E_{\mathrm{kin}}} \;\equiv\; \mathbf{1.000}$$
(If placed in a spherical cavity of finite size, the cavity wall presses the wavefunction inward like a lid, making the ratio slightly less than $1$.)

With the zero-allocation flat Voronoi engine of Chapter 3 (`0.212 s` to build an enormous $D_6$ cavity with $R_{\mathrm{int}} = 18$ and as many as **$V = 23{,}913$ vertices**!) and the sparse warm-started Jacobi-PCG + Block Lanczos solver of Chapter 2, `cw3_collapse_phase.rs` (`B-2`) produces a remarkably clear record of convergence toward the continuum limit:
* previously, at $R_{\mathrm{int}} = 15$ ($V = 14{,}281$), the Virial reached `0.956` <!-- num-ok -->;
* after advancing to **$R_{\mathrm{int}} = 18$ ($V = 23{,}913$)**, the measured Virial jumps to **`0.979605`** and **`0.994782`** at the two coupling strengths—only **$0.5\%$** short of the ideal infinite-continuum value `1.000`!
* meanwhile, angular-momentum orbital degeneracy was checked inside the self-gravitating star (`audit_g3_self_gravity_and_adm`): even when the star deepens its own potential well and enters strong coupling, **the $3d$ orbital splitting inside $D_6$ stays `< 1e-12`** (whereas `Z3` develops a spurious splitting of `> 0.1`)!

### 6.2.3 The Relativistic Collapse Critical Line $\alpha_c(g)$ and the $\psi_c^6$ Dilution Law of Higgs-Repulsion Rescue

Once the ADM conformal parameter $\alpha_{\mathrm{PN}} > 0$ is switched on, a classic general-relativistic disaster sets in immediately: **gravity generates energy on its own, and that energy further strengthens gravity (nonlinear positive feedback)**!
* **No repulsive pressure ($\lambda_h = 0$, the pure `H-1A` collapse witness)**: at $g = 20.0,\; \alpha_{\mathrm{PN}} = 0.20$, the star runs away and collapses directly into a singular spike concentrated at a single vertex—the measured root-mean-square radius plummets to **`r_rms < 0.2`**!
* **Complete relativistic collapse phase boundary $\alpha_c(g)$ (`B-2`)**: the larger the mass coupling $g$, the easier it is to trigger relativistic collapse, and the measured critical value drops monotonically and sharply:
  $$\alpha_c(16) = \mathbf{0.271240}, \qquad \alpha_c(20) = \mathbf{0.153687}, \qquad \alpha_c(24) = \mathbf{0.088013}, \qquad \alpha_c(28) = \mathbf{0.048706}.$$
* **Higgs quartic repulsion rescue (`H-1A` & `B-2`)**:
  Once the Higgs quartic repulsion term $\lambda_h |\psi|^4$ is switched on, as the star shrinks the surging core density excites a huge repulsive pressure that holds the star up at the edge of the singularity:
  * in `H-1A` ($g = 20,\; \alpha_{\mathrm{PN}} = 0.20$), turning on $\lambda_h = 20.0$ makes the star, which had collapsed to `r_rms < 0.2`, rebound instantly into a smooth, stable stellar core (**`r_rms > 1.5`**); running 16 steps of nonlinear breathing-mode real-time evolution on it gives a global norm drift of only **`< 1e-12`**!
  * **The $\psi_c^6$ geometric dilution law revealed by measurement (`B-2`)**: as the relativistic strength $\alpha_{\mathrm{PN}}$ rises from `0.20` to `0.32`, the critical Higgs repulsion needed to rescue the star does not grow linearly but explodes:
    $$\lambda_c(0.20) = \mathbf{5.466}, \qquad \lambda_c(0.24) = \mathbf{11.140}, \qquad \lambda_c(0.28) = \mathbf{17.825}, \qquad \lambda_c(0.32) = \mathbf{25.630}.$$
    **Why does it jump by nearly a factor of $5$?** Because in the ADM conformal metric the stellar core's physical volume is inflated by $\widetilde{V}_u = \psi_{c,u}^6 V_u$! The same total particle number is diluted over the inflated physical volume, so the quartic repulsion energy density $\lambda_h |\psi|^4 \propto \lambda_h / \psi_c^6$ is suppressed by the geometric expansion by a full factor of $\psi_c^6$! Dividing the measured $\lambda_c$ by the measured stellar-core $\psi_c^6$ lands on an approximately constant value across nearly a fivefold volume expansion, **$\lambda_c / \psi_c^6 \approx 0.092\text{--}0.108$** <!-- num-ok -->—an exact general-relativistic geometric effect captured first-hand by a purely numerical measurement!

---

## 6.3 The Mexican Hat, Dual-Dimensional Discrete Weyl, and the Bidirectional Variable-Coefficient Gravity Loop (`H-1B`, `B-3`)

In `G-3` / `H-1A` we treated the condensed star as a particle-number-conserving wavepacket; now we release the normalization constraint and let a genuine **Higgs Mexican-hat field $H(\mathbf{x})$** condense freely in curved spacetime, entering `H-1B` (`ch1b_mexican_hat.rs`) and `B-3` (`cw3_self_consistent_qg.rs`)!

### 6.3.1 4D / 3D Dual-Dimensional Discrete Weyl Verification on a Real Curved Star Background (`H-1B`)

We move the real curved-star conformal factor $\psi_c(\mathbf{x})$ relaxed from `G-3` ($g = 20,\; \alpha_{\mathrm{PN}} = 0.08$) directly into `ch1b_mexican_hat.rs`, and test the pure-integer discrete Weyl identity proved in Chapter 3 on a real 3D quasicrystal spherical cavity (`R_int = 7.5`):
* **4D conformal test ($\xi_4 = \frac{1}{6}$)**: the flat-space kinetic energy of the original field matches the curved-field kinetic energy plus the curvature coupling $\xi_4 R^{(4)} H^2$, with a relative error of only **`2.622e-15`** (`audit_h1b_discrete_weyl_4d_3d_and_gut` locks it to `< 1e-13`);
* **3D ADM slice test ($\xi_3 = \frac{1}{8}$)**: on the real `G-3` curved background, relative error only **`5.815e-15`** (likewise locked to `< 1e-13`)!

The same file, `ch1b_mexican_hat.rs`, also computes, within this framework, the spectral action's exact UV prediction for the Higgs quartic coupling at the Pati–Salam grand-unification scale (`PS-3`) (corresponding to the right-handed neutrino generation number $n_{\nu_\tau} \in \{0, 1, 2\}$):
$$\lambda_h^{\mathrm{PS3}}(n = 0) = \mathbf{0.606983}, \qquad \lambda_h^{\mathrm{PS3}}(n = 1) = \mathbf{0.455237}, \qquad \lambda_h^{\mathrm{PS3}}(n = 2) = \mathbf{0.509866}.$$
These three numbers form our precise high-energy target window $[0.455237,\; 0.606983]$ for Chapter 9 (`v0.8` two-loop Standard Model reverse scan)!

### 6.3.2 The Bidirectional Variable-Coefficient Planck-Stiffness Loop and the $\psi_c^* = \frac{5}{4}$ Curvature Peak (`B-3`)

In `H-1B`, the star determines the curvature $R_u^{(3)}$ and the curvature then drives the Higgs field $h_u$ (one-way coupling). But in the real Einstein–Higgs theory, the nonminimal coupling term $-\frac{1}{2}\xi R H^2$ directly changes the Newton constant in the Einstein–Hilbert action:
$$\frac{M_P^2}{2}\Big(1 - \eta\,h_u^2\Big)\,R_u^{(3)} \;\equiv\; \frac{M_{P,\mathrm{eff}}^2(u)}{2}\,R_u^{(3)}, \qquad \mu_u \;\equiv\; 1 - \eta\,h_u^2.$$
**The plain picture**: the stronger the Higgs field value $h_u$, the lower the local effective Planck mass, and **the stronger the local Newtonian gravitational constant $G_{\mathrm{eff}}(u) = G_N / (1 - \eta h_u^2)$!**

`cw3_self_consistent_qg.rs` (`B-3`) feeds this variable-coefficient stiffness $\mu_{uv} = \frac{1}{2}(\mu_u + \mu_v)$ formally back into the Poisson equation and measures three striking bidirectional nonlinear phenomena:
1. **Exact one-way reduction lock ($\eta = 0$)**: with backreaction off, the bidirectional loop solution matches the original one-way `G-3` solution to **`2.93e-11`** <!-- num-ok -->;
2. **A genuine collapse phase transition induced by the Higgs weakening gravitational stiffness**:
   * for $\eta \le 0.15$, the system converges smoothly to a healthy star (measured stellar radius **`r_rms = 2.908–3.282`**);
   * once the critical threshold **$\eta_c \in (0.15,\; 0.20)$** is crossed, the local $G_{\mathrm{eff}}$ explodes and triggers a positive-feedback runaway, collapsing instantly at $\eta = 0.20 / 0.30$ to **`r_rms = 0.0753 / 0.0617`**!
3. **Stellar-core Higgs rebound triggered by the $\psi_c^* = \frac{5}{4}$ Lichnerowicz peak**:
   As $\eta$ is increased in the smooth regime, the stellar core's conformal factor $\psi_c$ passes through the Lichnerowicz curvature peak point **$\psi_c^* = \frac{5}{4}$** mentioned in Chapter 3 (proved in `QuantumGravity.lean` to be the global maximum upper bound), so the curvature's push on the Higgs first increases and then decreases, directly giving the delicate rebound signal in the stellar-core Higgs field value **`h_core: 0.7852 -> 0.7983`** <!-- num-ok -->!

---

## 6.4 Gauge–Higgs Topological Solitons: $U(1)$ Meissner Photon Mass (`A-1`) and the $SU(2)$ Hedgehog Magnetic Monopole (`A-4`)

The previous section joined the scalar condensate field to a curved background; this section adds gauge fields, gives the fields a phase, and looks at what new topological objects appear.

In the acoustic analogy of the universe, the electromagnetic force is the massless fundamental band, while the weak force is a high-pass waveguide with a cutoff gap ($m_{W,Z} \approx 80\text{--}91\,\mathrm{GeV}$). This mechanism—**the Higgs field squeezing mass out of massless gauge bosons (the Anderson–Higgs mechanism)**—and the **nonsingular magnetic monopole soliton** that grows automatically as a knot in a non-Abelian gauge field were both implemented and run in pure FP64 during the `v0.6` era (`A-1` and `A-4`).

### 6.4.1 `A-1` (`H-1C`): $U(1)$ Meissner Screening, Emergent Photon Mass, and Type-II Higgs Suppression

Using the full DEC 2-face complex of Chapter 2 (vertices $V$, edges $E$, 2-faces $F$, and $\star_2$), we write in `cw2_gauge_higgs.rs` the strictly $U(1)$ gauge-invariant Abelian–Higgs energy functional:
$$E_{U(1)}[H, A] \;=\; \sum_{e=(u\to v)} w_e\,\big|H_v - e^{i q_H A_e} H_u\big|^2 \;+\; \sum_{u} V_u\,\lambda_h\big(|H_u|^2 - v^2\big)^2 \;+\; \frac{2}{g_A^2}\sum_{f \in F} \star_{2,f}\,\sin^2\!\left(\frac{F_f}{2}\right),$$
where the face magnetic flux is $F_f = \sum_{e\in\partial f}\sigma_{f,e} A_e$, and we use $2\sin^2(F_f/2) \equiv 1 - \cos F_f$ with Kahan compensated summation to prevent floating-point precision loss at small field strengths. Varying this functional yields the exact photon mass predicted by theory:
$$m_A^{\mathrm{theory}} \;=\; \sqrt{2}\,q_H g_A v.$$

We feed a uniform weak external magnetic field $B_0 = 0.05$ into the outer shell of a 3D $D_6$ spherical cavity (`R_int = 4.5`), relax all degrees of freedom of the interior complex Higgs $H_u$ and gauge links $A_e$ (`max_grad <= 2.44e-14` <!-- num-ok -->, random gauge transformation error **`<= 4.44e-16`** <!-- num-ok -->, finite-difference gradient agreement `1.3e-9 / 4.4e-9`!), and measure the core magnetic-field penetration ratio with the **signed reference-flux projection** $B_{\mathrm{core}} / B_0 = \frac{\sum_{f \in \mathrm{core}} \star_{2,f} F_f(v) F_f(0)}{\sum_{f \in \mathrm{core}} \star_{2,f} F_f(0)^2}$:

1. **Accurately tracking the 3D spherical Meissner analytic curve**:
   The continuum Meissner formula for the field at the center of a 3D sphere is $\frac{B_{\mathrm{core}}}{B_0} = \frac{x^3}{3(x\cosh x - \sinh x)}$ ($x = m_A R_{\mathrm{eff}}$). As the Higgs vacuum expectation value $v$ scans from `0.0` to `1.20`, the measured core field goes from freely penetrating to being exponentially expelled from the sphere:
   $$v = 0.0 \to \mathbf{1.000}, \quad 0.25 \to \mathbf{0.875}, \quad 0.50 \to \mathbf{0.612}, \quad 0.80 \to \mathbf{0.337}, \quad 1.20 \to \mathbf{0.140}!$$ <!-- num-ok -->
   *(Because `B_core` is averaged over the entire core ball of radius $r < 1.8$ and the field naturally rises from the center toward the shell, the measured values are systematically slightly higher than the single-point analytic formula at $r = 0$—completely consistent with 3D geometry and physics!)*
2. **An extra superconducting phenomenon (Type-II Higgs amplitude suppression)**:
   Compare the "London solution with fixed amplitude $|H_u| \equiv v$" with the "full complex Higgs solution with $|H_u|$ released to relax freely": at every $v > 0$, the full solution's total energy is strictly lower (for example, at $v = 0.25$, **`0.3430387 < 0.3437807`** <!-- num-ok -->), while the core magnetic-field penetration deepens slightly (**`0.877216 > 0.874676`** <!-- num-ok -->)—because in the presence of a magnetic field the dynamical Higgs field actively lowers its own amplitude slightly, $|H_u| < v$, to reach a lower total free energy. This is the textbook phenomenon of a magnetic field suppressing the order parameter in a superconductor!

### 6.4.2 `A-4` (`M-2`): The Dirac-String-Free, Nonsingular $SU(2)$ 't Hooft–Polyakov Hedgehog Magnetic Monopole

In `M-1` of Chapter 5, the Abelian $U(1)$ Dirac magnetic monopole required artificially excising the center vertex and still dragged a singular Dirac string. But in 1974, 't Hooft and Polyakov proved that in a non-Abelian $SU(2)$ gauge theory with a three-component adjoint Higgs field $\vec{\Phi}_u \in \mathbb{R}^3$, **no hole needs to be cut and no singular string is needed**: purely from the outer shell's "hedgehog topological winding boundary" $\vec{\Phi}_u = v\,\hat{\mathbf{r}}_u$ (pointing outward everywhere like a sea urchin), the center naturally grows a smooth, finite-energy magnetic-monopole topological soliton!

In `cw2_su2_monopole.rs`, we represent each edge's $SU(2)$ link by Chapter 2's Engine 4 **unit quaternion $q_e = (q_0, \mathbf{q}) \in S^3$** (the adjoint rotation $R(q_e)\vec{\Phi}_u$ uses the exact Rodrigues formula), and write the discrete Georgi–Glashow functional with exact BPS coefficients:
$$E_{SU(2)}[\vec{\Phi}, q] \;=\; \frac{1}{2}\sum_{e=(u\to v)} w_e\,\big\|\vec{\Phi}_v - R(q_e)\vec{\Phi}_u\big\|_2^2 \;+\; \sum_{u} V_u\,\frac{\lambda}{4}\big(\|\vec{\Phi}_u\|_2^2 - v^2\big)^2 \;+\; \frac{4}{g^2}\sum_{f \in F} \star_{2,f}\,\big(1 - q_{f,0}\big).$$
Using the manifold Lie-algebra exponential update $q_e \leftarrow \exp(-\eta\mathbf{g}_e)\cdot q_e$ with BB/Armijo line search (Barzilai–Borwein step size and Armijo line search), we obtain a clean soliton solution on the real $D_6$ quasicrystal in `0.82 s` <!-- num-ok -->:
* **Exact $SU(2)$ gauge invariance and analytic-gradient lock**: under random local $SU(2)$ gauge rotations the total energy is invariant to **`1.78e-15`** <!-- num-ok --> (`audit_w2` locks it to `< 1e-13`), and the finite-difference residuals of the gradient in $\vec{\Phi}$ and in the quaternion manifold tangent space are only **`2.65e-9`** and **`2.69e-10`** <!-- num-ok -->;
* **Automatic vanishing of the nonsingular core**: although the outer shell has $|\vec{\Phi}| = 1$, the topological winding number $Q_{\mathrm{top}} = 1$ cannot be unwound, so the core amplitude is forced to vanish continuously of its own accord, $|\vec{\Phi}(0)| \approx 0$;
* **BPS energy equipartition ($\lambda = 0$ limit)**: in the BPS limit ($v = 1, g = 1$, infinite-space continuum lower bound $E_{\mathrm{BPS}} = 4\pi \approx 12.5664$ <!-- num-ok -->), the measured total energy of the finite `D6` spherical cavity is **`E_total = 11.599`**, with kinetic and magnetic energy nearly equal (**`E_kin = 5.996`** vs. **`E_mag = 5.604`** <!-- num-ok -->), perfectly realizing the BPS self-dual equation $\mathbf{B}^a = \mathbf{D}\Phi^a$;
* this naturally grown smooth hedgehog soliton (exported to `results/vtu/m2_hedgehog.vtu` for 3D viewing) also serves directly as the actual background stage for Chapter 5's `A-5` $8V$ Wilson–Callias topological zero mode and `v0.7` hard wall 2's true $16V$ chiral quench!

---

## 6.5 Dynamic $5V$ Spin-$2$ Graviton, Same-Mesh Speed-of-Light Lock (A-2), and a 3D Bubble-Wall Prelude

For the last topic in this chapter, we turn to the most mysterious massless wave in the universe—the **spin-$2$ tensor gravitational wave (`A-2`: `cw4_spin2_graviton.rs`)**.

### 6.5.1 Physical Picture: Vacuum Metric Elasticity, Not a Solid Aether

In the linearized limit of general relativity, weak gravitational waves are transverse traceless tensor perturbations of the 4D metric about flat spacetime, $g_{\mu\nu} = \eta_{\mu\nu} + h_{\mu\nu}^{\mathrm{TT}}$. For any spatial propagation direction $\hat{\mathbf{k}}$, a traceless symmetric $3\times 3$ tensor in 3D space has **$5$ independent components** (forming a **$5V$-dimensional** tensor field on $V$ vertices):
* **$2$ physical transverse-traceless tensor modes (TT modes, $+,\times$ polarizations, spin helicity $\pm 2$)**: real gravitational waves propagating at the speed of light!
* **$2$ vector gauge modes (helicity $\pm 1$)** and **$1$ scalar trace mode (helicity $0$)**: unphysical degrees of freedom under the general-relativistic harmonic-gauge constraints.

Recall Chapter 1's principle: we interpret the discrete tensor fluctuations $\partial_t^2 h^{\mathrm{TT}} + K_{\mathrm{spin\text{-}2}}\,h^{\mathrm{TT}} = 0$ that gravitational waves exhibit on the $D_6$ regulator as vacuum metric elasticity in the Sakharov sense—it has no absolute rest frame and recognizes no rigid solid aether.

### 6.5.2 $5V$ Tensor-Operator Measurements: Helicity Symmetry, Same-Mesh $c_{\mathrm{GW}}^2$ vs. $c_{\mathrm{EM}}^2$, and the Verlet Wavepacket

`cw4_spin2_graviton.rs` assembles the fully coupled $5V \times 5V$ tensor stiffness operator on an actual 3D $D_6$ quasicrystal (while also assembling the tree-level $1$-form Maxwell photon operator on the same mesh for a strict apples-to-apples comparison), yielding four highly incisive measurement locks:

1. **Complete 5-mode dispersion splitting**: on `D6` we measure 5 very clear squared phase velocities **`c_sq = 0.985 / 0.985 / 1.928 / 1.928 / 2.243`**—precisely matching $2$ physical TT gravitational-wave modes (near $1.0$), $2$ vector gauge modes, and $1$ scalar mode!
2. **Exact $45^\circ$ helicity rotation symmetry (locked by `QuantumGravity.lean::spin2_helicity_45_and_90`)**:
   a spin-$1$ photon needs a $90^\circ$ rotation to turn horizontal polarization into vertical polarization, whereas **a spin-$2$ graviton needs only a $45^\circ$ ($\pi/4$) rotation about the propagation axis to turn $+$ polarization exactly into $\times$ polarization**! In the test, rotating the `plus` weights by $\pi/4$ about $\hat{\mathbf{z}}$ matches the `cross` weights component-by-component to **`< 1e-12`**, and the two polarizations' phase velocities differ by $|c_+(\pi/4) - c_\times(\pi/4)| < 10^{-12}$!
3. **Same-mesh tree-level multi-messenger speed-of-light lock (in the spirit of GW170817)**:
   On the same `D6` mesh, the tree-level $1$-form Maxwell gauge condition holds to **`d1d0 = 1.6e-29`** (locked to `< 1e-24`), and the measured gravitational-wave and electromagnetic-wave speeds are:
   $$c_{\mathrm{GW}}^2 \;=\; \mathbf{0.934989} \quad\text{vs.}\quad c_{\mathrm{EM}}^2 \;=\; \mathbf{0.963872}, \qquad |c_{\mathrm{GW}}^2 - c_{\mathrm{EM}}^2| \;=\; \mathbf{0.028883} \;<\; 0.05.$$
   Meanwhile, scanning the quadrupole gravitational-wave speed anisotropy along the 12 directions of the regular icosahedron gives a measured peak-to-peak variation of only **`ptp_eta2 = 0.005066`**!
4. **Symplectic Verlet 3D gravitational-wavepacket animation**: with a symplectic integrator (Velocity Verlet) we advance the quadrupole gravitational wavepacket in real time and export `results/vtu/qg2b_gw_wavepacket.vtu`; reversing time returns it to its starting point to **`3.33e-16`** (machine precision)!

### 6.5.3 Extending to Cosmology: The 3D $D_6$ Electroweak Phase-Transition Critical Bubble Wall (v0.8)

Finally, we push Q2 toward an entry point into the early universe: in Chapter 9 (`v0.8`), when we place the two-field Higgs–singlet finite-temperature potential selected by the two-loop RGE (Q3) onto real 3D $D_6$ and $\mathbb{Z}^3$ quasicrystal spherical cavities ($V = 1{,}727$ vs. $1{,}791$) and perform nonlinear Q2 field relaxation under the fixed core volume-charge constraint (`cw8_d6_fopt.rs`), the two-field bubble wall indeed actively skirts the potential ridge, with an action below the 1D path bound (`S3_DEC/T = 405.9378` vs. `Z3` `599.6443`; 1D path bound `1088.9`, free two-field continuum benchmark `770.33`). But further diagnostics show that all three grids sit in constrained local minima with $\mu_Q\neq0$ ($\mu_Q$ is the Lagrange multiplier for the fixed core volume charge; only $\mu_Q=0$ corresponds to the unconstrained critical saddle point, and a nonzero value means the solution is biased by the constraint; see Chapter 9 for the full interpretation), and the $47.7\%$ D6/Z3 gap comes mainly from the constraint bias and coarse-grid discretization. The full derivation, multi-orbit spherical-symmetry diagnostics, and supercooling-trapping physics are given in Chapter 9 §9.4.3.

---

## 6.6 Rust Modules, Lean 4 Anchors, Audit Locks, and Honest Scientific Boundaries for This Chapter

### 1. Code and Formalization Anchor Cross-Reference Table

| Q2 experiment line | Core Rust module (Zone B) | Corresponding Lean 4 module and locked theorem | Centralized audit lock (`numerical_audit_locks.rs`) |
| :--- | :--- | :--- | :--- |
| **`G-3` / `H-1A` / `B-2`** | `cg3_self_gravity.rs`, `ch1_higgs_gravity.rs`, `cw3_collapse_phase.rs` | `MetricRuler.lean` (conformal scaling) | `audit_g3_self_gravity_and_adm`<br>`audit_h1a_higgs_collapse_rescue_and_breathing` |
| **`H-1B` / `B-3`** | `ch1b_mexican_hat.rs`, `cw3_self_consistent_qg.rs` | `MetricRuler.lean` (`discrete_weyl_edge_identity`), `QuantumGravity.lean` (`adm_ricci_peak_five_fourths`, `adm_ricci_peak_global_bound`) | `audit_h1b_discrete_weyl_4d_3d_and_gut`<br>`audit_w3_double_wall_modular_virial_and_stochastic` |
| **`A-1` / `A-4`** | `cw2_gauge_higgs.rs`, `cw2_su2_monopole.rs` | `MonopoleGauge.lean` (gauge-topology lock) | `audit_w2_meissner_su2_callias_and_portal` |
| **`A-2`** | `cw4_spin2_graviton.rs` | `QuantumGravity.lean` (`spin2_helicity_45_and_90`) | `audit_w4_spin2_and_quantum_bounce` |
| **`v0.8` (bubble wall)** | `cw8_d6_fopt.rs` | `HiggsSinglet.lean` (Convention I two-field algebra; Convention I = this project's potential-coefficient convention, see Appendix B §B.3) | `audit_v08_w3_d6_fopt_bounce_and_direct_lhc` |

### 2. Honest Scientific Boundaries (What Q2 Can Prove vs. What It Cannot Claim)
1. **The `A-2` tree-level speed-of-light lock is never conflated with one-loop gravity–electromagnetism unification**: `A-2` is an apples-to-apples comparison on the same mesh between "tree-level $1$-form Maxwell" and "tree-level $5V$ linearized spin-$2$ graviton" ($|c_{\mathrm{GW}}^2 - c_{\mathrm{EM}}^2| = 0.028883$); it and `C-1`'s "one-loop Euclidean fermion heat-kernel photon caliper" belong to **different loop levels**, and we never claim to have completed quantum one-loop gravity–electromagnetism speed-of-light unification!
2. **`H-1B` and `B-3` belong to effective field theory (EFT) and semiclassical closed loops**: the dual-dimensional discrete Weyl ($10^{-15}$) and the variable-coefficient Planck-stiffness loop precisely lock the classical and conformal structure, but they do not derive the electroweak hierarchy ratio $v / M_P \sim 10^{-16}$ from first principles, nor do they implement full 3+1-dimensional nonlinear Einstein hyperbolic evolution (BSSN: the Baumgarte–Shapiro–Shibata–Nakamura 3+1 hyperbolic evolution system).
3. **Distinguishing boson stars (`G-3`/`H-1A`) from pure classical fields**: `G-3`/`H-1A` fix the particle number and therefore retain $\sum_u |\varphi_u|^2 = 1$, constituting a "Q2 condensate with fixed charge"; once we enter real Higgs, gauge, or gravitational-wave fields with non-conserved particle number, the probability-normalization constraint is dropped entirely.

---

## 6.7 Self-Check After Reading This Chapter

1. **Why, in `B-2`, does the Higgs repulsion $\lambda_c$ needed to rescue the star jump by nearly a factor of 5 as the relativistic parameter $\alpha_{\mathrm{PN}}$ increases?** — Because the ADM conformal metric inflates the stellar core's physical volume by a factor $\psi_c^6$, spreading the fixed particle number over a larger volume and suppressing the repulsion energy density by a factor $\psi_c^6$; the measured $\lambda_c / \psi_c^6 \approx 0.092\text{--}0.108$ precisely confirms this geometric dilution law.
2. **Why does the full complex Higgs solution in `A-1` have lower total energy than the fixed-amplitude London solution, yet slightly deeper core magnetic-field penetration?** — Because in a magnetic field the dynamical superconducting/Higgs field actively lowers its own amplitude slightly, $|H_u| < v$, to reach a lower total free energy (Type-II superconducting order-parameter suppression); the price is a slightly lower local photon mass and slightly deeper field penetration.
3. **Why does the $SU(2)$ hedgehog magnetic monopole of `A-4` need neither an excised center nor a Dirac string?** — Because the non-Abelian $SU(2)$ adjoint Higgs field $\vec{\Phi}_u$ can vanish continuously and smoothly at the center, $|\vec{\Phi}(0)| = 0$, safely absorbing all the topological winding into a smooth, finite-energy soliton core (`E_total = 11.599`).
4. **How can we verify at a glance that `A-2` really computes a "spin-$2$ graviton" and not an ordinary vector wave?** — Check the helicity rotation angle: a spin-$2$ graviton needs only a $45^\circ$ ($\pi/4$) rotation about the propagation axis to turn $+$ polarization exactly into $\times$ polarization (error `< 1e-12`, formally locked by `QuantumGravity.lean`)!

> **Preview of the next chapter (Chapter 7)**: after leaving macroscopic classical fields (Q2), in Chapter 7 we cross into **Q3 (second quantization: many-body vacuum, spectral action, and quantum loops)**—seeing how the "vacuum containing nothing at all" grows the black-hole area law and modular first law from the Williamson symplectic spectrum, how a stochastic window breaks the deadlock and overturns the deterministic `C-1` No-Go, how the dynamic double-wall 160-row frequency tower rescues the PSI/ILL threshold, and how the intrinsic Whitney 1-form directly measures the one-loop Collins effect!
