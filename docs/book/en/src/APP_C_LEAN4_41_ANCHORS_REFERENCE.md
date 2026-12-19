# Appendix C: Lean 4.36.0 Formalization Index—11 Modules, 100 Theorems, and 45 Rust Anchors

This appendix reconciles the 11 Lean 4 modules, 100 theorems/lemmas, and 45 Rust source-code anchors under `lean/E8Simulator/`, and explains which physical structure each machine proof guards.

> **Purpose of this appendix**: In the open-source community and in academia, the claim "we used Lean 4 formal verification" is easily suspected of being a name-dropping slogan. This appendix lays out the mathematical content, plain-language meaning, and verification value of all **11 independent Lean 4.36.0 modules** in the `e8-simulator` repository's `lean/E8Simulator/`, **100 theorem/lemma declarations**, and **45 Rust source-code anchor markers (43 distinct theorem names)** (`// Lean4-Anchor:`), so that any developer or reviewer can personally re-verify every machine proof within a minute!

---

## C.1 Core Verification Philosophy and One-Click Re-Verification Commands

* **Version and zero-dependency red line**: The toolchain is pinned to `leanprover/lean4:v4.36.0` <!-- num-ok -->; **zero Mathlib**, **zero `sorry`**, **zero `admit`**, **zero custom `axiom`**, **zero `native_decide`**; a clean run of `lake build` must achieve `0 error / 0 warning`.
* **Dual static + dynamic axiom gate (`scripts/check_lean_anchors.sh`)**:
  1. Statically scan the entire `lean/` directory to confirm that no banned escape-hatch keywords appear;
  2. Dynamically run `#print axioms` through `lean/CheckAxioms.lean` to verify that every theorem relies only on Lean 4's minimal standard axiom set (`propext`, `Classical.choice`, `Quot.sound`), strictly achieving **0 `sorryAx` / 0 `ofReduceBool` / 0 `trustCompiler`**;
  3. Scan every `// Lean4-Anchor: E8Simulator.<Module>.<theorem>` comment in the repository's Rust files and confirm that each named declaration is a compiled Lean theorem; a single theorem may carry multiple anchors.

> **Reconciliation convention**: The 45 Rust anchor markers correspond to 43 distinct theorem names; two theorems are each anchored in two source locations. The script requires every anchor to resolve to a compiled Lean theorem, but does not require every Lean theorem to have exactly one anchor.

```bash
# 1. One-click run of the full Lean 4 compilation, axiom audit, and 45 Rust anchor checks (43 distinct theorems)
bash scripts/check_lean_anchors.sh

# 2. Print the exact file and line number of all 45 anchors in the repository's Rust code straight to the terminal
grep -rn "// Lean4-Anchor:" crates/
```

---

## C.2 Overview of the Evolution of All 11 Modules (`v0.5` $\to$ `sim-v0.9.3`)

| No. | Lean 4 module | Introduced in | Rust anchors | Lean theorems/lemmas | Core strategy | Key physical structure guarded |
| :---: | :--- | :---: | :---: | :---: | :---: | :--- |
| **1** | `HarmonicTower.lean` | `v0.5` | 3 | 5 | Integer arithmetic / `decide` | 3D double-wall harmonic-tower degeneracy $(n+1)(n+2)/2$ and the integer locks of the double-wall 3D harmonic frequency tower and two-loop RGE (`C-2`) |
| **2** | `ChiralHalving.lean` | `v0.5` | 5 | 24 | Block-matrix algebra | $4V \to 2V$ chiral block off-diagonal transformation and $H_W^2 = \mathrm{diag}(A^\dagger A, A A^\dagger)$ spectral duality |
| **3** | `PisotPeriodicity.lean` | `v0.5` | 5 | 10 | Integer matrices / `decide` | $D_6$ even-sum parity conservation, $M_\phi \in GL(6,\mathbb{Z})$ invertibility, and orthogonal-norm conservation |
| **4** | `MetricRuler.lean` | `v0.5` | 3 | 10 | Polynomial algebra | SPD $S$ covariance, conformal DEC scaling law, **dual-dimension discrete Weyl ($\xi_4 = \frac{1}{6}, \xi_3 = \frac{1}{8}$)** |
| **5** | `GroupRepresentations.lean` | `v0.5` | 4 | 11 | Integer character-table lock | $O/I/2O/2I$ conjugacy-class sum-of-squares, $I_h$ forbidding $2p$–$1f$ mixing, and $2I$ six-dimensional $j=\frac{5}{2}$ irreducibility |
| **6** | `MonopoleGauge.lean` | `v0.5` | 2 | 5 | Integer cancellation | Dirac magnetic monopole $U(1)$ gauge equivalence and the integer-magnetic-charge string-invisibility condition |
| **7** | `QuantumGravity.lean` | `v0.6` | 7 | 19 | Pure-integer polynomials | BMV phase showdown, Williamson discriminant, $\psi_c^* = \frac{5}{4}$ global peak, spin-$2$ $45^\circ$ helicity |
| **8** | `ReggeGeometry.lean` | `v0.7` | 4 | 4 | `decide` / `grind` | Regular tetrahedron $\det(2G)=4$, Schläfli symmetry, double-wall characteristic equation, and **Whitney $\mathrm{curl}(\mathrm{grad})\equiv 0$** |
| **9** | `HiggsSinglet.lean` | `v0.8` | 4 | 4 | `c^2+s^2=1` / `grind` | Convention I trace/determinant, Cauchy interlacing sign law, $\kappa_\lambda$ cancellation, $O(5)$ `26 / -348` and `7, 2` |
| **10** | `RadionConformal.lean` | `v0.9` | 4 | 4 | `decide` / `grind` | $\xi = \frac{1}{6}$ ghost elimination $Z^2=1$, cleared-denominator determinant, trace anomaly `23 / -80`, higher-dimensional $d_\perp$ normalization |
| **11** | `LorentzianChord.lean` | `v0.9.2` | 4 | 4 | `decide` / `grind` | Bianchi IX Taub potential nonnegativity, DeWitt symplectic Wronskian conservation, Halliwell saddle quartic factorization, Lefschetz thimble phase invariance |
| **Total** | **11 independent modules** | **v0.5–v0.9.2** | **45 Rust anchors** | **100 theorems/lemmas** | **0 Mathlib / 0 `sorry`** | **Covers the full core algebra of the three-layer regulator × Q1–Q4 × Route A / B!** |

> **`v0.9.3` update**: The newly added `OP-MPS-01` diagnostic (CH10B) is purely a two-loop RGE numerical audit and adds no Lean 4 modules; Lean remains at 11 modules, 100 theorems/lemmas, and 45 Rust anchors (43 distinct theorem names), and `check_lean_anchors.sh` with 0 `sorry` / 0 `native_decide` is unchanged.

---

## C.3 Plain-Language Index of the Six Foundational Modules of Stage One (v0.5, 22 Rust Anchors, 65 Theorems/Lemmas)

### Module 1: `HarmonicTower.lean` (Double-Wall 3D Harmonic Tower, 5 Theorems)
* **What it locks down**: Proves the combinatorial identity and triangular-number recurrence behind the 3D isotropic harmonic energy-level degeneracy formula $g_n = \frac{(n+1)(n+2)}{2}$, and locks the integer-coefficient structure of the double-wall partition sum and the `C-2` frequency-tower fixed-point equation.
* **Plain-language meaning**: Guarantees that, in the spectral-dimension calculations of `C-2`, the 3D double-wall cavity, the AB flux loop and 16 fixed points (`B-5`), `cw7_dynamic_tower_rge`, and `cw9_acoustic_universe`, the state count of every KK excitation level in the higher-dimensional internal space is never undercounted or overcounted!

### Module 2: `ChiralHalving.lean` ($4V \to 2V$ Chiral Halving, 24 Theorems)
* **What it locks down**: Proves that under the chiral-basis transformation $U_\Sigma$ the 4-component Wilson–Dirac operator becomes exactly the block off-diagonal matrix (zero at top left and bottom right, $A^\dagger$ at top right, $A$ at bottom left), that its square block-diagonalizes exactly into $\mathrm{diag}(A^\dagger A, A A^\dagger)$, and that the two blocks have exactly the same nonzero eigenvalue spectrum.
* **Plain-language meaning**: These 24 theorems directly authorize `sim-fields` to halve the matrix dimension of the 4D photon caliper and Pisot lock (`C-1`) and of the C-1 smooth and random-window probes (`B-6`) (saving $8\times$ in computation and $4\times$ in memory), and guarantee that the numerical results after halving are mathematically $100\%$ equivalent to the original $4V$ operator!

### Module 3: `PisotPeriodicity.lean` ($D_6 \to H_3$ Cut-and-Project and Golden-Ratio Self-Similarity, 10 Theorems)
* **What it locks down**: Proves that the even-sum parity of 6D $D_6$ lattice coordinates is strictly preserved under the integer inflation matrix $M_\phi$, that the determinant of $M_\phi$ is $-1$ (a globally invertible bijection—not a single lattice point is missed!), that $+\phi$ and $-\phi^{-1}$ appear as the exact eigenvalue scalings in physical space and internal space, respectively, and the $\mathbb{Q}(\sqrt{5})$ pure-integer Galois-trace quadratic-form identity $4(\|\mathbf{x}_\parallel\|^2 + \|\mathbf{x}_\perp\|^2) = \sum (2 a_k^2 + 2 a_k b_k + 3 b_k^2)$.
* **Plain-language meaning**: Establishes algebraically why enlarging the window by the golden ratio $\phi$ makes the whole quasicrystal exactly congruent, directly protecting the `C-1` speed-of-light self-similarity and the 2027 Roman Space Telescope blind-test frequency $\omega_{\log} = 13.057005$!

### Module 4: `MetricRuler.lean` (SPD Metric and Dual-Dimension Discrete Weyl, 10 Theorems)
* **What it locks down**: Proves the orthogonal covariance of the Layer 1 SPD square root $S$, the cyclic-permutation invariance of $T_h$, the DEC scaling conversion between `Conformal(s)` and `Diagonal([s,s,s])`, and the repository's signature pure-integer identity **`discrete_weyl_edge_identity`**:
  $$(\Omega_u H_u - \Omega_v H_v)^2 = \Omega_u\Omega_v(H_u - H_v)^2 + \Omega_u(\Omega_u - \Omega_v)H_u^2 + \Omega_v(\Omega_v - \Omega_u)H_v^2.$$
  (The kinetic energy of the flat field $\hat{H}_u=\Omega_u H_u$ equals the curved kinetic energy plus a positive-sign curvature term; Lean 4 uses the equivalent cleared-denominator algebraic form.)
* **Plain-language meaning**: A single denominator-free pure-integer expansion simultaneously locks the $10^{-15}$-level exact conformal invariance of 4D ($\xi_4 = \frac{1}{6}$) and 3D ADM ($\xi_3 = \frac{1}{8}$) on an arbitrary curved quasicrystal!

### Module 5: `GroupRepresentations.lean` ($O_h/I_h/2O/2I$ Irreducible Representations, 11 Theorems)
* **What it locks down**: Uses pure-integer character tables to verify the dimension-sum-of-squares identities of the four finite groups $O, I, 2O, 2I$ (such as $1^2 + 3^2 + 3^2 + 4^2 + 5^2 = 60$), the orthonormality of irreducible representations, the fact that in $I_h$ the $\ell = 2$ representation is the 5-dimensional irreducible $H_g$ while $\ell = 3$ decomposes as $G_u \oplus T_{2u}$ with no $T_{1u}$ (forbidding $2p$–$1f$ mixing), and that $2I$ possesses a unique 6-dimensional irreducible spinor representation $I_{5/2}$.
* **Plain-language meaning**: Machine proofs back the claim that the icosahedral quasicrystal naturally never splits the $3d$ orbitals into `2+3` the way a cube does, nor splits the $j=5/2$ magnetic-monopole sextet into `2+4`!

### Module 6: `MonopoleGauge.lean` ($U(1)$ Dirac Magnetic Monopole Gauge Equivalence, 5 Theorems)
* **What it locks down**: Locks down the exact invariance of the closed 2-face magnetic flux under $U(1)$ gauge transformations on the discrete spherical shell, and the equivalence condition that for integer magnetic charge $n_D \in \mathbb{Z}$ the phase difference across the Dirac string is $2\pi n_D$.
* **Plain-language meaning**: Provides a topological-algebraic guarantee of Dirac-string invisibility (`< 1e-13`) for the Dirac magnetic monopole and 2I sextet (`M-1`), the true 604/606 double-wall single-point portal (`A-7`), and the magnetic-monopole 3D wave-packet scattering animation (`A-8`).

---

## C.4 Theorem-by-Theorem Plain-Language Index of the Five Advanced Modules (v0.6–v0.9.2, 23 Rust Anchors, 35 Theorems/Lemmas)

These five modules cover the full advanced algebraic core, from quantum gravity and intrinsic dynamical Regge through the two-loop Higgs singlet to the conformal gravity shadow and the 4D Lorentzian chord / thimble; **below we list the theorems that map directly to Rust anchors and flag the auxiliary theorems in the same proof group**:

### Module 7: `QuantumGravity.lean` (v0.6, 192 Lines, 7 Rust Anchors, 19 Theorems/Lemmas)

| Theorem name | Mathematical essence (zero Mathlib / pure integers) | Plain-language meaning and the locked-down physical safeguard |
| :--- | :--- | :--- |
| **`bmv_semiclassical_phase_cancel`** | Any separable phase $\phi_{ab} = \alpha_a + \beta_b$ must satisfy $\phi_{LR} + \phi_{RL} - \phi_{LL} - \phi_{RR} = 0$ | Establishes that under semiclassical mean-field gravity, the BMV net entanglement phase of two diamonds is exactly zero ($\mathcal{C}_{\mathrm{SC}} \equiv 0$)! |
| **`bmv_interaction_phase_survives`** | The sum of quantum-branch phases with a nonseparable distance-interaction term must be nonzero (with an explicit witness) | Establishes that a gravitationally superposed geometry (Q4a) must develop nonzero BMV quantum entanglement! |
| **`pure_gaussian_symplectic_similarity`** | Symplectic similarity identity for pure Gaussian states satisfying $4 X P = I$ | Forces the symplectic eigenvalues of the pure-state Gaussian vacuum covariance matrix $(X, P)$ to equal exactly $\frac{1}{2}$! |
| **`symmetric_2x2_real_discriminant`** | The discriminant of the characteristic polynomial of any real symmetric $2\times 2$ matrix satisfies $(a - d)^2 + 4 b^2 \ge 0$ | Ensures that the Gaussian modular Hamiltonian and symplectic diagonalization always yield real eigenvalues and never produce imaginary ghost modes! |
| **`adm_ricci_peak_factorization`**<br>**`adm_ricci_peak_five_fourths`**<br>**`adm_ricci_peak_global_bound`** | Proves that for any $p \ge 0$, the polynomial factorization guarantees $\frac{p - 1}{p^5} \le \frac{256}{3125}$ and that equality holds uniquely at $p = \frac{5}{4}$! | Locks the global upper bound showing that the 3D ADM Ricci curvature peaks at $\psi_c^* = \frac{5}{4}$ in the bidirectional gravity loop (`B-3`) of Chapters 3 and 6! |
| **`spin2_helicity_45_and_90`** | Rotating a traceless symmetric tensor by $45^\circ$ ($\pi/4$) maps $+$ polarization to $\times$ polarization; a $90^\circ$ rotation flips the sign | Locks in that the 5V spin-2 graviton and the same-mesh speed-of-light lock (`A-2`) truly measure a spin-$2$ tensor wave, not a spin-$1$ vector wave! |


> **Anchor reconciliation**: Module 7's 7 Rust anchors point to 6 distinct theorem names (`pure_gaussian_symplectic_similarity` appears twice); in the table, `bmv_interaction_phase_survives` and `adm_ricci_peak_five_fourths` are auxiliary theorems in the same proof group and have no separate Rust anchors. Module 7 contains 19 theorems/lemmas; the remaining 11 are internal constructions and instances.

---

### Module 8: `ReggeGeometry.lean` (`v0.7`, 89 Lines, 4 Rust Anchors)

| Theorem name | Pinned Rust file | Mathematical essence and plain-language meaning |
| :--- | :--- | :--- |
| **`regular_tet_two_gram_det`** | `sim-geom/src/regge/simplex.rs` | Proves that for the regular tetrahedron the $2G$ matrix (diagonal entries 2, off-diagonal entries 1) satisfies $\det(2G) = 4$, locking the $3\times 3$ intrinsic Gram volume normalization! |
| **`regular_tet_schlafli_symmetry`** | `sim-geom/src/regge/simplex.rs` | Proves that the determinant of the symmetric matrix (diagonal $a$, off-diagonal $b$) is exactly $(a + 2b)(a - b)^2$, confirming the eigendecomposition of the symmetry variations of the regular tetrahedron! |
| **`two_wall_characteristic_identities`** | `cw6_double_wall_regge.rs` | Proves that the two energy-level characteristic roots of the double wall satisfy $\lambda_\pm^2 - \Delta V\lambda_\pm - 4(tc)^2 = 0$ and $\Delta V^2 + 16(tc)^2 = (\lambda_+ - \lambda_-)^2$, locking the discrete Csáki asymmetric radical expression! |
| **`whitney_tet_curl_annihilates_grad`** | `cw7_regge_collins_oneloop.rs` | Proves that the weighted sum of the tetrahedron's 6 constant integer curl vectors $c_0\dots c_5$ against the gradient differences of an arbitrary vertex potential $(f_0, f_1, f_2, f_3)$ is **exactly $(0, 0, 0)$**—locking the exact discrete de Rham identity of the dynamical Regge photon $S^{(1)}\mathrm{d}_0 \equiv 0 \equiv \Delta S^{(1)}\mathrm{d}_0$ directly at the integer level! |

---

### Module 9: `HiggsSinglet.lean` (`v0.8`, 84 Lines, 4 Rust Anchors)

| Theorem name | Pinned Rust file | Mathematical essence and plain-language meaning |
| :--- | :--- | :--- |
| **`convention_i_mass_matrix_identities`** | `cw8_higgs_inputs.rs` | Under $c^2 + s^2 = 1$, proves the Convention I inversion identities $M_{11} + M_{22} = m_h^2 + m_\sigma^2$ and $M_{11} M_{22} - M_{12}^2 = m_h^2 m_\sigma^2$, guaranteeing zero algebraic error in the mass inversion! |
| **`convention_i_tree_shift_and_cauchy_sign`** | `cw8_higgs_inputs.rs` | Proves $M_{11} - m_h^2 = (m_\sigma^2 - m_h^2) s^2$ and $(M_{11} - m_h^2) M_{22} - M_{12}^2 = (m_\sigma^2 - m_h^2) m_h^2 s^2$—a machine proof of why a heavy singlet gives a positive threshold shift while a **`95 GeV` light singlet necessarily gives a negative shift**! |
| **`convention_i_kappa_lambda_exact_cancellation`** | `cw8_singlet_beta.rs` / `cw8_higgs_inputs.rs` | Proves the cleared-denominator identity $v_\sigma c^2(c M_{11} - s M_{12}) + v s^2(c M_{12} - s M_{22}) = m_h^2(v_\sigma c^3 - v s^3)$—locking the exact cancellation of all terms containing $m_\sigma^2$ in the triple-Higgs coupling $\kappa_\lambda$! |
| **`o5_two_loop_beta_and_unitarity_identities`** | `cw8_singlet_beta.rs` / `cw8_singlet_rge.rs` | Proves the Convention I $O(5)$ two-loop symmetry-limit pure-integer locks `24+2 = 12+6+8 = 18+8 = 26` and `-312-20-16 = -60-30-144-72-42 = -204-80-64 = -348`, and that the $s$-wave scattering matrix (diagonal 6, 3; off-diagonal 2) has trace $7+2$ and determinant $7\cdot 2$! |

---

### Module 10: `RadionConformal.lean` (`v0.9`, 59 Lines, 4 Rust Anchors)

| Theorem name | Pinned Rust file | Mathematical essence and plain-language meaning |
| :--- | :--- | :--- |
| **`conformal_xi_six_eliminates_ghost_factor`** | `cw9_radion_spectrum.rs` | Proves that when $q = 6 p$ (i.e., $\xi = \frac{1}{6}$), $q^2 + 6 p(q - 6 p) g^2 = q^2$—proving by machine that the conformal gravity shadow is always ghost-free ($Z^2 \equiv 1$)! |
| **`conformal_radion_mass_matrix_det`** | `cw9_radion_spectrum.rs` | After clearing denominators, proves $(L^2 m_h^2)(L^2 m_\phi^2 + v^2 m_h^2) - (-L v m_h^2)^2 = L^4 m_h^2 m_\phi^2$, locking the exact determinant of the conformal Radion mass matrix! |
| **`trace_anomaly_low_energy_beta_matching`** | `cw9_radion_spectrum.rs` | Proves the low-energy threshold-matching integer locks $3\cdot 7 + 2 = 23$ (QCD $c_{gg}/\gamma \to \frac{23}{3}$) and $-33 + 16 - 63 = -80$ (QED $c_{\gamma\gamma}/\gamma \to \frac{80}{9}$; up to an overall sign convention, see CH10 §10.2.2 for details)! |
| **`extra_dim_radion_coupling_identities`** | `cw9_acoustic_universe.rs` | Proves the higher-dimensional gravity shadow normalization for $d_\perp \in \{1, 3, 6, 7\}$: $2(d_\perp + 2) N = d_\perp D$ (locking $\alpha^2 = \frac{1}{6}, \frac{3}{10}, \frac{3}{8}, \frac{7}{18}$)! |

### Module 11: `LorentzianChord.lean` (`v0.9.2`, 68 Lines, 4 Rust Anchors)

| Theorem name | Pinned Rust file | Mathematical essence and plain-language meaning |
| :--- | :--- | :--- |
| **`bianchi_ix_taub_potential_nonneg`** | `cw10_lorentzian_wdw_chord.rs` | Proves $u^4 - 4u + 3 = (u-1)^2(u^2+2u+3)$—the axisymmetric Taub shear potential of Bianchi IX is globally nonnegative, locking $V_{\mathrm{BIX}}\ge 0$! |
| **`dewitt_symplectic_wronskian_conservation`** | `cw10_lorentzian_wdw_chord.rs` | Proves $a_2 = w a_1 - a_0,\ b_2 = w b_1 - b_0 \Rightarrow a_1 b_2 - b_1 a_2 = a_0 b_1 - b_0 a_1$—the discrete second-order symplectic DeWitt conserved current (`Q_DW_drift = 1.155e-14`)! |
| **`halliwell_saddle_quartic_factorization`** | `cw10_lefschetz_thimble.rs` | Proves that the real and imaginary parts of the Halliwell saddle quartic vanish exactly, and that the real and imaginary parts of the saddle action simplify to $-6A^3$ and $6B^3$! |
| **`lefschetz_thimble_phase_invariance`** | `cw10_lefschetz_thimble.rs` | Proves that along the steepest-descent flow $u_x\dot x + u_y\dot y = -(u_x^2+u_y^2)$ and $v_x\dot x + v_y\dot y = 0$—the thimble phase does not oscillate (measured residual `<= 8.882e-15`)! |
