# Chapter 7: The Boiling Vacuum — Quantum Fluctuations, the Black-Hole Area Law, and One-Loop Corrections

Chapter 5 put a single particle on the stage, and Chapter 6 gathered many particles into a classical field. This chapter goes one level deeper and asks: if even the field itself must be quantized, what remains of a vacuum that contains "nothing at all"? The answer is fluctuations, entanglement, virtual-particle loops — and an area law and one-loop corrections that discrete computation can test.

> **Learning objectives for this chapter**:
> 1. **The physical essence of Q3**: once the field itself is quantized into operators $\hat{\phi}(\mathbf{x}), \hat{\pi}(\mathbf{x})$, why is the "vacuum of nothing at all" $|0\rangle$ actually filled with quantum fluctuations that can generate gauge forces and gravity automatically through the heat-kernel trace, and even carve out a black-hole area law?
> 2. **The spectral-action heat kernel and the stochastic-window breakthrough (the 4D photon caliper and the Pisot lock (`C-1`), C-1 smoothing and the stochastic-window probe (`B-6`))**: how do we measure the one-loop photon speed-of-light caliper $c_{\mathrm{EM}}^2$ on a discrete quasicrystal using $4V \to 2V$ chiral halving? Why do deterministic soft windows trigger the `C-1` No-Go, while a "stochastic probability-acceptance window ensemble" lowers both the geometric and spectral DSI by $3.4\times / 2.4\times$ at once?
> 3. **Gaussian-vacuum entanglement, the modular first law, and the adaptive black-hole area law (Gaussian-vacuum entanglement and the area law (`QG-1A`), bidirectional varying-coefficient gravity and the modular first law (`B-3`), the adaptive-Planck-spacing black-hole area law (`B-4`), the true 604/606 double-wall single-point portal (`A-7`))**: why does enlarging space on a fixed coordinate grid fail to show area-law growth, and why is the **adaptive Planck spacing** derived from the uniform SPD strain (`G-1`) the only choice that lets one match the area-law slope `0.027237` of the earlier benchmark [P3B] — the frozen benchmark constant (SSOT) — to within $1.1\%$ and verify $\delta S_{\mathrm{EE}} = \delta\langle\hat{K}_{\mathrm{mod}}\rangle$ under curvature perturbations down to $10^{-9}\text{--}10^{-6}$?
> 4. **The dynamic double-wall frequency-tower RGE and two UV survivor islands (the double-wall 3D harmonic frequency tower and two-loop RGE (`C-2`), the 3D double-wall cavity, AB flux ring, and 16 fixed points (`B-5`), `v0.7` hard wall 3)**: how do we connect the 160-row dynamic double-wall complex frequency tower back to the two-loop grand-unification RGE? Why could the $\rho = 6.356$ scheme, originally stuck below the PSI/ILL threshold, "rescue itself" through the double-wall phase transition and carve out the two high-energy UV islands of Chapter 9 (`v0.8`)?
> 5. **The dynamic Regge one-loop Collins (2004) measurement and the scale separation (`v0.7` hard wall 4)**: how can the intrinsic positive-definite $P_1$ FEM / Whitney $1$-form measure a pure one-loop shift of $O(10^{-5})$ while strictly preserving $\Delta S^{(1)}\mathrm{d}_0 \equiv 0$ ($3.23\times 10^{-19}$), and why does the statistical noise of 120 fixed-topology HMC samples drown it out?

---

## 7.1 Plain-Language Intuition: From "One Particle (Q1)" to "an Entire Boiling Quantum Vacuum (Q3)"

For many self-learners, the question that causes the most confusion when they first encounter quantum field theory (QFT) is: "**What is second quantization? Does it mean quantizing quantum mechanics all over again?**"

There is no need to be intimidated by the historical name; a musical analogy clears it up in seconds:
* **Q1 (first quantization)**: on stage there is only **a single violin bow** sliding across one string (a single-particle wavefunction $\psi(\mathbf{x})$, so the total count is always $1$);
* **Q2 (semiclassical condensation)**: a million phase-locked laser beams oscillate in lockstep, strong enough to be treated directly as a classical electromagnetic wave $A(\mathbf{x})$;
* **Q3 (second quantization)**: we no longer track "where one particle went"; instead we promote **the field value at every vertex $u$ to a quantum operator $\hat{\phi}_u$** (like a three-dimensional net woven from countless quantum springs). The net can hold $0$ excited particles (the vacuum $|0\rangle$), $1$ particle, $2$ particles, or even **virtual particle pairs (quantum loops) that keep popping into and out of existence**!

In `e8-simulator`, Q3 physics rests on **three exact mathematical tools that take no shortcuts**:
1. **The one-loop fermion heat-kernel trace (spectral action)**: $\mathrm{Tr}\,e^{-D^2/\Lambda^2}$ sums, in a single trace, the energies of all virtual fermion loops in the entire vacuum (`C-1`, `B-6`, `C-2`, `v0.7` hard wall 3);
2. **Many-body Gaussian vacuum covariance $(X_A, P_A)$ and the Williamson symplectic spectrum**: carving subregions out of the empty many-body vacuum $|0\rangle$ to compute the entanglement entropy and the modular Hamiltonian (`QG-1A`, `A-7`, `B-3`, `B-4`);
3. **One-loop self-energy and two-loop $\overline{\mathrm{MS}}$ running (RGE)**: calculating exactly how virtual-particle loops correct the speed-of-light anisotropy (`v0.7` hard wall 4) and the Higgs/gauge coupling running (`v0.8`).

### 7.1.1 The Order of This Chapter: One Vacuum, Four Perspectives

This chapter's five groups of experiments really pose four different questions about one and the same quantum vacuum:

* **Start with the one-loop heat kernel** (next section): ask only whether virtual fermion loops change the photon speed, and whether discrete scale invariance survives the change. This leads to the photon caliper and the stochastic-window test.
* **Then cut the vacuum in half** (the section after): use the Gaussian covariance and Williamson symplectic spectrum to measure entanglement entropy, and ask whether discrete computation can capture the area law, the modular-Hamiltonian first law, and an adaptive black-hole horizon.
* **Next, reconnect the high-energy double-wall tower to the RGE**: see how the high-energy boundary conditions eliminate most parameters and leave only two UV survivor islands.
* **Finally, add dynamic Regge**: check the one-loop Collins correction on a genuine tetrahedral-geometry ensemble, and state plainly the gap in scale between the statistical noise and the signal.
* **The closing section** first links forward to the two-loop RGE and the finite-temperature effective potential of Chapter 9; the complete code, Lean anchors, and boundaries are collected at the end of this chapter.

This order moves from "the simplest one-loop heat kernel" all the way to "one-loop corrections with geometric fluctuations", adding just one more layer of quantum effects at each step.

---

## 7.2 The Spectral-Action Heat Kernel, the Photon Caliper, and the Stochastic-Window Breakthrough (C-1, B-6)

### 7.2.1 The One-Loop Photon Speed-of-Light Caliper and Exact Pisot Self-Similarity (`C-1`)

In noncommutative spectral geometry (the Chamseddine–Connes spectral action), the low-energy effective action of all gauge fields and gravity comes from the one-loop heat-kernel expansion of a single microscopic Dirac operator $D_4$:
$$S_{\mathrm{spec}}[g, A] \;=\; \mathrm{Tr}_4\,f\!\left(\frac{D_4[g, A]^2}{\Lambda^2}\right).$$
In `sim-fields`, we assemble the discrete 4D Euclidean Wilson–Dirac operator via the **$4V \to 2V$ chiral halving** of Chapter 2 (locked by 24 theorems in `ChiralHalving.lean`), take the second variation with respect to a background electromagnetic field (the `C-1` photon caliper), and directly test the two strictest one-loop QFT locks:
1. **The photon masslessness lock ($U(1)$ gauge invariance)**: the one-loop fermion loop must never generate a spurious mass for the photon — `audit_c1_pisot_and_sanity` measures **`m_gamma < 1.0e-12`**;
2. **Exact renormalization invariance at the Pisot golden ratio**: between the flat canonical window `w_0 = 0.80` and its conformal magnification by a factor $\phi$ (`w = 0.80 * phi`), the normalized one-loop spectral density differs by only **`< 1.0e-12`**, and the one-loop effective speed of light satisfies exactly:
   $$c_{\mathrm{EM}}^2(0.80) \;=\; c_{\mathrm{EM}}^2(0.80\,\phi) \;=\; \mathbf{0.997845}!$$

### 7.2.2 The No-Go and the Stochastic-Window Reversal: Deterministic Soft Windows vs. Stochastic Probability-Acceptance Windows (B-6)

Since Pisot scaling leaves tiny log-periodic oscillations across $s \in [1, \phi)$ ($\ln\phi$-DSI), it is tempting to ask: "If we replace the hard cutoff at the internal-space window edge (`HardStep`) with a smoothly varying soft window (`Cos2`, `Gauss`), can we smooth the oscillations away?"

`B-6` uses the $2V$ one-loop photon caliper of `C-1` to measure two things — the one-loop effective speed-of-light squared $c_{\mathrm{EM}}^2$ and the relative amplitude of the log-periodic oscillation (DSI). The complete row-by-row numbers and column definitions are in external Tables 4A/4B of `results/w3b_c1_window_probe/tables.txt`; below we excerpt only the decisive reversal:

* **External Table 4A (deterministic soft-window No-Go)**:
  * `HardStep` crosses the speed-of-light line $c_{\mathrm{EM}}^2 = 1$ exactly at the time spacing $a_\tau^* = \mathbf{1.254128}$;
  * But once a deterministic radial smoothing weight is imposed on the fixed hard-cut point cloud, 6D Galois anticorrelation keeps `Cos2-A` and `Gauss` globally $< 0.72$, so neither crosses the speed-of-light line <!-- num-ok -->, and the stiff wall `Cos2-B.5` even drives the wavefunction renormalization factor $Z_E$ through zero into negative values (producing a spurious negative speed of light $c_{\mathrm{EM}}^2 = -12.61$ <!-- num-ok -->)!
* **External Table 4B (the stochastic probability-acceptance window ensemble breaks through)**:
  Switching to an unweighted "**stochastic probability-acceptance window**" (side-band width $\delta \in \{0.00, 0.15, 0.30, 0.50\}$, accepting each lattice site with the smooth probability $p(r_\perp)$, ensemble-averaged over 16 seeds × 8 Pisot scales):
  * **Geometric DSI (dimensionless `a1_geom_ens`)**: driven down from the canonical `HardStep` value of **`6.11%`** (`0.0611`) to **`5.23%`** $\to$ **`4.54%`** $\to$ **`1.77%`** (a suppression of **$3.4\times$** <!-- num-ok -->);
  * **One-loop spectral DSI (`a1_spec_ens`)**: reduced from **`14.36%`** to **`11.28%`** $\to$ **`10.63%`** $\to$ **`5.91%`** (a suppression of **$2.4\times$** <!-- num-ok -->);
  * Throughout, it preserves `max_div < 1e-14` and photon masslessness $M_\gamma \le 6.02\times 10^{-13}$ <!-- num-ok -->!

*(Note on conventions: the `delta = 0` / `a1_geom_single` column of external Table 4B records the single-seed absolute geometric level `geom_q ≈ 6.0` <!-- num-ok -->, whereas only the `delta > 0` `a1_geom_ens` (`0.052 -> 0.045 -> 0.018` <!-- num-ok -->) is the dimensionless `ptp/mean`; they represent different conventions and must not be divided by each other.)*

*(Raw row-by-row values: external Tables 4A/4B in the repository file `results/w3b_c1_window_probe/tables.txt`; reproduction command: `cargo run --release -p sim-search --example cw3_c1_window_probe`, or the CLI template `experiments/w3_c1_window_probe.toml`; module source: `crates/sim-search/src/suites/cw3_c1_window_probe.rs`.)*

---

## 7.3 Gaussian-Vacuum Entanglement, the Modular First Law, and the Adaptive Black-Hole Area Law (`QG-1A`, `B-3`, `B-4`, `A-7`)

Using engine three of Chapter 2 (Gaussian covariance $(X_A, P_A)$ and the Williamson symplectic spectrum $\nu_k \ge \frac{1}{2}$), we have assembled a complete microscopic test of the **third ruler of quantum gravity** on the $D_6 \to H_3$ quasicrystal (the three rulers are defined in the opening reading map: the first ruler = the spatial scale, the second ruler = the matter and topology scale, the third ruler = quantum gravity):

### 7.3.1 Global Pure-State Vanishing and Double-Wall Partial-Trace Entropy Growth (`QG-1A`, `A-7`)
* **The global pure-state no-cheating lock (`audit_qg_area_law_mots_and_bmv`)**: computing the full symplectic spectrum of the entire flat `D6` spherical cavity ($V = 223$) gives a total entanglement entropy **`s_ee < 1.0e-11`** and a smallest symplectic eigenvalue **`min_nu_raw >= 0.5 - 1.0e-11`**, hitting the IEEE-754 floating-point floor exactly, with no shortcut or clamp.
* **Double-wall cross-interface partial-trace entropy growth (`A-7`: `cw2_gauge_higgs::dual_scan`)**: in the $606 \times 606$ double-wall positive-stiffness system, the combined pure-state entropy of the two walls stays locked at the FP64 floor **`S_full < 5e-11`**, while the partial-trace entanglement entropy $S_L(\gamma)$ of the left membrane $L$ alone increases strictly monotonically with the cross-membrane coupling $\gamma$!

### 7.3.2 The Exact Gaussian Modular-Hamiltonian First Law (`B-3`)
In 1995 Ted Jacobson pointed out that if vacuum entanglement entropy satisfies an area law and obeys the first law of thermodynamics $\delta S_{\mathrm{EE}} = \delta\langle\hat{K}_{\mathrm{mod}}\rangle$, then Einstein's field equations can be derived directly from quantum information!

In `cw3_self_consistent_qg.rs` (`B-3`; the original external Table 2B is in `results/w3a_self_consistent_qg/tables.txt`), on a spherical cavity in a real $D_6$ quasicrystal we invert the full-lattice $(X, P)$ blocks to reconstruct the exact Gaussian modular-Hamiltonian matrices $(H_X, H_P)$, testing the first law across several subregion radii $R_A$ for both a **uniform mass perturbation** and a **genuine ADM curvature perturbation**:
$$\delta S_{\mathrm{EE}}(A) \;=\; \frac{1}{2}\mathrm{Tr}\!\left(H_X\,\delta X_A + H_P\,\delta P_A\right).$$

All 6 measured rows have relative errors pinned between **`9.5e-9` and `2.3e-6`** <!-- num-ok --> (`audit_w3` locks both `R_A = 2.5` rows to `< 1.0e-5`)!

*(Raw row-by-row values: external Table 2B in the repository file `results/w3a_self_consistent_qg/tables.txt` (external Table 2A in the same file is the `B-3` self-consistent gravity); reproduction command: `cargo run --release -p sim-search --example cw3_self_consistent_qg`, or CLI template `experiments/w3_self_consistent_qg.toml`; module source: `crates/sim-search/src/suites/cw3_self_consistent_qg.rs`.)*

### 7.3.3 The Fixed-Coordinate Trap and the Adaptive Black-Hole Area Law (B-4, QG-1B)

There is a physical distinction here that is easy to overlook:
* **Why can't a "fixed coordinate grid" detect a black-hole area law?**: If the spherical cavity is enlarged by a factor $s$ while the underlying mesh vertices stay pinned to their original coordinates without replenishing the Planck-cutoff density, the number of springs cut per unit area does not increase at all! The measured end-to-end entropy ratio of the fixed-coordinate control is only **`fixed_ratio = 0.936718`** (flat to slightly falling, completely failing to reproduce an area law!).
* **Adaptive Planck spacing (external Table 3A of `results/w4c_adaptive_horizon/tables.txt`)**: switching to the **`Diagonal([s, s, s])` contravariant window** of Chapter 3's Layer 1 keeps the Planck-cutoff point density $\rho_{\mathrm{phys}} \equiv 1.000$ automatically as physical space is enlarged by a factor $s \in [1.0, \phi]$, averaged over 4 Halton phasons:
  * Entanglement entropy rises steeply and linearly with area: **`S_adapt: 0.916296 -> 2.733989`** (Pisot endpoint ratio **`2.983741`**);
  * Euclidean-area fit slope **`0.027237`** (only **$1.1\%$** <!-- num-ok --> from the frozen benchmark constant $\alpha_{E_8}^{(D_6)} = 0.02694$ <!-- num-ok --> of the earlier benchmark [P3B]!), linearity **`R^2 = 0.990768`**, induced Newton constant **`G_N = 9.178708`**, and a Voronoi discrete-area ratio stable at **`S/A_vor = 0.015255–0.017341`**!
* **The genuine ADM black-hole horizon (the outermost closed trapped surface; external Table 3B of `results/w4c_adaptive_horizon/tables.txt`)**: scanning the mass $M$ at the throat of the true black-hole conformal factor $\psi_c = 1 + \frac{M}{2r}$ (coordinate radius **`r_h = 0.3995 M`**, physical radius **`r_h_phys = 1.931 M`**, horizon conformal factor **`psi_H = 2.198657`**), the entanglement entropy grows monotonically from **`1.1725`** to **`2.6510`**, and the proportional regression through the origin $S = k A$ reaches **`R^2 = 0.983982 / 0.988941`**!
  *(Boundary note: we also report, side by side, the **`0.857753 / 0.931844`** values of the "diagnostic OLS with intercept", because the discrete spherical-shell staircase at small masses lowers the with-intercept slope; the difference between the proportional and with-intercept regressions is reported as well.)*

---

## 7.4 The Dynamic Double-Wall Frequency-Tower RGE and the Two UV Survivor Islands of `v0.8` (`C-2`, `B-5`, `v0.7` Hard Wall 3)

Now let us raise our sights to the Planckian high-energy boundary at $10^{16}\text{--}10^{19}\,\mathrm{GeV}$ and see how the one-loop heat-kernel trace $Z_{\mathrm{DW}}(\Lambda)$ of the double-wall 3D internal-space harmonic tower yields gauge grand unification, the absence of Landau poles, and the two UV starting islands for the Chapter 9 Higgs reverse scan!

### 7.4.1 Plain-Language Guide: What Is a "UV Survivor Island"? (First-Time Readers Start Here)

Let us set formulas aside and speak only of concepts. Coupling constants in particle physics are not fixed: they "run" with energy scale, as described by the renormalization group equations (RGEs). When the three Standard Model gauge couplings and the Higgs coupling are run from low energy all the way up to the Planckian high energy ($10^{16}\text{--}10^{19}\,\mathrm{GeV}$), most parameter choices hit disaster along the way: couplings grow stronger and stronger until they diverge (a **Landau pole**), or fall to pathologically negative values (vacuum instability, breakdown of perturbation theory).

This project adds two quasicrystal walls beyond the Standard Model (Chapter 5), with an entire tower of higher-dimensional Kaluza–Klein harmonic states sandwiched between them (discrete standing waves in the extra dimension, seen from 4D as a sequence of ever-heavier particles; see Chapter 10 §10.1.2); they rewrite the running equations at high energy. **A "UV survivor island" is one of the few narrow windows of high-energy boundary conditions on this map from which the couplings can run safely up to the $10^{18}\,\mathrm{GeV}$ scale without ever hitting a Landau pole and remain healthy.** They are not islands in space or new particles; the name means that if the high-energy boundary condition is chosen within this narrow parameter band, the couplings survive the run upward.

Why "survivor"? In the 160-row scan of §7.4.2 below, moving the matter-tower coefficient $b_{\mathrm{KK}}$ even slightly in the positive direction (for example, $b_{\mathrm{KK}} = +1$ in the pure-Gaussian scheme) makes the couplings hit a Landau pole; only a few very narrow bands survive all the way to the high-energy boundary. In the end, only two legitimate starting lines remain:

* **Island 1 (pure-Gaussian gauge island)**: $\rho = 1.0$, $b_{\mathrm{KK}} \le 0$, $\Lambda_{\mathrm{UV}} \approx 8.94\times10^{17}\,\mathrm{GeV}$;
* **Island 2 (entanglement dynamic-phase-transition island)**: $\rho = 6.356$, $\Delta V \ne 0$, $b_{\mathrm{KK}} \in \{0, +1\}$, $\Lambda_{\mathrm{UV}} \approx 1.67\times10^{18}\,\mathrm{GeV}$.

**What are they used for?** The Route A two-loop RGE scan of Chapter 9 (`v0.8`) requires candidate parameters at the low-energy end to run all the way back up to the high-energy boundary of Island 1/Island 2: both $\lambda_h(\Lambda_{\mathrm{UV1}})$ (Island 1) and $\lambda_h(\Lambda_{\mathrm{UV2}})$ (Island 2) must fall inside the UV target window — only parameter points that can be run from either island back down to low energy and still pass the 2026 LHC tests are kept. Whenever "Island 1/Island 2" or "UV island window" appears later, it refers to these two high-energy starting windows.

(**Boundary note**: the existence of the islands rests on the double-wall geometry and tower spectrum supplied in advance (model inputs); it is "a high-energy self-consistency window within this framework", not a first-principles derivation of all the Standard Model parameters, and it cannot replace the experimental verdict of colliders or cosmology.)

### 7.4.2 The Double-Wall 3D Harmonic Tower and Self-Consistent Simultaneous Fixed Points

In `C-2` (`c2_harmonic_rge.rs`) and `v0.7` hard wall 3 (`cw7_dynamic_tower_rge.rs`), a 3D internal-space harmonic tower is sandwiched between two parallel quasicrystal walls (level-$n$ degeneracy $g_n = \frac{(n+1)(n+2)}{2}$, gap $M_n = n M_{\mathrm{KK}}$). Linking this to the dynamic equilibrium stretch ratio $\kappa_R = R_w^*/R_{w0}^*$ and spectral weight ratio $\zeta_Z = Z_{\mathrm{harm}}/Z_{\mathrm{harm},0}$ of the real 3D $D_6$ double-wall cavity of Chapter 5 `v0.7` hard wall 1, we solve simultaneously for the self-consistent fixed point at the earlier benchmark [P4] `PS-3` two-loop baseline ($\alpha_{\mathrm{GUT}}^{-1} = 41.406$ <!-- num-ok -->):
$$\zeta_Z(\Delta V, \phi_{\mathrm{AB}})\sum_{n=0}^{n_{\max}}\frac{(n+1)(n+2)}{2}\,e^{-n^2 x^2} \;=\; \frac{3\pi}{T_i}\,\alpha_{\mathrm{UV}}^{-1}(\Lambda), \qquad \Lambda \;=\; M_P\sqrt{\frac{2\rho\,T_i}{N_W}\,\alpha_{\mathrm{UV}}(\Lambda)}, \qquad R_{\mathrm{wall}}^* \;=\; \frac{\pi M_P}{M_{\mathrm{KK}}^*}.$$

Here $x \equiv M_{\mathrm{KK}}^*/\Lambda$ is the ratio of the first KK scale to the high-energy cutoff; $T_i = 9$ is the fermion Dynkin-index sum per gauge factor ($\sum T(R)$), and $N_W = 81$ is the total number of Weyl fermions ($3 \times 27 = 81$, following the PS-3 baseline of the earlier benchmark [P4]); $\rho$ is the double-wall cutoff ratio (pure Gaussian 1.000 vs. entanglement cutoff 6.356); $b_{\mathrm{KK}}$ is the contribution of the extra matter tower to the running slope. The corresponding definitions are in `crates/sim-search/src/suites/cw7_dynamic_tower_rge.rs`, with `T_I = 9`, `N_W = 81`, and the header relation `M_KK = x Λ`.

`cw7_dynamic_tower_rge.rs` completes a **160-row full scan** in one run (mode A spectral-renormalization fixed point vs. mode B Regge dynamic wall-distance locking × dual-cutoff scheme $\rho \in \{1.0, 6.356\}$ × $\Delta V \in \{0, \pm 0.8\}$ × $\phi_{\mathrm{AB}} \in \{0, \pi/2, \pi\}$ × matter-tower coefficient $b_{\mathrm{KK}} \in \{-7.333, 0, +1, +4\}$), yielding four key measured results:

1. **Bit-exact recovery of the static limit**: at $(\Delta V = 0, \phi_{\mathrm{AB}} = 0)$ it reduces exactly to the static `B-5` / `C-2` baseline:
   * Pure-Gaussian scheme $\rho = 1.000$: **`R_wall* = 200.121973 l_P`**;
   * Entanglement-cutoff scheme $\rho = 6.356$: **`R_wall* = 79.378490 l_P`**;
   The largest difference from the old module is only **`1.14e-13`**, all 160 rows have fixed-point residuals **`<= 4.07e-14`**, and the parameter-free Pisot angular frequency locks to **`omega_log = 13.057005211`**!
2. **The dynamic phase transition rescues the scheme past the PSI/ILL experimental limit** (PSI/ILL = the ultracold-neutron short-range gravity tests at the Paul Scherrer Institute and the Institut Laue–Langevin):
   * Statically, at $\rho = 6.356, b_{\mathrm{KK}} = 0$, `79.378 l_P` was just below the neutron-scattering PSI/ILL experimental lower bound **`80.9 l_P`** <!-- num-ok --> by `1.52 l_P` <!-- num-ok --> (failing the experiment);
   * Once the double-wall phase transition $\Delta V = \pm 0.8$ is switched on, the two walls are pushed apart dynamically, naturally lifting the value to `84.09 l_P` (mode A) and `101.1–117.5 l_P` (mode B) <!-- num-ok -->, **clearing the experimental red line while maintaining zero Landau poles along the entire $b_{\mathrm{KK}}$ line ($\alpha^{-1}(M_{\mathrm{lat}}^{\mathrm{UV}}) \ge \mathbf{25.441}$)**!
3. **The Landau-pole selection**:
   * The pure-Gaussian scheme $\rho = 1.000$ hits a Landau pole at $b_{\mathrm{KK}} = +4$ (**`alpha^-1 = -15.769`**); under the mode B phase transition even $b_{\mathrm{KK}} = +1$ crosses zero (`-16.374` and `-15.991`, with the 5-cell control group (the five-vertex closed manifold of Chapter 4) going deeper still to **`-36.334`**) — this restricts the pure-Gaussian island strictly to the gauge-dominated/conformal regime ($b_{\mathrm{KK}} \le 0$)!
4. **Locking in two legitimate UV survivor islands for Chapter 9 (`v0.8`)**:
   * **Island 1 (pure-Gaussian gauge island, $\rho = 1.0, b_{\mathrm{KK}} \le 0$)**: $\Lambda_{\mathrm{UV}} \approx 8.94 \times 10^{17}\,\mathrm{GeV}$ <!-- num-ok -->;
   * **Island 2 (entanglement dynamic-phase-transition island, $\rho = 6.356, \Delta V \neq 0, b_{\mathrm{KK}} \in \{0, +1\}$)**: $\Lambda_{\mathrm{UV}} \approx 1.67 \times 10^{18}\,\mathrm{GeV}$ <!-- num-ok -->.

---

## 7.5 The Dynamic Regge One-Loop Collins (2004) Measurement and the Scale Separation (v0.7 Hard Wall 4)

In 2004 Collins et al. posed a problem that has plagued the discrete-quantum-gravity community for twenty years: *even if the tree-level (classical) speed of light is nearly isotropic on a discrete space, one-loop virtual-particle bubbles in quantum field theory transmit the Planck-scale lattice anisotropy back down into the low-energy world, causing different particles (scalar vs. photon) to acquire an unacceptable $O(g^2)$ difference in the speed of light!*

In `cw7_regge_collins_oneloop.rs` (`v0.7` hard wall 4), we upgrade the intrinsic positive-definite $P_1$ FEM scalar and Whitney $1$-form photon of Chapter 4 to **direction-resolved Q3 1-loop vacuum polarization**, and for the first time measure it directly on a genuine dynamic Regge HMC ensemble!

### 7.5.1 Direction-Resolved, Strictly Gauge-Invariant One-Loop Operators and Zero-Envelope Complex Wave Packets

Let us first put the picture in plain words: the one-loop vacuum polarization bubble can be pictured as a photon briefly borrowing a pair of virtual particles along each edge of the tetrahedron and immediately taking them back, with probability weight proportional to the square of the two-point propagator $b_k = \widetilde{G}_{p_k,q_k}^2$; the formulas below simply express this picture as a matrix.

For each geometry sample $\sigma$, we first compute the exact matter propagator on the interior domain, $\widetilde{G}(\sigma) = (H_f(\sigma))^{-1}$ (the UV-bubble weight of each tetrahedral edge $k$ is $b_k \equiv \widetilde{G}_{p_k, q_k}^2 \ge 0$; $d_k$ is the integer tetrahedral edge-direction vector of that edge — taking $+1,-1$ at the endpoints $p_k, q_k$ and 0 elsewhere; $s_k$ is its squared length), then project separately onto the longitudinal (scalar) and transverse (photon) channels:
$$\Delta K^{(0)}_\sigma(\phi, \phi) = g_{\mathrm{loop}}^2\,\frac{V_\sigma}{6}\sum_{k=0}^{5}\frac{b_k}{s_k}\,(\phi_{q_k} - \phi_{p_k})^2,$$
$$\Delta S^{(1)}_{\sigma; mn} = \frac{g_{\mathrm{loop}}^2}{2}\left[\left(\frac{1}{6}\sum_{k=0}^{5} b_k\right) S^{(1)}_{\sigma; mn} - \frac{1}{216 V_\sigma}\sum_{k=0}^{5}\frac{b_k}{s_k}\,\big(c_m^{\mathsf{T}} G_\sigma d_k\big)\big(c_n^{\mathsf{T}} G_\sigma d_k\big)\right].$$
This construction has three clear mathematical properties:
1. **No spurious bias in the continuum**: in the isotropic continuum the two coefficients are exactly equal, so any measured difference is $100\%$ due to the discrete lattice itself;
2. **Exact one-loop gauge invariance**: measured **`||Delta S^(1) d_0||_inf = 3.227196e-19`** (as is the tree-level **`3.288975e-15`**, both locked by `ReggeGeometry.lean`!);
3. **Zero-envelope-error complex wave packets**: for the compactly supported smooth complex wave packet $\phi_d = w e^{i k_0 \hat{\mathbf{n}}_d\cdot\mathbf{x}}$, we subtract the $k_0 = 0$ envelope kinetic energy exactly; scanning $g_{\mathrm{loop}} \in \{0, 0.2, 0.4, 0.6\}$ yields pure one-loop shifts **`0 / 1.13e-5 / 4.54e-5 / 1.02e-4`** (scalar) and **`0 / 1.38e-5 / 5.53e-5 / 1.24e-4`** (photon), with the quadratic scaling ratio between $g = 0.4$ and $0.2$ accurate to **`4.000000`**!

### 7.5.2 A Static Advantage vs. The Statistical Noise of 120 Dynamic Samples

| Mesh | Static flat `c_sc` / `c_EM` | Static photon anisotropy `c2_em_aniso` | Dynamic $\gamma = 2 / 0.5 / 0.15$ anisotropy ratio `aniso_ratio_vs_static` | Physical reading |
| :--- | :---: | :---: | :---: | :--- |
| **`D6` quasicrystal** | `0.877130` / `0.899311` | **`0.010565`** | `15.079` / `12.421` / `22.158` | Static beats `Z^3` by $6.4\times$ <!-- num-ok --> and `Poisson` by $9.4\times$ <!-- num-ok -->; under dynamics the ratio is strongly amplified because the 120-sample statistical fluctuation $O(0.1)$ far exceeds the static `0.0106`! |
| **`Z^3` cube** | `0.940836` / `0.933862` | `0.067354` | `2.621` / `2.918` / `3.136` | Statically, Kuhn's oblique slicing exposes a $6.7\%$ photon-isotropy violation <!-- num-ok -->; dynamically it is likewise amplified by statistical noise |
| **`Poisson` random** | `1.179752` / `1.017232` | `0.099460` | `1.089` / `0.957` / `0.924` | Statically the worst; dynamically it is frozen in place by sliver jamming and cannot move at all, so the ratio does not budge! |

**This is the scale separation that item 4 of the No-Go honor roll is meant to mark**:
With only 120 fixed-topology HMC samples paired with coordinate wave packets on a flat background, the **finite-sample statistical fluctuation plus coordinate–metric mismatch reaches $O(0.1)$**, completely drowning the $O(10^{-5})$ pure 1-loop signal — we do not fake a "dynamic suppression" green light; instead we state plainly that measuring Collins one-loop suppression at the $O(10^{-5})$ level in dynamic quantum gravity will require separating the tree-level and pure 1-loop channels and sampling far larger ensembles in geodesic or harmonic coordinates!

---

## 7.6 Extension to Real Particles: The Two-Loop Standard Model RGE and the Daisy Finite-Temperature Potential

The Q3 engines of this chapter reach their ultimate real-world application in `v0.8`: **a 10-coupling two-loop $\overline{\mathrm{MS}}$ RGE (`cw8_singlet_beta.rs`, `cw8_singlet_rge.rs`)** and the **1-loop Arnold–Espinosa Daisy finite-temperature effective potential (`cw8_fopt_potential.rs`)**. They take as input the two high-energy UV islands locked in §7.4 of this chapter, clearly mapping out the Standard Model vacuum cliff and the survival corridor of the Higgs companion particle $\sigma$ — this entire high-energy campaign unfolds in full in Chapter 9!


> **Quick reference to this chapter's numerical sources**: C-1/B-6 in external Table 4A/4B of `results/w3b_c1_window_probe/tables.txt` (the C-1 baseline is also in `results/c1_wide_window_v1/stage2_summary.tsv`); QG-1A/QG-1B in external Table 1/2 of `results/cqg_quantum_gravity/tables.txt`; B-3 in external Table 2B of `results/w3a_self_consistent_qg/tables.txt`; B-4 in external Table 3A/3B of `results/w4c_adaptive_horizon/tables.txt`; C-2 and the tower, Landau-pole, and Collins results of §7.4/§7.5 in external Table 1–4 of `results/c2_harmonic_rge/tables.txt` and `results/w7_4_regge_collins_and_tower/tables.txt`. Rerun commands and experiment entries are in Appendix A.

---

## 7.7 This Chapter's Rust Modules, Lean 4 Anchors, and Scientific Boundaries

| Q3 experiment line | Rust core module (Zone B) | Corresponding Lean 4 module | Centralized audit lock (`numerical_audit_locks.rs`) |
| :--- | :--- | :--- | :--- |
| **`C-1` / `B-6`** | `cw3_c1_window_probe.rs` | `ChiralHalving.lean`, `PisotPeriodicity.lean` | `audit_c1_pisot_and_sanity`<br>`audit_w3_double_wall_modular_virial_and_stochastic` |
| **`QG-1A` / `B-3` / `B-4`** | `cqg_quantum_gravity.rs`, `cw3_self_consistent_qg.rs`, `cw4_adaptive_horizon.rs` | `QuantumGravity.lean` (symplectic similarity and positive definiteness) | `audit_qg_area_law_mots_and_bmv`<br>`audit_w4_adaptive_horizon_area_law` |
| **`C-2` / hard wall 3** | `c2_harmonic_rge.rs`, `cw7_dynamic_tower_rge.rs` | `HarmonicTower.lean` | `audit_c2_harmonic_tower_and_landau_pole`<br>`audit_v07_w4_dynamic_tower_and_regge_collins` |
| **`v0.7` hard wall 4 (Collins)** | `cw7_regge_collins_oneloop.rs` | `ReggeGeometry.lean` (`whitney_tet_curl_annihilates_grad`) | `audit_v07_w4_dynamic_tower_and_regge_collins` |

---

## 7.8 Self-Check After Reading This Chapter

1. **Why do the deterministic soft windows of `B-6` fail, while the stochastic probability-acceptance window succeeds in lowering DSI?** — Applying a deterministic radial weight to a fixed hard-cut point cloud fights the 6D Galois anticorrelation (even driving $Z_E$ through zero into a negative speed of light); by contrast, the unweighted stochastic probability window, ensemble-averaged over many realizations, smoothly wipes out the boundary staircase and lowers the geometric and spectral DSI by $3.4\times$ and $2.4\times$ respectively, while leaving photon masslessness untouched.
2. **Why must `B-4` switch to "adaptive Planck spacing" in order to measure a black-hole area law?** — Enlarging the spherical cavity at fixed coordinates does not add new Planck-cutoff degrees of freedom at the boundary (`fixed_ratio = 0.9367`); only by maintaining $\rho_{\mathrm{phys}} \equiv 1.000$ through the `Diagonal([s, s, s])` contravariant window can one measure the true area law with slope `0.027237` (only `1.1%` from the frozen benchmark constant).
3. **How was the $\rho = 6.356$ double-wall scheme, originally stuck below the PSI/ILL threshold, rescued in `v0.7` hard wall 3?** — Statically, at $\Delta V = 0$, `79.378 l_P < 80.9 l_P`; once the genuine double-wall phase transition $\Delta V = \pm 0.8$ is switched on, the wall distance is pushed out dynamically to `84.09–117.5 l_P`, while keeping zero Landau poles across the entire $b_{\mathrm{KK}}$ line ($\alpha^{-1} \ge 25.441$)!
4. **Why did `v0.7` hard wall 4 not claim that "dynamic Regge suppresses the Collins one-loop violation"?** — Because we measured the scale separation honestly: the statistical fluctuation of 120 fixed-topology HMC samples reaches $O(0.1)$, far larger than the pure 1-loop shift $O(10^{-5})$ ($4.54\text{--}5.53\times 10^{-5}$); exposing this limitation honestly is precisely the cornerstone of scientific credibility.

> **Preview of the next chapter (Chapter 8)**: Having walked through the single particle (Q1), classical condensation (Q2), and many-body vacuum loops (Q3), in Chapter 8 we step onto the highest rung of the quantum ladder — **Q4 (quantum geometry and spacetime superposition)**! We will cleanly separate the "**Q4a/b Lorentzian geometric states** (the BMV gravity-entanglement experiment and the WDW cosmic quantum bounce)" from the "**Q4c Euclidean statistical path integral** (3D Regge $+ R^2$ HMC, cracking the case of the 5-cell 9-negative-mode saddle point, the $3 V_{\mathrm{deep}}$ diffeomorphism zero mode, and `Poisson` sliver jamming)"!
