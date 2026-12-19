import Std

/-!
# Chiral halving

Exact complex numbers over Int (Gaussian integers), 2x2 matrices over them, and the
chiral-halving change of basis Us = [[I, I], [iI, -iI]].

All identities are proved exactly; there is no floating point approximation and no
analytic input.  The two block theorems (chiral_block_offdiag, chiral_sq_block_diag)
are stated for generic 2x2 complex blocks W, K, A, i.e. they hold for arbitrary
2x2 complex matrices, not just scalars.
-/

namespace E8Simulator.ChiralHalving

/-! ## Gaussian integers -/

/-- Exact complex numbers with integer real and imaginary parts. -/
structure CInt where
  re : Int
  im : Int
deriving DecidableEq, Repr, BEq

namespace CInt

def add (x y : CInt) : CInt := ⟨x.re + y.re, x.im + y.im⟩
def neg (x : CInt) : CInt := ⟨-x.re, -x.im⟩
def sub (x y : CInt) : CInt := ⟨x.re - y.re, x.im - y.im⟩
def mul (x y : CInt) : CInt :=
  ⟨x.re * y.re - x.im * y.im, x.re * y.im + x.im * y.re⟩

instance : Add CInt := ⟨add⟩
instance : Neg CInt := ⟨neg⟩
instance : Sub CInt := ⟨sub⟩
instance : Mul CInt := ⟨mul⟩
instance : Zero CInt := ⟨⟨0, 0⟩⟩
instance : One CInt := ⟨⟨1, 0⟩⟩
instance : SMul Int CInt := ⟨fun k z => ⟨k * z.re, k * z.im⟩⟩

/-- Complex conjugation. -/
def conj (x : CInt) : CInt := ⟨x.re, -x.im⟩

/-- The imaginary unit. -/
def ii : CInt := ⟨0, 1⟩

/-- Embedding of the integers. -/
def ofInt (n : Int) : CInt := ⟨n, 0⟩

@[simp] theorem add_re (x y : CInt) : (x + y).re = x.re + y.re := rfl
@[simp] theorem add_im (x y : CInt) : (x + y).im = x.im + y.im := rfl
@[simp] theorem neg_re (x : CInt) : (-x).re = -x.re := rfl
@[simp] theorem neg_im (x : CInt) : (-x).im = -x.im := rfl
@[simp] theorem sub_re (x y : CInt) : (x - y).re = x.re - y.re := rfl
@[simp] theorem sub_im (x y : CInt) : (x - y).im = x.im - y.im := rfl
@[simp] theorem mul_re (x y : CInt) : (x * y).re = x.re * y.re - x.im * y.im := rfl
@[simp] theorem mul_im (x y : CInt) : (x * y).im = x.re * y.im + x.im * y.re := rfl
@[simp] theorem zero_re : (0 : CInt).re = 0 := rfl
@[simp] theorem zero_im : (0 : CInt).im = 0 := rfl
@[simp] theorem one_re : (1 : CInt).re = 1 := rfl
@[simp] theorem one_im : (1 : CInt).im = 0 := rfl
@[simp] theorem conj_re (x : CInt) : (conj x).re = x.re := rfl
@[simp] theorem conj_im (x : CInt) : (conj x).im = -x.im := rfl
@[simp] theorem ii_re : ii.re = 0 := rfl
@[simp] theorem ii_im : ii.im = 1 := rfl
@[simp] theorem smul_re (k : Int) (z : CInt) : (k • z).re = k * z.re := rfl
@[simp] theorem smul_im (k : Int) (z : CInt) : (k • z).im = k * z.im := rfl

@[ext] theorem ext {x y : CInt} (hre : x.re = y.re) (him : x.im = y.im) : x = y := by
  cases x
  cases y
  simp_all

theorem mul_comm (x y : CInt) : x * y = y * x := by ext <;> simp <;> grind
theorem mul_assoc (x y z : CInt) : x * y * z = x * (y * z) := by ext <;> simp <;> grind
theorem one_mul (x : CInt) : 1 * x = x := by ext <;> simp <;> grind
theorem mul_one (x : CInt) : x * 1 = x := by ext <;> simp <;> grind
theorem add_zero (x : CInt) : x + 0 = x := by ext <;> simp <;> grind
theorem zero_add (x : CInt) : 0 + x = x := by ext <;> simp <;> grind
theorem conj_mul (x y : CInt) : conj (x * y) = conj x * conj y := by ext <;> simp <;> grind
theorem conj_add (x y : CInt) : conj (x + y) = conj x + conj y := by ext <;> simp <;> omega
theorem conj_sub (x y : CInt) : conj (x - y) = conj x - conj y := by ext <;> simp <;> omega
theorem conj_neg (x : CInt) : conj (-x) = -conj x := by ext <;> simp <;> omega
theorem conj_conj (x : CInt) : conj (conj x) = x := by ext <;> simp <;> omega
theorem conj_one : conj (1 : CInt) = 1 := by decide
@[simp] theorem conj_ii : conj ii = -ii := rfl
@[simp] theorem ii_mul_ii : ii * ii = -1 := by decide

end CInt

/-! ## 2x2 matrices -/

/-- A 2 by 2 matrix with entries in an arbitrary type. -/
structure Mat2 (a : Type) where
  e00 : a
  e01 : a
  e10 : a
  e11 : a
deriving DecidableEq, Repr

namespace Mat2

variable {a : Type}

instance [Zero a] : Zero (Mat2 a) := ⟨⟨0, 0, 0, 0⟩⟩
instance [Zero a] [One a] : One (Mat2 a) := ⟨⟨1, 0, 0, 1⟩⟩
instance [Add a] : Add (Mat2 a) :=
  ⟨fun x y => ⟨x.e00 + y.e00, x.e01 + y.e01, x.e10 + y.e10, x.e11 + y.e11⟩⟩
instance [Neg a] : Neg (Mat2 a) :=
  ⟨fun x => ⟨-x.e00, -x.e01, -x.e10, -x.e11⟩⟩
instance [Sub a] : Sub (Mat2 a) :=
  ⟨fun x y => ⟨x.e00 - y.e00, x.e01 - y.e01, x.e10 - y.e10, x.e11 - y.e11⟩⟩
instance [Mul a] [Add a] : Mul (Mat2 a) :=
  ⟨fun x y =>
    ⟨x.e00 * y.e00 + x.e01 * y.e10,
     x.e00 * y.e01 + x.e01 * y.e11,
     x.e10 * y.e00 + x.e11 * y.e10,
     x.e10 * y.e01 + x.e11 * y.e11⟩⟩
instance [SMul Int a] : SMul Int (Mat2 a) :=
  ⟨fun k x => ⟨k • x.e00, k • x.e01, k • x.e10, k • x.e11⟩⟩

@[simp] theorem add_e00 [Add a] (x y : Mat2 a) : (x + y).e00 = x.e00 + y.e00 := rfl
@[simp] theorem add_e01 [Add a] (x y : Mat2 a) : (x + y).e01 = x.e01 + y.e01 := rfl
@[simp] theorem add_e10 [Add a] (x y : Mat2 a) : (x + y).e10 = x.e10 + y.e10 := rfl
@[simp] theorem add_e11 [Add a] (x y : Mat2 a) : (x + y).e11 = x.e11 + y.e11 := rfl
@[simp] theorem neg_e00 [Neg a] (x : Mat2 a) : (-x).e00 = -x.e00 := rfl
@[simp] theorem neg_e01 [Neg a] (x : Mat2 a) : (-x).e01 = -x.e01 := rfl
@[simp] theorem neg_e10 [Neg a] (x : Mat2 a) : (-x).e10 = -x.e10 := rfl
@[simp] theorem neg_e11 [Neg a] (x : Mat2 a) : (-x).e11 = -x.e11 := rfl
@[simp] theorem sub_e00 [Sub a] (x y : Mat2 a) : (x - y).e00 = x.e00 - y.e00 := rfl
@[simp] theorem sub_e01 [Sub a] (x y : Mat2 a) : (x - y).e01 = x.e01 - y.e01 := rfl
@[simp] theorem sub_e10 [Sub a] (x y : Mat2 a) : (x - y).e10 = x.e10 - y.e10 := rfl
@[simp] theorem sub_e11 [Sub a] (x y : Mat2 a) : (x - y).e11 = x.e11 - y.e11 := rfl
@[simp] theorem zero_e00 [Zero a] : (0 : Mat2 a).e00 = 0 := rfl
@[simp] theorem zero_e01 [Zero a] : (0 : Mat2 a).e01 = 0 := rfl
@[simp] theorem zero_e10 [Zero a] : (0 : Mat2 a).e10 = 0 := rfl
@[simp] theorem zero_e11 [Zero a] : (0 : Mat2 a).e11 = 0 := rfl
@[simp] theorem one_e00 [Zero a] [One a] : (1 : Mat2 a).e00 = 1 := rfl
@[simp] theorem one_e01 [Zero a] [One a] : (1 : Mat2 a).e01 = 0 := rfl
@[simp] theorem one_e10 [Zero a] [One a] : (1 : Mat2 a).e10 = 0 := rfl
@[simp] theorem one_e11 [Zero a] [One a] : (1 : Mat2 a).e11 = 1 := rfl
@[simp] theorem mul_e00 [Mul a] [Add a] (x y : Mat2 a) :
    (x * y).e00 = x.e00 * y.e00 + x.e01 * y.e10 := rfl
@[simp] theorem mul_e01 [Mul a] [Add a] (x y : Mat2 a) :
    (x * y).e01 = x.e00 * y.e01 + x.e01 * y.e11 := rfl
@[simp] theorem mul_e10 [Mul a] [Add a] (x y : Mat2 a) :
    (x * y).e10 = x.e10 * y.e00 + x.e11 * y.e10 := rfl
@[simp] theorem mul_e11 [Mul a] [Add a] (x y : Mat2 a) :
    (x * y).e11 = x.e10 * y.e01 + x.e11 * y.e11 := rfl
@[simp] theorem smul_e00 [SMul Int a] (k : Int) (x : Mat2 a) : (k • x).e00 = k • x.e00 := rfl
@[simp] theorem smul_e01 [SMul Int a] (k : Int) (x : Mat2 a) : (k • x).e01 = k • x.e01 := rfl
@[simp] theorem smul_e10 [SMul Int a] (k : Int) (x : Mat2 a) : (k • x).e10 = k • x.e10 := rfl
@[simp] theorem smul_e11 [SMul Int a] (k : Int) (x : Mat2 a) : (k • x).e11 = k • x.e11 := rfl

@[ext] theorem ext {a : Type} {x y : Mat2 a}
    (h00 : x.e00 = y.e00) (h01 : x.e01 = y.e01) (h10 : x.e10 = y.e10) (h11 : x.e11 = y.e11) :
    x = y := by
  cases x
  cases y
  simp_all

end Mat2

/-! ## Conjugate transpose -/

/-- A conjugation operation, used to define the conjugate transpose. -/
class StarOp (a : Type) where
  star : a -> a

export StarOp (star)

instance : StarOp CInt := ⟨CInt.conj⟩
instance [StarOp a] : StarOp (Mat2 a) :=
  ⟨fun M => ⟨star M.e00, star M.e10, star M.e01, star M.e11⟩⟩

/-- Conjugate transpose of a 2x2 matrix, with respect to a conjugation on entries. -/
def conjT {a : Type} [StarOp a] (M : Mat2 a) : Mat2 a := star M

@[simp] theorem star_cint (z : CInt) : star z = CInt.conj z := rfl
@[simp] theorem star_e00 {a : Type} [StarOp a] (M : Mat2 a) : (star M).e00 = star M.e00 := rfl
@[simp] theorem star_e01 {a : Type} [StarOp a] (M : Mat2 a) : (star M).e01 = star M.e10 := rfl
@[simp] theorem star_e10 {a : Type} [StarOp a] (M : Mat2 a) : (star M).e10 = star M.e01 := rfl
@[simp] theorem star_e11 {a : Type} [StarOp a] (M : Mat2 a) : (star M).e11 = star M.e11 := rfl
@[simp] theorem conjT_e00 {a : Type} [StarOp a] (M : Mat2 a) : (conjT M).e00 = star M.e00 := rfl
@[simp] theorem conjT_e01 {a : Type} [StarOp a] (M : Mat2 a) : (conjT M).e01 = star M.e10 := rfl
@[simp] theorem conjT_e10 {a : Type} [StarOp a] (M : Mat2 a) : (conjT M).e10 = star M.e01 := rfl
@[simp] theorem conjT_e11 {a : Type} [StarOp a] (M : Mat2 a) : (conjT M).e11 = star M.e11 := rfl

/-! ## The chiral halves -/

/-- Two by two complex matrices. -/
abbrev M2 := Mat2 CInt

/-- Four by four complex matrices, as 2x2 block matrices of 2x2 blocks. -/
abbrev M4 := Mat2 M2

/-- i times the 2x2 identity. -/
def iMat : M2 := ⟨CInt.ii, 0, 0, CInt.ii⟩

/-- Us = [[I, I], [iI, -iI]], the (unscaled) chiral-halving basis change. -/
def Us : M4 := ⟨1, 1, iMat, -iMat⟩

/-- The generator Gamma4 = [[0, -iI], [iI, 0]], which Us diagonalizes. -/
def gamma4 : M4 := ⟨0, -iMat, iMat, 0⟩

/-- The generator beta = diag(I, -I), which Us makes off-diagonal. -/
def betaM : M4 := ⟨1, 0, 0, -1⟩

/-- The diagonal matrix diag(I, -I) as a 2x2 block matrix. -/
def diagM : M4 := ⟨1, 0, 0, -1⟩

/-- The off-diagonal matrix [[0, I], [I, 0]] as a 2x2 block matrix. -/
def offM : M4 := ⟨0, 1, 1, 0⟩

/-- iMat is i times the identity. -/
theorem iMat_mul_iMat : iMat * iMat = -(1 : M2) := by
  ext <;> simp [iMat] <;> decide

/-- The change of basis is unitary up to a factor of two: Us^dagger Us = 2 I. -/
theorem u_sigma_unitary_scaled : conjT Us * Us = (2 : Int) • (1 : M4) := by
  ext <;> simp [Us, iMat] <;> grind

/-- Conjugating a chiral block matrix by Us puts it in off-diagonal normal form. -/
theorem chiral_block_offdiag (W K : M2) :
    conjT Us * (⟨W, K, K, -W⟩ : M4) * Us
      = (2 : Int) • (⟨0, W - iMat * K, W + iMat * K, 0⟩ : M4) := by
  ext <;> simp [Us, iMat] <;> grind

/-- The square of the off-diagonal block matrix is diagonal, with blocks A^dagger A, A A^dagger. -/
theorem chiral_sq_block_diag (A : M2) :
    (⟨0, conjT A, A, 0⟩ : M4) * (⟨0, conjT A, A, 0⟩ : M4)
      = (⟨conjT A * A, 0, 0, A * conjT A⟩ : M4) := by
  ext <;> simp <;> grind

/-- Us diagonalizes Gamma4 and off-diagonalizes beta. -/
theorem caliper_gamma4_diag_and_beta_offdiag :
    conjT Us * gamma4 * Us = (2 : Int) • diagM ∧
    conjT Us * betaM * Us = (2 : Int) • offM := by
  constructor
  . ext <;> simp [Us, iMat, gamma4, diagM] <;> grind
  . ext <;> simp [Us, iMat, betaM, offM] <;> grind

/-! ## Trace and determinant -/

/-- Matrix trace. -/
def trace (M : M2) : CInt := M.e00 + M.e11

/-- Matrix determinant. -/
def det2 (M : M2) : CInt := M.e00 * M.e11 - M.e01 * M.e10

theorem trace_mul_comm (A B : M2) : trace (A * B) = trace (B * A) := by
  ext <;> simp [trace] <;> grind

theorem mul_assoc_M2 (A B C : M2) : A * B * C = A * (B * C) := by
  ext <;> simp <;> grind

theorem one_mul_M2 (A : M2) : 1 * A = A := by
  ext <;> simp <;> grind

theorem mul_one_M2 (A : M2) : A * 1 = A := by
  ext <;> simp <;> grind

theorem det_mul (A B : M2) : det2 (A * B) = det2 A * det2 B := by
  ext <;> simp [det2] <;> grind

theorem det_conjT (A : M2) : det2 (conjT A) = CInt.conj (det2 A) := by
  ext <;> simp [det2, CInt.conj_mul, CInt.conj_sub] <;> grind

theorem det_one : det2 (1 : M2) = 1 := by decide

end E8Simulator.ChiralHalving
