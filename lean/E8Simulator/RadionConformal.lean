import Std

/-!
# Conformal radion and trace-anomaly integer certificates for the v0.9 anchors

Four purely integer theorems (zero Mathlib, zero `sorry`, zero `native_decide`,
zero floating point):

* `conformal_xi_six_eliminates_ghost_factor`: at the conformal value
  `xi = 1/6` (encoded as `q = 6 p`), the ghost-factor term
  `6 p (q - 6 p) g^2` vanishes identically, so the kinetic
  normalisation satisfies `q^2 + 6 p (q - 6 p) g^2 = q^2` (`Z^2 = 1`);
* `conformal_radion_mass_matrix_det`: after clearing denominators, the
  conformal radion–Higgs mass-squared matrix with
  `M11 = L^2 mh2`, `M22 = L^2 mp2 + v^2 mh2`, `M12 = -L v mh2` has
  determinant `L^4 mh2 mp2`;
* `trace_anomaly_low_energy_beta_matching`: the QCD and QED trace-anomaly
  low-energy threshold matching integer locks `3*7 + 2 = 23` and
  `-33 + 16 - 63 = -80`;
* `extra_dim_radion_coupling_identities`: the extra-dimensional gravity
  shadow normalisation `2 (d_perp + 2) N = d_perp D` at
  `d_perp in {1, 3, 6, 7}`.
-/

namespace E8Simulator.RadionConformal

/-- At the conformal coupling `xi = 1/6`, encoded by `q = 6 p`, the
ghost-factor contribution `6 p (q - 6 p) g^2` vanishes and the
kinetic normalisation reduces to `q^2` (`Z^2 = 1`). -/
theorem conformal_xi_six_eliminates_ghost_factor
    (p q g : Int) (h : q = 6 * p) :
    q^2 + 6 * p * (q - 6 * p) * g^2 = q^2 := by
  grind

/-- Determinant of the denominator-cleared conformal radion–Higgs
mass-squared matrix: `(L^2 mh2)(L^2 mp2 + v^2 mh2) - (-L v mh2)^2
= L^4 mh2 mp2`. -/
theorem conformal_radion_mass_matrix_det
    (L v mh2 mp2 : Int) :
    (L^2 * mh2) * (L^2 * mp2 + v^2 * mh2) - (-L * v * mh2)^2
      = L^4 * mh2 * mp2 := by
  grind

/-- Exact integer locks for the QCD and QED trace-anomaly low-energy
threshold matching: `3*7 + 2 = 23` and `-33 + 16 - 63 = -80`. -/
theorem trace_anomaly_low_energy_beta_matching :
    (3 * 7 + 2 : Int) = 23 ∧ ((-33 + 16 - 63 : Int) = -80) := by
  decide

/-- Extra-dimensional gravity-shadow coupling identities
`2 (d_perp + 2) N = d_perp D` for `d_perp in {1, 3, 6, 7}`. -/
theorem extra_dim_radion_coupling_identities :
    ((2 * (1 + 2) * 1 : Int) = 1 * 6 ∧
      (2 * (3 + 2) * 3 : Int) = 3 * 10 ∧
      (2 * (6 + 2) * 3 : Int) = 6 * 8 ∧
      (2 * (7 + 2) * 7 : Int) = 7 * 18) := by
  decide

end E8Simulator.RadionConformal
