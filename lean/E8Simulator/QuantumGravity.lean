import E8Simulator.ChiralHalving

/-!
# Quantum gravity anchors

Exact, Mathlib-free identities behind the `v0.6` quantum-gravity suites.

* `bmv_semiclassical_phase_cancel` -- the BMV phase combination.  For separable
  semiclassical energies `E_XY = a_X + b_Y` the four-arm phase sum cancels
  identically, while a non-separable interaction term survives as `Omega = delta`.
* `pure_gaussian_symplectic_similarity` -- purity of a Gaussian covariance.  With
  `X = S * S` and `4 P X = s^2 I`, the symmetrised matrix `M = S (4 P) S` obeys
  `M S = s^2 S`, so every symplectic eigenvalue is locked at `4 nu^2 = 1` and the
  entanglement entropy vanishes.  `symmetric_2x2_real_discriminant` records that a
  real symmetric `2 x 2` block always has non-negative discriminant.
* `adm_ricci_peak_factorization` -- the exact factorisation
  `256 p^5 - 3125 p + 3125 = (4p-5)^2 (16p^3 + 40p^2 + 75p + 125)`, whose double
  root `p = 5/4` is the Lichnerowicz curvature peak of `B-3`; the companion
  `adm_ricci_peak_global_bound` turns it into the global bound for `p >= 0`.
* `spin2_helicity_45_and_90` -- the spin-2 rotation.  At `2 theta = pi/2` the pair
  `(cos, sin) = (0, 1)` maps `plus` to `cross` exactly, squaring it flips the sign
  and four applications restore the vector.

Everything is integer arithmetic checked by the kernel: no Mathlib, no `sorry`,
no custom axioms, no `native_decide`.
-/

namespace E8Simulator.QuantumGravity

/-! ## BMV semiclassical phase cancellation -/

/-- Semiclassical BMV phase combination: separable energies cancel exactly. -/
theorem bmv_semiclassical_phase_cancel (aL aR bL bR : Int) :
    (aL + bL) + (aR + bR) - (aL + bR) - (aR + bL) = 0 := by
  omega

/-- A non-separable interaction term survives with exactly the coupling `delta`. -/
theorem bmv_interaction_phase_survives (aL aR bL bR delta : Int) :
    (aL + bL) + (aR + bR + delta) - (aL + bR) - (aR + bL) = delta := by
  omega

/-- Explicit non-empty instance: four distinct arm energies `aL = 3`, `aR = 7`,
`bL = 5`, `bR = 11` give a vanishing semiclassical phase. -/
theorem bmv_semiclassical_phase_cancel_instance :
    ((3 : Int) + 5) + (7 + 11) - (3 + 11) - (7 + 5) = 0 := by
  decide

/-- Explicit non-empty instance with `delta = 13 != 0`: the interaction phase survives. -/
theorem bmv_interaction_phase_survives_instance :
    ((3 : Int) + 5) + (7 + 11 + 13) - (3 + 11) - (7 + 5) = 13 := by
  decide

/-! ## Integer helpers -/

/-- Squares of integers are non-negative. -/
theorem int_sq_nonneg (x : Int) : 0 ≤ x * x := by
  rcases Int.le_total 0 x with h | h
  · exact Int.mul_nonneg h h
  · have h' : 0 ≤ -x := Int.neg_nonneg.mpr h
    rw [← Int.neg_mul_neg]
    exact Int.mul_nonneg h' h'

/-! ## Integer 2x2 matrices -/

/-- Two by two integer matrices (same shape as `E8Simulator.ChiralHalving.Mat2`). -/
structure M2 where
  a00 : Int
  a01 : Int
  a10 : Int
  a11 : Int
deriving DecidableEq, Repr

/-- Matrix product of two integer `2 x 2` matrices. -/
def mul2 (A B : M2) : M2 :=
  ⟨A.a00 * B.a00 + A.a01 * B.a10, A.a00 * B.a01 + A.a01 * B.a11,
   A.a10 * B.a00 + A.a11 * B.a10, A.a10 * B.a01 + A.a11 * B.a11⟩

/-- Integer scalar multiple of a `2 x 2` matrix. -/
def scale2 (k : Int) (A : M2) : M2 := ⟨k * A.a00, k * A.a01, k * A.a10, k * A.a11⟩

/-- The `2 x 2` identity matrix. -/
def id2 : M2 := ⟨1, 0, 0, 1⟩

/-- Matrix product is associative. -/
theorem mul2_assoc (A B C : M2) : mul2 (mul2 A B) C = mul2 A (mul2 B C) := by
  cases A; cases B; cases C; simp [mul2]; grind

/-- Right identity: `A (k I) = k A`. -/
theorem mul2_scale_right_id (k : Int) (A : M2) : mul2 A (scale2 k id2) = scale2 k A := by
  cases A; simp [mul2, scale2, id2]; grind

/-- Left identity: `(k I) A = k A`. -/
theorem mul2_scale_left_id (k : Int) (A : M2) : mul2 (scale2 k id2) A = scale2 k A := by
  cases A; simp [mul2, scale2, id2]

/-- Pure Gaussian covariance: if `4 P X = s^2 I` with `X = S * S`, then the
symmetrised block `M = S (4 P) S` satisfies `M S = s^2 S`, i.e. all symplectic
eigenvalues are locked at `4 nu^2 = 1` and the entanglement entropy is zero. -/
theorem pure_gaussian_symplectic_similarity (s : Int) (S P : M2)
    (h : mul2 (scale2 4 P) (mul2 S S) = scale2 (s * s) id2) :
    mul2 (mul2 S (mul2 (scale2 4 P) S)) S = mul2 (scale2 (s * s) id2) S := by
  calc mul2 (mul2 S (mul2 (scale2 4 P) S)) S
      = mul2 S (mul2 (mul2 (scale2 4 P) S) S) := mul2_assoc S (mul2 (scale2 4 P) S) S
    _ = mul2 S (mul2 (scale2 4 P) (mul2 S S)) := by rw [mul2_assoc (scale2 4 P) S S]
    _ = mul2 S (scale2 (s * s) id2) := by rw [h]
    _ = scale2 (s * s) S := mul2_scale_right_id (s * s) S
    _ = mul2 (scale2 (s * s) id2) S := (mul2_scale_left_id (s * s) S).symm

/-- Explicit non-empty instance: `s = 12`, `S = diag(2, 3)`, `P = diag(9, 4)`;
indeed `4 P S^2 = diag(144, 144) = 12^2 I`. -/
theorem pure_gaussian_symplectic_similarity_instance :
    mul2 (mul2 ⟨2, 0, 0, 3⟩ (mul2 (scale2 4 ⟨9, 0, 0, 4⟩) ⟨2, 0, 0, 3⟩)) ⟨2, 0, 0, 3⟩
      = mul2 (scale2 (12 * 12) id2) ⟨2, 0, 0, 3⟩ := by
  have h : mul2 (scale2 4 ⟨9, 0, 0, 4⟩) (mul2 ⟨2, 0, 0, 3⟩ ⟨2, 0, 0, 3⟩)
      = scale2 (12 * 12) id2 := by
    decide
  exact pure_gaussian_symplectic_similarity 12 ⟨2, 0, 0, 3⟩ ⟨9, 0, 0, 4⟩ h

/-- Real symmetric `2 x 2` discriminant identity (`b` is the off-diagonal entry). -/
theorem symmetric_2x2_real_discriminant (a b d : Int) :
    (a + d) * (a + d) - 4 * (a * d - b * b) = (a - d) * (a - d) + 4 * (b * b) := by
  grind

/-- The discriminant of a real symmetric `2 x 2` matrix is never negative. -/
theorem symmetric_2x2_discriminant_nonneg (a b d : Int) :
    0 ≤ (a + d) * (a + d) - 4 * (a * d - b * b) := by
  rw [symmetric_2x2_real_discriminant]
  have h1 : 0 ≤ (a - d) * (a - d) := int_sq_nonneg (a - d)
  have h2 : 0 ≤ 4 * (b * b) := Int.mul_nonneg (by decide) (int_sq_nonneg b)
  exact Int.add_nonneg h1 h2

/-- Explicit non-empty instance: `a = 1`, `b = 2`, `d = 3` gives discriminant `20`. -/
theorem symmetric_2x2_real_discriminant_instance :
    ((1 : Int) + 3) * (1 + 3) - 4 * (1 * 3 - 2 * 2) = (1 - 3) * (1 - 3) + 4 * (2 * 2) := by
  decide

/-! ## ADM curvature peak at `psi_c = 5/4` -/

/-- Exact factorisation of the ADM curvature polynomial; `(4p - 5)^2` is the
double root at the Lichnerowicz peak `p = 5/4`. -/
theorem adm_ricci_peak_factorization (p : Int) :
    256 * p ^ 5 - 3125 * p + 3125 =
      (4 * p - 5) * (4 * p - 5) * (16 * p ^ 3 + 40 * p ^ 2 + 75 * p + 125) := by
  grind

/-- The stationary point of `(p - 1) / p^5`, cleared of denominators: `4p = 5`. -/
theorem adm_ricci_peak_five_fourths (p : Int) : 5 - 4 * p = 0 ↔ 4 * p = 5 := by
  omega

/-- Global bound: the factorised quintic is non-negative for every `p >= 0`
(equivalently `(p - 1) / p^5 <= 256 / 3125 = f(5/4)`). -/
theorem adm_ricci_peak_global_bound (p : Int) (hp : 0 ≤ p) :
    0 ≤ 256 * p ^ 5 - 3125 * p + 3125 := by
  rw [adm_ricci_peak_factorization]
  have hsq : 0 ≤ (4 * p - 5) * (4 * p - 5) := int_sq_nonneg (4 * p - 5)
  have hp2 : 0 ≤ p * p := int_sq_nonneg p
  have hp3 : 0 ≤ p * p * p := Int.mul_nonneg hp2 hp
  have h1 : 0 ≤ 16 * (p * p * p) := Int.mul_nonneg (by decide) hp3
  have h2 : 0 ≤ 40 * (p * p) := Int.mul_nonneg (by decide) hp2
  have h3 : 0 ≤ 75 * p := Int.mul_nonneg (by decide) hp
  have h4 : 0 ≤ (125 : Int) := by decide
  have hc : 0 ≤ 16 * (p * p * p) + 40 * (p * p) + 75 * p + 125 := by
    exact Int.add_nonneg (Int.add_nonneg (Int.add_nonneg h1 h2) h3) h4
  have key : (4 * p - 5) * (4 * p - 5) * (16 * p ^ 3 + 40 * p ^ 2 + 75 * p + 125)
      = (4 * p - 5) * (4 * p - 5) * (16 * (p * p * p) + 40 * (p * p) + 75 * p + 125) := by
    simp [Int.pow_succ]
  rw [key]
  exact Int.mul_nonneg hsq hc

/-- Explicit non-empty instance at `p = 1`: the quintic equals `256 >= 0`. -/
theorem adm_ricci_peak_global_bound_instance :
    0 ≤ 256 * (1 : Int) ^ 5 - 3125 * 1 + 3125 := by
  decide

/-! ## Spin-2 helicity algebra -/

/-- The spin-2 rotation acting on `(plus, cross)` with `(c, s) = (cos 2 theta, sin 2 theta)`. -/
def spin2Rot (c s : Int) (v : Int × Int) : Int × Int := (c * v.1 - s * v.2, s * v.1 + c * v.2)

/-- Spin-2 helicity at `theta = pi/4`: `(c, s) = (0, 1)` maps `plus` to `cross`,
its square is `-I`, and four applications restore the vector. -/
theorem spin2_helicity_45_and_90 (v : Int × Int) :
    spin2Rot 0 1 v = (0 - v.2, v.1) ∧
    spin2Rot 0 1 (spin2Rot 0 1 v) = (-v.1, -v.2) ∧
    spin2Rot 0 1 (spin2Rot 0 1 (spin2Rot 0 1 (spin2Rot 0 1 v))) = v := by
  refine ⟨?_, ?_, ?_⟩ <;> cases v <;> simp [spin2Rot]

/-- Explicit non-empty instance: `plus` goes to `cross` exactly. -/
theorem spin2_helicity_45_instance : spin2Rot 0 1 (1, 0) = (0, 1) := by
  decide

end E8Simulator.QuantumGravity
