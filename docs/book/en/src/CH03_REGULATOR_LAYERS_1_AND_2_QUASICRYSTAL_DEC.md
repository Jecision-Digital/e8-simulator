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
