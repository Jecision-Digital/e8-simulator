import Std

/-!
# Regge geometry: integer certificates for the v0.7-W4 anchors

Four purely integer theorems (zero Mathlib, zero `sorry`, zero `native_decide`):

* `regular_tet_two_gram_det`: the regular tetrahedron doubled Gram matrix
  `2G = [[2,1,1],[1,2,1],[1,1,2]]` has determinant `4`;
* `regular_tet_schlafli_symmetry`: the symmetric dihedral Gram matrix
  `[[a,b,b],[b,a,b],[b,b,a]]` has determinant `(a+2b)(a-b)^2`;
* `two_wall_characteristic_identities`: the two-level double-wall branches
  `λ±` satisfy `λ±^2 - ΔV λ± - 4(tc)^2 = 0` and
  `ΔV^2 + 16(tc)^2 = (λ+ - λ-)^2`;
* `whitney_tet_curl_annihilates_grad`: the six constant integer Whitney curl
  vectors annihilate every tet edge gradient, locking `S^(1) d_0 ≡ 0`
  (and `ΔS^(1) d_0 ≡ 0`) in exact integer arithmetic.
-/

namespace E8Simulator.ReggeGeometry

/-- Determinant of a 3x3 integer matrix, entries in row-major order. -/
def det3 (a00 a01 a02 a10 a11 a12 a20 a21 a22 : Int) : Int :=
  a00 * (a11 * a22 - a12 * a21)
    - a01 * (a10 * a22 - a12 * a20)
    + a02 * (a10 * a21 - a11 * a20)

/-- The regular tetrahedron doubled Gram matrix has determinant four. -/
theorem regular_tet_two_gram_det :
    det3 2 1 1 1 2 1 1 1 2 = 4 := by
  unfold det3
  decide

/-- Schläfli symmetry: the symmetric 3x3 Gram matrix with off-diagonal `b`
factors into `(a + 2b)(a - b)^2`. -/
theorem regular_tet_schlafli_symmetry (a b : Int) :
    det3 a b b b a b b b a = (a + 2 * b) * (a - b) * (a - b) := by
  unfold det3
  grind

/-- Two-wall characteristic identities: branches with sum `ΔV` and product
`-4(tc)^2` satisfy the quadratic and the discriminant identity. -/
theorem two_wall_characteristic_identities
    (lp lm dv tc : Int)
    (hsum : lp + lm = dv)
    (hprod : lp * lm = -4 * (tc * tc)) :
    lp * lp - dv * lp - 4 * (tc * tc) = 0 ∧
    lm * lm - dv * lm - 4 * (tc * tc) = 0 ∧
    dv * dv + 16 * (tc * tc) = (lp - lm) * (lp - lm) := by
  refine ⟨?_, ?_, ?_⟩
  · grind
  · grind
  · grind

/-- Constant integer Whitney curl vector in the tet edge basis. -/
structure Vec3 where
  x : Int
  y : Int
  z : Int

def c0 : Vec3 := ⟨0, -2, 2⟩
def c1 : Vec3 := ⟨2, 0, -2⟩
def c2 : Vec3 := ⟨-2, 2, 0⟩
def c3 : Vec3 := ⟨0, 0, 2⟩
def c4 : Vec3 := ⟨0, -2, 0⟩
def c5 : Vec3 := ⟨2, 0, 0⟩

/-- Weighted curl sum over the six local edges `(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)`
with edge gradient differences `g_m = f_b - f_a`. -/
def curlSum (f0 f1 f2 f3 : Int) : Vec3 :=
  let g0 := f1 - f0
  let g1 := f2 - f0
  let g2 := f3 - f0
  let g3 := f2 - f1
  let g4 := f3 - f1
  let g5 := f3 - f2
  ⟨g0 * c0.x + g1 * c1.x + g2 * c2.x + g3 * c3.x + g4 * c4.x + g5 * c5.x,
   g0 * c0.y + g1 * c1.y + g2 * c2.y + g3 * c3.y + g4 * c4.y + g5 * c5.y,
   g0 * c0.z + g1 * c1.z + g2 * c2.z + g3 * c3.z + g4 * c4.z + g5 * c5.z⟩

/-- The six constant Whitney curl vectors annihilate every edge gradient,
locking the exact discrete de Rham identity `S^(1) d_0 ≡ 0` and
`ΔS^(1) d_0 ≡ 0`. -/
theorem whitney_tet_curl_annihilates_grad (f0 f1 f2 f3 : Int) :
    curlSum f0 f1 f2 f3 = ⟨0, 0, 0⟩ := by
  unfold curlSum c0 c1 c2 c3 c4 c5
  grind

end E8Simulator.ReggeGeometry
