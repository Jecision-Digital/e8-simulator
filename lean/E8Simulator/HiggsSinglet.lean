import Std

/-!
# Higgs–singlet convention I: integer certificates for the v0.8-W3 anchors

Four purely integer theorems (zero Mathlib, zero `sorry`, zero `native_decide`,
zero `sqrt`, zero `atan`):

* `convention_i_mass_matrix_identities`: with `c^2 + s^2 = 1`, the
  convention I mass-squared matrix
  `M11 = mh2 c^2 + ms2 s^2`, `M22 = mh2 s^2 + ms2 c^2`,
  `M12 = (ms2 - mh2) s c` has trace `mh2 + ms2` and determinant `mh2 ms2`;
* `convention_i_tree_shift_and_cauchy_sign`: the tree-level shift
  `M11 - mh2 = (ms2 - mh2) s^2` fixes the sign of
  `Delta lambda_tree` (heavy singlet `m_sigma > m_h` gives `>= 0`,
  light singlet `95 GeV < m_h` gives `<= 0`), and the Cauchy identity
  `(M11 - mh2) M22 - M12^2 = (ms2 - mh2) mh2 s^2`;
* `convention_i_kappa_lambda_exact_cancellation`: after clearing
  denominators, all `m_sigma^2` terms cancel exactly in
  `v_sigma c^2 (c M11 - s M12) + v s^2 (c M12 - s M22)
    = mh2 (v_sigma c^3 - v s^3)`;
* `o5_two_loop_beta_and_unitarity_identities`: the exact integer locks at
  the `O(5)` degenerate point: `24+2 = 12+6+8 = 18+8 = 26`,
  `-312-20-16 = -60-30-144-72-42 = -204-80-64 = -348`, and the
  `s`-wave scattering matrix `[[6,2],[2,3]]` has trace `7+2` and
  determinant `7*2`.
-/

namespace E8Simulator.HiggsSinglet

/-- Convention I mass-squared matrix element `M11 = mh2 c^2 + ms2 s^2`. -/
def m11 (mh2 ms2 c s : Int) : Int := mh2 * c * c + ms2 * s * s

/-- Convention I mass-squared matrix element `M22 = mh2 s^2 + ms2 c^2`. -/
def m22 (mh2 ms2 c s : Int) : Int := mh2 * s * s + ms2 * c * c

/-- Convention I mass-squared matrix element `M12 = (ms2 - mh2) s c`. -/
def m12 (mh2 ms2 c s : Int) : Int := (ms2 - mh2) * s * c

/-- Convention I mass matrix identity: trace `= mh2 + ms2` and
determinant `= mh2 * ms2`, under the integer unit-circle hypothesis
`c * c + s * s = 1`. -/
theorem convention_i_mass_matrix_identities
    (mh2 ms2 c s : Int) (h : c * c + s * s = 1) :
    m11 mh2 ms2 c s + m22 mh2 ms2 c s = mh2 + ms2 ∧
    m11 mh2 ms2 c s * m22 mh2 ms2 c s
      - m12 mh2 ms2 c s * m12 mh2 ms2 c s = mh2 * ms2 := by
  unfold m11 m22 m12
  constructor <;> grind

/-- Convention I tree shift `M11 - mh2 = (ms2 - mh2) s^2` and the
Cauchy-sign identity `(M11 - mh2) M22 - M12^2 = (ms2 - mh2) mh2 s^2`. -/
theorem convention_i_tree_shift_and_cauchy_sign
    (mh2 ms2 c s : Int) (h : c * c + s * s = 1) :
    m11 mh2 ms2 c s - mh2 = (ms2 - mh2) * s * s ∧
    (m11 mh2 ms2 c s - mh2) * m22 mh2 ms2 c s
      - m12 mh2 ms2 c s * m12 mh2 ms2 c s = (ms2 - mh2) * mh2 * s * s := by
  unfold m11 m22 m12
  constructor <;> grind

/-- Clearing denominators in the convention I triple-Higgs coupling:
`v_sigma c^2 (c M11 - s M12) + v s^2 (c M12 - s M22)
  = mh2 (v_sigma c^3 - v s^3)`, i.e. every `ms2` term cancels exactly. -/
theorem convention_i_kappa_lambda_exact_cancellation
    (mh2 ms2 c s v_sigma v : Int) (h : c * c + s * s = 1) :
    v_sigma * c * c * (c * m11 mh2 ms2 c s - s * m12 mh2 ms2 c s)
        + v * s * s * (c * m12 mh2 ms2 c s - s * m22 mh2 ms2 c s)
      = mh2 * (v_sigma * c * c * c - v * s * s * s) := by
  unfold m11 m22 m12
  grind

/-- Exact integer locks at the `O(5)` degenerate point: the one-loop
`lambda^2` coefficient `26` in two ways, the two-loop `lambda^3`
coefficient `-348` in three ways, and trace `7 + 2`, determinant
`7 * 2` of the `s`-wave scattering matrix `[[6, 2], [2, 3]]`. -/
theorem o5_two_loop_beta_and_unitarity_identities :
    24 + 2 = 12 + 6 + 8 ∧ 12 + 6 + 8 = 18 + 8 ∧ 18 + 8 = 26 ∧
    (-312 - 20 - 16 = -60 - 30 - 144 - 72 - 42 ∧
      -60 - 30 - 144 - 72 - 42 = -204 - 80 - 64 ∧
      -204 - 80 - 64 = -348) ∧
    (6 + 3 = 7 + 2 ∧ 6 * 3 - 2 * 2 = 7 * 2) := by
  decide

end E8Simulator.HiggsSinglet
