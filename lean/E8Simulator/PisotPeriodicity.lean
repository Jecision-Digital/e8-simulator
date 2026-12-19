import Std

/-!
# Pisot periodicity on D6

The ring Z[phi] with phi^2 = phi + 1, its Galois conjugation, and the Pisot
substitution M_phi acting on D6 lattice coordinates by (a, b) -> (b, a + b).

The quadratic form N(a,b) = a^2 + a b - b^2 is the field norm; M_phi changes its
sign, so the parity of the norm is invariant.  The substitution is an integer
bijection (it is multiplication by the unit phi), and its two eigenvectors
correspond to multiplication by phi and by its conjugate 1 - phi.

The orthogonal-decomposition identity is stated in doubled coordinates: with
par = (a + b phi)/2 and perp = ((a+b) - b phi)/2 one has
4 * (par^2 + perp^2) = 2 a^2 + 2 a b + 3 b^2.
-/

namespace E8Simulator.PisotPeriodicity

/-- Z[phi] with phi^2 = phi + 1, in coordinates a + b * phi. -/
structure ZPhi where
  a : Int
  b : Int
deriving DecidableEq, Repr, BEq

namespace ZPhi

def add (x y : ZPhi) : ZPhi := ⟨x.a + y.a, x.b + y.b⟩
def neg (x : ZPhi) : ZPhi := ⟨-x.a, -x.b⟩
def sub (x y : ZPhi) : ZPhi := ⟨x.a - y.a, x.b - y.b⟩

/-- Multiplication: (a + b phi)(c + d phi) = (ac + bd) + (ad + bc + bd) phi. -/
def mul (x y : ZPhi) : ZPhi :=
  ⟨x.a * y.a + x.b * y.b, x.a * y.b + x.b * y.a + x.b * y.b⟩

instance : Add ZPhi := ⟨add⟩
instance : Neg ZPhi := ⟨neg⟩
instance : Sub ZPhi := ⟨sub⟩
instance : Mul ZPhi := ⟨mul⟩
instance : Zero ZPhi := ⟨⟨0, 0⟩⟩
instance : One ZPhi := ⟨⟨1, 0⟩⟩
instance (n : Nat) : OfNat ZPhi n := ⟨⟨Int.ofNat n, 0⟩⟩

section Lemmas

variable (x y : ZPhi)

@[simp] theorem add_a : (x + y).a = x.a + y.a := rfl
@[simp] theorem add_b : (x + y).b = x.b + y.b := rfl
@[simp] theorem neg_a : (-x).a = -x.a := rfl
@[simp] theorem neg_b : (-x).b = -x.b := rfl
@[simp] theorem sub_a : (x - y).a = x.a - y.a := rfl
@[simp] theorem sub_b : (x - y).b = x.b - y.b := rfl
@[simp] theorem mul_a : (x * y).a = x.a * y.a + x.b * y.b := rfl
@[simp] theorem mul_b : (x * y).b = x.a * y.b + x.b * y.a + x.b * y.b := rfl
@[simp] theorem zero_a : (0 : ZPhi).a = 0 := rfl
@[simp] theorem zero_b : (0 : ZPhi).b = 0 := rfl
@[simp] theorem one_a : (1 : ZPhi).a = 1 := rfl
@[simp] theorem one_b : (1 : ZPhi).b = 0 := rfl

@[ext] theorem ext {x y : ZPhi} (ha : x.a = y.a) (hb : x.b = y.b) : x = y := by
  cases x
  cases y
  simp_all

end Lemmas

/-- The golden unit phi = 0 + 1 * phi. -/
def phi : ZPhi := ⟨0, 1⟩

/-- phi^2 = phi + 1. -/
theorem phi_sq : phi * phi = phi + 1 := by decide

/-- Galois conjugation: a + b phi maps to (a + b) - b phi. -/
def conj (x : ZPhi) : ZPhi := ⟨x.a + x.b, -x.b⟩

@[simp] theorem conj_a (x : ZPhi) : (conj x).a = x.a + x.b := rfl
@[simp] theorem conj_b (x : ZPhi) : (conj x).b = -x.b := rfl

theorem conj_conj (x : ZPhi) : conj (conj x) = x := by
  ext <;> simp <;> omega

/-- Galois conjugation is a ring homomorphism. -/
theorem conj_mul (x y : ZPhi) : conj (x * y) = conj x * conj y := by
  ext <;> simp <;> grind

theorem conj_add (x y : ZPhi) : conj (x + y) = conj x + conj y := by
  ext <;> simp <;> omega

/-- The field norm, as an element of Z[phi] (it lands in Z). -/
def norm (x : ZPhi) : ZPhi := x * conj x

/-- The norm in explicit integer form. -/
theorem norm_eq (x : ZPhi) : norm x = ⟨x.a * x.a + x.a * x.b - x.b * x.b, 0⟩ := by
  ext <;> simp [norm] <;> grind

end ZPhi

/-- Galois conjugation is multiplicative. -/
theorem galois_conj_mul (x y : ZPhi) :
    ZPhi.conj (ZPhi.mul x y) = ZPhi.mul (ZPhi.conj x) (ZPhi.conj y) :=
  ZPhi.conj_mul x y

/-- The Pisot substitution on D6 coordinates: multiplication by phi. -/
def d6Step (p : Int × Int) : Int × Int := (p.2, p.1 + p.2)

/-- The inverse substitution (multiplication by 1 - phi = -1/phi). -/
def d6Inv (p : Int × Int) : Int × Int := (p.2 - p.1, p.1)

/-- The D6 norm form N(a,b) = a^2 + a b - b^2. -/
def d6Norm (a b : Int) : Int := a * a + a * b - b * b

/-- Eigen-action: multiplication by phi and by its conjugate on coordinates. -/
theorem d6_pisot_eigen_action (a b : Int) :
    ZPhi.mul ZPhi.phi ⟨a, b⟩ = ⟨b, a + b⟩ ∧
    ZPhi.mul (ZPhi.conj ZPhi.phi) ⟨a, b⟩ = ⟨a - b, -a⟩ := by
  constructor <;> ext <;> simp [ZPhi.mul, ZPhi.phi] <;> omega

/-- The Pisot substitution is an integer bijection, with determinant -1. -/
theorem d6_pisot_invertible :
    (∀ p : Int × Int, d6Inv (d6Step p) = p) ∧
    (∀ p : Int × Int, d6Step (d6Inv p) = p) ∧
    (0 : Int) * 1 - 1 * 1 = -1 := by
  refine ⟨?_, ?_, by decide⟩
  · rintro ⟨a, b⟩
    ext <;> simp [d6Step, d6Inv] <;> omega
  · rintro ⟨a, b⟩
    ext <;> simp [d6Step, d6Inv] <;> omega

/-- The norm form changes sign under the Pisot substitution, so its parity is invariant. -/
theorem d6_pisot_preserves_parity (a b : Int) :
    d6Norm b (a + b) % 2 = d6Norm a b % 2 := by
  have h : d6Norm b (a + b) = -d6Norm a b := by
    unfold d6Norm
    grind
  rw [h]
  omega

/-- A coordinate (p + q * phi)/2 of the real quadratic field. -/
structure ZPhiHalf where
  p : Int
  q : Int
deriving DecidableEq, Repr, BEq

namespace ZPhiHalf

/-- The element p + q * phi, which is twice the coordinate. -/
def toZPhi (x : ZPhiHalf) : ZPhi := ⟨x.p, x.q⟩

/-- Four times the square of the coordinate, as an element of Z[phi]. -/
def fourSq (x : ZPhiHalf) : ZPhi := toZPhi x * toZPhi x

end ZPhiHalf

/-- Twice the real (phi-) projection of the D6 point a + b phi. -/
def d6Par (a b : Int) : ZPhiHalf := ⟨a, b⟩

/-- Twice the conjugate projection of the D6 point a + b phi. -/
def d6Perp (a b : Int) : ZPhiHalf := ⟨a + b, -b⟩

/-- Orthogonality identity in doubled coordinates: with par = d6Par/2 and
perp = d6Perp/2 this is 4 * (par^2 + perp^2) = 2 a^2 + 2 a b + 3 b^2. -/
theorem d6_ortho_norm_identity (a b : Int) :
    ZPhiHalf.fourSq (d6Par a b) + ZPhiHalf.fourSq (d6Perp a b)
      = (⟨2 * a * a + 2 * a * b + 3 * b * b, 0⟩ : ZPhi) := by
  ext <;> simp [ZPhiHalf.fourSq, ZPhiHalf.toZPhi, d6Par, d6Perp] <;> grind

end E8Simulator.PisotPeriodicity
