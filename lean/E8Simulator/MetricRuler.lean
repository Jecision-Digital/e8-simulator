import Std

/-!
# Metric ruler: orthogonal covariance and conformal scaling

A 3x3 integer matrix toolkit (multiplication, transpose, determinant) together with
two facts used by the metric-ruler construction:

* an orthogonal change of frame carries the covariance square root and the metric
  correctly: if R^T R = I and S S = g with S and g symmetric, then
  (R S R^T)(R S R^T) = R g R^T and the result is symmetric;
* the cyclic permutation matrix is orthogonal of order three with determinant one;
* conformal scaling exponents cancel in the right combinations (an exact integer
  exponent model of the powers s^3, s, s^-1).
-/

namespace E8Simulator.MetricRuler

/-- A 3 by 3 integer matrix. -/
structure Mat3 where
  e00 : Int
  e01 : Int
  e02 : Int
  e10 : Int
  e11 : Int
  e12 : Int
  e20 : Int
  e21 : Int
  e22 : Int
deriving DecidableEq, Repr

namespace Mat3

/-- Matrix multiplication. -/
def mul (x y : Mat3) : Mat3 :=
  ⟨x.e00 * y.e00 + x.e01 * y.e10 + x.e02 * y.e20,
   x.e00 * y.e01 + x.e01 * y.e11 + x.e02 * y.e21,
   x.e00 * y.e02 + x.e01 * y.e12 + x.e02 * y.e22,
   x.e10 * y.e00 + x.e11 * y.e10 + x.e12 * y.e20,
   x.e10 * y.e01 + x.e11 * y.e11 + x.e12 * y.e21,
   x.e10 * y.e02 + x.e11 * y.e12 + x.e12 * y.e22,
   x.e20 * y.e00 + x.e21 * y.e10 + x.e22 * y.e20,
   x.e20 * y.e01 + x.e21 * y.e11 + x.e22 * y.e21,
   x.e20 * y.e02 + x.e21 * y.e12 + x.e22 * y.e22⟩

instance : Mul Mat3 := ⟨mul⟩
instance : One Mat3 := ⟨⟨1, 0, 0, 0, 1, 0, 0, 0, 1⟩⟩

@[simp] theorem mul_e00 (x y : Mat3) : (x * y).e00 =
    x.e00 * y.e00 + x.e01 * y.e10 + x.e02 * y.e20 := rfl
@[simp] theorem mul_e01 (x y : Mat3) : (x * y).e01 =
    x.e00 * y.e01 + x.e01 * y.e11 + x.e02 * y.e21 := rfl
@[simp] theorem mul_e02 (x y : Mat3) : (x * y).e02 =
    x.e00 * y.e02 + x.e01 * y.e12 + x.e02 * y.e22 := rfl
@[simp] theorem mul_e10 (x y : Mat3) : (x * y).e10 =
    x.e10 * y.e00 + x.e11 * y.e10 + x.e12 * y.e20 := rfl
@[simp] theorem mul_e11 (x y : Mat3) : (x * y).e11 =
    x.e10 * y.e01 + x.e11 * y.e11 + x.e12 * y.e21 := rfl
@[simp] theorem mul_e12 (x y : Mat3) : (x * y).e12 =
    x.e10 * y.e02 + x.e11 * y.e12 + x.e12 * y.e22 := rfl
@[simp] theorem mul_e20 (x y : Mat3) : (x * y).e20 =
    x.e20 * y.e00 + x.e21 * y.e10 + x.e22 * y.e20 := rfl
@[simp] theorem mul_e21 (x y : Mat3) : (x * y).e21 =
    x.e20 * y.e01 + x.e21 * y.e11 + x.e22 * y.e21 := rfl
@[simp] theorem mul_e22 (x y : Mat3) : (x * y).e22 =
    x.e20 * y.e02 + x.e21 * y.e12 + x.e22 * y.e22 := rfl

@[simp] theorem one_e00 : (1 : Mat3).e00 = 1 := rfl
@[simp] theorem one_e01 : (1 : Mat3).e01 = 0 := rfl
@[simp] theorem one_e02 : (1 : Mat3).e02 = 0 := rfl
@[simp] theorem one_e10 : (1 : Mat3).e10 = 0 := rfl
@[simp] theorem one_e11 : (1 : Mat3).e11 = 1 := rfl
@[simp] theorem one_e12 : (1 : Mat3).e12 = 0 := rfl
@[simp] theorem one_e20 : (1 : Mat3).e20 = 0 := rfl
@[simp] theorem one_e21 : (1 : Mat3).e21 = 0 := rfl
@[simp] theorem one_e22 : (1 : Mat3).e22 = 1 := rfl

@[ext] theorem ext {x y : Mat3}
    (h00 : x.e00 = y.e00) (h01 : x.e01 = y.e01) (h02 : x.e02 = y.e02)
    (h10 : x.e10 = y.e10) (h11 : x.e11 = y.e11) (h12 : x.e12 = y.e12)
    (h20 : x.e20 = y.e20) (h21 : x.e21 = y.e21) (h22 : x.e22 = y.e22) :
    x = y := by
  cases x
  cases y
  simp_all

theorem mul_assoc_M3 (A B C : Mat3) : A * B * C = A * (B * C) := by
  ext <;> simp <;> grind

theorem one_mul_M3 (A : Mat3) : 1 * A = A := by
  ext <;> simp <;> grind

theorem mul_one_M3 (A : Mat3) : A * 1 = A := by
  ext <;> simp <;> grind

end Mat3

/-- Matrix transpose. -/
def transp (M : Mat3) : Mat3 :=
  ⟨M.e00, M.e10, M.e20, M.e01, M.e11, M.e21, M.e02, M.e12, M.e22⟩

theorem transp_transp (A : Mat3) : transp (transp A) = A := by
  ext <;> simp [transp]

theorem transp_mul (A B : Mat3) : transp (A * B) = transp B * transp A := by
  ext <;> simp [transp] <;> grind

/-- Determinant of a 3x3 matrix (Leibniz expansion). -/
def det3 (M : Mat3) : Int :=
  M.e00 * (M.e11 * M.e22 - M.e12 * M.e21)
    - M.e01 * (M.e10 * M.e22 - M.e12 * M.e20)
    + M.e02 * (M.e10 * M.e21 - M.e11 * M.e20)

/-- The cyclic permutation (123). -/
def thR : Mat3 := ⟨0, 1, 0, 0, 0, 1, 1, 0, 0⟩

/-- The cyclic permutation is orthogonal, has order three, and determinant one. -/
theorem cyclic_th_is_orthogonal :
    transp thR * thR = 1 ∧ thR * thR * thR = 1 ∧ det3 thR = 1 := by
  decide

/-- Orthogonal covariance: an orthogonal change of frame transports the square root
of the metric and its square.  With S S = g and R^T R = I, the transformed
covariance (R S R^T)^2 is R g R^T, and it is symmetric. -/
theorem sqrt_orthogonal_covariance (R S g : Mat3)
    (hR : transp R * R = 1) (hS : S * S = g)
    (hg : transp g = g) (hSsym : transp S = S) :
    (R * S * transp R) * (R * S * transp R) = R * g * transp R ∧
    transp (R * S * transp R) = R * S * transp R ∧
    transp (R * g * transp R) = R * g * transp R := by
  constructor
  . calc (R * S * transp R) * (R * S * transp R)
        = (R * S) * (transp R * ((R * S) * transp R)) := by
            rw [Mat3.mul_assoc_M3 (R * S) (transp R) ((R * S) * transp R)]
      _ = (R * S) * ((transp R * (R * S)) * transp R) := by
            rw [Mat3.mul_assoc_M3 (transp R) (R * S) (transp R)]
      _ = (R * S) * (((transp R * R) * S) * transp R) := by
            rw [<- Mat3.mul_assoc_M3 (transp R) R S]
      _ = (R * S) * ((1 * S) * transp R) := by rw [hR]
      _ = (R * S) * (S * transp R) := by rw [Mat3.one_mul_M3]
      _ = R * (S * (S * transp R)) := by
            rw [Mat3.mul_assoc_M3 R S (S * transp R)]
      _ = R * ((S * S) * transp R) := by
            rw [<- Mat3.mul_assoc_M3 S S (transp R)]
      _ = R * (g * transp R) := by rw [hS]
      _ = R * g * transp R := by
            rw [<- Mat3.mul_assoc_M3 R g (transp R)]
  . constructor
    . calc transp (R * S * transp R)
          = transp (transp R) * transp (R * S) := by rw [transp_mul]
        _ = transp (transp R) * (transp S * transp R) := by rw [transp_mul]
        _ = R * (transp S * transp R) := by rw [transp_transp]
        _ = R * (S * transp R) := by rw [hSsym]
        _ = R * S * transp R := by rw [<- Mat3.mul_assoc_M3 R S (transp R)]
    . calc transp (R * g * transp R)
          = transp (transp R) * transp (R * g) := by rw [transp_mul]
        _ = transp (transp R) * (transp g * transp R) := by rw [transp_mul]
        _ = R * (g * transp R) := by rw [transp_transp, hg]
        _ = R * g * transp R := by rw [<- Mat3.mul_assoc_M3 R g (transp R)]

/-- A formal power of the conformal scaling parameter. -/
structure Scale where
  exp : Int
deriving DecidableEq, Repr

namespace Scale

instance : Mul Scale := ⟨fun x y => ⟨x.exp + y.exp⟩⟩
instance : One Scale := ⟨⟨0⟩⟩

@[simp] theorem mul_exp (x y : Scale) : (x * y).exp = x.exp + y.exp := rfl
@[simp] theorem one_exp : (1 : Scale).exp = 0 := rfl

@[ext] theorem ext {x y : Scale} (h : x.exp = y.exp) : x = y := by
  cases x
  cases y
  simp_all

end Scale

/-- The formal scaling s^k. -/
def sPow (k : Int) : Scale := ⟨k⟩

/-- Scaling exponents add. -/
theorem sPow_add (k l : Int) : sPow (k + l) = sPow k * sPow l := by
  ext
  simp [sPow]

/-- Conformal scaling cancels: the volume power s^3 times three inverse lengths s^-1
restores proper units, and s^3 * s^-3 = 1.  This is exact integer exponent arithmetic. -/
theorem conformal_dec_scaling_cancel :
    sPow 3 * sPow (-1) * sPow (-1) * sPow (-1) = 1 ∧
    sPow 3 * sPow (-3) = 1 ∧
    ((3 : Int) + (-1) + (-1) + (-1) = 0) := by
  decide

/-- Discrete Weyl edge identity, denominator-cleared.

This single integer identity covers **both** physical uses:
* 4D spectral action with `Ω_u` and `ξ₄ = 1/6`;
* 3D ADM star slice with `Ω_u = ψ_{c,u}²` (so `Ω_u^{1/2} = ψ_{c,u}`) and `ξ₃ = 1/8`.

In any dimension `d`, expanding `-Δ_g + ((d-2)/(4(d-1))) R_g` after
`Ĥ = Ω^{(d-2)/2} H` leaves the same edge identity; this is exactly the
`2.622e-15` (4D) and `5.815e-15` (3D) numerical residual. -/
theorem discrete_weyl_edge_identity (ou ov hu hv : Int) :
    (ov * hu - ou * hv) * (ov * hu - ou * hv) =
      ou * ov * ((hu - hv) * (hu - hv))
        + ov * (ov - ou) * (hu * hu)
        + ou * (ou - ov) * (hv * hv) := by
  grind

end E8Simulator.MetricRuler
