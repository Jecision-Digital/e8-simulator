import E8Simulator.PisotPeriodicity

/-!
# Group representations and character tables

Explicit character tables, with exact integer / Z[phi] entries, for

* the octahedral group O of order 24 (classes 1, 8, 3, 6, 6),
* the icosahedral group I of order 60 (classes 1, 12, 12, 20, 15),
* the spin (double cover) parts of 2O (order 48) and 2I (order 120).

The rows are checked to be orthonormal with respect to the class-size weighted
inner product; sums of class sizes and of squares of dimensions are checked as
well.  The physical statements are: the icosahedral d-wave irrep H is irreducible
(norm 1), the 6-dimensional T1 + T2 caliper pair has multiplicity norm 2, and a
2p (T1) / 1f (l = 3) mixing is forbidden in I (inner product 0) but allowed once
in O (inner product 1).
-/

namespace E8Simulator.GroupRepresentations

open E8Simulator.PisotPeriodicity

/-! ## Weighted inner products -/

/-- Class-size weighted dot product of two integer character rows. -/
def dotw : List Int → List Int → List Int → Int
  | [], _, _ => 0
  | _, [], _ => 0
  | _, _, [] => 0
  | w :: ws, x :: xs, y :: ys => w * x * y + dotw ws xs ys

/-- Normalized inner product of two integer character rows. -/
def oIp (order : Int) (w χ ψ : List Int) : Int := dotw w χ ψ / order

/-- Class-size weighted dot product of two Z[phi]-valued character rows. -/
def zdotw : List Int → List ZPhi → List ZPhi → ZPhi
  | [], _, _ => 0
  | _, [], _ => 0
  | _, _, [] => 0
  | w :: ws, x :: xs, y :: ys => (⟨w, 0⟩ : ZPhi) * x * y + zdotw ws xs ys

/-- Normalized inner product of two Z[phi]-valued character rows. -/
def zIp (order : Int) (w : List Int) (χ ψ : List ZPhi) : ZPhi :=
  ⟨(zdotw w χ ψ).a / order, (zdotw w χ ψ).b / order⟩

/-- Normalized norm of a Z[phi]-valued character. -/
def zNorm (order : Int) (w : List Int) (χ : List ZPhi) : ZPhi := zIp order w χ χ

/-! ## Octahedral group O (order 24) -/

/-- Class sizes of O: identity, 3-cycles, double transpositions, 4-cycles, transpositions. -/
def oClassSizes : List Int := [1, 8, 3, 6, 6]

def oChi1 : List Int := [1, 1, 1, 1, 1]
def oChi2 : List Int := [2, -1, 2, 0, 0]
def oChi3 : List Int := [3, 0, -1, -1, 1]
def oChi4 : List Int := [3, 0, -1, 1, -1]
def oChi5 : List Int := [1, 1, 1, -1, -1]

/-- The five irreducible characters of O. -/
def oTable : List (List Int) := [oChi1, oChi2, oChi3, oChi4, oChi5]

/-- Dimensions of the five irreducibles of O. -/
def oDims : List Int := [1, 2, 3, 3, 1]

/-- The maximal irreducible dimension of O. -/
def oMaxDim : Int := oDims.foldl (fun m d => max m d) 0

/-- The 3-dimensional irrep T1 of O (the standard representation). -/
def oChiT1 : List Int := oChi3

/-- The l = 3 (f-wave) character of O. -/
def oChiL3 : List Int := [7, 1, -1, -1, -1]

theorem oh_class_sizes_sum : oClassSizes.sum = 24 := by decide

theorem oh_orthonormal :
    oTable.all (fun χ => oTable.all (fun ψ =>
      (dotw oClassSizes χ ψ == (if χ = ψ then (24 : Int) else 0)))) = true := by
  decide

theorem oh_order_and_max_dim :
    oClassSizes.sum = 24 ∧
    (oDims.map (fun d => d * d)).sum = 24 ∧
    oMaxDim = 3 ∧ oMaxDim < 5 := by
  decide

/-! ## Icosahedral group I (order 60) -/

/-- Class sizes of I: identity, 5A, 5B, 3A, 2A. -/
def iClassSizes : List Int := [1, 12, 12, 20, 15]

def iChi1 : List ZPhi := [1, 1, 1, 1, 1]
/-- The 3-dimensional irrep T1 with golden-ratio entries. -/
def iChi3a : List ZPhi := [⟨3, 0⟩, ⟨0, 1⟩, ⟨1, -1⟩, ⟨0, 0⟩, ⟨-1, 0⟩]
/-- The other 3-dimensional irrep T2. -/
def iChi3b : List ZPhi := [⟨3, 0⟩, ⟨1, -1⟩, ⟨0, 1⟩, ⟨0, 0⟩, ⟨-1, 0⟩]
def iChi4 : List ZPhi := [⟨4, 0⟩, ⟨-1, 0⟩, ⟨-1, 0⟩, ⟨1, 0⟩, ⟨0, 0⟩]
def iChi5 : List ZPhi := [⟨5, 0⟩, ⟨0, 0⟩, ⟨0, 0⟩, ⟨-1, 0⟩, ⟨1, 0⟩]

/-- The five irreducible characters of I. -/
def iTable : List (List ZPhi) := [iChi1, iChi3a, iChi3b, iChi4, iChi5]

/-- Dimensions of the five irreducibles of I. -/
def iDims : List Int := [1, 3, 3, 4, 5]

/-- The 3-dimensional irrep T1 of I. -/
def iChiT1 : List ZPhi := iChi3a

/-- The l = 3 (f-wave) character of I. -/
def iChiL3 : List ZPhi := [⟨7, 0⟩, ⟨0, -1⟩, ⟨-1, 1⟩, ⟨1, 0⟩, ⟨-1, 0⟩]

/-- The icosahedral d-wave irrep H (5-dimensional). -/
def chi2 : List ZPhi := iChi5

/-- The 6-dimensional caliper pair T1 + T2 (reducible, multiplicity norm 2). -/
def chi3 : List ZPhi := [⟨6, 0⟩, ⟨1, 0⟩, ⟨1, 0⟩, ⟨0, 0⟩, ⟨-2, 0⟩]

theorem ih_class_sizes_sum : iClassSizes.sum = 60 := by decide

theorem ih_orthonormal :
    iTable.all (fun χ => iTable.all (fun ψ =>
      (zdotw iClassSizes χ ψ == (if χ = ψ then (⟨60, 0⟩ : ZPhi) else 0)))) = true := by
  decide

/-- The caliper pair is the pointwise sum of the two 3-dimensional irreps. -/
theorem chi3_eq_T1_add_T2 :
    chi3 = List.zipWith (fun x y => x + y) iChi3a iChi3b := by
  decide

/-- The l = 3 character of I decomposes as T2 + G (3 + 4 = 7). -/
theorem ih_l3_decomposition :
    zIp 60 iClassSizes iChiL3 iChi3b = 1 ∧
    zIp 60 iClassSizes iChiL3 iChi4 = 1 ∧
    zIp 60 iClassSizes iChiL3 iChiT1 = 0 := by
  decide

theorem ih_order_and_dwave_irrep :
    iClassSizes.sum = 60 ∧
    (iDims.map (fun d => d * d)).sum = 60 ∧
    zNorm 60 iClassSizes chi2 = 1 ∧
    zNorm 60 iClassSizes chi3 = 2 := by
  decide

/-- A 2p / 1f mixing is forbidden in I but allowed (once) in O. -/
theorem ih_forbids_2p_1f_mixing :
    zIp 60 iClassSizes iChiT1 iChiL3 = 0 ∧
    oIp 24 oClassSizes oChiT1 oChiL3 = 1 := by
  decide

/-! ## Double covers 2O (order 48) and 2I (order 120) -/

/-- Dimensions of the spinor (double-valued) irreducibles of 2O. -/
def twoOSpinorDims : List Int := [2, 2, 4]

/-- The maximal spinor dimension of 2O. -/
def twoOMaxSpinDim : Int := twoOSpinorDims.foldl (fun m d => max m d) 0

/-- Dimensions of the spinor irreducibles of 2I. -/
def twoISpinorDims : List Int := [2, 2, 4, 6]

/-- Class sizes of 2I = SL(2,5) (nine classes). -/
def twoIClassSizes : List Int := [1, 1, 12, 12, 12, 12, 20, 20, 30]

/-- The j = 5/2 spinor character of 2I (dimension 6). -/
def chiSpin5_2 : List Int := [6, -6, -1, 1, 1, -1, 0, 0, 0]

theorem twoi_class_sizes_sum : twoIClassSizes.sum = 120 := by decide

theorem double_cover_2o_vs_2i_spinor :
    (twoOSpinorDims.map (fun d => d * d)).sum = 24 ∧
    twoOMaxSpinDim = 4 ∧ twoOMaxSpinDim < 6 ∧
    (twoISpinorDims.map (fun d => d * d)).sum = 60 ∧
    twoIClassSizes.sum = 120 ∧
    oIp 120 twoIClassSizes chiSpin5_2 chiSpin5_2 = 1 ∧
    chiSpin5_2 = [6, -6, -1, 1, 1, -1, 0, 0, 0] := by
  decide

end E8Simulator.GroupRepresentations
