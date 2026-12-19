# Chapter 11: Drawing the Boundaries — Four Hard Walls, Seven No-Go Entries, and the 2027 Blind-Test Bets

The previous ten chapters have laid out the stage, the quantum ladder, and both high-energy routes. This chapter adds no new experiments. It does something equally important: it draws clear boundaries between what has been locked in by measurement, what we have ruled out ourselves, and what must wait for experiments between 2026 and 2035.

> **Learning objectives for this chapter**:
> 1. **Settling the four century-scale hard walls**: Draw a firm line—without confusing the two—between the hard boundaries that continuum physics has still not broken and the precise numbers produced by `e8-simulator`'s equivalent computable experiments (latest round: the symmetry-reduced 4D Lorentzian double line `QG-4A`/`QG-4B` of `v0.9.2` and the `OP-MPS-01` parent-group convergence diagnostic of `v0.9.3`).
> 2. **A full review of the "7-entry No-Go honor roll"**: Why do we call these 7 negative verdicts an "honor roll"? What self-deception and false-green trap does each one block (a false-positive result that looks like a passed test while the physics is distorted)? We also include the two additional negative results from `v0.9.2`/`v0.9.3` that are not counted among the 7, though we disclose them just as plainly.
> 3. **Route A vs. Route B + the Tier A / B / C check**: A standard checklist that lets open-source peers and reviewers see at a glance the distinction between "proved fact vs. falsifiable prediction vs. open hypothesis."
> 4. **The 2027 external-measurement blind-test bets (Roman Space Telescope $\times$ JUNO (Jiangmen Underground Neutrino Observatory) $\times$ HL-LHC (High-Luminosity LHC))**: How we build, at Rust compile time, a true blind-test vault that is proof against Feature Unification (`sim-oracle/blind-eval` plus a pure-Rust SHA-256 fingerprint lock) so that no one can secretly retune parameters to fit the answer afterward!

---

## 11.1 Plain Intuition: Why Write the Falsifications Down?

Every year, online and in the popular-science press, countless personal theories appear claiming to "unify the four forces at a stroke and solve dark matter and dark energy along the way." Mainstream physicists remain wary of such claims for two main reasons:
1. **Cherry-picking the approximations that suit them and never reporting negative results** (quietly adjusting a parameter when an experiment disagrees, or passing off a rough hand estimate as proof);
2. **Having no prediction that could make the theory fail** (whatever number the experiment measures, they can explain it away afterward).

Since its very first line of Rust code, `e8-simulator` has deliberately gone the opposite way: **whenever a measurement comes out against intuition, whenever a particle we had expected (like the `95 GeV` or `500 GeV` companion) is ruled out by an experimental bound or a stability condition, we do not merely report it truthfully: we turn it directly into an automated regression lock (Unit Lock / Audit Lock) and lock it into the codebase permanently!**

This chapter puts the four hard walls, the seven No-Go entries, and the 2027 blind-test bets in one place. It is also a list of boundaries.

### 11.1.1 Recap: Where Do We Stand?

If you are opening this chapter from the middle, the earlier material can be compressed into three blocks:

* **Chapters 1–4 and CH04B**: the three-layer regulator stage, the four mathematical engines, and the geometric interface of the double wall.
* **Chapters 5–8B**: Q1 single particles, Q2 classical condensates and solitons, Q3 the many-body vacuum and loops, Q4 quantum geometry; CH08B then pushes Q4 to the symmetry-reduced 4D Lorentzian double line.
* **Chapters 9–10B**: Route A's renormalizable singlet, Route B's warped Radion, and the OP-MPS-01 common-ancestry diagnostic of CH10B.

The four hard walls and seven No-Go entries that follow amount to a final accounting of this line of inference.


---

## 11.2 Settling the Four Century-Scale Hard Walls

At the frontier of theoretical physics, any framework that tries to connect discrete quantum geometry to the Standard Model and cosmology must confront four hard walls that have stood open for half a century. In `e8-simulator`, we set the **unresolved boundaries of traditional continuum physics** side by side with **the equivalent measurements already completed by this simulator**, and never blur the two:

| Four century-scale hard walls | Unresolved boundary of continuum physics | Equivalent computable experiments completed by this simulator (Tier A real code) | Clear answer or No-Go boundary from measurement |
| :--- | :--- | :--- | :--- |
| **Hard Wall 1: vacuum-energy self-tuning and $10^{-120}$ dark energy** | The $10^{-120}$ cosmological-constant fine-tuning problem and the 5D continuum bulk singularity remain unresolved | `cw6_double_wall_{regge,cavity}` (5-cell and 3D $D_6$ double-wall cavity × Layer 3 Regge joint relaxation) | Discrete Csáki asymmetric self-tuning: positive transitions can be screened, negative transitions cannot be screened passively (No-Go #3; full $p_L$, $\eta$ values in the next section). |
| **Hard Wall 2: baryon asymmetry $\eta_B$ and the CMB perturbation spectrum** | The full CMB perturbation spectrum ($n_s \approx 0.965$ <!-- num-ok -->) and the baryon asymmetry $\eta_B \approx 6.1\times 10^{-10}$ <!-- num-ok --> from the Standard Model electroweak sphaleron bubble-wall transport equations remain uncomputed | `cw6_chiral_quench` (true $16V$ double-wall CP quench) and `cw8_d6_fopt` (0D→1D→3D FOPT) | We have verified the microscopic CP quench and 3D bubble-wall diagnostics; strong supercooling and the LZ bottleneck remain (No-Go #7), but we do not claim to have computed the full $\eta_B$; details in the next section. |
| **Hard Wall 3: the many-to-one identification limit of higher-dimensional projections** | The cosmic expansion history $(w_0, w_a)$ alone fundamentally cannot distinguish a higher-dimensional double wall from a 4D quintessence field; cross-channel measurements in 2026–2035 must decide | `cw7_dynamic_tower_rge`, `cw9_radion_spectrum`, `cw9_acoustic_universe`, `cw8_sm_bsm_scan` | Locked down the joint fingerprint of the two UV islands and the two high-energy routes; the $M_{\mathrm{PS}}$ common-ancestry diagnostic appears in CH10B, and the numerical summary is in the next section and in Chapters 7, 9, and 10. |
| **Hard Wall 4: the 4D Lorentzian sign problem, one-loop Collins, and the electroweak hierarchy** | The **unrestricted full-degree-of-freedom** 4D Lorentzian sign problem, 4D Pachner topology flips, the inhomogeneous Dirac constraint-algebra anomaly, the 4D continuum second-order phase transition, and the $v/M_P \sim 10^{-16}$ electroweak/warp-scale gap remain open frontiers | `cw5_regge_ensemble`, `cw7_regge_collins_oneloop`, `cw10_lorentzian_wdw_chord` × `cw10_lefschetz_thimble` | We have completed 4D Lorentzian double-line tests in symmetry-reduced Minisuperspace, but the unrestricted full-degree-of-freedom frontier remains open; FLT deep-tunneling instability and related results appear in CH08B, the next section, and CH10B. |


> **Additional diagnostics beyond the four walls**: The v0.9.3 OP-MPS-01 is a parent-group ancestry test of Route A; its summary, tables, and open subtopics appear in §11.3.1 and CH10B. This section does not repeat the numbers.

> **Data provenance**: This is a summary chapter; every restated number can be traced to an original table and a rerun command in an earlier canonical chapter. The main sources are `results/w3b_c1_window_probe`, `results/w8_1–w8_4`, `results/w9_1_radion_and_acoustic`, `results/cqg_quantum_gravity`, `results/w4b_quantum_bounce`, `results/w7_2_regge_ensemble`, and `results/w10_1_lorentzian_4d_qg`. Table-by-table numbers and rerun entry points are in the individual chapters and Appendix A.

---

## 11.3 Reviewing the Seven No-Go Entries

In the open-source documentation and future papers of `e8-simulator`, the following **7 measured negative conclusions, all written into unit locks**, form our boundary list:

### No-Go #1: The 4D Photon Caliper and Pisot Lock (`C-1`), the C-1 Smooth and Stochastic Window Probes (`B-6`), and the Deterministic Soft-Window No-Go (`cw3_c1_window_probe.rs`)
* **Original expectation**: Replacing the cut-and-project hard window `HardStep` with smooth radial weights (`Cos2` / `Gauss`) would easily wipe out the Pisot discrete scale invariance (DSI).
* **Measured outcome**: Imposing deterministic radial weights on a fixed hard-cut point cloud instead breaks light-speed traversal through the 6D Galois anticorrelation effect (`Cos2-A / Gauss` global $< 0.72$ <!-- num-ok -->), and the rigid wall `Cos2-B.5` even drives the wavefunction renormalization $Z_E$ through zero into negative values, producing a spurious negative speed of light!
* **The real way out**: Only by switching to an unweighted "stochastic probability-acceptance window ensemble average" can one truly reduce the geometric DSI (`6.11% -> 1.77%`) and spectral DSI (`14.36% -> 5.91%`) by $3.4\times / 2.4\times$ <!-- num-ok --> while keeping `max_div < 1e-14`.

### No-Go #2: The True 604/606 Double-Wall Single-Point Portal (`A-7`) and the Multipoint Bare Cross-Wall Portal Gauge No-Go (`cw2_gauge_higgs.rs`)
* **Original expectation**: Connect a few extra cross-wall tunneling edges at random between two parallel quasicrystal branes to model a double-wall universe's interaction.
* **Measured outcome**: As soon as a bare portal without gauge links connects two or more spatially separated vertices, the cross-wall closed loop immediately bypasses the $L$-brane $U(1)$ gauge transformation, destroying the string invisibility of the internal Dirac magnetic monopole!
* **The real way out**: We proved rigorously that only the **single-point core wedge-sum portal ($B^3 \vee B^3$)**, gauge-singlet portals, or cross-wall edges carrying a full covariant Wilson line can coexist with internal magnetic-charge quantization.

### No-Go #3: The `v0.7` Hard Wall 1 Discrete Csáki Asymmetric Self-Tuning No-Go (`cw6_double_wall_regge.rs`)
* **Original expectation**: Dynamical stretching of the double-wall separation would unconditionally screen every vacuum-energy transition on the $L$ wall, relieving the cosmological-constant problem.
* **Measured outcome**: Positive transitions ($\Delta V > 0$) do receive strong screening (5-cell `eta = 0.120678`), but once we switch to the **negative transition ($\Delta V < 0$)** of genuine symmetry breaking, the lowest-energy state immediately collapses back to the deeper $L$ wall (`p_L = 0.988339`, `eta = 0.893657`; $D_6$ `p_L_gs = 0.998658`), and screening fails completely! This precisely reproduces the well-known Csáki–Erlich–Grojean–Hollowood self-tuning No-Go of higher-dimensional brane cosmology.

### No-Go #4: The `v0.7` Hard Wall 4 Fixed-Topology Short-Chain Regge HMC Statistical-Noise Limit (`cw7_regge_collins_oneloop.rs`)
* **Original expectation**: Dynamical Regge edge-length fluctuations would push down the one-loop Collins anisotropy of the static `D6` even further.
* **Measured outcome**: On 120 autocorrelated fixed-topology HMC samples, with a scalar wave packet in flat background coordinates, finite-sample statistical fluctuations and coordinate–metric mismatch reach $O(0.1)$, causing the dynamical anisotropy ratio to rise instead (`D6`: `15.079 / 12.421 / 22.158`), far above the pure 1-loop signal at $g_{\mathrm{loop}} = 0.4$ (`4.54e-5 / 5.53e-5`). We record this scale separation faithfully and do not dress statistical noise up as a success.

### No-Go #5: The `v0.8` Two-Loop $O(5)$ Spurious UV Fixed-Point Interception (`cw8_singlet_rge.rs`)
* **Original expectation**: Screen the two-loop RGE survival region with the traditional, simple perturbativity criterion $|\lambda| < 4\pi$.
* **Measured outcome**: In the `v0.8` measurement tables we caught several large-coupling points sitting oddly near `11.80` and slipping under $4\pi$ to pass — these are in fact the **unphysical pseudo-fixed point** of the $O(5)$ two-loop truncation, $\lambda_{\mathrm{FP}} = \frac{26\times 16\pi^2}{348} = 11.7981 < 4\pi$ <!-- num-ok -->!
* **The real way out**: Adopt Convention I's exact tree-level $s$-wave scattering-matrix unitarity criterion ($a_0^{\max} \le 0.5$); in the 3D Sobol scan it trims `+pert_pass (36.6577%)` down to `+unitarity_pass (23.7793%)`, excluding every spurious perturbative solution.

### No-Go #6: The `v0.8` `95 GeV` and `500 GeV` Higgs Companions Are Both Ruled Out (`cw8_ewpo_sobol.rs`, `cw8_sm_bsm_scan.rs`)
* **Original expectation**: Test whether the `95 GeV` light-resonance anomaly, long watched at the LHC, and the `500 GeV` mixed-state companion can survive in this framework.
* **Measured outcome**:
  * **Both `95 GeV` routes die**: The $\mathbb{Z}_2$-breaking branch must yield a negative tree-level shift $\Delta\lambda_{\mathrm{tree}} < 0$ because $m_\sigma < m_h$ (Cauchy interlacing, locked by `HiggsSinglet.lean`), and the $2{,}048$-point Sobol scan yields `0` survivors; the $\mathbb{Z}_2$-conserving branch violates the $T = 0$ global electroweak vacuum condition (which requires `m_sigma > 114.34 GeV` <!-- num-ok -->);
  * **The `500 GeV` broken mixed state is out**: It passes the indirect $\mu_H$ and EWPO constraints, but after the `v0.8.1` refinement, its direct di-Higgs resonance cross section reaches **`55.95222 fb`** (more than $2.2\times$ <!-- num-ok --> the `25.0000 fb` bound), so `direct_lhc_pass = false` and it is cleanly eliminated!

### No-Go #7: The `v0.8` $\mathbb{Z}_2$ Strong-Portal Dark-Matter LZ Exclusion and Strong-Supercooling Trapping (`cw8_fopt_potential.rs`, `cw8_d6_fopt.rs`)
* **Original expectation**: Obtain "strong first-order electroweak phase transition + dark matter + baryogenesis" all at once among the singlet points surviving in `v0.8`.
* **Measured outcome**:
  * The TeV breaking survivor branch (`750 / 1000 GeV`), whose mass-matrix determinant is positive and forces $\lambda_{h\sigma}^2 < \lambda_h\lambda_\sigma$, has no tree-level phase-transition ridge at all (`NO_STRONG_FOPT`);
  * The only $\mathbb{Z}_2$ golden window that gives strong $v_c/T_c$ (`118–122 GeV`: `2.2696 / 1.6112 / 1.1247`) runs into two walls at once: (1) its 1D nucleation action `S3/T = 739.2012..10867.2715 >> 140.0000` falls into **strong-supercooling vacuum trapping** (only the weak point `125 GeV` reaches `S3/T_n = 140.0000`, `v_n/T_n = 0.5414`); (2) if it is to make up all the dark matter, its nucleon scattering cross section **`2.120362e-43 cm^2`** exceeds the LZ bound **`1.335055e-47 cm^2`** by more than a factor of $10^4$ (`lz_pass = false`)!

*(Plus the **architectural-fork guardrail** established in Chapter 10: Route A `v0.8` desert singlet vs. Route B `v0.9` dimension-$5$ warped Radion EFT are strictly mutually exclusive and cannot be mixed!)*

### 11.3.1 Additional Negative Results (Two Guardrails Beyond the 7-Entry Honor Roll)

* **The `v0.9.2` FLT (2017) deep-tunneling perturbative instability (`QG-4B`)**: In the deep-tunneling creation region ($q_0 < 3.0$), the inverse-Gaussian perturbative instability faithfully yields $w_{\mathrm{damp}} < 0$; it only returns to zero after crossing the classical throat ($q_0 = 3.50$) and entering the unitary bounce. This result is stated openly in the module notes, the CHANGELOG, and the Chapter 8 continuation (`CH08B`); we do not turn it into a false positive.
* **The `v0.9.3` exact tree-level $O(5)$ parent-group convergence No-Go (`OP-MPS-01`)**: Two-loop RGE measurements show no tree-level equal-weight intersection for $(\lambda_h, \lambda_{h\sigma}, \lambda_\sigma)$ at $M_{\mathrm{PS}}$ (best `rel_spread_O5` `0.03375`–`0.05216`); an "even smaller gap" without a scale ceiling only falls in the trans-Planckian region $\mu > M_P$ (excluded). We archive this as a research problem ready to be taken up (`OP-MPS-01`, see `CH10B`) rather than tuning parameters to force a fit.

---

## 11.4 The 2027 External Blind-Test Bets and the True Compile-Time Blind-Test Vault

Whether a theoretical-physics simulator can ultimately cross from "a fun computational playground" into "serious natural science" depends on whether it dares to **sign an immutable blind-test prediction before nature draws its numbers, and then wait for real instruments to judge it**!

### 11.4.1 Four Cross-Channel Falsifiable Battlegrounds (2026–2035)

| External experiment and timeline | Locked prediction values and model branch | What measurement would falsify this branch outright? |
| :--- | :--- | :--- |
| **1. Roman Space Telescope**<br>*(public survey begins in 2027)* | • **Parameter-free Pisot logarithmic-periodic frequency**: if a residual $D_6 \to H_3$ modulation exists in the matter power spectrum $P(k)$, its logarithmic angular frequency is strictly locked at **`omega_log = 13.057005`** ($2\pi / \ln\phi$);<br>• Dark-energy equation of state $(w_0, w_a)$ and the cold dense mirror dark-matter microlensing distribution | If, within its sensitivity, an upper bound far below the prediction is placed on $\omega_{\log} = 13.057005$ and on the amplitude associated with the double wall, the primordial logarithmic-periodic imprint of $D_6$ at observable scales is directly excluded (a quantitative lower bound on the $P(k)$ modulation amplitude must still be derived before this prediction can become a comparable experimental threshold) |
| **2. JUNO (Jiangmen Underground Neutrino Observatory)**<br>*(first wave of solar-angle and mass-ordering results, 2026–2027)* | • The early benchmark [P4] prediction from `PS-3` for the mixing angle, archived through `sim-oracle` (with the NuFIT 6.0 error benchmark), and the normal/inverted mass-ordering check | If JUNO locks $\sin^2\theta_{12}$ at sub-percent precision into a range significantly deviating ($> 3\sigma$) from the `PS-3` prediction, the `PS-3` flavor-symmetry sub-hypothesis is out on the spot! |
| **3. LHC Run-3 full dataset & HL-LHC**<br>*(2026–2035)* | • **Route A**: in $m_\sigma \in [750, 1500]\,\mathrm{GeV}$, the razor hyperbola $m_\sigma\lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ <!-- num-ok --> with its ultra-narrow $hh/ZZ$ double peak (`width_ratio ≈ 0.01`; the `v0.9.3` diagnostic extends the scan to `2000 GeV`);<br>• **Route B**: the $\xi = \frac{1}{6}$ conformal-gravity shadow's pure di-gluon dominance (`BR(jj) > 96.9%`): `1000 GeV` is `ZZ`-dominated (`1.076686 TeV`), while `1500–3000 GeV` flips to $\gamma\gamma$ dominance (`1.514867–2.671603 TeV`) | If HL-LHC sweeps the $750\text{--}1{,}500\,\mathrm{GeV}$ narrow $hh/ZZ$ double peak completely empty, Route A's TeV collider hunting ground retreats to the high-energy/$M_{\mathrm{PS}}$ region; if no $\gamma\gamma$ resonance is seen at $1\text{--}3\,\mathrm{TeV}$ and the lower bound is pushed higher, the Route B conformal-gravity shadow is squeezed further |
| **4. Future top-quark threshold scans (FCC-ee = Future Circular Collider electron–positron stage) & Hyper-K (Hyper-Kamiokande neutrino experiment) / PSI-ILL (ultracold-neutron short-range gravity tests)** | • **Route A's superheavy triple-duty bridge ($M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$)**: requires $(m_t, \alpha_s)$ to lie below the critical line of external Table 3b in `results/w8_2_sm_bsm_scan/tables.txt` ($\alpha_s = 0.1180 \implies m_t < \mathbf{172.175901}\,\mathrm{GeV}$; $\alpha_s = 0.1189 \implies m_t < \mathbf{172.501843}\,\mathrm{GeV}$);<br>• Island 2's wall width `84–117 l_P` sits right against the PSI/ILL short-range neutron-scattering frontier `80.9 l_P` <!-- num-ok --> | If future precision top-quark measurements lock $m_t > 172.8\,\mathrm{GeV}$ with $\alpha_s \le 0.1180$ <!-- num-ok -->, the $M_{\mathrm{PS}}$ singlet can no longer preserve absolute vacuum stability! |

### 11.4.2 The Engineering "Ultimate Anti-Cheating Line of Defense": The True Compile-Time Blind-Test Vault (Gate 3)

In many large scientific collaborations, "blinding" is just a verbal agreement: "please don't peek at the real data yet." But in `e8-simulator`, we write blinding directly into a **hard-isolation constitution enforced at the Rust compiler level (Gate 3: preventing Feature Unification contamination)**.

1. **The blind-test vault is locked inside the `sim-oracle` optional feature `blind-eval`**:
   `crates/sim-oracle/Cargo.toml` defines `[features] blind-eval = []` (**absolutely off by default**). Every external experiment target value and scoring function that has not yet been revealed, or that awaits blind-test comparison, is wrapped in `#[cfg(feature = "blind-eval")]`.
2. **`sim-search` (all 37 physics suites) is made completely "blind" to the blind-test target values at compile time**:
   Across the whole workspace, `sim-search`, `sim-geom`, `sim-fields`, and `sim-core` are **strictly forbidden** from enabling `blind-eval`! Because a Cargo workspace is built as one unit and carries a "Feature Unification" risk (if one dependency enables a feature, other crates in the same build may inadvertently have it enabled too), our automated gate, Gate 3, enforces **four independent locks**:
   * Static scanning confirms that outside `sim-cli`, no place in the repository mentions enabling `blind-eval`;
   * An independent build `cargo check -p sim-search --all-targets` (ensuring a complete build without relying on `blind-eval`);
   * A feature-free test `cargo test -p sim-oracle` (ensuring no blind-test code is compiled in when the vault is unopened);
   * Only the outermost thin shell `sim-cli` may legally enable `sim-oracle/blind-eval`, and it carries a built-in pure-Rust **SHA-256 blind-test fingerprint lock** (`sim-cli verify-blind-fingerprint`) that signs an immutable hash fingerprint over all model predictions before the official opening of the vault!

This means: **none of the 37 indexed experiments and parameter scans from Chapter 1 to Chapter 10 (plus the `v0.9.3` `OP-MPS-01` diagnostic) can "possibly" peek at the blind-test answers for fine-tuning — not even at the compiler level!**

---

## 11.5 The Project-Wide Three-Tier Checklist (Tier A / B / C)

In the future, whether you post in the community, make a research documentary, or submit to a mainstream journal, keep this three-tier checklist at hand so that experts in any field can check the evidence level and domain of applicability at a glance:

* **Tier A (measured numbers and machine-proved facts)**:
  * All 37 pure-FP64 Rust experiments (reproducible in one click from 29 `.toml` files) + the `v0.9.3` additional diagnostic `OP-MPS-01` (`crates/sim-search/examples/cw8_mps_o5_probe.rs` → `results/w8_4_mps_o5_probe/tables.txt`, 1 fast lock);
  * 25 centralized numerical audit locks and 4 sparse-difference audit locks;
  * 11 modules (100 theorems/lemmas) / 45 Lean 4.36.0 Rust anchors with zero Mathlib, zero `sorry`, zero `native_decide`;
  * All 7 No-Go entries and negative boundaries (including the `v0.9.2` FLT deep-tunneling instability and the `v0.9.3` `OP-MPS-01` tree-level $O(5)$ No-Go).
* **Tier B (conditional predictions falsifiable by real experiments)**:
  * Route A's TeV razor corridor ($750\text{--}1500\,\mathrm{GeV}$; the `v0.9.3` diagnostic scan extends to `2000 GeV`) and the $M_{\mathrm{PS}}$ critical line $m_t^{\max}(\alpha_s)$;
  * Route B's $\xi = \frac{1}{6}$ conformal-gravity shadow: its high-energy $\gamma\gamma$ / $jj$ spectrum;
  * The 2027 Roman ($\omega_{\log} = 13.057005$) and JUNO cross-channel blind-test fingerprints.
* **Tier C (higher-dimensional conceptual North Star and explicit open blanks)**:
  * Still unresolved: the $10^{-120}$ cosmological-constant fine-tuning, the $v/M_P$ electroweak and warp-scale gap, the unrestricted full-degree-of-freedom 4D Lorentzian nonperturbative path-integral sign problem, 4D Pachner topology flips, the full transport equations for the baryon asymmetry $\eta_B$, and the complete thermal-history abundance $\Omega_{\mathrm{DM}} h^2$ and $\Delta N_{\mathrm{eff}}$ of $R$-wall dark matter;
  * The two subtopics of `OP-MPS-01`: whether the Pati–Salam 1-loop threshold spectrum can precisely generate the `rel_spread_O5` gap of `0.03375`–`0.05216`, and the unknown higher-dimensional protection rule.

---

## 11.6 Self-Check After Reading This Chapter

1. **Why is the "7 No-Go" list, instead, the project's most valuable asset?** — Because each No-Go is a real physical restriction we caught by refusing false green, refusing to tune thresholds to fit, and using pure double-precision measurement (such as discrete Csáki asymmetry, the two-loop $O(5)$ pseudo-fixed point, the `95/500 GeV` exclusion, the 120-sample statistical-noise limit, and the `v0.9.2`/`v0.9.3` additional FLT deep-tunneling instability and `OP-MPS-01` tree-level $O(5)$ gap). Together they directly prove that this is a self-correcting scientific tool, not a confirmation-bias toy.
2. **Why go to the trouble of "compile-time blind-test isolation (Gate 3)" instead of merely promising not to peek?** — Through Cargo feature isolation and an independent `cargo check -p sim-search`, Feature Unification is eliminated at the compiler level, so no search suite can access `blind-eval` target values at all, and `sim-cli`'s SHA-256 fingerprint then locks in the predictions made before the draw.
3. **After 2027, which sets of experimental data can deliver a hard verdict on our model?** — The Roman Space Telescope (testing $\omega_{\log} = 13.057005$ and dark-matter structure), JUNO (testing the `PS-3` neutrino mixing angles), LHC Run-3 / HL-LHC (directly adjudicating Route A's `750–1500 GeV` narrow peak vs. Route B's conformal-gravity shadow $\gamma\gamma$), and future precision top-quark measurements (adjudicating the $M_{\mathrm{PS}}$ triple-duty critical line $m_t^{\max}(\alpha_s)$); the `v0.9.3` `OP-MPS-01` has also archived the $M_{\mathrm{PS}}$ parent-group ancestry as an internal calculation problem that can be handed off.

> **Part IV conclusion and Part V preview (Chapter 12)**: All of the simulator's physical theories, mathematical engines, four-rung quantum battles, two-route collisions, and scientific boundaries have now been fully laid out! The final main chapter (**Chapter 12: *Let the Program Prove Itself — Zero-Dependency Engineering Discipline and Lean 4 Formalization***) will lift the hood and show how pure Rust and Lean 4 keep this vast system spanning 37 experiments sealed tight, so that any engineer can get safely up to speed and start contributing to open source within 2 minutes!
