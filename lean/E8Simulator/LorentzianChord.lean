import Std

/-!
# Lorentzian WDW chord and Picard–Lefschetz integer certificates for v0.9.2

Four purely integer theorems (zero Mathlib, zero `sorry`, zero `native_decide`,
zero floating point):

* `bianchi_ix_taub_potential_nonneg`: the axisymmetric Bianchi IX shear
  potential factors as `u^4 - 4 u + 3 = (u - 1)^2 (u^2 + 2 u + 3)`;
* `dewitt_symplectic_wronskian_conservation`: the discrete second-order
  DeWitt symplectic Wronskian is conserved by the recurrence
  `a2 = w a1 - a0`, `b2 = w b1 - b0`;
* `halliwell_saddle_quartic_factorization`: at a Halliwell saddle
  (`B^2 = k`, `A^2 = q - k`) the real and imaginary parts of the quartic
  saddle equation vanish and the on-shell action simplifies;
* `lefschetz_thimble_phase_invariance`: along the steepest-descent flow
  `(dx, dy) = (-u_x, -u_y)` with Cauchy–Riemann `(v_x, v_y) = (-u_y, u_x)`,
  the real part decreases by `-(u_x^2 + u_y^2)` and the imaginary phase
  is stationary.
-/

namespace E8Simulator.LorentzianChord

/-- Axisymmetric Bianchi IX shear potential factorization:
`u^4 - 4 u + 3 = (u - 1)^2 (u^2 + 2 u + 3)` for every integer `u`
(the squared factor is nonnegative, locking the potential's global sign). -/
theorem bianchi_ix_taub_potential_nonneg (u : Int) :
    u^4 - 4 * u + 3 = (u - 1)^2 * (u^2 + 2 * u + 3) := by
  grind

/-- Discrete second-order DeWitt symplectic Wronskian conservation:
with `a2 = w a1 - a0` and `b2 = w b1 - b0`,
`a1 b2 - b1 a2 = a0 b1 - b0 a1`. -/
theorem dewitt_symplectic_wronskian_conservation
    (a0 b0 a1 b1 w : Int) :
    let a2 := w * a1 - a0
    let b2 := w * b1 - b0
    a1 * b2 - b1 * a2 = a0 * b1 - b0 * a1 := by
  dsimp only
  grind

/-- Halliwell saddle quartic factorization at the complex saddle
`B^2 = k`, `A^2 = q - k`: the real and imaginary parts of the quartic
saddle condition vanish identically, and the on-shell action real and
imaginary parts reduce to `-6 A^3` and `6 B^3`. -/
theorem halliwell_saddle_quartic_factorization
    (A B k q : Int) (hB : B^2 = k) (hA : A^2 = q - k) :
    ((A^2 - B^2)^2 - 4 * A^2 * B^2 + 2 * (2 * k - q) * (A^2 - B^2) + q^2 = 0) ∧
      (4 * A * B * (A^2 - B^2) + 4 * (2 * k - q) * A * B = 0) ∧
      (3 * (A^3 - 3 * A * B^2) - 9 * (A^2 - B^2) * A = -6 * A^3) ∧
      (3 * (3 * A^2 * B - B^3) - 9 * (A^2 - B^2) * B = 6 * B^3) := by
  grind

/-- Lefschetz thimble phase invariance: along the steepest-descent flow
`(dx, dy) = (-u_x, -u_y)` with Cauchy–Riemann `(v_x, v_y) = (-u_y, u_x)`,
the real part changes by `-(u_x^2 + u_y^2)` and the imaginary phase
change `v_x dx + v_y dy` vanishes identically. -/
theorem lefschetz_thimble_phase_invariance (ux uy : Int) :
    let vx := -uy
    let vy := ux
    let dx := -ux
    let dy := -uy
    (ux * dx + uy * dy = -(ux^2 + uy^2)) ∧ (vx * dx + vy * dy = 0) := by
  dsimp only
  constructor <;> grind

end E8Simulator.LorentzianChord
