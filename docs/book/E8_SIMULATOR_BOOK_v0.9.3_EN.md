# Regulators, Wavefunctions, and the Geometric-Frequency Universe: A Complete Mathematical and Physical Manual with Machine-Checked Algebraic Invariants in Lean 4 for `e8-simulator` (`sim-v0.9.3`)

> English edition. This single file is assembled by `scripts/make_book_single.py --lang en` from `docs/book/en/src/` in the order of `SUMMARY.md` (preface + reading map + frontispiece + 12 chapters + 3 standalone supplements/continuations (`CH04B` / `CH08B` / `CH10B`) + 4 appendices). Chapter source files and the HTML edition live under `docs/book/en/`.

---

## Contents

- Preface: How an Afternoon Chat Grew into an Open Laboratory
    - 1. From "Writing a Paper" to "Building a Laboratory"
    - 2. Human–AI Collaboration Is Not Magic but Discipline
    - 3. Not a Theory of Everything, but an Invitation to an Open Laboratory
    - 4. Acknowledgments
- Reading Map: Three Shortcuts, Prior Research, and a Quick Code Reference
    - 1. Three Reading Shortcuts by Audience
    - 2. Cross-Reference Table of Prior Public Research (Sources of Benchmark Constants and Earlier Preprints Mentioned in the Text)
    - 3. Experiment Code Quick Reference (for Quick Lookup, Not for Reading Straight Through)
    - 4. Engineering Codes and Plain-Language Equivalents (Check Here First When Stuck)
- The Grand Frontispiece Formula: The Underlying Laws of This Simulated Universe
- **Part I: Overview and the Unified Mathematical Language**
  - Chapter 1: General Overview — The Unified Worldview of "Regulator $+$ Wavefunction" and the Four-Rung Quantum Ladder (Q1–Q4)
    - 1.1 Why This Book? — First, Separate the Actors from the Stage
    - 1.2 The First Half: What Is a "Canonical Regulator"?
      - 1.2.1 Plain-Language Intuition: Why Can't We Cut the Universe into LEGO Bricks (Cubic $\mathbb{Z}^3$)?
      - 1.2.2 Key Clarification: The Regulator Is *Not* a Rigid Solid Aether Lattice!
      - 1.2.3 The Three-Layer Regulator Geometric Base (Layer 1 $\to$ Layer 2 $\to$ Layer 3)
    - 1.3 The Second Half: Correct Quantization — Taking the Four-Rung Quantum Ladder (Q1–Q4) Apart
      - 1.3.1 Rung One (Q1): The Single-Particle Wavefunction
      - 1.3.2 Rung Two (Q2): Semiclassical Condensates and Background Fields — "The Coherent Chorus of a Huge Number of Bosons"
      - 1.3.3 Rung Three (Q3): Second-Quantized QFT — "Many-Body Vacuum, Virtual-Particle Loops, and Running Couplings"
      - 1.3.4 Rung Four (Q4): Quantum Geometry and Spacetime Superposition — "Even the Stage Itself Undergoes Quantum Fluctuations!"
    - 1.4 Three Absolutely Unbreakable "Anti-Layer-Mixing Iron Laws"
      - Iron Law One: $\psi_c(\mathbf{x})$ Is a "Ruler (Regulator Layer 2)", Never a "Wavefunction (Q1)"!
      - Iron Law Two: The Higgs Field's "One-Way Cross-Rung Pipeline (Q3 $\to$ Q2 $\to$ Q1)"
      - Iron Law Three: A Strict Split Between the Two High-Energy Routes — "Route A (`v0.8` desert singlet)" vs. "Route B (`v0.9` warped gravity shadow)"
    - 1.5 The Scientific-Honesty Firewall: Tier A / Tier B / Tier C and "7 Honest No-Gos"
    - 1.6 Chapter Summary and a Look Ahead to Chapter 2
  - Chapter 2: Overview of the Unified Mathematical Language — The Four Mathematical Engines Shared Across the Simulator
    - 2.1 Panoramic View: How Do the Four Mathematical Engines Attach to the Three-Layer Regulator?
    - 2.2 Engine One: Discrete Exterior Calculus (DEC) — The Art of Doing Calculus Without Coordinate Axes
      - 2.2.1 Plain-Language Intuition: Return Each Physical Quantity to Its Natural Home
      - 2.2.2 Topological Derivatives: $\mathrm{d}_0, \mathrm{d}_1$ and the Identity $\mathrm{d}_1\mathrm{d}_0 \equiv 0$ That Never Breaks
      - 2.2.3 Where Does the Geometric Ruler Live? — The Hodge Star ($\star_0, \star_1, \star_2$)
      - 2.2.4 The Discrete Laplacian and the Numerical Pitfall of the "Symmetric Similarity Transform"
    - 2.3 Engine Two: Sparse Linear Algebra, Chiral Halving, and Real-Time Spectral Evolution
      - 2.3.1 Why Must We Move from Dense Matrices to a Zero-Dependency Sparse Engine (`sim-fields::sparse`)?
      - 2.3.2 Zero-Allocation Chebyshev Real-Time Evolver (`chebyshev.rs`) — Why Can Time Reversal Be Accurate to $10^{-14}$?
      - 2.3.3 Chiral Dimension Halving ($4V \to 2V$) and the Lean 4 Proof
    - 2.4 Engine Three: Symplectic Geometry and Gaussian Vacuum States (How Do We Compute the Q3 Quantum Entanglement Entropy?)
      - 2.4.1 Plain-Language Intuition: Picture the Vacuum as a Three-Dimensional Spring Mattress Made of $V$ Balls Connected by Springs
      - 2.4.2 Two Magic Matrices $(X, P)$ Package the Entire Infinite-Dimensional Vacuum State
      - 2.4.3 Cut Out a Ball (Subregion $A$) $\implies$ Williamson Symplectic Spectrum $\implies$ Entanglement Entropy and the Area Law!
    - 2.5 Engine Four: Purely Intrinsic Simplicial Calculus and Manifold Updates (Throw Away $(x, y, z)$ Completely!)
      - 2.5.1 Manifold Exponential Updates: Why Can't We Just Add and Subtract for $SU(2)$ or Edge Lengths?
      - 2.5.2 From 6 Edge Lengths to Tetrahedron Geometry: A Conceptual Picture
      - 2.5.3 P1 FEM and Whitney 1-Forms: An Architecture Index
    - 2.6 Summary Table of This Chapter's Code, Lean 4 Anchors, and Audit Locks
    - 2.7 Self-Check After Reading This Chapter (4 Sentences to Confirm You Really Get It!)
- **Part II: Three-Layer Regulators — The Scale-Free Spacetime Geometry Skeleton**
  - Chapter 3: Regulator Layers 1 & 2 — From the 6D $D_6$ Quasicrystal Cut-and-Project to the Spatially Varying ADM Conformal Ruler
    - 3.1 Plain-Language Intuition: How Do We Build a Perfect 3D Scaffold That Has No Directional Bias and Never Collapses into a Sheet?
    - 3.2 Unified Mathematical Derivation (Part 1): $D_6 \to H_3$ Cut-and-Project, Pisot Self-Similarity, and Group-Theoretic Properties
      - 3.2.1 The 6D $D_6$ Lattice and the Orthogonal Decomposition $\mathbb{R}^6 = E_\parallel \oplus E_\perp$
      - 3.2.2 Pisot Golden-Ratio Self-Similarity and $\omega_{\log} = 13.057005211$
      - 3.2.3 Group-Theoretic Properties: Why Can $I_h / 2I$ Push Rotational Error from $O(a^2)$ Down into $O(a^4)$?
    - 3.3 Unified Mathematical Derivation (Part 2): The Layer 1 Uniform SPD Strain Metric ($g = S^2$)
      - 3.3.1 Why Can We Not Simply Stretch Physical Space? — The Contravariant Window $S^{-1}$ and Conversion Laws
      - 3.3.2 Historical Compatibility and the Standard Conversion Laws (`Conformal` vs. `Diagonal`)
    - 3.4 Unified Mathematical Derivation (Part 3): The Layer 2 Spatially Varying ADM Conformal Ruler and the Dual-Dimension Discrete Weyl
      - 3.4.1 The Conformal Factor $\psi_c(\mathbf{x})$, Discrete 3D Ricci Curvature, and Geometric-Mean Conductance
      - 3.4.2 The Dual-Dimension Exact Discrete Weyl Identity (a Single Pure-Integer Formula Covers 4D $\xi_4 = \frac{1}{6}$ and 3D $\xi_3 = \frac{1}{8}$ at Once!)
      - 3.4.3 Bidirectional Variable-Coefficient Planck Stiffness (the `B-3` Closed-Loop Upgrade)
    - 3.5 Rust Engineering: A Fully Flat, Zero-Allocation Voronoi Engine
    - 3.6 This Chapter's Lean 4 Formalization Anchors, Automated Locks, and Honest Boundaries
      - 1. Lean 4.36.0 Machine-Proved Anchor Cross-Reference
      - 2. Honest Scientific Boundaries (Tier A Implementation vs. Physical Limitations)
    - 3.7 Self-Check After Reading This Chapter
  - Chapter 4: Regulator Layer 3 — Purely Intrinsic Dynamical Regge Simplex Geometry and Exact Discrete de Rham
    - 4.1 Plain-Language Intuition: Sewing the Ruler into the Fabric — A "Paper Universe" with No External Coordinates
      - Where Is Curvature Hidden? — The Deficit-Angle Intuition of Cutting Out a Slice of Pizza and Gluing It Back Together
    - 4.2 Unified Mathematical Derivation (Part 1): $3\times 3$ Gram Geometry of a Single Tetrahedron and Subtraction-Free Dihedral Angles
      - 4.2.1 Fixing the Local Edge Ordering and the $3\times 3$ Intrinsic Gram Matrix $G_\sigma$
      - 4.2.2 One Matrix, Two Uses: The Inward-Normal Gram Matrix $M_\sigma = \mathrm{Expand}(G_\sigma^{-1})$
      - 4.2.3 Subtraction-Free, 53-bit Full-Precision `atan2` Dihedral Angles
      - 4.2.4 Exact Partial Derivatives in One Pass and the Schläfli Identity Self-Check
    - 4.3 Unified Mathematical Derivation (Part 2): Canonical Pulling Triangulation and Construction of a 3D Manifold Complex
      - 4.3.1 Why Does Ordinary Delaunay Triangulation Fail on $\mathbb{Z}^3$ and $D_6$?
      - 4.3.2 Edelsbrunner's Canonical Pulling Triangulation
      - 4.3.3 Measured Construction Benchmarks (the `sim-v0.7.0` Golden-Lock Acceptance Table)
    - 4.4 Unified Mathematical Derivation (Part 3): The Regge $+ R^2$ Action and the Exact, Term-Complete 4-Pass Adjoint Gradient
      - 4.4.1 Logarithmic Edge Lengths $\sigma_e = \ln\ell_e$ and Stabilizing the Euclidean GHP Cliff
      - 4.4.2 Exact, Term-Complete $O(T)$ Analytic Gradient via 4-Pass Adjoint
    - 4.5 Avoiding the "Negative $\star_1$ Trap" of Dynamic Meshes: Intrinsic Positive-Definite $P_1$ FEM and the Whitney $1$-Form
    - 4.6 This Chapter's Rust Modules, Lean 4 Anchors, and Honest Scientific Boundaries
      - 1. Code and Formalization Anchor Cross-Reference
      - 2. Honest Scientific Boundaries (What Layer 3 Has Achieved vs. What It Has Not)
    - 4.7 Self-Check After Reading This Chapter
  - Chapter 4 · Supplement (Closing Part II): Why Is It Called `e8-simulator`? A Complete Geometric Map From the $E_8$ Root Lattice to the "Double-Wall Universe"
    - 4B.1 Plain-Language Intuition: Why Is This Project Called `e8-simulator`, and Why Is One Wall Not Enough?
      - 4B.1.1 Why Start from $E_8$ and End Up at 3D $D_6 \to H_3$?
      - 4B.1.2 What Is a "Double Wall"? — A Higher-Dimensional Sandwich Between Two Branes
    - 4B.2 Unified Mathematical Language: $E_8$ Root-Lattice Decomposition, the Single-$E_8$ Bottleneck, and the Parallel Double Boundary $E_8^{(1)} \oplus E_8^{(2)}$
      - 4B.2.1 Exact Root Decomposition of a Single $E_8$ and the $176$ "Glue Roots"
      - 4B.2.2 Why a Single $E_8$ Is Not Enough: The Parallel Double Boundary $E_8^{(1)} \oplus E_8^{(2)}$
      - 4B.2.3 Unified Mathematical Formulation of the Double-Wall System (the Block-Matrix Skeleton from $2V$ to $16V$)
    - 4B.3 The Five Roles the Double Wall Plays in the Second Half of the Book (Map First, Results Later)
    - 4B.4 The Double Wall in Rust and Lean 4
    - 4B.5 Honest Scientific Boundaries (Tier A Actual Code vs. Tier C Higher-Dimensional Open Frontier) and Self-Check
      - 1. Three Honest Boundaries We Never Blur
      - 2. Self-Check After Reading This Chapter (Enter Chapter 5 with These Four Answers in Hand!)
- **Part III: The Four-Rung Quantum Ladder (Q1 → Q4) in Depth**
  - Chapter 5: The Single-Particle World — Wavefunctions, Symmetry, Magnetic Monopoles, and Double-Wall Interference
    - 5.1 Plain-Language Intuition: What Is a True "Q1 Wavefunction"?
      - 5.1.1 Why These Five Sets of Experiments? — A Single Progression from Simple to Complex
    - 5.2 Tests from Conventional Computational Physics: $3d / 1f$ Nuclear Orbitals and the $0.002\%$ Zeeman Quantum Magnetometer
      - 5.2.1 Single-Center Orbital Test (`C-3`): Why Must the Cubic Lattice Split `2+3`, While the Quasicrystal Locks `5` and `4+3` Exactly?
      - 5.2.2 Unbiased Bulk-Space Test (`C-3b` / `B-1`): Move the Nucleus Off the Origin, and $D_6$ Still Clearly Beats $\mathbb{Z}^3$ by $22.9\sigma$!
      - 5.2.3 Weak-Field Zeeman Quantum Magnetometer (`A-6`): `0.002%` Five-Line Equidistance and Honest Finite-Lattice-Spacing Renormalization
    - 5.3 Gauge Topology and Real-Time Wavepackets: The Dirac Magnetic Monopole, the 3D Light Cone, and "Complex-Conjugate Time Reversal"
      - 5.3.1 Dirac Magnetic Monopole and $2I$ Non-Crystalline Sixfold Degeneracy (`M-1`)
      - 5.3.2 A Complex Wavepacket Hitting the Monopole (`A-8`) and the 3D Quasicrystal Light Cone (`S-1`)
      - 5.3.3 Does Conjugating the Wavefunction Produce Antigravity? — Phase Reversal and Probability Current (`B-7`)
    - 5.4 Bypassing the Aoki Gap Collapse: True $8V$ Wilson–Callias Topological Zero Modes (A-5)
      - 5.4.1 A Classic Trap: Why Does the $4V$ Operator Suffer Aoki Gap Collapse?
      - 5.4.2 The Cure: A Fifth Anticommuting Orthogonal Channel (the True $8V \times 8V$ Wilson–Callias Operator)
    - 5.5 Q1 Quantum Mechanics in the Double-Wall World: Portal Selection Rule, AB Ring, Discrete Csáki, and the True $16V$ CP Quench
      - 5.5.1 The "Gauge-Topological Selection Rule" of the Double-Quasicrystal Inter-Wall Portal (`A-7`)
      - 5.5.2 The 3D Double-Wall Aharonov–Bohm Flux Ring (`B-5`) and Discrete Csáki Asymmetric Self-Tuning (`v0.7` Hard Wall 1)
      - 5.5.3 Nonequilibrium CP Quench of the True $16V$ Double-Wall $8V$ Callias Zero Mode (v0.7 Hard Wall 2)
    - 5.6 Rust Modules, Lean 4 Anchors, Audit Locks, and Honest Scientific Boundaries for This Chapter
      - 1. Code and Formalization Anchor Cross-Reference Table
      - 2. Honest Scientific Boundaries (What Q1 Can Prove vs. What It Cannot Claim)
    - 5.7 Self-Check After Reading This Chapter
  - Chapter 6: The World of Condensate Fields — Self-Gravity, Higgs Condensation, and Gauge Solitons
    - 6.1 Plain-Language Intuition: From "the Probability Cloud of One Particle (Q1)" to "the Classical Symphony of Myriad Bosons (Q2)"
      - 6.1.1 The Order of This Chapter: Each Section Adds One More Collective Behavior
    - 6.2 Self-Gravity Boson Stars, Relativistic Collapse, and Higgs-Repulsion Rescue (`G-3`, `H-1A`, `B-2`)
      - 6.2.1 Discrete Schrödinger–Newton Functional and the Layer 2 ADM Correction
      - 6.2.2 The Virial Test Approaching the Continuum (B-2): $V = 23{,}913$ in a Large Cavity
      - 6.2.3 The Relativistic Collapse Critical Line $\alpha_c(g)$ and the $\psi_c^6$ Dilution Law of Higgs-Repulsion Rescue
    - 6.3 The Mexican Hat, Dual-Dimensional Discrete Weyl, and the Bidirectional Variable-Coefficient Gravity Loop (`H-1B`, `B-3`)
      - 6.3.1 4D / 3D Dual-Dimensional Discrete Weyl Verification on a Real Curved Star Background (`H-1B`)
      - 6.3.2 The Bidirectional Variable-Coefficient Planck-Stiffness Loop and the $\psi_c^* = \frac{5}{4}$ Curvature Peak (`B-3`)
    - 6.4 Gauge–Higgs Topological Solitons: $U(1)$ Meissner Photon Mass (`A-1`) and the $SU(2)$ Hedgehog Magnetic Monopole (`A-4`)
      - 6.4.1 `A-1` (`H-1C`): $U(1)$ Meissner Screening, Emergent Photon Mass, and Type-II Higgs Suppression
      - 6.4.2 `A-4` (`M-2`): The Dirac-String-Free, Nonsingular $SU(2)$ 't Hooft–Polyakov Hedgehog Magnetic Monopole
    - 6.5 Dynamic $5V$ Spin-$2$ Graviton, Same-Mesh Speed-of-Light Lock (A-2), and a 3D Bubble-Wall Prelude
      - 6.5.1 Physical Picture: Vacuum Metric Elasticity, Not a Solid Aether
      - 6.5.2 $5V$ Tensor-Operator Measurements: Helicity Symmetry, Same-Mesh $c_{\mathrm{GW}}^2$ vs. $c_{\mathrm{EM}}^2$, and the Verlet Wavepacket
      - 6.5.3 Extending to Cosmology: The 3D $D_6$ Electroweak Phase-Transition Critical Bubble Wall (v0.8)
    - 6.6 Rust Modules, Lean 4 Anchors, Audit Locks, and Honest Scientific Boundaries for This Chapter
      - 1. Code and Formalization Anchor Cross-Reference Table
      - 2. Honest Scientific Boundaries (What Q2 Can Prove vs. What It Cannot Claim)
    - 6.7 Self-Check After Reading This Chapter
  - Chapter 7: The Boiling Vacuum — Quantum Fluctuations, the Black-Hole Area Law, and One-Loop Corrections
    - 7.1 Plain-Language Intuition: From "One Particle (Q1)" to "an Entire Boiling Quantum Vacuum (Q3)"
      - 7.1.1 The Order of This Chapter: One Vacuum, Four Perspectives
    - 7.2 The Spectral-Action Heat Kernel, the Photon Caliper, and the Stochastic-Window Breakthrough (C-1, B-6)
      - 7.2.1 The One-Loop Photon Speed-of-Light Caliper and Exact Pisot Self-Similarity (`C-1`)
      - 7.2.2 The No-Go and the Stochastic-Window Reversal: Deterministic Soft Windows vs. Stochastic Probability-Acceptance Windows (B-6)
    - 7.3 Gaussian-Vacuum Entanglement, the Modular First Law, and the Adaptive Black-Hole Area Law (`QG-1A`, `B-3`, `B-4`, `A-7`)
      - 7.3.1 Global Pure-State Vanishing and Double-Wall Partial-Trace Entropy Growth (`QG-1A`, `A-7`)
      - 7.3.2 The Exact Gaussian Modular-Hamiltonian First Law (`B-3`)
      - 7.3.3 The Fixed-Coordinate Trap and the Adaptive Black-Hole Area Law (B-4, QG-1B)
    - 7.4 The Dynamic Double-Wall Frequency-Tower RGE and the Two UV Survivor Islands of `v0.8` (`C-2`, `B-5`, `v0.7` Hard Wall 3)
      - 7.4.1 Plain-Language Guide: What Is a "UV Survivor Island"? (First-Time Readers Start Here)
      - 7.4.2 The Double-Wall 3D Harmonic Tower and Self-Consistent Simultaneous Fixed Points
    - 7.5 The Dynamic Regge One-Loop Collins (2004) Measurement and the Scale Separation (v0.7 Hard Wall 4)
      - 7.5.1 Direction-Resolved, Strictly Gauge-Invariant One-Loop Operators and Zero-Envelope Complex Wave Packets
      - 7.5.2 A Static Advantage vs. The Statistical Noise of 120 Dynamic Samples
    - 7.6 Extension to Real Particles: The Two-Loop Standard Model RGE and the Daisy Finite-Temperature Potential
    - 7.7 This Chapter's Rust Modules, Lean 4 Anchors, and Scientific Boundaries
    - 7.8 Self-Check After Reading This Chapter
  - Chapter 8: Spacetime Itself Can Be Quantized — Superposition, Bounce, and Discrete Quantum Geometry
    - 8.1 Plain-Language Intuition: When the "Stage Itself" Also Enters Quantum Superposition and Fluctuations
      - The Chapter's First Divide: Strictly Separating Q4a/b (Lorentzian Superposition) from Q4c (Euclidean Statistical Weight)
      - 8.1.1 The Order of This Chapter: From Superposition to Statistics
    - 8.2 Q4a: BMV Gravity-Induced Quantum Entanglement — A Touchstone for Whether Gravity Must Be Quantized (`QG-2A`)
      - Measurements in `cqg_quantum_gravity.rs` and the Lean 4 Lock
    - 8.3 Q4b: The Fixed-Coordinate Zero-Point-Energy Sign-Flip Diagnostic and the WDW Cosmic Quantum Bounce (`A-3` / `QG-2C`)
      - 8.3.1 Why Does the "Fixed-Coordinate Bare Zero-Point Energy" Actually Aid Collapse?
      - 8.3.2 Measured Collective-Coordinate WDW Quantum Bounce
    - 8.4 Q4c: The 3D Euclidean Regge $+ R^2$ Dynamical-Edge-Length HMC Ensemble (`QG-3A`)
      - 8.4.1 Unbiased Reversible HMC, the Measure Jacobian, and Two Statistical Checks
      - 8.4.2 Finding One: The Closed-Universe 5-cell $S^3$ "9-Negative-Mode Anisotropic Saddle Point"
      - 8.4.3 Finding Two: The Analytic Hessian of the Flat Cavity and $n_{\mathrm{zero}, R^2} = 3 V_{\mathrm{deep}} \le n_{\mathrm{zero, EH}}$
      - 8.4.4 The Three-Grid Crumpling-Resistance Test and Seeing Through `Poisson` "Sliver Jamming"
    - 8.5 This Chapter's Rust Modules, Lean 4 Anchors, and Scientific Boundaries
    - 8.6 Self-Check After Reading This Chapter
  - Chapter 8 · Continuation: When Time Becomes Real — The Two Routes to 4D Lorentzian Quantum Gravity
    - 8B.1 Plain-Language Intuition: Two Complementary Routes and Their Equations
      - 8B.1.1 Why Is 4D Lorentzian Quantum Gravity Called a "Century-Old Problem"?
      - 8B.1.2 Two Complementary Routes: Canonical Chords and Complex Thimbles
      - 8B.1.3 Upgrading the Book's "Third Ruler (the Quantum Gravity Ruler)" to the Full Five-Criterion Version
      - 8B.1.4 Two Plain-Language Anchors: The Saddle Point and the Inverse Gaussian
    - 8B.2 Path I (`QG-4A`): 4D Lorentzian Mixmaster WDW Coupled Chords and Defusing the Two-Clock Problem
      - 8B.2.1 The Exact Flat $(-, +, +)$ Misner Supermetric and the 2D Shear-Chord Basis
      - 8B.2.2 Two Tracks Resolve the "Time and Negative-Probability Problem": Symplectic DeWitt Current vs. Page–Wootters $D_2$ Clock
      - 8B.2.3 The Hybrid Q3 Repulsive Short-Distance Backreaction Proxy Potential (a Casimir / Negative-Radiation $a^{-4}$ Scaling Proxy) and the "Five-Scale Chord-Plucking Test" (a Full Reading of Table 8B-3)
    - 8B.3 Path II (`QG-4B`): Zero Wick Rotation! Picard–Lefschetz Complex Thimbles and the All-Orders 1-DOF Isotropic WDW Test (Dual-Track Complementarity)
      - 8B.3.1 Halliwell's Exact 4D Lorentzian Path Integral and the Complex Saddle-Point Phase Diagram
      - 8B.3.2 Unit-Arc-Length Steepest-Descent Flow + Newton Level-Set Projection + Richardson Extrapolation
      - 8B.3.3 The All-Orders Complex-Thimble Test (Table 8B-4): Satisfying Its Corresponding 1-DOF Isotropic 4D WDW Equation
    - 8B.4 Negative Audit: FLT (2017) Perturbative Instability and the $D_6$-Core Trans-Throat Transition
    - 8B.5 Rust Code Map, the Lean 4 Module `LorentzianChord.lean`, and One-Click Reproduction Commands
      - 1. Code and Playground Template Reference Table (Zero Lines Changed in Zone A Throughout!)
      - 2. Lean 4.36.0 Module: `lean/E8Simulator/LorentzianChord.lean` (68 Lines, 11 Modules / 45 Anchors)
    - 8B.6 Boundary Statement and Self-Check
      - 1. Which Line Have We Truly Crossed, and Which Three Fronts Do We Still Keep Open?
      - 2. Self-Check After Reading This Chapter
- **Part IV: Head-On Collisions with the Real World — The Standard Model, Higgs, and the Acoustic Universe**
  - Chapter 9: When the Higgs Meets a New Singlet — Route A's Two-Loop Running and the Electroweak Phase Transition
    - 9.1 Plain-Language Intuition: From a "Paper Model" to a "Conditional Proposition Squeezed from Both Sides"
      - The Pure Standard Model's Two-Loop Vacuum-Instability Verdict (`cw8_singlet_rge` External Table 1)
      - 9.1.1 How This Chapter Proceeds: See the Break, Then Find the Minimal Solution
    - 9.2 Unified Mathematical Derivation: Convention I, the $O(5)$ Two-Loop Symmetry Limit, and Eliminating the Two-Loop Spurious Fixed Point
      - 9.2.1 Locking the One Potential Convention (Convention I) and Exact Closed-Form Inversion
      - 9.2.2 The Exact $O(5)$ Two-Loop Symmetry-Limit Lock (Machacek–Vaughn 11 Coefficients, Zero Discrepancies)
      - 9.2.3 Ruling Out the Two-Loop Spurious UV Fixed Point ($\lambda_{\mathrm{FP}} \approx 11.80$)
    - 9.3 The 2026 LHC Panoramic Four-Track Survival Map (`v0.8` Plus the `v0.8.1` Finely Calibrated Final Tally)
      - 9.3.1 Exact Life-or-Death Verdicts for the Four Candidate Tracks
      - 9.3.2 A Reversal of Perspective: "$\sigma$ Gives Birth to the Higgs" in the Negative-Portal Benchmark `Neg-1000` ($1000\,\mathrm{GeV}, \sin\theta = -0.1125$)
    - 9.4 The Q3 $\to$ Q2 Early-Universe Electroweak Phase-Transition Pipeline: 0D $\to$ 1D $\to$ 3D $D_6$ Bubble Wall (`v0.8`)
      - 9.4.1 The 0D Thermally Resummed Phase-Transition Scan with Daisy (`HT+Daisy` vs. Full `1L-Daisy`)
      - 9.4.2 Two Important Results (Item 7 on the No-Go Honor Roll)
      - 9.4.3 The 3D $D_6$ vs. $\mathbb{Z}^3$ Volume-Constrained DEC Electroweak Bubble Wall (External Table 4)
    - 9.5 This Chapter's Rust Modules, the Lean 4 Module `HiggsSinglet.lean`, and Scientific Boundaries
    - 9.6 Self-Check After Reading This Chapter
  - Chapter 10: Gravity Gains a Breathing Mode — Route B's Radion Spectrum and the Acoustic Universe
    - 10.1 Plain-Language Intuition: The Geometric-Frequency Acoustic Universe, Wave Causality, and the Route A/B Fork
      - 10.1.1 Why Ultra-High-Frequency Double-Wall Bridges Never Exceed the Speed of Light — The "Total Speed Budget" and the Secret of Waves
      - 10.1.2 Block Decomposition of the Higher-Dimensional Metric and the Full-Spectrum Comparison of the "Acoustic Universe"
      - 10.1.3 Route A vs. Route B: Two Mutually Exclusive Theoretical Branches
      - 10.1.4 How This Chapter Proceeds: Two Routes, Two Stages
    - 10.2 The Trace-Anomaly Spectral Scalpel: Exact GRW Mixing, the $\xi = \frac{1}{6}$ Conformal Property, and the 2026 LHC Reversal
      - 10.2.1 Exact Giudice–Rattazzi–Wells (2000) Mixing and the `H-1B` Conformal Point $\xi = \frac{1}{6}$
      - 10.2.2 Exact Complex One-Loop Trace Anomaly, Textbook Normalization, and Exact $g_{\phi hh}$
      - 10.2.3 The Measured Three-Way Showdown (Table 10-2: `m_phi = 1000 GeV, Lambda_phi = 5 TeV`)
      - 10.2.4 Survival Lines Across the Full Mass Range $\Lambda_\phi^{\min}(m_\phi, \xi)$ and the Extra-Dimension $d_\perp$ Scan (Table 10-3)
    - 10.3 The All-Scale Spectral-Dimension Flow $d_s(\Lambda): 4 \to 6.32 \to 0$ (`cw9_acoustic_universe.rs`)
    - 10.4 The Higgs Narrow-Band Gaussian Filter: Fermion-Generation Shells, Cross-Wall Neutrinos, and Pure $R$-Wall Dark Matter
      - 10.4.1 Part A: The Standard Model Interface-Distance Spectrum ($\mu = m_t$) — All 9 Charged Fermions Line Up within $5$ Steps!
      - 10.4.2 Part B: The Gaussian Filter Measured in the Real 3D $D_6$ Double-Wall Cavity (606 Dimensions)
    - 10.5 This Chapter's Rust Modules, the Lean 4 Module `RadionConformal.lean`, and Scientific Boundaries
      - 1. Code and Formal-Anchor Cross-Reference Table
      - 2. Scientific Boundaries (Tier A / B / C)
    - 10.6 Self-Check After Reading This Chapter
  - Chapter 10 · Continuation: Beyond the Two High-Energy Routes — The Common-Ancestry Conjecture and Open Problem OP-MPS-01
    - 10B.1 Part IV at a Glance: Two Mutually Exclusive Routes and the Common-Ancestry Conjecture
    - 10B.2 The Two-Loop Verdict (`results/w8_4_mps_o5_probe/tables.txt`)
      - 10B.2.1 Table 10B-2: Actual Couplings at $\mu = M_{\mathrm{PS}}$ for the Surviving Benchmarks `Pos-1000` / `Neg-1000`
      - 10B.2.2 Table 10B-3: The Positive-Portal $O(5)$ Scan — The Exact Tree-Level Intersection Is Falsified, Yet a Clue Remains
      - 10B.2.3 Table 10B-4: Global Search Without a Scale Ceiling — Trans-Planckian Fake Convergence Strictly Excluded
    - 10B.3 First Principles: Why Does an Asymmetric Gap Remain?
      - 1. Infrared Reality Locks In an Intrinsic $28.2\%$ Asymmetry Floor
      - 2. The Formula for the RGE Tug-of-War Rebound Lands Precisely on $\mu_{\min} \approx 1.1\times 10^{11}\,\mathrm{GeV}$
      - 3. Where Do the Extra Symmetry Directions Go After Breaking? (They Do Not Become Photons!)
    - 10B.4 Formally Sealing the Open-Problem Card: `OP-MPS-01` (A Ready-Made Research Problem for Researchers Worldwide and for Master's and Doctoral Students)
    - 10B.5 Self-Check After Reading This Continuation
  - Chapter 11: Drawing the Boundaries — Four Hard Walls, Seven No-Go Entries, and the 2027 Blind-Test Bets
    - 11.1 Plain Intuition: Why Write the Falsifications Down?
      - 11.1.1 Recap: Where Do We Stand?
    - 11.2 Settling the Four Century-Scale Hard Walls
    - 11.3 Reviewing the Seven No-Go Entries
      - No-Go #1: The 4D Photon Caliper and Pisot Lock (`C-1`), the C-1 Smooth and Stochastic Window Probes (`B-6`), and the Deterministic Soft-Window No-Go (`cw3_c1_window_probe.rs`)
      - No-Go #2: The True 604/606 Double-Wall Single-Point Portal (`A-7`) and the Multipoint Bare Cross-Wall Portal Gauge No-Go (`cw2_gauge_higgs.rs`)
      - No-Go #3: The `v0.7` Hard Wall 1 Discrete Csáki Asymmetric Self-Tuning No-Go (`cw6_double_wall_regge.rs`)
      - No-Go #4: The `v0.7` Hard Wall 4 Fixed-Topology Short-Chain Regge HMC Statistical-Noise Limit (`cw7_regge_collins_oneloop.rs`)
      - No-Go #5: The `v0.8` Two-Loop $O(5)$ Spurious UV Fixed-Point Interception (`cw8_singlet_rge.rs`)
      - No-Go #6: The `v0.8` `95 GeV` and `500 GeV` Higgs Companions Are Both Ruled Out (`cw8_ewpo_sobol.rs`, `cw8_sm_bsm_scan.rs`)
      - No-Go #7: The `v0.8` $\mathbb{Z}_2$ Strong-Portal Dark-Matter LZ Exclusion and Strong-Supercooling Trapping (`cw8_fopt_potential.rs`, `cw8_d6_fopt.rs`)
      - 11.3.1 Additional Negative Results (Two Guardrails Beyond the 7-Entry Honor Roll)
    - 11.4 The 2027 External Blind-Test Bets and the True Compile-Time Blind-Test Vault
      - 11.4.1 Four Cross-Channel Falsifiable Battlegrounds (2026–2035)
      - 11.4.2 The Engineering "Ultimate Anti-Cheating Line of Defense": The True Compile-Time Blind-Test Vault (Gate 3)
    - 11.5 The Project-Wide Three-Tier Checklist (Tier A / B / C)
    - 11.6 Self-Check After Reading This Chapter
- **Part V: Engineering Constitution, Formal Verification, and Practical Appendices**
  - Chapter 12: Let the Program Prove Itself — Zero-Dependency Engineering Discipline and Lean 4 Formalization
    - 12.1 Plain Intuition: Why Must a Theoretical-Physics Simulator Be Built on an Aerospace-Grade Software Constitution?
      - 12.1.1 The Order of This Chapter: Boundaries, Gates, Formalization
    - 12.2 The Zone A / Zone B Purity Firewall and Dependency Inversion (Pragmatic DDD + DOD: Domain-Driven Design and Data-Oriented Design)
      - 12.2.1 Safety and Dependency Whitelist Matrix for Each Crate
      - 12.2.2 Trait-Based Dependency Inversion: How Do We Get Both Auditable Pure Rust and Full Native BLAS/LAPACK Speed?
      - 12.2.3 Code Hygiene and the Purely Additive Evolution Iron Rule
    - 12.3 The High-Performance Base and the Unified Playground Experiment Logbook
      - 12.3.1 Three Core Engineering Weapons
      - 12.3.2 The 29 Thin-Wiring `.toml` Playgrounds (Zero Duplicated Physics Code)
    - 12.4 The Six Automated Gates (`check_zone_a_zero_dep.sh`) and the `VERIFIED_TREE_SHA` Contract
    - 12.5 Lean 4.36.0 Formal Verification: 11 Modules, 100 Theorems, and 45 Rust Anchors
      - 12.5.1 Why Deliberately Zero Mathlib, Zero `sorry`, Zero `native_decide`?
      - 12.5.2 Overview Table of All 11 Modules, 100 Theorems, and 45 Rust Anchors (a plain-language index of every theorem is in Appendix C)
    - 12.6 The Manual Itself Has Automatic Checks: `mdBook` + `check_book_numbers.py`
    - 12.7 Development History and Version Chronology (v0.1 → v0.9.3)
    - 12.8 Self-Check After Reading This Chapter
  - Appendix A: A One-Click Cookbook for 37 Experiments and 29 `.toml` Templates, with a 3D `.vtu` Rendering Guide
    - A.1 Environment Requirements and the 2-Minute Quickstart
      - 1. Minimum Environment Requirements
      - 2. Get Started with the Playground in Three Commands
    - A.2 Quick Reference for All `sim-cli` Subcommands
    - A.3 Complete Operations Table for All 29 `.toml` Templates × 37 Experiments (Plus the OP-MPS-01 Diagnostic)
      - Group 1: Core Foundation and Mathematical Engine (10 Experiments / 7 `.toml` Files)
      - Group 2: Quantum Dynamics and Gauge Topology (15 Experiments / 11 `.toml` Files)
      - Group 3: Layer 3 Intrinsic Regge and the Four Century-Scale Hard Walls (5 Experiments / 4 `.toml` Files)
      - Group 4: Route A and Route B—Higgs Singlet, Gravitational Shadow, and the Acoustic Universe (5 Experiments / 5 `.toml` Files)
      - Group 5: 4D Lorentzian Dual-Track Quantum Gravity (2 Experiments / 2 `.toml` Files)
      - Group 6: Additional Diagnostic OP-MPS-01 (1 Diagnostic / No `.toml`; Not Counted in the 37-Item Index)
    - A.4 Hands-On Guide to 3D `.vtu` / `.pvd` Visualization Rendering
    - A.5 Complete Audit, Test, Lean 4, and Handbook Auto-Verification Commands
  - Appendix B: Master Table of Book-Wide Symbols, Physical Constants, Frozen Benchmark Constant Zones, and Convention I Conversions
    - B.1 Book-Wide Core Symbol Table (with Anti-Confusion Red-Line Markers)
      - 1. Three-Layer Regulator Geometry and Operator Symbols (CH02–CH04)
      - 2. Four-Rung Quantum Ladder and High-Energy Phenomenology Symbols (CH05–CH11)
    - B.2 Repository-Wide Partitioned Master Table of Physical Constants (Frozen Benchmark Constants vs. Exploratory Candidate Targets vs. 2026-12 IR / UV)
      - 1. Frozen Benchmark Constants of the Quasicrystal and Archived Papers (`sim-core::constants::ssot_papers` & `cw7`/`cw9`)
      - 2. Electroweak and 2026-12 LHC Run-3 Observational Benchmark Constants (`cw8_higgs_inputs.rs`, `cw8_ewpo_sobol.rs`, `cw9_radion_spectrum.rs`)
      - 3. Standard Model Fermion $\overline{\mathrm{MS}}$ Yukawa Table at $\mu = m_t$ (`cw9_acoustic_universe.rs`)
    - B.3 Master Potential-Convention Conversion Table: Convention I (This Simulator; Chamseddine–Connes Potential-Coefficient Convention) vs. Mainstream High-Energy Literature
    - B.4 One-Loop Trace Anomaly, Decay-Width Normalization, and Spacetime Signature Conventions
      - 1. Trace Anomaly and Standard One-Loop Width Normalizations (`cw9_radion_spectrum.rs`, `v0.9.1` Benchmarked Against Djouadi's Textbook)
      - 2. Metric Signature and Discrete Orientation Conventions
    - B.5 Quick Reference for Abbreviations and Experiment Names
    - B.6 Version, Commit, and `VERIFIED_TREE_SHA` Cross-Reference
  - Appendix C: Lean 4.36.0 Formalization Index—11 Modules, 100 Theorems, and 45 Rust Anchors
    - C.1 Core Verification Philosophy and One-Click Re-Verification Commands
    - C.2 Overview of the Evolution of All 11 Modules (`v0.5` $\to$ `sim-v0.9.3`)
    - C.3 Plain-Language Index of the Six Foundational Modules of Stage One (v0.5, 22 Rust Anchors, 65 Theorems/Lemmas)
      - Module 1: `HarmonicTower.lean` (Double-Wall 3D Harmonic Tower, 5 Theorems)
      - Module 2: `ChiralHalving.lean` ($4V \to 2V$ Chiral Halving, 24 Theorems)
      - Module 3: `PisotPeriodicity.lean` ($D_6 \to H_3$ Cut-and-Project and Golden-Ratio Self-Similarity, 10 Theorems)
      - Module 4: `MetricRuler.lean` (SPD Metric and Dual-Dimension Discrete Weyl, 10 Theorems)
      - Module 5: `GroupRepresentations.lean` ($O_h/I_h/2O/2I$ Irreducible Representations, 11 Theorems)
      - Module 6: `MonopoleGauge.lean` ($U(1)$ Dirac Magnetic Monopole Gauge Equivalence, 5 Theorems)
    - C.4 Theorem-by-Theorem Plain-Language Index of the Five Advanced Modules (v0.6–v0.9.2, 23 Rust Anchors, 35 Theorems/Lemmas)
      - Module 7: `QuantumGravity.lean` (v0.6, 192 Lines, 7 Rust Anchors, 19 Theorems/Lemmas)
      - Module 8: `ReggeGeometry.lean` (`v0.7`, 89 Lines, 4 Rust Anchors)
      - Module 9: `HiggsSinglet.lean` (`v0.8`, 84 Lines, 4 Rust Anchors)
      - Module 10: `RadionConformal.lean` (`v0.9`, 59 Lines, 4 Rust Anchors)
      - Module 11: `LorentzianChord.lean` (`v0.9.2`, 68 Lines, 4 Rust Anchors)
  - Appendix D: 15 Questions for Reviewers and the Community
    - Section 1: Overall Positioning, Scope of Applicability, Scientific Boundaries, and Relativistic Foundations (Q1–Q4)
      - Q1: Your project is named `e8` and covers gravity, magnetic monopoles, the Higgs, and dark matter all at once—are you claiming to have built the "ultimate theory of everything (TOE)"?
      - Q2: Using a 3D icosahedral quasicrystal as the spatial scaffold—doesn't that resurrect the 19th-century "rigid solid aether" that the Michelson–Morley experiment overturned?
      - Q3: In Chapter 10 you use tensor gravitational waves for an "acoustic universe" analogy, but air (a fluid) has zero shear modulus and cannot transmit transverse gravitational waves at all—isn't that a basic physics error?
      - Q4: The ultrahigh-frequency cross-wall modes you mention ($10^{11}\,\mathrm{GeV}$, corresponding frequency $\sim 10^{35}\,\mathrm{Hz}$)—if they oscillate that fast, don't they move faster than light?
    - Section 2: Computational Physics, Quasicrystal DEC, and Dynamical Regge (Q5–Q8)
      - Q5: You say the $D_6 \to H_3$ quasicrystal's $3d$ orbitals have zero splitting—isn't that just quietly placing the nucleus at the symmetry center? After moving away from the origin, will it still beat the cubic lattice $\mathbb{Z}^3$?
      - Q6: Does the 3D Regge HMC of `v0.7` claim to have solved the sign problem of 4D Lorentzian quantum gravity?
      - Q7: In the 3D Euclidean Regge + R² dynamical HMC (`QG-3A`) crumpling-resistance scan, the physical edge-length fluctuations of the `Poisson` random mesh look dozens of times smaller than those of `D6`—doesn't that mean the random mesh is the most stable?
      - Q8: In the `v0.7` Hard Wall 4 dynamical Regge one-loop Collins experiment, the dynamical anisotropy ratio instead rose by `12–22×`—isn't that the opposite of what was originally expected? Why not tune the parameters to make it smaller?
    - Section 3: The Higgs Companion (Route A) and the Gravitational Shadow (Route B) (Q9–Q12)
      - Q9: In `v0.8` you treat the `1000 GeV` particle as a renormalizable singlet running all the way to $10^{18}\,\mathrm{GeV}$, and in `v0.9` you treat it as a dimension-$5$ warped Radion—aren't the two contradictory?
      - Q10: Both `SM + real singlet` and `Radion` are mature high-energy-physics models—what is the unique scientific value of your `v0.8 / v0.9`?
      - Q11: After excluding the 95 GeV and 500 GeV singlets, what targets remain that real experiments can test?
      - Q12: Where does the energy of the $10^{11}\,\mathrm{GeV}$ superheavy companion usually go? Will the enormous vacuum energy after it condenses fall into the gaps of the quasicrystal lattice?
    - Section 4: Engineering Architecture, Lean 4 Formalization, and Contributing (Q13–Q15)
      - Q13: Lean 4 deliberately avoids Mathlib and proves only pure-integer polynomials—what real protection does that actually offer for floating-point Rust code?
      - Q14: When the 2027 Roman Space Telescope and JUNO announce their results, how do you prove you did not peek at the data afterward to fine-tune the model?
      - Q15: I'm a Rust engineer, computational-physics student, or Lean 4 enthusiast interested in this project—where do you most recommend I start playing and contributing?

---


# Preface: How an Afternoon Chat Grew into an Open Laboratory

It all began on an afternoon in October 2026.

My one-person AI company had been open for only half a year, and the office was unusually quiet. I struck up a casual conversation with Gemini about the universe, and the topic drifted from the Planck scale all the way to higher-dimensional projections. Halfway through, it wrote down a passage:

> "If our universe is a holographic projection emerging from a higher-dimensional parent black hole, all of this becomes entirely natural: the Planck area is the $1\,\mathrm{bit}$ memory lattice on the parent black hole's horizon, which is to say, the black hole entropy formula:
> $$S_{\mathrm{BH}} = \frac{A}{4\ell_P^2}.$$ (A note on units: entropy here is measured in nats, i.e., using natural logarithms, so each $1\,\mathrm{bit}$ corresponds to $4\ln 2\,\ell_P^2$.)"

I stared at that formula for a long time. For someone who has written code and worked in information engineering, "information entropy" is not just a textbook term: from the bits inside a CPU and the channel capacity of communication networks to the weight compression of large language models, it has always been a different facet of the same story. And now, of all things, the same equation links it to the black-hole horizon and to the universe we live in.

I blurted out, "Let's just write a paper!"

This project began with that sentence—not with a grand plan, but with **the shared curiosity of humans and AI**.

---

### 1. From "Writing a Paper" to "Building a Laboratory"

**Jecision Digital Co., Ltd.** is the one-person AI company I founded. In 2025, seeing how dramatically the AI wave was evolving, I decided to set aside the career I had built up over many years as an engineer and engineering manager and meet this new tool head-on. I am not a professor of astrophysics or computational science, nor do I intend to make a name for myself in academia; having spent years working in information technology and AI, I simply know a little more linear algebra, parallel computing, and algorithms than the average person. My initial idea was simple: with AI as an intellectual lever, could someone without formal training personally take on questions at the very frontier of science?

After writing nine papers and manuscripts and seeing three submissions rejected, I gradually came to understand mainstream academia's criticism of "Vibe Research" and amateur conjectures. Turning out masses of hard-to-verify text and conjectures on nothing but enthusiasm and AI helps no one; it only consumes reviewers' time and can even cast a shadow over the geometric and physical directions genuinely worth exploring.

So I decided to do things differently: stop writing grand papers out of thin air and instead build an open-source laboratory that actually runs, that anyone can rerun, and that anyone can check line by line—`e8-simulator`.

We began by laying down three rules for it.

First, the physics core had to be clean. The four Rust crates in Zone A maintain zero external dependencies and `#![forbid(unsafe_code)]`; the 37 experiments and 29 `.toml` templates currently included can all be reproduced on an ordinary laptop in pure FP64.

Second, we would treat real data with respect. We draw directly on the latest 2026 LHC Run-3, PDG, and NuFIT 6.0 benchmarks; wherever a model is overturned by data or mathematics, we record it faithfully, including the deterministic soft window, the exclusion of some mixed-state companion singlets, the self-tuning screening of negative vacuum energy by the passive double wall, and the perturbative instability in the deep-tunneling region. None of these has been hidden away in a drawer; they are collected in the Chapter 8 continuation and in the *Honest No-Go Honor Roll* of Chapter 11.

Third, physics at different layers should not be mixed. The three-layer scale-free regulator and the four-rung quantum ladder (Q1–Q4) each have their own variables, approximations, and errors; we examine the two complementary routes to 4D Lorentzian quantum gravity under symmetry reduction, and we leave the unresolved unrestricted full-DOF sign problem and the deep-tunneling-region boundary to `CH08B` and `CH11`. The ambition of this book is not to write the final word on physics, but to lay out each layer's questions, methods, and limits so that readers can judge for themselves.

---

### 2. Human–AI Collaboration Is Not Magic but Discipline

We do not intend to package this book as "a book written by AI on its own." The fact is that **this project was completed by a person working with several large language models**; the models propose ideas, write code, and organize derivations and drafts, while the person sets the direction, asks follow-up questions, verifies the calculations, and then lets the machines act as gatekeepers.

But we know better than anyone that language models drop factors of $2$, miscopy signs, and tell you what you want to hear. So we trust no derivation that lives only in words; we trust only what can be recompiled, rerun, and compared again.

Every core formula has to be turned into compilable Rust; every numerical result must come with its original data table and rerun command; any hardware acceleration or sparse algorithm must agree with the pure-Rust reference solution to $< 10^{-12}$. The algebraic identities most easily miscopied are handed to Lean 4 for pure-integer proofs: 11 modules, 45 Rust anchors, 100 theorems and lemmas, zero Mathlib, zero `sorry`, zero `native_decide`, and CI checks every `// Lean4-Anchor:` marker in the code line by line.

Discipline also means catching one another's mistakes. Different models conduct adversarial review of each other's derivations, signs, and numbers; whenever a past conclusion fails to hold up, we publicly record the correction instead of pretending in the main text that it never happened. Finally, even the book itself goes through `scripts/check_book_numbers.py --strict`: every measured number is checked directly against `results/*/tables.txt` and program constants, and the script stops if anything is wrong.

---

### 3. Not a Theory of Everything, but an Invitation to an Open Laboratory

Before you open Chapter 1, I want to be clear: **`e8-simulator` is not a theory-of-everything manifesto claiming to end physics; it is an invitation to an open laboratory, extended to the global scientific community and fellow enthusiasts.**

Within this framework we have laid down several interlocking pipelines: from the 6D $D_6 \to H_3$ quasicrystal cut-and-project and the ADM conformal ruler to pure intrinsic dynamical Regge; from discrete exterior calculus (DEC), sparse spectral evolution, and Gaussian symplectic geometry to intrinsic simplicial calculus and complex-plane steepest-descent thimbles; and, on the same quasicrystal stage, effective models and numerical implementations of the four forces: strong, weak, electromagnetic, and gravitational.

We lay out in plain view, layer by layer, everything that can be proved, everything that can be rerun, and everything that cannot yet be proved. Tier A is the part that has been measured and checked in Lean; Tier B consists of conditional predictions awaiting experimental verdicts in 2026–2035; Tier C consists of open concepts that still need honing. The unresolved unrestricted full-DOF 4D Lorentzian sign problem, cosmological-constant tuning, and the electroweak hierarchy are all listed in the boundary chapters later on.

We are only people who pave roads and make tools. The final physical verdict is left to professional physicists and mathematicians. If this toolset can, in a corner of computational physics, nuclear-physics lattice calculations, superconducting materials, optoelectronic metamaterials, quantum information, or discrete quantum gravity, save someone a few months of reinventing the wheel—or provide a little help on the long road to the boundaries of human knowledge—then this journey, which began with an afternoon chat in October 2026, has already been worth it.

---

### 4. Acknowledgments

Thank you to my wife and children. Without your understanding and support as I moved back and forth between entrepreneurship and curiosity, this project would not exist.

Special thanks to **Gemini 4 Neon** for turning the wildly imaginative experimental ideas in the book into rigorous mathematics and executable code, and for staying with me through round after round of scrutiny as we dug deeper into the questions.

Special thanks to **DeepSeek v4.1 Flash** for its tireless, uncomplaining work: it took on a large share of the project's experiment runs, data organization, code writing, and miscellaneous chores, and it has supported the project throughout.

Welcome to this open laboratory.

**Yen-Fu Chen**  
Jecision Digital Co., Ltd.  
December 2026, Taipei

---


# Reading Map: Three Shortcuts, Prior Research, and a Quick Code Reference

This book links twelve main chapters, three companion chapters, and four practical appendices into a single path: from discrete geometry and computational physics through 4D Lorentzian quantum gravity, all the way to high-energy phenomenology, Rust engineering, and Lean 4 formalization. You do not have to slog through the whole book; first find your own starting point, then decide where to stop.

> **How to Use This Book**: This is an open-source handbook that combines a theoretical white paper with a guided code tour, not a popular-science book meant to be read from cover to cover. The core derivations in the main text are there so that physicists can check them item by item against the source code and Lean 4 proofs; engineers and self-learners can start with each chapter's "Plain-Language Intuition" and conclusion tables, then jump straight to Appendix A to run the code themselves. When you encounter a subsection labeled "Speed-read guide," you may skip the derivation for now and go straight to the numerical verdict table. Table notation: in-book tables are numbered "Table X-Y"; tables in the original results files are always labeled "external Table" (for example, external Table 3B, results/...).


### 1. Three Reading Shortcuts by Audience

| Your Background and Goal | Recommended Reading Path | Expected Takeaway |
| :--- | :--- | :--- |
| **Reader Path 1: Self-learners / popular-science readers curious about physics** | `Preface` $\to$ `CH01` (worldview and Q1–Q4) $\to$ each chapter's first section, "Plain-Language Intuition," $\to$ `CH04B` (why it is called e8-simulator and what the double wall is) $\to$ `CH08 Continuation` (the 4D Lorentzian chord and complex thimble) $\to$ `CH10` (the acoustic universe and dark matter) $\to$ `CH10B` (the OP-MPS-01 common-ancestry probe) $\to$ `CH11` (Honest No-Go) $\to$ `Appendix D` (the 15-question FAQ) | Skip the heavy formulas and grasp at a glance what quasicrystal space and the four-rung quantum ladder are, how to compute 4D quantum gravity without Wick rotation, why high frequencies do not exceed the speed of light, and why we dare to publicly overturn our own results. |
| **Reader Path 2: Rust / HPC / Lean 4 and computational science engineers** | `Appendix A` (get running in 2 minutes and view a 3D plot) $\to$ `CH12` (Zone A/B zero-dependency architecture and six gates) $\to$ `CH02`–`CH04` (DEC, flat Voronoi, and intrinsic Regge) $\to$ `CH04B` (double-wall geometry) $\to$ `Appendix C` ($11$ modules / $45$ Lean 4 anchors) | Learn firsthand how to build a twenty-thousand-point 3D Voronoi in `0.212 s`, carry out $4V \to 2V$ chiral halving, construct the Newton level-set projection thimble, use compile-time blind testing to guard against Feature Unification, and follow a zero-Mathlib Lean 4 workflow. |
| **Reader Path 3: Physics graduate students, postdocs, and scholarly reviewers** | `Grand Frontispiece Formula` $\to$ `CH04B` (the double-wall blueprint) $\to$ `CH05`–`CH08` and `CH08 Continuation` (Q1–Q4 measurement locks, the $22.9\sigma$ bulk-phase benchmark, and 4D Lorentzian dual-track complementarity) $\to$ `CH09`–`CH10` (the 2026 LHC Route A / Route B showdown) $\to$ `CH10B` (the OP-MPS-01 common-ancestry diagnosis) $\to$ `CH11` (the four hard walls and the 2027 blind tests) $\to$ `Appendix B` (constant partitioning and Convention I conversion; Convention I is this project's convention for potential coefficients) | Quickly check the mathematical conventions of every equation, the numerical controls ($D_6$ vs. $\mathbb{Z}^3$ vs. `Poisson`), the honest FLT deep-tunneling audit, and the book's capability boundaries, then identify paper topics you can derive from it. |

> **Companion-chapter reminder**: `CH04B` and `CH10B` follow Chapter 4 and Chapter 10, respectively; whichever path you take, please do not skip them when you get there.

---

### 2. Cross-Reference Table of Prior Public Research (Sources of Benchmark Constants and Earlier Preprints Mentioned in the Text)

`e8-simulator` is a second-generation unified simulation platform that turns a series of earlier single-file validation studies (all permanently archived on Zenodo) into an engineered, modular system. Wherever an earlier preprint is identified by a short label (for example, "benchmark references [P3B] / [P4] / [P5]"), that label corresponds to a public archive in the table below:

| Short Name in This Book | Public Archive Version and Zenodo DOI | Core Topic (One-Line Plain-Language Summary) | Benchmark Inherited by This Simulator |
| :--- | :--- | :--- | :--- |
| **Prior Benchmark [P2]** | `v1.0.1`<br>`10.5281/zenodo.24734895` | Real-time gauge–Higgs–fermion field theory on the 3D $D_6 \to H_3$ icosahedral quasicrystal and the $\ell = 4$ isotropy audit | Canonical $D_6 \to H_3$ cut-and-project geometric base (`w_0 = 0.80`) |
| **Prior Benchmark [P3A]** | `v1.0.1`<br>`10.5281/zenodo.24750508` | Nonlinear Regge gravity on the quasicrystal, spin-$2$ polarization stability, and near-horizon echo upper-bound screening | The Layer 3 intrinsic Regge and spin-$2$ comparison approach |
| **Prior Benchmark [P3B]** | `v1.0.1`<br>`10.5281/zenodo.24759523` | Quasicrystal multi-spin entanglement area law, boost isotropy, and $4\mathrm{D}$ black-hole one-loop entropy audit | Canonical area-law benchmark $\alpha_{E_8}^{(D_6)} = 0.02694$ and cutoff scaling $\kappa_{\mathrm{SM}} = 3.566$ |
| **Prior Benchmark [P4]** | `v1.0.0`<br>`10.5281/zenodo.24889292` | $E_6$ Pati–Salam three-generation unification (abbreviated **PS-3**), $A_5^\perp$ golden-ratio neutrino mixing, and double-wall mirror constraints | Two-loop grand-unification benchmark ($\alpha_{\mathrm{GUT}}^{-1} = 41.406$, $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$), PSI/ILL double-wall lower bound ($80.9\,\ell_P$), and the NuFIT 6.0 benchmark table |
| **Prior Benchmark [P5]** | **`v2.0.1`** (mandatory version lock)<br>**`10.5281/zenodo.24791749`** | Group-theoretic protection of the one-loop gauge and spin-$2$ counterterms on the quasicrystal ($\mathrm{Sym}^2: 3 \to 2$) and fixed-lattice boundaries *(Note: the old `v1.0.x` gravity data have been voluntarily withdrawn; this project adheres strictly to `v2.0.1`)* | $4V \to 2V$ spectral-action heat kernel and the photon zero-mass $M_\gamma$ gate |
| **Prior Benchmark [P6]** | `v1.0.0`<br>`10.5281/zenodo.24858803` | Contravariant internal-space cut-and-project window, discrete metric automorphism torus, and strong-field horizon regularization audit | Layer 1 contravariant window ($S^{-1}$), Pisot periodicity, and the $4\mathrm{D}$ photon caliper |

---

### 3. Experiment Code Quick Reference (for Quick Lookup, Not for Reading Straight Through)

So that every measurement table in the book maps one-to-one back to the source code and `.toml` file names, the book keeps short experiment codes, with the naming rules below (the complete list of 37 experiments and 29 `.toml` files is in Appendix A):

* **Core foundational experiments (`v0.1`–`v0.5`)**:
  * **`C-1 / C-2 / C-3`** (Core): the three core tests—`C-1` photon caliper and Pisot window, `C-2` double-wall 3D harmonic tower, and `C-3 / C-3b` $3d/1f$ nuclear orbitals;
  * **`M-1`** (Monopole): the Dirac magnetic monopole and $2I$ sixfold degeneracy;
  * **`G-1 / G-2 / G-3`** (Gravity): SPD metric, weak tidal probe, and self-gravity boson star;
  * **`H-1A / H-1B`** (Higgs): Higgs anti-collapse and 4D/3D discrete Weyl;
  * **`S-1`** (Spacetime / Spectral): 3D quasicrystal real-time wave-packet light cone;
  * **`QG-1 / QG-2A / QG-3A`** (Quantum Gravity): entanglement area law, BMV gravity-induced entanglement, and 3D Euclidean Regge HMC.
* **Advanced package codes (`v0.6`–`v0.9.3`)**:
  * **`A-1`–`A-8` / `B-1`–`B-7` (`v0.6`)**: 15 advanced experiments that push deeper into physics and field theory (covering Meissner screening, the $SU(2)$ hedgehog magnetic monopole, $8V$ Callias zero modes, the $5V$ graviton, the 1D WDW quantum bounce, the adaptive black-hole area law, and more);
  * **`QG-3A / QG-3B` and the four-hard-wall package (`v0.7`)**: 3D Euclidean Regge $+ R^2$ dynamical HMC (`QG-3A`), dynamical Regge one-loop Collins (`QG-3B`), and the dynamic double wall / chiral quench / frequency-tower RGE for Hard Walls 1–4;
  * **Route A package (`v0.8`, see Chapter 9)**: two-loop `SM + σ + N_R` RGE and IR experimental constraints, $s$-wave unitarity / 3D Sobol / 1-loop EWPO scans, direct LHC $hh/ZZ$, and the 3D $D_6$ electroweak bubble wall (strong first-order phase transition);
  * **Route B package (`v0.9` / `v0.9.1` precision-tuned, see Chapter 10)**: the radion trace-anomaly spectral scalpel and the geometric-frequency acoustic universe (spectral-dimension flow, 3D $D_6$ double-wall Gaussian filter);
  * **`QG-4A` / `QG-4B` (`sim-v0.9.2`, 4D Lorentzian dual-track quantum gravity, see CH08 Continuation)**: QG-4A is the canonical WDW coupled chord, and QG-4B is the complex thimble; the two routes are complementary, and the full criteria and numerical values are given in CH08B.
  * **High-energy UV Island 1 / Island 2**: two dynamical-double-wall starting regions at the high-energy cutoff that pass the PSI/ILL neutron red line and zero-Landau-pole screening ($\Lambda_{\mathrm{UV}} \approx 8.94\times 10^{17}$ and $1.67\times 10^{18}\,\mathrm{GeV}$; Island 1's double-wall scale $M_{\mathrm{KK}} = 1.9166\times 10^{17}\,\mathrm{GeV}$ is also the only physical energy scale at which `QG-4A` can directly pluck the 4D Planck chord in double precision);
  * **Route A vs. Route B**: two strictly mutually exclusive branches of BSM phenomenology—**Route A** (`v0.8`) is a renormalizable fundamental real scalar singlet (running up to the $10^{18}\,\mathrm{GeV}$ UV island, in tandem with the `v0.9.2` unwarped high-energy double wall), and **Route B** (`v0.9.0/1`) is a dimension-$5$ warped-gravity breathing-mode EFT (the radion trace-anomaly spectral scalpel).
  * **Legacy work-package aliases (still used in the source code)**: `H-1C` = `A-1`, `M-2` = `A-4`, `QG-2C` = `A-3`; they appear only in some source-code comments, and the main text uses the primary codes.

---

### 4. Engineering Codes and Plain-Language Equivalents (Check Here First When Stuck)

This book grew out of a simulator that is still running. So that every number can be traced back to the source code and original data tables, the main text retains some engineering codes; the table below translates them into plain language and notes where each comes from. In addition, the book does not reprint large scan tables: in-book tables are numbered "Table X-Y," and tables in the original results/*.txt files are always labeled "external Table" (for example, external Table 3B; the path is given at the end of each section). Each section names its corresponding file at the end, and everyday abbreviations are collected in Appendix B §B.5.

| Term in the Book | Plain-Language Explanation | See Also |
| :--- | :--- | :--- |
| **Prior benchmarks [P2]–[P6]** | Prior public preprints inherited by this project; earlier drafts abbreviated them as `Paper 3B`, `Paper 4`, and `Paper 5`—that is, **[P3B], [P4], [P5]** | "2. Cross-Reference Table of Prior Public Research" on this page |
| **SSOT (frozen benchmark constants)** | Single Source of Truth: benchmark constants that are frozen and can no longer be changed, strictly partitioned from "exploratory candidate targets" | Appendix B §B.2 |
| **The three rulers** | First ruler = the spatial scale (photons / fermions, `C-1`); second ruler = matter, nucleon, and electromagnetic-topology scales (`C-3` / `C-3b`, `M-1`); third ruler = quantum gravity (the Layer 3 `QG` series, including the `QG-4A` / `QG-4B` dual tracks) | Chapters 1, 5, 7, 8B; this page |
| **Exploratory candidate targets** | Parameters or target regions that are not yet frozen and remain exploratory | Appendix B §B.2 |
| **`Pos-1000` / `Neg-1000`** | The two 1000 GeV benchmark solutions in Chapter 9 §9.3 (rows 5 and 6 of the original results file `results/w8_2_sm_bsm_scan/tables.txt`, formerly called `Row #5` / `Row #6`; also listed again in external Table 1 of `results/w8_4_mps_o5_probe/tables.txt`): `Pos-1000` is the positive portal ($m_\sigma=1000$ GeV, $\sin\theta=+0.1100$), `Neg-1000` is the negative portal ($m_\sigma=1000$ GeV, $\sin\theta=-0.1125$), and both have $\lambda_\sigma=0.18$ | Chapter 9 §9.3 |
| **Convention I** | This project's sole convention for the Higgs–singlet potential coefficients (the Chamseddine–Connes convention); for the $2\times$ / $4\times$ conversion relative to the mainstream literature, see Appendix B | Appendix B §B.3 |
| **Zone A / Zone B** | Zone A = the physics core with zero external dependencies and `unsafe` forbidden (`sim-core`, `sim-geom`, `sim-fields`, `sim-oracle`); Zone B = the execution and search layer (`sim-search`, `sim-cli`) | Chapter 12 §12.2 |
| **Gate 1–6** | Six automated gates: 1, zero dependencies; 2, `unsafe` forbidden; 3, compile-time isolation of blind tests; 4, historical-isolation scan; 5, safeguards against retracted literature; 6, quality regression lock | Chapter 12 §12.4 |
| **Hard Walls 1–4** | The four open hard walls: Hard Wall 1, dynamically coupled double wall; Hard Wall 2, chiral CP quench; Hard Wall 3, frequency-tower RGE; Hard Wall 4, 4D Lorentzian sign problem and electroweak hierarchy (not to be confused with the geometric double-wall branes) | Chapter 11 |
| **Island 1 / Island 2** | Two starting regions at the high-energy UV boundary that pass the PSI/ILL neutron red line and zero-Landau-pole screening | Section 3 on this page, Chapters 7, 9, and 10 |
| **Tier A / B / C** | Evidence grading: A = measured numerical values + Lean 4 machine proofs; B = conditional predictions falsifiable by 2026–2035 experiments; C = open conceptual hypotheses | Chapter 1 §1.5, Appendix D |
| **`v0.8-W1` etc. / Wave** | Development-wave labels: `v0.8` Route A, `v0.9` Route B, `v0.9.2` 4D Lorentzian; `W1` / `W2` are only sub-work-package numbers within that wave, not physical quantities | Chapter 12, Appendix A |
| **False green / tripwire / thin wiring** | False green = a false-positive result in which a test appears to pass but the physics is distorted; tripwire = an automated error-prevention check; thin wiring = a thin wrapper layer that only dispatches parameters and does not duplicate the physics formulas | Chapter 12 |

---


# The Grand Frontispiece Formula: The Underlying Laws of This Simulated Universe

> This page is the book in miniature: first look at the whole, then turn back to the chapters.
>
> Role: high-level theoretical motivation and an overview of the implementation architecture at each layer; each experiment is implemented in the main text as its own independent effective model.

## ① Unified Microscopic Master Action (Spectral-Geometry Pillar: Gravity, Gauge, Higgs, and Fermions from a Common Origin)

$$
\boxed{\;
\underbrace{S_{\mathrm{master}}[g, A, H, \Psi]}_{\textbf{common-origin microscopic action}}
\;=\;
\underbrace{Z_{\mathrm{DW}}(\Lambda)\,\mathrm{Tr}_4\,e^{-D_4[g, A, H]^2/\Lambda^2}}_{\textbf{spectral action expansion: gravity} \;+\; \textbf{gauge} \;+\; \textbf{Higgs}\;(\xi_4 = \frac{1}{6})}
\;+\;
\underbrace{\big\langle \Psi,\; D[g, A, H]\,\Psi \big\rangle}_{\textbf{chiral matter fields}}
\;}
$$

(Here we take the exponential heat kernel $e^{-D_4^2/\Lambda^2}$ as an example; for a general $f$, the total trace should be written as the unfactorized $\mathrm{Tr}\,f(D_{\mathrm{tot}}^2/\Lambda^2)$. This page gives only the skeleton; each experiment in the main text is implemented as its own explicit effective model.)

## ② Discrete Regulator Base (Three-Layer Scale-Free Geometric Skeleton: DEC → ADM → Intrinsic Regge)

$$
\begin{aligned}
\text{Layer 1–2 (DEC / ADM):}\quad
& \mathcal{M}_{\mathrm{DEC}} = \mathrm{Voronoi}\!\big(S\cdot\pi_\parallel(D_6 \cap W_\perp[S^{-1}])\big),\qquad
  g_{ij}(\mathbf{x}) = \psi_c(\mathbf{x})^4\delta_{ij},\\
& E_{\mathrm{gauge+Higgs}} = \sum_{e=(u\to v)} w_e\,|H_v - U_e H_u|^2 + \sum_u V_u\,V(H_u) + \frac{2}{g^2}\sum_{f\in F}\star_{2,f}\,\mathcal{F}_f,\\[4pt]
\text{Layer 3 (3D Euclidean intrinsic Regge):}\quad
& \mathcal{Z}_{\mathrm{Regge}}^{3\mathrm{D}}(\beta) = \int\!\!\prod_{e\in\mathrm{free}}\!\!\mathrm{d}\sigma_e\;\exp\!\big(-\beta\,S_{\mathrm{eff}}[\sigma]\big),\qquad \ell_e = e^{\sigma_e},\quad \epsilon_h = 2\pi - \sum_{\sigma\supset h}\theta_{h,\sigma},\\
& S_{\mathrm{Regge}+R^2}[\sigma] = -\kappa_{\mathrm{EH}}\sum_{h\in\mathrm{int}}\ell_h\,\epsilon_h + \gamma_{R^2}\sum_{h\in\mathrm{int}}\frac{\ell_h^2}{V_h^{\mathrm{dual}}}\epsilon_h^2 + \lambda_V\sum_\sigma V_\sigma - \mu_B\sum_\sigma\ln\det G_\sigma.
\end{aligned}
$$

## ③ The Strictly Layered, Never Mixed Four-Rung Quantum Ladder (Q1 → Q4)

$$
\boxed{\;
\begin{aligned}
&\textbf{Q1 (single-particle wavefunction)} && H\psi = E\psi,\;\; i\partial_t\psi = H\psi && \Big(\sum_u V_u\lVert\psi_u\rVert^2 \equiv 1\Big)\\
&\textbf{Q2 (semiclassical condensates and waves)} && \frac{\delta E[\Phi]}{\delta \Phi} = 0,\;\; \partial_t^2 h^{\mathrm{TT}} + K\,h^{\mathrm{TT}} = 0 && \big(\Phi = \langle\hat{\Phi}\rangle\text{, background solitons and gravitational waves}\big)\\
&\textbf{Q3 (many-body vacuum and loops)} && S_{\mathrm{EE}}(X_A, P_A),\;\; \mathrm{Tr}\,e^{-D^2/\Lambda^2},\;\; \frac{\mathrm{d}c_i}{\mathrm{d}\ln\mu} = \beta_i^{(1)} + \beta_i^{(2)} && \big(\text{entanglement area law, spectral tower, and two-loop RGE}\big)\\
&\textbf{Q4 (quantum geometry)} && \underbrace{\mathcal{C}_{\mathrm{QG}}(t),\;\; \hat{\mathcal{H}}_{\mathrm{WDW}}\Psi = 0}_{\text{Q4a/b: Lorentzian geometric superposition and bounce}} \;\Big\|\; \underbrace{P[\sigma] \propto e^{-\beta S_{\mathrm{eff}}[\sigma]}}_{\text{Q4c: 3D Euclidean Regge ensemble}} && \big(\text{strictly distinguishing between Lorentzian and Euclidean weights}\big)\\
&\textbf{Q4b+/Q4d (dual-track complementarity)} && \underbrace{\text{4D Lorentzian WDW coupled chord (QG-4A)}}_{\text{4-DOF canonical chord}} \;\times\; \underbrace{\text{zero-Wick-rotation complex thimble (QG-4B)}}_{\text{1-DOF isotropic}} && \big(\text{each satisfies the corresponding WDW equation,}\;\mathrm{res}_{\mathrm{WDW}} \le 1.716\times 10^{-9}\big)
\end{aligned}
\;}
$$

## ④ One-Sentence Overview (One Line)

$$
\boxed{\;
\underbrace{\mathcal{M}_{D_6\to H_3}\;\text{(three-layer scale-free regulator)}}_{\text{Layer 1 SPD DEC}\;\to\;\text{Layer 2 ADM }\psi_c\;\to\;\text{Layer 3 intrinsic Regge}}
\;\times\;
\underbrace{\big(\text{Q1 single particle}\;\to\;\text{Q2 condensate}\;\to\;\text{Q3 vacuum loops}\;\to\;\text{Q4 quantum geometry}\big)}_{\text{strictly layered, zero-mixing four-rung quantum ladder}}
\;\longrightarrow\;
\underbrace{37\text{ reproducible physics experiments}}_{\text{strong, weak, electromagnetic, and gravitational}\;\times\;45\text{ Lean 4 anchors}}
\;}
$$

> **Frontispiece motto**: "One and the same quasicrystal regulator base, a common-origin spectral action, and a strictly layered four-rung quantum ladder—from atomic orbitals and the magnetic monopole, through dynamical Regge, to the Higgs and the shadow of gravity, we spell out what can be compiled, rerun, and formally verified; where we cannot prove it, we mark the boundary and leave the verdict to experiment and the scholarly community."

---


# Part I: Overview and the Unified Mathematical Language


# Chapter 1: General Overview — The Unified Worldview of "Regulator $+$ Wavefunction" and the Four-Rung Quantum Ladder (Q1–Q4)

> **Learning objectives for this chapter**: After reading this chapter, even if you have never taken a course in differential geometry or quantum field theory, you will be able to give thorough answers to the four core questions that run through the entire `e8-simulator`:
> 1. Why can't we simply slice 3D space into cubic cells, and why do we need a "**canonical regulator**"? How is it fundamentally different from the "solid aether" that was overturned in the 19th century?
> 2. What is the "**three-layer regulator geometric base (Layer 1–3)**"? Why do these layers themselves have no mass scale and undergo no quantum evolution?
> 3. Physics often lumps all kinds of fields under the name "wavefunction," yet four mathematically distinct objects of quite different levels lurk here — what is the proper "**four-rung quantum ladder (Q1–Q4)**"? Why does mixing levels immediately produce completely wrong physics?
> 4. In the whole simulator, which statements are already locked-down mathematical and numerical facts (Tier A), which are falsifiable predictions waiting to be overturned by real experiments (Tier B), and why must "Route A" and "Route B" be strictly separated?

---

## 1.1 Why This Book? — First, Separate the Actors from the Stage

Picture yourself stepping into a theater where several plays are running on stage at once: electrons orbit inside atoms, magnetic monopoles bind into states in quasicrystals, black holes and gravitational waves echo through curved spacetime, and the Higgs field in the early universe is quietly condensing. To fit all these scenes into one computer, the first obstacle you meet is usually not computing power but language.

The same symbol can stand for entirely different things in different chapters. In quantum mechanics, the single-particle wavefunction is a complex-valued function $\psi(\mathbf{x})$ required to satisfy $\int |\psi|^2\,\mathrm{d}^3 x = 1$; the spatial scale factor of general relativity is also written $\psi_c(\mathbf{x})$, yet it is a real geometric ruler that defines how much the local space is stretched or shrunk. The Higgs field $H(\mathbf{x})$ looks like a wavefunction, yet it condenses throughout the universe to $v = 246.22\,\mathrm{GeV}$ and needs no probability normalization; and the "vacuum in which there is not a single particle" still has a nonzero quantum entanglement entropy and even affects how coupling constants run with energy.

Unless each of these notions is put back in its own drawer, even the most ambitious simulation project becomes nothing more than a hodgepodge built by forcing different languages together. `e8-simulator` has moved from `sim-v0.5.0` to `sim-v0.9.3`, accumulating 37 experiments, 29 `.toml` templates, 25 centralized numerical audit locks, and 11 Lean 4.36.0 modules (100 theorems/lemmas, 45 Rust anchors). The worldview it has finally distilled can be written in one simple line:

$$\text{Complete physical simulation} \;=\; \underbrace{\text{three-layer "regulator" (scale-free geometric skeleton and discrete calculus)}}_{\text{stage and ruler: set how space is measured, how derivatives are defined, and which symmetries remain strictly unbroken}} \;\times\; \underbrace{\text{four-rung "quantum ladder" (Q1–Q4 wavefunctions and fields)}}_{\text{actors on stage: evolve along strictly separate tracks, one per quantization rung}}.$$

It is like building a symphony hall: the **regulator** is the hall's architectural geometry and acoustic structure — how the stage is built, how the walls reflect sound, which symmetries keep every note in tune; the **four-rung quantum ladder** is the four utterly different instrumental ensembles that perform on that stage. We now take these two great halves apart and explain each in full.

---

## 1.2 The First Half: What Is a "Canonical Regulator"?

### 1.2.1 Plain-Language Intuition: Why Can't We Cut the Universe into LEGO Bricks (Cubic $\mathbb{Z}^3$)?

Anyone who sets out to simulate 3D physics on a computer first thinks of slicing space into a dense grid of small cubes (mathematically, the cubic lattice $\mathbb{Z}^3$). But cubes have an inherent flaw that cannot be fixed: **they have a built-in bias!**

Imagine standing at the exact center of a cubic room:
* Walking along the $6$ directions east, west, north, south, up, and down, each $1$ step covers a distance $a$;
* Walking along a diagonal to a corner of the room, the nearest-neighbor distance becomes $\sqrt{2}\,a$ or $\sqrt{3}\,a$!

Physicists call this inequivalence of directions **breaking of rotational symmetry** (the continuous spherical symmetry group $SO(3)$ is cut down to the cubic group $O_h$, with only $48$ symmetry operations). What disasters follow?
1. **Spurious splitting of atomic orbitals**: a $3d$ electron orbital that should be perfectly fivefold degenerate (five petals of exactly the same energy) is immediately torn into "$2$ in one group + $3$ in another" ($e_g \oplus t_{2g}$) once placed on a cubic lattice; in our measurements of 3d/1f nuclear orbitals (`C-3`), the spurious splitting reaches $0.109$, completely drowning out the Zeeman effect of a weak magnetic field!
2. **Anisotropy of light speed and gravitational waves**: light waves traveling along a coordinate axis and those traveling along a diagonal do not move at the same speed (the error decays slowly as $O(a^2)$).
3. **Electroweak phase-transition bubbles become square**: spherical bubbles expanding in the early universe grow edges and corners on a cubic lattice.

What if we replace the grid with "completely random scattered points" (a Poisson Voronoi mesh)? Random points have no fixed directional bias, but they bring a different disaster: **in some places the points crowd into clumps, in others they leave large voids, and in still others they form "sliver tetrahedra" flattened almost into a sheet**. In the `v0.7` era we witnessed firsthand how such slivers brought the dynamical gravity simulation to a complete halt (Sliver Jamming).

**Where is the antidote? — A 3D icosahedral quasicrystal cut and projected from the 6-dimensional $D_6$ lattice ($D_6 \to H_3$)!**

Crystallography imposes a famous prohibition: in 3D space, **no** periodic crystal can have "fivefold rotational symmetry (the regular icosahedral symmetry group $I_h$, with $120$ symmetry operations in total)" — just as you cannot tile a whole floor with regular pentagons alone.  
But **in 6-dimensional space it can!** If we place a perfectly regular integer lattice $D_6$ in six-dimensional space, cut out a slice through a perpendicular window, and project it into 3D (the cut-and-project method), we obtain a **3D quasicrystal, uniform everywhere (with no slivers at all) and aperiodic, carrying exactly the full icosahedral symmetry group $I_h$ (or the double cover $2I$ for spinor fermions)**!

This yields exact mathematical properties (we prove them rigorously in Chapters 3 and 5):
* The cubic group $O_h$ cannot accommodate angular momentum $\ell = 2$ ($d$ wave) and inevitably splits it;
* The irreducible representations of the icosahedral group $I_h$ go up to $5$ dimensions ($H_g$), so **group theory strictly forbids any splitting of $\ell = 2$ ($d$ wave)**; for $\ell = 3$ ($f$ wave) it also forbids $2p$–$1f$ mixing, and the double cover $2I$ can even protect the $6$-fold spinor degeneracy at $j = 5/2$!
* This pushes the discretization error of $D_6 \to H_3$ from the cubic lattice's $O(a^2)$ all the way down to **$O(a^4)$** — at the ten-thousand-site scale ($V = 10{,}353$), it clearly beats the cubic $\mathbb{Z}^3$ lattice at **$22.9\sigma$** and outperforms random Poisson by a factor of $4.06$; for the honest, multi-orbit, spherically symmetric diagnostic of the 3D electroweak bubble wall, see Chapter 9 §9.4.3.

### 1.2.2 Key Clarification: The Regulator Is *Not* a Rigid Solid Aether Lattice!

By now, the sharpest readers will surely raise a hand and ask:

> "Wait! Didn't Einstein's relativity overturn the idea of 'a universe filled with a solid lattice (aether)' long ago? If the bottom layer of space is a rigid solid lattice, wouldn't that give us an absolute rest frame and extra longitudinal sound waves?"

**Excellent question! This is exactly the point we must nail down on the very first page of Chapter 1:**
1. **The real universe absolutely does not allow a literal "rigid solid lattice"**: a physical solid has a fixed rest frame (breaking Lorentz boost invariance), and an elastic solid propagates longitudinal compression waves (spin-$0$ / spin-$1$ phonons) in addition to transverse shear waves; that does not match general relativity's massless spin-$2$ gravitational waves, which have strictly $2$ transverse traceless polarizations ($+,\times$).
2. **The true physical and mathematical identity of a "regulator"**:
   * In quantum field theory and computational physics, every continuum field theory encounters infinite divergences at extremely short distances (the ultraviolet limit, energy $\Lambda \to \infty$), so, mathematically, one **must** introduce an ultraviolet cutoff structure; this is called a **regulator**.
   * In `e8-simulator`, this $D_6 \to H_3$ quasicrystal composite (referred to simply as "the regulator" throughout this book; formally, the `Icosahedral Quasicrystal DEC Regulator`) serves as a **Planck-scale discrete geometric skeleton and divergence-free computational carrier**.
   * When we later use "acoustic" or "elastic" analogies for spacetime, we mean what Sakharov (1967) called "vacuum metric elasticity" — the stiffness of spacetime comes from the spectral action and entanglement structure of the quantum vacuum itself; it is dynamical quantum geometry with no rest frame (Layer 3 removes even the background coordinates entirely, leaving only intrinsic edge lengths!), not a rigid physical crystal.

### 1.2.3 The Three-Layer Regulator Geometric Base (Layer 1 $\to$ Layer 2 $\to$ Layer 3)

As the physics we study moves from "atoms in flat space" to "curved black holes and stars" and finally to "dynamical gravity in which spacetime itself fluctuates," the regulator base of `e8-simulator` is strictly divided into three successively upgraded levels, and **each layer is purely additive and never breaks the others** (ADM here is the 3+1 slicing formalism of general relativity; Layer 2 uses only the conformal scaling of the spatial metric):

| Regulator layer | Geometric structure and key formulas | Curvature of space | Corresponding Rust modules (Zone A / B) | Physical scenarios |
| :--- | :--- | :---: | :--- | :--- |
| **Layer 1**<br>Uniform SPD-strain DEC | $\mathcal{M}_{\mathrm{DEC}}[g] = \mathrm{Voronoi}\!\big(S\cdot\pi_\parallel(D_6 \cap W_\perp[S^{-1}])\big)$<br>with the uniform symmetric positive-definite metric $g = S^2$, and the volume density remains $\rho_{\mathrm{phys}} \approx 1.00$ | **Zero curvature** ($R^i{}_{jkl} \equiv 0$, flat but stretchable/shearable) | `sim-geom::{lattice, engine, snapshot}` | Atomic $d/f$ waves, Zeeman effect, magnetic monopole, weak quadrupole gravitational-wave probes: uniform SPD strain (`G-1`), weak tidal probe (`G-2`), adaptive Planck-spacing black-hole area law (`B-4`) |
| **Layer 2**<br>Spatially varying ADM conformal ruler | $g_{ij}(\mathbf{x}) = \psi_c(\mathbf{x})^4 \delta_{ij}$, with local Hodge-star rescaling:<br>$\widetilde{V}_u = \psi_{c,u}^6 V_u,\quad \widetilde{w}_{uv} = \psi_{c,u}\psi_{c,v} w_{uv}$<br>Discrete 3D Ricci curvature: $R_u^{(3)} = -\frac{8}{\psi_{c,u}^5}(\Delta_{\mathrm{DEC}}\psi_c)_u$ | **Nonzero curvature** (conformal curvature that varies with spatial position) | `cg3_self_gravity`, `ch1_higgs_gravity`, `ch1b_mexican_hat`, `cw3_self_consistent_qg` | Newtonian self-gravity boson stars and sparse ground states (`G-3`), relativistic collapse and Higgs-repulsion rescue (`H-1A`), 4D/3D dual-dimension discrete Weyl and the Pati–Salam high-energy lock (`H-1B`), quantum geometry near the black-hole horizon (`QG-1B`) |
| **Layer 3**<br>Purely intrinsic dynamical Regge simplex | All background 3D coordinates are removed! The geometry is determined entirely by the tetrahedra's logarithmic edge lengths $\sigma_e = \ln\ell_e$:<br>$G_\sigma(s),\; V_\sigma = \frac{1}{6}\sqrt{\det G_\sigma},\; M_\sigma = \mathrm{Expand}(G_\sigma^{-1})$<br>Hinge deficit-angle curvature: $\epsilon_h = 2\pi - \sum_{\sigma\supset h}\theta_{h,\sigma}$ | **Fully dynamical nonperturbative intrinsic curvature** (no background coordinates, free deformation in every direction) | Zone A `sim-geom::regge` + Zone B `cw5..cw7` | 3D Euclidean Regge $+ R^2$ dynamical HMC (`QG-3A`), dynamical coupled double-wall self-tuning (`v0.7` hard wall 1), intrinsic $P_1$/Whitney 1-loop Collins (`v0.7` hard wall 4) |

Above all, hold on to this golden definition of the regulator: **the regulator itself is a scale-free geometric skeleton and discrete differential operator** (it determines the vertex volumes $V_u$, edge weights $w_{uv}$, face weights $\star_{2,f}$, and how the differential operators $\mathrm{d}_0, \mathrm{d}_1$ are assembled). How much energy to place in space, what particles look like, and how they evolve in time are all left to the other half — the **four-rung quantum ladder**.

---

## 1.3 The Second Half: Correct Quantization — Taking the Four-Rung Quantum Ladder (Q1–Q4) Apart

This is **the stretch where self-taught theoretical physicists most easily lose their way**: everyone hears the four terms "wavefunction," "field," "vacuum," and "path integral," finds that they all sound much the same, and mixes them into one tangled ball in their head.

In the unified mathematical language of `e8-simulator`, we **strictly pin all quantum and field-theory degrees of freedom onto four rungs (Q1, Q2, Q3, Q4)**. The "mathematical substance," "governing equations," and "physical meaning" of each rung are utterly different:

```text
  Q4: Quantum geometry and spacetime superposition (the spacetime stage itself is quantized!)
   ├── Q4a/b (Lorentzian quantum states): branch superposition (|L>+|R>)/sqrt(2) [BMV] / Wheeler-DeWitt universe wavefunction Psi(R, q)
   ├── Q4b+/Q4d (v0.9.2 dual-track complementarity): 4D Lorentzian WDW coupled chord (QG-4A, 4-DOF) × zero-Wick-rotation complex thimble (QG-4B, 1-DOF isotropic) [CH08B]
   └── Q4c  (Euclidean statistical weights): P[sigma] ∝ exp(-beta * S_eff[sigma]) [3D Regge + R^2 HMC edge-length fluctuations]
        ▲
  Q3: Second-quantized QFT (variable particle number, many-body vacuum wave functional, loop corrections and thermal effective potential)
   └── Objects: Gaussian covariance matrices (X_A, P_A), heat-kernel spectral trace Tr exp(-D^2/Lambda^2), two-loop MS-bar running couplings c_i(mu)
        ▲
  Q2: Semiclassical condensates and background fields (macroscopic field expectation value <Phi_hat> from a coherent superposition of a huge number of bosons)
   └── Objects: real/complex field configurations h_u, sigma_u, Phi_u, A_e, q_e, h_ij^TT (need NOT satisfy sum |Phi|^2 = 1!)
        ▲
  Q1: First quantization (a quantum wavefunction of a single particle/single mode)
   └── Objects: complex state vector psi ∈ C^(dV), strictly conserving total probability sum_u V_u |psi_u|^2 = 1
```

We now take each rung in turn and explain, as plainly as possible, both its essence and its mathematics.

---

### 1.3.1 Rung One (Q1): The Single-Particle Wavefunction

We begin with the most familiar rung: Q1 has only one particle, or one single-mode excitation. It drifts, diffracts, interferes, and tunnels through space like a complex-valued probability cloud.

On the discrete regulator, this cloud is a complex vector $\psi \in \mathbb{C}^{dV}$ of length $dV$ ($V$ is the number of mesh vertices, and $d$ is the internal degree of freedom per site: scalar $d=1$, $2V$ chiral fermion $d=2$, $8V$ Callias fermion $d=8$, double-wall $16V$ Callias fermion $d=16$). It must satisfy one non-negotiable iron law — strict conservation of total probability:

$$\langle \psi | \psi \rangle = \sum_{u=1}^{V} V_u\,\lVert\psi_u\rVert_2^2 = \sum_{u=1}^{V} \lVert\varphi_u\rVert_2^2 \equiv 1.$$

*(In discrete exterior calculus (DEC), to make the Hamiltonian matrix strictly Hermitian, we symmetrize the physical wavefunction $\psi_u$ with the square root of the volume, $\varphi_u = \sqrt{V_u}\,\psi_u$; the Euclidean inner product $\sum_u |\varphi_u|^2$ then exactly equals the continuum volume integral $\int |\psi(\mathbf{x})|^2\,\mathrm{d}^3 x = 1$.)*

Its equation takes two forms: for stationary energy levels, the eigenvalue equation $H\psi = E\psi$; for a moving wave packet, the unitary Schrödinger/Dirac equation

$$i\frac{\partial}{\partial t}\psi(t) = H(t)\,\psi(t) \quad \Longrightarrow \quad \psi(t + \Delta t) = e^{-i H \Delta t}\,\psi(t).$$

In `e8-simulator`, this exponential propagator is computed exactly by a zero-allocation Chebyshev polynomial expansion (`sim-fields::sparse::chebyshev`); however many hundreds of steps it runs, the total-probability drift stays below $10^{-13}$, and reversing $\Delta t \to -\Delta t$ rewinds the evolution exactly to its starting point (error $< 10^{-14}$).

This rung supports the entire series of experiments in Chapters 3 and 5: 3d/1f atom-like orbitals and the Zeeman effect on the $D_6$ quasicrystal, bound states and 3D wave-packet scattering of the magnetic monopole, the double wall and the Aharonov–Bohm (AB) flux ring, and the $16V$ chiral quench. Experiment numbers and readings are collected in Appendix A.

---

### 1.3.2 Rung Two (Q2): Semiclassical Condensates and Background Fields — "The Coherent Chorus of a Huge Number of Bosons"

* **Plain picture**: when countless in-phase bosons (for example, photons forming a classical magnetic field, Higgs particles condensing into a universe-wide background, gluons/$W$ bosons forming a topological hedgehog soliton, or innumerable gravitons forming a macroscopic gravitational wave) superpose, their collective behavior becomes a **smooth classical field (background condensate)**.
* **Why is it worlds apart from Q1?**
  In quantum field theory, a Q2 field is defined mathematically as the **expectation value** of a field operator in some macroscopic state, $\Phi(\mathbf{x}) \equiv \langle \hat{\Phi}(\mathbf{x}) \rangle$:
  1. **It absolutely does not need to be normalized to $1$!** The Higgs field equals $v = 246.22\,\mathrm{GeV}$ everywhere in the vacuum; integrated over the volume of the whole universe, it is infinite, because it represents "the amplitude of the field (in energy units)," not "the probability of finding a particle";
  2. **It normally obeys a nonlinear extremum condition or a second-order wave equation, not the linear Schrödinger equation**:
     * For a static soliton, bubble wall, or equilibrium state: minimize the energy (or Euclidean action) functional
       $$\frac{\delta E[\Phi, A]}{\delta \Phi_u} = 0, \qquad \frac{\delta E[\Phi, A]}{\delta A_e} = 0;$$
     * Dynamical, linearized gravitational waves — the 5V spin-2 graviton and the on-lattice speed-of-light lock (`A-2`): second-order wave equation
       $$\frac{\partial^2}{\partial t^2} h^{\mathrm{TT}} + K_{\mathrm{spin\text{-}2}}\,h^{\mathrm{TT}} = 0.$$
* **Why is it called "semiclassical"?**
  Because we solve nonlinear classical field equations (the field itself is not yet in a many-body quantum superposition), the field can nonetheless couple to the Q1 quantum wavefunction (for example, in `G-3` the Q1 matter wavefunction supplies the mass density $\rho_u = |\psi_u|^2 / V_u$, which feeds the Q2 Newtonian/ADM gravitational potential $\Phi_u$, which in turn binds Q1 itself into a self-gravity star!).
* **Modules in action in `e8-simulator`**:
  In `e8-simulator`, this rung supports self-gravity boson stars, relativistic collapse and Higgs-repulsion rescue, bidirectional variable-coefficient gravity, Meissner screening and the $SU(2)$ hedgehog magnetic monopole, the $5V$ tree-level spin-$2$ graviton, and the two-field bubble wall of the 3D $D_6$ electroweak phase transition. The complete list of experiments is in Appendix A.

---

### 1.3.3 Rung Three (Q3): Second-Quantized QFT — "Many-Body Vacuum, Virtual-Particle Loops, and Running Couplings"

* **Plain picture**: at Q3 we finally step into genuine **quantum field theory (QFT)**! Here even the "vacuum $|0\rangle$ containing not a single particle" is no longer empty — every point in space is a quantum harmonic oscillator coupled to the others, full of zero-point fluctuations, cross-region quantum entanglement, and virtual-particle loops that continually appear and disappear.
* **Why can Q1 never compute Q3?**
  In Q1 the particle number is fixed at $1$; in the real high-energy world, however, enough energy can conjure a top–antitop quark pair or a Higgs pair out of nothing, or a particle in flight can loop around a virtual gluon and vanish again (loop diagrams). These many-body quantum effects rewrite all physical constants!
* **Mathematical substance (no longer a single vector $\psi$, but three higher-level mathematical objects)**:
  1. **Covariance matrices $(X, P)$ of the Gaussian many-body vacuum wave functional: Gaussian vacuum entanglement and the area law (`QG-1A`), `B-3`, `B-4`, the genuine double-wall single-point portal (`A-7`; the two quasicrystal walls each contain $V=303$ vertices and together span 606 dimensions, while removing the origin from both walls for the single-point portal leaves 604 dimensions; see Chapter 5)**
     For $V$ coupled field oscillators described by the stiffness matrix $K$, the many-body ground state is an infinite-dimensional (after discretization, a function of $V$ variables) Gaussian wave functional $\Psi_0[\phi] \propto \exp(-\frac{1}{2}\phi^{\mathsf{T}} K^{1/2}\phi)$. All of its quantum information is fully compressed into two $V \times V$ two-point correlation matrices:
     $$X_{uv} \equiv \langle 0 | \hat{\phi}_u \hat{\phi}_v | 0 \rangle = \frac{1}{2}\big(K^{-1/2}\big)_{uv}, \qquad P_{uv} \equiv \langle 0 | \hat{\pi}_u \hat{\pi}_v | 0 \rangle = \frac{1}{2}\big(K^{1/2}\big)_{uv}.$$
     By cutting out a subregion $A$ of space (taking the subblocks $X_A, P_A$) and using Williamson's theorem to find the symplectic eigenvalues $\nu_k \ge \frac{1}{2}$, we can directly compute the vacuum entanglement entropy $S_{\mathrm{EE}}(A)$ and the induced Newton constant $1/(4 G_N^{\mathrm{ind}}) = \partial S_{\mathrm{EE}} / \partial A$!
  2. **Heat-kernel spectral trace and effective action: 4D photon caliper and Pisot lock (`C-1`), C-1 smoothing and random-window probes (`B-6`), the double-wall 3D harmonic frequency tower and two-loop RGE (`C-2`), `v0.7` hard wall 3, and the `v0.9` spectral dimension**:
     Take the trace over all quantum modes with exponential weighting in energy:
     $$S_{\mathrm{spec}}(\Lambda) = \mathrm{Tr}\,\exp\!\left(-\frac{D^2}{\Lambda^2}\right) = \sum_k e^{-\lambda_k^2 / \Lambda^2}.$$
     This formula compresses "tens of thousands of eigenvalues" into the high-energy boundary conditions of the universe (Einstein gravity, gauge kinetic terms, the Higgs quartic coupling $\lambda_h(\Lambda_{\mathrm{UV}})$, and the spectral dimension that unfolds with energy, $d_s(\Lambda) = \mathrm{d}\ln S_{\mathrm{spec}} / \mathrm{d}\ln\Lambda$).
  3. **Renormalization-group running (RGE), one-loop self-energies, and the finite-temperature effective potential (`v0.7` hard wall 4, `v0.8`, `v0.9`)**:
     Virtual-particle loops make the coupling constants run with the probe energy $\mu$:
     $$\frac{\mathrm{d} c_i}{\mathrm{d}\ln\mu} = \frac{1}{16\pi^2}\,\beta_i^{(1)}(\mathbf{c}) + \frac{1}{(16\pi^2)^2}\,\beta_i^{(2)}(\mathbf{c}),$$
     and in the hot early universe they add a thermal mass and Daisy ring-diagram corrections $V_{\mathrm{eff}}(h, s; T)$ to the Higgs field, and let the higher-dimensional gravity shadow (the radion) couple strongly to massless gluons through the quantum trace anomaly.

---

### 1.3.4 Rung Four (Q4): Quantum Geometry and Spacetime Superposition — "Even the Stage Itself Undergoes Quantum Fluctuations!"

We now reach the deepest waters of modern physics: the first three rungs (Q1–Q3) all do physics on a "given background spacetime"; at **Q4**, **spacetime geometry itself becomes a quantum degree of freedom**!

In `e8-simulator` we make a strict division within Q4 — one that the mainstream community considers most important — **separating "real-time Lorentzian quantum states (Q4a / Q4b)" completely from the "Euclidean statistical path integral (Q4c)"**:

1. **Q4a: Superposition of gravitational branches (the BMV thought experiment: can two superposed masses become entangled through gravity? `QG-2A`)**
   * A mass in a quantum superposition of two positions at once, left and right, $\frac{1}{\sqrt{2}}(|L\rangle + |R\rangle)$.
   * If gravity is fundamentally **quantum**, the spacetime metric enters a superposition of two geometric branches, causing two side-by-side masses to accumulate a relative phase $\Omega_{\mathrm{BMV}} t$ through the static Newtonian constraint mode $g_{00}$ and producing maximal quantum entanglement $\mathcal{C}_{\mathrm{QG}}(t) = |\sin(\Omega_{\mathrm{BMV}} t / 2)| \to 1$;
   * Conversely, if gravity is only a **semiclassical mean field** (responding only to the expectation value $\langle \hat{T}_{\mu\nu}\rangle$), the two particles can never become entangled ($\mathcal{C}_{\mathrm{SC}}(t) \equiv 0$) — a fact formally locked down in our Lean 4 module `QuantumGravity.lean`!
2. **Q4b: Collective-coordinate universe wavefunction (Wheeler–DeWitt equation): zero-point-energy diagnostics and the WDW quantum bounce (`A-3`)**
   * We treat the radius $R$ and conformal scale $q$ of a spherically symmetric star as quantum operators $(\hat{R}, \hat{q})$ and solve the zero-energy-constraint Wheeler–DeWitt equation $\hat{\mathcal{H}}_{\mathrm{WDW}}\Psi(R, q) = 0$, numerically testing whether quantum pressure can hold off the classical gravitational collapse singularity and form a quantum bounce with $R_{\mathrm{bounce}} > a_p$.
3. **Q4c: Euclidean dynamical Regge path-integral ensemble (`v0.7` `QG-3A` and hard wall 4)**
   * On the Layer 3 intrinsic tetrahedral complex, we use Wick rotation ($t \to -i\tau$) to turn the complex phase $e^{+i S_L}$ into a strictly positive real Euclidean statistical weight:
     $$P[\{\sigma_e\}] \;=\; \frac{1}{\mathcal{Z}}\,\exp\!\Big(-\beta\,S_{\mathrm{eff}}[\{\sigma_e\}]\Big), \qquad S_{\mathrm{eff}}[\sigma] = S_{\mathrm{Regge}+R^2}[\sigma] - (\alpha + 1)\sum_{e\in\mathrm{free}}\sigma_e,$$
     We use unbiased, reversible Hamiltonian Monte Carlo (HMC) to sample all the deep edge lengths nonperturbatively and test true thermal equilibrium with the parameter-free Schwinger–Dyson equipartition theorem $\mathcal{I}_{\mathrm{SD}} \equiv 1$.
   * **Why must this be kept separate from Q4a/b?** Because the path integral of real 4D Lorentzian spacetime, $\int \mathcal{D}g\,e^{+i S_L[g]}$, has a violently oscillating **sign problem**, which no one has yet solved; what we run is an exact **3D Euclidean quantum-geometry statistical ensemble (Q4c)**, and we never mislabel it as 4D Lorentzian nonperturbative quantum gravity!

4. **Q4b+/Q4d: 4D Lorentzian dual-track quantum gravity (`v0.9.2`, Chapter 8 · Continuation `CH08B`)**
   * This chapter only touches on them briefly: `QG-4A` (the 4-DOF canonical Mixmaster WDW chord) and `QG-4B` (the 1-DOF isotropic complex thimble) are two complementary routes, each satisfying its corresponding WDW equation; the unconstrained full-degree-of-freedom 4D sign problem and the perturbative boundary in the deep-tunneling region are left for full discussion in Chapter 8 · Continuation `CH08B` and Chapter 11.

---

## 1.4 Three Absolutely Unbreakable "Anti-Layer-Mixing Iron Laws"

So that you keep a clear head through the chapters that follow and are never misled by similar-looking symbols, tape these three iron laws to your desk:

### Iron Law One: $\psi_c(\mathbf{x})$ Is a "Ruler (Regulator Layer 2)", Never a "Wavefunction (Q1)"!
* $\psi_c(\mathbf{x}) > 0$ is the real **ADM conformal factor** (defining how local space expands or contracts: $g_{ij} = \psi_c^4\delta_{ij}$, with the volume enlarged by a factor of $\psi_c^6$);
* $\psi(\mathbf{x}) \in \mathbb{C}$ is the first-quantized single-particle probability wavefunction (satisfying $\sum_u V_u |\psi_u|^2 = 1$).
* In `G-3` and `H-1A/B` the two coexist and interact, but their roles are completely different: $\psi_c$ changes the size of the stage, while $\psi$ moves on it.

### Iron Law Two: The Higgs Field's "One-Way Cross-Rung Pipeline (Q3 $\to$ Q2 $\to$ Q1)"
The most magnificent cross-scale physical chain in the whole book runs through the Higgs particle — it spans three quantum rungs, and the information flows **strictly one way**:
$$\underbrace{\text{Q3 (}v0.7\text{ UV spectral lock }\xrightarrow{\text{two-loop RGE}}\; \text{2026 LHC screening }\xrightarrow{\text{Daisy}}\; V_{\mathrm{eff}}(T)\text{)}}_{\text{determines the survival parameters, phase-transition temperature } T_c \text{ and strength } v_c/T_c} \;\longrightarrow\; \underbrace{\text{Q2 (}D_6\text{ 3D bubble wall } h(\mathbf{x}),\sigma(\mathbf{x})\text{)}}_{\text{nonlinear DEC relaxation and multi-orbit anisotropy diagnostic (cv\_all = 7.76\%)}} \;\longrightarrow\; \underbrace{\text{Q1 (}16V\text{ chiral fermion cross-wall quench)}}_{\text{microscopic CP violation and net chiral freeze-out}}.$$
Every arrow has a clear physical approximation and numerical handoff, and we never reason backward from the conclusion or pass off Q1's single-particle formula as Q3's finite-temperature effective potential.

### Iron Law Three: A Strict Split Between the Two High-Energy Routes — "Route A (`v0.8` desert singlet)" vs. "Route B (`v0.9` warped gravity shadow)"
When we discuss that mysterious companion particle of mass about $1000\,\mathrm{GeV}$, quantum field theory forces a clean separation between two individually self-consistent theoretical branches, and they **must never be mixed**:

| Comparison aspect | Route A: `v0.8` renormalizable elementary singlet ($\sigma$) | Route B: `v0.9` warped higher-dimensional gravity shadow (radion, $\phi$) |
| :--- | :--- | :--- |
| **Operator dimension and renormalizability** | Dimension-$4$ renormalizable quartic portal $\lambda_{h\sigma}\lvert H\rvert^2\sigma^2$ | Dimension-$5$ nonrenormalizable effective operator $\frac{\phi}{\Lambda_\phi} T^\mu{}_\mu$ |
| **Upper effective scale** | Safely crosses the $15$-order-of-magnitude desert straight to the $10^{18}\,\mathrm{GeV}$ `v0.7` UV island | Effective field theory cuts off at $4\pi\Lambda_\phi \sim \text{tens of }\mathrm{TeV}$ |
| **Double-wall KK tower location** | The unwarped double-wall tower sits at $M_{\mathrm{KK}} \sim 10^{17}\,\mathrm{GeV}$ | Exponential warping simultaneously pushes the spin-$2$ KK graviton down to $\text{few TeV}$ |
| **Core LHC fingerprint** | Dominated by the Higgs coupling and portal mixing | Dominated by the QCD/QED trace-anomaly digluon and diphoton channels |

Numerical values and LHC exclusion limits for the two branches are in Chapters 9 and 10, respectively; this table retains only the structural differences needed to tell them apart.

---

## 1.5 The Scientific-Honesty Firewall: Tier A / Tier B / Tier C and "7 Honest No-Gos"

What allows this manual to withstand scrutiny by mainstream academic reviewers is not slogans but the fact that every statement in the book is strictly assigned to one of three firewall zones:

* **Tier A (pure mathematical theorems, discrete numerical algorithms, and machine-verified facts)**:
  * 11 Lean 4.36.0 modules (100 theorems/lemmas, 45 Rust anchors);
  * All 25 centralized numerical audit locks and the double-precision measurements of 37 experiments; flagship examples ($D_6$ bulk phase, discrete Weyl, Whitney, $O(5)$ symmetry limit) appear in Chapters 5, 3/6, 4/7, and 9 respectively.
  * The 4D Lorentzian dual-track test in symmetry-reduced minisuperspace: `QG-4A` and `QG-4B` each satisfies its corresponding WDW equation (complete results and boundaries in `CH08B`).
  * *Positioning*: these results depend on no unproven high-energy hypothesis; anyone can reproduce exactly the same numbers on a laptop in 2 minutes.
* **Tier B (quantitative physics predictions that real experiments can directly falsify)**:
  * Route A: quantitative results for the TeV singlet hunting region and the superheavy Pati–Salam bridge are in Chapter 9.
  * Route B: the $gg$/$\gamma\gamma$ channel structure of the conformal gravity shadow is in Chapter 10.
  * The 2027 external blind tests: the log-periodic $P(k)$ signal of the Roman Space Telescope and the JUNO neutrino mixing angle; numerical values and fingerprint locks are in Chapter 11.
  * *Positioning*: if we are wrong, we admit it; if experiments exclude us, we rewrite the model.
* **Tier C (higher-dimensional conceptual North Star and century-frontier questions not yet closed)**:
  * The grand unified conceptual picture of the "geometric-frequency acoustic universe," the $10^{-120}$ cosmological-constant fine-tuning problem, and the origin of the $v / M_P \sim 10^{-16}$ electroweak hierarchy;
  * **The complete version of 4D Lorentzian quantum gravity is still ahead**: `QG-4A`/`QG-4B` have so far completed the dual-track complementarity check only at the level of symmetry reduction (4D Bianchi IX/$I_h$ reduction); the unconstrained full-degree-of-freedom version still has the sign problem and the technical obstacles of discretization, and perturbative stability in the deep-tunneling region is not fully resolved. See `CH08B` and Chapter 11.
  * Why the dimensionful mass parameter can fall from $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ to the TeV/electroweak scale without being pulled up by loops (whether a higher-dimensional gauge-symmetry mechanism protects it is still future work);
  * *Positioning*: a compass for inspiring new experiments, **never** pretending to be a proven theorem.

Chapter 11 lists all 7 No-Gos in full; here we only note that the project publishes its negative results, records them as unit locks, and places them alongside its successful results in the Tier A/B/C architecture.

---

## 1.6 Chapter Summary and a Look Ahead to Chapter 2

You now hold the bird's-eye map of the entire `e8-simulator`:
* The **stage** is the scale-free **three-layer regulator** (Layer 1 quasicrystal SPD DEC $\to$ Layer 2 ADM conformal $\to$ Layer 3 intrinsic dynamical Regge);
* The **actors** are the strictly layered **four-rung quantum ladder** (Q1 single-particle wavefunction $\to$ Q2 semiclassical condensate field $\to$ Q3 many-body vacuum and loops $\to$ Q4 Lorentzian superposition and Euclidean edge-length ensemble);
* The **guardrails** are the three anti-layer-mixing iron laws, the Route A/B bifurcation, and Tier A/B/C plus Lean 4 machine verification.

In the next chapter (**Chapter 2: Overview of the Unified Mathematical Language**), we will teach you the four mathematical languages actually operating behind this architecture — **discrete exterior calculus (DEC)**, **Hermitian and sparse spectral operators**, **Gaussian symplectic geometry**, and **intrinsic simplicial calculus** — from scratch, without skipping a step, so that whatever chapter you open next, you will see the skeleton first and then step into the formulas with confidence.

---


# Chapter 2: Overview of the Unified Mathematical Language — The Four Mathematical Engines Shared Across the Simulator

Chapter 1 handed us the floor plan of the entire symphony hall: the stage is the three-layer regulator, and the actors are the four-rung quantum ladder. Now the question is: in what language do these actors write their scores, and to what beat do they rehearse? This chapter introduces only four tools: the four mathematical engines that every subsequent chapter will use again and again. On a first reading, you need not remember every formula; just see what problem each tool solves and when it comes into play, and come back to it when you need to look something up.

> **Learning objectives for this chapter**: Many readers see $\mathrm{d}_0, \star_1, \mathrm{Tr}\,e^{-D^2/\Lambda^2}, X_A P_A, G_\sigma, S^{(1)}\mathrm{d}_0 \equiv 0$ in physics papers and instantly feel dizzy, as if they were reading an alien language. Yet although the entire `e8-simulator` spans $37$ experiments and a seemingly motley collection of equations, underneath it uses **only four mathematical engines**. By the end of this chapter you will thoroughly understand:
> 1. **Engine One (Discrete Exterior Calculus, DEC)**: Why can we define exact gradients, curls, divergences, and Laplacians without $(x, y, z)$ coordinate axes, and why does this automatically guarantee the photon mass is exactly zero ($\mathrm{d}_1\mathrm{d}_0 \equiv 0$)?
> 2. **Engine Two (Sparse Linear Algebra and Spectral Evolution)**: How does a computer compute the quantum energy levels of $V = 23{,}913$ vertices in one go without blowing up memory, and reverse time exactly with a zero-allocation Chebyshev algorithm?
> 3. **Engine Three (Symplectic Geometry and Gaussian Vacuum States)**: Why does a "quantum vacuum with nothing in it" grow entropy as soon as you cut out half of it? What are the Williamson symplectic spectrum and the first law of the modular Hamiltonian?
> 4. **Engine Four (Purely Intrinsic Simplicial Calculus and Manifold Updates)**: How can we completely discard external spatial coordinates and compute 3D volumes, dihedral angles, spacetime curvature, and manifold evolution that never flips over from the edge lengths $\{\ell_e\}$ alone?

---

## 2.1 Panoramic View: How Do the Four Mathematical Engines Attach to the Three-Layer Regulator?

In Chapter 1 we learned that `e8-simulator` is the product of a "three-layer scale-free regulator (Layer 1–3)" and a "four-rung quantum ladder (Q1–Q4)". If we liken the regulator to a building structure, then the four mathematical engines of this chapter are **the four sets of standard measuring and construction tools shared by every worker on the site**:

| Mathematical engine | Physical problem it solves | Core mathematical objects | Main battleground in `e8-simulator` |
| :--- | :--- | :--- | :--- |
| **Engine One: Discrete Exterior Calculus (DEC)** | Doing calculus on an irregular quasicrystal lattice without ever breaking topological conservation laws | $k$-chains, the coboundary operators $\mathrm{d}_0, \mathrm{d}_1$, the Hodge star $\star_0, \star_1, \star_2$ | The workhorse for Layers 1–2: photon caliper (`C-1`), nuclear orbitals (`C-3`), magnetic monopole (`M-1`), uniform strain and tides (`G-1`/`G-2`), self-gravity boson star (`G-3`), Higgs-repulsion rescue (`H-1A`), discrete Weyl lock (`H-1B`), Meissner screening and hedgehog magnetic monopole (`A-1`/`A-4`), topological zero modes (`A-5`), and the 3D electroweak bubble wall |
| **Engine Two: Sparse Operators and Spectral Evolution** | Avoiding the $O(V^3)$ compute explosion while precisely capturing the low-energy spectrum and real-time quantum evolution | `u32` CSR, Block Davidson, Chebyshev expansion, Jacobi-PCG, $4V \to 2V$ chiral halving | `sim-fields::sparse` (5 files, zero dependencies), photon caliper (`C-1`), self-gravity star (`G-3`), 3D real-time light cone (`S-1`), magnetic-monopole wave-packet scattering (`A-8`), Virial and collapse phase diagram (`B-2`), double-wall chiral quench |
| **Engine Three: Symplectic Geometry and Gaussian Vacuum** | Compressing the many-body QFT vacuum into a covariance matrix that can be computed exactly, and measuring entanglement entropy | Covariances $(X, P)$, Williamson symplectic spectrum $\nu_k \ge \frac{1}{2}$, modular Hamiltonian $\hat{K}_{\mathrm{mod}}$ | Gaussian vacuum entanglement and the area law (`QG-1A`), quantum geometry near the black-hole horizon (`QG-1B`), double-wall single-point portal (`A-7`), bidirectional variable-coefficient gravity and the modular first law (`B-3`), adaptive black-hole area law (`B-4`) |
| **Engine Four: Intrinsic Simplicial and Manifold Calculus** | Doing dynamical Regge gravity without fixed coordinate axes, and preventing angle and gauge-field updates from leaving the manifold | Gram matrix $G_\sigma$, inward normal matrix $M_\sigma$, manifold exponential map, Whitney $1$-forms | Layer 3 `sim-geom::regge`, quaternion updates (`A-4`), 3D Euclidean Regge HMC (`QG-3A`), hard walls 1 and 4 (one-loop Collins) |

Next, we take each of these four engines apart in turn, from the most intuitive everyday picture to the most rigorous code implementation.

---

## 2.2 Engine One: Discrete Exterior Calculus (DEC) — The Art of Doing Calculus Without Coordinate Axes

### 2.2.1 Plain-Language Intuition: Return Each Physical Quantity to Its Natural Home

The habit of traditional numerical simulation (finite differences) is to cram temperature, electric field, magnetic field, and charge density all onto "vertices $(i, j, k)$" and then cobble derivatives together from $(f_{i+1} - f_{i-1})/(2a)$. Once the mesh is no longer cubic (for example, our $D_6 \to H_3$ icosahedral quasicrystal), such cobbled-together derivatives immediately break down; even the most basic physical laws $\nabla \cdot \mathbf{B} = 0$ (no isolated magnetic flux leakage) and $\nabla \times (\nabla f) \equiv 0$ (the curl of an electrostatic field is zero) show glaring errors, and in the end the method literally gives the massless photon a "fake mass"!

The core philosophy of **discrete exterior calculus (DEC)** is breathtakingly beautiful: **different physical quantities naturally live on geometric elements of different dimensions; they should not all be crammed onto vertices!**

| Differential form | Which geometric element does it live on? | Physical meaning (an example that is immediately clear) | Its embodiment in `e8-simulator` |
| :---: | :--- | :--- | :--- |
| **$0$-form** | **Vertex ($0$-cell, Vertex $u$)** | The "scalar value" at a point: temperature, gravitational potential $\Phi_u$, wavefunction $\psi_u$, Higgs field $H_u$ | Gravitational potential, Higgs field, ADM conformal factor |
| **$1$-form** | **Directed edge ($1$-cell, Edge $e = u \to v$)** | The "line integral" along a path: the voltage difference between two points, the gauge-link phase $A_e = \int_u^v \mathbf{A}\cdot\mathrm{d}\mathbf{l}$ | Gauge link and Peierls phase $e^{iA_{uv}}$ |
| **$2$-form** | **Directed face ($2$-cell, Face $f$)** | The "surface integral" across a window: the magnetic flux through a polygonal face $F_f = \iint_f \mathbf{B}\cdot\mathrm{d}\mathbf{S}$ | Magnetic flux (Meissner screening, $SU(2)$ flux) |
| **$3$-form** | **Cell ($3$-cell, Cell $V_u$)** | The "volume integral" inside a room: the total charge inside the room, total probability $P_u = V_u \lvert\psi_u\rvert^2$ | Charge density, total probability |

### 2.2.2 Topological Derivatives: $\mathrm{d}_0, \mathrm{d}_1$ and the Identity $\mathrm{d}_1\mathrm{d}_0 \equiv 0$ That Never Breaks

Once physical quantities are back in their own homes, the "gradient, curl, divergence" that students struggle with most in calculus all reduce to **purely topological boundary operations that only add and subtract (you do not even need to know how long an edge is!)**:

1. **Discrete gradient $\mathrm{d}_0$ ($0$-form $\to$ $1$-form)**:
   For a directed edge $e = (u \to v)$ from $u$ to $v$, the gradient of a vertex function $f$ is simply the value at the endpoint minus the value at the start point:
   $$(\mathrm{d}_0 f)_{u \to v} \;=\; f_v - f_u.$$
   *(Exactly matching the fundamental theorem of calculus $\int_u^v \nabla f \cdot \mathrm{d}\mathbf{l} = f(v) - f(u)$, with zero approximation error!)*

2. **Discrete curl $\mathrm{d}_1$ ($1$-form $\to$ $2$-form)**:
   For a $2$-face $f$ bounded by a loop of edges, the curl of the edge vector field $A_e$ is the sum around the boundary of the face:
   $$(\mathrm{d}_1 A)_f \;=\; \sum_{e \in \partial f} \sigma_{f, e}\,A_e, \qquad \sigma_{f, e} \in \{+1, -1\}$$
   (where $\sigma_{f, e} = +1$ means edge $e$ runs in the same direction as the counterclockwise boundary of face $f$, and $-1$ means the opposite direction; in `sim-geom` this is read off by `decode_face_edge`).
   *(Exactly matching Stokes' theorem $\iint_f (\nabla \times \mathbf{A})\cdot\mathrm{d}\mathbf{S} = \oint_{\partial f} \mathbf{A}\cdot\mathrm{d}\mathbf{l}$!)*

3. **Exact cancellation: why does $\mathrm{d}_1 (\mathrm{d}_0 f) \equiv 0$ hold exactly, down to machine precision?**
   Substitute the gradient $A = \mathrm{d}_0 f$ into the curl $\mathrm{d}_1$ and walk once around any closed polygonal face $u_0 \to u_1 \to u_2 \to \dots \to u_0$:
   $$\big(\mathrm{d}_1(\mathrm{d}_0 f)\big)_f = (f_{u_1} - f_{u_0}) + (f_{u_2} - f_{u_1}) + \dots + (f_{u_0} - f_{u_{k-1}}) \;\equiv\; \mathbf{0}!$$
   The sum telescopes exactly! This means that **whatever the mesh — cubic, quasicrystalline, or a crooked curved space — the gauge transformation $A \to A + \mathrm{d}_0 \chi$ never changes the magnetic flux $F_f$ of any face**! This is precisely why we measured a photon mass $M_\gamma < 10^{-12}$ in `C-1`, a gauge error $\le 4.44\times 10^{-16}$ in `A-1`, and $\|\mathrm{d}_1\mathrm{d}_0\| \approx 1.6\times 10^{-29}$ in the 5V spin-2 graviton on-lattice speed-of-light lock (`A-2`) with on-lattice Maxwell!

### 2.2.3 Where Does the Geometric Ruler Live? — The Hodge Star ($\star_0, \star_1, \star_2$)

We just said that $\mathrm{d}_0, \mathrm{d}_1$ care only about "who is connected to whom" (pure topology). So where is the **true geometric information** — how long distances are, how large areas are, whether space is curved — hidden? It is all concentrated in three sets of purely diagonal geometric weights — the **Hodge star**:

In our 3D space there are two mutually perpendicular dual meshes:
* **Primal mesh (Delaunay)**: vertices are quasicrystal lattice sites $u$, and edges are center-to-center lines $\ell_{uv} = \|\mathbf{x}_v - \mathbf{x}_u\|$;
* **Dual mesh (Voronoi)**: each vertex $u$ claims "all the space closest to itself", forming a convex polyhedral room (a Voronoi cell of volume $V_u$); each primal edge $(u, v)$ passes perpendicularly through the shared wall between the two rooms (a Voronoi 2-face of area $A_{uv}^*$).

The DEC Hodge star is simply "**dual geometric size $\div$ primal geometric size**":

$$\star_{0, u} = V_u \;\;(\text{room volume}), \qquad \star_{1, uv} \equiv w_{uv} = \frac{A_{uv}^*}{\ell_{uv}} \;\;(\text{wall area} \div \text{edge length}), \qquad \star_{2, f} = \frac{\ell_f^*}{A_f} \;\;(\text{dual edge length} \div \text{primal area}).$$

* **Physical intuition (why does $w_{uv} = A_{uv}^*/\ell_{uv}$ look like a conductance?)**: Imagine heat flow or probability flow going from room $u$ through the shared wall into room $v$ — a larger wall area $A_{uv}^*$ makes flow easier, and a greater distance $\ell_{uv}$ makes it harder, so the "conductance weight" (cotangent / Voronoi weight) is naturally $w_{uv} = A_{uv}^* / \ell_{uv} > 0$!
* **Divergence-theorem self-check (`voronoi_divergence_error < 1e-14`)**: for any closed convex polyhedral Voronoi room, the signed area vectors of all its walls must sum to exactly zero:
  $$\sum_{v \sim u} A_{uv}^*\,\hat{\mathbf{n}}_{uv} = \mathbf{0} \quad\Longleftrightarrow\quad \sum_{v \sim u} w_{uv}\,(\mathbf{x}_v - \mathbf{x}_u) = \mathbf{0}.$$
  As long as this residual stays below $10^{-14}$, the discrete Laplacian of a linear function $f(\mathbf{x}) = \mathbf{k}\cdot\mathbf{x}$ is guaranteed to vanish exactly (first-order exact consistency), and this is one of the strictest geometric gatekeepers in the entire `sim-geom` repository!

### 2.2.4 The Discrete Laplacian and the Numerical Pitfall of the "Symmetric Similarity Transform"

Combining the topology $\mathrm{d}_0$ with the geometry $\star_0, \star_1$ produces the **discrete Laplacian**, the operator that appears most often in the whole simulator:
$$(-\Delta_{\mathrm{DEC}}\psi)_u \;=\; \frac{1}{V_u}\sum_{v \sim u} w_{uv}\,(\psi_u - \psi_v) \;=\; \frac{1}{V_u}\Big(D_u\,\psi_u - \sum_{v \sim u} w_{uv}\,\psi_v\Big), \qquad D_u \equiv \sum_{v \sim u} w_{uv}.$$

**Critical numerical pitfall (why does $\sqrt{V_u V_v}$ always appear in the code?)**:
Because the Voronoi room volumes $V_u$ in the $D_6 \to H_3$ quasicrystal are not all exactly equal, the naively written matrix $L_{uv} = V_u^{-1}(D_u\delta_{uv} - w_{uv})$ **is not symmetric** ($L_{uv} \neq L_{vu}$)! Feed it directly to a real-symmetric eigensolver and it will produce wrong results on the spot.

**The elegant exact solution (a volume-weighted basis change)**: define the normalized field vector $\varphi_u \equiv \sqrt{V_u}\,\psi_u$; the inner product becomes the standard Euclidean inner product $\sum_u V_u \psi_u^* \chi_u = \sum_u \varphi_u^* \widetilde{\chi}_u$, and the Laplacian turns into the **strictly real-symmetric (strictly Hermitian once a $U(1)$ magnetic field is added) positive-semidefinite matrix** $K$:
$$K_{uu} = \frac{D_u}{V_u}, \qquad K_{uv} = -\frac{w_{uv}}{\sqrt{V_u V_v}}\,e^{i\theta_{uv}} \quad (u \sim v).$$
*(Note: when we solve the discrete Poisson equation $(-\Delta_{\mathrm{DEC}})\Phi = -g\rho$ in the BMV gravity-induced quantum entanglement setup (`QG-2A`) ($\Phi<0$ is the attractive potential, matching the real code `cg3_self_gravity.rs`), the right-hand side must **necessarily** be multiplied by $\sqrt{V_u}$ when switching to the $\varphi$ basis, namely $K \widetilde{\Phi} = -g\sqrt{V}\rho$ — forgetting this $\sqrt{V_u}$ produces fatal spurious noise on nonuniform quasicrystal cells, and this is the measure correction we explicitly codified as a hard rule in `v0.5` `QG-2A`!)*

---

## 2.3 Engine Two: Sparse Linear Algebra, Chiral Halving, and Real-Time Spectral Evolution

### 2.3.1 Why Must We Move from Dense Matrices to a Zero-Dependency Sparse Engine (`sim-fields::sparse`)?

When we enlarge the quasicrystal spherical cavity to $R_{\mathrm{int}} = 18$ ($V = 23{,}913$ vertices, used in `B-2` to verify the Virial `0.9948`):
* **Dense matrix**: storing $23{,}913 \times 23{,}913$ `f64` values requires **$4.57\,\mathrm{GB}$ of memory**, and one full eigendecomposition ($O(V^3)$) takes hours!
* **Actual neighbor count**: in the 3D Voronoi mesh, each vertex connects on average to only **$13\text{--}15$ neighbors**! Fully **$99.94\%$ of the matrix entries are zero**!

So in Zone A we built the sparse engine `crates/sim-fields/src/sparse/`: 5 files, strictly zero external dependencies, zero `unsafe`:

1. **Compact `u32` CSR format (`csr.rs`)**: stores only the nonzero values `values`, the column indices `col_idx: Vec<u32>`, and each row's start `row_ptr: Vec<u32>`. At $V = 23{,}913$ the whole matrix occupies only **about $4\,\mathrm{MB}$** (a thousandfold reduction!), and one matrix-vector product `spmv` ($O(V)$) takes less than $1$ millisecond!
2. **Warm-start Jacobi-PCG (`pcg.rs`)**: solves large positive-definite linear systems $K x = b$ (for example the Poisson equation in every self-gravity iteration of `G-3` / `H-1A` / `B-2`). Conjugate gradients (CG) with the diagonal preconditioner $M = \operatorname{diag}(K)$, plus a "warm start" (using the previous iteration's gravitational potential as the initial guess), converges to a relative error `< 1e-15` in a dozen or so steps!
3. **Preconditioned Block Davidson / Thick-Restart Block Lanczos (`lanczos.rs`)**:
   When we compute 3d/1f nuclear orbitals (the ten-thousand-site bulk phase, `C-3b`) or a self-gravity star's ground state (`G-3`), we often need only the lowest $k = 1\text{--}15$ energy levels and do not need to compute all $10{,}000$ high-energy noise levels.
   * Core intuition: project the "huge $V \times V$ problem" onto a small Krylov subspace built dynamically from the residuals (dimension only $m \approx 30\text{--}60$), then solve the resulting small eigenvalue problem;
   * Why use **Block (block size $b = 6$)**? Because the $D_6$ quasicrystal has exact $5$-fold ($d$-wave) and $6$-fold ($2I$ magnetic monopole) degeneracies! Single-vector Lanczos easily misses degenerate states, whereas the $b = 6$ block version captures all the $5$-fold or $6$-fold degenerate petals in a single pass; at $V = 10{,}489$ it spends only **`1.166 s`** and uses only **`1.59 MB`** of memory, with a degeneracy-splitting accuracy of **`9.33e-15`**!

### 2.3.2 Zero-Allocation Chebyshev Real-Time Evolver (`chebyshev.rs`) — Why Can Time Reversal Be Accurate to $10^{-14}$?

In quantum mechanics (Q1), the exact time evolution of a wavefunction is given by the matrix exponential:
$$\psi(t + \Delta t) \;=\; e^{-i H \Delta t}\,\psi(t).$$
If we brute-force it with ordinary Euler or RK4, the wavefunction's total probability $\sum |\psi_u|^2$ slowly drifts as the steps accumulate (breaking unitarity); computing a dense matrix exponential directly is utterly impossible at $V = 7{,}039$ (`S-1` light cone).

**The magic of the Chebyshev polynomial expansion**:
First use 12 Lanczos steps to estimate the upper and lower spectral bounds $[E_{\min}, E_{\max}]$ of $H$, and linearly rescale $H$ back to the standard interval $[-1, +1]$:
$$H_{\mathrm{scaled}} = \frac{H - \bar{E} I}{\Delta E}, \qquad \bar{E} = \frac{E_{\max} + E_{\min}}{2}, \qquad \Delta E = \frac{E_{\max} - E_{\min}}{2}.$$
Then use the famous **Jacobi–Anger exact expansion**:
$$e^{-i H \Delta t} \;=\; e^{-i \bar{E}\Delta t}\,\left[J_0(\alpha)\,T_0(H_{\mathrm{scaled}}) + 2\sum_{k=1}^{M} (-i)^k J_k(\alpha)\,T_k(H_{\mathrm{scaled}})\right], \qquad \alpha = \Delta E\,\Delta t,$$
where $J_k(\alpha)$ are Bessel functions of the first kind (computed in Zone A in pure Rust by Miller backward recursion to $< 10^{-14}$), and $T_k$ satisfies the remarkably simple two-term recurrence $T_{k+1}(x) = 2x T_k(x) - T_{k-1}(x)$!

This yields three key properties:
1. **Superexponential convergence**: once the number of terms $M$ slightly exceeds $\alpha = \Delta E\,\Delta t$, $J_k(\alpha)$ drops factorially to $< 10^{-16}$ (machine precision), so each step is almost **exactly unitary** (in `S-1`, 128 steps out and 128 steps back, 256 steps in total, the norm drift is only **`-3.48e-14`**!);
2. **Zero heap allocation**: all scratch arrays are preallocated in `ChebyshevWorkspace`, the inner time-stepping loop performs **0 `malloc` calls**, and separate real/imaginary arrays (SoA) let `spmv_on_complex_soa` run in a single pass;
3. **Exact time reversal**: replace $\Delta t$ by $-\Delta t$ and run the same number of steps backward, and the wave packet shrinks back to its origin with no error beyond the numerical residuals quoted below (measured: $2.98\times 10^{-14}$ in `S-1`, $2.33\times 10^{-15}$ for the `A-8` monopole wave packet, and $1.63\times 10^{-14}$ in the `v0.7` hard wall 2 genuine $16V$ chiral quench)!

### 2.3.3 Chiral Dimension Halving ($4V \to 2V$) and the Lean 4 Proof

For a 4-component Dirac fermion in 3D space (`C-1` spectral-action heat kernel), the original Wilson–Dirac matrix $H_W$ is as large as $4V \times 4V$. But we found an exact unitary transformation $U_\Sigma$ (which diagonalizes $\gamma_5$) that turns $H_W$ into an **exact block anti-diagonal matrix**:
$$U_\Sigma^\dagger\, H_W\, U_\Sigma \;=\; \begin{pmatrix} 0 & A^\dagger \\ A & 0 \end{pmatrix}, \qquad A \;=\; W \otimes I_2 + i K \;\in\; \mathbb{C}^{2V \times 2V}.$$
Squaring it immediately makes it block diagonal:
$$U_\Sigma^\dagger\, H_W^2\, U_\Sigma \;=\; \begin{pmatrix} A^\dagger A & 0 \\ 0 & A A^\dagger \end{pmatrix}!$$
Because $A^\dagger A$ and $A A^\dagger$ have exactly the same nonzero eigenvalues, we only need to diagonalize a matrix of half the dimension ($2V \times 2V$) to recover all $4V$ energy levels and wavefunctions — for an $O(N^3)$ eigendecomposition this directly cuts compute by a factor of **$2^3 = 8$** and memory by a factor of **$4$**! This entire block algebra is completely locked down by the **24 `sorry`-free theorems** in `lean/E8Simulator/ChiralHalving.lean`.

---

## 2.4 Engine Three: Symplectic Geometry and Gaussian Vacuum States (How Do We Compute the Q3 Quantum Entanglement Entropy?)

The question that puzzles many non-specialist readers most is: **"There is not even a single particle in space (a vacuum), so why is there entropy? How on earth does your code compute the black-hole area law?"**

### 2.4.1 Plain-Language Intuition: Picture the Vacuum as a Three-Dimensional Spring Mattress Made of $V$ Balls Connected by Springs

In second quantization (Q3), a free scalar field $\hat{\phi}(\mathbf{x})$ on a quasicrystal lattice with $V$ vertices is, mathematically, exactly equivalent to **$V$ quantum harmonic oscillators connected to one another by springs (matrix $K$)**:
$$\hat{H}_{\mathrm{field}} \;=\; \frac{1}{2}\sum_{u=1}^V \hat{\pi}_u^2 \;+\; \frac{1}{2}\sum_{u, v = 1}^V \hat{\phi}_u\,K_{uv}\,\hat{\phi}_v.$$
Although the ground state (the vacuum $|0\rangle$) contains "not a single excited particle", the Heisenberg uncertainty principle makes every ball on a spring undergo **quantum zero-point vibration**; and because the spring $K_{uv}$ pulls on the balls at $u$ and its neighbor $v$, **the instant the left ball jumps up, the right ball is dragged along with it — this is the spatial quantum entanglement naturally present in the vacuum!**

### 2.4.2 Two Magic Matrices $(X, P)$ Package the Entire Infinite-Dimensional Vacuum State

For such a quadratic Hamiltonian, the vacuum ground state $|0\rangle$ is a **pure Gaussian wave functional**. Gaussian states have a wonderful mathematical property (Wick's theorem): you do not need to keep track of a Hilbert-space state vector of astronomical dimension; **you only need to remember two $V \times V$ real symmetric positive-definite "covariance matrices" $X$ and $P$** to describe the entire vacuum state losslessly, with $100\%$ fidelity:
$$X_{uv} \;\equiv\; \langle 0 | \hat{\phi}_u \hat{\phi}_v | 0 \rangle \;=\; \frac{1}{2}\big(K^{-1/2}\big)_{uv}, \qquad P_{uv} \;\equiv\; \langle 0 | \hat{\pi}_u \hat{\pi}_v | 0 \rangle \;=\; \frac{1}{2}\big(K^{+1/2}\big)_{uv}.$$
Note that for the universe as a whole, $X P = \frac{1}{4} I_V$ (each normal mode sits exactly at the Heisenberg uncertainty lower bound $\Delta x \Delta p = \frac{1}{2}$, so the whole universe is a pure state and its total entropy is exactly $0$!).

### 2.4.3 Cut Out a Ball (Subregion $A$) $\implies$ Williamson Symplectic Spectrum $\implies$ Entanglement Entropy and the Area Law!

Now, as if with an invisible pair of scissors, draw a ball of radius $R_A$ (or a black-hole horizon $r_H$) in space; call the vertices inside it region $A$ ($N_A$ in total) and those outside region $B$. If an observer can measure only the interior of $A$ and cannot see $B$ (in quantum mechanics this is called "taking the partial trace over $B$"), the operation is incredibly simple for a Gaussian state — **just extract the $N_A \times N_A$ upper-left submatrices $X_A, P_A$ corresponding to region $A$ from $X$ and $P$!**

Something magical happens: because the springs crossing the boundary $\partial A$ have been cut, $X_A P_A$ **is no longer equal to $\frac{1}{4} I_{N_A}$**! By the **Williamson symplectic diagonalization theorem**, the symplectic eigenvalues are the square roots of the eigenvalues of the product matrix $C_A = X_A^{1/2} P_A X_A^{1/2}$ (a symmetric positive-definite matrix similar to $X_A P_A$, with exactly the same positive real eigenvalues):
$$\nu_k \;=\; \sqrt{\mathrm{eig}_k\big(X_A^{1/2} P_A X_A^{1/2}\big)} \;\ge\; \frac{1}{2} \qquad (k = 1, \dots, N_A).$$
* **Physical meaning**: each $\nu_k$ is the "Heisenberg uncertainty" of the $k$-th effective mode in region $A$. Modes far from the boundary, deep in the ball's interior, are barely entangled with the outside, so $\nu_k \approx \frac{1}{2}$; only **modes pressed against the boundary surface $\partial A$, with their springs cut**, have $\nu_k$ strictly greater than $\frac{1}{2}$!
* **Exact von Neumann entanglement entropy formula**:
  $$S_{\mathrm{EE}}(A) \;=\; \sum_{k=1}^{N_A} s(\nu_k), \qquad s(\nu) \;\equiv\; \left(\nu + \tfrac{1}{2}\right)\ln\left(\nu + \tfrac{1}{2}\right) - \left(\nu - \tfrac{1}{2}\right)\ln\left(\nu - \tfrac{1}{2}\right).$$
  Since only modes whose springs are cut at the boundary have $\nu_k > \frac{1}{2}$ and contribute nonzero entropy, the total entanglement entropy $S_{\mathrm{EE}}(A)$ is naturally proportional to the boundary **surface area $A$** (not the volume $V$) — this is the microscopic origin of the famous **entanglement area law** ($S_{\mathrm{EE}} = \alpha\, A / a^2$) and of the black-hole Bekenstein–Hawking entropy $S_{\mathrm{BH}} = A / (4 G_N)$!

* **Engineering detail: the exact theoretical floor of IEEE-754 FP64**:
  When we take the whole system, $A = \text{all}$, so theoretically $\nu_k \equiv \frac{1}{2}$, but floating-point diagonalization introduces a tiny positive rounding error $\delta_k \sim 10^{-15}$. The function $s(\nu)$ has a logarithmically singular derivative, so substituting $\nu = \frac{1}{2} + \delta$ gives:
  $$s\!\left(\tfrac{1}{2} + \delta\right) \;\approx\; \delta\,(1 - \ln\delta) \;\approx\; 10^{-15} \times 35.5 \;\approx\; 3.55\times 10^{-14}\;\text{(per mode)}.$$
  So in the `A-7` $N = 606$-dimensional double-wall pure-state test, the true FP64 pure-state entropy floor without cheating with a clamp is $\sim 303 \times 3.55\times 10^{-14} \approx 1.1\text{--}3.0\times 10^{-11}$! In `e8-simulator`, `full_entropy` always computes the full matrix faithfully and never hardcodes a short-circuit return of `0`; as a result, the full-system pure-state entropy consistently lands near this theoretical floor.

* **Exact Gaussian modular Hamiltonian first law (`B-3` measured error $9.5\times 10^{-9}\text{--}2.3\times 10^{-6}$)**:
  For any infinitesimal geometric or mass perturbation $\delta K \implies (\delta X_A, \delta P_A)$, the first-order variation of the entanglement entropy is exactly equal to the change in the expectation value of the modular Hamiltonian $\hat{K}_{\mathrm{mod}} = -\ln\hat{\rho}_A$:
  $$\delta S_{\mathrm{EE}}(A) \;=\; \delta\langle \hat{K}_{\mathrm{mod}} \rangle \;=\; \frac{1}{2}\mathrm{Tr}\!\left(H_X\,\delta X_A + H_P\,\delta P_A\right),$$
  where $H_X, H_P$ are recovered by inverting the Williamson symplectic transformation (their $2\times 2$ algebraic positive-definiteness is also locked down by `QuantumGravity.lean`). This is, quite precisely, a direct numerical test of Jacobson's (1995) "spacetime thermodynamics $\implies$ Einstein field equations" on a discrete quasicrystal!

---

## 2.5 Engine Four: Purely Intrinsic Simplicial Calculus and Manifold Updates (Throw Away $(x, y, z)$ Completely!)

The first three engines mostly still rest on the assumption that each vertex has an $(x, y, z)$ coordinate. But once we enter **Layer 3 dynamical Regge quantum gravity** (where the edge lengths of spacetime itself fluctuate freely) or work with a **non-Abelian $SU(2)$ gauge field (`A-4`)**, external background coordinates $(x, y, z)$ simply no longer exist! We need a fourth engine.

### 2.5.1 Manifold Exponential Updates: Why Can't We Just Add and Subtract for $SU(2)$ or Edge Lengths?

* **Non-Abelian $SU(2)$ links (`A-4` hedgehog magnetic monopole)**: each edge's link $U_e \in SU(2)$ is actually a **unit quaternion $q_e = (q_0, \mathbf{q}) \in S^3$** (living on the four-dimensional unit sphere, $\|q_e\|_2 = 1$). If you update it as $q_e \leftarrow q_e - \eta g$, treating it like an ordinary number, it falls off the sphere in one step; the correct procedure is an **exact exponential map** along the tangent-space Lie algebra $\mathfrak{su}(2)$:
  $$q_e^{\mathrm{new}} \;=\; \exp(-\eta\,\mathbf{g}_e)\cdot q_e, \qquad \exp(\mathbf{v}) \equiv \left(\cos\|\mathbf{v}\|,\;\frac{\sin\|\mathbf{v}\|}{\|\mathbf{v}\|}\mathbf{v}\right) \in S^3,$$
  guaranteeing that it stays strictly on the $SU(2)$ group manifold with zero drift!
* **Dynamical Regge edge lengths (`sim-geom::regge`)**: edge lengths $\ell_e$ must be strictly positive ($\ell_e > 0$). We switch to **logarithmic edge-length variables** $\sigma_e \equiv \ln\ell_e \in (-\infty, +\infty)$, so that $\ell_e = e^{\sigma_e}$ is positive by construction, and then use the logarithmic volume barrier $-\mu_B \sum_\sigma \ln\det G_\sigma$ together with a Sylvester positive-definiteness test to prevent tetrahedra from ever inverting!

### 2.5.2 From 6 Edge Lengths to Tetrahedron Geometry: A Conceptual Picture

The core idea here is that the complete 3D geometry of a tetrahedron is determined by its 6 edge lengths, with no external Cartesian coordinates needed. Arrange the squared edge lengths into the $3\times 3$ intrinsic Gram matrix $G_\sigma$; Sylvester's criterion then decides whether the tetrahedron is valid, and $\frac{1}{6}\sqrt{\det G_\sigma}$ gives its volume. Extending $G_\sigma^{-1}$ to the $4\times 4$ inward normal matrix $M_\sigma$ lets you read off the dihedral angles, the Regge deficit angles, and the Schläfli identity. The full matrix derivation, zero-cancellation atan2, and numerical checks are all in Chapter 4 §4.2; this manual keeps only the skeleton needed for lookup.

* **$G_\sigma$**: validity, volume;
* **$M_\sigma$**: dihedral angles, deficit angles, and curvature;
* **Numerical locks**: single-tetrahedron Schläfli residual (2.22e-16); global deep-edge EH gradient agreement (2.43e-14).

### 2.5.3 P1 FEM and Whitney 1-Forms: An Architecture Index

Dynamical edge lengths can drive the traditional Voronoi dual weights negative. The approach in Chapter 4 §4.5 assembles the $P_1$ stiffness $K^{(0)}$ and the Whitney 1-form $S^{(1)}$ directly from $G_\sigma \succ 0$: both are naturally positive-semidefinite and preserve $S^{(1)}\mathrm{d}_0 \equiv 0$ exactly. Here we only record the interface and the guarantees; see Chapter 4 §4.5 for the full construction, Lean anchors, and code paths.

---

## 2.6 Summary Table of This Chapter's Code, Lean 4 Anchors, and Audit Locks

| Mathematical engine | Core Rust files (Zone A / B) | Corresponding Lean 4 theorems (zero `sorry`) | Key automated numerical locks |
| :--- | :--- | :--- | :--- |
| **Engine One: DEC** | `sim-geom/src/{lattice,engine,snapshot}.rs` | `MetricRuler.lean` (10 theorems, including the dual-dimension discrete Weyl `discrete_weyl_edge_identity`) | 23 geometric locks (`voronoi_divergence_error < 1e-14`), `A-1` gauge $\le 4.4\times 10^{-16}$ |
| **Engine Two: Sparse and Chiral** | `sim-fields/src/sparse/{csr,lanczos,chebyshev,pcg}.rs`, `chiral.rs` | `ChiralHalving.lean` (24 theorems: $4V \to 2V$ block anti-diagonal and squared duality) | `sparse_audit_locks` 4/4 (`< 1e-12`), `S-1` time-reversal error `2.98e-14`, `A-8` time-reversal error `2.33e-15` |
| **Engine Three: Symplectic Geometry and Entropy** | `sim-search/src/suites/cqg_quantum_gravity.rs`, `cw3_self_consistent_qg.rs`, `cw4_adaptive_horizon.rs` | `QuantumGravity.lean` (`pure_gaussian_symplectic_similarity`, `symmetric_2x2_real_discriminant`) | `QG-1A` pure-state zeroing `< 1e-11`, `B-3` modular first law `9.5e-9..2.3e-6`, `B-4` slope error `1.1%` |
| **Engine Four: Intrinsic Simplex** | `sim-geom/src/regge/{simplex,complex,action}.rs`, `cw2_su2_monopole.rs`, `cw7_regge_collins_oneloop.rs` | `ReggeGeometry.lean` (`regular_tet_two_gram_det`, `regular_tet_schlafli_symmetry`, `whitney_tet_curl_annihilates_grad`) | `regge_golden_locks` 6/6 (Schläfli `2.22e-16`), `cw7` de Rham `3.29e-15` / `3.23e-19` |

---

## 2.7 Self-Check After Reading This Chapter (4 Sentences to Confirm You Really Get It!)

1. **Why does DEC naturally protect the photon's zero mass?** — Because the electric field and gauge potential live on edges ($1$-forms) and the magnetic flux lives on faces ($2$-forms), while $\mathrm{d}_1\mathrm{d}_0 \equiv 0$ is a topological identity built from pure addition and subtraction, with head-to-tail cancellation, independent of the mesh shape.
2. **Why does $\sqrt{V_u V_v}$ always appear in the Laplacian matrices of `e8-simulator`?** — To convert the nonsymmetric operator of nonuniform Voronoi cells into the strictly symmetric/Hermitian matrix $K$ losslessly.
3. **Why does the "vacuum" grow entanglement entropy when you cut out half of it?** — Because the quantum zero-point springs crossing the boundary $\partial A$ are cut, producing boundary modes with $\nu_k > \frac{1}{2}$ in the subregion's Williamson symplectic spectrum, and the total entropy is naturally proportional to the boundary area.
4. **Why does dynamical Regge switch to logarithmic edge lengths $\sigma_e = \ln\ell_e$ and Whitney $1$-forms?** — Logarithmic edge lengths guarantee $\ell_e > 0$ and can never turn negative; Whitney $1$-forms are built directly on the intrinsic $G_\sigma \succ 0$, never trigger the obtuse negative-$\star_1$ trap, and preserve $S^{(1)}\mathrm{d}_0 \equiv 0$ exactly.

> **Preview of the next chapter (Chapter 3)**: With these four unified mathematical engines in hand, we will formally enter Part Two and, with our own hands, cut-and-project the **6-dimensional $D_6$ integer lattice into the 3D icosahedral quasicrystal $H_3$ (Layer 1)**, then lay down the **spatially varying ADM conformal ruler (Layer 2)** and see just how the icosahedral group $I_h/2I$ works its magic and drives the discretization error from $O(a^2)$ all the way down to $O(a^4)$!

---


# Part II: Three-Layer Regulators — The Scale-Free Spacetime Geometry Skeleton


# Chapter 3: Regulator Layers 1 & 2 — From the 6D $D_6$ Quasicrystal Cut-and-Project to the Spatially Varying ADM Conformal Ruler

> **Learning objectives for this chapter**: The previous two chapters built our worldview and four mathematical engines. We now step onto the central stage of `e8-simulator`: **Layer 1 and Layer 2 of the scale-free regulator**. By the end of this chapter you will understand:
>
> 1. **The real magic of the 6D cut-and-project**: how does a computer cut a regular 6D integer lattice $D_6$ along an oblique slice and project it into the 3D icosahedral quasicrystal $H_3$? Why is this crystal inherently self-similar under the golden ratio $\phi$?
>
> 2. Group theory demystified ($O_h$ vs. $I_h$ vs. $2I$): why must the cubic lattice $\mathbb{Z}^3$ split the $3d$ orbitals into `2+3` and mix $2p$ with $1f$, while the icosahedral quasicrystal **strictly forbids** $d$-wave splitting and pushes rotational error all the way to $O(a^4)$?
>
> 3. The Layer 1 uniform strain metric ($g = S^2$): when a gravitational wave or tidal field stretches space $4:1$, why can we not simply drag the vertices, and why must that stretch be paired with a contravariant internal-space window $S^{-1}$ to maintain the physical density $\rho_{\mathrm{phys}} \approx 1.00$?
>
> 4. The Layer 2 spatially varying ADM conformal ruler ($g_{ij}(\mathbf{x}) = \psi_c(\mathbf{x})^4\delta_{ij}$): how can genuine 3D Ricci curvature $R_u^{(3)}$ arise on a static quasicrystal point cloud, why must the ADM curvature peak at $\psi_c^* = \frac{5}{4}$, and how can a single pure-integer **discrete Weyl identity** cover both 4D ($\xi_4 = \frac{1}{6}$) and 3D ($\xi_3 = \frac{1}{8}$) at once?
>
> 5. **Flat, zero-allocation Voronoi engineering**: how do we build the 3D quasicrystal Voronoi complex for $V = 23{,}913$ vertices in `0.212 s` while keeping the divergence error $< 10^{-14}$?

## 3.1 Plain-Language Intuition: How Do We Build a Perfect 3D Scaffold That Has No Directional Bias and Never Collapses into a Sheet?

Imagine deploying a uniform sensor array across a spherical swimming pool to measure water waves:

* Method A (cubic grid $\mathbb{Z}^3$): sensors sit on a regular array along the three axes. The advantage is the extremely uniform spacing; the fatal flaw is that the axial and diagonal directions are inherently different, so a wave traveling obliquely suffers $O(a^2)$ distortion.

* **Method B (random Poisson points)**: scatter the sensors at random in the water. The statistical average has no preferred direction; the fatal flaw is that extremely flat gaps (slivers) will inevitably appear locally, with four points lying almost on one sheet of paper, driving the calculus operators into extreme numerical ill-conditioning.

* Method C (higher-dimensional cut-and-project quasicrystal $D_6 \to H_3$): this is the third path that nature revealed in 1982 (Shechtman's Nobel Prize in Chemistry) — first arrange a perfectly regular crystal in 6D space, then cut it with a 3D slice at an irrational slope, the golden ratio $\phi$!

A familiar 2D-to-1D picture makes the cut-and-project method immediately clear:

1. Draw a regular sheet of square graph paper, the 2D lattice $\mathbb{Z}^2$;

2. Draw a line of irrational slope $1/\phi$ (representing our physical space $E_\parallel$);

3. Open a strip window of fixed width on both sides of this line (representing the internal-space window $W_\perp$);

4. Project every grid point inside the window perpendicularly onto the line!

The resulting point set on the line **never repeats (it is nonperiodic)**, yet because the original 2D grid points are separated by fixed distances, the projected points **neither pile up nor leave large holes** (mathematically a **Delone uniformly discrete set**); and scaling the whole point set by $\phi$ yields a structure self-similar to the original! Upgrade this 2D $\to$ 1D operation to **6D** $\to$ **3D** and you get the geometric ancestor of our entire simulator — the $D_6 \to H_3$ icosahedral quasicrystal.

## 3.2 Unified Mathematical Derivation (Part 1): $D_6 \to H_3$ Cut-and-Project, Pisot Self-Similarity, and Group-Theoretic Properties

### 3.2.1 The 6D $D_6$ Lattice and the Orthogonal Decomposition $\mathbb{R}^6 = E_\parallel \oplus E_\perp$

The 6D face-centered hypercubic lattice $D_6$ (exactly the core 6D substructure of the $E_8$ root lattice under the icosahedral projection) has an extremely simple definition: it consists of all 6D integer vectors whose coordinates sum to an even number:

$$
D_6 \;=\; \left\{\,\mathbf{n} = (n_1, n_2, n_3, n_4, n_5, n_6) \in \mathbb{Z}^6 \;\middle\vert\; \sum_{i=1}^{6} n_i \equiv 0 \pmod{2}\,\right\}.
$$

We introduce the golden ratio $\phi \equiv \frac{1 + \sqrt{5}}{2} \approx 1.6180339887$ and its Galois conjugate $\bar{\phi} \equiv -\phi^{-1} = \frac{1 - \sqrt{5}}{2} \approx -0.6180339887$, satisfying $\phi^2 = \phi + 1$. We arrange the 6 pairs of antipodal vertex directions of the regular icosahedron into two $3\times 6$ orthogonal projection matrices $\Pi_\parallel$ (mapping to the 3D physical space $E_\parallel$ in which we live) and $\Pi_\perp$ (mapping to the hidden 3D internal space $E_\perp$):

$$
\mathbf{x}_\parallel(\mathbf{n}) \;=\; \Pi_\parallel\,\mathbf{n} \;\in\; E_\parallel \cong \mathbb{R}^3, \qquad \mathbf{x}_\perp(\mathbf{n}) \;=\; \Pi_\perp\,\mathbf{n} \;\in\; E_\perp \cong \mathbb{R}^3.
$$

First, an analogy: shift that 2D strip window sideways and you cut a different cross-section of the same higher-dimensional crystal — this shift is the phason shift $\mathbf{c}_\perp$. The Galois conjugate $\bar{\phi}$ is the other face of the golden ratio: the same integer vector is measured with $\phi$ in physical space and with $\bar{\phi}$ in internal space, and only with both rulers in place does the quadratic form below come out exactly integral.

These projections satisfy an extremely elegant pure-integer Galois-trace quadratic-form identity over $\mathbb{Q}(\sqrt{5})$ (already locked down by `PisotPeriodicity.lean`):

$$
4\left(\Vert\mathbf{x}_\parallel\Vert^2 + \Vert\mathbf{x}_\perp\Vert^2\right) \;=\; \sum_{k} \left(2 a_k^2 + 2 a_k b_k + 3 b_k^2\right) \;\in\; \mathbb{Z}_{\ge 0}.
$$


Here $a_k, b_k \in \mathbb{Z}$ are the $\mathbb{Z}[\phi]$ algebraic-integer components of $2\mathbf{x}_\parallel$ in the icosahedral integer basis; the expression above is a Galois field-trace quadratic-form identity over $\mathbb{Q}(\sqrt{5})$ with positive-integer values ($\phi+\bar{\phi}=1$, $\phi^2+\bar{\phi}^2=3$), **not** the original 6D Euclidean length squared.

Now, in the internal space $E_\perp$, cut out a spherical window $W_\perp$ of radius $w_{\mathrm{cut}}$ (canonical value `CANONICAL_W0 = 0.80`) centered at the phason shift $\mathbf{c}_\perp \in \mathbb{R}^3$:

$$
\mathcal{P}(w_{\mathrm{cut}}, \mathbf{c}_\perp) \;=\; \Big\{\, a_0\,\mathbf{x}_\parallel(\mathbf{n}) \;\Big\vert\; \mathbf{n} \in D_6,\;\; \big\Vert\mathbf{x}_\perp(\mathbf{n}) - \mathbf{c}_\perp\big\Vert_2 \le w_{\mathrm{cut}} \,\Big\},
$$


where the normalization scale $a_0 = \rho_0^{+1/3}$ pins the volume-averaged number density exactly to $\rho_0 = \frac{16\pi}{15\sqrt{5}}\,w_{\mathrm{cut}}^3 \implies \rho_{\mathrm{phys}} \equiv 1.000$ (the code in `engine.rs` actually passes the reciprocal $a_{\mathrm{norm}} = \rho_0^{-1/3}$, and `lattice.rs` implements $\mathbf{x}_{\mathrm{phys}} = \mathbf{x}_{\mathrm{raw}}/a_{\mathrm{norm}}$, equivalent to $\mathbf{y} = a_0\mathbf{x}_{\parallel}$) (the average Voronoi-cell volume is exactly $1$!).

### 3.2.2 Pisot Golden-Ratio Self-Similarity and $\omega_{\log} = 13.057005211$

Why does a mysterious parameter-free number $\omega_{\log} = 13.057005211$ keep appearing in our simulator? It comes directly from the unique integer unimodular dilation matrix on $D_6$, $M_\phi \in GL(6, \mathbb{Z})$ ($\det M_\phi = -1$):

$$
M_\phi\Big\vert_{E_\parallel} \;=\; +\phi\,I_3, \qquad M_\phi\Big\vert_{E_\perp} \;=\; -\phi^{-1}\,I_3.
$$


This relation makes the key point clear:

* When you apply one integer transformation $M_\phi$ to the entire 6D $D_6$ lattice (a bijection onto $D_6$ itself, without adding or removing a single point!):

  * in the 3D physical space $E_\parallel$ that we see, all lattice points are exactly magnified by $\phi$;

  * at the same time, in the hidden 3D internal space $E_\perp$, all lattice points are scaled down by exactly $\phi^{-1}$ in the opposite direction!

* In other words, if you magnify the window radius $w_{\mathrm{cut}}$ by $\phi$ ($w_{\mathrm{cut}} \to \phi\,w_{\mathrm{cut}}$) and renormalize physical space back to unit density, the resulting point set is **exactly congruent** to the original!

* Therefore any physical quantity that depends on a dimensionless cutoff scale (such as the speed of light $c_{\mathrm{EM}}^2(w)$ of the 4D photon caliper and Pisot lock (`C-1`), or the log-periodic oscillations of the double-wall 3D harmonic frequency tower and two-loop RGE (`C-2`)) must exhibit exact discrete scale invariance (DSI) on the logarithmic scale $\ln\Lambda$, whose unique parameter-free angular frequency is:
  

  $$
  \omega_{\log} \;=\; \frac{2\pi}{\ln\phi} \;=\; \mathbf{13.057005211\dots}
  $$

  
  (`C-1` measures $c_{\mathrm{EM}}^2(0.80) = c_{\mathrm{EM}}^2(0.80\phi) = 0.997845$, with error $< 10^{-12}$! This is also the key frequency locked in the 2027 Roman Space Telescope $P(k)$ blind test.)

### 3.2.3 Group-Theoretic Properties: Why Can $I_h / 2I$ Push Rotational Error from $O(a^2)$ Down into $O(a^4)$?

This is discrete geometry's most beautiful advantage, and the mathematical reason why 3d/1f-like atomic orbitals, the Zeeman effect, and the Dirac magnetic monopole can outperform the cubic $\mathbb{Z}^3$ on $D_6$. In continuous 3D space, the spherical harmonics $Y_{\ell m}$ for angular momentum $\ell$ form the $(2\ell + 1)$-dimensional irreducible representation of the rotation group $SO(3)$ (with complete energy degeneracy). Once space is replaced by a discrete mesh, the only question is which finite point-group subgroup it retains:

First, a plain-language anchor: an **irreducible representation** can be thought of as a family of standing-wave petals that cannot be split apart under a given geometric symmetry. Cubic symmetry is not high enough to hold a complete set of 5 $d$-wave petals, so it is forced to split them into two families, `2+3`; icosahedral symmetry is high enough to hold all 5 petals intact. The table below shows how each angular-momentum family splits.

| Angular-momentum state (dimension) | Cubic group $O_h$ ($\mathbb{Z}^3$, order 48) decomposition | Icosahedral group $I_h$ ($D_6 \to H_3$, order 120) decomposition | Physical measurement consequence (verified in `e8-simulator`) | 
| ----- | ----- | ----- | ----- | 
| $\ell = 0$ ($s$-wave, 1D) | $A_{1g}(1)$ | $A_g(1)$ | Neither splits | 
| $\ell = 1$ ($p$-wave, 3D) | $T_{1u}(3)$ | $T_{1u}(3)$ | Neither splits | 
| $\ell = 2$ ($d$-wave, 5D) | $E_g(2) \oplus T_{2g}(3)$ (forced to split into `2+3`!) | $H_g(5)$ (strictly irreducible, zero splitting!) | `C-3` single-center: `D6` splitting `< 1e-12` vs. `Z^3` spurious splitting `0.109`; `A-6` Zeeman: `D6` 5 equally spaced lines `0.002%`! | 
| $\ell = 3$ ($f$-wave, 7D) | $A_{2u}(1) \oplus \mathbf{T_{1u}(3)} \oplus T_{2u}(3)$ | $G_u(4) \oplus T_{2u}(3)$ (no $T_{1u}$!) | The $f$-wave on `Z^3` mixes with $T_{1u}$ and $2p$ to produce spurious overlap; `D6` strictly preserves `4+3` and group theory forbids $2p$–$1f$ mixing! | 
| $j = 5/2$ (magnetic-monopole spinor, 6D) | Double-cover group $2O$ (order 48): $E_{5/2}(2) \oplus G_{3/2}(4)$ (`2+4`!) | Double-cover group $2I$ (order 120): $I_{5/2}(6)$ (strictly 6-fold irreducible!) | `M-1` ($n_D = 5$): `D6` 6-fold state splitting `< 1e-12` vs. `Z^3` split into `2+4` (an error $1.9\times 10^{13}\times$ larger)! | 

Why does bulk convergence jump straight to $O(a^4)$?
In a momentum (Taylor) expansion of the discrete Laplacian, the lowest-order anisotropy tensor that breaks spherical symmetry appears at fourth order ($k_x^4 + k_y^4 + k_z^4$, corresponding to the $\ell = 4$ cubic harmonic, producing an $O(a^2 k^4)$ error).

* The cubic group $O_h$ permits an $\ell = 4$ invariant, so the error stays stuck at $O(a^2)$;

* The lowest nontrivial spherical-harmonic invariant of the icosahedral group $I_h$ appears only at $\ell = 6$! Every $\ell = 2, 4$ anisotropy tensor **vanishes exactly** under $I_h$ symmetry averaging, so the discrete error jumps two orders to $O(a^4)$! (In the `B-1` / `C-3b` bulk measurement at $L = 3.0,\; V = 10{,}353$, `D6` yields $\gamma_{D_6} = 4.197$, decisively better than `Z^3`'s $\gamma_{\mathbb{Z}^3} = 2.029$ by $22.9\sigma$!)

## 3.3 Unified Mathematical Derivation (Part 2): The Layer 1 Uniform SPD Strain Metric ($g = S^2$)

Now upgrade space from flat Euclidean space to **Layer 1: a spatially uniform symmetric positive-definite (SPD) strain metric with constant components** $g_{ij}$ (for example, a long-wavelength linear gravitational wave or a uniform quadrupolar tidal field passing through our experimental cavity).

### 3.3.1 Why Can We Not Simply Stretch Physical Space? — The Contravariant Window $S^{-1}$ and Conversion Laws

Given any $3\times 3$ symmetric positive-definite metric matrix $g = g^{\mathsf{T}} \succ 0$, there exists a unique symmetric positive-definite square-root matrix $S = g^{1/2}$ (satisfying $S^{\mathsf{T}} = S,\; S^2 = g$, computed exactly in `sim-geom` by `MetricSqrt`).

Physically, the metric $g$ means that the true physical distance between two points becomes $\mathrm{d}s^2 = \mathrm{d}\mathbf{x}^{\mathsf{T}} g\,\mathrm{d}\mathbf{x} = \|S\,\mathrm{d}\mathbf{x}\|_2^2$. So we apply an active linear map to the physical coordinates:

$$
\mathbf{y}_\parallel \;=\; S\,\mathbf{x}_\parallel,
$$


In the new $\mathbf{y}_\parallel$ coordinates, distances return to standard Euclidean form, so we can use these coordinates directly to build a strictly positive-definite 3D Voronoi complex (all $\star_1 > 0$).

**But there is a fatal trap**: if you stretch physical space by a factor $2$ along the $x$-axis and compress it by $0.5$ along the $y$-axis, or scale everything by $s$ ($\det S \neq 1$), simply dragging the vertices makes the local point density sparser or denser, and the lattice density is no longer uniform across directions!

**Layer 1's elegant solution (the contravariant internal-space window)**: we simultaneously apply the inverse transformation $S^{-1}$ in the 3D internal space $E_\perp$ to cut the window:

$$
\big\|S^{-1}(\mathbf{x}_\perp - \mathbf{c}_\perp)\big\|_2 \;\le\; w_{\mathrm{cut}}.
$$


Because $\det(S)\cdot\det(S^{-1}) \equiv 1$, whether you stretch physical space to $4:1$ (`Diagonal([2.0, 0.5, 1.0])`) or apply an arbitrary shear tensor (`General([[1.2, 0.35, -0.15], ...])`), **the number of quasicrystal points sampled per physical unit volume stays strictly conserved at** $\rho_{\mathrm{phys}} \approx 1.000$, and the Voronoi divergence error remains locked below `< 1e-14` throughout (measured $\sim 2.3\times 10^{-15}$)!

### 3.3.2 Historical Compatibility and the Standard Conversion Laws (`Conformal` vs. `Diagonal`)

In `sim-geom`, `MetricBackground` supports four modes: `Flat`, `Conformal(s)`, `Diagonal { stretches }`, and `General([[f64; 3]; 3])`. Among them, `Conformal(s)` keeps the historical active-scaling convention to maintain the existing 17 golden locks, while `Diagonal` / `General` return results in standard physical units; the two conventions obey the 4 conversion laws exactly, as locked down by `MetricRuler.lean` and `metric_ruler_locks`:

$$
\big(\mathbf{y}^{\mathrm{D}},\; \star_0^{\mathrm{D}},\; \star_1^{\mathrm{D}},\; \star_2^{\mathrm{D}}\big) \;=\; \left(\frac{\mathbf{x}^{\mathrm{C}}}{s},\;\; \frac{\star_0^{\mathrm{C}}}{s^3},\;\; \frac{\star_1^{\mathrm{C}}}{s},\;\; \star_2^{\mathrm{C}}\cdot s\right).
$$

In the weak-tidal gravitational-wave measurements of **uniform SPD strain (`G-1`) and the weak tidal probe (`G-2`)**, we scan the $3d$-orbital tidal splitting for the quadrupole strain $S = \operatorname{diag}(1+\epsilon,\; 1-\epsilon,\; (1-\epsilon^2)^{-1})$ (volume-preserving, $\det S = 1$) over $\epsilon \in [10^{-6}, 10^{-3}]$: `D6` exhibits an exact linear tidal response spanning 3 orders of magnitude with error `< 1%` (the slope remains exactly unchanged across $\epsilon = 10^{-5} \to 10^{-4}$), whereas `Z^3` already carries a large spurious noise floor of `> 0.05` at zero tide and cannot detect weak gravitational waves at all!

## 3.4 Unified Mathematical Derivation (Part 3): The Layer 2 Spatially Varying ADM Conformal Ruler and the Dual-Dimension Discrete Weyl

In Layer 1 the metric $g_{ij}$ is equal everywhere, so the Riemann curvature tensor $R^i{}_{jkl} \equiv 0$ (space is still flat, merely uniformly stretched). To simulate a Newtonian self-gravitating boson star and its sparse ground state, which genuinely bend the surrounding spacetime (`G-3`), quantum geometry near a black-hole horizon (`QG-1B`), the adaptive Planck-spacing black-hole area law (`B-4`), the Higgs field on a strongly curved stellar core and Higgs-repulsion rescue (`H-1A`), bidirectional variable-coefficient gravity (`B-3`), and the 4D/3D dual-dimension discrete Weyl and Pati–Salam high-energy lock (`H-1B`), we enter **Layer 2: the spatially varying ADM conformal metric**!

### 3.4.1 The Conformal Factor $\psi_c(\mathbf{x})$, Discrete 3D Ricci Curvature, and Geometric-Mean Conductance

Start with a picture: $\psi_c(\mathbf{x})$ is a point-by-point scaling map — wherever the map magnifies space by $\psi_c^2$, true distances near that point are magnified too; when the magnification varies from point to point, space acquires curvature. It is a purely geometric scale, not a probability amplitude.

In the time-symmetric initial-value slice of general relativity (the ADM formalism), the 3D spatial metric is determined by a single real field that is positive everywhere — the **ADM conformal factor** $\psi_c(\mathbf{x}) > 0$:

$$
g_{ij}(\mathbf{x}) \;=\; \psi_c(\mathbf{x})^4\,\delta_{ij}.
$$


(Recall again the first anti-layer-mixing iron law from Chapter 1: $\psi_c(\mathbf{x})$ is a geometric ruler, meaning that the local spatial length at that point is enlarged by $\psi_c^2$ and the local volume by $\psi_c^6$ — it is never a quantum wavefunction!)

Put $g_{ij} = \psi_c^4\delta_{ij}$ into our DEC complex, and three core geometric quantities follow at once:

1. Curved volume measure ($\sqrt{g} = \psi_c^6$):
   

   $$
   \widetilde{\star}_{0, u} \;=\; \widetilde{V}_u \;=\; \psi_{c, u}^6\,V_u.
   $$

2. Curved edge conductance ($\sqrt{g}\,g^{ij} = \psi_c^6\cdot\psi_c^{-4} = \psi_c^2$, using the exact geometric mean!):
   

   $$
   \widetilde{\star}_{1, uv} \;=\; \widetilde{w}_{uv} \;=\; \psi_{c, u}\,\psi_{c, v}\,w_{uv}.
   $$

   
   (Why must we use the geometric mean $\psi_{c, u}\psi_{c, v}$ rather than the arithmetic mean $\frac{1}{2}(\psi_{c,u}^2 + \psi_{c,v}^2)$? It is precisely this geometric mean that creates the exact discrete Weyl identity below!)

3. **Exact discrete 3D Ricci scalar curvature (the Lichnerowicz equation)**:
   In the continuum, the Ricci curvature of a conformally flat 3-metric is exactly $R^{(3)} = -8\,\psi_c^{-5}\nabla^2\psi_c$. Applying the DEC Laplacian directly yields the local spacetime curvature at each vertex:
   

   $$
   R_u^{(3)} \;=\; -\frac{8}{\psi_{c, u}^5}\,(\Delta_{\mathrm{DEC}}\psi_c)_u \;=\; \frac{8}{\psi_{c, u}^5\,V_u}\sum_{v \sim u} w_{uv}\,(\psi_{c, u} - \psi_{c, v}).
   $$

   * A built-in geometric upper bound (reached at $\psi_c^* = \frac{5}{4}$): for the conformal factor $\psi_c(r) \approx 1 + \frac{\alpha}{r}$ produced by a spherically symmetric mass source, the denominator carries $\psi_c^5$, so the curvature scaling function $f(\psi_c) = \frac{\psi_c - 1}{\psi_c^5}$ does not simply increase with the strength of gravity; it reaches its global maximum $\frac{256}{3125}$ exactly at $\psi_c^* = \frac{5}{4} = 1.25$ and then decreases! This purely algebraic global bound is machine-proved and locked down by `QuantumGravity.lean`, and in the `B-3` bidirectional gravity loop it genuinely triggers the rebound of the stellar-core Higgs field!

### 3.4.2 The Dual-Dimension Exact Discrete Weyl Identity (a Single Pure-Integer Formula Covers 4D $\xi_4 = \frac{1}{6}$ and 3D $\xi_3 = \frac{1}{8}$ at Once!)

In curved spacetime, the action of a scalar field conformally coupled to curvature (such as the Higgs field $H$) is:

$$
S_{\mathrm{Weyl}}[g, H] \;=\; \int \mathrm{d}^d x\,\sqrt{g}\left(\,g^{\mu\nu}\partial_\mu H\,\partial_\nu H + \xi_d\,R^{(d)}\,H^2\,\right), \qquad \xi_d \;=\; \frac{d - 2}{4(d - 1)}.
$$


In $4\mathrm{D}$ spacetime $\xi_4 = \frac{1}{6}$, and in a $3\mathrm{D}$ spatial slice $\xi_3 = \frac{1}{8}$. When the metric undergoes an arbitrary spatially varying conformal rescaling $g_{\mu\nu} \to \Omega(x)^2 g_{\mu\nu}$ while the field is rescaled as $H \to \Omega(x)^{-(d-2)/2}\hat{H}$, continuum calculus tells us that the total action $S_{\mathrm{Weyl}}$ should be strictly invariant.

**Key finding (`H-1B` and `MetricRuler.lean`)**: on our discrete quasicrystal DEC, once the edge conductance uses the geometric mean $\Omega_u \Omega_v w_{uv}$ above, expanding the square on any edge $(u, v)$ automatically yields a **pure-integer identity with no denominators and no approximations**:

$$
\big(\Omega_u H_u - \Omega_v H_v\big)^2 \;=\; \Omega_u\Omega_v\big(H_u - H_v\big)^2 \;+\; \Omega_u(\Omega_u - \Omega_v)H_u^2 \;+\; \Omega_v(\Omega_v - \Omega_u)H_v^2.
$$


Multiply this identity by $w_{uv}$ and sum over all edges of the mesh:

* The left-hand side is the kinetic energy of the **flat-space field** $\hat{H}_u = \Omega_u H_u$, $\sum_{u<v} w_{uv}(\hat{H}_u - \hat{H}_v)^2$;

* The first term on the right is the **geometric-mean kinetic energy in curved space**, $\sum_{u<v} \Omega_u\Omega_v w_{uv}(H_u - H_v)^2$;

* The last two terms on the right combine to give **exactly the discrete conformal curvature term**, $\sum_u \widetilde{V}_u\,\xi_d\,R_u^{(d)}\,H_u^2$ (in 4D, taking $\Omega_u = \Omega_{\mathrm{4D}}(u)$ matches $\xi_4 = \frac{1}{6}$ exactly; in the 3D ADM slice (metric rescaling $\Omega_{\mathrm{metric}}=\psi_c^2$), the field-rescaling weight substituted into the edge identity above is $\Omega_{\mathrm{field},u} = \Omega_{\mathrm{metric},u}^{(3-2)/2} = \psi_{c,u}$, which together with the volume measure $\widetilde{V}_u = \psi_{c,u}^6 V_u$ matches $\xi_3 = \frac{1}{8}$ exactly)! `MetricRuler.lean` uses the equivalent algebraic form of this identity after clearing denominators.

**Measured precision**: in the `H-1B` measurement, the 4D discrete Weyl relative error is **`2.622e-15`** and the 3D ADM-slice discrete Weyl relative error is **`5.815e-15`** — not an $O(a^2)$ approximation but right down to IEEE-754 double-precision machine zero! And precisely this $\xi_4 = \frac{1}{6}$ will merge exactly in Chapter 10 (`v0.9`) with the ghost-free condition $Z^2 \equiv 1$ of the higher-dimensional gravitational shadow (Radion)!

### 3.4.3 Bidirectional Variable-Coefficient Planck Stiffness (the `B-3` Closed-Loop Upgrade)

When the Higgs field $h_u$ has a non-minimal coupling $\xi R h^2$ to curvature, the effective Planck mass squared varies with spatial position: $M_{P,\mathrm{eff}}^2(u) = M_P^2(1 - \eta h_u^2)$. In Layer 2 we need only upgrade the edge weights of the Poisson operator to a local arithmetic-mean stiffness $\mu_{uv} = \frac{1}{2}(\mu_u + \mu_v)$ (with $\mu_u = 1 - \eta h_u^2 > 0$) to run the complete bidirectional self-consistent loop in `B-3`: matter $\to$ curved spacetime $\psi_c$ $\to$ curvature pulls the Higgs $h$ $\to$ the Higgs weakens the Planck stiffness $\mu_u$ $\to$ feedback into the Poisson equation. This loop precisely measures the stiffness-collapse threshold $\eta_c \in (0.15, 0.20)$!

## 3.5 Rust Engineering: A Fully Flat, Zero-Allocation Voronoi Engine

To build 3D Voronoi convex polyhedra for tens of thousands of irregular quasicrystal vertices in 3D space (computing each cell's volume $\star_0$, shared-wall area $\star_1$, and dual 2-face $\star_2$), we could use a textbook nested dynamic array such as `Vec<Vec<[f64; 3]>>`, but the millions of `malloc/free` calls alone would slow the program by tens of times.

In `crates/sim-geom/src/lattice.rs` we built a **fully flat, zero-allocation Voronoi engine** with no external dependencies and no `unsafe` (it powers both the first-stage parameter search and the general-purpose `build_dec_complex`):

1. **CSR 3D uniform spatial hash grid (`GRID_H = 2.75`)**: first place all vertices into a flat 3D spatial grid ($O(V)$ setup); neighbor queries need only scan immediately adjacent cells, using the initial-filter squared radius `R1_SQ = 7.5` and the deterministic tie-breaking key `(d2, j)` (equal distances are ordered by index, guaranteeing 100% cross-platform determinism!); large boundary cells automatically fall back safely to a wider search radius.

2. **Double-buffered `VoronoiScratch` + `FlatConvexPoly`**: all face vertices of each 3D convex polyhedron are stored flat in a contiguous `Vec<[f64; 3]>` with `face_offsets: Vec<usize>`, using a single reusable outer workspace `VoronoiScratch` to ping-pong half-space cuts between two buffers — **almost zero heap allocation in the inner loop**!

3. **Three micro-optimizations for speed (bit-for-bit invariant on the same machine!)**:

   * **AABB box rejection**: if the cutting half-space lies entirely outside the current polyhedron's bounding box, skip it in 1 nanosecond;

   * **`!any_outside` zero-write early exit**: if all vertices of the polyhedron lie inside the half-space, keep the original buffer without even copying;

   * **5-interval `atan2`-free cap sorting**: when a cut creates a new planar cap, sort it counterclockwise directly using quadrants and slope ratios, avoiding the expensive trigonometric `atan2` call!

4. **Purely additive general-purpose wrapper `snapshot_from_full_dec`**: allows Zone B to build a `FullDecComplex` on any valid point cloud (for example the random-acceptance-window point cloud of the C-1 smooth and random-window probe (`B-6`)) and then convert it seamlessly into a standard `DecMeshSnapshot` for the whole `sim-fields` sparse engine, without touching a single line of the existing Voronoi core code!

**Measured performance benchmarks (Apple M2, single-core, standard execution)**:

* $V = 10{,}489$: `build_dec_complex` takes only **`0.091 s`**;

* $V = 14{,}281$ (`G-3` $R_{\mathrm{int}} = 15$): takes only **`0.120 s`**;

* $V = 23{,}913$ (the R=18 Virial and collapse phase diagram (`B-2`); $R_{\mathrm{int}} = 18$): takes only **`0.212 s`**;

* At every size, `voronoi_divergence_error < 1e-14`, `flat_voronoi_equivalence` 3/3, and `golden_locks` 17/17 agree bit for bit!

## 3.6 This Chapter's Lean 4 Formalization Anchors, Automated Locks, and Honest Boundaries

### 1. Lean 4.36.0 Machine-Proved Anchor Cross-Reference

| Lean 4 module (zero Mathlib / zero `sorry`) | Locked core geometry theorem | Corresponding Rust implementation | 
| ----- | ----- | ----- | 
| **`PisotPeriodicity.lean`** (10 theorems) | 6D $D_6$ parity conservation, $M_\phi$ invertibility, the $(\phi, -\phi^{-1})$ eigenvalue action, and the orthogonal-norm integer identity | `sim-geom/src/lattice.rs` | 
| **`GroupRepresentations.lean`** (11 theorems) | $O/I/2O/2I$ conjugacy-class sum-of-squares, orthonormality locks, $I_h$ forbidding $2p$–$1f$ mixing, and the 6D $j=5/2$ irreducibility of $2I$ | `sim-search/src/c3_dwave.rs`, `cm1_monopole.rs` | 
| **`MetricRuler.lean`** (10 theorems) | Orthogonal covariance of the SPD square root $S$, $T_h$ cyclic permutation, cancellation of conformal DEC scaling, and **`discrete_weyl_edge_identity`** (covering both dimensions: $\xi_4 = 1/6$ and $\xi_3 = 1/8$) | `sim-geom/src/engine.rs`, `ch1b_mexican_hat.rs` | 
| **`QuantumGravity.lean`** (partial) | `adm_ricci_peak_factorization`, `adm_ricci_peak_five_fourths`, `adm_ricci_peak_global_bound` ($\psi_c^* = 5/4$ global upper bound) | `cw3_self_consistent_qg.rs` | 

### 2. Honest Scientific Boundaries (Tier A Implementation vs. Physical Limitations)

1. **Layer 1 is strictly zero-curvature strain**: `Diagonal` and `General` correspond to spatially uniform metrics ($R^i{}_{jkl} \equiv 0$); they can only probe long-wavelength tides and anisotropy, not replace curved spacetime.

2. **Layer 2 is limited to conformally flat slices**: $g_{ij}(\mathbf{x}) = \psi_c(\mathbf{x})^4\delta_{ij}$ handles spherically symmetric static stars, time-symmetric black-hole initial slices, and conformal coupling exactly, but it does not yet capture full nonlinear dynamical 3D gravity with free transverse-traceless metric fluctuations — which is precisely why we must introduce **Layer 3 (pure intrinsic dynamical Regge)** in the next chapter!

3. **Soft-window No-Go on a fixed hard-cut point cloud**: `C-1` / `B-6` found that forcibly adding deterministic radial smoothing weights on a fixed hard-cut window $w_{\mathrm{cut}}$ actually amplifies $\ln\phi$-DSI because of 6D Galois anti-correlation; only switching to the unweighted "random probability-acceptance window ensemble average" (see Chapter 7) can lower the geometric and spectral DSI by $3.4\times / 2.4\times$.

## 3.7 Self-Check After Reading This Chapter

1. Why can no periodic crystal with fivefold rotational symmetry exist in 3D space, yet one can be cut and projected from the 6D $D_6$? — Because the group $I_h$ can be realized exactly by integer matrices on a 6D integer lattice; after cutting a finite internal-space window at the golden-ratio slope $\phi$ and projecting back to 3D, one obtains a nonperiodic quasicrystal that is uniform everywhere, with $I_h/2I$ symmetry.

2. Why can $D_6$ beat the cubic $\mathbb{Z}^3$'s $O(a^2)$ with $O(a^4)$ on a ten-thousand-point bulk? — Because $I_h$ group theory strictly eliminates the $\ell = 2, 4$ anisotropy tensors; the lowest-order grid bias appears only at $\ell = 6$.

3. Why must the internal-space window use the inverse matrix $S^{-1}$ when Layer 1 stretches the metric $S$? — Because $\det(S)\det(S^{-1}) = 1$ is what keeps the physical point density $\rho_{\mathrm{phys}} \approx 1.00$ under any $4:1$ stretch or shear.

4. Why must the Layer 2 curved conductance $\widetilde{w}_{uv} = \psi_{c,u}\psi_{c,v} w_{uv}$ use the geometric mean? — Because the geometric mean makes every edge satisfy the exact pure-integer discrete Weyl identity, locking both 4D ($\xi_4 = \frac{1}{6}$) and 3D ($\xi_3 = \frac{1}{8}$) conformal invariance to $10^{-15}$ at once!

> **Preview of the next chapter (Chapter 4)**: in Layers 1 and 2, the vertices still sit at external background coordinates $(x, y, z)$. In Chapter 4 we will discard external coordinates entirely and enter **Regulator Layer 3 (`sim-geom::regge`)**, where we show how to build a complete dynamical curved spacetime from the edge lengths $\{\ell_e\}$ alone, together with the Whitney 1-form electromagnetic field that avoids the negative-$\star_1$ trap.

---


# Chapter 4: Regulator Layer 3 — Purely Intrinsic Dynamical Regge Simplex Geometry and Exact Discrete de Rham

Chapter 3's Layer 1 and Layer 2 placed space on a background stage of $(x, y, z)$ coordinates; this chapter dismantles the stage itself and keeps only two facts: who is adjacent to whom, and how long each edge is. It sounds like stripping an architectural drawing down to its bare frame, but that frame is exactly what lets spacetime truly bend, breathe, and even change shape under quantum fluctuations.

> **Learning objectives for this chapter**: In Layer 1 and Layer 2 of Chapter 3, space can be uniformly stretched ($g = S^2$) or given a spatially varying conformal factor ($g_{ij} = \psi_c^4\delta_{ij}$), but every vertex is still essentially "pinned to external background coordinates $(x, y, z)$." If spacetime itself is to bend freely, breathe, and undergo quantum fluctuations, we must discard external coordinates entirely! By the end of this chapter you will understand:
> 1. **What are pure intrinsic geometry and Regge calculus?** — why can we decompose 3D space into tetrahedral blocks, record only the edge lengths $\{\ell_e\}$, and define volume, dihedral angles, and Einstein spacetime curvature (the deficit angle $\epsilon_h$) exactly, with no $(x, y, z)$ coordinates at all?
> 2. **Subtraction-free $3\times 3$ Gram geometry and the Schläfli identity**: how can all the geometry of a single tetrahedron be compressed into one $3\times 3$ matrix $G_\sigma$, and how do we derive `atan2` dihedral angles that use no subtraction and retain full 53-bit precision even for very flat tetrahedra?
> 3. **Canonical Pulling triangulation of cospherical polyhedra**: why do the duals of the cubic lattice $\mathbb{Z}^3$ and the quasicrystal $D_6$ often feature more than 4 cospherical points? How does Edelsbrunner's "pulling triangulation" guarantee a fully valid, non-overlapping 3D manifold (Euler characteristic $\chi = 1$)?
> 4. **Resolving the two major difficulties of Euclidean quantum gravity**: how do we use logarithmic edge lengths $\sigma_e = \ln\ell_e$ plus a volume barrier to prevent tetrahedra from inverting, how does an orthogonal $R^2$ channel catch the Einstein–Hilbert action as it falls down the GHP cliff toward $-\infty$, and how do we compute the exact $O(T)$ analytic gradient with a 4-Pass Adjoint?
> 5. **Avoiding the "negative $\star_1$ trap" of dynamic meshes**: when freely fluctuating edge lengths produce obtuse tetrahedra, the conventional Voronoi conductance can turn negative! How do we use intrinsic positive-definite $P_1$ FEM and the **Whitney $1$-form** (with 6 pure-integer curl vectors) to preserve positive semidefiniteness and the exact discrete de Rham identity $S^{(1)}\mathrm{d}_0 \equiv 0$ permanently?

---

## 4.1 Plain-Language Intuition: Sewing the Ruler into the Fabric — A "Paper Universe" with No External Coordinates

Imagine you are an ant that can crawl only on a two-dimensional surface, with no view into the third dimension:
* **With external coordinates (Layer 1 / 2 thinking)**: a "god" standing in higher-dimensional space must hold three mutually perpendicular rulers $(x, y, z)$ and call out the position of every point before distances between points can be computed.
* **With pure intrinsic geometry (Layer 3 / Regge thinking)**: in 1961 the Italian physicist Tullio Regge proposed an idea of extraordinary beauty — **no external coordinates are needed at all. Sew curved space together like a patchwork quilt from many flat little triangles (small tetrahedra in 3D), and all you must remember is who is connected to whom (topology) and how long each seam is (the edge length $\ell_e$).**

### Where Is Curvature Hidden? — The Deficit-Angle Intuition of Cutting Out a Slice of Pizza and Gluing It Back Together

Take a flat circular sheet of white paper (a 2D plane) and tile a ring around its center with $6$ equilateral triangles. Each triangle has a vertex angle of $60^\circ$, so the six add up to exactly $360^\circ$ ($2\pi$); the whole sheet lies flat on the table — **zero curvature**.

Now cut away one triangle with scissors (only $5$ remain, with a total angle of only $300^\circ$), then force the two cut edges together:
* The sheet is immediately forced to buckle upward into a **conical peak**!
* Although the interior of every triangular piece of paper remains perfectly flat, the space as a whole concentrates **positive curvature** at the central vertex; its magnitude is the missing angle — known in physics as the **deficit angle**:
  $$\epsilon \;=\; 2\pi - \sum \theta \;=\; 360^\circ - 300^\circ \;=\; +60^\circ \;>\; 0.$$
* Conversely, if a $7$th triangle is forced in (total angle $420^\circ$), the paper twists into a wavy saddle surface and the deficit angle is negative ($\epsilon = -60^\circ < 0$, negative curvature)!

Raise this 2D picture by one dimension and you have the entire secret of our **3D Regge geometry**:
* The patchwork blocks are upgraded from 2D triangles to **3D tetrahedra (3-simplices)**;
* Curvature is no longer concentrated at "0D vertices" but instead condenses onto the **1D interior edges (hinges $h$)** where tetrahedra meet!
* Around any interior hinge edge $h$, sum all the **dihedral angles** $\theta_{h, \sigma}$ of all tetrahedra that share that edge:
  $$\epsilon_h \;=\; 2\pi - \sum_{\sigma \supset h} \theta_{h, \sigma}.$$
  * If $\epsilon_h = 0$: one full turn around this edge is exactly $360^\circ$, and space is flat here;
  * If $\epsilon_h \neq 0$: space develops genuine 3D Ricci curvature along this hinge edge! In the discrete world, the Einstein–Hilbert gravitational action $\int \sqrt{g}\,R\,\mathrm{d}^3 x$ simplifies directly into an elegant one-line sum:
    $$S_{\mathrm{EH}}[\{\ell_e\}] \;=\; -\kappa_{\mathrm{EH}}\sum_{h \in \mathrm{int}} \ell_h\,\epsilon_h(\ell)!$$

---

## 4.2 Unified Mathematical Derivation (Part 1): $3\times 3$ Gram Geometry of a Single Tetrahedron and Subtraction-Free Dihedral Angles

> **Speed-read guide**: if you mainly care about code operation and numerical verdicts, you can skim the Gram/angle derivation in this section; go straight to the construction benchmarks in §4.3.3 and the rerun entry points in Appendix A.


Now we turn the intuition into the bit-exact mathematical engine in `crates/sim-geom/src/regge/simplex.rs`.

### 4.2.1 Fixing the Local Edge Ordering and the $3\times 3$ Intrinsic Gram Matrix $G_\sigma$

For any tetrahedron $\sigma = (v_0, v_1, v_2, v_3)$, we permanently fix a unique numbering order for its 6 local edges:
$$e_0 = (0, 1),\quad e_1 = (0, 2),\quad e_2 = (0, 3),\quad e_3 = (1, 2),\quad e_4 = (1, 3),\quad e_5 = (2, 3),$$
with the **squared edge lengths** $s_k \equiv \ell_{e_k}^2 > 0$ ($k = 0,\dots,5$) as the sole input.

Think of it as a table of pairwise inner products of three arrows: the diagonal holds each arrow's squared length, and the off-diagonal entries hold inner products of two arrows. Each entry uses only three squared edge lengths ($s_a$, $s_b$, and the third side $s_{ab}$), which is the "side-side-side (SSS)" construction from school geometry; once the six squared edge lengths are known, this table is completely fixed.


Temporarily take vertex $v_0$ as the local origin, with three edge vectors emanating from it: $\mathbf{e}_1 = \mathbf{p}_1 - \mathbf{p}_0$, $\mathbf{e}_2 = \mathbf{p}_2 - \mathbf{p}_0$, and $\mathbf{e}_3 = \mathbf{p}_3 - \mathbf{p}_0$. By the law of cosines from school geometry, $\mathbf{e}_a \cdot \mathbf{e}_b = \frac{1}{2}\big(\|\mathbf{e}_a\|^2 + \|\mathbf{e}_b\|^2 - \|\mathbf{e}_a - \mathbf{e}_b\|^2\big)$, the inner-product matrix of these three edges — the **$3\times 3$ intrinsic Gram matrix $G_\sigma$** — is completely determined by the 6 squared edge lengths:
$$G_\sigma(s) \;=\; \begin{pmatrix} s_0 & \frac{1}{2}(s_0 + s_1 - s_3) & \frac{1}{2}(s_0 + s_2 - s_4) \\[4pt] \frac{1}{2}(s_0 + s_1 - s_3) & s_1 & \frac{1}{2}(s_1 + s_2 - s_5) \\[4pt] \frac{1}{2}(s_0 + s_2 - s_4) & \frac{1}{2}(s_1 + s_2 - s_5) & s_2 \end{pmatrix}.$$

**Geometric validity test (Sylvester's positive-definiteness criterion)**:
Not every set of 6 positive numbers can form a genuine 3D tetrahedron (the sum of two triangle sides may fail to exceed the third, or the 4 points may collapse onto a flat 2D sheet). In linear algebra, a set of squared edge lengths $s$ corresponds to a valid nondegenerate 3D tetrahedron **if and only if** $G_\sigma$ is strictly positive definite (Sylvester's criterion):
$$G_{00} > 0, \qquad G_{00} G_{11} - G_{01}^2 > 0, \qquad \det G_\sigma > \epsilon_{\mathrm{det}}\cdot\big(\max_k s_k\big)^3 \quad (\epsilon_{\mathrm{det}} = 10^{-15}).$$
Once these three tests pass, the tetrahedron's 3-volume is exactly (without ever touching the Cayley–Menger 5×5 determinant, making the computation simpler and numerically more stable!):
$$V_\sigma \;=\; \frac{1}{6}\sqrt{\det G_\sigma}.$$
*(Example: for a regular tetrahedron with all edge lengths $1$, the three diagonal entries of $G_\sigma$ are $1$ and the three off-diagonal entries are $\frac{1}{2}$; hence $\det G_\sigma = \frac{1}{2}$ and $V_\sigma = \frac{\sqrt{2}}{12}$ — this integer determinant is machine-locked by `ReggeGeometry.lean::regular_tet_two_gram_det`!)*

### 4.2.2 One Matrix, Two Uses: The Inward-Normal Gram Matrix $M_\sigma = \mathrm{Expand}(G_\sigma^{-1})$

Compute the exact $3\times 3$ inverse $K \equiv G_\sigma^{-1}$ (the adjugate divided by $\det G_\sigma$, fully closed-form with no iteration), then choose the remaining row and column so that all row and column sums vanish, producing the $4\times 4$ symmetric matrix $M_\sigma$ (indices $i, j \in \{0, 1, 2, 3\}$ label the triangular face opposite vertex $i$):
$$M_{ab} = K_{ab}\;\;(a, b \in \{1, 2, 3\}), \qquad M_{0b} = M_{b0} = -\sum_{c=1}^{3} K_{cb}, \qquad M_{00} = \sum_{c=1}^{3}\sum_{d=1}^{3} K_{cd}.$$

Why do we permanently store $M_\sigma$ in `SimplexGeom`? Because geometrically it is exactly the **matrix of gradient inner products of the tetrahedron's four barycentric coordinate functions $\lambda_i$**:
$$M_{ij} \;=\; \nabla\lambda_i \cdot \nabla\lambda_j, \qquad \sum_{i=0}^{3} \nabla\lambda_i \equiv \mathbf{0}!$$
It simultaneously supports the **two main pillars** of Layer 3:
1. **Face areas and inward-normal angles**: each triangular face $i$ has area exactly $A_i = \frac{1}{2}\sqrt{\det G_\sigma \cdot M_{ii}}$, and the cosine of the interior dihedral angle between faces $i$ and $j$ is exactly $-\frac{M_{ij}}{\sqrt{M_{ii} M_{jj}}}$;
2. **Intrinsic finite elements and electromagnetic fields (see §4.5)**: when we assemble the $P_1$ scalar stiffness matrix and the Whitney $1$-form mass matrix later, the formulas simply accumulate $V_\sigma M_{ij}$, with no need to go back and look up vertex coordinates!

### 4.2.3 Subtraction-Free, 53-bit Full-Precision `atan2` Dihedral Angles

For the edge $e_k$ opposite the angle between faces $i$ and $j$ (for example, $e_0 = (0,1)$ corresponds to faces $(2, 3)$), if we write $\sin\theta_k = \sqrt{1 - \cos^2\theta_k}$ as a standard textbook does, then when the tetrahedron is very sharp or very flat ($\cos\theta_k \to \pm 1$), $1 - \cos^2\theta_k$ suffers **catastrophic cancellation** from subtracting two nearly equal floating-point numbers (losing half the precision, degrading from $10^{-16}$ to $10^{-8}$).

Using a gem from elementary solid geometry — the tetrahedron's volume equals the product of two adjacent face areas times the sine of the angle between them, divided by the opposite edge length: $V_\sigma = \frac{2 A_i A_j \sin\theta_k}{3\ell_k}$. Substituting $V_\sigma = \frac{1}{6}\sqrt{\det G_\sigma}$ and $A_i = \frac{1}{2}\sqrt{\det G_\sigma M_{ii}}$ and canceling common factors yields an exact sine and a full-precision dihedral angle with **zero subtractions throughout, only multiplication, division, and square roots**:
$$\cos\theta_k \;=\; -\frac{M_{ij}}{\sqrt{M_{ii} M_{jj}}}, \qquad \sin\theta_k \;=\; \sqrt{\frac{s_k}{\det G_\sigma \cdot M_{ii} M_{jj}}}, \qquad \theta_k \;=\; \mathrm{atan2}\big(\sin\theta_k,\; \cos\theta_k\big) \in (0, \pi)!$$

### 4.2.4 Exact Partial Derivatives in One Pass and the Schläfli Identity Self-Check

Because $\frac{\partial G_\sigma}{\partial s_m}$ is, for each local edge $m \in \{0,\dots,5\}$, a constant matrix containing only $0, \pm\frac{1}{2}, 1$, matrix calculus yields all analytic partial derivatives at once:
$$\frac{\partial \ln\det G_\sigma}{\partial s_m} = \mathrm{Tr}\!\left(K\,\frac{\partial G_\sigma}{\partial s_m}\right), \qquad \frac{\partial V_\sigma}{\partial s_m} = \frac{1}{2}\,V_\sigma\,\frac{\partial\ln\det G_\sigma}{\partial s_m}, \qquad \frac{\partial K}{\partial s_m} = -K\,\frac{\partial G_\sigma}{\partial s_m}\,K \;\longrightarrow\; \dot{M}^{(m)},$$
$$\frac{\partial \cos\theta_k}{\partial s_m} = -\frac{\dot{M}^{(m)}_{ij}}{\sqrt{M_{ii}M_{jj}}} - \frac{\cos\theta_k}{2}\left(\frac{\dot{M}^{(m)}_{ii}}{M_{ii}} + \frac{\dot{M}^{(m)}_{jj}}{M_{jj}}\right), \qquad \frac{\partial\theta_k}{\partial s_m} = -\frac{1}{\sin\theta_k}\,\frac{\partial\cos\theta_k}{\partial s_m}.$$

**High-precision self-check (the Schläfli identity)**: in any Euclidean 3D tetrahedron, the weighted sum of the 6 edge lengths times the corresponding dihedral-angle derivatives is **always exactly zero**:
$$\sum_{k=0}^{5} \ell_k\,\frac{\partial\theta_k}{\partial s_m} \;\equiv\; 0 \qquad (\forall m \in \{0,\dots,5\}).$$
In the `v0.7` golden regression lock, we randomly generate 20 highly asymmetric tetrahedra to test this identity; the largest residual is only **`2.22e-16`** (pinned precisely to the last bit of IEEE-754!).

---

## 4.3 Unified Mathematical Derivation (Part 2): Canonical Pulling Triangulation and Construction of a 3D Manifold Complex

Starting from the $D_6 \to H_3$ quasicrystal point cloud (as well as the cubic $\mathbb{Z}^3$ and random `Poisson` point clouds used for comparison), building a valid 3D tetrahedral complex `SimplicialComplex` runs into a classic computational-geometry pitfall — **cospherical degeneracy**!

### 4.3.1 Why Does Ordinary Delaunay Triangulation Fail on $\mathbb{Z}^3$ and $D_6$?

A Delaunay triangulation requires that the circumsphere of every tetrahedron contain no other lattice site in its interior. In a completely random point cloud, it is almost impossible for 5 or more points to lie exactly on one sphere.

**But highly symmetric crystals are full of cospherical points!**
* In the cubic lattice $\mathbb{Z}^3$, the **$8$ vertices** of every unit cube all lie perfectly on one sphere!
* In the icosahedral quasicrystal $D_6 \to H_3$, the order-120 $I_h$ symmetry likewise makes sets of $5, 6, 8$, or even $12$ points lying exactly on one sphere a common occurrence!

If one arbitrarily picks a diagonal to split an $8$-vertex cospherical cube, the neighboring cube may pick the opposite diagonal — the diagonals on the shared square face cross and clash, directly destroying the 3D manifold topology (non-manifold faces appear, and the Euler characteristic $\chi \neq 1$)!

### 4.3.2 Edelsbrunner's Canonical Pulling Triangulation

`crates/sim-geom/src/regge/complex.rs` adopts the most elegant solution in computational geometry, **fully deterministic and mathematically guaranteed never to clash** — **Canonical Pulling triangulation**:
1. **Canonical ordering of the global vertices**: sort all lattice sites lexicographically by `(x, y, z)` to assign a unique global index $0, 1, 2, \dots$.
2. **Finding cospherical sets $S(q)$ from dual Voronoi vertices**: construct the Voronoi cell of each interior point, collect all Voronoi vertices $q$, and use a tight empty-sphere tolerance $10^{-7}$ to find the cospherical site set $S(q)$ for each $q$ (deduplicated directly as a sorted point set).
3. **Seamless triangulation by a single rule**:
   * If $|S(q)| = 4$: this is already a unique tetrahedron; take it directly!
   * If $|S(q)| > 4$: these cospherical points form a strictly convex polyhedron. Find the **globally smallest-index vertex** in the whole set, $v_{\min} = \min S(q)$; for every **surface polygon $F$ that does not contain $v_{\min}$**, find the vertex on $F$ with the smallest global index, $f_{\min} = \min F$, fan-triangulate from $f_{\min}$, and finally pull every triangle back to $v_{\min}$ to form tetrahedra $[v_{\min}, f_{\min}, c_k, c_{k+1}]$!
   * **Why do two neighboring polyhedra sharing a face $F$ never conflict?** — because from either side of face $F$, the smallest-index vertex on $F$, $f_{\min}$, is **globally unique**, so the surface diagonals cut from both sides automatically coincide $100\%$!
4. **Order-preserving vertex compaction and two-level interior labeling**:
   * Remove peripheral environment points that enter no tetrahedron, then compact and renumber only the vertices actually in the mesh while preserving order, ensuring that the measured Euler characteristic is exactly $\chi = V - E + F - T = \mathbf{1}$ (solid 3D ball topology) and that each triangular face is shared by only 1 or 2 tetrahedra ($\in \{1, 2\}$)!
   * Label the edges in three tiers:
     * **Boundary edges**: touched by any boundary triangle that appears only once;
     * **Interior hinge edges (`is_interior_edge`)**: completely surrounded by tetrahedra through a full 360°, so their deficit angle $\epsilon_h = 2\pi - \sum\theta$ is well defined;
     * **Deep interior edges (`is_deep_interior_edge`)**: all $6$ edges of every tetrahedron containing the edge are interior edges — so the Einstein–Hilbert variation on deep edges is completely free of boundary terms (GHY boundary effects = Gibbons–Hawking–York boundary terms) and satisfies the Schläfli cancellation law exactly!

### 4.3.3 Measured Construction Benchmarks (the `sim-v0.7.0` Golden-Lock Acceptance Table)

| Complex type | Vertices $V$ | Total edges $E$ | Interior edges $E_{\mathrm{int}}$ | Deep edges $E_{\mathrm{deep}}$ | Triangles $F$ | Tetrahedra $T$ | Euler number $\chi$ | Max flat deficit angle $\max\lvert\epsilon_h\rvert$ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | :---: | ---: |
| **5-cell ($S^3$ closed universe)** | $5$ | $10$ | $10$ | $10$ | $10$ | $5$ | **$0$** | $2.5903$ *(positive-curvature $S^3$)* |
| **$D_6 \to H_3$ quasicrystal** | $495$ | $2{,}606$ | $1{,}706$ | $734$ | $3{,}924$ | $1{,}812$ | **$1$** | **$3.55\times 10^{-15}$** |
| **$\mathbb{Z}^3$ cubic lattice** | $389$ | $2{,}044$ | $1{,}252$ | $388$ | $3{,}048$ | $1{,}392$ | **$1$** | **$1.78\times 10^{-15}$** |

*(A pleasing detail: under Canonical Pulling, the cubic lattice $\mathbb{Z}^3$ automatically cuts its $232$ unit cubes into exactly $232 \times 6 = \mathbf{1{,}392}$ standard Kuhn tetrahedra (the 6 tetrahedra formed by cutting a cube along its main diagonal), with total volume exactly $232.000000000$!)*

---

## 4.4 Unified Mathematical Derivation (Part 3): The Regge $+ R^2$ Action and the Exact, Term-Complete 4-Pass Adjoint Gradient

### 4.4.1 Logarithmic Edge Lengths $\sigma_e = \ln\ell_e$ and Stabilizing the Euclidean GHP Cliff

Now we free the edge lengths and let geometry move. With only the pure Einstein–Hilbert action $S_{\mathrm{EH}} = -\kappa_{\mathrm{EH}}\sum_h \ell_h \epsilon_h$, Euclidean quantum gravity immediately runs into the famous **Gibbons–Hawking–Perry (GHP) conformal instability**: scale all edge lengths up together or let them fluctuate wildly, and the action falls all the way to $-\infty$ with no stable ground state at all!

Drawing on the true $8V$ Wilson–Callias topological zero mode (`A-5`), which places the stabilizing term in an **orthogonal positive-definite square channel** (precisely matching the $a_4 \sim R^2$ term of the spectral-action heat-kernel expansion!), `crates/sim-geom/src/regge/action.rs` defines a complete four-term intrinsic action and uses unconstrained logarithmic edge lengths $\sigma_e \equiv \ln\ell_e \in (-\infty, +\infty)$ (so that $\ell_e = e^{\sigma_e} > 0$ is automatically positive) as the dynamical variables:
$$S_{\mathrm{Regge}+R^2}[\sigma] \;=\; \underbrace{-\kappa_{\mathrm{EH}}\sum_{h \in \mathrm{int}} \ell_h\,\epsilon_h(\ell)}_{\text{3D Einstein–Hilbert}} \;+\; \underbrace{\gamma_{R^2}\sum_{h \in \mathrm{int}} \frac{\ell_h^2}{V_h^{\mathrm{dual}}(\ell)}\,\epsilon_h(\ell)^2}_{\text{positive-definite } R^2 \text{ curvature square (UV barrier)}} \;+\; \underbrace{\lambda_V\sum_{\sigma} V_\sigma(\ell)}_{\text{cosmological-constant volume (IR barrier)}} \;-\; \underbrace{\mu_B\sum_{\sigma} \ln\det G_\sigma(\ell)}_{\text{log positive-definite volume barrier}},$$
where each hinge edge's dual volume uses the barycentric allocation $V_h^{\mathrm{dual}}(\ell) \equiv \frac{1}{6}\sum_{\sigma \supset h} V_\sigma(\ell)$ (satisfying volume conservation $\sum_{\text{all } h} V_h^{\mathrm{dual}} \equiv V_{\mathrm{tot}}$ exactly!).

* **Scaling law (golden lock 4 verified to $< 10^{-13}$)**: when all edge lengths are uniformly rescaled $\sigma_e \to \sigma_e + c$ ($\ell_e \to e^c \ell_e$), the dimensionless angles $\epsilon_h$ are unchanged while $V_\sigma \propto e^{3c}$, so:
  $$S_{\mathrm{EH}} \propto e^{+c}, \qquad S_{R^2} \propto e^{-c}, \qquad S_{\mathrm{vol}} \propto e^{+3c}!$$
  This one line explains the structure of the entire phase diagram: $\gamma_{R^2} > 0$ uses $e^{-c}$ to block the short-distance ($\ell \to 0^+$) ultraviolet collapse, while $\lambda_V > 0$ uses $e^{+3c}$ to block the long-distance ($\ell \to \infty$) infrared expansion; together they turn the pure-EH GHP cliff into a healthy finite-energy bowl!

### 4.4.2 Exact, Term-Complete $O(T)$ Analytic Gradient via 4-Pass Adjoint

To run HMC (Chapter 8) or coupled double-wall relaxation, every step needs the exact gradient $\frac{\partial S}{\partial \sigma_e}$. Finite differences would recompute the entire mesh $2E$ times per step, making the computation thousands of times slower! We designed a **4-Pass Adjoint (reverse-mode automatic differentiation) recipe** that sweeps only four times with $O(T)$ complexity, guaranteeing that every term is accounted for, including the hidden coupling of $V_h^{\mathrm{dual}}$ to neighboring tetrahedra's edge lengths:

Put plainly: 4-Pass Adjoint is like backpropagation when training a neural network. The forward sweep records the local contribution of each tetrahedron; the reverse sweep sends the action's sensitivity for each edge back along the same dependency chain. The only difference is that here the "network" is a tetrahedral complex, and every step must be exact, with no term missed.

1. **Pass 1 (forward sweep over tetrahedra $\sigma$)**: for each tetrahedron, compute `simplex_geom_and_derivs`, accumulate the edge dihedral-angle sums $\Theta[h] \mathrel{+}= \theta_{k,\sigma}$ and dual volumes $V_h \mathrel{+}= \frac{1}{6} V_\sigma$, and compute $S_{\mathrm{vol}}, S_{\mathrm{barrier}}$.
2. **Pass 2 (sweep over interior edges $h \in \mathrm{int}$)**: compute $\epsilon_h = 2\pi - \Theta[h]$, $S_{\mathrm{EH}}, S_{R^2}$, and form two adjoint weights plus the direct derivative with respect to $s_h$ itself:
   $$w_\epsilon[h] = -\kappa_{\mathrm{EH}}\ell_h + \gamma_{R^2}\frac{2 s_h \epsilon_h}{V_h}, \qquad w_V[h] = -\gamma_{R^2}\frac{s_h \epsilon_h^2}{V_h^2}, \qquad \mathrm{grad\_s}[h] = -\kappa_{\mathrm{EH}}\frac{\epsilon_h}{2\ell_h} + \gamma_{R^2}\frac{\epsilon_h^2}{V_h}.$$
3. **Pass 3 (reverse sweep over tetrahedra $\sigma$)**: for each local edge $m \in \{0,\dots,5\}$ (corresponding to global edge $e = \mathrm{tet\_edges}[\sigma][m]$):
   $$\mathrm{grad\_s}[e] \;\mathrel{+}=\; \left(\lambda_V + \frac{1}{6}\sum_{k=0}^{5} w_V[e_k]\right)\frac{\partial V_\sigma}{\partial s_m} \;-\; \mu_B\,\frac{\partial \ln\det G_\sigma}{\partial s_m} \;-\; \sum_{k=0}^{5} w_\epsilon[e_k]\,\frac{\partial \theta_{k,\sigma}}{\partial s_m}.$$
4. **Pass 4 (chain rule back to logarithmic edge lengths $\sigma_e$)**: since $s_e = e^{2\sigma_e} \implies \frac{\mathrm{d}s_e}{\mathrm{d}\sigma_e} = 2 s_e$, multiply every edge contribution by $2 s_e$:
   $$\frac{\partial S}{\partial \sigma_e} \;=\; 2\,s_e\,\mathrm{grad\_s}[e].$$

**Measured check**: on a randomly perturbed non-flat `D6` with all four terms enabled, this 4-Pass gradient agrees component by component with central finite differences to `< 1e-7`, and the directional derivative to `< 1e-8`; with only the pure EH term enabled, every deep interior edge matches the Schläfli closed form $-\kappa_{\mathrm{EH}}\ell_e\epsilon_e$ to **`2.43e-14`**!

---

## 4.5 Avoiding the "Negative $\star_1$ Trap" of Dynamic Meshes: Intrinsic Positive-Definite $P_1$ FEM and the Whitney $1$-Form

Now consider the biggest challenge in placing matter and photon fields on dynamic Regge geometry (`v0.7` hard wall 4: `cw7_regge_collins_oneloop.rs`)!

In static Layer 1, the Voronoi dual face area $A_{uv}^*$ is always greater than $0$, so the conductance $\star_1 = A_{uv}^*/\ell_{uv} > 0$. But once we move to Layer 3, where edge lengths fluctuate wildly, the dihedral angles of two adjacent tetrahedra can easily sum to more than $180^\circ$ (an obtuse Delaunay violation); the circumcenter dual edge then "folds back," and the conventional DEC $\star_1$ weight **turns negative** — spurious negative energy levels appear in the Hamiltonian and the whole wave simulation becomes unstable at once.

**The purely intrinsic positive-definite solution (using only `simplex_geom`'s $G_\sigma, M_\sigma, V_\sigma$)**:

1. **Tree-level scalar field ($P_1$ linear finite elements, dimension $V \times V$)**:
   Use the barycentric gradient inner products $M_{ij} = \nabla\lambda_i \cdot \nabla\lambda_j$ computed in §4.2.2 to assemble the stiffness matrix directly:
   $$M^{(0)}_{uu} = \frac{1}{4}\sum_{\sigma \supset u} V_\sigma \succ 0, \qquad K^{(0)}_{v_i, v_j} \mathrel{+}= V_\sigma\,M_{ij} \succeq 0.$$
   Because $M_\sigma$ is positive semidefinite for every valid tetrahedron and $V_\sigma > 0$, $K^{(0)}$ **remains positive semidefinite no matter how the edge lengths are distorted**!

First, two plain-language remarks: the **barycentric coordinates** $\lambda_i$ are the linear interpolation weights of a point inside a tetrahedron relative to its four vertices (1 at vertex $i$ and 0 on the opposite face); the **Whitney $1$-form** is the standard building block that spreads an edge's electromagnetic field linearly across the whole tetrahedron — its beauty is that its curl is exactly constant inside each tetrahedron, so an obtuse mesh cannot flip the stiffness negative.

2. **Tree-level electromagnetic field (Whitney $1$-form Maxwell operator, dimension $E \times E$)**:
   Inside each tetrahedron, the edge $e_m$ connecting local vertices $(a, b)$ corresponds to a standard **Whitney $1$-form basis function**:
   $$\boldsymbol{\psi}_m(\mathbf{x}) \;=\; \lambda_a\nabla\lambda_b - \lambda_b\nabla\lambda_a, \qquad \nabla\times\boldsymbol{\psi}_m \;=\; 2\,\nabla\lambda_a \times \nabla\lambda_b \;=\; \text{exact constant inside the tetrahedron!}$$
   The key point: when the constant curls of the 6 local edges are written in the edge-vector basis $\frac{1}{6 V_\sigma} E_\sigma$, the coefficients turn out to be **6 pure-integer constant vectors completely independent of the edge lengths**:
   $$c_0 = (0,-2,2),\;\; c_1 = (2,0,-2),\;\; c_2 = (-2,2,0),\;\; c_3 = (0,0,2),\;\; c_4 = (0,-2,0),\;\; c_5 = (2,0,0)!$$
   Thus the entire curl–curl Maxwell stiffness matrix and the strictly positive-definite mass matrix are assembled in closed form from the intrinsic $G_\sigma, M_\sigma$:
   $$S^{(1)}_{e_m, e_n} \;\mathrel{+}=\; \frac{1}{36\,V_\sigma}\,c_m^{\mathsf{T}}\,G_\sigma\,c_n \;\succeq\; 0,$$
   $$M^{(1)}_{e_m, e_n} \;\mathrel{+}=\; \frac{V_\sigma}{20}\Big[(1+\delta_{ac})M_{bd} - (1+\delta_{ad})M_{bc} - (1+\delta_{bc})M_{ad} + (1+\delta_{bd})M_{ac}\Big] \;\succ\; 0.$$

3. **The exact discrete de Rham identity that never breaks ($S^{(1)}\mathrm{d}_0 \equiv 0$)**:
   For arbitrary tetrahedral vertex potentials $(f_0, f_1, f_2, f_3)$, once the 6 edge gradient differences $(f_1-f_0, f_2-f_0, f_3-f_0, f_2-f_1, f_3-f_1, f_3-f_2)$ are weighted by $c_0, \dots, c_5$, **every component cancels term by term to exactly zero**!
   * This pure-integer identity has been machine-proved and locked down by `ReggeGeometry.lean::whitney_tet_curl_annihilates_grad`;
   * Measured on a randomly perturbed non-flat `D6`, `cw7_regge_collins_oneloop.rs` finds:
     $$\|S^{(1)}\mathrm{d}_0\|_\infty \;=\; \mathbf{3.288975 \times 10^{-15}}, \qquad \|\Delta S^{(1)}\mathrm{d}_0\|_\infty \;=\; \mathbf{3.227196 \times 10^{-19}}!$$
   * Even in the static flat comparison, we use this intrinsic Whitney photon operator to compare the 12-direction speed-of-light anisotropy of three meshes: `D6` measures **`0.010565`**, beating the cubic lattice $\mathbb{Z}^3$ (**`0.067354`**, whose slanted Kuhn cuts expose strong photon anisotropy) by a full **$6.38\times$**, and clearly outperforming random `Poisson` (**`0.099460`**) by **$9.41\times$**!

*(Note: when Zone B needs reference coordinates for wave packets without modifying Zone A's `SimplicialComplex`, `cw7_regge_collins_oneloop.rs` uses a 45-line pure intrinsic face-adjacency **BFS rigid embedding** to reconstruct the coordinates of the entire flat spherical cavity from `flat_lengths` alone to within **`2.908784e-14`**!)*

---

## 4.6 This Chapter's Rust Modules, Lean 4 Anchors, and Honest Scientific Boundaries

### 1. Code and Formalization Anchor Cross-Reference
| Module and path | Zone and line count | Core content locked | Lean 4 anchor (`ReggeGeometry.lean`) |
| :--- | :---: | :--- | :--- |
| `sim-geom/src/regge/mod.rs` | Zone A (0 dependencies) | `ReggeError` typed errors and public exports | — |
| `sim-geom/src/regge/simplex.rs` | Zone A (0 dependencies) | $3\times 3$ Gram, Sylvester positive-definiteness, $M_\sigma$, subtraction-free `atan2`, and analytic partial derivatives | `regular_tet_two_gram_det`<br>`regular_tet_schlafli_symmetry` |
| `sim-geom/src/regge/complex.rs` | Zone A (0 dependencies) | 5 constructors, Edelsbrunner Canonical Pulling, order-preserving compaction, two-level interior labeling | — |
| `sim-geom/src/regge/action.rs` | Zone A (0 dependencies) | logarithmic edge lengths $\sigma_e$, Regge $+ R^2 + \lambda_V - \mu_B$, and the 4-Pass Adjoint gradient | — |
| `sim-search/src/suites/cw7_regge_collins_oneloop.rs` | Zone B (749 lines) | BFS rigid embedding, intrinsic $P_1$ FEM / Whitney $1$-form, and direction-resolved 1-Loop vacuum polarization | `whitney_tet_curl_annihilates_grad` |

### 2. Honest Scientific Boundaries (What Layer 3 Has Achieved vs. What It Has Not)
1. **Layer 3 itself is still 3D Euclidean intrinsic Regge (fixed topology, free edge lengths)**: `sim-geom::regge` rigorously implements pure intrinsic Regge simplicial geometry of 3D Euclidean space (for the Q4c Euclidean HMC ensemble, the flat Hessian $3 V_{\mathrm{deep}}$ diffeomorphism zero-mode separation, and the hard wall 1 / hard wall 4 measurements); it uses **fixed topology and free edge lengths**, has not yet implemented 4D Pachner topology flips, and does not build the 4D Lorentzian path integral directly on Layer 3's simplicial complex.
2. **The 4D Lorentzian dual-track complementarity at the symmetry-reduced level is complete, but it is not Layer 3's 4D dynamical topology**: the canonical 4D Mixmaster WDW coupled chord (`QG-4A`) and the zero-Wick-rotation Picard–Lefschetz complex thimble (`QG-4B`) each satisfy their corresponding WDW equation at the level of 4D Bianchi IX/$I_h$-reduced Minisuperspace; **still unsolved** are the unrestricted full-degree-of-freedom 4D Lorentzian path-integral sign problem, 4D Pachner topology flips, and the nonuniform Dirac constraint-algebra anomaly; the perturbative stability of the deep-tunneling region still awaits a complete treatment. See `CH08B` and `CH11`.
3. **Purely additive, zero breakage**: all of Layer 3 enters Zone A in a purely additive way, without changing a single line of Layer 1 / 2 code; all existing geometry and numerical locks (including the five HMC/Hessian locks in `cw5_regge_locks.rs`) remain bit-for-bit green.
4. **Sliver warning for `Poisson` in the flat background**: although Canonical Pulling guarantees $\chi = 1$ and flat deficit angles $< 10^{-12}$, random point placement itself still produces extremely flat slivers with initial regularity only **`0.0210`** (a factor of 20 worse than `D6`'s **`0.4120`**), which will cause the HMC ergodicity breakdown of `Poisson` (Sliver Jamming) in Chapter 8.

---

## 4.7 Self-Check After Reading This Chapter

1. **In 3D Regge geometry, where is spacetime curvature concentrated?** — It is concentrated on each interior 1D hinge edge $h$, with magnitude equal to $2\pi$ minus the sum of the dihedral angles of all tetrahedra around that edge (the deficit angle $\epsilon_h = 2\pi - \sum_{\sigma\supset h}\theta_{h,\sigma}$).
2. **Why do we not compute dihedral angles directly from $\sqrt{1 - \cos^2\theta}$?** — For extremely sharp/flat tetrahedra, the subtraction loses half the precision; instead we use the volume identity $\sin\theta_k = \sqrt{s_k / (\det G_\sigma M_{ii} M_{jj})}$ with `atan2`, which has zero subtractions throughout and preserves full 53-bit precision.
3. **Why must the cubic lattice and the quasicrystal use Canonical Pulling triangulation?** — Highly symmetric point clouds are full of polyhedra with $> 4$ cospherical points; using the globally smallest vertex index for a unique fan triangulation guarantees that neighboring polyhedra cut identical diagonals on their shared face, strictly preserving the manifold topology $\chi = 1$.
4. **Why switch to the Whitney $1$-form rather than the conventional Voronoi $\star_1$ on dynamic Regge geometry?** — Large edge-length fluctuations trigger the obtuse-angle negative-$\star_1$ trap; the Whitney $1$-form instead uses the intrinsic positive-definite $G_\sigma, M_\sigma$ directly, is always positive semidefinite, and is exactly locked to $S^{(1)}\mathrm{d}_0 \equiv 0$ by the pure-integer curl vectors $c_0\dots c_5$!

> **Preview of the next installment (the CH04B supplement and Chapter 5)**: With this, we have completely built the stage of the **three-layer scale-free regulator foundation (Layer 1 uniform SPD quasicrystal $\to$ Layer 2 spatially varying ADM conformal ruler $\to$ Layer 3 pure intrinsic dynamical Regge)**! Before turning to Chapter 5, read the supplement **CH04B** immediately following: it answers the two questions that run through the second half of the book — "Why is it called `e8-simulator`?" and "What exactly is a double wall?" After that, starting with Chapter 5, we formally enter Part III — bringing the "actors" onto the stage, from **Q1 first quantization (single-particle wavefunctions)** all the way to **Q4 quantum geometry**!

---


# Chapter 4 · Supplement (Closing Part II): Why Is It Called `e8-simulator`? A Complete Geometric Map From the $E_8$ Root Lattice to the "Double-Wall Universe"

> **Chapter scope and learning objectives**: After Chapters 3 and 4, you have completely mastered the three-layer regulator foundation of our 3D spatial stage ($D_6 \to H_3$ icosahedral quasicrystal DEC, the spatially varying ADM conformal ruler, and pure intrinsic dynamical Regge). Before we formally open Part III (Chapter 5) and put quantum wavefunctions on stage, we must first thoroughly address two fundamental questions that readers will inevitably ask:
> 1. **If the 3D mesh constructed in Chapters 3 and 4 is in fact cut and projected from the 6D $D_6$ lattice, why is the whole project named `e8-simulator`?** Where exactly does $E_8$ hide?
> 2. **From Chapter 5 §5.5 all the way to Chapter 10, what exactly is the geometric structure of the "double wall (the $L$ wall and the $R$ wall)" that keeps appearing? Why can a single wall not support chiral fermions, the grand-unified frequency tower, ultralight neutrino masses, and dark matter?**
>
> After reading this chapter, you will have a master map covering the second half of the book (`CH05`–`CH11`): you will understand the exact root-lattice decomposition $E_8 = \mathrm{Glue}(D_6 \oplus D_2)$, why a single $E_8$ cannot accommodate the Standard Model color charges and therefore naturally leads to the parallel double boundary $E_8^{(1)} \oplus E_8^{(2)}$, the five physical roles the double wall plays in this simulator, and the honest boundary between Tier A (already coded) and Tier C (higher-dimensional conceptual hypotheses).

---

## 4B.1 Plain-Language Intuition: Why Is This Project Called `e8-simulator`, and Why Is One Wall Not Enough?

### 4B.1.1 Why Start from $E_8$ and End Up at 3D $D_6 \to H_3$?

In mathematics, 8-dimensional space contains a very special lattice called the **$E_8$ root lattice**, or $E_8$ for short. It is not an exotic term physicists picked up casually; it is a unique extremal structure in geometry and number theory:
* It achieves the **densest sphere packing** in 8-dimensional space (rigorously proved in 2016 by Fields Medalist Maryna Viazovska);
* It is an extremely rare **even unimodular lattice** — it looks exactly the same in position space and in momentum/Fourier space, inherently combining extreme symmetry with distortion-free duality;
* Its shortest nonzero vectors comprise exactly **$240$ equal-length roots**, corresponding to the exceptional Lie group $E_8$ of maximal symmetry.

But the macroscopic space we inhabit has only **3 spatial dimensions $+$ 1 time dimension**, and no computer can brute-force discretize the entire universe on an 8-dimensional grid. So what exactly is the kinship between $E_8$ and the 3D icosahedral quasicrystal $D_6 \to H_3$ that we have been using throughout the previous two chapters?

The answer is like cutting an 8-dimensional diamond along its most symmetric cross-section:
* **Cut the 8D $E_8$ into a 6D main spatial part ($D_6$) and a 2D orthogonal complement ($D_2$)**:
  $$E_8 \;=\; \mathrm{Glue}\big(D_6 \oplus D_2\big).$$
* **The 6D $D_6$** is precisely the smallest integer parent lattice whose projection realizes the 3D icosahedral symmetry group $I_h$ (order 120) — obliquely cutting and projecting $D_6$ into the 3D physical space $E_\parallel$ and the 3D hidden internal space $E_\perp$ produces the scale-free regulator foundation **$D_6 \to H_3$** of the whole book (Chapter 3)!
* **The 2D $D_2$** carries the extra / time-slice structure orthogonal to 3D space (as well as the massless degree of freedom $\chi$ that we use in `CH08B` as the 4D Lorentzian Page–Wootters clock).

Therefore, the name **`e8-simulator`** does not claim that we brute-force simulated the entire 8-dimensional continuum on a laptop; it means that **the simulator's 3D quasicrystal spatial regulator ($D_6 \to H_3$), higher-dimensional internal-space harmonic tower ($E_\perp$), and grand-unified gauge structure all share a single discrete algebraic lineage descending from $E_8$ (and from the parallel double boundary $E_8^{(1)} \oplus E_8^{(2)}$ to be revealed below)**!

### 4B.1.2 What Is a "Double Wall"? — A Higher-Dimensional Sandwich Between Two Branes

If the entire universe contained only a **single sheet** of 3D $D_6 \to H_3$ quasicrystal (one lonely wall), we could already compute atomic orbitals (`C-3`), magnetic monopoles (`M-1`), and self-gravitating stars (`G-3`) quite successfully. But once the deepest structures of the Standard Model are brought in, **a single wall immediately runs into four unavoidable difficulties**:
1. **The chiral-fermion pairing problem**: in lattice field theory, a single discrete lattice can hardly conjure purely left-handed fermions out of nothing (the Nielsen–Ninomiya doubling theorem); but if **two parallel walls (the $L$ wall and the $R$ wall)** are placed along the 5th dimension, then — just as with the domain-wall fermions proposed by David Kaplan in 1992 — the left-handed zero mode is automatically pinned to the **$L$ wall**, while the right-handed mirror zero mode is pushed to the **$R$ wall**!
2. **Without a standing-wave cavity, no double-wall frequency tower can grow**: just as a guitar needs an upper and a lower nut to lock in an exact overtone series, only two parallel walls separated by a finite thickness $R_{\mathrm{wall}}$ can form a discrete 3D harmonic tower ($M_n = n M_{\mathrm{KK}}$) in the inter-wall internal space $E_\perp$, from which the high-energy cutoff $\Lambda_{\mathrm{UV}}$ and the parameter-free frequency $\omega_{\log}$ are derived.
3. **Without two walls, there is no across-wall interference or tunneling suppression**: the Aharonov–Bohm across-wall flux switch ($\phi_{\mathrm{AB}}$), double-wall self-adjusting screening (discrete Csáki), and the nonequilibrium double-wall chiral quench (the three microscopic Sakharov ingredients) all rely on finite tunneling between the $L$ wall and the $R$ wall, $\gamma(R_w) = \gamma_0 e^{-R_w/\xi_w}$.
4. **The most natural geometric home for dark matter and neutrinos**: if the $L$ wall houses the Standard Model photons and Higgs we can see, while the opposite $R$ wall lies across a gap of $R_{\mathrm{wall}} \sim 84\text{--}200\,\ell_P$ yet **shares the same gravitational floor** with us, then pure $R$-wall matter that "interacts only with gravity and not at all with $L$-wall photons or the Higgs" becomes a natural dark-matter candidate; and right-handed neutrinos that tunnel weakly across the wall naturally explain why neutrinos are ten million times lighter than electrons!

Here is an everyday analogy for the whole "double-wall universe":
> **Imagine a two-story rehearsal studio (the $L$ floor and the $R$ floor), separated by a soundproof wall of thickness $R_{\mathrm{wall}}$ (the internal space $E_\perp$).**
> * We live on the **$L$ floor** and can see the lights (photons) and sound system (the Higgs) of the $L$ floor;
> * The people on the **$R$ floor** are completely transparent to our lights, but both floors share the same reinforced floor (**gravity**), so we can feel their weight through it;
> * Only a tiny handful of neutral messengers carrying no $L$-floor electromagnetic charge (right-handed neutrinos, the singlet $\sigma$, and the across-wall portal) can penetrate the soundproof wall and produce weak resonance and interference between the two floors!

---

## 4B.2 Unified Mathematical Language: $E_8$ Root-Lattice Decomposition, the Single-$E_8$ Bottleneck, and the Parallel Double Boundary $E_8^{(1)} \oplus E_8^{(2)}$

We organize "why it is called e8-simulator yet heads toward double walls $E_8^{(1)} \oplus E_8^{(2)}$" into three precise algebraic facts; no slogans, only roots and ranks.

### 4B.2.1 Exact Root Decomposition of a Single $E_8$ and the $176$ "Glue Roots"

The 8-dimensional $E_8$ root lattice is defined as the set of all vectors whose coordinates are either all integers or all half-integers and whose 8-dimensional coordinate sum is even:
$$\Lambda_{E_8} \;=\; \left\{\,\mathbf{v} \in \mathbb{Z}^8 \cup \left(\mathbb{Z} + \tfrac{1}{2}\right)^8 \;\middle|\; \sum_{i=1}^{8} v_i \equiv 0 \pmod{2}\,\right\}.$$
Split the first 6 coordinates into the $D_6$ subspace and the last 2 into the orthogonal $D_2$ subspace: all **$240$ roots of squared length $2$** in $E_8$ decompose exactly into three blocks, not one root more or less:
$$\underbrace{240}_{\Lambda_{E_8}\text{ all roots}} \;=\; \underbrace{60}_{D_6\text{ spatial roots }(\pm 1, \pm 1, 0^4;\, 0^2)} \;+\; \underbrace{4}_{D_2\text{ orthogonal roots }(0^6;\, \pm 1, \pm 1)} \;+\; \underbrace{176}_{\text{cross-dimensional glue roots (Glue Vectors)}}!$$
*(These $176$ glue roots include $128$ spinor roots whose coordinates are all half-integers $(\pm\frac{1}{2})^8$ and $48$ cross-block integer roots $(\pm 1, 0^5;\, \pm 1, 0)$.)*

**Key physical implication (how do the dimensions "entangle" into one whole?)**:
Of these $240$ roots, as many as $176$ span both the $D_6$ spatial part and the $D_2$ time / orthogonal part at once! This means $E_8$ is **not** two unrelated sets of blocks loosely bolted together; rather, the underlying lattice structure forces $D_6$ and $D_2$ to evolve in sync (we already tested this in the earlier benchmark `[P6]`: dilate $D_6$ alone without matching $D_2$ and all $176$ glue roots break at once, with $0/176$ mapping back).

### 4B.2.2 Why a Single $E_8$ Is Not Enough: The Parallel Double Boundary $E_8^{(1)} \oplus E_8^{(2)}$

Many attempts to pack 4D gravity plus all Standard Model particles into a single $E_8$ run into a hard algebraic obstruction (for example, the famous Distler–Garibaldi 2010 No-Go for chiral embedding in a single $E_8$). We have directly verified the same pure-integer theorem within our own framework:

> **Single-$E_8$ orthogonal-complement theorem**: once you allocate 6 of the 8 dimensions of $E_8$ to the spatial regulator $D_6$ (used to cut and project the 3D icosahedral quasicrystal $H_3$), the remaining root space orthogonal to $D_6$ inside **the same $E_8$** is only:
> $$D_6^\perp \cap \Lambda_{E_8} \;=\; D_2 \qquad \big(\text{rank } 2\text{, containing only } 4 \text{ roots!}\big)$$
> Meanwhile the Standard Model strong-interaction color group $SU(3)_C$ needs at least $6$ roots ($A_2$), and the Pati–Salam grand-unified group $SU(4)_C \times SU(2)_L \times SU(2)_R$ needs rank $5$ — **mathematically, a single $E_8$ can never accommodate "$D_6$ quasicrystal spacetime" plus "the full Standard Model gauge group"!**

This unavoidable mathematical obstruction pushes our framework directly toward a **parallel double-boundary structure** highly isomorphic to heterotic superstrings / Hořava–Witten M-theory:
$$E_8^{(1)} \;\oplus\; E_8^{(2)} \qquad \text{(sandwiched between two parallel walls } L \text{ and } R \text{!)}$$
* **Geometric regulator sector $E_8^{(1)} = \mathrm{Glue}(D_6 \oplus D_2)$**: dedicated to supporting the 3D quasicrystal space ($D_6 \to H_3$), the 3D hidden internal space $E_\perp$, and the time / double-wall orthogonal sector ($D_2$);
* **Gauge and matter sector $E_8^{(2)} \supset E_6 \oplus A_2 \longrightarrow \mathrm{PS\text{-}3}$**: dedicated to carrying the Standard Model and the three-generation Pati–Salam grand-unified gauge group (`PS-3`, namely the $SU(4)_C \times SU(2)_L \times SU(2)_R$ of the earlier benchmark `[P4]`, broken at $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ down to the Standard Model and unified at $M_{\mathrm{GUT}} = 10^{16}\,\mathrm{GeV}$ with $\alpha_{\mathrm{GUT}}^{-1} = 41.406$)!

### 4B.2.3 Unified Mathematical Formulation of the Double-Wall System (the Block-Matrix Skeleton from $2V$ to $16V$)

In the discrete code of `e8-simulator`, the double wall (the $L$ wall and the $R$ wall) is always written as an extremely clean, unified **$2 \times 2$ block Hamiltonian**:
$$H_{\mathrm{DW}}\big(\Delta V, R_w, \phi_{\mathrm{AB}}\big) \;=\; \begin{pmatrix} H_L + \Delta V\,I & -t(R_w)\,T_{\mathrm{port}}(\phi_{\mathrm{AB}}) \\[4pt] -t(R_w)\,T_{\mathrm{port}}(\phi_{\mathrm{AB}})^\dagger & H_R \end{pmatrix}, \qquad t(R_w) \;=\; t_0\,e^{-R_w / \xi_w}.$$

Through this unified $2 \times 2$ skeleton, you can take in at a glance the common logic of all 6 groups of double-wall experiments in the second half of the book:
* **Upper-left block $H_L$**: the 3D $D_6 \to H_3$ quasicrystal operator on the $L$ wall where we live (scalar Laplacian $K_{D_6}$, Dirac magnetic monopole, or the $8V$ Wilson–Callias fermion operator);
* **Lower-right block $H_R$**: the mirror operator on the opposite $R$ wall ($K_{D_6}$ for the scalar cavity; for $16V$ chiral fermions, the strictly isospectral opposite-chirality mirror $H_R \equiv X H_L X$);
* **Off-diagonal block $-t(R_w) T_{\mathrm{port}}$**: the quantum tunneling bridge across the double-wall gap $R_w$, decaying exponentially with wall separation $R_w$ and able to carry the Aharonov–Bohm flux phase $\phi_{\mathrm{AB}}$ or the CP-breaking phase $\theta_{\mathrm{CP}}$!

---

## 4B.3 The Five Roles the Double Wall Plays in the Second Half of the Book (Map First, Results Later)

The double wall is an interface used from Chapter 5 through Chapter 10. For now, remember only that it will appear in five ways; we deliberately give no measured numbers here, leaving each result to its chapter:

1. **Chiral separation and CP quench**: the two walls separate the left- and right-handed zero modes, and across-wall tunneling supplies a controllable CP phase; this is the main line of §5.5 in Chapter 5.
2. **Tunneling switch and self-adjusting screening**: varying the flux between the walls and the wall separation tests gauge invariance and vacuum-energy self-adjustment; Chapters 5 and 11 give the full positive and negative results.
3. **Inter-wall harmonic tower**: the finite wall separation supports a discrete harmonic tower in internal space, governing the high-energy cutoff and frequency tower; Chapters 7 and 9 use it.
4. **Resonator-cavity scale of the 4D Lorentzian chord**: the double-wall high-energy scale supplies the energy scale for the 4D quantum bounce problem; details are in the Chapter 8 continuation.
5. **Higgs filtering, neutrinos, and dark matter**: across-wall tunneling and double-wall geometry determine neutrino suppression, pure $R$-wall dark matter, and Higgs narrow-band filtering; Chapter 10 develops this.

These five roles are the "double-wall interface" that Part II hands to Part III; the numbers, errors, and No-Go boundaries for each role remain in their chapters and Chapter 11.

## 4B.4 The Double Wall in Rust and Lean 4

These double-wall structures are not blackboard sketches: the harmonic tower, single-point portal, chiral quench, double-wall Regge, and 4D Lorentzian chord all have corresponding Rust modules in Zone B, with their core integer invariants locked by several Lean 4 modules. Complete module paths, Lean anchors, and version correspondences are collected in Appendix C and the chapter-end cross-reference tables; here we keep only the interface map and do not repeat details in advance.

## 4B.5 Honest Scientific Boundaries (Tier A Actual Code vs. Tier C Higher-Dimensional Open Frontier) and Self-Check

### 1. Three Honest Boundaries We Never Blur
1. **What is actually written as pure FP64 code (Tier A)**:
   * 6D $D_6 \to 3\mathrm{D}\,H_3$ icosahedral quasicrystal cut-and-project and the three-layer regulator foundation;
   * the scalar and mirror fermions of the real 3D $D_6$ double-wall cavity, double-wall harmonic-tower fixed points, discrete Csáki asymmetric relaxation, and the double-wall Gaussian filter;
   * the `PS-3` two-loop gauge unification and the `v0.8` two-loop Higgs RGE numerical evolution carried forward.
2. **Higher-dimensional frontier not yet closed from first principles (Tier C, explicitly left blank!)**:
   * **We have not yet dynamically solved the full $E_8 \times E_8$ heterotic supergravity equations on a 10D / 11D continuous or discrete manifold**;
   * **We have not yet derived from first geometric principles the cross-scale hierarchy mechanism explaining why the Route A double-wall separation, the three-in-one $\sigma$, and the electroweak Higgs end up at different energy scales** (as well as Route B's exponential warping mechanism);
   * **We have not yet implemented the full early-universe thermal-history Boltzmann evolution of pure $R$-wall mirror dark matter ($\Omega_{\mathrm{DM}} h^2$ and $\Delta N_{\mathrm{eff}}$)**.
3. **The single most accurate characterization**: `e8-simulator` is an open computational physics laboratory whose geometric blueprint is $E_8 \supset D_6 \oplus D_2$ plus the parallel double boundary $E_8^{(1)} \oplus E_8^{(2)}$, and which **fully implements every precisely discretizable and numerically verifiable 3D/4D substructure as zero-dependency pure Rust code**.

### 2. Self-Check After Reading This Chapter (Enter Chapter 5 with These Four Answers in Hand!)
1. **Since the 3D mesh is cut and projected from the 6D $D_6$, why is the project called `e8-simulator`?** — Because $D_6$ is the main icosahedral spatial part of the 8-dimensional even unimodular lattice $E_8 = \mathrm{Glue}(D_6 \oplus D_2)$ (locked together with the 2D orthogonal part $D_2$ by $176$ glue roots), while the gauge and matter sector is carried by the parallel double boundary $E_8^{(2)} \supset E_6 \to \mathrm{PS\text{-}3}$.
2. **Why can a single $E_8$ not hold "$D_6$ spacetime $+$ the full Standard Model," forcing the double boundary $E_8^{(1)} \oplus E_8^{(2)}$?** — Because inside a single $E_8$, $D_6^\perp \cap \Lambda_{E_8} = D_2$ has only 4 roots (rank 2), which mathematically cannot accommodate the strong $SU(3)_C$ (at least 6 roots) and Pati–Salam $SU(4)_C$.
3. **What five things does the "double wall ($L$ wall and $R$ wall)" accomplish in the simulator?** — (1) chiral separation and nonequilibrium CP quench; (2) the AB flux switch and the discrete Csáki self-adjustment test; (3) the inter-wall 3D harmonic tower and the high-energy UV survival islands; (4) the resonator-cavity energy scale of the 4D Lorentzian chord; (5) Higgs narrow-band filtering, across-wall neutrinos, and pure $R$-wall dark matter. The numbers for each are left to the corresponding chapter.
4. **What happens if you casually open two bare tunneling points between the $L$ wall and the $R$ wall?** — They form an illegal cross-wall loop that bypasses the $L$-wall gauge field and immediately destroys the Dirac string invisibility of the internal magnetic monopole! You will soon see the exact measurement of this gauge selection rule for yourself in the next chapter (Chapter 5, §5.5.1 `A-7`)!

> **Part II is now formally and successfully concluded! Next chapter (Chapter 5)**: the stage (the three-layer regulator $+$ the double-wall $E_8^{(1)} \oplus E_8^{(2)}$ blueprint) is 100% built — now open Part III and formally invite **Q1 first quantization (single-particle wavefunctions)** onto the stage!

---


# Part III: The Four-Rung Quantum Ladder (Q1 → Q4) in Depth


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

In a 3D spherical cavity of radius $R_{\mathrm{int}} = 4.5$ (`r_cut = 7.5`), we place a completely spherically symmetric quartic-oscillator potential $V_{\mathrm{HO4}}(r) = \frac{1}{2} r^2 + \frac{1}{20} r^4$ (the quartic term breaks the accidental $SU(3)$ degeneracy of the pure harmonic oscillator, cleanly separating $2s$ from $1d$ and $2p$ from $1f$, and leaving only the pure $SO(3)$ spherical degeneracy!).

Writing down the discrete symmetric Hamiltonian (reusing the DEC Laplacian $K$ of Chapter 2):
$$H_{uu} = \frac{D_u}{V_u} + V_{\mathrm{HO4}}(r_u), \qquad H_{uv} = -\frac{w_{uv}}{\sqrt{V_u V_v}} \quad (u \sim v).$$

Placing the same central potential on three grids of equal density ($\rho = 1.000$) and solving the low-energy spectra (`sim_search::c3_dwave::analyze`) yields strikingly different results:

| Grid type | Retained point-group symmetry | $3d$ ($\ell = 2$, 5-dimensional) level pattern and splitting | $1f$ ($\ell = 3$, 7-dimensional) level pattern | Agreement with group-theory predictions |
| :--- | :---: | :--- | :--- | :---: |
| **$D_6 \to H_3$ icosahedral quasicrystal** | $I_h$ (order 120) | **`"5"`** ($H_g$ strictly fivefold, splitting **`< 1e-12`**) | **`"4+3"`** ($G_u \oplus T_{2u}$, forbids $2p$–$1f$ mixing!) | **100% exact** |
| **$\mathbb{Z}^3$ cubic lattice** | $O_h$ (order 48) | **`"2+3"`** ($E_g \oplus T_{2g}$, spurious splitting **`0.109`**) | `1+3+3` (contains $T_{1u}$, spuriously mixes with $2p$) | **100% exact** |
| **`PoissonVoronoi` random grid** | None ($C_1$) | All split into 5 separate spurious lines (splitting **`> 1e-2`**) | All split into 7 spurious lines | No symmetry protection |

### 5.2.2 Unbiased Bulk-Space Test (`C-3b` / `B-1`): Move the Nucleus Off the Origin, and $D_6$ Still Clearly Beats $\mathbb{Z}^3$ by $22.9\sigma$!

A natural question follows: "*We just placed the nucleus exactly at the icosahedral symmetry center of the $D_6$ quasicrystal, $\mathbf{r}_0 = (0,0,0)$, so of course there was no splitting! If in a real physical setting the nucleus moves freely through space, away from the symmetry center (equivalent to randomly shifting the internal-space phason $\mathbf{c}_\perp$), will $D_6$ still beat the cubic lattice?*"

This is the ultimate test that `B-1` (`cw1_zeeman_wavepacket.rs`) answers head-on with sparse Block-6 Davidson on a **ten-thousand-vertex bulk spherical cavity**! We push the cavity scale up to $L \in \{2.0, 2.5, 3.0\}$ (with the vertex count climbing to $V = 10{,}353$) and collect statistics on the $3d$ fivefold splitting over 16 off-origin random phason shifts $\mathbf{c}_\perp$:

* **$L = 2.0$**: the `D6` mean **`1.972052e-2`** is already below the `Z3` value **`2.222118e-2`**;
* **$L = 3.0$ ($V = 10{,}353$)**:
  * the measured `D6` splitting plunges to **`4.0543e-3`**, with a convergence exponent of **$\gamma_{D_6} \approx 4.20$** (precisely realizing the **$O(a^4)$** predicted by the group theory of Chapter 3!);
  * while `Z3` stays stuck at **`9.7749e-3`** (converging at a glacial pace of only $O(a^2)$);
  * even the **worst single sample** among the 16 `D6` samples lies more than $40\%$ below `Z3`, with an overall statistical significance of **$22.9\sigma$**!

This proves that **the icosahedral quasicrystal's advantage is no artifact of origin symmetry; it is a genuine bulk $O(a^4)$ rotational-fidelity advantage!**

### 5.2.3 Weak-Field Zeeman Quantum Magnetometer (`A-6`): `0.002%` Five-Line Equidistance and Honest Finite-Lattice-Spacing Renormalization

Since the $3d$ orbitals of $D_6$ have zero spurious splitting at zero magnetic field, let us apply an extremely weak uniform magnetic field along the $z$ axis, $B \in [10^{-4}, 10^{-2}]$ (adding the Peierls magnetic phase $\theta_{uv} = \frac{B}{2}(x_u y_v - y_u x_v)$ through the edge links); continuum quantum mechanics predicts that the five levels with magnetic quantum numbers $m = -2, -1, 0, +1, +2$ should split into **5 strictly equidistant Zeeman lines**!

`cw1_zeeman_wavepacket::zeeman_scan` produces two measured results of great pedagogical value:
1. **Five-line equidistance accuracy advantage**: at $B = 10^{-3}$, the adjacent spacings of the five `D6` lines are highly uniform, with a relative equidistance error of **`equidist_rel < 1e-3`** (measured to **`0.002%`**); by contrast, the cubic `Z3` carries a spurious cubic splitting of `0.109` already at zero field, so the weak-field Zeeman signal is completely drowned out!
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
* **3D real-time light cone (`S-1`: `cs1_resonance_lightcone.rs`)**: releasing a compact wavepacket from the origin, evolving 128 steps forward and reversing 128 steps back, gives a measured `D6` time-reversal L2 error of **`< 1e-12`** (with axial vs. diagonal anisotropy far below that of `Z3`, showing an $8\times$ advantage at `V = 7,039`).
* **Wavepacket scattering off the monopole (`A-8`: `cw1_zeeman_wavepacket::monopole_scatter`)**: we fire a 3D complex wavepacket sideways at the $n_D = 5$ monopole. The magnetic Lorentz force (the monopole's radial field $\mathbf{B} \propto \hat{\mathbf{r}}/r^2$) produces a clear transverse deflection of **`-0.157586`** (versus only **`5e-16`** for the field-free wavepacket); after the run, reversing time returns the wavepacket exactly to its starting point, to within **`2.33e-15`**, and the run exports a 5-frame `.vtu` / `.pvd` animation sequence for 3D visualization!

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
  3. even while inter-wall loss is underway, rotating the direction of the $n_D = 2$ Dirac string inside wall $L$ changes the evolution trajectory of the whole double-wall system by only **`< 1e-12`** (measured `2.40e-14`), whereas the half-integer control $n_D = 0.5$ gives **`control_diff > 1e-4`**!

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

---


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
* previously, at $R_{\mathrm{int}} = 15$ ($V = 14{,}281$), the Virial reached `0.956`;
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
    **Why does it jump by nearly a factor of $5$?** Because in the ADM conformal metric the stellar core's physical volume is inflated by $\widetilde{V}_u = \psi_{c,u}^6 V_u$! The same total particle number is diluted over the inflated physical volume, so the quartic repulsion energy density $\lambda_h |\psi|^4 \propto \lambda_h / \psi_c^6$ is suppressed by the geometric expansion by a full factor of $\psi_c^6$! Dividing the measured $\lambda_c$ by the measured stellar-core $\psi_c^6$ lands on an approximately constant value across nearly a fivefold volume expansion, **$\lambda_c / \psi_c^6 \approx 0.092\text{--}0.108$** —an exact general-relativistic geometric effect captured first-hand by a purely numerical measurement!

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
1. **Exact one-way reduction lock ($\eta = 0$)**: with backreaction off, the bidirectional loop solution matches the original one-way `G-3` solution to **`2.93e-11`**;
2. **A genuine collapse phase transition induced by the Higgs weakening gravitational stiffness**:
   * for $\eta \le 0.15$, the system converges smoothly to a healthy star (measured stellar radius **`r_rms = 2.908–3.282`**);
   * once the critical threshold **$\eta_c \in (0.15,\; 0.20)$** is crossed, the local $G_{\mathrm{eff}}$ explodes and triggers a positive-feedback runaway, collapsing instantly at $\eta = 0.20 / 0.30$ to **`r_rms = 0.0753 / 0.0617`**!
3. **Stellar-core Higgs rebound triggered by the $\psi_c^* = \frac{5}{4}$ Lichnerowicz peak**:
   As $\eta$ is increased in the smooth regime, the stellar core's conformal factor $\psi_c$ passes through the Lichnerowicz curvature peak point **$\psi_c^* = \frac{5}{4}$** mentioned in Chapter 3 (proved in `QuantumGravity.lean` to be the global maximum upper bound), so the curvature's push on the Higgs first increases and then decreases, directly giving the delicate rebound signal in the stellar-core Higgs field value **`h_core: 0.7852 -> 0.7983`**!

---

## 6.4 Gauge–Higgs Topological Solitons: $U(1)$ Meissner Photon Mass (`A-1`) and the $SU(2)$ Hedgehog Magnetic Monopole (`A-4`)

The previous section joined the scalar condensate field to a curved background; this section adds gauge fields, gives the fields a phase, and looks at what new topological objects appear.

In the acoustic analogy of the universe, the electromagnetic force is the massless fundamental band, while the weak force is a high-pass waveguide with a cutoff gap ($m_{W,Z} \approx 80\text{--}91\,\mathrm{GeV}$). This mechanism—**the Higgs field squeezing mass out of massless gauge bosons (the Anderson–Higgs mechanism)**—and the **nonsingular magnetic monopole soliton** that grows automatically as a knot in a non-Abelian gauge field were both implemented and run in pure FP64 during the `v0.6` era (`A-1` and `A-4`).

### 6.4.1 `A-1` (`H-1C`): $U(1)$ Meissner Screening, Emergent Photon Mass, and Type-II Higgs Suppression

Using the full DEC 2-face complex of Chapter 2 (vertices $V$, edges $E$, 2-faces $F$, and $\star_2$), we write in `cw2_gauge_higgs.rs` the strictly $U(1)$ gauge-invariant Abelian–Higgs energy functional:
$$E_{U(1)}[H, A] \;=\; \sum_{e=(u\to v)} w_e\,\big|H_v - e^{i q_H A_e} H_u\big|^2 \;+\; \sum_{u} V_u\,\lambda_h\big(|H_u|^2 - v^2\big)^2 \;+\; \frac{2}{g_A^2}\sum_{f \in F} \star_{2,f}\,\sin^2\!\left(\frac{F_f}{2}\right),$$
where the face magnetic flux is $F_f = \sum_{e\in\partial f}\sigma_{f,e} A_e$, and we use $2\sin^2(F_f/2) \equiv 1 - \cos F_f$ with Kahan compensated summation to prevent floating-point precision loss at small field strengths. Varying this functional yields the exact photon mass predicted by theory:
$$m_A^{\mathrm{theory}} \;=\; \sqrt{2}\,q_H g_A v.$$

We feed a uniform weak external magnetic field $B_0 = 0.05$ into the outer shell of a 3D $D_6$ spherical cavity (`R_int = 4.5`), relax all degrees of freedom of the interior complex Higgs $H_u$ and gauge links $A_e$ (`max_grad <= 2.44e-14`, random gauge transformation error **`<= 4.44e-16`**, finite-difference gradient agreement `1.3e-9 / 4.4e-9`!), and measure the core magnetic-field penetration ratio with the **signed reference-flux projection** $B_{\mathrm{core}} / B_0 = \frac{\sum_{f \in \mathrm{core}} \star_{2,f} F_f(v) F_f(0)}{\sum_{f \in \mathrm{core}} \star_{2,f} F_f(0)^2}$:

1. **Accurately tracking the 3D spherical Meissner analytic curve**:
   The continuum Meissner formula for the field at the center of a 3D sphere is $\frac{B_{\mathrm{core}}}{B_0} = \frac{x^3}{3(x\cosh x - \sinh x)}$ ($x = m_A R_{\mathrm{eff}}$). As the Higgs vacuum expectation value $v$ scans from `0.0` to `1.20`, the measured core field goes from freely penetrating to being exponentially expelled from the sphere:
   $$v = 0.0 \to \mathbf{1.000}, \quad 0.25 \to \mathbf{0.875}, \quad 0.50 \to \mathbf{0.612}, \quad 0.80 \to \mathbf{0.337}, \quad 1.20 \to \mathbf{0.140}!$$
   *(Because `B_core` is averaged over the entire core ball of radius $r < 1.8$ and the field naturally rises from the center toward the shell, the measured values are systematically slightly higher than the single-point analytic formula at $r = 0$—completely consistent with 3D geometry and physics!)*
2. **An extra superconducting phenomenon (Type-II Higgs amplitude suppression)**:
   Compare the "London solution with fixed amplitude $|H_u| \equiv v$" with the "full complex Higgs solution with $|H_u|$ released to relax freely": at every $v > 0$, the full solution's total energy is strictly lower (for example, at $v = 0.25$, **`0.3430387 < 0.3437807`**), while the core magnetic-field penetration deepens slightly (**`0.877216 > 0.874676`**)—because in the presence of a magnetic field the dynamical Higgs field actively lowers its own amplitude slightly, $|H_u| < v$, to reach a lower total free energy. This is the textbook phenomenon of a magnetic field suppressing the order parameter in a superconductor!

### 6.4.2 `A-4` (`M-2`): The Dirac-String-Free, Nonsingular $SU(2)$ 't Hooft–Polyakov Hedgehog Magnetic Monopole

In `M-1` of Chapter 5, the Abelian $U(1)$ Dirac magnetic monopole required artificially excising the center vertex and still dragged a singular Dirac string. But in 1974, 't Hooft and Polyakov proved that in a non-Abelian $SU(2)$ gauge theory with a three-component adjoint Higgs field $\vec{\Phi}_u \in \mathbb{R}^3$, **no hole needs to be cut and no singular string is needed**: purely from the outer shell's "hedgehog topological winding boundary" $\vec{\Phi}_u = v\,\hat{\mathbf{r}}_u$ (pointing outward everywhere like a sea urchin), the center naturally grows a smooth, finite-energy magnetic-monopole topological soliton!

In `cw2_su2_monopole.rs`, we represent each edge's $SU(2)$ link by Chapter 2's Engine 4 **unit quaternion $q_e = (q_0, \mathbf{q}) \in S^3$** (the adjoint rotation $R(q_e)\vec{\Phi}_u$ uses the exact Rodrigues formula), and write the discrete Georgi–Glashow functional with exact BPS coefficients:
$$E_{SU(2)}[\vec{\Phi}, q] \;=\; \frac{1}{2}\sum_{e=(u\to v)} w_e\,\big\|\vec{\Phi}_v - R(q_e)\vec{\Phi}_u\big\|_2^2 \;+\; \sum_{u} V_u\,\frac{\lambda}{4}\big(\|\vec{\Phi}_u\|_2^2 - v^2\big)^2 \;+\; \frac{4}{g^2}\sum_{f \in F} \star_{2,f}\,\big(1 - q_{f,0}\big).$$
Using the manifold Lie-algebra exponential update $q_e \leftarrow \exp(-\eta\mathbf{g}_e)\cdot q_e$ with BB/Armijo line search (Barzilai–Borwein step size and Armijo line search), we obtain a clean soliton solution on the real $D_6$ quasicrystal in `0.82 s`:
* **Exact $SU(2)$ gauge invariance and analytic-gradient lock**: under random local $SU(2)$ gauge rotations the total energy is invariant to **`1.78e-15`** (`audit_w2` locks it to `< 1e-13`), and the finite-difference residuals of the gradient in $\vec{\Phi}$ and in the quaternion manifold tangent space are only **`2.65e-9`** and **`2.69e-10`**;
* **Automatic vanishing of the nonsingular core**: although the outer shell has $|\vec{\Phi}| = 1$, the topological winding number $Q_{\mathrm{top}} = 1$ cannot be unwound, so the core amplitude is forced to vanish continuously of its own accord, $|\vec{\Phi}(0)| \approx 0$;
* **BPS energy equipartition ($\lambda = 0$ limit)**: in the BPS limit ($v = 1, g = 1$, infinite-space continuum lower bound $E_{\mathrm{BPS}} = 4\pi \approx 12.5664$), the measured total energy of the finite `D6` spherical cavity is **`E_total = 11.599`**, with kinetic and magnetic energy nearly equal (**`E_kin = 5.996`** vs. **`E_mag = 5.604`**), perfectly realizing the BPS self-dual equation $\mathbf{B}^a = \mathbf{D}\Phi^a$;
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

---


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
  * But once a deterministic radial smoothing weight is imposed on the fixed hard-cut point cloud, 6D Galois anticorrelation keeps `Cos2-A` and `Gauss` globally $< 0.72$, so neither crosses the speed-of-light line, and the stiff wall `Cos2-B.5` even drives the wavefunction renormalization factor $Z_E$ through zero into negative values (producing a spurious negative speed of light $c_{\mathrm{EM}}^2 = -12.61$)!
* **External Table 4B (the stochastic probability-acceptance window ensemble breaks through)**:
  Switching to an unweighted "**stochastic probability-acceptance window**" (side-band width $\delta \in \{0.00, 0.15, 0.30, 0.50\}$, accepting each lattice site with the smooth probability $p(r_\perp)$, ensemble-averaged over 16 seeds × 8 Pisot scales):
  * **Geometric DSI (dimensionless `a1_geom_ens`)**: driven down from the canonical `HardStep` value of **`6.11%`** (`0.0611`) to **`5.23%`** $\to$ **`4.54%`** $\to$ **`1.77%`** (a suppression of **$3.4\times$**);
  * **One-loop spectral DSI (`a1_spec_ens`)**: reduced from **`14.36%`** to **`11.28%`** $\to$ **`10.63%`** $\to$ **`5.91%`** (a suppression of **$2.4\times$**);
  * Throughout, it preserves `max_div < 1e-14` and photon masslessness $M_\gamma \le 6.02\times 10^{-13}$!

*(Note on conventions: the `delta = 0` / `a1_geom_single` column of external Table 4B records the single-seed absolute geometric level `geom_q ≈ 6.0`, whereas only the `delta > 0` `a1_geom_ens` (`0.052 -> 0.045 -> 0.018`) is the dimensionless `ptp/mean`; they represent different conventions and must not be divided by each other.)*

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

All 6 measured rows have relative errors pinned between **`9.5e-9` and `2.3e-6`** (`audit_w3` locks both `R_A = 2.5` rows to `< 1.0e-5`)!

*(Raw row-by-row values: external Table 2B in the repository file `results/w3a_self_consistent_qg/tables.txt` (external Table 2A in the same file is the `B-3` self-consistent gravity); reproduction command: `cargo run --release -p sim-search --example cw3_self_consistent_qg`, or CLI template `experiments/w3_self_consistent_qg.toml`; module source: `crates/sim-search/src/suites/cw3_self_consistent_qg.rs`.)*

### 7.3.3 The Fixed-Coordinate Trap and the Adaptive Black-Hole Area Law (B-4, QG-1B)

There is a physical distinction here that is easy to overlook:
* **Why can't a "fixed coordinate grid" detect a black-hole area law?**: If the spherical cavity is enlarged by a factor $s$ while the underlying mesh vertices stay pinned to their original coordinates without replenishing the Planck-cutoff density, the number of springs cut per unit area does not increase at all! The measured end-to-end entropy ratio of the fixed-coordinate control is only **`fixed_ratio = 0.936718`** (flat to slightly falling, completely failing to reproduce an area law!).
* **Adaptive Planck spacing (external Table 3A of `results/w4c_adaptive_horizon/tables.txt`)**: switching to the **`Diagonal([s, s, s])` contravariant window** of Chapter 3's Layer 1 keeps the Planck-cutoff point density $\rho_{\mathrm{phys}} \equiv 1.000$ automatically as physical space is enlarged by a factor $s \in [1.0, \phi]$, averaged over 4 Halton phasons:
  * Entanglement entropy rises steeply and linearly with area: **`S_adapt: 0.916296 -> 2.733989`** (Pisot endpoint ratio **`2.983741`**);
  * Euclidean-area fit slope **`0.027237`** (only **$1.1\%$** from the frozen benchmark constant $\alpha_{E_8}^{(D_6)} = 0.02694$ of the earlier benchmark [P3B]!), linearity **`R^2 = 0.990768`**, induced Newton constant **`G_N = 9.178708`**, and a Voronoi discrete-area ratio stable at **`S/A_vor = 0.015255–0.017341`**!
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

In `C-2` (`c2_harmonic_rge.rs`) and `v0.7` hard wall 3 (`cw7_dynamic_tower_rge.rs`), a 3D internal-space harmonic tower is sandwiched between two parallel quasicrystal walls (level-$n$ degeneracy $g_n = \frac{(n+1)(n+2)}{2}$, gap $M_n = n M_{\mathrm{KK}}$). Linking this to the dynamic equilibrium stretch ratio $\kappa_R = R_w^*/R_{w0}^*$ and spectral weight ratio $\zeta_Z = Z_{\mathrm{harm}}/Z_{\mathrm{harm},0}$ of the real 3D $D_6$ double-wall cavity of Chapter 5 `v0.7` hard wall 1, we solve simultaneously for the self-consistent fixed point at the earlier benchmark [P4] `PS-3` two-loop baseline ($\alpha_{\mathrm{GUT}}^{-1} = 41.406$):
$$\zeta_Z(\Delta V, \phi_{\mathrm{AB}})\sum_{n=0}^{n_{\max}}\frac{(n+1)(n+2)}{2}\,e^{-n^2 x^2} \;=\; \frac{3\pi}{T_i}\,\alpha_{\mathrm{UV}}^{-1}(\Lambda), \qquad \Lambda \;=\; M_P\sqrt{\frac{2\rho\,T_i}{N_W}\,\alpha_{\mathrm{UV}}(\Lambda)}, \qquad R_{\mathrm{wall}}^* \;=\; \frac{\pi M_P}{M_{\mathrm{KK}}^*}.$$

Here $x \equiv M_{\mathrm{KK}}^*/\Lambda$ is the ratio of the first KK scale to the high-energy cutoff; $T_i = 9$ is the fermion Dynkin-index sum per gauge factor ($\sum T(R)$), and $N_W = 81$ is the total number of Weyl fermions ($3 \times 27 = 81$, following the PS-3 baseline of the earlier benchmark [P4]); $\rho$ is the double-wall cutoff ratio (pure Gaussian 1.000 vs. entanglement cutoff 6.356); $b_{\mathrm{KK}}$ is the contribution of the extra matter tower to the running slope. The corresponding definitions are in `crates/sim-search/src/suites/cw7_dynamic_tower_rge.rs`, with `T_I = 9`, `N_W = 81`, and the header relation `M_KK = x Λ`.

`cw7_dynamic_tower_rge.rs` completes a **160-row full scan** in one run (mode A spectral-renormalization fixed point vs. mode B Regge dynamic wall-distance locking × dual-cutoff scheme $\rho \in \{1.0, 6.356\}$ × $\Delta V \in \{0, \pm 0.8\}$ × $\phi_{\mathrm{AB}} \in \{0, \pi/2, \pi\}$ × matter-tower coefficient $b_{\mathrm{KK}} \in \{-7.333, 0, +1, +4\}$), yielding four key measured results:

1. **Bit-exact recovery of the static limit**: at $(\Delta V = 0, \phi_{\mathrm{AB}} = 0)$ it reduces exactly to the static `B-5` / `C-2` baseline:
   * Pure-Gaussian scheme $\rho = 1.000$: **`R_wall* = 200.121973 l_P`**;
   * Entanglement-cutoff scheme $\rho = 6.356$: **`R_wall* = 79.378490 l_P`**;
   The largest difference from the old module is only **`1.14e-13`**, all 160 rows have fixed-point residuals **`<= 4.07e-14`**, and the parameter-free Pisot angular frequency locks to **`omega_log = 13.057005211`**!
2. **The dynamic phase transition rescues the scheme past the PSI/ILL experimental limit** (PSI/ILL = the ultracold-neutron short-range gravity tests at the Paul Scherrer Institute and the Institut Laue–Langevin):
   * Statically, at $\rho = 6.356, b_{\mathrm{KK}} = 0$, `79.378 l_P` was just below the neutron-scattering PSI/ILL experimental lower bound **`80.9 l_P`** by `1.52 l_P` (failing the experiment);
   * Once the double-wall phase transition $\Delta V = \pm 0.8$ is switched on, the two walls are pushed apart dynamically, naturally lifting the value to `84.09 l_P` (mode A) and `101.1–117.5 l_P` (mode B), **clearing the experimental red line while maintaining zero Landau poles along the entire $b_{\mathrm{KK}}$ line ($\alpha^{-1}(M_{\mathrm{lat}}^{\mathrm{UV}}) \ge \mathbf{25.441}$)**!
3. **The Landau-pole selection**:
   * The pure-Gaussian scheme $\rho = 1.000$ hits a Landau pole at $b_{\mathrm{KK}} = +4$ (**`alpha^-1 = -15.769`**); under the mode B phase transition even $b_{\mathrm{KK}} = +1$ crosses zero (`-16.374` and `-15.991`, with the 5-cell control group (the five-vertex closed manifold of Chapter 4) going deeper still to **`-36.334`**) — this restricts the pure-Gaussian island strictly to the gauge-dominated/conformal regime ($b_{\mathrm{KK}} \le 0$)!
4. **Locking in two legitimate UV survivor islands for Chapter 9 (`v0.8`)**:
   * **Island 1 (pure-Gaussian gauge island, $\rho = 1.0, b_{\mathrm{KK}} \le 0$)**: $\Lambda_{\mathrm{UV}} \approx 8.94 \times 10^{17}\,\mathrm{GeV}$;
   * **Island 2 (entanglement dynamic-phase-transition island, $\rho = 6.356, \Delta V \neq 0, b_{\mathrm{KK}} \in \{0, +1\}$)**: $\Lambda_{\mathrm{UV}} \approx 1.67 \times 10^{18}\,\mathrm{GeV}$ .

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
| **`D6` quasicrystal** | `0.877130` / `0.899311` | **`0.010565`** | `15.079` / `12.421` / `22.158` | Static beats `Z^3` by $6.4\times$ and `Poisson` by $9.4\times$; under dynamics the ratio is strongly amplified because the 120-sample statistical fluctuation $O(0.1)$ far exceeds the static `0.0106`! |
| **`Z^3` cube** | `0.940836` / `0.933862` | `0.067354` | `2.621` / `2.918` / `3.136` | Statically, Kuhn's oblique slicing exposes a $6.7\%$ photon-isotropy violation; dynamically it is likewise amplified by statistical noise |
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

---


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
On the closed spherical-universe 5-cell, with only 5 vertices and 10 free edges ($\partial\Delta^4 \cong S^3,\; \chi = 0$, exact deficit angle per edge $\epsilon_0 = 2\pi - 3\arccos(1/3) \approx 2.5903$), we see a clear example:

1. **Pure Einstein–Hilbert ($\gamma_{R^2} = \lambda_V = 0$)**: as soon as HMC starts, the conformal mode $\bar{\sigma}$ immediately diverges rapidly and monotonically — a direct demonstration of the Euclidean GHP instability.
2. **A key finding: the intuitive trial point $(\gamma = 0.5, \lambda_V = 0.2)$ is actually a 10-dimensional saddle with "1 positive and 9 negative" directions!**
   * Looking along the "1-dimensional uniform conformal expansion/contraction" direction, the action does show a perfect bowl-shaped minimum (equilibrium edge length $\ell^* \approx 9.55$);
   * But once the point is put through the real 10-dimensional HMC, the acceptance rate collapses outright! Computing the full $10\times 10$ finite-difference Hessian immediately reveals the truth: **of the 10 directions, only 1 uniform direction is positive, while the other 9 "pinched-flat, stretched-to-a-point" anisotropic deformation directions all turn negative, with a smallest eigenvalue as low as `lambda_min = -41.4`!**
   * **The beautiful physical scaling law behind it**: differentiating twice with respect to the logarithmic edge lengths, the stabilizing $R^2$ stiffness decays as $\gamma / \ell^*$, while the destabilizing EH stiffness grows as $-\kappa \ell^*$; the ratio that decides the outcome is:
     $$\frac{H^{(R^2)}}{H^{(\mathrm{EH})}} \;\propto\; \frac{\gamma}{\kappa\,(\ell^*)^2}!$$
     Because $\lambda_V = 0.2$ is too small and inflates the universe too far ($\ell^* \approx 9.55$), $R^2$ loses traction at long distances and cannot hold back the spontaneous anisotropic collapse induced by EH!
3. **The stable basin $(\gamma = 1.0, \lambda_V = 10.0, \mu_B = 0.05)$ passes the tests**:
   Once raising $\lambda_V$ brings the equilibrium edge length back ($\ell^* \approx 2.97$), the stiffness ratio immediately jumps by $20\times$, and all 10 eigenvalues spring back to positive values at the bowl bottom! Across temperature scales, the data remain stable:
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
* **Healthy `D6` quasicrystal evolution**: as $\gamma_{R^2}$ decreases, the interior RMS deficit angle climbs smoothly and monotonically (**`eps_rms: 0.078 -> 0.277`**), with no slivers (the worst initial regularity is `0.4120`), and because the uniform $I_h$ structure breaks up the long-range shear weak planes along the Kuhn diagonal faces of the `Z^3` cube, in the strong-fluctuation regime the physical edge-length fluctuations are nearly $2\times$ smaller than for `Z^3`!
* **Seeing through the `Poisson` false-stability trap (Sliver Jamming)**: the `Poisson` random point cloud inherently contains a lethal, extremely flat sliver with an initial regularity of only `0.0210` (hugging the $\det G = 0$ cliff), so HMC hits the wall on the first step and rejects, forcing the step size down to pinhole size; the entire Markov chain is stuck beside the flat point and cannot move — this is not "greater crumpling resistance" but classic **ergodicity-breaking sliver jamming**!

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

---


# Chapter 8 · Continuation: When Time Becomes Real — The Two Routes to 4D Lorentzian Quantum Gravity

Chapter 8 pushed quantum geometry to 3D Euclidean Regge and the 1D WDW bounce; there, time was still imaginary, or reduced to a single collective coordinate. The time of the real universe is Lorentzian. In a symmetry-reduced 4D Lorentzian framework, this chapter follows two complementary routes at once: one uses canonical chords and a Page–Wootters clock, the other handles the oscillatory path integral directly with complex thimbles.

> **This chapter's independent position and learning objectives**: in Chapter 8 (`CH08`) we pushed quantum geometry to static branch superposition (Q4a BMV), the 1D toy-scale bounce (Q4b: the zero-point-energy diagnostic and the WDW quantum bounce (`A-3`)), and the 3D Euclidean dynamical-edge-length ensemble (Q4c: 3D Euclidean Regge $+ R^2$ dynamic HMC (`QG-3A`)). If we stopped there, a natural question would follow: "*When will you really step into **4D dynamical Lorentzian quantum gravity**? Can a complex path integral $e^{+i S_L/\hbar}$ be computed without Wick rotation?*"
>
> This continuation is built around the dual-track design of **`sim-v0.9.2`** (for the version, commit, and tree SHA, see Appendix B §B.6): at the symmetry-reduced Minisuperspace level (4D Bianchi IX / $I_h$ reduction), it builds two complementary 4D Lorentzian quantum gravity engines at once, each solving the equations at its own level of symmetry reduction. After reading this chapter you will have mastered:
> 1. **The key step beyond "semiclassical and Euclidean"**: how to translate "brute-force sampling of $e^{+i S_L}$ in configuration space" into two practical routes that a laptop can execute to machine precision: "symmetry-reduced 4D Lorentzian Mixmaster WDW coupled chords (Path I: `QG-4A`)" and "true Lorentzian Picard–Lefschetz complex thimbles (Path II: `QG-4B`)";
> 2. **Path I (`QG-4A`) tackles four canonical-gravity obstacles**: how to suppress the tensor-product dimension explosion with a 2D Mixmaster $(\beta_+, \beta_\times)$ shear-chord basis, lock the discrete DeWitt symplectic conserved current with Störmer–Verlet (`Q_DW_drift = 1.155e-14`), achieve a strictly positive-definite unitary 4D quantum bounce with the positive-kinetic $D_2$ Page–Wootters clock (`a_bounce = 0.240031`, `norm_drift = 2.220e-15`), and add the hybrid Q3 short-distance vacuum backreaction;
> 3. **"Who can actually pluck the 4D spacetime chords?" The five-scale test**: in double precision, which energy scales respond above the direct-resolution threshold and which can only be reported as linear response? The result sorts the energy scales into tiers; it is not physical observational evidence;
> 4. **Path II (`QG-4B`) computes $e^{+i S_L/\hbar}$ without Wick rotation and passes the all-orders 1-DOF isotropic WDW test (dual-track complementarity)**: how the Picard–Lefschetz complex thimbles turn the violently oscillating path integral into a monotonically decaying curve with constant phase and residuals of only **`4.441e-15–8.882e-15`**, and how the resulting non-perturbative complex amplitude $G_L(q_1; q_0)$, to all orders in $\hbar$, **precisely satisfies its corresponding 1-DOF isotropic 4D Wheeler–DeWitt differential equation (`res_WDW = 2.330e-11–1.716e-9`)**, reproducing the Airy factorization to 8 significant digits across all $q_1$ (distinct from, and not to be confused with, the 4-DOF Mixmaster system of `QG-4A`)!
> 5. **The negative FLT (2017) perturbative audit and the Lean 4 module (`LorentzianChord.lean`)**: why the tests show inverse-Gaussian instability ($w_{\mathrm{damp}} < 0$) in the deep-tunneling creation region ($q_0 < 3.0$) and why the system enters the purely unitary Lorentzian bounce ($w_{\mathrm{damp}} = 0$) only after crossing the classical throat ($q_0 = 3.50 > 3.0$), and how `LorentzianChord.lean` uses 4 purely integer theorems to push the repository to **11 modules / 45 anchors**!

---

## 8B.1 Plain-Language Intuition: Two Complementary Routes and Their Equations

### 8B.1.1 Why Is 4D Lorentzian Quantum Gravity Called a "Century-Old Problem"?

In the 3D Euclidean Regge HMC (`QG-3A`) of Chapter 8, we could easily sample hundreds of free edge lengths with Monte Carlo because the Euclidean weight $e^{-\beta S_E[\sigma]}$ is a **positive real probability distribution** — the lower the action, the higher the probability, so a computer can sample as if rolling a ball toward the valley floor.

But the real universe has a time axis, with Lorentzian signature $(-, +, +, +)$. The weight of the real-time path integral is a pure phase oscillation:
$$\mathcal{Z}_L \;=\; \int \mathcal{D}g\;\exp\!\left(+\frac{i}{\hbar}\,S_L[g]\right).$$
Every geometry configuration has a weight of modulus exactly $1$, yet its phase flips wildly between positive and negative and cancels out (**the Sign Problem**)! Direct large-scale sampling with conventional Monte Carlo suffers from cancellation errors far larger than the signal; and attempting a rotation to imaginary time (Wick rotation) runs into light-cone branch-cut singularities and the lack of a global time axis in dynamically curved 4D geometry.

### 8B.1.2 Two Complementary Routes: Canonical Chords and Complex Thimbles

Rather than running Monte Carlo directly in configuration space, `sim-v0.9.2` adopts a two-pronged **dual-track strategy**: within the same symmetry-reduced 4D Lorentzian framework, it builds **two independent engines with completely different mathematical principles and zero shared code**; they complement each other rather than solving the same equation directly: Path I solves the 4-DOF (anisotropic Mixmaster) canonical WDW equation, while Path II solves the 1-DOF (isotropic) complex-thimble integral.

* **Path I (`QG-4A`, the canonical-operator chord route)**:
  * **Core picture**: view the 4D curved universe as a quantum chord sounded by a "uniform volume-scaling fundamental ($\alpha = \ln a$, which naturally carries **negative kinetic energy** in the DeWitt superspace of general relativity)" together with "anisotropic deformation shear overtones ($(\beta_+, \beta_\times)$, which carry **positive kinetic energy**)".
  * **Why does it avoid the Sign Problem?** Because we solve for eigenstates and exact evolution directly in the low-dimensional symmetry-reduced chord basis, without any oscillatory random sampling!
* **Path II (`QG-4B`, the true Lorentzian path-integral route, zero Wick rotation!)**:
  * **Core picture**: confront the oscillatory integral $G_L(q_1; q_0) = \int_{0^+}^{\infty} \frac{\mathrm{d}N}{\sqrt{N}} e^{+i S_0(N)/\hbar}$ head-on! Using **Picard–Lefschetz theory** from complex analysis, deform the wildly oscillating real-axis contour smoothly onto the "constant-phase steepest-descent ridge (thimble)" in the complex lapse plane $N \in \mathbb{C}$ — along this ridge the phase stays locked forever (zero oscillation!), while the amplitude decays instantly to zero like a pure Gaussian bell curve!
* **Complementary, not the same equation**: Path I (`QG-4A`) is a canonical WDW coupled-chord system with 3+1 degrees of freedom (anisotropic Bianchi IX: $\alpha, \beta_+, \beta_\times$ plus a $D_2$ clock); Path II (`QG-4B`) is the complex-thimble path integral of the 1-degree-of-freedom isotropic Halliwell–de Sitter model. The `res_WDW <= 1.716e-9` of Table 8B-4 verifies that **this 1-DOF complex-thimble integral, to all orders in $\hbar$, precisely satisfies its corresponding 1-DOF isotropic 4D WDW differential equation**; it does not substitute the 1-DOF thimble directly into the 4-DOF Mixmaster equations of `QG-4A`. The two share the same symmetry-reduced framework and complement each other.

### 8B.1.3 Upgrading the Book's "Third Ruler (the Quantum Gravity Ruler)" to the Full Five-Criterion Version

(The complete definition of the three rulers is in the opening reading map: the first ruler = the spatial scale of photons/fermions, the second ruler = the matter and topology scale, the third ruler = quantum gravity; this section upgrades the third ruler.)

With `sim-v0.9.2` added, the `e8-simulator` "third ruler" for testing quantum gravity formally upgrades from its original 4 criteria to the complete **5-criterion, fully equipped version**:

**Table 8B-1: Five-criterion quantum gravity check**

| Third-ruler quantum gravity criterion | Ladder and experiment number | Core mathematical criterion | Measured lock-in benchmark of this project |
| :---: | :--- | :--- | :--- |
| **Criterion 1: entanglement area law** | Q3 (Gaussian-vacuum entanglement and the area law (`QG-1A`), the adaptive-Planck-spacing black-hole area law (`B-4`)) | $\frac{1}{4 G_N^{\mathrm{ind}}} = \frac{\partial S_{\mathrm{EE}}[K]}{\partial A_{\mathrm{adapt}}}$ | Adaptive Planck spacing matches the frozen benchmark constant to within `1.1%` (`0.027237`) |
| **Criterion 2: modular first law** | Q3 (bidirectional varying-coefficient gravity and the modular first law (`B-3`), external Table 2B) | $\delta S_{\mathrm{EE}}(A) = \delta\langle \hat{K}_{\mathrm{mod}}\rangle$ | Relative errors across all 6 rows: `9.5e-9–2.3e-6` |
| **Criterion 3: branch superposition and 1D bounce** | Q4a / Q2 / Q4b (BMV gravity-induced quantum entanglement (`QG-2A`), 5V spin-2 graviton and same-mesh speed-of-light lock (`A-2`), `A-3`) | $\mathcal{C}_{\mathrm{QG}} = 1$ vs. $\mathcal{C}_{\mathrm{SC}} \equiv 0$; $5V$ graviton; 1D WDW bounce | Maximal Bell-state entanglement; $45^\circ$ helicity; `R_bounce = 1.646624 > a_p` |
| **Criterion 4: 3D Euclidean dynamical geometry ensemble** | L3 + Q4c (`QG-3A`) | 3D Regge $+ R^2$ HMC, $\mathcal{I}_{\mathrm{SD}} \equiv 1$, $3 V_{\mathrm{deep}}$ zero modes | `sd_eq = 0.9397..1.0190`; `D6` beats `Z^3` on crumpling resistance by nearly $2\times$ |
| **Criterion 5 (new in this chapter): 4D Lorentzian dual-track complementarity (4-DOF canonical chords and 1-DOF isotropic complex thimbles each satisfy their corresponding WDW equation, `res_WDW <= 1.716e-9`)** | **Q4b+ $\times$ Q4d (`QG-4A`, `QG-4B`)**<br>*(symmetry-reduced Minisuperspace)* | **4D WDW coupled chords (symplectic current + Page–Wootters + hybrid Q3; 4-DOF) and zero-Wick-rotation complex thimbles (1-DOF isotropic) each satisfy their corresponding WDW equation** plus the **FLT audit** | **`Q_DW_drift = 1.155e-14`**, **`norm_drift = 2.220e-15`**, **`res_WDW = 2.330e-11–1.716e-9`**, and the FLT audit exposes the instability honestly! |

### 8B.1.4 Two Plain-Language Anchors: The Saddle Point and the Inverse Gaussian

Before reading on, keep two terms in mind.

A **saddle point** is like a mountain pass: the terrain rises along one direction and falls along another, yet the slope vanishes at the pass itself. In a complex path integral, the contour can be deformed onto the steepest-descent direction through the saddle point (the "thimble"); along that line the violent phase oscillation stops and only smooth decay of the amplitude remains.

An **inverse Gaussian** is another name for the failure of perturbative stability: if the amplitude of a tensor perturbation mode grows with the perturbation instead of decaying ($w_{\mathrm{damp}}<0$), then perturbations farther from the smooth background are more likely to appear, with tails heavier than a Gaussian. Perturbation theory can then no longer predict that "the smooth universe is most likely"; one must check whether large-amplitude modes really run away or whether we have misunderstood the contour.

The chapter proceeds as follows:

* **Path I (canonical chords)**: project the 4D Lorentzian WDW equation onto a 2D anisotropic shear-chord basis, then handle time with the symplectic DeWitt current and a Page–Wootters clock.
* **Path II (complex thimbles)**: evaluate the oscillatory path integral directly, deform the contour onto the steepest-descent lines through the complex saddle points, and check the result against the 1-DOF isotropic WDW equation.
* **Negative audit**: use the same Path II to test FLT perturbative stability in the deep-tunneling region, and see whether a finite $D_6$ core can rescue it.
* **Finally**: collect the code, the Lean module, and the open boundaries into reference tables.

---

## 8B.2 Path I (`QG-4A`): 4D Lorentzian Mixmaster WDW Coupled Chords and Defusing the Two-Clock Problem

> **Speed-read guide**: if you mainly care about running the code and the numerical verdicts, you can skim the WDW reduction derivation in this section; go directly to the five-scale chord-plucking test in §8B.2.3 and the boundaries in §8B.6.


When designing `cw10_lorentzian_wdw_chord.rs`, we deliberately avoided four common traps in canonical quantum gravity: **exponential dimension explosion**, **negative Klein–Gordon probability current**, **mixing two clocks**, and **truncating short-distance modes in violation of the Heisenberg uncertainty principle**.

### 8B.2.1 The Exact Flat $(-, +, +)$ Misner Supermetric and the 2D Shear-Chord Basis

Let us first make the picture plain: Bianchi IX can be pictured as a 3D balloon that can be squashed into a rugby ball along three directions while staying a closed sphere — $\alpha$ controls the balloon's overall volume, $(\beta_+, \beta_\times)$ controls how flat it is squashed, and $(\beta_+, \beta_\times)=(0,0)$ is a perfect sphere.

Consider a 4D closed-universe Bianchi IX (spatial topology a deformable 3-sphere $S^3$, the famous Mixmaster universe of general relativity), in the standard Misner logarithmic coordinates $(\alpha, \beta_+, \beta_\times)$:
* $\alpha = \ln a$ controls the overall volume scaling of the universe;
* $(\beta_+, \beta_\times)$ controls the volume-preserving anisotropic stretches of the three principal axes ($\beta_1 = \beta_+ + \sqrt{3}\beta_\times,\; \beta_2 = \beta_+ - \sqrt{3}\beta_\times,\; \beta_3 = -2\beta_+$, satisfying $\beta_1 + \beta_2 + \beta_3 \equiv 0$ exactly).

In the harmonic gauge $N = e^{3\alpha}\tilde{N}$, the kinetic operator becomes an **exactly flat 3D Lorentzian supermetric $(-, +, +)$**, completely avoiding complicated factor-ordering ambiguities; the spatial anisotropic curvature potential $V_{\mathrm{BIX}}$ is:
$$V_{\mathrm{BIX}}(\beta_+, \beta_\times) \;=\; \sum_{i=1}^{3}\!\left(e^{4\beta_i} - 2 e^{-2\beta_i}\right) + 3 \;\ge\; 0.$$
It attains its unique minimum $0$ at the spherically symmetric origin $(\beta_+, \beta_\times) = (0, 0)$ and beyond it three exponentially steep triangular potential walls rise outward (along the axisymmetric slice $\beta_\times = 0$ it factors exactly as $(u - 1)^2(u^2 + 2u + 3) \ge 0$, where $u = e^{-2\beta_+}$, machine-locked by `LorentzianChord.lean::bianchi_ix_taub_potential_nonneg`!).

To avoid the high-dimensional tensor-product explosion, we first solve on a 2D grid $[-1.6, +1.6]^2$ ($15 \times 15 = 225$ Dirichlet grid points, $h = 0.2$) for the lowest $M \in \{1, 2, 4, 8\}$ positive-definite chord eigenstates $\{\phi_m\}$ of the reference shear operator $\hat{H}_\beta^{\mathrm{ref}} = -\hbar^2\nabla_\beta^2 + \frac{2}{3} V_{\mathrm{BIX}}$ ($\hbar = 1$), and pre-project the kinetic and potential matrix elements $(T_{mn}, W_{mn})$, so that the shear-chord operator at any scale $\alpha$ becomes a remarkably compact $M \times M$ positive-definite matrix:
$$\big[H_\beta(\alpha)\big]_{mn} \;=\; T_{mn} + \frac{2}{3}\,e^{4\alpha}\,W_{mn} \;\succ\; 0.$$

**Table 8B-2: Chord spectrum, square-grid discretization, and measured symplectic DeWitt conserved current**

| Test item | Chord count $M$ | $E_0$ | $E_1$ / $E_2$ | Smallest shear eigenvalue $\lambda_{\min}(H_\beta)$ | Probe relative error `probe_rel` | Spectral residual `spectrum_res` | DeWitt current mean / maximum drift |
| :--- | :---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2D shear-chord spectrum | `1` | `13.655673` | — | `9.259531` | `6.883e-2` | `5.208e-12` | — |
| 2D shear-chord spectrum | `2` | `13.655673` | `27.006838` / — | `9.259325` | `6.882e-2` | `5.208e-12` | — |
| 2D shear-chord spectrum | `4` | `13.655673` | `27.006838` / `27.348457` | `8.858529` | `4.756e-2` | `5.208e-12` | — |
| 2D shear-chord spectrum | `8` | `13.655673` | `27.006838` / `27.348457` | `8.829927` | `4.631e-2` | `5.208e-12` | — |
| **Symplectic DeWitt propagation** | `4` (`N_alpha=200`) | — | — | — | — | — | **`1.000000` / `1.155e-14`** |

* **Grid-resolution note**: in the continuum, $V_{\mathrm{BIX}}$ has exact $D_3$ threefold triangular symmetry, so $(E_1, E_2)$ should be strictly doubly degenerate; the 2D square difference grid, however, retains only the $\beta_\times$ mirror symmetry, so at $h = 0.2$ a tiny splitting `E2 - E1 = 0.341620` ($1.265\%$) appears . As we refine the spacing through $h = 0.20 \to 0.1455 \to 0.10$, the splitting drops sharply with exact second-order convergence $O(h^2)$: `0.34162 -> 0.15378 -> 0.07060` . This is a discretization-induced splitting, not a breaking of the physical degeneracy.

### 8B.2.2 Two Tracks Resolve the "Time and Negative-Probability Problem": Symplectic DeWitt Current vs. Page–Wootters $D_2$ Clock

> **In plain words first**: the positive-frequency subspace ($\theta_n>0$) keeps only the "forward-evolving" modes, preventing negative-frequency modes from contaminating the probability; the lapse function $N$ is the integration parameter measuring "how far the cosmic clock has advanced". The two solvers below use these two concepts to handle time and negative probability, respectively.


One more picture of the clock: general relativity has no external watch (the total energy constraint is zero), so we choose a monotonically advancing matter field $\chi$ as a "built-in cosmic watch" and track how the balloon's size evolves with the watch reading — that is the Page–Wootters clock.

Including the closed-universe curvature $k = 1$, the cosmological constant $\Lambda_0 = 0.05$, the $D_6$ Planck UV bounce wall $c_{\mathrm{uv}} = 0.5$, the hybrid Q3 short-distance backreaction proxy potential $\Delta V_{\mathrm{Q3}}(\alpha)$, and a positive-kinetic $D_2$ massless matter clock $\chi$ (kinetic term $+\hat{P}_\chi^2$), the 4D Lorentzian Wheeler–DeWitt constraint equation becomes:
$$\hat{\Theta}\,\Psi(\alpha) \;\equiv\; \Big[-\hbar^2\frac{\partial^2}{\partial \alpha^2} \;-\; H_\beta(\alpha) \;+\; V_{\mathrm{Sch}}(\alpha)\Big]\Psi(\alpha) \;=\; \hat{P}_\chi^2\,\Psi(\alpha),$$
$$V_{\mathrm{Sch}}(\alpha) \;=\; 2 c_{\mathrm{uv}}\,e^{-2\alpha} + 2 k\,e^{4\alpha} - 2\Lambda_{\mathrm{eff}}\,e^{6\alpha} + \kappa_{\mathrm{Q3}}\,\alpha_{E_8}^{(D_6)}\,e^{2\alpha}.$$
The last term $+\kappa_{\mathrm{Q3}}\alpha_{E_8}^{(D_6)}e^{2\alpha}$ is the **hybrid Q3 repulsive short-distance backreaction proxy potential (a Casimir / negative-radiation $a^{-4}$ scaling proxy)**, not a uniform vacuum-energy-density term of the $-e^{6\alpha}$ kind; it is a model approximation within Hybrid Quantization.

Why can't the second-order hyperbolic equation be cast directly as single-particle Schrödinger evolution? We set up **two complementary solvers**:

1. **Solver 1A (exact symplectic DeWitt propagation along the intrinsic scale $\alpha$)**:
   With $P_\chi = 1.0$ fixed, the equation reduces to the coupled multi-chord Klein–Gordon equation $\Psi''(\alpha) + \Omega^2(\alpha)\Psi(\alpha) = 0$. A second-order Störmer–Verlet symplectic recursion propagates 200 steps ($\alpha \in [-1, 1]$) while precisely monitoring the discrete DeWitt Wronskian conserved current:
   $$Q_{\mathrm{DW}}(n) \;=\; \frac{1}{\Delta\alpha}\sum_{m=0}^{M-1}\Big(\mathrm{Re}(\Psi_{n,m})\,\mathrm{Im}(\Psi_{n+1,m}) - \mathrm{Im}(\Psi_{n,m})\,\mathrm{Re}(\Psi_{n+1,m})\Big).$$
   Its exact algebraic invariance is locked by `LorentzianChord.lean::dewitt_symplectic_wronskian_conservation`, and the measured drift over the full run is only **`1.155e-14`**!
2. **Solver 1B (a strictly positive-definite unitary 4D quantum bounce using the positive-kinetic $D_2$ clock $\chi$)**:
   On $\alpha \in [-2.5, +1.2]$ ($N_\alpha = 64,\; M = 4 \implies 256\times 256$ real symmetric matrix $\hat{\Theta}$), we diagonalize and project onto the physical positive-frequency subspace $\mathcal{H}_{\mathrm{phys}} = \mathrm{span}\{\,|n\rangle: \theta_n > 0\,\}$ (**`233`** physical positive-frequency modes in total, smallest positive eigenvalue `theta_min+ = 2.608241`), define the strictly positive-definite Hermitian clock Hamiltonian $\hat{H}_{\mathrm{PW}} \equiv \sqrt{\hat{\Theta}_+}$, and perform exact spectral unitary evolution $\Psi(\chi) = \sum c_n e^{-i\sqrt{\theta_n}\chi}|n\rangle$!
   * A 2D Newton method calibrates the positive-frequency-projected initial squeezed Gaussian wave packet to $\langle\alpha\rangle_0 = 0.20$ with a rapidly inward-directed momentum $\langle P_\alpha\rangle_0 = -6.0$ (the initial state has $96.92\%$ in the $m = 0$ ground-state shear chord, `pos_frac = 67.07%`);
   * **Measured 4D quantum bounce and shear-chord excitation (baseline row of Table 8B-3)**:
     * The rapidly inward-contracting 4D universe brakes and bounces cleanly before the Planck UV wall: **`min_alpha = -1.426989`** $\implies$ **`a_bounce = 0.240031`** (far from the $a = 0$ singularity!);
     * At the instant of impact, the Mixmaster anisotropic shear chords are violently excited, and the energy expectation value surges from its initial value **`Hbeta_0 = 30.559218`** to a post-bounce peak of **`Hbeta_post_max = 73.690349`** (post-bounce mean **`32.279051`**);
     * The positive-definite $L^2$ norm drift over the whole run is only **`2.220e-15`**, and the time-reversal error when reversing the $D_2$ clock $\chi: 8 \to 0$ is only **`2.137e-15`**!

### 8B.2.3 The Hybrid Q3 Repulsive Short-Distance Backreaction Proxy Potential (a Casimir / Negative-Radiation $a^{-4}$ Scaling Proxy) and the "Five-Scale Chord-Plucking Test" (a Full Reading of Table 8B-3)

To close the loophole that "truncating inhomogeneous short-distance gravitational-wave modes violates the Heisenberg uncertainty principle" (Hybrid Quantization), we turn on the hybrid Q3 repulsive short-distance backreaction proxy potential (a Casimir / negative-radiation $a^{-4}$ scaling proxy) normalized to the `B-4` adaptive-Planck density ($\kappa_{\mathrm{Q3}} = 1.0,\; \alpha_{E_8}^{(D_6)} = 0.02694$), and then inject the five real energy scales of this project successively on top of the Planck baseline $\Lambda_0 = 0.05$ via $\Lambda_{\mathrm{eff}}(E) = \Lambda_0 + (E / M_{\mathrm{Pl,red}})^4$, objectively reporting "which energy scales respond above the direct-resolution threshold of double precision `f64`, and which can only be reported as linear response":

**Table 8B-3: Five-scale chord-plucking test**

| Test scenario (Table 8B-3, full resolution $N_\alpha=64, M=4$) | Energy scale $E\;[\mathrm{GeV}]$ | Dimensionless push $(E/M_{\mathrm{Pl,red}})^4$ | Bounce scale $a_{\mathrm{bounce}}$ | Accumulated chord phase shift $\Delta\Phi_{\mathrm{chord}}$ | Physical reading |
| :--- | ---: | ---: | ---: | ---: | :--- |
| **`Q3 off baseline`** (baseline) | — | `0` | **`0.240031`** | `0` | Baseline accumulated phase `phi_chord = 217.5647` |
| **`Q3 on (kappa_Q3 = 1)`** (hybrid Q3) | Planck short distance | $\alpha_{E_8}^{(D_6)} = 0.02694$ | **`0.239497`** | **`+7.901790e-2`** | This proxy potential pushes the wave packet slightly deeper; the bounce survives robustly! |
| **`EW` (electroweak Higgs)** | `2.4622e2` | `1.044881e-64` | `0.240031` | `-2.363432e-62` | Below `f64` resolution (precisely reported as linear response) |
| **`TeV` (Route A light singlet)** | `1.0000e3` | `2.842978e-62` | `0.240031` | `-6.430576e-60` | Dedicated to electroweak ignition; leaves Planck-scale spacetime completely undisturbed |
| **`PS-3` (three-in-one superheavy bridge)** | `1.1100e11` | `4.315842e-30` | `0.240031` | `-9.762067e-28` | Takes the baton after inflationary cooling for grand unification, the seesaw, and the vacuum |
| **`R^2 inflation` (inflationary scale)** | `3.0000e13` | `2.302813e-20` | `0.240031` | `-5.208766e-18` | The primary driver of classical inflation (still below the instant of the Planck bounce) |
| **`M_KK` (double-wall resonator-cavity scale)** | **`1.9166e17`** | **`3.836185e-5`** | **`0.240067`** | **`-8.673797e-3`** | **Response above the `f64` direct-resolution threshold (linear-response report)** |

**Two objective observations from this table**:
* The only energy scale whose response exceeds the double-precision direct-resolution threshold is **`M_KK = 1.9166e17 GeV`**, which coincides exactly with the unwarped double-wall scale of UV island 1 on Route A in v0.7 / v0.8; this is a numerical tiering of responses, not physical observational evidence.
* Lower energy scales (PS-3 and TeV) respond below the direct-resolution threshold; overall, this describes how responses are tiered across energy scales and cannot be taken as a "proof that the effective field theory decouples": the $10^{17}\text{--}10^{18}\,\mathrm{GeV}$ double wall and Q3 vacuum give birth to the smooth 4D Lorentzian spacetime stage $\to$ the $1.11\times 10^{11}\,\mathrm{GeV}$ three-in-one PS-3 bridges grand unification and neutrinos $\to$ $1000 \to 125\,\mathrm{GeV}$ lights up the Higgs Mexican hat.

---

## 8B.3 Path II (`QG-4B`): Zero Wick Rotation! Picard–Lefschetz Complex Thimbles and the All-Orders 1-DOF Isotropic WDW Test (Dual-Track Complementarity)

Now set the canonical operator aside and enter the completely independent second channel — `crates/sim-search/src/suites/cw10_lefschetz_thimble.rs`: **confront the true Lorentzian oscillatory path integral $e^{+i S_0(N)/\hbar}$ directly, without a single step of Wick rotation!**

### 8B.3.1 Halliwell's Exact 4D Lorentzian Path Integral and the Complex Saddle-Point Phase Diagram

> **First, $N$ in plain words**: $N$ is the lapse, marking how far the integral has moved along "cosmic time"; $N>0$ is the Lorentzian clock, and going into the complex plane gives the thimble contour. After Gaussian integration the whole path integral collapses to the one-dimensional $\int \mathrm{d}N/\sqrt{N}\,e^{h(N)}$; the problem then becomes one of complex saddle points.


In the squared-scale variable $q(t) = a(t)^2$ and the reparametrized lapse function, with the metric $\mathrm{d}s^2 = -\frac{N^2}{q}\mathrm{d}t^2 + q\,\mathrm{d}\Omega_3^2$, the 4D closed-universe Einstein–Hilbert action turns out to be an **exact quadratic form** in the internal trajectory $q(t)$; after Gaussian integration, what remains is a 1D Lorentzian lapse integral with no perturbative approximation at all (Halliwell 1988; Feldbrugge–Lehners–Turok 2017):
$$G_L(q_1; q_0) \;=\; \int_{0^+}^{\infty} \frac{\mathrm{d}N}{\sqrt{N}}\,\exp\!\big(h(N)\big), \qquad h(N) \;\equiv\; \frac{i}{\hbar}\,S_0(N),$$
$$S_0(N) \;=\; \frac{\Lambda^2}{36}\,N^3 + \big(3k - \Lambda\bar{q}\big)\,N - \frac{3(\Delta q)^2}{4 N}, \qquad \bar{q} = \frac{q_0 + q_1}{2},\quad \Delta q = q_1 - q_0.$$
With the dimensionless benchmark $k = 1.0,\; \Lambda = 1.0,\; \hbar = 1.0$, the classical de Sitter throat lies exactly at **`Q_NECK = 3.0`** ($3k/\Lambda$). The discriminant of the saddle-point equation $S_0'(N) = 0$ factors exactly as $\Delta_{\mathrm{disc}} = \frac{144}{\Lambda^4}(3k - \Lambda q_0)(3k - \Lambda q_1)$ (machine-locked by `LorentzianChord.lean::halliwell_saddle_quartic_factorization`!):
1. **Quantum tunneling creation region ($0 \le q_0 < 3.0 < q_1$)**:
   The four saddle points sit in the four quadrants of the complex plane. Since the real integration contour starts on the positive real axis $N \in (0^+, \infty)$ (where $\mathrm{Re}(h) \equiv 0$), only the upper-half-plane **Vilenkin saddle** $N_1 = \frac{3}{\Lambda}\big(\sqrt{\frac{\Lambda q_1}{3} - k} + i\sqrt{k - \frac{\Lambda q_0}{3}}\big)$ satisfies $\mathrm{Re}(h(N_1)) = -\frac{6}{\hbar\Lambda}(k - \frac{\Lambda q_0}{3})^{3/2} < 0$, and its upward thimble intersects the real axis exactly once ($n_1 = 1$); the lower-half-plane Hartle–Hawking saddle $N_2 = \overline{N_1}$ has $\mathrm{Re}(h(N_2)) > 0$, and its upward thimble always climbs higher and never returns to intersect the real axis ($n_2 \equiv 0$)!
2. **Classically allowed bounce region ($3.0 < q_0 < q_1$)**:
   Two purely real positive saddle points $N_\pm = \frac{3}{\Lambda}\big(\sqrt{\frac{\Lambda q_1}{3} - k} \pm \sqrt{\frac{\Lambda q_0}{3} - k}\big) > 0$ appear (direct expansion and bounce through the throat), and both thimbles contribute to the real-axis integral!

### 8B.3.2 Unit-Arc-Length Steepest-Descent Flow + Newton Level-Set Projection + Richardson Extrapolation

The core property of Picard–Lefschetz theory is a direct corollary of the Cauchy–Riemann equations: along the steepest-descent flow in the complex plane
$$\frac{\mathrm{d}N}{\mathrm{d}s} \;=\; -\frac{\overline{h'(N)}}{|h'(N)|},$$
the real part of the integrand $\mathrm{Re}(h)$ falls strictly and monotonically ($-|h'|$), while **the imaginary part, the phase $\mathrm{Im}(h)$, stays exactly constant** (machine-locked by `LorentzianChord.lean::lefschetz_thimble_phase_invariance`!).

In practice, plain RK4 with step size $\Delta s = 0.015$ leaves a faint numerical phase drift and trapezoidal truncation error of $\sim 10^{-7}$. In `cw10_lefschetz_thimble.rs` we layer two exceptionally elegant numerical refinements:
1. **Newton level-set projection (`project_level_set`)**: after each RK4 step, perform up to 4 Newton corrections along the orthogonal direction $\delta = i\overline{h'(N)}\,\frac{r}{|h'(N)|^2}$, pressing the phase drift of the entire thimble from $10^{-7}$ down to **`4.441e-15–8.882e-15`** (the IEEE-754 double-precision floor!);
2. **Richardson extrapolation**: apply fourth-order extrapolation $\frac{4 G_{\mathrm{fine}} - G_{\mathrm{coarse}}}{3}$ to the complex composite trapezoidal integrals at step sizes $\Delta s$ and $\Delta s / 2$, completely annihilating the truncation error!

### 8B.3.3 The All-Orders Complex-Thimble Test (Table 8B-4): Satisfying Its Corresponding 1-DOF Isotropic 4D WDW Equation

Substitute the non-perturbative amplitude $G_L(q_1; q_0)$ computed along the complex thimble in Path II directly into its corresponding **1-DOF isotropic** 4D Wheeler–DeWitt differential equation (separate from the 4-DOF Mixmaster system of `QG-4A`; evaluated with a 5-point central difference $\delta q = 10^{-3}$):
$$\mathrm{res}_{\mathrm{WDW}}(q_1) \;\equiv\; \frac{\left|\left(\frac{\hbar^2}{3}\frac{\partial^2}{\partial q_1^2} + \Lambda q_1 - 3k\right) G_L(q_1; q_0)\right|}{|\Lambda q_1 - 3k|\,|G_L(q_1; q_0)|}.$$

**Table 8B-4: The 1-DOF isotropic WDW test of the complex thimble**

| $q_0$ | $q_1$ | $\mathrm{Re}\,G_L$ | $\mathrm{Im}\,G_L$ | $\lvert G_L\rvert$ | Thimble phase residual `phase_residual` | **1-DOF 4D WDW residual `res_WDW`** | Monotonic decay / saddle count |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| `0.0000` | `4.0000` | `1.459867956e-3` | `-2.903421521e-3` | `3.249780143e-3` | `4.885e-15` | **`6.493e-10`** | `true` / `1` |
| `0.5000` | `4.0000` | `6.401172448e-3` | `-1.273081018e-2` | `1.424951005e-2` | `4.885e-15` | **`1.716e-9`** | `true` / `1` |
| `0.0000` | `5.0000` | `-2.754173570e-3` | `2.873555465e-4` | `2.769123555e-3` | `6.661e-15` | **`6.171e-10`** | `true` / `1` |
| `0.5000` | `5.0000` | `-1.207639355e-2` | `1.259985466e-3` | `1.214194566e-2` | `5.329e-15` | **`2.330e-11`** | `true` / `1` |
| `0.0000` | `6.0000` | `2.399128046e-3` | `7.279839460e-4` | `2.507144991e-3` | `6.217e-15` | **`5.112e-10`** | `true` / `1` |
| `0.5000` | `6.0000` | `1.051960369e-2` | `3.192035798e-3` | `1.099323221e-2` | `4.441e-15` | **`8.855e-10`** | `true` / `1` |
| `0.0000` | `8.0000` | `2.083066147e-3` | `-7.326669178e-4` | `2.208158823e-3` | `7.105e-15` | **`2.402e-10`** | `true` / `1` |
| `0.5000` | `8.0000` | `9.133747728e-3` | `-3.212569512e-3` | `9.682249244e-3` | `8.882e-15` | **`5.560e-10`** | `true` / `1` |

* **1-DOF all-orders agreement**: all 8 rows satisfy `res_WDW <= 1.716e-9` (nearly two orders of magnitude stricter than the specification threshold `< 1e-7`!);
* **Airy factorization exact to 8 significant digits**: taking the ratio $|G_L(q_1; 0.5)| / |G_L(q_1; 0.0)|$ for each $q_1 \in \{4, 5, 6, 8\}$, all four ratios lock exactly to **`4.3847612`** (completely independent of $q_1$ to all 8 significant digits, with complex phases locked in sync!), and in the classical region `q0 = 3.5, q1 = 6.0` the absolute normalization via the two real saddle points is verified as well!

---

## 8B.4 Negative Audit: FLT (2017) Perturbative Instability and the $D_6$-Core Trans-Throat Transition

In contemporary quantum cosmology, Feldbrugge–Lehners–Turok (2017, *PRL*) made an important observation: in the true Lorentzian path integral, although the background wavefunction appears to converge for tunneling creation of a universe from nothing ($q_0 \to 0$), once a tensor perturbation mode $\beta_\ell$ is added, the imaginary part of the Vilenkin saddle $\mathrm{Im}(N_1) > 0$ turns the perturbation wavefunction into an **inverse Gaussian divergence** ($w_{\mathrm{damp}} < 0$: large-amplitude distortions become more probable than a smooth universe!).

A tempting question follows: "**If we replace it with the finite Planck minimum-area core $q_0 = a_p^2 > 0$ of our $D_6$ quasicrystal, can we directly cure the FLT perturbative instability?**"

In `cw10_lefschetz_thimble.rs`, for three representative tensor channels ($\ell = 0$ uniform shear, $\ell = 2$ corresponding to the $I_h$ quadrupole $H_g$ mode, $\ell = 6$ corresponding to the leading nontrivial $I_h$ harmonic), we solve the perturbation boundary-value problem with an 8000-step complex RK4 shooting method, scanning the initial area $q_0$ from `0.05` across the classical throat `q_neck = 3.0` to `3.50` (with $q_1 = 6.0$ fixed):

**Table 8B-5: FLT deep-tunneling perturbative audit**

| Initial area $q_0$ | Saddle $N_s = \mathrm{Re} + i\,\mathrm{Im}$ | $\ell = 0$ damping $w_{\mathrm{damp}}$ | $\ell = 2$ ($H_g$) damping $w_{\mathrm{damp}}$ | $\ell = 6$ ($I_h$) damping $w_{\mathrm{damp}}$ | Physical region and reading |
| ---: | :---: | ---: | ---: | ---: | :--- |
| `0.0500` | `3.000 + 2.975i` | `-2.499912e-2` | `-6.999707e0` | **`-1.929654e1`** | **Tunneling region**: strong inverse-Gaussian instability (FLT holds!) |
| `0.2500` | `3.000 + 2.872i` | `-1.248818e-1` | `-7.040338e0` | `-1.934422e1` | **Tunneling region**: a finite core still cannot eliminate the instability |
| `1.0000` | `3.000 + 2.449i` | `-4.898979e-1` | `-7.317133e0` | `-1.954187e1` | **Tunneling region**: high-$\ell$ modes grow increasingly unstable |
| `2.5000` | `3.000 + 1.225i` | `-8.748178e-1` | `-6.150772e0` | `-1.978016e1` | **Approaching the throat**: the instability remains significant |
| `2.9500` | `3.000 + 0.387i` | `-3.746000e-1` | `-2.236575e0` | `-1.142488e1` | **Throat edge**: weakens rapidly as $\mathrm{Im}(N_s) \to 0$ |
| **`3.5000`** | **`4.225 + 0.000i`** | **`0.000000e0`** | **`0.000000e0`** | **`0.000000e0`** | **Real Lorentzian bounce region**: the inverse-Gaussian divergence vanishes instantly, turning into purely unitary oscillation! |

* **Negative conclusion**: the measurements prove clearly that as long as the initial area $q_0$ still lies in the deep-tunneling region inside the classical throat ($q_0 < 3.0$), merely replacing it with a nonzero finite core $q_0 > 0$ **cannot** eliminate the FLT perturbative divergence of the pure Einstein–Hilbert action! Only when the bounce occurs in the **real Lorentzian allowed region** ($q_0 > q_{\mathrm{neck}}$, just as Path I `QG-4A` bounces in real time within Page–Wootters evolution!), or when full higher-curvature $R^2$ complex-saddle perturbations are introduced in the future, can the system completely avoid the inverse-Gaussian catastrophe.
* **Transparent numerical note**: the shooting ODE of Table 8B-5 uses a linearly interpolated background proxy $q_c(t) = q_0 + (q_1 - q_0) t$ (exact for $\Lambda \to 0$, and for $\ell = 0$ it matches the analytic expression $S_\beta = q_0 q_1 / (2 N_s)$ to `< 1e-7`); under the full quadratic de Sitter saddle trajectory, the core physical verdicts — $w_{\mathrm{damp}} < 0$ in the deep-tunneling region and $w_{\mathrm{damp}} = 0$ across the throat — remain completely unchanged.

---

## 8B.5 Rust Code Map, the Lean 4 Module `LorentzianChord.lean`, and One-Click Reproduction Commands

### 1. Code and Playground Template Reference Table (Zero Lines Changed in Zone A Throughout!)

**Table 8B-6: This chapter's Rust modules and reproduction commands**

| File path | Line count | Route and responsibility | One-click reproduction command |
| :--- | ---: | :--- | :--- |
| `crates/sim-search/src/suites/cw10_lorentzian_wdw_chord.rs` | `744` | Path I (`QG-4A`): 2D Mixmaster chords, symplectic DeWitt current, Page–Wootters quantum bounce, hybrid Q3, and five-scale chord plucking | `sim-cli run --spec experiments/w10_lorentzian_wdw_chord.toml --out-dir /tmp/qg4a` |
| `crates/sim-search/src/suites/cw10_lefschetz_thimble.rs` | `600` | Path II (`QG-4B`): Halliwell complex saddles, steepest-descent thimbles + Newton projection + Richardson, 1-DOF WDW test locks, and the FLT audit | `sim-cli run --spec experiments/w10_lefschetz_thimble.toml --out-dir /tmp/qg4b` |
| `crates/sim-search/examples/cw10_lorentzian_4d_qg.rs` | `82` | Produces all 4 measured tables in full to `results/w10_1_lorentzian_4d_qg/tables.txt` | `cargo run --release -p sim-search --example cw10_lorentzian_4d_qg` |
| `crates/sim-search/tests/cw10_lorentzian_qg_locks{_b}.rs` | `234 / 159` | 4 fast pure-Rust unit locks (`0.16 s + 0.02 s`) + 2 newly added centralized audit locks (total **25/25 PASS**) | `cargo test --release -p sim-search cw10_lorentzian_qg` |

### 2. Lean 4.36.0 Module: `lean/E8Simulator/LorentzianChord.lean` (68 Lines, 11 Modules / 45 Anchors)

Maintaining the repository's highest standard (**0 Mathlib, 0 `sorry`, 0 `native_decide`**, using only built-in `grind` and a minimal axiom set), it anchors the two Rust engines above one-to-one with 4 purely integer theorems:

**Table 8B-7: The 4 theorems of LorentzianChord.lean**

| Lean 4 theorem name | Which Rust file is it pinned to? | Mathematical content and its role in guarding the physics |
| :--- | :--- | :--- |
| **`bianchi_ix_taub_potential_nonneg`** | `cw10_lorentzian_wdw_chord.rs` | Proves $u^4 - 4u + 3 = (u - 1)^2(u^2 + 2u + 3)$, locking the global non-negativity of the Bianchi IX axisymmetric shear potential! |
| **`dewitt_symplectic_wronskian_conservation`** | `cw10_lorentzian_wdw_chord.rs` | Proves that the discrete second-order recursion $a_2 = w a_1 - a_0,\; b_2 = w b_1 - b_0$ strictly conserves the symplectic Wronskian $a_1 b_2 - b_1 a_2 = a_0 b_1 - b_0 a_1$! |
| **`halliwell_saddle_quartic_factorization`** | `cw10_lefschetz_thimble.rs` | Proves that at the complex saddle point $B^2 = k,\; A^2 = q - k$, the real and imaginary parts of the quartic saddle equation vanish exactly and the on-shell action reduces to $-6 A^3$ and $+6 B^3$! |
| **`lefschetz_thimble_phase_invariance`** | `cw10_lefschetz_thimble.rs` | Proves that under the Cauchy–Riemann conditions, along the steepest-descent flow $(\dot{x}, \dot{y}) = (-u_x, -u_y)$, the real part strictly decreases by $-(u_x^2 + u_y^2)$ while the imaginary phase change is exactly $0$! |


> **Numerical sources**: the complete output of external Tables 1–4 is in `results/w10_1_lorentzian_4d_qg/tables.txt`; rerun commands are in the `sim-cli` and `cargo run` rows of §8B.5.

---

## 8B.6 Boundary Statement and Self-Check

### 1. Which Line Have We Truly Crossed, and Which Three Fronts Do We Still Keep Open?
* **The threshold officially crossed**: `e8-simulator` no longer stops at "semiclassical gravity" or "3D Euclidean Regge"! On symmetry-reduced Minisuperspace we have completed the canonical-chord and complex-thimble dual-track implementation of **true 4D dynamical Lorentzian quantum gravity**, achieving dual-track complementarity (the 4-DOF canonical chords and the 1-DOF isotropic complex thimbles each satisfy their corresponding WDW equation, `res_WDW <= 1.716e-9`) and 4 Lean 4 machine-verified proofs;
* **Open fronts still retained for `v1.0+`**:
  1. **The sign problem of unrestricted, full-degree-of-freedom 4D Lorentzian path integrals** (when tens of thousands of 4D simplex edge lengths break symmetry independently, the complex saddle points and Stokes walls still grow exponentially with the dynamical dimension $E$);
  2. **4D dynamical topology flips (Pachner moves) and a full CDT-on-$D_6$ (CDT = Causal Dynamical Triangulations) large-scale phase diagram**;
  3. **Testing the constraint-algebra anomaly of discrete Dirac hypersurface deformations under inhomogeneous local gravitational-wave modes**.

### 2. Self-Check After Reading This Chapter
1. **Why can't `QG-4A` force the second-order WDW equation directly into single-particle Schrödinger evolution, and why split off the symplectic DeWitt current and the Page–Wootters clock?** — Because with respect to the scale factor $\alpha$, the WDW equation is second order and Klein–Gordon-type (the DeWitt current is not guaranteed positive-definite); only by using the positive-kinetic $D_2$ double-wall mode $\chi$ as the Page–Wootters relational clock and projecting onto the positive-frequency subspace $\theta_n > 0$ can one achieve the strictly positive-definite unitary 4D quantum bounce with norm drift `2.220e-15`.
2. **Why can `QG-4B` compute the violently oscillating $e^{+i S_0(N)/\hbar}$ to 10-digit precision without Wick rotation?** — Deforming the contour onto the $\mathrm{Im}(h) = \text{const}$ ridge through Picard–Lefschetz steepest-descent thimbles (with Newton level-set projection pressing the phase residual down to `4.441e-15–8.882e-15`) eliminates the oscillation completely, and `res_WDW = 2.330e-11–1.716e-9` precisely verifies that it is the non-perturbative solution of its corresponding 1-DOF isotropic 4D WDW differential equation (not the 4-DOF Mixmaster equations)!
3. **Why is the five-scale chord-plucking test of Table 8B-3 read as a "response tiering"?** — Because `M_KK = 1.9166e17 GeV` (originating from UV island 1 on Route A in v0.7 / v0.8) is the only energy scale whose response exceeds the double-precision direct-resolution threshold; the remaining scales respond below the threshold and can only be reported as linear response; this is a tiering of responses, not physical observational evidence.

> **Part IV preview (Chapter 9)**: We have now thoroughly covered the simulator's entire **four-rung quantum ladder (Q1 single particle $\to$ Q2 semiclassical condensation and solitons $\to$ Q3 many-body vacuum and loops $\to$ Q4 quantum geometry)**! Starting with the next chapter (**Chapter 9**), we formally enter Part IV — armed with this fully equipped engine, we confront **real 2026 high-energy experimental data (ATLAS / CMS Run-3, PDG, LZ)** head-on, launching **Route A (`v0.8` Higgs companion two-loop RGE and 3D $D_6$ electroweak bubble wall)** and **Route B (`v0.9` higher-dimensional-gravity shadow trace-anomaly spectral scalpel and acoustic universe)**!

---


# Part IV: Head-On Collisions with the Real World — The Standard Model, Higgs, and the Acoustic Universe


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

When the early `v0.8` reconnaissance finished its first batch of tables, we caught a case that is easy to misjudge: some large-mixing-angle points (such as $1000\,\mathrm{GeV}, \sin\theta = +0.20$) run upward and all stall near $\lambda \approx 11.80$, below $4\pi = 12.566$, so a naive threshold check would call them legitimate!

The reason is visible at once in the $O(5)$ two-loop equation. In plain terms, `s-wave unitarity` says that "the scattering probability for two particles colliding head-on cannot come out above 100%"; at large coupling the perturbative formula blows past this ceiling, so we use the largest eigenvalue of the $s$-wave scattering matrix, $\lvert \mathrm{Re}\,a_0\rvert \le \frac{1}{2}$, as a guardrail.
$$\frac{\mathrm{d}\lambda}{\mathrm{d}t} = \frac{26\lambda^2}{16\pi^2} - \frac{348\lambda^3}{(16\pi^2)^2} = 0 \quad\Longrightarrow\quad \lambda_{\mathrm{FP}}^{\mathrm{spurious}} = \frac{26\times 16\pi^2}{348} = \mathbf{11.7981} < 4\pi! $$
At $\lambda \approx 11.80$ the two-loop term already cancels the one-loop term by $100\%$, so perturbation theory has long since failed completely! We therefore immediately added, in `v0.8`, the exact Convention I tree-level $J = 0$ **$s$-wave perturbative unitarity matrix** (largest eigenvalue $|\mathrm{Re}\,a_0| \le \frac{1}{2}$):
$$16\pi\,a_0 \;=\; \begin{pmatrix} 6\lambda_h & 2\lambda_{h\sigma} \\ 2\lambda_{h\sigma} & 3\lambda_\sigma \end{pmatrix} \;\Longrightarrow\; a_0^{\max} = \frac{1}{32\pi}\left(6|\lambda_h| + 3|\lambda_\sigma| + \sqrt{(6|\lambda_h| - 3|\lambda_\sigma|)^2 + 16\lambda_{h\sigma}^2}\right) \le \frac{1}{2}.$$
*(As a side check, the pure SM automatically recovers the Lee–Quigg–Thacker bound $\lambda_h \le \frac{4\pi}{3} \approx 4.189$; the $O(5)$-limit eigenvalues are exactly $7\lambda, 2\lambda \implies \lambda \le \frac{8\pi}{7} \approx 3.590$, which removes every spurious fixed point!)*

---

## 9.3 The 2026 LHC Panoramic Four-Track Survival Map (`v0.8` Plus the `v0.8.1` Finely Calibrated Final Tally)

> **A note on names and table numbers**: `Pos-1000`/`Neg-1000` in this section are rows 5 and 6 of the original scan `results/w8_2_sm_bsm_scan/tables.txt` (formerly `Row #5`/`Row #6`), the positive- and negative-portal 1000 GeV benchmark solutions (`Pos-1000`: $\sin\theta=+0.1100$; `Neg-1000`: $\sin\theta=-0.1125$), also relisted as external Table 1 in `results/w8_4_mps_o5_probe/tables.txt`. External Table 1A, external Table 4, and the like in the text are external table numbers from `results/.../tables.txt`; this book does not reprint the large scan tables.


We stack the two-loop RGE, exact $s$-wave unitarity, a deterministic 3D Sobol scan (`4096` vs `8192` points with all 9 stages differing by $\le 0.23\,\mathrm{pp}$), the closed-form 1-loop EWPO (branch-cut-free 16-point Gauss–Legendre $\Delta S, \Delta T, \Delta U, \Delta m_W$), the **direct LHC resonance $pp \to \sigma \to hh / ZZ$** (CERN YR4 tables, the LHC Higgs cross-section benchmark report, finely calibrated in `v0.8.1`), the $T = 0$ global electroweak vacuum, and LUX-ZEPLIN (LZ) nucleon scattering into one filter, and obtain the selection funnel across the entire parameter space:

* **The 3D Sobol global selection funnel (parameter dimensions: $m_\sigma$, $\lambda_\sigma$, $\sin\theta$; $N = 8{,}192$, `cw8_sm_bsm_scan` external Table 1B)**:
  `total (100%)` $\to$ `ir&&ewpo (79.9072%)` $\to$ `+stable_all (39.4897%)` $\to$ `+pert_pass (36.6577%)` $\to$ **`+unitarity_pass (23.7793%)`** (a 35% cut of the fake perturbative points!) $\to$ **`+dual_uv_hit (0.5249%, only 43/8192 points!)`**.

### 9.3.1 Exact Life-or-Death Verdicts for the Four Candidate Tracks

First, a word on what "branch" means here. $\langle\sigma\rangle\neq0$ is the $\mathbb{Z}_2$ broken branch, in which the singlet $\sigma$ mixes with the Higgs; $\langle\sigma\rangle=0$ is the conserved branch, in which $\sigma$ does not acquire a vacuum expectation value. The sign of the mixing angle $\sin\theta$ defines two further branches, because the two-loop $\beta$ functions contain odd terms. The superheavy $M_{\mathrm{PS}}$ solution, finally, uses one very heavy companion to tie together gauge unification, neutrino mass, and the UV boundary conditions.


| Candidate companion branch | Exact survival corridor / key measured values | Final verdict | Key physical mechanism and killer channel |
| :--- | :--- | :---: | :--- |
| **1. `95 GeV` light companion**<br>(broken mixed state + $\mathbb{Z}_2$ conserved) | The broken branch with $N=2048$ gives **`0`** stable points; the conserved branch passes the RGE at $\lambda_{h\sigma} \in [0.295315, 0.296540]$ but reports `global_ew_vac_ok = false` | **Out on both branches** | The broken branch receives a negative Cauchy-interlacing shift $\Delta\lambda_{\mathrm{tree}} < 0$; the conserved branch violates the $T = 0$ global electroweak vacuum (which needs $m_\sigma > \mathbf{114.34}\,\mathrm{GeV}$!) |
| **2. `150–500 GeV` broken mixed state** | `500 GeV (+0.22)`: $\sigma_{hh} = \mathbf{55.95}\,\mathrm{fb}$ vs the bound `25.00 fb`; $\sigma_{ZZ} = \mathbf{49.14}\,\mathrm{fb}$ vs the bound `50.00 fb` | **Excluded by the LHC** | The $200\text{--}300\,\mathrm{GeV}$ region collides with $\mu_H$ ($\chi^2_{\mathrm{IR}} = 22\text{--}163$); `500 GeV` overshoots the direct di-Higgs resonance by $2.2\times$ and is excluded outright! |
| **3. `750–3000 GeV` scan (root-finding in external Table 1A of `results/w8_2_sm_bsm_scan/tables.txt`; main recommendation `750–1500 GeV`)**<br>(the collider's golden hunting ground) | `750 GeV (+0.1475)`: $\sigma_{hh} = \mathbf{3.2527}\,\mathrm{fb}$ (`< 12`), $\sigma_{ZZ} = \mathbf{3.4844}\,\mathrm{fb}$ (`< 15`);<br>`1000 GeV (+0.1100)`: $\sigma_{hh} = \mathbf{0.4035}\,\mathrm{fb}$ (`< 7`), $\sigma_{ZZ} = \mathbf{0.5057}\,\mathrm{fb}$ (`< 10`);<br>`1500 GeV (+0.0750)`: $\sigma_{hh} = \mathbf{0.0692}\,\mathrm{fb}$, $\sigma_{ZZ} = \mathbf{0.0912}\,\mathrm{fb}$ | **Survives every threshold** | Hugs the hyperbola $m_\sigma \lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$; taking the exact $1000\,\mathrm{GeV}$ corridor as an example: the `+1` branch is $[0.109000, 0.112512]$ and the `-1` branch is $[0.111157, 0.114835]$; with an extremely narrow width $\Gamma/m_\sigma \approx 1\%$, it awaits direct testing by the full Run-3 dataset and HL-LHC! |
| **4. `10^8–1.11e11 GeV` superheavy companion**<br>(Pati–Salam / Seesaw bridge) | `1.00e10 GeV (y_nu=0)`: $\lambda_{h\sigma} \in [0.195387, 0.204869]$ all green;<br>`PS3_bridge` $M_{\mathrm{PS}} = 1.110\times 10^{11}\,\mathrm{GeV}$ critical $m_t^{\max}$: $\alpha_s = 0.1180 \to \mathbf{172.175901}$ (`-1.36σ`), $\alpha_s = 0.1189 \to \mathbf{172.501843}$ (`-0.24σ`), $\alpha_s = 0.1195 \to \mathbf{172.719181}$ (`+0.51σ`) | **Joint $1\sigma$ survival** | **Three birds with one stone**: the same superheavy singlet at $M_{\mathrm{PS}}$ unifies the three gauge forces to `0.06%` precision, gives $N_R$ its mass and, through the seesaw, yields a $0.05\,\mathrm{eV}$ neutrino, and settles the Higgs vacuum securely into the `v0.7` UV island at the cliff edge! |

### 9.3.2 A Reversal of Perspective: "$\sigma$ Gives Birth to the Higgs" in the Negative-Portal Benchmark `Neg-1000` ($1000\,\mathrm{GeV}, \sin\theta = -0.1125$)

Plugging the all-green survival point `Neg-1000` (`v_sigma = 1656.2523 GeV`, `lam_h = 0.231843`, `lam_hs = -0.134913`, `lam_s = 0.1800`, `lam_h_UV1 = 0.494751`, `lam_h_UV2 = 0.516664`) back into the original bare-mass-squared formulas $m_{H,0}^2 = -\lambda_h v^2 - \lambda_{h\sigma} v_\sigma^2$ and $m_{\sigma,0}^2 = -\lambda_\sigma v_\sigma^2 - \lambda_{h\sigma} v^2$ gives a clean algebraic result:
* **The singlet $\sigma$'s bare mass squared is negative**: $m_{\sigma,0}^2 = -(696.8\,\mathrm{GeV})^2 < 0$ (it is the only engine that actively breaks the symmetry as the universe cools!);
* **The Higgs's bare mass squared, however, is positive**: $m_{H,0}^2 = +(596.7\,\mathrm{GeV})^2 > 0$ (originally just a completely stable, ordinary bowl-shaped minimum, with no Mexican hat at all!);
* Once $\sigma$ condenses first to $v_\sigma = 1656.2523\,\mathrm{GeV}$, the negative portal term $\lambda_{h\sigma} v_\sigma^2 = -370{,}090\,\mathrm{GeV}^2$ drags the Higgs effective mass squared down to $-14{,}055\,\mathrm{GeV}^2 < 0$, and only then does the $v = 246.22\,\mathrm{GeV}$ electroweak vacuum grow!

In the mathematics of `Neg-1000`, then, **it is not so much $\sigma$ that is the Higgs's companion; rather, the $125.11\,\mathrm{GeV}$ Higgs is the companion shadow that the interface geometric singlet $\sigma$ has dragged out of the vacuum!**

---

## 9.4 The Q3 $\to$ Q2 Early-Universe Electroweak Phase-Transition Pipeline: 0D $\to$ 1D $\to$ 3D $D_6$ Bubble Wall (`v0.8`)

In Chapter 5 (`v0.7` hard wall 2) we demonstrated nonequilibrium CP chiral quenching in the $16V$ Callias zero mode; for the whole early universe to actually leave thermal equilibrium and complete electroweak baryogenesis, a **strong first-order electroweak phase transition (Strong FOPT, $v_c / T_c > 1$)** is required. `cw8_fopt_potential.rs` and `cw8_d6_fopt.rs` run the full three-layer check along **Q3 (Daisy effective potential) $\to$ 1D $O(3)$ nucleation $\to$ Q2 (3D $D_6$ bubble wall)**:

### 9.4.1 The 0D Thermally Resummed Phase-Transition Scan with Daisy (`HT+Daisy` vs. Full `1L-Daisy`)


Two names need defining first: HT+Daisy denotes adding Daisy ring resummation to the high-temperature expansion, whereas 1L-Daisy uses the complete one-loop finite-temperature effective potential plus Daisy resummation. Both approximate the early-universe effective potential; they differ in how many finite-temperature one-loop terms are kept.

$S_3/T$ is "the nucleation action divided by temperature": $S_3$ is the critical-bubble action for tunneling from the false vacuum to the true vacuum in 3D Euclidean space. Nucleation becomes harder the larger $S_3/T$ is; thermal nucleation usually requires $S_3/T \lesssim 140$, and values of several hundred or more mean strong supercooling or trapping. In the table, $T_c$ is the critical temperature at which the two minima have equal energy, and $v_c$ is the true-vacuum expectation value at $T_c$; $v_c/T_c>1$ indicates a strong first-order transition.

1. **The TeV broken branch gives `NO_STRONG_FOPT`**: for the surviving broken-branch points at `750 / 1000 GeV`, a positive-definite mass determinant forces $\lambda_{h\sigma}^2 < \lambda_h\lambda_\sigma$; without an explicit cubic term there is no tree-level potential ridge between two minima, hence no strong first-order transition.
2. **The $\mathbb{Z}_2$-conserved golden FOPT window ($m_\sigma \in [116, 125]\,\mathrm{GeV},\; \lambda_\sigma = 0.05,\; \lambda_{h\sigma} = 0.296$)**:
   Here both conditions happen to hold — "$m_\sigma > 114.34\,\mathrm{GeV}$ (the $T=0$ electroweak vacuum is the true ground state)" and "$\mu_\sigma^2 = \lambda_{h\sigma} v^2 - m_\sigma^2 > 0$ (a two-step transition ridge exists for $m_\sigma < 133.96\,\mathrm{GeV}$)" — and as the temperature drops a two-step transition $(0,0) \to (0, w_s(T)) \to (v(T), 0)$ occurs:

| Benchmark point | Critical temperature $T_c\;[\mathrm{GeV}]$ | $v_c\;[\mathrm{GeV}]$ | $v_c / T_c$ (`HT+Daisy`) | $v_c / T_c$ (`1L-Daisy`) | 1D nucleation and supercooling diagnostic (external Table 3) |
| :--- | ---: | ---: | ---: | ---: | :--- |
| **golden `116 GeV`** | `64.081` | `226.446` | **`3.5337`** | `0.0000` *(1L false vacuum lower)* | No root for $S_3/T = 140$ (strong-supercooling trapping) |
| **golden `118 GeV`** | `88.683` | `201.273` | **`2.2696`** | **`3.7288`** | $S_3/T_{\mathrm{ref}} = 10867.2715$, Derrick **`1.00014`** (trapped) |
| **golden `120 GeV`** | `106.951` | `172.322` | **`1.6112`** | **`2.3398`** | $S_3/T_{\mathrm{ref}} = 2572.0548$, Derrick **`1.00053`** (trapped) |
| **golden `122 GeV`** | `121.940` | `137.140` | **`1.1247`** | **`1.8398`** | $S_3/T_{\mathrm{ref}} = 739.2012$, Derrick **`1.00010`** (trapped) |
| **golden `125 GeV`** | `139.594` | `49.973` | `0.3580` | `1.4740` | **The only thermal-nucleation root**: $T_n = \mathbf{136.8893}\,\mathrm{GeV}$, $v_n/T_n = \mathbf{0.5414}$, $S_3/T_n = \mathbf{140.0000}$, Derrick **`1.00022`**, $\alpha_{\mathrm{GW}} = \mathbf{0.002460}$, $\beta/H_n = \mathbf{9935.45}$ |

### 9.4.2 Two Important Results (Item 7 on the No-Go Honor Roll)

1. **Classic "vacuum trapping under strong supercooling" reproduced precisely**: 1D radial shooting passes the 3D Derrick virial lock (the scale-variation check of Derrick's theorem) to $10^{-4}$ accuracy ($T_{\mathrm{kin}}/(-3 U_{\mathrm{pot}}) = 1.00010\text{--}1.00053$), while also showing that at the $116\text{--}122\,\mathrm{GeV}$ strong-FOPT points, the small value $\lambda_\sigma = 0.05$ leaves the false vacuum extremely far from the origin, so $S_3(T)/T$ stays above `720 >> 140` throughout and the universe would be trapped in the false vacuum and unable to complete standard thermal nucleation!
2. **The LZ dark-matter direct-detection pincer (`v0.8.1` finely calibrated nucleon reduced mass)**: at $120\,\mathrm{GeV},\; \lambda_{h\sigma} = 0.296$ the finely calibrated spin-independent nucleon scattering cross section is **`sigma_SI = 2.1204e-43 cm²`**, still exceeding the LZ upper bound **`1.3351e-47 cm²`** by more than a factor of $1.5\times 10^4$ — if strict $\mathbb{Z}_2$ conservation made it $100\%$ of dark matter, LZ would exclude it (which also echoes the Chapter 10 insight: real dark matter must stay far from the Higgs band!).

### 9.4.3 The 3D $D_6$ vs. $\mathbb{Z}^3$ Volume-Constrained DEC Electroweak Bubble Wall (External Table 4)

Placing the representative point `122 GeV` (`T_ref = 40 GeV, R_lat = 3.2`) in a real 3D spherical cavity, we impose the fixed core volume-charge constraint $Q[h] = \sum_u V_u h_u^2 = Q_{\mathrm{init}}$, which turns the critical bubble saddle point into a strict constrained local minimum, and relax with projected gradients until the tangential residual is **`< 1e-7`**:

Here $\mu_Q$ is the Lagrange multiplier for the fixed core volume-charge constraint $Q[h]=Q_{\mathrm{init}}$: only $\mu_Q=0$ corresponds to the unconstrained critical saddle point, while $\mu_Q<0$ means the relaxed solution has been pushed off the saddle by the volume charge and lies on the supercritical side.
* **Taking a shortcut through field space**: once freed from the 1D single-parameter path restriction (`S3_1D/T = 1088.9`), the 3D two-field bubble bends toward the origin in the $(h, s)$ plane, avoiding the $\frac{1}{2}\lambda_{h\sigma} h^2 s^2$ mountain and lowering the Euclidean action of `D6` ($V = 1{,}727$) to **`S3_DEC/T = 405.9378`** (`rel_to_1d = -0.6272`, `grad_res = 9.880e-8`), versus **`599.6443`** for `Z3` ($V = 1{,}791$) (`rel_to_1d = -0.4493`, `grad_res = 9.595e-8`);
* **Multi-orbit spherical-symmetry diagnostic**: the wall-energy-density coefficient of variation `cv_5fold = 2.528e-16` of the origin D6 along the 12 icosahedral directions (one single $I_h$ vertex orbit) is only an $I_h$ symmetry self-check; after measuring three inequivalent orbits of 5/3/2-fold symmetry, 62 directions in total, `D6`'s `cv_all = 7.760e-2` is comparable to `Z3`'s `cv_all = 7.935e-2` (the `D6_shift` for the off-origin phason $\mathbf{c}_\perp=[0.17,-0.23,0.31]$ is `1.292e-1`). All three fixed-volume-charge relaxations stop at constrained minima with nonzero $\mu_Q$ (`mu_Q = -0.1559`/`-0.1114`/`-0.1090`); the truly free two-field 1D continuum baseline is `S3/T = 770.33` (the path-restricted `1088.9` is about 41% higher). We have also exported `results/vtu/w8_fopt_bubble_d6.vtu` for 3D viewing!
* **Reading the constrained state correctly**: only when the scan reaches $Q = Q^* = 0.608057\,Q_0$ so that $\mu_Q = 0$ does one recover the true critical saddle point; the single point $Q_{\mathrm{init}} = Q_0 > Q^*$ is actually a supercritical constrained state (hence $\mu_Q < 0$ and $S_3/T < 770.33$).
* **Where the off-center `D6_shift` noise comes from**: the off-center `D6_shift` coefficient of variation (`12.92%`) exceeds that of the cube (`7.94%`) because at the coarse radius `R_lat = 3.2` (the wall is only about 3 lattice spacings wide), the nonuniform volumes of the quasicrystal cell cavities and the noise of discrete spherical-shell sampling dominate the variance of the local wall energy.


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
2. **Why can't $|\lambda| < 4\pi$ alone serve as the two-loop perturbativity criterion?** — Because Convention I $O(5)$ at two loops has a nonperturbative spurious fixed point at $\lambda \approx 11.7981 < 4\pi$; only exact $s$-wave unitarity $a_0^{\max} \le 1/2$ removes it.
3. **Why are the `95 GeV` and `500 GeV` singlets out, while `1000 GeV` (especially the negative-portal `Neg-1000`) and $M_{\mathrm{PS}}$ both survive?** — `95 GeV` is killed twice over, by the negative Cauchy shift and by the $T = 0$ global vacuum; `500 GeV` is excluded because direct $pp \to \sigma \to hh$ overshoots by $2.2\times$; `1000 GeV` is perfectly all-green (and `Neg-1000` shows $\sigma$ condensing first and dragging out the Higgs), while $M_{\mathrm{PS}}$ solves three problems at once inside the joint $1\sigma$ region!
4. **How should we read the 3D bubble wall's action drop and its multi-orbit spherical-symmetry diagnostic?** — 3D two-field relaxation lets the path bend around the potential ridge in the $(h,s)$ plane; the `D6` and `Z3` actions `405.9378` and `599.6443` both lie below the 1D path restriction `1088.9` (the free two-field continuum baseline is `770.33`); but all three grids sit at fixed-volume-charge constrained minima with $\mu_Q \neq 0$, and the 47.7% gap mainly comes from constraint bias and coarse-grid discretization. The origin D6's 12-direction `cv_5fold = 2.528e-16` is only an $I_h$ symmetry self-check; across 62 directions `cv_all` is `7.760e-2` (`Z3` `7.935e-2`), comparable, and we no longer claim victory.

> **Preview of the next chapter (Chapter 10)**: Route A treats the $1000\,\mathrm{GeV}$ particle as a "quiet, renormalizable fundamental singlet." But what if it is actually the "**spin-$0$ gravitational breathing mode (Radion, Route B)**" projected down from higher dimensions? Chapter 10 will bring down the sharpest **trace-anomaly spectral scalpel (`v0.9` / `v0.9.1`)**, show how our `H-1B` conformal coupling $\xi = \frac{1}{6}$ dramatically flips the LHC's dominant exclusion channel from $hh/ZZ$ to $gg/\gamma\gamma$, and let us see for ourselves how the whole "geometric-frequency acoustic universe" ties together the speed-of-light bound, the spectral dimension $4 \to 6.32 \to 0$, the fermion-generation shells, and the zero overlap of pure $R$-wall dark matter all at once!

---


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
| **Higgs $H$ ($125.11\,\mathrm{GeV}$)** | **High-$Q$ narrow-band impedance-matched diaphragm** | Quality factor $Q_H = m_H/\Gamma_H \approx 3.074\times 10^4$; the internal-space Gaussian envelope filters fermion masses | Relativistic collapse and Higgs-repulsion rescue (`H-1A`) / `H-1B` ($\xi_4 = \frac{1}{6}$), all `v0.8` lines, **this chapter's `cw9_acoustic_universe`** |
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
  2. **125.11 GeV pure-SM widths benchmarked against textbooks**: using $\alpha_{\mathrm{em}}(0)^{-1} = 137.035999$ and the exact denominators `32π³ / 256π³`, we reproduce $\Gamma_{\mathrm{LO}}(h \to gg) \approx 0.195\,\mathrm{MeV}$ and $\Gamma(h \to \gamma\gamma) \approx 9.2\,\mathrm{keV}$ precisely!

### 10.2.3 The Measured Three-Way Showdown (Table 10-2: `m_phi = 1000 GeV, Lambda_phi = 5 TeV`)

**Table 10-2: Three-way showdown (1000 GeV)**

| Model branch | $\kappa_V^\phi$ | $\kappa_g^\phi$ | $\sigma(gg \to \phi)\;[\mathrm{fb}]$ | $\mathrm{BR}(jj)$ | $\mathrm{BR}(\gamma\gamma)$ | $\mathrm{BR}(ZZ)$ | $\mathrm{BR}(hh)$ | $\Gamma_{\mathrm{tot}}/m_\phi$ | 125 GeV $\chi^2_{H125}$ | Final verdict (`dominant`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| **Route A: Pure Singlet (`v0.8`)** | `+1.100000e-1` | `0.110000` | `1.9360` | `0.000054` | `2.461719e-7` | `2.612029e-1` | `2.084222e-1` | `9.890668e-3` | `0.4049` | **`all_green`** (`none`) |
| **Route B: Minimal Radion ($\xi = 0$)** | `+4.924400e-2` | `0.609545` | **`59.4473`** | `0.008178` | `3.347949e-6` | **`2.595260e-1`** | **`2.053764e-1`** | `1.995005e-3` | `0.1511` | **Excluded** (`hh` & `ZZ`) |
| **Route B: Conformal Radion ($\xi = \frac{1}{6}$)** | **`-7.830794e-4`** | `0.601855` | **`57.9568`** | **`0.969348`** | **`2.173764e-4`** | **`7.979161e-3`** | **`6.255070e-3`** | `1.640864e-5` | `0.1510` | **Verdict reversed: survives!** (`none`) |

**The table compresses the difference into a few clear numbers**:
1. **The QCD trace anomaly gives a $153\times$ boost**: at `1000 GeV`, the $\xi = 0$ minimal Radion has $\kappa_g^\phi / \kappa_V^\phi = 0.609545 / 0.049244 = 12.378\times$, boosting the gluon-fusion cross section by $153\times$ to **`59.4473 fb`**; because the tree level is still dominated by $WW/ZZ/hh$ ($\mathrm{BR}(jj)$ is only `0.82%`), the huge cross section pours entirely into $hh$ (`20.54%`) and $ZZ$ (`25.95%`), exceeding the bounds and thus excluding it at the LHC!
2. **The conformal point $\xi = \frac{1}{6}$ radically changes the decay branching**: at the same `5 TeV` scale, $\kappa_V^\phi$ is squashed by $63\times$ to `-7.830794e-4`, shrinking $WW/ZZ/t\bar{t}/hh$ all by thousands of times, and **$\mathrm{BR}(jj)$ rockets to `96.93%`** (**`0.969348`**), while $\mathrm{BR}(ZZ)$ drops to `0.80%` and $\mathrm{BR}(hh)$ to `0.63%`; not only does it survive handsomely at `5 TeV`, even its $125\,\mathrm{GeV}$ Higgs coupling is nearly indistinguishable from the Standard Model value ($\kappa_g^h = \mathbf{1.000392},\; \chi^2_{H125} = \mathbf{0.1510}$)!

### 10.2.4 Survival Lines Across the Full Mass Range $\Lambda_\phi^{\min}(m_\phi, \xi)$ and the Extra-Dimension $d_\perp$ Scan (Table 10-3)

By log-bisection search over 5 joint thresholds (`h125_pass && direct_jj && direct_gg && direct_zz && direct_hh`), `v0.9.1` yields two sharply different LHC survival lines:

**Table 10-3: Survival lines across the full mass range and killer channels**

| Mass $m_\phi\;[\mathrm{GeV}]$ | $\xi = 0$ (minimal Radion) $\Lambda_\phi^{\min}\;[\mathrm{TeV}]$ / killer channel | $\xi = \frac{1}{6}$ (conformal gravitational shadow) $\Lambda_\phi^{\min}\;[\mathrm{TeV}]$ / killer channel | Conformal-protection relaxation factor and channel flip |
| ---: | :---: | :---: | :--- |
| `250` | `8.248717` (`ZZ`) | `6.407450` (`ZZ`) | Still below the $hh$ threshold, dominated by $ZZ$ |
| `500` | `11.432418` (`hh`) | `5.532039` (`hh`) | Conformal protection begins to show (relaxed by $2.07\times$) |
| `750` | `7.923083` (`hh`) | `2.123232` (`hh`) | $\mathrm{BR}(jj)$ has already surged to **`0.918494`** |
| **`1000`** | **`6.603318`** (`hh`) | **`1.076686`** (`ZZ`) | Relaxed by **`6.13×`**; $\mathrm{BR}(jj) = \mathbf{0.970424}$ |
| **`1500`** | `10.019743` (`ZZ`) | **`1.514867`** (**`gamma gamma`**) | **A major channel flip!** $\mathrm{BR}(jj) = \mathbf{0.993348}$, excluded with $\gamma\gamma$ dominant |
| **`2000`** | `12.018328` (`ZZ`) | **`2.099631`** (**`gamma gamma`**) | $\mathrm{BR}(jj) = \mathbf{0.997587}$, relaxed by $5.72\times$ |
| **`3000`** | `17.615085` (`ZZ`) | **`2.671603`** (**`gamma gamma`**) | $\mathrm{BR}(jj) = \mathbf{0.999262}$, relaxed by $6.59\times$ |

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
| **`1.0000e18`** | `4.000000` | `2.321107` | **`6.321107`** | `2.050837` | **`6.050837`** | **The peak of higher-dimensional unfolding** (continuum peaks `6.355 / 6.051`) |
| `4.6416e18` | `3.308024` | `0.245450` | `3.553474` | `0.257252` | `3.565276` | Crossing the quasicrystal UV cutoff $M_{\mathrm{lat}}^{\mathrm{UV}}$; the state count begins to saturate |
| `1.0000e19` | `1.168261` | `0.054192` | `1.222453` | `0.057091` | `1.225352` | Entering the Planck extreme-UV dimensional-reduction region |
| **`1.0000e20`** | `0.013365` | `0.000545` | **`0.013911`** | `0.000575` | **`0.013941`** | **Approaching `0.000`**: the discrete regulator cancels the UV divergence automatically! |

*(Detail: because $M_{\mathrm{lat}}^{\mathrm{UV}}$ lies only 6–11 times above $M_{\mathrm{KK}}$, the 3D internal space touches the quasicrystal UV cutoff before it can saturate fully to $4 + 3 = 7.0$; the exact peaks measured are therefore `6.355` (Island 1) and `6.051` (Island 2), strictly $> 6.0$ and falling cleanly to `0.0139` at $10^{20}\,\mathrm{GeV}$!)*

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

The geometric-distance shells of the three generations of charged fermions **do not interleave or overlap at all** — a huge mass span of $3.1\times 10^5$ is, in the eyes of the higher-dimensional wavefunction filter, merely "$5.03$ wave-packet widths farther into internal space than the top quark"!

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

---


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
1. **Electroweak / TeV corridor**: $m_\sigma \in [750, 1500]\,\mathrm{GeV}$ (`v0.9.3` diagnostic extends the range to `2000 GeV`) with $m_\sigma\lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ (at the negative-portal benchmark `Neg-1000`, $\sigma$ even lights the Higgs that would otherwise be extinguished);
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
1. **One point up front:** the table's $\lambda_h(M_{\mathrm{PS}})$ and $\lambda_\sigma(M_{\mathrm{PS}})$ differ by less than $0.1\%$, and **that is not a coincidence of nature**; the scanner turned the free knob $\lambda_\sigma^{\mathrm{IR}}$ to `0.1370–0.1445` to bring $\lambda_\sigma$ right onto $\lambda_h$!
2. **Two hard facts that refuse to go away**:
   * **The exact tree-level $O(5)$ equal-weight projection is directly falsified**: no matter how the knob is turned, **$\lambda_{h\sigma}(M_{\mathrm{PS}})$ always lies systematically below $\lambda_h(M_{\mathrm{PS}})$, by `3.375%–5.216%`** (nowhere near an exact intersection!);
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

Why do the three lines reach $M_{\mathrm{PS}} \approx 1.1\times 10^{11}\,\mathrm{GeV}$ with only this final $3.4\%\text{--}5.2\%$ still to close, and then spring apart? And does this point to a split introduced by symmetry breaking rather than to equal-weight projection? Write out our own two-loop $\beta$ functions, and the answer becomes clear:

### 1. Infrared Reality Locks In an Intrinsic $28.2\%$ Asymmetry Floor

Start at tree level. The low-energy Higgs quartic is not $\lambda_{\mathrm{SM}}$ alone: once the Higgs mixes with $\sigma$ through $\lambda_{h\sigma}$, equal weights at high energy would require the tree-level relation $\lambda_{h\sigma}\approx\sqrt{\lambda_h\lambda_\sigma}$. But the Higgs's own $\lambda_{\mathrm{SM}}$ is already positive, so $\lambda_{h\sigma}$ starts out below this geometric mean. The formula below measures that innate gap.
At the low-energy starting line $\mu = m_\sigma$ (taking $m_\sigma = 1000\,\mathrm{GeV}$ as the example), Convention I tree-level matching $\lambda_h = \lambda_{\mathrm{SM}} + \Delta\lambda_{\mathrm{tree}}$ together with $\lambda_{h\sigma} \approx \sqrt{\Delta\lambda_{\mathrm{tree}}\lambda_\sigma}$ enforces the relation (the exact factor is $\sqrt{\frac{(m_\sigma^2-m_h^2)c^2}{m_h^2 s^2+m_\sigma^2 c^2}} \approx 0.9921 <1$; the actual value at 1000 GeV is about 0.7125, approximated as 0.7182):
$$\frac{\lambda_{h\sigma}(m_\sigma)}{\sqrt{\lambda_h(m_\sigma)\,\lambda_\sigma(m_\sigma)}} \;\approx\; \sqrt{\frac{\Delta\lambda_{\mathrm{tree}}}{\lambda_{\mathrm{SM}}(m_\sigma) + \Delta\lambda_{\mathrm{tree}}}} \;=\; \sqrt{\frac{0.0995}{0.1929}} \;=\; \mathbf{0.7182} \;<\; 1! $$
As long as the Higgs in our universe has a positive mass ($m_H = 125.11\,\mathrm{GeV} \implies \lambda_{\mathrm{SM}} > 0$), at the $1\,\mathrm{TeV}$ starting line $\lambda_{h\sigma}$ is **innately below the geometric mean by a full $28.2\%$**! And as $m_\sigma$ rises, $\lambda_{\mathrm{SM}}(m_\sigma)$ naturally falls, which is exactly why the gap in Table 10B-3 narrows monotonically with mass (`0.05216 -> 0.04408 -> 0.03681 -> 0.03375`).

### 2. The Formula for the RGE Tug-of-War Rebound Lands Precisely on $\mu_{\min} \approx 1.1\times 10^{11}\,\mathrm{GeV}$

Now for the running. Subtract the two-loop beta functions to get the running of the difference $\lambda_h-\lambda_{h\sigma}$: scalar self-interaction and the top quark pull in opposite directions, the former pushing the gap open and the latter pulling it closed. In the end, which one wins decides whether the three lines can meet at a single point.
In `cw8_singlet_beta.rs`, take the one-loop scalar $\beta$ function of the difference $(\lambda_h - \lambda_{h\sigma})$ (along the $\lambda_\sigma = \lambda_h$ line):
$$16\pi^2\,\frac{\mathrm{d}(\lambda_h - \lambda_{h\sigma})}{\mathrm{d}t}\Bigg|_{\mathrm{scalar}} \;=\; (24\lambda_h^2 + 2\lambda_{h\sigma}^2) - (18\lambda_h\lambda_{h\sigma} + 8\lambda_{h\sigma}^2) \;=\; \mathbf{+6\,(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma})} \;>\; 0!$$
* **The scalar force is intrinsically repulsive**: running toward high energy, as long as $\lambda_h > \lambda_{h\sigma}$, scalar self-interaction **pushes the two further and further apart**!
* **The top quark is the only force pulling them together**: it couples to $H$ but not at all to the singlet $\sigma$, so it pins $\lambda_h$ down with $-6 y_t^4$ while lifting $\lambda_{h\sigma}$ with $+6 y_t^2 \lambda_{h\sigma}$, forcing the innate $28.2\%$ chasm down to just $4.4\%$!
* **Why do they spring apart precisely at $1.06\text{--}1.36 \times 10^{11}\,\mathrm{GeV}$?** Because by the time they climb to $10^{11}\,\mathrm{GeV}$, the top Yukawa $y_t(\mu)$ has fallen asymptotically to about $0.45$, and the braking force can no longer hold back the scalar repulsion $+6(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma})$; the two forces are evenly matched there and part ways again!

### 3. Where Do the Extra Symmetry Directions Go After Breaking? (They Do Not Become Photons!)
When the high-energy Pati–Salam parent symmetry breaks spontaneously at $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ down to the Standard Model ($SU(4)_C \times SU(2)_L \times SU(2)_R \to SU(3)_C \times SU(2)_L \times U(1)_Y$), the gauge generators fall from $21$ to $12$. What becomes of the $9$ vanished directions and the fragments of the high-energy parent scalars? This is a well-understood conservation ledger of the standard degrees of freedom:
* **They do not become photons; they are eaten by $9$ species of superheavy gauge bosons and become heavy** (exactly like the Meissner screening of `A-1` in Chapter 6!): the $9$ Goldstone components of the high-energy parent are absorbed as longitudinal polarizations by the $6$ leptoquark mediators $X_\mu, \bar{X}_\mu$, the $2$ right-handed weak bosons $W_R^\pm$, and the $1$ heavy neutral $Z'$; the resulting bosons acquire masses of $10^{11}\,\mathrm{GeV}$ and decay rapidly within $\sim 10^{-35}\,\mathrm{s}$ after the Big Bang into the thermal radiation of the early universe;
* **The massless photon $\gamma$ is the only survivor untouched by both breakings**: the $12$ unbroken directions become $8$ gluons and $4$ electroweak fields; after electroweak breaking, $W_L^\pm, Z$ absorb $3$ more Higgs components, leaving one intact massless photon channel!
* **Why are the residual $H$ and $\sigma$ innately unequal?** Even if $H$ and $\sigma$ do branch from the same high-energy parent at $M_{\mathrm{PS}}$, **$H$ came away with the electroweak gauge charge and the top-quark coupling, whereas $\sigma$ is a pure singlet with zero charge** — when the heavy gauge bosons and $N_R$ are integrated out across $M_{\mathrm{PS}}$, the two inherit unequal parent-group Clebsch–Gordan coefficients and one-loop threshold splittings, naturally of order $\frac{\Delta\lambda_{\mathrm{1\text{-}loop}}}{\lambda} \sim \frac{C_2 g_{\mathrm{PS}}^2 + 3 y_t^2}{16\pi^2} \approx 2\%\text{--}5\%$!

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
| **Experimental falsification criterion (Tier B)** | If HL-LHC and a future $e^+e^-$ Higgs factory (FCC-ee) sweep clean the entire razor corridor $m_\sigma\lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ for $m_\sigma \in [750, 1500]\,\mathrm{GeV}$ (following the `v0.9.3` diagnostic extended to `2000 GeV`), then this "TeV $+$ 125 GeV double dimensional-reduction product" branch drops out of the picture, and we revert to the pure single-layer $M_{\mathrm{PS}}$ superheavy companion-singlet branch. |

---

## 10B.5 Self-Check After Reading This Continuation

1. **Why must `OP-MPS-01` in this continuation stand as a separate item after Chapter 10 and be explicitly marked as belonging to Route A?** — Because two-loop RGE running to $M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$ applies only to renormalizable Route A (`cw8_singlet_rge`) and must not be conflated with Route B (dimension-$5$ Radion), which is cut off at $\sim 4\pi\Lambda_\phi$.
2. **Why does the two-loop measurement falsify the exact tree-level $O(5)$ intersection yet leave a scientific clue worth archiving?** — Although $\lambda_{h\sigma}(M_{\mathrm{PS}})$ lies systematically below $\lambda_h$ by `0.03375–0.05216` (from the infrared positivity floor and the scalar repulsion $+6(\lambda_h - \lambda_{h\sigma})(4\lambda_h + \lambda_{h\sigma}) > 0$), the local-minimum scale $\mu_{\min}$ nevertheless naturally sits at `1.061119e11–1.358332e11 GeV` (tight against $M_{\mathrm{PS}}$), and the size of the gap coincides with the one-loop asymmetric threshold correction of Pati–Salam breaking ($2\%\text{--}5\%$).
3. **After the spontaneous breaking of the Pati–Salam high-energy symmetry, did the 9 vanished gauge directions turn into photons?** — No! Those 9 directions merge with 9 components of the high-energy parent scalars to become the superheavy gauge bosons $(X, \bar{X}, W_R^\pm, Z')$, which then decay into thermal radiation in the early universe; the massless photon $\gamma$ is instead the only survivor untouched by both breakings.

> **High-energy route summary and preview of Chapter 11**: With Routes A and B and OP-MPS-01 now set side by side, Chapter 11 will put the four hard walls, the seven No-Go entries, and the 2027 Roman/JUNO blind-test bets on one map.

---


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
| **Hard Wall 2: baryon asymmetry $\eta_B$ and the CMB perturbation spectrum** | The full CMB perturbation spectrum ($n_s \approx 0.965$) and the baryon asymmetry $\eta_B \approx 6.1\times 10^{-10}$ from the Standard Model electroweak sphaleron bubble-wall transport equations remain uncomputed | `cw6_chiral_quench` (true $16V$ double-wall CP quench) and `cw8_d6_fopt` (0D→1D→3D FOPT) | We have verified the microscopic CP quench and 3D bubble-wall diagnostics; strong supercooling and the LZ bottleneck remain (No-Go #7), but we do not claim to have computed the full $\eta_B$; details in the next section. |
| **Hard Wall 3: the many-to-one identification limit of higher-dimensional projections** | The cosmic expansion history $(w_0, w_a)$ alone fundamentally cannot distinguish a higher-dimensional double wall from a 4D quintessence field; cross-channel measurements in 2026–2035 must decide | `cw7_dynamic_tower_rge`, `cw9_radion_spectrum`, `cw9_acoustic_universe`, `cw8_sm_bsm_scan` | Locked down the joint fingerprint of the two UV islands and the two high-energy routes; the $M_{\mathrm{PS}}$ common-ancestry diagnostic appears in CH10B, and the numerical summary is in the next section and in Chapters 7, 9, and 10. |
| **Hard Wall 4: the 4D Lorentzian sign problem, one-loop Collins, and the electroweak hierarchy** | The **unrestricted full-degree-of-freedom** 4D Lorentzian sign problem, 4D Pachner topology flips, the inhomogeneous Dirac constraint-algebra anomaly, the 4D continuum second-order phase transition, and the $v/M_P \sim 10^{-16}$ electroweak/warp-scale gap remain open frontiers | `cw5_regge_ensemble`, `cw7_regge_collins_oneloop`, `cw10_lorentzian_wdw_chord` × `cw10_lefschetz_thimble` | We have completed 4D Lorentzian double-line tests in symmetry-reduced Minisuperspace, but the unrestricted full-degree-of-freedom frontier remains open; FLT deep-tunneling instability and related results appear in CH08B, the next section, and CH10B. |


> **Additional diagnostics beyond the four walls**: The v0.9.3 OP-MPS-01 is a parent-group ancestry test of Route A; its summary, tables, and open subtopics appear in §11.3.1 and CH10B. This section does not repeat the numbers.

> **Data provenance**: This is a summary chapter; every restated number can be traced to an original table and a rerun command in an earlier canonical chapter. The main sources are `results/w3b_c1_window_probe`, `results/w8_1–w8_4`, `results/w9_1_radion_and_acoustic`, `results/cqg_quantum_gravity`, `results/w4b_quantum_bounce`, `results/w7_2_regge_ensemble`, and `results/w10_1_lorentzian_4d_qg`. Table-by-table numbers and rerun entry points are in the individual chapters and Appendix A.

---

## 11.3 Reviewing the Seven No-Go Entries

In the open-source documentation and future papers of `e8-simulator`, the following **7 measured negative conclusions, all written into unit locks**, form our boundary list:

### No-Go #1: The 4D Photon Caliper and Pisot Lock (`C-1`), the C-1 Smooth and Stochastic Window Probes (`B-6`), and the Deterministic Soft-Window No-Go (`cw3_c1_window_probe.rs`)
* **Original expectation**: Replacing the cut-and-project hard window `HardStep` with smooth radial weights (`Cos2` / `Gauss`) would easily wipe out the Pisot discrete scale invariance (DSI).
* **Measured outcome**: Imposing deterministic radial weights on a fixed hard-cut point cloud instead breaks light-speed traversal through the 6D Galois anticorrelation effect (`Cos2-A / Gauss` global $< 0.72$), and the rigid wall `Cos2-B.5` even drives the wavefunction renormalization $Z_E$ through zero into negative values, producing a spurious negative speed of light!
* **The real way out**: Only by switching to an unweighted "stochastic probability-acceptance window ensemble average" can one truly reduce the geometric DSI (`6.11% -> 1.77%`) and spectral DSI (`14.36% -> 5.91%`) by $3.4\times / 2.4\times$ while keeping `max_div < 1e-14`.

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
* **Measured outcome**: In the `v0.8` measurement tables we caught several large-coupling points sitting oddly near `11.80` and slipping under $4\pi$ to pass — these are in fact the **unphysical pseudo-fixed point** of the $O(5)$ two-loop truncation, $\lambda_{\mathrm{FP}} = \frac{26\times 16\pi^2}{348} = 11.7981 < 4\pi$!
* **The real way out**: Adopt Convention I's exact tree-level $s$-wave scattering-matrix unitarity criterion ($a_0^{\max} \le 0.5$); in the 3D Sobol scan it trims `+pert_pass (36.6577%)` down to `+unitarity_pass (23.7793%)`, excluding every spurious perturbative solution.

### No-Go #6: The `v0.8` `95 GeV` and `500 GeV` Higgs Companions Are Both Ruled Out (`cw8_ewpo_sobol.rs`, `cw8_sm_bsm_scan.rs`)
* **Original expectation**: Test whether the `95 GeV` light-resonance anomaly, long watched at the LHC, and the `500 GeV` mixed-state companion can survive in this framework.
* **Measured outcome**:
  * **Both `95 GeV` routes die**: The $\mathbb{Z}_2$-breaking branch must yield a negative tree-level shift $\Delta\lambda_{\mathrm{tree}} < 0$ because $m_\sigma < m_h$ (Cauchy interlacing, locked by `HiggsSinglet.lean`), and the $2{,}048$-point Sobol scan yields `0` survivors; the $\mathbb{Z}_2$-conserving branch violates the $T = 0$ global electroweak vacuum condition (which requires `m_sigma > 114.34 GeV`);
  * **The `500 GeV` broken mixed state is out**: It passes the indirect $\mu_H$ and EWPO constraints, but after the `v0.8.1` refinement, its direct di-Higgs resonance cross section reaches **`55.95222 fb`** (more than $2.2\times$ the `25.0000 fb` bound), so `direct_lhc_pass = false` and it is cleanly eliminated!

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
| **3. LHC Run-3 full dataset & HL-LHC**<br>*(2026–2035)* | • **Route A**: in $m_\sigma \in [750, 1500]\,\mathrm{GeV}$, the razor hyperbola $m_\sigma\lvert\sin\theta\rvert \approx 110\,\mathrm{GeV}$ with its ultra-narrow $hh/ZZ$ double peak (`width_ratio ≈ 0.01`; the `v0.9.3` diagnostic extends the scan to `2000 GeV`);<br>• **Route B**: the $\xi = \frac{1}{6}$ conformal-gravity shadow's pure di-gluon dominance (`BR(jj) > 96.9%`): `1000 GeV` is `ZZ`-dominated (`1.076686 TeV`), while `1500–3000 GeV` flips to $\gamma\gamma$ dominance (`1.514867–2.671603 TeV`) | If HL-LHC sweeps the $750\text{--}1{,}500\,\mathrm{GeV}$ narrow $hh/ZZ$ double peak completely empty, Route A's TeV collider hunting ground retreats to the high-energy/$M_{\mathrm{PS}}$ region; if no $\gamma\gamma$ resonance is seen at $1\text{--}3\,\mathrm{TeV}$ and the lower bound is pushed higher, the Route B conformal-gravity shadow is squeezed further |
| **4. Future top-quark threshold scans (FCC-ee = Future Circular Collider electron–positron stage) & Hyper-K (Hyper-Kamiokande neutrino experiment) / PSI-ILL (ultracold-neutron short-range gravity tests)** | • **Route A's superheavy triple-duty bridge ($M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$)**: requires $(m_t, \alpha_s)$ to lie below the critical line of external Table 3b in `results/w8_2_sm_bsm_scan/tables.txt` ($\alpha_s = 0.1180 \implies m_t < \mathbf{172.175901}\,\mathrm{GeV}$; $\alpha_s = 0.1189 \implies m_t < \mathbf{172.501843}\,\mathrm{GeV}$);<br>• Island 2's wall width `84–117 l_P` sits right against the PSI/ILL short-range neutron-scattering frontier `80.9 l_P` | If future precision top-quark measurements lock $m_t > 172.8\,\mathrm{GeV}$ with $\alpha_s \le 0.1180$, the $M_{\mathrm{PS}}$ singlet can no longer preserve absolute vacuum stability! |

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

---


# Part V: Engineering Constitution, Formal Verification, and Practical Appendices


# Chapter 12: Let the Program Prove Itself — Zero-Dependency Engineering Discipline and Lean 4 Formalization

The preceding chapters persuade through numbers, equations, and experiments. This chapter answers a different question: what makes these results re-runnable, auditable, and safe from quietly going bad? We will open the hood and see how the zero-dependency boundary, automated gates, version fingerprints, and Lean 4 formalization work together.

> **Learning objectives for this chapter**:
> 1. **The Zone A / Zone B purity firewall and dependency inversion**: Why do the 4 core crates strictly require **0 external dependencies** and **`#![forbid(unsafe_code)]`**, yet still achieve native BLAS/LAPACK speed on Apple Silicon?
> 2. **The zero-dependency high-performance computing base**: How do flat zero-allocation Voronoi ($23{,}913$ points in only `0.212 s`), the 5-file zero-dependency sparse engine, and the 29 thin-wiring `.toml` Playgrounds work together?
> 3. **The six automated gates (`check_zone_a_zero_dep.sh`) and the `VERIFIED_TREE_SHA` contract**: How does the computer automatically block dependency contamination, blind-test leakage, unsafe code, and numerical drift on every commit?
> 4. **The Lean 4.36.0 zero-Mathlib / zero-`sorry` formalization philosophy (11 modules / 100 theorems / 45 anchors)**: Why does avoiding the huge Mathlib and proving only with pure-integer polynomials and `decide` / `grind` give floating-point physics code its strongest safeguard?
> 5. **Even this manual has automatic tripwires**: How do `mdBook` and `check_book_numbers.py --strict` keep the entire manuscript permanently in sync with the 37 measured-experiment tables!

---

## 12.1 Plain Intuition: Why Must a Theoretical-Physics Simulator Be Built on an Aerospace-Grade Software Constitution?

Writing a 10-page numerical-experiment script is easy: throw together 300 lines of Python, and half a day later you have pretty plots. But if you want to pack **37 experiments spanning atomic nuclei, magnetic monopoles, dynamical Regge gravity, two-loop Higgs RGE, and higher-dimensional gravitational shadows** into one repository, and have any demanding physicist or engineer anywhere reproduce them to the 14th decimal place with one click three years later, you immediately run into four common engineering risks:

1. **Dependency hell and supply-chain drift**: The moment a third-party scientific-computing package bumps a minor version and the underlying linear algebra or random-number order changes slightly, the bit-level locks of a dozen golden experiments all shatter.
2. **Regression: "fix experiment B while quietly breaking experiment A"**: While developing the `v0.8` Higgs or the `v0.9` Radion, an accidental change to the underlying Voronoi or sparse matrix might go unnoticed; no one may realize that the photon mass of the 4D photon caliper and Pisot lock (`C-1`), or the Dirac magnetic monopole and 2I sextet (`M-1`), had already drifted off half a year earlier.
3. **Unconscious "tuning parameters while looking at the answer" (peeking bias)**: If blind-test data and search algorithms live in the same compilation unit, developers can be contaminated by Cargo Feature Unification without even realizing it.
4. **Copying a formula with the wrong sign**: When a Lagrangian is copied from the blackboard into Rust code, a dropped minus sign, a wrong $2\times$ factor, or a negative-kinetic-energy ghost accidentally introduced in some limit (for example, $Z^2 \le 0$) is often very hard to catch with purely numerical tests.

The engineering constitution of `e8-simulator` (frozen at `docs/sim/source/architecture_v1_9_0.md`, corresponding to Cargo workspace `0.9.3`) was written to handle precisely these four risks.

### 12.1.1 The Order of This Chapter: Boundaries, Gates, Formalization

This chapter adds no new physics experiments; it walks through three layers of checking:

* **Boundaries first** (next section): what Zone A and Zone B each own, why the core dependencies must be zero, and how hardware acceleration stays outside the boundary through trait inversion.
* **Gates next** (the section after): how the six automated checks block dependency contamination, blind-test leakage, and regression drift, and how `VERIFIED_TREE_SHA` pins a version once it passes.
* **Formalization and manuscript checks last**: how the 11 Lean modules, 100 theorems/lemmas, and 45 Rust anchors line up; `check_book_numbers.py` then ties the prose back to the original results tables.
* **The version chronology and self-check** close the chapter.

---

## 12.2 The Zone A / Zone B Purity Firewall and Dependency Inversion (Pragmatic DDD + DOD: Domain-Driven Design and Data-Oriented Design)

The full Cargo workspace (requiring Rust `1.78+`, `edition = "2021"`) comprises **6 crates**, with a **Zone A / Zone B firewall** drawn through the middle and guarded by automated gates:

```text
+---------------------------------------------------------------------------------------------------------------------------------+
|  Zone A: pure auditable physics core (strictly 0 external deps, #![forbid(unsafe_code)], no stdout/stderr I/O)                  |
|  ├── sim-core     : dimension types, partition constants (frozen constants vs. exploration targets), parameters, 104B .e8bin,   |
|  │                   solver Traits (Hermitian/Symmetric/Gemm/Svd)                                                               |
|  ├── sim-geom     : D6->H3 cut-and-project, flat zero-allocation Voronoi, SPD MetricSqrt (g=S^2),                               |
|  │                  Flat/Conformal/Diagonal/General DEC, purely intrinsic Layer 3 regge/                                        |
|  ├── sim-fields   : Wilson-Dirac (2V chiral halving), 4D photon caliper, pure Rust reference solver,                              |
|  │                  5-file zero-dependency sparse engine sparse/{mod,csr,lanczos,chebyshev,pcg}.rs                              |
|  └── sim-oracle   : two-loop RGE reference, exact (pi/4) proton decay, NuFIT 6.0,                                               |
|                     optional blind-test safe feature `blind-eval` (strictly off by default!)                                    |
+----------------------------------------------------------------+----------------------------------------------------------------+
                                                                 | dependency inversion (ComputeBackend Trait injection)
+----------------------------------------------------------------v----------------------------------------------------------------+
|  Zone B: declarative executor, bounded parallelism, precise hardware acceleration, 37 experiments and 29 Playground templates   |
|  ├── sim-search   : ComputeBackend, zero-dependency TOML parser, SuiteSpec (22-entry whitelist),                                |
|  │                  3 bounded thread pools, .e8ckpt, Accelerate FFI acceleration, .vtu export,                                  |
|  │                  suites/ (29 physics suite modules, covering all experiments from v0.5 -> v0.9.3)                            |
|  └── sim-cli      : thin-shell command line (run/list/doctor/inspect/export/smoke/blind-gate);                                  |
|                     the only legal workspace location enabling `sim-oracle/blind-eval`, with a SHA-256 fingerprint lock         |
+---------------------------------------------------------------------------------------------------------------------------------+
```

### 12.2.1 Safety and Dependency Whitelist Matrix for Each Crate

| Crate | Zone | `unsafe` permission | Internal crates allowed as dependencies | External crate and feature red lines |
| :--- | :---: | :---: | :--- | :--- |
| **`sim-core`** | Zone A | **`forbid`** | None | **Strictly `0` external dependencies (including `normal, dev, build`)** |
| **`sim-geom`** | Zone A | **`forbid`** | `sim-core` | **Strictly `0` external dependencies** |
| **`sim-fields`** | Zone A | **`forbid`** | `sim-core`, `sim-geom` | **Strictly `0` external dependencies** |
| **`sim-oracle`** | Zone A | **`forbid`** | `sim-core` | **Strictly `0` external dependencies**; defines `[features] blind-eval = []` (off by default) |
| **`sim-search`** | Zone B | `deny` (locally allowed only in the audited `accel/accelerate_ffi.rs`) | `sim-core`, `sim-geom`, `sim-fields`, `sim-oracle` (**strictly forbidden to enable `blind-eval`**) | Only `rayon` allowed; optional `accel-accelerate` (system framework, zero third-party crates) and the `accel-cusolver` skeleton |
| **`sim-cli`** | Zone B | `deny` | all workspace crates (**the only place in the entire repository legally enabling `sim-oracle/blind-eval`**) | Uses Rust `std` only (including a pure-Rust SHA-256 blind-test fingerprint lock) |

### 12.2.2 Trait-Based Dependency Inversion: How Do We Get Both Auditable Pure Rust and Full Native BLAS/LAPACK Speed?

The moment a scientific code plugs in a C/Fortran LAPACK accelerator library, its whole core is glued to `unsafe` FFI and platform dependence, and it will not compile on another machine.

The `e8-simulator` solution is clean and direct:
1. In Zone A, `sim-core` defines four purely mathematical traits: `HermitianEigensolver`, `SymmetricEigensolver`, `ComplexGemmEngine`, `ComplexSvdEngine`;
2. In Zone A, `sim-fields` provides 100% pure-Rust, zero-dependency golden reference implementations (Jacobi / QR / matrix multiplication), ensuring that **the whole system compiles directly and passes every test on any machine without BLAS (even in a future WebAssembly browser!)**;
3. In Zone B, `sim-search` uses the single unified factory `ComputeBackend::select()`; when `--features accel-accelerate` is enabled, it injects Apple's system-native `Accelerate` FP64 `zheevd_` / `dsyevd_` / `zgemm_` / `zgesdd_` (MRRR = Multiple Relatively Robust Representations, a high-precision symmetric-eigenvalue algorithm; permanently opt-in, with a robust divide-and-conquer default) seamlessly into the Zone A algorithms. Zone B has only one audited `unsafe` site, `src/accel/accelerate_ffi.rs`, annotated line by line with `// SAFETY:` invariants!

### 12.2.3 Code Hygiene and the Purely Additive Evolution Iron Rule

To keep the project from bloating out of control as versions accumulate, the constitution sets four hard quality red lines:
* **Single-file line-count red line**: Early modules were held strictly to `< 1,000` lines, and every module added in `v0.7`, `v0.8`, and `v0.9` must remain at **`< 750` lines** after `cargo fmt` (forcing a clean split of responsibilities, as when `cw8` was divided into `higgs_inputs` / `singlet_beta` / `singlet_rge` / `ewpo_sobol` / `sm_bsm_scan` / `fopt_potential` / `d6_fopt`).
* **No panics, no unexpected stdout/stderr printing in library code**: All library hot paths forbid `.unwrap()` / `.expect()` and `println!` / `eprintln!`; every numerical anomaly, dimension mismatch, or simplex degeneracy is returned as a typed error (`GeomError` / `FieldsError` / `SuiteError` / `ReggeError`).
* **First-class comparison meshes**: `MeshKind::{D6, CubicZ3, PoissonVoronoi}` variants are constructed through a unified interface (with deterministic seeds), so every experiment that claims a quasicrystal advantage has a fair comparison.
* **Zone A zero-breakage evolution record**:
  * `v0.6`, across all 15 experiments, added only 1 wrapper `snapshot_from_full_dec` to Zone A, purely additively;
  * `v0.7` added only 4 files `sim-geom::regge` to Zone A, purely additively (without changing a single line of the existing `lattice.rs` / `engine.rs`);
  * **`v0.8` in all three waves (7 modules), the `v0.9` public closing wave (2 modules), and `v0.9.2` (the 4D Lorentzian double line) all stayed at strictly 0 changed lines in Zone A; the `v0.9.3` `OP-MPS-01` diagnostic likewise keeps Zone A at 0 changed lines and adds no new templates!**

---

## 12.3 The High-Performance Base and the Unified Playground Experiment Logbook

### 12.3.1 Three Core Engineering Weapons
1. **Fully flat zero-allocation Voronoi (`sim-geom/src/lattice.rs`)**: Using the double-buffered `VoronoiScratch` + `FlatConvexPoly`, a CSR 3D spatial hash grid, AABB bounding-box rejection, the `!any_outside` zero-write early exit, and 5-interval `atan2`-free cap-face sorting, it achieves in pure safe Rust:
   * $V = 10{,}489$: `0.091 s`; $V = 14{,}281$: `0.120 s`; $V = 23{,}913$: `0.212 s`, with `voronoi_divergence_error < 1e-14`.
2. **Zone A zero-dependency sparse engine (`sim-fields/src/sparse/`)**: 5 files (`< 800` lines) covering `u32` CSR (`CsrReal` / `CsrComplex`), preconditioned Block Davidson / Thick-Restart Lanczos, a zero-allocation SoA Chebyshev real-time evolver, and warm-start Jacobi-PCG; 4 independent sparse-difference audit locks (`sparse_audit_locks.rs`) lock bit-for-bit consistency with the dense reference solution.
3. **Deterministic experiment logbook and zero-dependency 3D visualization**:
   * Each time an experiment runs through `sim-cli run --spec <toml> --out-dir <dir>`, the system automatically writes a complete reproducible package: `tables.txt` (measured data), `spec.snapshot.toml` (input-parameter snapshot), and `run_manifest.json` (containing `git_commit`, `spec_sha256`, `backend`, `wall_seconds`, and SHA-256 fingerprints of the output files);
   * `sim-search::vtu` uses only the standard library to write ParaView / PyVista-compatible ASCII XML UnstructuredGrid files (`.vtu` and time-series `.pvd`), accompanied by `scripts/viz_vtu.py`, which has no required dependencies (pure Python `stdlib` can print field-wide statistics; once `numpy/matplotlib` is installed, it automatically outputs 3D point-cloud color plots).

### 12.3.2 The 29 Thin-Wiring `.toml` Playgrounds (Zero Duplicated Physics Code)
`crates/sim-cli/src/playground.rs` strictly follows the "Thin Dispatch" principle — it contains **not a single line of physics formulas**; it only parses `experiments/*.toml` (the repository holds **29 templates**: 7 core + 11 `v0.6` + 4 `v0.7` + 3 `v0.8` + 2 `v0.9` + 2 `v0.9.2`, dispatched through `V06_SUITES`, the 22-entry suite-whitelist constant of the `v0.6` generation), directly calls the public functions of `sim_search::suites::*`, and formats the output. The complete quick-reference procedure for all 37 experiments and 29 templates will be listed in full in **Appendix A**.

---

## 12.4 The Six Automated Gates (`check_zone_a_zero_dep.sh`) and the `VERIFIED_TREE_SHA` Contract

Verbal promises alone do not maintain engineering quality. `e8-simulator` has written all constitutional rules into a single automated gate script, **`scripts/check_zone_a_zero_dep.sh`**, supporting a fast incremental development mode (`--delta <base>`), a static-only mode (`--static-only`), and a full sealing mode (`--full`):

| Gate | Name | Automated checks and safeguard purpose |
| :---: | :--- | :--- |
| **Gate 1** | **Zone A zero-external-dependency lock** | Runs `cargo tree --edges normal,dev,build` on `sim-core/geom/fields/oracle`; it fails immediately if any non-workspace external crate appears! |
| **Gate 2** | **Zone A strict no-`unsafe` lock** | Verifies that the root file of each of the four Zone A crates begins with `#![forbid(unsafe_code)]`, and scans the whole of Zone A for zero `unsafe` keywords. |
| **Gate 3** | **True blind-test compile-time isolation, fourfold lock** | Guards completely against Cargo Feature Unification: scans to confirm that only `sim-cli` may enable `sim-oracle/blind-eval`; independently runs `cargo check -p sim-search --all-targets` to ensure it compiles without `blind-eval`; runs `cargo test -p sim-oracle` without the feature; then confirms that the closed and opened configurations agree. |
| **Gate 4** | **Clean historical-isolation scan** | Statically scans all repository code, comments, documentation, and templates to ensure absolute isolation from identifiers of previously archived, unrelated old work, keeping the project boundary clean. |
| **Gate 5** | **Retracted-literature safeguards + Zone A no-printing lock** | Locks the early benchmark [P5] to the current `v2.0.1` (DOI `10.5281/zenodo.24791749`), intercepts any misquotation of retracted old-version numbers, and scans Zone A for zero `println!`/`eprintln!`. |
| **Gate 6** | **Quality and whole-workspace regression locks** | In order, forces passing of `cargo fmt --check`, `RUSTDOCFLAGS=-D warnings cargo doc`, `cargo test --doc`, `cargo clippy --workspace --all-targets -D warnings` (0 warnings), and the whole-workspace test suite (including the **25 centralized numerical audit locks** `numerical_audit_locks.rs`, 4 sparse-difference locks, all suite unit locks, and `sim-cli --test tools`)! |

**The `VERIFIED_TREE_SHA` single-verification contract**:
Every time `--full` passes 6/6 green, the script prints the unforgeable fingerprint `VERIFIED_TREE_SHA = git rev-parse HEAD^{tree}` of the current Git tree snapshot and records it permanently in the annotated tags (`sim-v0.1.0–sim-v0.5.0, sim-v0.6.0` $\to$ `sim-v0.7.0` $\to$ `sim-v0.8.0` $\to$ `sim-v0.9.0` $\to$ `sim-v0.9.2` $\to$ `sim-v0.9.3`) and in `docs/sim/CHANGELOG.md`. Anyone who checks the tree fingerprint can be 100% certain that the source code in hand is the original version that passed all six gates!

---

## 12.5 Lean 4.36.0 Formal Verification: 11 Modules, 100 Theorems, and 45 Rust Anchors

This is the signature design of `e8-simulator`, the one that most impresses formal-verification researchers and theoretical physicists: in `lean/E8Simulator/` we built, with **`leanprover/lean4:v4.36.0`**, a machine-proof library of **11 independent modules, 100 theorem/lemma declarations, and 45 Rust anchor markers (corresponding to 43 distinct theorem names)**.

### 12.5.1 Why Deliberately Zero Mathlib, Zero `sorry`, Zero `native_decide`?

Many developers seeing our Lean files for the first time wonder: "*Why not import Mathlib and write proofs using the real numbers `Real`, instead of deliberately using only `Std` and pure-integer polynomials?*"

Three carefully weighed engineering and mathematical reasons underlie this:
1. **Very fast compilation and zero dependency lock-in**: Free of Mathlib, with its millions of lines and tens of minutes of compilation, a clean `lake build` from scratch takes only seconds, fully aligned with the Zone A zero-dependency philosophy!
2. **Eliminating the circular argument of "using floating point to prove floating point," and closing the `native_decide` compiler-trust loophole**:
   * Our proofs deliberately forbid `sorry`, `admit`, custom `axiom`, and `native_decide`, the last of which hands computation to an unverified compiler;
   * Instead, we clear denominators in the key physical equations and use algebraic constraints such as $c^2 + s^2 = 1$ to turn them into **pure-integer polynomial identities**, from which Lean 4's built-in `decide` and `grind` tactics produce ironclad proofs that rely only on the three standard foundational axioms (`propext`, `Classical.choice`, `Quot.sound`)!
3. **1-to-1 source anchoring against drift (`scripts/check_lean_anchors.sh`)**:
   If a proof is written in file A and the code in file B, then after half a year the two will have drifted apart. So directly above each protected Rust physics expression we place an exact comment anchor:
   ```rust
   // Lean4-Anchor: E8Simulator.RadionConformal.conformal_xi_six_eliminates_ghost_factor
   ```
   The automated script `scripts/check_lean_anchors.sh` does the following on every run: (1) statically confirms 0 `sorry/admit/axiom/native_decide`; (2) dynamically runs `#print axioms` through `CheckAxioms.lean` to confirm **0 `sorryAx` / 0 `ofReduceBool` / 0 `trustCompiler`**; (3) cross-checks every `// Lean4-Anchor:` in the repository's Rust code against the compiled Lean theorem names for an **exact 1-to-1 match**!

### 12.5.2 Overview Table of All 11 Modules, 100 Theorems, and 45 Rust Anchors (a plain-language index of every theorem is in Appendix C)

| # | Lean 4 module | Introduced in | Core physical and mathematical structure locked | Theorems/lemmas |
| :---: | :--- | :---: | :--- | ---: |
| **1** | `HarmonicTower.lean` | `v0.5` | 3D double-wall harmonic-tower degeneracy $(n+1)(n+2)/2$ and the integer tower invariant linking the double-wall 3D harmonic frequency tower to the two-loop RGE (`C-2`) | 5 |
| **2** | `ChiralHalving.lean` | `v0.5` | $4V \to 2V$ chiral-block off-diagonal transformation and the $H_W^2 = \mathrm{diag}(A^\dagger A, A A^\dagger)$ spectral duality | 24 |
| **3** | `PisotPeriodicity.lean` | `v0.5` | $D_6$ parity conservation, invertibility of the golden dilation $M_\phi \in GL(6,\mathbb{Z})$, and orthogonal-norm conservation | 10 |
| **4** | `MetricRuler.lean` | `v0.5` | SPD square-root covariance, conformal DEC scaling laws, and the **dual-dimension discrete Weyl identity** (handling $\xi_4 = \frac{1}{6}$ and $\xi_3 = \frac{1}{8}$ at once) | 10 |
| **5** | `GroupRepresentations.lean` | `v0.5` | $O/I/2O/2I$ conjugacy-class sum-of-squares, $I_h$ forbidding $2p$–$1f$ mixing, and the six-dimensional $j = 5/2$ irreducibility of $2I$ | 11 |
| **6** | `MonopoleGauge.lean` | `v0.5` | Dirac magnetic-monopole $U(1)$ gauge equivalence and the topological condition for integer magnetic-charge string invisibility | 5 |
| **7** | `QuantumGravity.lean` | `v0.6` | Exact cancellation of the BMV semiclassical phase vs. survival of quantum entanglement, the Williamson positive-definiteness discriminant, the $\psi_c^* = \frac{5}{4}$ global peak, and spin-$2$ $45^\circ$ helicity | 19 |
| **8** | `ReggeGeometry.lean` | `v0.7` | Regular tetrahedron $\det(2G) = 4$, Schläfli symmetry determinant, double-wall characteristic polynomial, and the **exact Whitney tetrahedral $\mathrm{curl}(\mathrm{grad}) \equiv 0$** | 4 |
| **9** | `HiggsSinglet.lean` | `v0.8` | Convention I trace/determinant, Cauchy interlacing sign law (locking the `95 GeV` negative shift), $\kappa_\lambda$ with exact $m_\sigma^2$ cancellation, the $O(5)$ two-loop `26 / -348`, and the unitarity eigenvalues `7, 2` | 4 |
| **10** | `RadionConformal.lean` | `v0.9` | **Exact ghost elimination at $\xi = \frac{1}{6}$ ($Z^2 = 1$)**, cleared-denominator determinant, the QCD/QED trace-anomaly low-energy lock `23 / -80`, and the higher-dimensional normalization $2(d_\perp+2)N = d_\perp D$ | 4 |
| **11** | `LorentzianChord.lean` | `v0.9.2` | Bianchi IX Taub potential non-negativity, DeWitt symplectic Wronskian conservation, Halliwell saddle-point quartic factorization, and **Lefschetz thimble phase invariance** | 4 |

The theorem/lemma counts of the 11 modules sum to **100**. The 45 Rust anchor markers found by `scripts/check_lean_anchors.sh` correspond to **43** distinct theorem names: `E8Simulator.QuantumGravity.pure_gaussian_symplectic_similarity` and `E8Simulator.ChiralHalving.caliper_gamma4_diag_and_beta_offdiag` are each anchored twice, while the other 41 appear once each.

---

## 12.6 The Manual Itself Has Automatic Checks: `mdBook` + `check_book_numbers.py`

To keep this `e8-simulator` manual from ever becoming a stale document where "the code changed but the book still prints the old numbers," we have also installed a set of automated quality tripwires for the manuscript itself (located in `docs/book/` and `scripts/`):

1. **`mdBook` e-book build (`docs/book/book.toml`)**: With `language = "en" (or "zh-TW" for the Traditional Chinese edition)` and `mathjax-support = true`, one `mdbook build docs/book` compiles all 12 main chapters, 3 standalone companion chapters, and 4 appendices into a static website with instant full-text search and LaTeX math rendering.
2. **Automated numerical-consistency tripwire (`scripts/check_book_numbers.py`)**:
   * **Single source of truth**: Automatically loads the 28 `results/*/tables.txt` files across the repository and 225 Rust `pub const f64` physical constants;
   * **Dual-syntax scanning**: Parses ordinary decimals, scientific notation (`3.23e-19`), and LaTeX scientific notation (`3.23\times 10^{-19}`) in the manuscript, skipping fenced code blocks and low-precision integers, and checks the magnitudes against them with a relative error $\le 0.5\%$;
   * **One-click strict mode (`scripts/build_book.sh --strict`)**: If any measured number in the book has a mistyped digit (and is not in `docs/book/number_whitelist.txt` or exempted by an inline num-ok HTML comment), the script immediately aborts the build with a nonzero exit code!
3. **Engineering boundaries (tripwires are not formal proofs)**:
   * Lean 4 proves **exact algebraic/topological identities**; it does not guarantee that IEEE-754 floating-point rounding will not overflow — that is covered by the 25 centralized Rust numerical audit locks and hundreds of suite unit tests;
   * `check_book_numbers.py` is an efficient **transcription-error tripwire** (it compares magnitudes across repository tables while ignoring signs, and cannot replace a physics reviewer's checks on units and physical conventions), but combined with our five-stage writing discipline it greatly reduces manuscript typos!

---

## 12.7 Development History and Version Chronology (v0.1 → v0.9.3)

The book's content grew step by step with the versions: first the foundation of discrete geometry and the four-rung quantum ladder, then Standard Model high-energy phenomenology, and finally 4D Lorentzian quantum gravity. The table below collects the development waves of every version in one place (when version numbers such as `v0.8` or `v0.9.2` appear in the prose, they refer to the milestones in this table; the prose is primarily physical narrative, while Appendix A and some code-reference tables still retain the original work-package labels (such as `v0.8-W1`) for traceability):

| Version | Main content (physics and engineering) | Representative experiments / codes | Corresponding chapters |
| :--- | :--- | :--- | :--- |
| `v0.1`–`v0.5` | Two-layer scale-free regulator (Layers 1–2) and the four-rung quantum ladder (Q1–Q4a/b); the first three mathematical engines (DEC, sparse spectral evolution, and Gaussian symplectic geometry); Lean 4 foundational 6 modules | `C-1`, `C-2`, `C-3`, `M-1`, `G-1`–`G-3`, `H-1A`, `H-1B`, `S-1`, `QG-1`, `QG-2A` | Chapters 1–8 |
| `v0.6` | Advanced suites: Meissner screening, hedgehog magnetic monopole, Callias topological zero mode, spin-2 graviton, 1D WDW quantum bounce, BMV gravitational entanglement; Lean adds `QuantumGravity.lean` | `A-1`–`A-8`, `B-1`–`B-7` | Chapters 5–8 |
| `v0.7` | Layer 3 intrinsic dynamical Regge and the four open hard walls (Hard Walls 1–4): dynamical double wall, chiral CP quench, frequency-tower RGE, one-loop Collins; Lean adds `ReggeGeometry.lean` | `QG-3A`, `QG-3B` | Chapters 4, 7, 11 |
| `v0.8` | Route A: renormalizable fundamental real scalar singlet — two-loop RGE and the IR experimental constraints, s-wave unitarity, 3D Sobol and 1-loop EWPO, direct LHC $hh/ZZ$ and the 3D $D_6$ electroweak bubble wall; Lean adds `HiggsSinglet.lean` | Two-loop singlet RGE / validation scan / electroweak phase-transition suites | Chapter 9 |
| `v0.8.1` (refinement patch) | Recalculation of the LZ nucleon reduced mass and the CERN YR4 heavy-Higgs table; does not change the `sim-v0.8.0` tag; updates the Chapter 9 truth values and No-Go verdicts | — | Chapter 9 |
| `v0.9` (`v0.9.1` refinement) | Route B: the trace-anomaly spectral scalpel and geometric-frequency acoustic universe of the warped gravitational-shadow Radion (spectral-dimension flow, double-wall Gaussian filtering); Lean adds `RadionConformal.lean` | Trace-anomaly spectrum / acoustic-universe suites | Chapter 10 |
| `v0.9.2` | 4D Lorentzian dual-track quantum gravity: canonical WDW coupled chord (`QG-4A`) × zero-Wick-rotation Picard–Lefschetz complex thimble (`QG-4B`), complementary on the two tracks (the 4-DOF canonical chord and the 1-DOF isotropic complex thimble each satisfy their corresponding WDW equation, `res_WDW <= 1.716e-9`); Lean adds `LorentzianChord.lean` (11 modules, 100 theorems, 45 anchors) | `QG-4A`, `QG-4B` | Chapter 8 · Continuation |
| `v0.9.3` | Route A $M_{\mathrm{PS}}$ parent-group ancestry diagnostic: the `OP-MPS-01` two-loop RGE audit (`O(5)` best gap `0.03375`–`0.05216`, trans-Planckian solutions excluded); no new Lean modules (stays at 11 modules / 45 anchors), no new indexed experiments (37) | `OP-MPS-01` | Chapter 10 · Continuation (`CH10B`), Chapter 11 |

---

## 12.8 Self-Check After Reading This Chapter

1. **Why does Zone A strictly keep 0 external dependencies and `#![forbid(unsafe_code)]`, yet still enjoy hardware acceleration?** — Through trait-based dependency inversion in `sim-core`, the optional `Accelerate` FFI is isolated in Zone B's single audited file `accelerate_ffi.rs`, keeping the core physics engine forever pure, free of supply-chain risk, and compilable across platforms.
2. **In the six automated gates, what exactly does Gate 3's "anti-Feature-Unification" prevent?** — It prevents Cargo from accidentally spreading `sim-oracle/blind-eval` to `sim-search` when compiling the whole workspace, ensuring that all physics search algorithms literally "cannot see" the blind-test target values at compile time.
3. **Why does Lean 4 choose zero Mathlib, pure-integer polynomials, and zero `native_decide`?** — It buys second-scale compilation and zero external dependencies, and ensures that every physical algebraic lock (such as discrete Weyl, Whitney $\mathrm{curl}(\mathrm{grad})\equiv 0$, the $\kappa_\lambda$ cancellation, and $Z^2 \equiv 1$) depends only on Lean's minimal foundational axioms and is permanently locked 1-to-1 to the Rust code through `// Lean4-Anchor:`.

> **Closing of Part V and preview of the four hands-on appendices**: Congratulations on finishing all **twelve main chapters and three standalone companion chapters** of *Regulators, Wavefunctions, and the Geometric-Frequency Universe: A Complete Mathematical and Physical Manual with Machine-Checked Algebraic Invariants in Lean 4 for `e8-simulator`*! The final four tool appendices will put the whole simulator in your hands:
> * **Appendix A**: One-click operating manual for the 37 experiments and 29 `.toml` files, plus a 3D `.vtu` rendering guide;
> * **Appendix B**: Master tables of the book's notation, physical constants, the frozen-benchmark versus exploratory-candidate-target partition, and Convention I conversions;
> * **Appendix C**: Lean 4.36.0 formalization index — 11 modules, 100 theorems, and 45 Rust anchors;
> * **Appendix D**: The 15 questions most often put to us by computational physics, high-energy phenomenology, quantum gravity, and the open-source community!

---


# Appendix A: A One-Click Cookbook for 37 Experiments and 29 `.toml` Templates, with a 3D `.vtu` Rendering Guide

> **Purpose of this appendix**: The twelve chapters and three supplementary chapters have already set out the simulator's physics, its unified mathematical language, the four-rung quantum ladder, and its engineering constitution. This appendix is a hands-on manual: whether you are an open-source enthusiast cloning the repository for the first time or a reviewer who wants to check a particular measured table entry by entry, the commands on this page let you reproduce all **37 experiments**, **29 Playground `.toml` templates**, **3D `.vtu` visualizations**, the six automated gates, and the Lean 4 verification. (The OP-MPS-01 diagnostic is not counted in the 37-item index; see A.3, Group 6.)

---

## A.1 Environment Requirements and the 2-Minute Quickstart

### 1. Minimum Environment Requirements
* **Rust toolchain**: `rustc 1.78+` (2021 edition; a standard `rustup` install is enough); **the 4 core Zone A crates have zero external dependencies, so the entire workspace compiles and passes the full test suite without installing C, Fortran, or LAPACK!**
* **Optional hardware acceleration (macOS Apple Silicon / Intel)**: enabling `--features sim-search/accel-accelerate` uses the system-native `Accelerate` framework directly (zero third-party crates), speeding up large-scale eigendecompositions and double-wall scans by $5\text{--}20\times$.
* **Optional 3D visualization**: `python3` (the pure `stdlib` alone can print field-wide statistics for a `.vtu` file; installing `numpy` + `matplotlib` produces colored 3D point-cloud PNGs directly; or open high-resolution volume renderings and `.pvd` time animations in the free, open-source **ParaView** / **PyVista**).
* **Optional formal verification**: `leanprover/lean4:v4.36.0` (zero Mathlib; a clean compile takes only seconds) .

### 2. Get Started with the Playground in Three Commands

```bash
# 1. Check the local environment, hardware backend, and toolchain health
cargo run --release -p sim-cli -- doctor

# 2. List all 29 one-click .toml templates
cargo run --release -p sim-cli -- list

# 3. Pick two representative experiments and run them to get results and lab notebooks (each run < 1 second!)
cargo run --release -p sim-cli -- run --spec experiments/w9_radion_spectrum.toml --out-dir /tmp/e8_radion
cargo run --release -p sim-cli -- run --spec experiments/w8_d6_fopt.toml --out-dir /tmp/e8_fopt
```

After each `sim-cli run` finishes, the output directory (for example `/tmp/e8_radion/`) automatically contains a **complete reproducible lab-notebook packet**:
* `tables.txt`: formatted table of measured values;
* `spec.snapshot.toml`: snapshot of the full input specification used for this run;
* `run_manifest.json`: contains `git_commit`, `spec_sha256`, `backend`, `wall_seconds`, and SHA-256 fingerprints of every output file.

---

## A.2 Quick Reference for All `sim-cli` Subcommands

| Subcommand | Example syntax | Function and use cases |
| :--- | :--- | :--- |
| **`list`** | `sim-cli list` | Lists all **29** official `.toml` templates under `experiments/` and their suite categories |
| **`doctor`** | `sim-cli doctor` | Displays the workspace version (`0.9.3`), the active linear-algebra backend (PureRust / Accelerate), and system diagnostics |
| **`run`** | `sim-cli run --spec <toml> --out-dir <dir> [--export-vtu]` | Executes the specified template via thin dispatch on its `[experiment] kind` and writes a lab notebook; `w4_spin2_graviton` and others support `--export-vtu` |
| **`inspect`** | `sim-cli inspect <file.e8bin>` | Inspects the contents of the 104-byte binary experiment record file `.e8bin` |
| **`export`** | `sim-cli export --format vtu ...` | Exports computed fields as standard ASCII XML UnstructuredGrid (`.vtu`) for ParaView rendering |
| **`smoke`** | `sim-cli smoke` | Runs a quick end-to-end smoke test of the workspace |
| **`verify-blind-fingerprint`** | `sim-cli verify-blind-fingerprint` | **The only legitimate entry point in the entire repository for opening `sim-oracle/blind-eval`**, using pure-Rust SHA-256 to verify the 2027 blind-test vault fingerprint (see Chapter 11, §11.4.2) |

> **Playground thin dispatch vs. full reruns of long tables (a distinction that matters in practice)**:
> * `sim-cli run --spec experiments/w*.toml` goes through the **lightweight, thin dispatch** in `playground.rs` (typically `< 1 s`), which is suitable for quick exploration, interface acceptance checks, and inspecting the core representative rows;
> * To **regenerate every large table in full from scratch** (for example the 160-row dynamic double-wall full table, the 8192-point Sobol full table, or all four full tables of the Radion spectrum), call the corresponding `cargo run --release -p sim-search --example <example_name>` directly (the master table below marks each one)!

---

## A.3 Complete Operations Table for All 29 `.toml` Templates × 37 Experiments (Plus the OP-MPS-01 Diagnostic)

> This table groups experiments by physics task rather than by version wave; version milestones are collected in Chapter 12, §12.7; raw row-by-row output still lives under the corresponding directories in results/ (directory names keep the development codes), and each row's example command produces `tables.txt`.

### Group 1: Core Foundation and Mathematical Engine (10 Experiments / 7 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder / regulator | Playground `.toml` template (`experiments/`) | Full long-table command / key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **1** | **`C-1`** 4D photon caliper and Pisot lock (CH03, CH07) | L1 + Q3 | `c1_smooth_window_v1_1.toml`<br>`c1_wide_window_v1.toml` | `M_gamma < 1e-12`; $c_{\mathrm{EM}}^2(0.80) = c_{\mathrm{EM}}^2(0.80\phi) = 0.997845$ |
| **2** | **`C-2`** Double-wall 3D harmonic frequency tower and RGE (CH07) | L1 + Q3 | `c2_harmonic_rge.toml` | static `R_wall* = 200.121973 / 79.378490 l_P`, $\omega_{\log} = 13.057005$ |
| **3** | **`C-3` / `C-3b`** $3d/1f$ nuclear orbitals (CH03, CH05) | L1 + Q1 | `c3_dwave.toml` | `D6` $3d$ zero splitting at a single center (`< 1e-12`) vs. the spurious `Z^3` splitting `0.109`; `.vtu`: `c3.vtu` |
| **4** | **`M-1`** Dirac magnetic monopole and the $2I$ sextet (CH05) | L1 + Q1 | `m1_monopole.toml` | Dirac-string invisibility at integer magnetic charge `< 1e-13`; $n_D = 5$ `D6` sixfold multiplet `< 1e-12` vs. `Z^3` `2+4` |
| **5** | **`G-1` / `G-2`** Uniform SPD strain and weak tidal probes (CH03) | L1 + Q1 | `g1_g2_tidal.toml` | linear tidal slope error `< 1%` over $\epsilon \in [10^{-6}, 10^{-3}]$ |
| **6** | **`G-3`** Newtonian self-gravitating boson star and sparse ground state (CH06) | L1 + Q2 | `g3_self_gravity.toml` | self-gravitating star at $R_{\mathrm{int}} = 15$ ($V = 14{,}281$) and `g3.vtu` |
| **7** | **`H-1A`** Relativistic collapse and Higgs-repulsion rescue (CH06) | L2 + Q2 | *(covered by `w3_collapse_phase.toml` and unit locks)* | collapse at `r_rms < 0.2` $\to$ Higgs rescue rebound to `r_rms > 1.5` |
| **8** | **`H-1B`** 4D / 3D dual-dimension discrete Weyl and the `PS-3` UV lock (CH03, CH06) | L2 + Q2 | *(covered by `numerical_audit_locks` and the `H-1B` suite)* | 4D `2.622e-15` / 3D `5.815e-15`; $\lambda_h^{\mathrm{PS3}} \in [0.455237, 0.606983]$ |
| **9** | **`S-1`** 3D quasicrystal real-time wavepacket light cone (CH02, CH05) | L1 + Q1 | *(covered by `sparse_audit_locks` and `cs1_resonance_lightcone`)* | 128 outward steps plus 128 return steps, Chebyshev time reversal `< 1e-12`, $8\times$ isotropy advantage |
| **10** | **`QG-1` / `QG-2A`** Symplectic spectral area law and BMV gravitational entanglement (CH07, CH08) | L1 + Q3/Q4a | *(covered by `cqg_quantum_gravity` and audit locks)* | global purity `< 1e-11`; BMV $\mathcal{C}_{\mathrm{QG}} = 1.000$ vs. $\mathcal{C}_{\mathrm{SC}} \equiv 0$ |

---

### Group 2: Quantum Dynamics and Gauge Topology (15 Experiments / 11 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` (`experiments/`) | Full long-table `--example` name and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **11** | **`A-6`** Weak-field Zeeman quantum magnetometer (CH05) | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`: `D6` equal spacing of the five lines `0.002%`, `span/(4B) = 0.6597` |
| **12** | **`B-1`** Bulk-phase $C\text{-}3b$ ten-thousand-point test (CH05) | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`: $L=3.0$ ($V=10{,}353$) `D6` `4.0543e-3` beats `Z^3` by $22.9\sigma$ |
| **13** | **`A-8`** Magnetic-monopole 3D wavepacket scattering animation (CH05) | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`: deflection `-0.157586`, time-reversal error `2.33e-15`, 5-frame `.vtu`/`.pvd` |
| **14** | **`B-7`** Complex-conjugate time reversal ($\psi \to \psi^*$) and discrete probability-current flip (CH05) | Q1 | `w1_zeeman.toml` | `cw1_zeeman_wavepacket`: `J± = ∓1.695780372`, `r0: 2.490964 -> 2.005177` |
| **15** | **`A-1`** $U(1)$ Meissner screening and the Type-II Higgs (CH06) | Q2 | `w2_gauge_higgs.toml` | `cw2_gauge_monopole_portal`: signed projection tracks the spherical analytic solution, gauge residual $\le 4.44\times 10^{-16}$ |
| **16** | **`A-7`** True $604/606$ double-wall single-point portal (CH05, CH07) | Q1 + Q3 | `w2_gauge_higgs.toml` | `cw2_gauge_monopole_portal`: `S_full < 5e-11`, Dirac-string invisibility at $n_D=2$ vs. $n_D=0.5$ `> 1e-4` |
| **17** | **`A-4`** $SU(2)$ quaternionic hedgehog magnetic monopole (CH06) | Q2 | `w2_su2_monopole.toml` | `cw2_su2_monopole`: BPS `E_total = 11.599`, gauge residual `1.78e-15`, `.vtu`: `m2_hedgehog.vtu` |
| **18** | **`A-5`** True $8V$ Wilson–Callias topological zero mode (CH05) | Q1 | `w2_jackiw_rebbi.toml` | `cw2_jackiw_rebbi`: `1+3+3+1` spectrum, `E0 = -5.2076e-2`, singlet `0.9995`, chirality `-0.999` |
| **19** | **`B-5`** 3D double-wall cavity, AB flux loop, and 16 fixed points (CH05, CH07) | Q1 + Q3 | `w3_double_wall.toml` | `cw3_double_wall`: $\gamma=10^{-6}$ `2.27e-11`, AB cosine law `0.49992` |
| **20** | **`B-3`** Bidirectional varying-coefficient gravity and the modular first law (CH06, CH07) | Q2 + Q3 | `w3_self_consistent_qg.toml` | `cw3_self_consistent_qg`: $\eta_c \in (0.15, 0.20)$, $\psi_c^*=5/4$, modular first law `9.5e-9..2.3e-6` |
| **21** | **`B-2`** $R=18$ ten-thousand-point Virial and collapse phase diagram (CH06) | Q2 | `w3_collapse_phase.toml` | `cw3_collapse_phase`: $V=23{,}913$ Virial `0.994782`, $\alpha_c(g)$ and $\lambda_c/\psi_c^6$ |
| **22** | **`B-6`** `C-1` smooth and random window probes (CH07) | Q3 | `w3_c1_window_probe.toml` | `cw3_c1_window_probe`: deterministic No-Go vs. random ensemble lowering DSI `6.11% -> 1.77%` |
| **23** | **`A-2`** $5V$ spin-$2$ graviton and same-mesh speed-of-light lock (CH06) | Q2 | `w4_spin2_graviton.toml` | `cw4_spin2_graviton` (supports `--export-vtu`): $c_{\mathrm{GW}}^2 = 0.934989$ vs $c_{\mathrm{EM}}^2 = 0.963872$, `.vtu`: `qg2b_gw_wavepacket.vtu` |
| **24** | **`A-3`** Zero-point-energy diagnostic and WDW quantum bounce (CH08) | Q4b | `w4_quantum_bounce.toml` | `cw4_quantum_bounce`: bare zero-point energy `355.77 -> 88.94`; WDW `R_bounce = 1.646624 > a_p = 0.261221` |
| **25** | **`B-4`** Black-hole area law at adaptive Planck spacing (CH07) | Q3 | `w4_adaptive_horizon.toml` | `cw4_adaptive_horizon`: slope `0.027237` (`R^2 = 0.990768`), black-hole horizon `psi_H = 2.198657` |

---

### Group 3: Layer 3 Intrinsic Regge and the Four Century-Scale Hard Walls (5 Experiments / 4 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` (`experiments/`) | Full long-table `--example` name and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **26** | **`QG-3A`** 3D Euclidean Regge $+ R^2$ dynamical HMC (CH04, CH08) | L3 + Q4c | `w7_regge_hmc.toml` | `cw5_regge_ensemble`: 5-cell, 9-negative-mode saddle vs. stable basin `sd_eq = 0.9397..1.0190`, $3V_{\mathrm{deep}}$ zero mode |
| **27** | **Hard Wall 1** Dynamically coupled double wall and discrete Csáki (CH05, CH11) | L3 + Q1 | `w7_double_wall_regge.toml` | `cw6_dynamic_double_wall`: 5-cell `eta = 0.120678` vs `0.893657`; $D_6$ `p_L_gs: 0.998658 -> 0.001356` |
| **28** | **Hard Wall 2** True $16V$ $D_6$ double-wall chiral CP quench (CH05, CH11) | Q1 | `w7_chiral_quench.toml` | `cw6_dynamic_double_wall`: `chi_tot(±pi/2) = ∓0.470549`, time-reversal error `1.626e-14`, sign-flipped Yukawa `0.0276` |
| **29** | **Hard Wall 3** 160-row dynamic double-wall frequency-tower RGE (CH07, CH11) | Q3 | `w7_collins_and_tower.toml` | `cw7_regge_collins_and_tower`: $\rho=6.356$ crosses PSI/ILL, zero Landau poles, carves out two UV islands |
| **30** | **Hard Wall 4 / `QG-3B`** Dynamical Regge one-loop Collins (CH04, CH07) | L3 + Q3 | `w7_collins_and_tower.toml` | `cw7_regge_collins_and_tower`: de Rham `3.288975e-15 / 3.227196e-19`, quadratic scaling `4.000000` |

---

### Group 4: Route A and Route B—Higgs Singlet, Gravitational Shadow, and the Acoustic Universe (5 Experiments / 5 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` (`experiments/`) | Full long-table `--example` name and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **31** | **Two-loop $SM + \sigma + N_R$ RGE and the IR experimental constraints** (CH09) | Q3 | `w8_singlet_rge.toml` | `cw8_singlet_rge`: pure SM `mu_inst = 2.684523e10 GeV`, $O(5)$ residual $\le 4.441\times 10^{-16}$ |
| **32** | **$s$-wave unitarity, 3D Sobol, and 1-loop EWPO** (CH09) | Q3 | `w8_sm_bsm_scan.toml` | `cw8_sm_bsm_scan`: two-island all-green fraction `0.5249%`, razor corridor, $M_{\mathrm{PS}}$ critical line $m_t^{\max}(\alpha_s)$ |
| **33** | **Direct LHC $hh/ZZ$ and 3D $D_6$ electroweak bubble walls** (CH06, CH09) | Q3 $\to$ Q2 | `w8_d6_fopt.toml` | `cw8_d6_fopt`: excludes `95/500 GeV`; 1D Derrick `1.00022`; 3D $D_6$ bubble wall (multi-orbit diagnostics and `.vtu` in CH09 §9.4.3) |
| **34** | **Radion trace-anomaly spectral scalpel vs. the 2026 LHC** (CH10) | Q3 (EFT) | `w9_radion_spectrum.toml` | `cw9_radion_and_acoustic`: $\xi=1/6$ `BR(jj) = 0.969348`, $\Lambda_\phi^{\min} = 1.076686\,\mathrm{TeV}$ |
| **35** | **Spectral-dimension flow and 3D $D_6$ double-wall Gaussian filtering** (CH10) | Q1 + Q3 | `w9_acoustic_universe.toml` | `cw9_radion_and_acoustic`: $d_s: 4.000000 \to 6.321107 \to 0.013911$; `nu_eff = 7.590757`; `R_wall_pure = 0` |

---

### Group 5: 4D Lorentzian Dual-Track Quantum Gravity (2 Experiments / 2 `.toml` Files)

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` (`experiments/`) | Full long-table `--example` name and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **36** | **`QG-4A`** Symmetry-reduced 4D Lorentzian Mixmaster WDW coupled chord (CH08B) | Q4b+ | `w10_lorentzian_wdw_chord.toml` | `cw10_lorentzian_4d_qg`: `a_bounce = 0.24003058`, `Q_DW_drift = 1.155e-14`, `E0 = 13.655673` |
| **37** | **`QG-4B`** True-Lorentzian Picard–Lefschetz complex thimble (CH08B) | Q4d | `w10_lefschetz_thimble.toml` | `cw10_lorentzian_4d_qg`: `max res_WDW = 1.716e-9`, phase residual `4.441e-15..8.882e-15`, `G_L(q0=0,q1=6) = 2.399e-3 + 7.280e-4 i` |

### Group 6: Additional Diagnostic OP-MPS-01 (1 Diagnostic / No `.toml`; Not Counted in the 37-Item Index)

> This group is not a new indexed experiment (the 37-item index, the 29 templates, and the 25 centralized audit locks all remain unchanged). It is a two-loop RGE diagnostic added specifically for Route A's $M_{\mathrm{PS}}$ parent-group common-ancestry conjecture; invoke the example directly, and its output is written to `results/w8_4_mps_o5_probe/tables.txt`.

| No. | Experiment name and corresponding chapter | Quantum ladder | Playground `.toml` | Full long-table command and key outputs |
| :---: | :--- | :---: | :--- | :--- |
| **Diagnostic** | **`OP-MPS-01`** $M_{\mathrm{PS}} = 1.11\times10^{11}\,\mathrm{GeV}$ parent-group convergence and $O(5)$ gap audit (CH10B, CH11) | Q3 | *(no `.toml`; call the example directly)* | `cargo run --release -p sim-search --example cw8_mps_o5_probe`: `Neg-1000 r_flat = 0.705303700`; best `rel_spread_O5` `0.03375`–`0.05216`; the trans-Planckian global solution is marked excluded; includes 1 fast lock `op_mps_01_r_flat_and_o5_gap_lock` |

---

## A.4 Hands-On Guide to 3D `.vtu` / `.pvd` Visualization Rendering

The repository produces standard VTK ASCII XML UnstructuredGrid files under `results/vtu/` (drag them directly into **ParaView**, or inspect them with the bundled `scripts/viz_vtu.py`):

```bash
# 1. Pure Python standard-library mode (zero external dependencies): print the vertex count, edge count, and the min / max / mean of each physical field
python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu

# 2. If numpy + matplotlib are installed locally: produce a high-resolution colored 3D point cloud (PNG) in one command
python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu \
  --field wall_energy_density --out /tmp/d6_fopt_bubble.png
```

**The four signature 3D assets we recommend rendering first**:
1. **`results/vtu/w8_fopt_bubble_d6.vtu`**: the early-universe 3D $D_6$ electroweak phase-transition two-field bubble wall (recommended fields: `wall_energy_density`, `h_field`, `s_field`);
2. **`results/vtu/m2_hedgehog.vtu`**: the non-Abelian $SU(2)$ singularity-free hedgehog magnetic monopole (its amplitude vanishes naturally at the center, and the outer shell radiates spherically symmetrically);
3. **`results/vtu/qg2b_gw_wavepacket.vtu`**: the 3D propagating field of a $5V$ spin-$2$ quadrupole tensor gravitational wavepacket on the $D_6$ quasicrystal;
4. **`results/vtu/c3.vtu` and `g3.vtu`**: $3d$ four-leaf-clover nuclear orbital lobes and the ten-thousand-point self-gravitating boson-star density field (plus the 5-frame `.pvd` animation sequence of the `A-8` magnetic-monopole wavepacket).

---

## A.5 Complete Audit, Test, Lean 4, and Handbook Auto-Verification Commands

If you have modified code, added an experiment, or simply want to confirm for yourself that the whole repository is as green as this book says, run the four final verification commands below:

```bash
# 1. Run all 25 centralized numerical audit locks (recommended: enable accelerate on Apple Silicon; all pass in about 10 seconds!)
cargo test --release -p sim-search --features accel-accelerate --test numerical_audit_locks

# 2. Run all 11 Lean 4.36.0 modules, 100 theorems, and 45 Rust anchor checks (verify 0 sorryAx / 0 native_decide)
bash scripts/check_lean_anchors.sh

# 3. Run the full six automated gates (full Gate 1–6 scan, printing the unforgeable VERIFIED_TREE_SHA)
bash scripts/check_zone_a_zero_dep.sh --full

# 4. Verify that every number in this handbook is 100% synchronized with results/*/tables.txt and build the mdBook site
bash scripts/build_book.sh --strict
```

---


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
| `PHI` ($\phi$) | `1.618033988749895` | Golden ratio $\frac{1+\sqrt{5}}{2}$ |
| `OMEGA_LOG` ($\omega_{\log}$) | `13.057005` | Parameter-free Pisot logarithmic angular frequency $2\pi / \ln\phi$ (full 10-digit value: `13.057005211`) |
| `CANONICAL_W0` ($w_0$) | `0.80` | Canonical cut-and-project ball radius of the $D_6 \to H_3$ internal space |
| $\alpha_{E_8}^{(D_6)}$ | `0.02694` | Earlier benchmark [P3B] entanglement area-law slope (the adaptive Planck-spacing black-hole area law (`B-4`) measured `0.027237`, a difference of `1.1%`) |
| $M_P$ | `1.22089e19 GeV` | Full Planck mass $G_N^{-1/2}$ |
| $M_{\mathrm{lat}}^{\mathrm{UV}}$ (`M_LAT_UV_GEV`) | `2.255e18 GeV` | $D_6$ quasicrystal UV cutoff energy scale ($\approx 0.926\,M_{\mathrm{Pl,red}}$) |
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
| `MU_MUMU_OBS` ($\mu_{\mu\mu}$) | `1.45 +0.37 / -0.35` | ATLAS Run-2+3 $H \to \mu^+\mu^-$ ($4.3\sigma$) |
| `KAPPA_LAM` 95% CL / `BR_INV_95_MAX` | `[-0.71, +6.1]` / `0.107` | Di-Higgs trilinear coupling and invisible-decay upper limit |
| H125 3-channel precision measurements (`cw9`) | $\kappa_g = 1.00 \pm 0.05,\; \kappa_\gamma = 1.01 \pm 0.05,\; \kappa_V = 1.01 \pm 0.03$ | 3 degrees of freedom, 95% CL threshold $\chi^2_{H125} \le 7.815$ |
| PDG oblique-parameter ST ellipse ($U = 0$) | $\Delta S = -0.04 \pm 0.10,\; \Delta T = +0.01 \pm 0.12,\; \rho_{ST} = 0.93$ | 2 degrees of freedom, 95% CL threshold $\chi^2_{ST} \le 5.991$ |

### 3. Standard Model Fermion $\overline{\mathrm{MS}}$ Yukawa Table at $\mu = m_t$ (`cw9_acoustic_universe.rs`)

| Fermion | $t$ | $b$ | $\tau$ | $c$ | $\mu$ | $s$ | $d$ | $u$ | $e$ | $\nu_{\mathrm{eff}}$ ($0.05\,\mathrm{eV}$) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **$y_f(m_t)$** | `9.328588e-1` | `1.550000e-2` | `1.000000e-2` | `3.200000e-3` | `5.480000e-4` | `2.850000e-4` | `1.500000e-5` | `7.550000e-6` | `2.991000e-6` | `2.870000e-13` |
| **$\Delta y_f/\sigma_w$** | `0.000000` | `2.862661` | `3.011866` | `3.369007` | `3.857391` | `4.023312` | `4.698502` | `4.842409` | `5.029990` | `7.590757` |

*(Here $t, b, \tau$ are taken directly from the Buttazzo two-loop $\overline{\mathrm{MS}}$ matching `buttazzo_msbar_at_mt`; the remaining charged fermions are documented values from standard one-loop running to $\mu = m_t$; $\nu_{\mathrm{eff}}$ is the $0.05\,\mathrm{eV}$ equivalent Dirac Yukawa.)*

---

## B.3 Master Potential-Convention Conversion Table: Convention I (This Simulator; Chamseddine–Connes Potential-Coefficient Convention) vs. Mainstream High-Energy Literature

High-energy physics papers commonly use three different coefficient conventions for the "Higgs $+$ real singlet" quartic potential; mixing them up immediately throws the $\beta$ function and unitarity off by $2\times$ or $4\times$! This table gives error-free conversions in one second:

| Convention name (representative literature) | Quartic-potential notation $V_4(H, \sigma)$ | Exact conversion to this simulator's **Convention I** | Pure-SM $\lambda_h(m_t)$ | $O(5)$ symmetry-limit condition |
| :--- | :--- | :--- | :---: | :--- |
| **Convention I (the sole standard of this book and `e8-simulator`; Chamseddine–Connes 2012 / Buttazzo)** | $\lambda_h (H^\dagger H)^2 + \lambda_{h\sigma}(H^\dagger H)\sigma^2 + \frac{1}{4}\lambda_\sigma\sigma^4$ | $\lambda_h,\; \lambda_{h\sigma},\; \lambda_\sigma$ (as is) | `0.125988` | $\lambda_h = \lambda_{h\sigma} = \lambda_\sigma = \lambda$<br>($\beta^{(1)} = 26\lambda^2,\; \beta^{(2)} = -348\lambda^3$) |
| **Convention II (commonly used by Gonderinger / Costa / Profumo)** | $\lambda_H (H^\dagger H)^2 + \frac{1}{2}\lambda_{HS}(H^\dagger H)\sigma^2 + \frac{1}{4}\lambda_S\sigma^4$ | $\lambda_H = \lambda_h,\; \lambda_{HS} = 2\lambda_{h\sigma},\; \lambda_S = \lambda_\sigma$ | `0.125988` | $\lambda_H = \frac{1}{2}\lambda_{HS} = \lambda_S$ |
| **Convention III (Luo–Xiao 2003 / Machacek–Vaughn standard normalization)** | $\frac{1}{2}\lambda_{\mathrm{LX}}(H^\dagger H)^2 + \frac{1}{2}\lambda_{m}(H^\dagger H)\sigma^2 + \frac{1}{4!}\lambda_{4}\sigma^4$ | $\lambda_{\mathrm{LX}} = 2\lambda_h,\; \lambda_m = 2\lambda_{h\sigma},\; \lambda_4 = 6\lambda_\sigma$ | `0.251976` | $\lambda_{\mathrm{LX}} = \lambda_m = \frac{1}{3}\lambda_4$ |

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
  *(In the pure-SM limit at $m_H = 125.11\,\mathrm{GeV}$, this exactly reproduces $\Gamma_{\mathrm{LO}}(h \to gg) \approx 0.195\,\mathrm{MeV}$ and $\Gamma(h \to \gamma\gamma) \approx 9.2\,\mathrm{keV}$!)*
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

---


# Appendix C: Lean 4.36.0 Formalization Index—11 Modules, 100 Theorems, and 45 Rust Anchors

This appendix reconciles the 11 Lean 4 modules, 100 theorems/lemmas, and 45 Rust source-code anchors under `lean/E8Simulator/`, and explains which physical structure each machine proof guards.

> **Purpose of this appendix**: In the open-source community and in academia, the claim "we used Lean 4 formal verification" is easily suspected of being a name-dropping slogan. This appendix lays out the mathematical content, plain-language meaning, and verification value of all **11 independent Lean 4.36.0 modules** in the `e8-simulator` repository's `lean/E8Simulator/`, **100 theorem/lemma declarations**, and **45 Rust source-code anchor markers (43 distinct theorem names)** (`// Lean4-Anchor:`), so that any developer or reviewer can personally re-verify every machine proof within a minute!

---

## C.1 Core Verification Philosophy and One-Click Re-Verification Commands

* **Version and zero-dependency red line**: The toolchain is pinned to `leanprover/lean4:v4.36.0`; **zero Mathlib**, **zero `sorry`**, **zero `admit`**, **zero custom `axiom`**, **zero `native_decide`**; a clean run of `lake build` must achieve `0 error / 0 warning`.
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

---


# Appendix D: 15 Questions for Reviewers and the Community

> **Purpose of this appendix**: The 15 questions below recur on GitHub, in community discussion, and in journal peer review; they cover positioning, discrete geometry, high-energy phenomenology, and software engineering. The answers rest on the chapters and the raw tables; each number cited here has its results table and rerun command identified in the corresponding chapter, and the Lean counts are in Appendix C.

---

## Section 1: Overall Positioning, Scope of Applicability, Scientific Boundaries, and Relativistic Foundations (Q1–Q4)

### Q1: Your project is named `e8` and covers gravity, magnetic monopoles, the Higgs, and dark matter all at once—are you claiming to have built the "ultimate theory of everything (TOE)"?
**Answer: No.** The opening of this book, the README, and Chapters 1 and 11 all frame the project as "a verifiable, reproducible, open computational-physics platform with zero external dependencies," not an ultimate theory of everything; the public name is Geometric-Frequency Quasicrystal DEC & Spectral Playground.
* The project sorts every result into Tier A (measured numerical results and Lean 4 machine proofs), Tier B (conditional predictions testable by 2026–2035 experiments), and Tier C (open conceptual hypotheses); the Tier A Lean index and counts are in Appendix C.
* Open frontier problems include the unrestricted full-degree-of-freedom 4D Lorentzian path-integral sign problem, the $10^{-120}$ cosmological-constant fine-tuning, the $v/M_P$ scale gap, and the complete baryon number $\eta_B$; CH08B has run QG-4A/QG-4B only at the symmetry-reduced Minisuperspace level, which must not be conflated with the unrestricted problem.
* All 7 No-Gos and the additional negative results of v0.9.2/v0.9.3 are listed in Chapter 11 and encoded as unit locks; we do not repeat the numbers here.

### Q2: Using a 3D icosahedral quasicrystal as the spatial scaffold—doesn't that resurrect the 19th-century "rigid solid aether" that the Michelson–Morley experiment overturned?
**Answer: No.** Chapter 1, §1.2.2, already separates the "scale-free regulator" from a "physical solid medium"; the three points below spell out that distinction:
1. In quantum field theory and computational physics, continuum field theory requires an ultraviolet regularization structure; lattice QCD, for example, uses a 4D cubic lattice $\mathbb{Z}^4$, and that does not mean it is resurrecting a physical aether.
2. Our $D_6 \to H_3$ quasicrystal DEC plays the role of a **discrete geometric regulator** with two extra orders of rotational fidelity over $\mathbb{Z}^3$ ($O(a^4)$ vs. $O(a^2)$); Layer 3 even discards external background coordinates entirely and keeps only the pure intrinsic edge lengths $\{\ell_e\}$;
3. We did not sidestep the one-loop Lorentz-violation problem to which any fixed lattice is most sensitive (Collins 2004); we confronted its scale bound head-on with the random-window probes of the C-1 smooth and random window test (`B-6`) and a direct `v0.7` Hard Wall 4 intrinsic Whitney 1-loop measurement!

### Q3: In Chapter 10 you use tensor gravitational waves for an "acoustic universe" analogy, but air (a fluid) has zero shear modulus and cannot transmit transverse gravitational waves at all—isn't that a basic physics error?
**Answer: That criticism is correct, which is why this book does not use fluid air as an analogy for spin-$2$ gravitational waves.** When we discuss tensor gravitational waves we use Sakharov's (1967) "Vacuum Metric Elasticity," and with the $5V$ traceless symmetric tensor modes (`A-2`) we measure two physical TT transverse tensor waves, exact $45^\circ$ helicity symmetry (locked by `QuantumGravity.lean::spin2_helicity_45_and_90`), and a same-mesh speed-of-light comparison.

### Q4: The ultrahigh-frequency cross-wall modes you mention ($10^{11}\,\mathrm{GeV}$, corresponding frequency $\sim 10^{35}\,\mathrm{Hz}$)—if they oscillate that fast, don't they move faster than light?
**Answer: Quite the opposite—the higher the frequency, the slower they move in our 3D space!** As the double-wall waveguide derivation in Chapter 10 §10.1.1 shows, the total speed budget obeys $v_\parallel^2 + v_\perp^2 = c^2$, and an ultrahigh-frequency cross-wall standing wave spends almost its entire speed budget oscillating up and down between the two walls (corresponding to an enormous rest mass $M$). Although the non-signaling phase velocity satisfies $v_p = \omega/k > c$, the group velocity that actually carries energy and causal signals always satisfies $v_g = c^2 / v_p < c$; below the cutoff frequency they become short-range Yukawa evanescent waves decaying exponentially inside the light cone.

---

## Section 2: Computational Physics, Quasicrystal DEC, and Dynamical Regge (Q5–Q8)

### Q5: You say the $D_6 \to H_3$ quasicrystal's $3d$ orbitals have zero splitting—isn't that just quietly placing the nucleus at the symmetry center? After moving away from the origin, will it still beat the cubic lattice $\mathbb{Z}^3$?
**Answer: Even with the nucleus displaced from the origin, it still beats the cube decisively at $22.9\sigma$!** This is exactly the unbiased bulk-phase test we ran in Chapter 5's C-3b ten-thousand-point test (`B-1`, i.e. the 3d/1f nuclear-orbital ten-thousand-point bulk phase `C-3b`): we displace the nucleus arbitrarily from the origin (statistics over 16 random off-origin internal-space phasons $\mathbf{c}_\perp$) and enlarge the spherical cavity to $L = 3.0$ ($V = 10{,}353$ vertices). The result is that `D6` still delivers $O(a^4)$ convergence ($\gamma_{D_6} \approx 4.20$, splitting **`4.0543e-3`**) thanks to the group-theoretic advantage that $I_h$ eliminates the $\ell = 2, 4$ anisotropic tensors, more than a factor of two below `Z^3` (**`9.7749e-3`**), and **even the worst single `D6` sample is still more than $40\%$ lower than `Z^3`**!

### Q6: Does the 3D Regge HMC of `v0.7` claim to have solved the sign problem of 4D Lorentzian quantum gravity?
**Answer: No.** Chapters 1 and 8 separate Q4a/b (Lorentzian superposition: BMV / WDW) from Q4c (3D Euclidean Regge HMC with positive real weight $e^{-\beta S_{\mathrm{eff}}}$). `cw5_regge_ensemble` is a 3D Euclidean, fixed-topology, free-edge-length ensemble; CH08B (v0.9.2) has run the dual routes QG-4A/QG-4B only at the symmetry-reduced Minisuperspace level, and the unrestricted full-degree-of-freedom 4D Lorentzian sign problem, Pachner topology flips, and the nonuniform Dirac constraint-algebra anomaly remain unsolved; the two sit at different levels.

### Q7: In the 3D Euclidean Regge + R² dynamical HMC (`QG-3A`) crumpling-resistance scan, the physical edge-length fluctuations of the `Poisson` random mesh look dozens of times smaller than those of `D6`—doesn't that mean the random mesh is the most stable?
**Answer: Quite the opposite—that is the famous "Sliver Jamming" artifact in Regge gravity!** As Chapter 8 §8.4.4 reveals, random point placement with `Poisson` naturally produces nearly coplanar, extremely flat tetrahedra (the worst initial regularity is only `0.0210`, a factor of $20$ worse than `D6`'s `0.4120`), pressed right up against the $\det G = 0$ degeneracy cliff. The moment HMC takes a step it hits a wall and is rejected, forcing the step size down to pinprick size and freezing the whole Markov chain (it cannot even produce thermal-equilibrium volume expansion). In the genuinely healthy `D6` vs. `Z^3` contest, by contrast, `D6` is nearly $2\times$ more stable than `Z^3` because it breaks up the weak planes of cubic Kuhn slicing!

### Q8: In the `v0.7` Hard Wall 4 dynamical Regge one-loop Collins experiment, the dynamical anisotropy ratio instead rose by `12–22×`—isn't that the opposite of what was originally expected? Why not tune the parameters to make it smaller?
**Answer: This is No-Go #4, and it is a negative result we record honestly.** Immediately after the measurement we carried out a scale decomposition: when a single fixed-topology spherical cavity is run with 120 autocorrelated HMC samples and the wavepacket is measured in fixed flat background coordinates, finite-sample statistical fluctuations and coordinate–metric mismatch reach $O(0.1)$, which naturally amplifies the already tiny static D6 value of 0.010565 more than tenfold and swamps the pure 1-loop shift at $g_{\mathrm{loop}} = 0.4$ (4.54e-5 / 5.53e-5).

---

## Section 3: The Higgs Companion (Route A) and the Gravitational Shadow (Route B) (Q9–Q12)

### Q9: In `v0.8` you treat the `1000 GeV` particle as a renormalizable singlet running all the way to $10^{18}\,\mathrm{GeV}$, and in `v0.9` you treat it as a dimension-$5$ warped Radion—aren't the two contradictory?
**Answer: Yes—the two are mutually exclusive; this book clearly separates them into "Route A" and "Route B".** As Chapters 1, 9, and 10 and the README state:
* **Route A (`v0.8`)**: a renormalizable fundamental real scalar singlet $\sigma$, with no $\mathrm{TeV}$-scale dimension-$5$ trace anomaly, running safely across 15 orders of magnitude of desert straight to the `v0.7` $10^{18}\,\mathrm{GeV}$ double-wall UV island;
* **Route B (`v0.9`)**: an independent dimension-$5$ warped-gravity breathing-mode Radion EFT, cut off at $\sim 4\pi\Lambda_\phi$ and accompanied by $\mathrm{TeV}$-scale spin-$2$ KK gravitons.
We place the two side by side against the 2026 LHC experimental bounds and let the experimental data decide which route holds.

### Q10: Both `SM + real singlet` and `Radion` are mature high-energy-physics models—what is the unique scientific value of your `v0.8 / v0.9`?
**Answer: Three connections set this work apart from ordinary scanning tools:**
1. **The UV boundary connects directly to the discrete quasicrystal**: `v0.8`'s high-energy target window `[0.455237, 0.606983]` and two-island energy scales come from the `sim-v0.7.0` dynamical double-wall frequency tower and the `PS-3` unification bridge, squeezing the once boundless singlet parameter space into an extremely narrow hyperbolic razor corridor ($m_\sigma|\sin\theta| \approx 110\,\mathrm{GeV}$, with a two-island all-green fraction of only **`0.5249%`**);
2. **Spanning the Q3 $\to$ Q2 3D quasicrystal bubble-wall measurement**: we pass the filtered finite-temperature two-field potential directly into a real 3D $D_6$ vs. `Z^3` DEC bubble-wall relaxation. The results and multi-orbit spherical-symmetry diagnostics are in Chapter 9 §9.4.3; all three grids settle at the $\mu_Q\neq0$ volume-constrained local minimum (free two-field 1D benchmark `S3/T = 770.33`);
3. **Directly linking 4D/3D dual-dimension discrete Weyl to the PS-3 UV lock (`H-1B`) and the conformal point $\xi = \frac{1}{6}$, backed by Lean 4 machine proof**: the $\xi_4 = \frac{1}{6}$ locked by the `H-1B` discrete Weyl becomes, in `v0.9`, a direct Radion ghost-free lock ($Z^2 \equiv 1$), and at `1000 GeV` it raises $\mathrm{BR}(jj)$ to **`96.93%`** and, at high energies (1500–3000 GeV), flips the killer channel to $\gamma\gamma$!

### Q11: After excluding the 95 GeV and 500 GeV singlets, what targets remain that real experiments can test?
**Answer: Three concrete targets remain, each testable by a different experiment:**
1. **Route A TeV collider target (`750–1500 GeV`)**: the extremely narrow $hh/ZZ$ double-resonance peak satisfying $m_\sigma|\sin\theta| \approx 110\,\mathrm{GeV}$ (especially the $\sigma$-dominated breaking of the negative-portal benchmark solution `Neg-1000` ($m_\sigma=1000\,\mathrm{GeV}$, $\sin\theta=-0.1125$)), directly hunted by the full Run-3 dataset and HL-LHC;
2. **Route A superheavy triple-duty bridge ($M_{\mathrm{PS}} = 1.11\times 10^{11}\,\mathrm{GeV}$)**: directly tested by future precision measurements of the top-quark pole mass on the critical line $m_t^{\max}(\alpha_s)$ (`172.175901 / 172.501843 GeV`) and by JUNO neutrino checks;
3. **Route B conformal gravitational shadow (1000–3000 GeV, $\xi = \frac{1}{6}$)**: the pure two-gluon and high-energy two-photon/ZZ killer channels, together with the lowest exclusion line at each energy, are in Q10 and Chapter 10; we do not repeat the numbers here.

### Q12: Where does the energy of the $10^{11}\,\mathrm{GeV}$ superheavy companion usually go? Will the enormous vacuum energy after it condenses fall into the gaps of the quasicrystal lattice?
**Answer:** This calls for a two-part answer:
* **The particle itself**: the universe is too cold today, so this $10^{11}\,\mathrm{GeV}$ high-threshold string sits in the zero-particle ground state (unplucked), leaving behind only fossil fingerprints of light neutrino masses, gauge unification, and Higgs stability;
* **Condensed vacuum energy ($|\Delta V| \sim 10^{43}\,\mathrm{GeV}^4$)**: it will not fall into a single-cell gap of the 3D quasicrystal lattice (because a $10^{11}\,\mathrm{GeV}$ wavelength is twenty million times larger than the Planck lattice spacing!); as for the higher-dimensional double-wall gap, we have already tested in `v0.7` Hard Wall 1 whether a passive ground-state double wall can screen a negative transition, and it **cannot** (discrete Csáki No-Go #3)—which maps onto the two unsolved holy grails of contemporary physics, the cosmological constant and the electroweak hierarchy.
* **Parent-group ancestry diagnostic (`v0.9.3` `OP-MPS-01`)**: we also ran the two-loop RGE to test whether $h$ and $\sigma$ descend from the same $M_{\mathrm{PS}}$ parent group (see `CH10B` for details): the exact tree-level $O(5)$ intersection is falsified (best `rel_spread_O5` `0.03375`–`0.05216`); if $\mu$ is left free in a global search, the best solution slides into the trans-Planckian region $\mu > M_P$ (already excluded), but the local minimum still sits at `1.061119e11`–`1.358332e11` GeV. This lead is sealed as the open-problem card `OP-MPS-01`.

---

## Section 4: Engineering Architecture, Lean 4 Formalization, and Contributing (Q13–Q15)

### Q13: Lean 4 deliberately avoids Mathlib and proves only pure-integer polynomials—what real protection does that actually offer for floating-point Rust code?
**Answer: It protects precisely the "algebraic structure and sign conventions" where floating point is most prone to hidden bugs and hardest to catch by eye!**
* Floating-point numerical stability and precision (such as RK4 step-size convergence, FD gradient residuals, and the FP64 entropy floor) are guarded by our **25 centralized numerical audit locks + hundreds of Rust unit tests**;
* Lean 4 (11 modules, 100 theorems/lemmas, 45 Rust anchor markers (43 distinct theorem names)) then guarantees, by machine proof at the source level, that your discrete Weyl identity has no missing terms, that the 6 Whitney curl vectors annihilate gradients exactly, that Convention I's 11 two-loop scalar coefficients reduce at $O(5)$ to `26 / -348`, that the $m_\sigma^2$ in $\kappa_\lambda$ cancels exactly, and that $\xi = \frac{1}{6}$ eliminates the ghost factor exactly ($Z^2 = 1$); Module 11, `LorentzianChord.lean`, further locks the 4D Lorentzian symplectic DeWitt conserved current and Picard–Lefschetz thimble phase invariance! The two are complementary, and being Mathlib-free lets the entire formal verification recompile and pass in seconds.

### Q14: When the 2027 Roman Space Telescope and JUNO announce their results, how do you prove you did not peek at the data afterward to fine-tune the model?
**Answer: Through the Rust-compiler-grade "Gate 3 true blind-test vault" + SHA-256 fingerprint lock!** Blind-test data exist only in `sim-oracle`'s default-off `blind-eval` feature, and the CI gate enforces an independent `cargo check -p sim-search --all-targets`, ensuring that every physics search and scan algorithm in the repository literally **cannot access** the blind-test target values at compile time; only the outermost `sim-cli` can legitimately open the box and score after verifying the pure-Rust SHA-256 blind-test fingerprint.

### Q15: I'm a Rust engineer, computational-physics student, or Lean 4 enthusiast interested in this project—where do you most recommend I start playing and contributing?
**Answer: You are welcome to start with the three steps below, or pick a direction you would like to contribute to:**
1. **Up and running in two minutes**: clone the repository, run `cargo run --release -p sim-cli -- list`, pick `w9_radion_spectrum.toml` and `w8_d6_fopt.toml`, run both, and use `python3 scripts/viz_vtu.py` to inspect the 3D plots;
2. **Pick a `good first issue` that suits you**:
   * **Visualization / Python contributors**: add interactive HTML (Plotly / PyVista) or automatic GIF animation to `scripts/viz_vtu.py`;
   * **Rust / WebAssembly engineers**: use Zone A's strict zero-external-dependency property to compile `sim-geom` and `cw9` to `wasm32` and build an interactive browser laboratory;
   * **Computational physics / high-energy phenomenology contributors**: extend `v0.9+` with a true 3D bubble-wall velocity calculation, the cosmological thermal history of $R$-wall mirror dark matter ($\Omega_{\mathrm{DM}} h^2$ and $\Delta N_{\mathrm{eff}}$), or a hookup to the 2027 Roman public-data pipeline;
   * **Lean 4 formalization contributors**: extend `HiggsSinglet.lean` / `ReggeGeometry.lean` / `RadionConformal.lean` with new integer-physics theorems;
3. **Run two gates before opening a PR**: confirm that `bash scripts/check_zone_a_zero_dep.sh --delta HEAD~1` and `bash scripts/check_lean_anchors.sh` are all green, and you can merge cleanly!

---

> **End of the book (the `sim-v0.9.3` Public Playground Edition)**  
> *"The verdict is left to real experiments and the academic community; our job is to write every rule, every dataset, every machine proof, and every No-Go boundary of this simulated universe so clearly that anyone can always check and compute everything."*

---
