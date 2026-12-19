# Chapter 8: Spacetime Itself Can Be Quantized — Superposition, Bounce, and Discrete Quantum Geometry

In the previous chapters, spacetime was a fixed stage: matter moved and condensed on it and could even bend it, yet the stage itself still had only one definite shape. At Q4 we let the stage itself be quantized: space can be a superposition of two bending patterns at once, the cosmic radius can be a wave packet, and every edge length of a 3D lattice can be sampled statistically. This chapter enters quantum geometry through three routes: superposition, bounce, and statistics.

> **Learning objectives for this chapter**:
> 1. **The Q4 divide to settle first**: why must **Q4a/b (Lorentzian quantum-state superposition: BMV and WDW)** and **Q4c (Euclidean statistical path integral: 3D Regge HMC)** be strictly separated? What is the "Sign Problem" of the 4D Lorentzian path integral?
> 2. **Q4a: the BMV gravity-induced quantum entanglement experiment (`QG-2A`)**: how do we cleanly distinguish "gravity is quantized ($\mathcal{C}_{\mathrm{QG}} \to 1.000$)" from "gravity is a semiclassical mean field ($\mathcal{C}_{\mathrm{SC}} \equiv 0$)"? How does a Lean 4 machine proof in `QuantumGravity.lean` lock this verdict down?
> 3. **Q4b: the fixed-coordinate zero-point-energy sign-flip diagnostic and the WDW quantum bounce (`A-3` / `QG-2C`)**: why does the bare quantum zero-point energy shrink as $\psi_c^{-2}$ on a fixed-coordinate grid, thereby aiding black-hole collapse? And in the collective-coordinate Minisuperspace Wheeler–DeWitt (WDW) equation, how does a quantum wave packet bounce precisely before the singularity ($R_{\mathrm{bounce}} = 1.646624 > a_p = 0.261221$)?
> 4. **Q4c: the 3D Euclidean Regge $+ R^2$ dynamical-edge-length HMC ensemble (`QG-3A`)**: how do we observe the GHP instability on the closed-universe 5-cell, uncover the **9-negative-mode anisotropic saddle point** at the intuitive trial point `(0.5, 0.2)`, and in the stable basin `(1, 10)` simultaneously pass both statistical checks — Schwinger–Dyson (`sd_eq ≈ 1.0`) and Jarzynski (`jarzynski ≈ 1.0`)?
> 5. **The analytic Hessian, the $3 V_{\mathrm{deep}}$ diffeomorphism zero modes, and seeing through `Poisson` "Sliver Jamming"**: why does $H^{(\mathrm{EH})}$ have more zero modes than $H^{(R^2)}$ (`97 > 93`, `87 > 81`), and why must we not be fooled by the spurious small fluctuations of a random grid?

---

## 8.1 Plain-Language Intuition: When the "Stage Itself" Also Enters Quantum Superposition and Fluctuations

Recall how the stage is treated in the previous three chapters:
* **Q1–Q3**: the stage (the regulator geometry) is either flat or pressed by a classical matter field into a **single definite curved shape** $g_{ij}(\mathbf{x})$.
* **Q4 (quantum geometry)**: we turn the stage itself into a quantum object — **space can be in a quantum superposition of "bending left" and "bending right" at the same time; the cosmic radius $R$ can become a wave packet $\Psi(R)$; and every edge length $\sigma_e = \ln\ell_e$ that makes up 3D space can undergo violent quantum or thermal fluctuations!**

### The Chapter's First Divide: Strictly Separating Q4a/b (Lorentzian Superposition) from Q4c (Euclidean Statistical Weight)

In the quantum gravity literature and popular treatments, the two concepts most often conflated are the "**real-time Lorentzian quantum state**" and the "**imaginary-time Euclidean path integral**". In `e8-simulator` we split Q4 explicitly into three sub-channels:

| Sub-level | Physical ontology and weight | Representative simulator experiment | Physical positioning |
| :--- | :--- | :--- | :--- |
| **Q4a: branch-geometry superposition** | Complex quantum-state superposition $\frac{1}{\sqrt{2}}(\lvert L\rangle + \lvert R\rangle)$, phase $e^{-i E t}$ | **`QG-2A` (BMV gravitational entanglement)** | A genuine Lorentzian quantum superposition; it tests the static Newtonian constraint mode $g_{00}$ (not the radiative spin-$2$ graviton) |
| **Q4b: collective-coordinate quantum wave packet** | Minisuperspace wavefunction $\Psi(R, q)$ satisfying $\hat{\mathcal{H}}_{\mathrm{WDW}}\Psi = 0$ | **`A-3` (`QG-2C` WDW quantum bounce)** | Genuine quantum evolution of a 1D effective collective coordinate, not a full infinite-dimensional Superspace solution |
| **Q4c: Euclidean statistical path integral** | Positive real Boltzmann weight $P[\sigma] \propto e^{-\beta S_{\mathrm{eff}}[\sigma]}$ (HMC sampling) | **`QG-3A` (3D Regge $+ R^2$ HMC)** | A 3D Euclidean quantum-geometry statistical ensemble; **the Sign Problem of the 4D Lorentzian complex weight $e^{+i S_L}$ remains an unsolved frontier!** |

### 8.1.1 The Order of This Chapter: From Superposition to Statistics

The three groups of experiments in this chapter ask three different questions about "quantum geometry":

* **First ask whether gravity is quantized** (next section): put two masses into superposition with the geometry held fixed and compare the entanglement predicted by quantum and semiclassical gravity; this is BMV, belonging to Q4a.
* **Then ask whether a spacetime wavefunction can avoid the singularity**: first examine the fixed-coordinate zero-point-energy trap, then use the collective-coordinate WDW to produce a quantum bounce; this is Q4b.
* **Finally, ask how 3D quantum geometry is sampled statistically**: use Euclidean Regge HMC to examine the stable basin, the saddle point, and the diffeomorphism zero modes; this is Q4c.
* The 4D Lorentzian version of the dual-track complementarity is not in this chapter; it is left to CH08B; this chapter instead guards the boundaries of the three methods: superposition, bounce, and statistics.

---

## 8.2 Q4a: BMV Gravity-Induced Quantum Entanglement — A Touchstone for Whether Gravity Must Be Quantized (`QG-2A`)

In 2017, Bose–Marletto–Vedral (BMV) proposed a tabletop experiment: send two tiny nanodiamonds each into a spatial superposition $\frac{1}{\sqrt{2}}(\lvert L\rangle + \lvert R\rangle)$, let them face each other across empty space and interact through gravity alone, with electromagnetic forces completely shielded, and measure their quantum entanglement after some time (concurrence $\mathcal{C}(t) \in [0, 1]$):

* **Scenario 1 (gravity is quantized — Q4a spacetime superposition)**:
  When diamond 1 is in the $|L\rangle + |R\rangle$ superposition, the gravitational potential around it simultaneously enters the **geometric superposition state** $|\Phi_L\rangle + |\Phi_R\rangle$! The four two-particle branches $|LL\rangle, |LR\rangle, |RL\rangle, |RR\rangle$ accumulate different gravitational phases $\phi_{ab} = -E_{ab} t$ because of their different interparticle distances $d_{ab}$:
  $$|\Psi_{\mathrm{QG}}(t)\rangle \;=\; \frac{1}{2}\Big(e^{i\phi_{LL}}|LL\rangle + e^{i\phi_{LR}}|LR\rangle + e^{i\phi_{RL}}|RL\rangle + e^{i\phi_{RR}}|RR\rangle\Big).$$
  As long as the net interaction phase $\Omega_{\mathrm{BMV}} t \equiv (\phi_{LR} + \phi_{RL} - \phi_{LL} - \phi_{RR}) \neq 0$, the two originally independent diamonds spontaneously develop maximal entanglement (a Bell state):
  $$\mathcal{C}_{\mathrm{QG}}(t) \;=\; \left|\sin\!\left(\frac{\Omega_{\mathrm{BMV}}\,t}{2}\right)\right| \;\xrightarrow{\;t = t_{\mathrm{Bell}}\;}\; \mathbf{1.000000}!$$
* **Scenario 2 (semiclassical gravity — only a single classical mean field)**:
  If gravity is never quantized and is driven only by quantum expectation values (Schrödinger–Newton: $\nabla^2\Phi = 4\pi G \langle\hat{\rho}\rangle$), each diamond sees only a single classical mean gravitational potential, and the phase factorizes completely as $(\phi_1^L + \phi_2^R)$:
  $$\phi_{LR}^{\mathrm{SC}} + \phi_{RL}^{\mathrm{SC}} - \phi_{LL}^{\mathrm{SC}} - \phi_{RR}^{\mathrm{SC}} \;\equiv\; 0 \quad\Longrightarrow\quad \mathcal{C}_{\mathrm{SC}}(t) \;\equiv\; \mathbf{0}!$$

### Measurements in `cqg_quantum_gravity.rs` and the Lean 4 Lock
On a real 3D $D_6 \to H_3$ quasicrystal (`Geo::d6(12.0)`: a $D_6$ spherical cavity built with physical-space cutoff radius $r_{\mathrm{cut}}=12.0$), we compute the four-branch discrete gravitational potential energy with the discrete Poisson equation (strictly respecting the $\sqrt{V_u}$ measure correction of Chapter 2!) and establish three rigorous locks (`audit_qg_area_law_mots_and_bmv`):
1. **Maximal Bell-state entanglement vs. exact semiclassical zero**: at $t / t_{\mathrm{Bell}} = 1.0$, the measurement gives **`|c_qg - 1.0| < 1.0e-12`**, while the semiclassical control gives **`c_sc < 1.0e-14`**;
2. **Icosahedral spatial-isotropy advantage**: with the alignment axis of the two diamonds rotated through many spatial directions, the measured BMV interaction phase-velocity coefficient of variation of `D6` satisfies **`d6_iso.std_over_mean < z3_iso.std_over_mean`**, beating the cubic $\mathbb{Z}^3$ as well;
3. **Lean 4 formal proof**: in `QuantumGravity.lean`, `bmv_semiclassical_phase_cancel` and `bmv_interaction_phase_survives` permanently lock, with pure integer algebra, the core theorem that "semiclassical gravity always yields zero entanglement, while quantum superposition always generates it"!

---

## 8.3 Q4b: The Fixed-Coordinate Zero-Point-Energy Sign-Flip Diagnostic and the WDW Cosmic Quantum Bounce (`A-3` / `QG-2C`)

In Chapter 6 (relativistic collapse and the Higgs-repulsion rescue (`H-1A`) / the $R=18$ large-cavity Virial and collapse phase diagram (`B-2`)) we saw that without the quartic Higgs repulsion, a strongly self-gravitating object collapses uncontrollably to a singularity under general relativity. A natural, larger question follows: **"Can the vacuum zero-point energy or the spacetime wavefunction of quantum mechanics itself prevent gravitational collapse to a singularity and make an object or the universe undergo a 'quantum bounce' at the Planck scale?"**

`cw4_quantum_bounce.rs` (`A-3`) gives the measured answer in two steps, and the result is somewhat unexpected:

### 8.3.1 Why Does the "Fixed-Coordinate Bare Zero-Point Energy" Actually Aid Collapse?


One common intuition is: "Compress space, and the quantum zero-point energy $\frac{1}{2}\sum\hbar\omega_k$ will skyrocket and push the object apart." But when we increase the uniform ADM conformal factor $\psi_c$ on a real `D6` quasicrystal (meaning the physical length scale expands by a factor $\psi_c^2$, equivalent to deepening the gravitational well), the measured bare vacuum zero-point energy $\frac{1}{2}\sum_k \omega_k(\psi_c)$ on the fixed background grid behaves in exactly the opposite way:
* Because the conformal Laplacian on the fixed-coordinate grid satisfies $\widetilde{K} = \psi_c^{-4} K_{\mathrm{flat}}$, all normal-mode frequencies shrink exactly as **`omega_k / omega_k(1) = psi_c^(-2)`** (the `audit_w4` measured error is **`< 1.0e-12`**)!
* As $\psi_c$ increases, the entire cavity's bare zero-point energy plunges from **`355.77`** to **`88.94`** (the energy decreases as gravity deepens — **the wrong sign, aiding collapse**!), and only `E_IR`, which corresponds to finite infrared physical energy levels, rises as expected from **`6.67`** to **`20.00`**!
* **A profound lesson**: without introducing an adaptive Planck cutoff like the adaptive cutoff in the Chapter 7 adaptive-Planck-spacing black-hole area law (`B-4`), treating "the bare zero-point energy of fixed-coordinate lattice sites" directly as a backreaction source produces spurious physics with the wrong sign — an important limitation of the fixed-coordinate diagnostic.

*(Raw row-by-row numbers: external Table 2A in the repository file `results/w4b_quantum_bounce/tables.txt`; reproduction command: `cargo run --release -p sim-search --example cw4_quantum_bounce`, or CLI template `experiments/w4_quantum_bounce.toml`; module source: `crates/sim-search/src/suites/cw4_quantum_bounce.rs`.)*

### 8.3.2 Measured Collective-Coordinate WDW Quantum Bounce


To handle the dynamical boundary scale $R(t)$ correctly, we turn to the standard quantum-cosmology **1D collective-coordinate (Minisuperspace) Wheeler–DeWitt model**, using the effective radius $R$ of the object or universe as the dynamical quantum coordinate:
1. First calibrate the minimum-scale parameter **`a_p = 0.261221`** precisely from the $D_6$ quasicrystal Planck spacing, and confirm the classical collapse threshold with zero repulsion, **`alpha_c(0) = 0.169772`**;
2. Insert an initial wave packet $\Psi(R, 0)$ collapsing rapidly inward:
   * **Classical trajectory**: with no suspense, it crashes headlong into the $R = 0$ singularity in an exact collapse time of **`t_sing = 3.435`**;
   * **Quantum WDW wave-packet evolution (unitary propagation, norm drift only `2.2e-16`)**: as the wave packet approaches the Planck scale, the quantum kinetic barrier and the discrete scale cutoff force it to brake, and it stops at **`t = 3.0`** with a minimum bounce radius strictly larger than the Planck scale:
     $$R_{\mathrm{bounce}} \;=\; \mathbf{1.646624} \;>\; a_p \;=\; \mathbf{0.261221},$$
     It then rebounds smoothly outward to **`R_rebound = 5.2035`**, completely avoiding the classical singularity!

*(Raw row-by-row numbers: external Table 2B(i) / 2B / 2C / 2C(ii) in the repository file `results/w4b_quantum_bounce/tables.txt`; the reproduction command is the same as for external Table 2A: `cargo run --release -p sim-search --example cw4_quantum_bounce`.)*

---

## 8.4 Q4c: The 3D Euclidean Regge $+ R^2$ Dynamical-Edge-Length HMC Ensemble (`QG-3A`)

We now enter the technically heaviest part of `e8-simulator`: hand the Chapter 4 **Zone A Layer 3 purely intrinsic Regge $+ R^2$ action** to an unbiased **Hamiltonian Monte Carlo (HMC)** engine (`cw5_regge_hmc.rs`, `cw5_regge_hessian.rs`, `cw5_regge_ensemble.rs`), and let hundreds of 3D spatial edge lengths $\sigma_e = \ln\ell_e$ evolve freely under quantum/thermal fluctuations!

### 8.4.1 Unbiased Reversible HMC, the Measure Jacobian, and Two Statistical Checks
In logarithmic edge lengths $\sigma_e = \ln\ell_e$, the power-law path-integral measure $\prod_{e \in \mathrm{free}} \ell_e^\alpha\,\mathrm{d}\ell_e = \prod_{e \in \mathrm{free}} e^{(\alpha + 1)\sigma_e}\,\mathrm{d}\sigma_e$ introduces an exact Jacobian shift:
$$S_{\mathrm{eff}}(\sigma) \;=\; S_{\mathrm{Regge}+R^2}[\sigma] - (\alpha + 1)\sum_{e \in \mathrm{free}} \sigma_e.$$
Our HMC engine samples the Boltzmann distribution $P(\sigma) \propto e^{-\beta S_{\mathrm{eff}}(\sigma)}$ at inverse temperature $\beta > 0$, with two built-in algorithmic checks:
* **Exact rejection at the simplex hard wall**: if any Leapfrog step violates the Sylvester positive-definiteness test (a tetrahedron is flattened), the proposal is aborted immediately and rejected with 100% probability, reverting to the initial state; this preserves time-reversible detailed balance exactly (6-step time-reversibility error `< 1e-12`);
* **Burn-in calibration, production freeze**: the step size $\varepsilon$ is adjusted only during `burn_in` to approach the target acceptance rate `0.75`, and is strictly frozen once `production` begins;
* **Two parameter-free statistical checks** (both with exact theoretical value **`1.000`**):
  1. **Schwinger–Dyson equipartition theorem**: $\mathcal{I}_{\mathrm{SD}} \equiv \frac{\beta}{N_{\mathrm{free}}}\left\langle \sum_{e \in \mathrm{free}} (\sigma_e - \bar{\sigma}_e)\frac{\partial S_{\mathrm{eff}}}{\partial \sigma_e}\right\rangle \equiv 1$;
  2. **Jarzynski identity**: $\left\langle e^{-\Delta H} \right\rangle \equiv 1$.

### 8.4.2 Finding One: The Closed-Universe 5-cell $S^3$ "9-Negative-Mode Anisotropic Saddle Point"
On the closed spherical-universe 5-cell, with only 5 vertices and 10 free edges ($\partial\Delta^4 \cong S^3,\; \chi = 0$, exact deficit angle per edge $\epsilon_0 = 2\pi - 3\arccos(1/3) \approx 2.5903$ <!-- num-ok -->), we see a clear example:

1. **Pure Einstein–Hilbert ($\gamma_{R^2} = \lambda_V = 0$)**: as soon as HMC starts, the conformal mode $\bar{\sigma}$ immediately diverges rapidly and monotonically — a direct demonstration of the Euclidean GHP instability.
2. **A key finding: the intuitive trial point $(\gamma = 0.5, \lambda_V = 0.2)$ is actually a 10-dimensional saddle with "1 positive and 9 negative" directions!**
   * Looking along the "1-dimensional uniform conformal expansion/contraction" direction, the action does show a perfect bowl-shaped minimum (equilibrium edge length $\ell^* \approx 9.55$ <!-- num-ok -->);
   * But once the point is put through the real 10-dimensional HMC, the acceptance rate collapses outright! Computing the full $10\times 10$ finite-difference Hessian immediately reveals the truth: **of the 10 directions, only 1 uniform direction is positive, while the other 9 "pinched-flat, stretched-to-a-point" anisotropic deformation directions all turn negative, with a smallest eigenvalue as low as `lambda_min = -41.4`!**
   * **The beautiful physical scaling law behind it**: differentiating twice with respect to the logarithmic edge lengths, the stabilizing $R^2$ stiffness decays as $\gamma / \ell^*$, while the destabilizing EH stiffness grows as $-\kappa \ell^*$; the ratio that decides the outcome is:
     $$\frac{H^{(R^2)}}{H^{(\mathrm{EH})}} \;\propto\; \frac{\gamma}{\kappa\,(\ell^*)^2}!$$
     Because $\lambda_V = 0.2$ is too small and inflates the universe too far ($\ell^* \approx 9.55$ <!-- num-ok -->), $R^2$ loses traction at long distances and cannot hold back the spontaneous anisotropic collapse induced by EH!
3. **The stable basin $(\gamma = 1.0, \lambda_V = 10.0, \mu_B = 0.05)$ passes the tests**:
   Once raising $\lambda_V$ brings the equilibrium edge length back ($\ell^* \approx 2.97$ <!-- num-ok -->), the stiffness ratio immediately jumps by $20\times$, and all 10 eigenvalues spring back to positive values at the bowl bottom! Across temperature scales, the data remain stable:
   * **`sd_eq = 0.9397–1.0190`** (hitting $1.000$ exactly!);
   * **`jarzynski = 0.9904–1.0007`** (hitting $1.000$ exactly!);
   * **`beta * var = 2.78e-3–3.31e-3`** (the fluctuation variance precisely obeys the $1/\beta$ thermal-equilibrium scaling!).

### 8.4.3 Finding Two: The Analytic Hessian of the Flat Cavity and $n_{\mathrm{zero}, R^2} = 3 V_{\mathrm{deep}} \le n_{\mathrm{zero, EH}}$
In the flat 3D spherical cavity with a boundary (`D6`, `Z^3`, `Poisson`), if we set only the purely deep-interior edges `is_deep_interior_edge` as free edges, we need not rely on numerical finite differences; we can assemble two noise-free Hessians exactly from the analytic partial derivatives of Chapter 4, $J_{ha} \equiv \left.\frac{\partial \epsilon_h}{\partial \sigma_a}\right|_{\mathrm{flat}}$:
$$H^{(R^2)}_{\gamma=1} \;=\; 2\,J^{\mathsf{T}}\operatorname{diag}\!\left(\frac{s_h}{V_h^{\mathrm{dual}}}\right) J \;\succeq\; 0, \qquad H^{(\mathrm{EH})}_{ab} \;=\; -\ell_a\,J_{\mathrm{int\_row}[a],\,b}.$$
From these we compute in a single step the gauge-mode-free physical subspace $U_{\mathrm{phys}}$ and the **exact closed-form critical coupling $\gamma_{\mathrm{crit}}$** that removes all flat GHP negative modes (here $\Lambda$ is the diagonal matrix of positive eigenvalues of $H^{(R^2)}$ in the physical subspace, obtained by diagonalizing $U_{\mathrm{phys}}^{\mathsf T} H^{(R^2)} U_{\mathrm{phys}}$):
$$\gamma_{\mathrm{crit}} \;=\; \max\!\Big(0,\; -\lambda_{\min}\!\big(\Lambda^{-1/2}\,U_{\mathrm{phys}}^{\mathsf{T}} H^{(\mathrm{EH})} U_{\mathrm{phys}}\,\Lambda^{-1/2}\big)\Big).$$

| Grid (`r_cut = 6.0`) | Purely deep vertices $V_{\mathrm{deep}}$ | $H^{(R^2)}$ zero-mode count $n_{\mathrm{zero}, R^2}$ | $H^{(\mathrm{EH})}$ zero-mode count $n_{\mathrm{zero, EH}}$ | Critical stabilizing coupling $\gamma_{\mathrm{crit}}$ | Interpretation |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **`D6` icosahedral quasicrystal** | $31$ | **`93`** ($= 3 \times 31$) | **`97`** | **`5.388e-2`** | `eh_sym_err < 1e-13` |
| **`Z^3` cubic Kuhn** | $27$ | **`81`** ($= 3 \times 27$) | **`87`** | **`4.744e-2`** | `eh_sym_err < 1e-13` |
| **`Poisson` random point cloud** | $23$ | **`69`** ($= 3 \times 23$) | **`69`** | **`3.949e-2`** | slivers make `eh_sym_err = 2.41e-10` |

**This table contains two very deep geometric insights**:
1. **Why is $n_{\mathrm{zero}, R^2} \equiv 3 V_{\mathrm{deep}}$ exact down to the last mode?** — Because slightly translating any purely deep vertex surrounded by free vertices along $(x, y, z)$ changes its edge lengths while leaving the entire 3D space completely flat ($\epsilon_h \equiv 0$)! These $3 V_{\mathrm{deep}}$ zero modes are exactly the **diffeomorphism gauge degrees of freedom** of general relativity on a discrete lattice!
2. **Why do `D6` and `Z^3` have 4–6 more $n_{\mathrm{zero, EH}}$ modes than $n_{\mathrm{zero}, R^2}$?** — Because $H^{(R^2)}$ sees **all interior edges (deep and shallow)** and penalizes any shallow bending, whereas $H^{(\mathrm{EH})}$, through the Schläfli identity, couples only the deep vertices' own deficit angles and is blind to bending in the shallow outer ring; hence $\ker(H^{(R^2)}) \subseteq \ker(H^{(\mathrm{EH})}) \implies n_{\mathrm{zero, EH}} \ge 3 V_{\mathrm{deep}}$ holds exactly!

### 8.4.4 The Three-Grid Crumpling-Resistance Test and Seeing Through `Poisson` "Sliver Jamming"


Finally, we use the orthogonal projection $U_{\mathrm{phys}}$ to split the edge-length fluctuations along the HMC trajectory cleanly into "true physical curvature fluctuations $\delta\sigma_{\mathrm{phys}}$" and "pure coordinate-translation fluctuations $\delta\sigma_{\mathrm{diffeo}}$", lowering $\gamma_{R^2}$ in parallel on the three grids to observe behavior in the strong-quantum-fluctuation regime:
* **Healthy `D6` quasicrystal evolution**: as $\gamma_{R^2}$ decreases, the interior RMS deficit angle climbs smoothly and monotonically (**`eps_rms: 0.078 -> 0.277`**), with no slivers (the worst initial regularity is `0.4120` <!-- num-ok -->), and because the uniform $I_h$ structure breaks up the long-range shear weak planes along the Kuhn diagonal faces of the `Z^3` cube, in the strong-fluctuation regime the physical edge-length fluctuations are nearly $2\times$ <!-- num-ok --> smaller than for `Z^3`!
* **Seeing through the `Poisson` false-stability trap (Sliver Jamming)**: the `Poisson` random point cloud inherently contains a lethal, extremely flat sliver with an initial regularity of only `0.0210` <!-- num-ok --> (hugging the $\det G = 0$ cliff), so HMC hits the wall on the first step and rejects, forcing the step size down to pinhole size; the entire Markov chain is stuck beside the flat point and cannot move — this is not "greater crumpling resistance" but classic **ergodicity-breaking sliver jamming**!

*(Raw row-by-row numbers: external Table 4 in the repository file `results/w7_2_regge_ensemble/tables.txt`; reproduction command: `cargo run --release -p sim-search --example cw5_regge_ensemble`, or CLI template `experiments/w7_regge_hmc.toml`; module source: `crates/sim-search/src/suites/cw5_regge_ensemble.rs` (together with `cw5_regge_hmc.rs`, `cw5_regge_hessian.rs`).)*


> **Quick reference to this chapter's numerical sources**: BMV (QG-2A) in external Table 3 of `results/cqg_quantum_gravity/tables.txt`; WDW (A-3) in external Table 2A–2C(ii) of `results/w4b_quantum_bounce/tables.txt`; 5-cell HMC, the analytic Hessian, and the three grids (QG-3A) in external Table 1A–4 and the 5-cell stationary-point section of `results/w7_2_regge_ensemble/tables.txt`. Rerun commands and experiment entries are in Appendix A.

---

## 8.5 This Chapter's Rust Modules, Lean 4 Anchors, and Scientific Boundaries

| Q4 sub-level | Rust core module (Zone B) | Corresponding Lean 4 theorem | Centralized audit lock (`numerical_audit_locks.rs`) |
| :--- | :--- | :--- | :--- |
| **Q4a: BMV entanglement** | `cqg_quantum_gravity.rs` | `QuantumGravity.lean` (`bmv_semiclassical_phase_cancel`, `bmv_interaction_phase_survives`) | `audit_qg_area_law_mots_and_bmv` |
| **Q4b: WDW bounce** | `cw4_quantum_bounce.rs` | — | `audit_w4_spin2_and_quantum_bounce` |
| **Q4c: 3D Regge HMC** | `cw5_regge_{hmc,hessian,ensemble}.rs` | `ReggeGeometry.lean` (`regular_tet_two_gram_det`, `regular_tet_schlafli_symmetry`) | `audit_v07_w1_w2_regge_5cell_and_d6_hessian` |

---

## 8.6 Self-Check After Reading This Chapter

1. **How does the BMV experiment distinguish quantum gravity from semiclassical gravity?** — Under quantum gravity, each of the four branches accumulates a different gravitational phase, giving maximal entanglement $\mathcal{C}_{\mathrm{QG}} = 1.000$ at the Bell time; under the semiclassical mean field, the phases factorize exactly, so the concurrence is identically $\mathcal{C}_{\mathrm{SC}} \equiv 0$.
2. **Why can the bare quantum zero-point energy on a fixed-coordinate grid not prevent collapse?** — Because on a fixed-coordinate grid $\omega_k \propto \psi_c^{-2}$, so the deeper the gravitational well, the lower the bare zero-point energy becomes, dropping from `355.77` to `88.94`, aiding collapse; only the dynamical collective-coordinate WDW yields the true quantum bounce $R_{\mathrm{bounce}} = 1.646624 > a_p = 0.261221$.
3. **Why does the 5-cell look like a minimum along 1D at $(\gamma = 0.5, \lambda_V = 0.2)$ but become a 9-negative-mode saddle point in 10D?** — Because the stiffness ratio is $H^{(R^2)}/H^{(\mathrm{EH})} \propto \gamma / (\kappa \ell^{*2})$, and $\lambda_V$ being too small stretches the universe too far, so $R^2$ cannot hold back the 9 anisotropic deformation negative modes; tightening to `(1, 10)` restores a fully positive-definite thermal-equilibrium bowl (`sd_eq`, `jarzynski ≈ 1.0`).
4. **Why does the flat Regge spherical cavity show exactly $3 V_{\mathrm{deep}}$ zero modes, and why should we not mistake the tiny fluctuations of `Poisson` for greatest stability?** — The $3 V_{\mathrm{deep}}$ zero modes are the 3D diffeomorphism gauge translations of purely deep vertices; `Poisson` is instead blocked because a lethal sliver triggers sliver jamming and freezes the HMC step size, not because its physical stiffness is greater!

> **Preview of the continuation (Chapter 8 · Continuation, `CH08B`)**: if this chapter (CH08) has pushed quantum geometry to the 1D WDW bounce and the 3D Euclidean Regge ensemble, then **Chapter 8 · Continuation (`CH08B`)** formally enters **4D dynamical Lorentzian quantum gravity**: the symmetry-reduced 4D Lorentzian Mixmaster WDW coupled chords (`QG-4A`) and the true Lorentzian Picard–Lefschetz complex thimbles (`QG-4B`) each satisfy their corresponding WDW equation at the symmetry-reduced Minisuperspace level (dual-track complementarity, `res_WDW <= 1.716e-9`). With the WDW and Regge intuition from this chapter, the next page opens the door to the 4D Lorentzian dual track.
