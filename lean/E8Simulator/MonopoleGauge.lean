import E8Simulator.ChiralHalving

/-!
# Monopole gauge transformations and Dirac-string invisibility

A graph link on the edge u -> v transforms under a gauge field as
U'_uv = g_u U_uv g_v^dagger.  Consequently a Hamiltonian conjugated by a unitary
gauge transformation has the same spectrum: both its trace and its determinant
(hence, for 2x2 matrices, its characteristic polynomial) are preserved.

The Dirac string is modelled exactly: a phase exp (i * pi * m) is represented by
the exact sign (-1)^m in the Gaussian integers.  For an integer winding n the
phase exp (2 * pi * i * n) is 1, while for a half-integer winding
n + 1/2 the phase exp (i * pi * (2n+1)) is -1.
-/

namespace E8Simulator.MonopoleGauge

open E8Simulator.ChiralHalving

/-- The gauge transform of a graph link: U'_uv = g_u U_uv g_v^dagger. -/
def gaugeLink (g_u U g_v : M2) : M2 := g_u * U * conjT g_v

/-- Component identity: the transformed link is g_u U g_v^dagger. -/
theorem gauge_link_transform (g_u U g_v : M2) :
    gaugeLink g_u U g_v = g_u * U * conjT g_v := rfl

/-- Unitary conjugation preserves the trace and the determinant (spectrum invariance). -/
theorem unitary_gauge_conjugation (g H : M2) (hg : conjT g * g = 1) :
    trace (g * H * conjT g) = trace H ∧ det2 (g * H * conjT g) = det2 H := by
  constructor
  . calc trace (g * H * conjT g)
        = trace (conjT g * (g * H)) := trace_mul_comm (g * H) (conjT g)
      _ = trace ((conjT g * g) * H) := by rw [mul_assoc_M2]
      _ = trace (1 * H) := by rw [hg]
      _ = trace H := by rw [one_mul_M2]
  . have hdet : det2 (conjT g) * det2 g = 1 := by
      have h := congrArg det2 hg
      simp [det_mul, det_one] at h
      exact h
    have hdet' : CInt.conj (det2 g) * det2 g = 1 := by
      simpa [det_conjT] using hdet
    have hcancel : (det2 g * det2 H) * CInt.conj (det2 g) = det2 H := by
      calc (det2 g * det2 H) * CInt.conj (det2 g)
          = det2 g * (det2 H * CInt.conj (det2 g)) := CInt.mul_assoc _ _ _
        _ = det2 g * (CInt.conj (det2 g) * det2 H) := by
              rw [CInt.mul_comm (det2 H) (CInt.conj (det2 g))]
        _ = (det2 g * CInt.conj (det2 g)) * det2 H := by rw [<- CInt.mul_assoc]
        _ = (CInt.conj (det2 g) * det2 g) * det2 H := by
              rw [CInt.mul_comm (det2 g) (CInt.conj (det2 g))]
        _ = 1 * det2 H := by rw [hdet']
        _ = det2 H := CInt.one_mul (det2 H)
    calc det2 (g * H * conjT g)
        = det2 (g * H) * det2 (conjT g) := det_mul (g * H) (conjT g)
      _ = (det2 g * det2 H) * det2 (conjT g) := by rw [det_mul]
      _ = (det2 g * det2 H) * CInt.conj (det2 g) := by rw [det_conjT]
      _ = det2 H := hcancel

/-- Exact phase exp (i * pi * m), represented by (-1)^m. -/
def parityPhase (m : Int) : CInt := if m % 2 = 0 then 1 else -1

/-- Dirac-string invisibility: integer winding gives phase 1, half-integer gives -1. -/
theorem dirac_string_integer_invisibility (n : Int) :
    parityPhase (2 * n) = 1 ∧ parityPhase (2 * n + 1) = -1 := by
  have h1 : (2 * n) % 2 = 0 := by omega
  have h2 : (2 * n + 1) % 2 = 1 := by omega
  simp [parityPhase, h1, h2]

/-- The phase only depends on the exponent modulo 2: shifts by 2 * k are invisible. -/
theorem dirac_string_period (m k : Int) : parityPhase (m + 2 * k) = parityPhase m := by
  simp [parityPhase]

/-- Exact phases compose by adding their exponents. -/
theorem parityPhase_mul (m k : Int) :
    parityPhase m * parityPhase k = parityPhase (m + k) := by
  have hm : m % 2 = 0 ∨ m % 2 = 1 := by omega
  have hk : k % 2 = 0 ∨ k % 2 = 1 := by omega
  rcases hm with hm | hm <;> rcases hk with hk | hk
  . have h : (m + k) % 2 = 0 := by omega
    simp [parityPhase, hm, hk, h]
    decide
  . have h : (m + k) % 2 = 1 := by omega
    simp [parityPhase, hm, hk, h]
    decide
  . have h : (m + k) % 2 = 1 := by omega
    simp [parityPhase, hm, hk, h]
    decide
  . have h : (m + k) % 2 = 0 := by omega
    simp [parityPhase, hm, hk, h]
    decide

end E8Simulator.MonopoleGauge
