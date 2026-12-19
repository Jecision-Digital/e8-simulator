import Std

namespace E8Simulator.HarmonicTower

/-!
# Harmonic tower degeneracies

The degeneracy of the n-th shell is (n+1)(n+2)/2, and the sum over
n = 1, ..., N telescopes to ((N+1)(N+2)(N+3) - 6) / 6.
-/

/-- Degeneracy of the n-th shell: (n+1)(n+2)/2. -/
def degeneracy (n : Nat) : Nat := (n + 1) * (n + 2) / 2

/-- Sum of the degeneracies of the shells 1, ..., N. -/
def sumDegeneracy : Nat -> Nat
  | 0 => 0
  | N + 1 => sumDegeneracy N + degeneracy (N + 1)

/-- The product of two consecutive integers is even. -/
theorem degeneracy_two_dvd (n : Nat) : 2 ∣ (n + 1) * (n + 2) := by
  rw [Nat.dvd_iff_mod_eq_zero]
  have h : n % 2 = 0 ∨ n % 2 = 1 := Nat.mod_two_eq_zero_or_one n
  rcases h with h | h
  . have h1 : (n + 1) % 2 = 1 := by omega
    have h2 : (n + 2) % 2 = 0 := by omega
    simp [Nat.mul_mod, h1, h2]
  . have h1 : (n + 1) % 2 = 0 := by omega
    simp [Nat.mul_mod, h1]

/-- 6 * degeneracy n = 3 * (n+1)(n+2). -/
theorem six_mul_degeneracy (n : Nat) : 6 * degeneracy n = 3 * ((n + 1) * (n + 2)) := by
  unfold degeneracy
  have h2 : (n + 1) * (n + 2) / 2 * 2 = (n + 1) * (n + 2) :=
    Nat.div_mul_cancel (degeneracy_two_dvd n)
  grind

/-- The closed form 6 * sumDegeneracy N + 6 = (N+1)(N+2)(N+3). -/
theorem sum_degeneracy_six (N : Nat) :
    6 * sumDegeneracy N + 6 = (N + 1) * (N + 2) * (N + 3) := by
  induction N with
  | zero => decide
  | succ N ih =>
    rw [sumDegeneracy]
    have h : 6 * (sumDegeneracy N + degeneracy (N + 1)) + 6
        = (6 * sumDegeneracy N + 6) + 6 * degeneracy (N + 1) := by grind
    rw [h, ih, six_mul_degeneracy]
    grind

/-- Closed form for the cumulative degeneracy. -/
theorem sum_degeneracy_closed (N : Nat) :
    6 * sumDegeneracy N = (N + 1) * (N + 2) * (N + 3) - 6 := by
  have h := sum_degeneracy_six N
  omega

/-- The 15-shell tower contains 815 states. -/
theorem n_kk_linear_83_eq_815 : sumDegeneracy 15 = 815 := by
  decide

end E8Simulator.HarmonicTower
