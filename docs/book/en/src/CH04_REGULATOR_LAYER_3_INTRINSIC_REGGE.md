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
In the `v0.7` golden regression lock, we randomly generate 20 highly asymmetric tetrahedra to test this identity; the largest residual is only **`2.22e-16`** <!-- num-ok --> (pinned precisely to the last bit of IEEE-754!).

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
| **5-cell ($S^3$ closed universe)** | $5$ | $10$ | $10$ | $10$ | $10$ | $5$ | **$0$** | $2.5903$ *(positive-curvature $S^3$)* <!-- num-ok --> |
| **$D_6 \to H_3$ quasicrystal** | $495$ | $2{,}606$ | $1{,}706$ | $734$ | $3{,}924$ | $1{,}812$ | **$1$** | **$3.55\times 10^{-15}$** <!-- num-ok --> |
| **$\mathbb{Z}^3$ cubic lattice** | $389$ | $2{,}044$ | $1{,}252$ | $388$ | $3{,}048$ | $1{,}392$ | **$1$** | **$1.78\times 10^{-15}$** <!-- num-ok --> |

*(A pleasing detail: under Canonical Pulling, the cubic lattice $\mathbb{Z}^3$ automatically cuts its $232$ unit cubes into exactly $232 \times 6 = \mathbf{1{,}392}$ standard Kuhn tetrahedra (the 6 tetrahedra formed by cutting a cube along its main diagonal), with total volume exactly $232.000000000$ <!-- num-ok -->!)*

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

**Measured check**: on a randomly perturbed non-flat `D6` with all four terms enabled, this 4-Pass gradient agrees component by component with central finite differences to `< 1e-7`, and the directional derivative to `< 1e-8`; with only the pure EH term enabled, every deep interior edge matches the Schläfli closed form $-\kappa_{\mathrm{EH}}\ell_e\epsilon_e$ to **`2.43e-14`** <!-- num-ok -->!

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
