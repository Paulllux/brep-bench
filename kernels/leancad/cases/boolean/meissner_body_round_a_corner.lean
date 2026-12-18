import cases.util
open LeanKernel Solid Bench

namespace Bench.boolean.meissner_body_round_a_corner

def a : P3 := o
def b : P3 := vec 10 0 0
def c : P3 := vec 5 (5 * root 3) 0
def d : P3 := vec 5 (ratio 5 3 * root 3) (ratio 10 3 * root 6)

/-- The Reuleaux tetrahedron of width 10. -/
def reuleaux : Solid := ball a 10 ∩ ball b 10 ∩ ball c 10 ∩ ball d 10

/-- The half space bounded by the plane through `p`, `q` and `r` that holds `towards`. -/
def sideOf (p q r towards : P3) : Solid :=
  let n := (q - p).cross (r - p)
  if (n.dot towards - n.dot p).sign ≤ 0 then halfSpace n (n.dot p) else halfSpace (-n) (-(n.dot p))

/-- The lemon about the edge `x y` (opposite edge `z w`): the arc of radius 10 from `x` to `y` whose centre is 5√3
past the axis, turned about it. Drawn about the z axis, then placed in the frame of the edge. -/
def lemon (x y z w : P3) : Res Solid := do
  let l ← revolvePath (0, -5) [.arc (-(5 * root 3), 0) true (0, 5), .to (0, -5)]
  let mid := (x + y).smul (ratio 1 2)
  let k := (y - x).smul (ratio 1 10)
  let i := (z - w).smul (ratio 1 10)
  let j := ((z + w).smul (ratio 1 2) - mid).smul (root 2 * ratio 1 10)
  l.placed mid i j k

/-- The wedge about the edge `x y` that faces away from the opposite edge `z w`: past the plane `x y z` from `w`, and past
`x y w` from `z`. -/
def wedge (x y z w : P3) : Solid := sideOf x y z (z + z - w) ∩ sideOf x y w (w + w - z)

/-- The Reuleaux tetrahedron with these edges rounded, each given by its ends and the two opposite corners: each edge's
wedge cut away, and the lemon about it, which lies within the tetrahedron, put back in the wedge.
(As `reuleaux ∩ ⋂ (lemon ∪ outside the wedge)` the kernel refuses, "a loop is open", at the ends of the edges.) -/
def meissner (edges : List (P3 × P3 × P3 × P3)) : Res Solid := do
  let outside := cuts reuleaux (edges.map fun (x, y, z, w) => wedge x y z w)
  let inside ← edges.mapM fun (x, y, z, w) => do return wedge x y z w ∩ (← lemon x y z w)
  return unions (outside :: inside)

def solid (_ : Unit) : Res Solid := meissner [(a, b, c, d), (a, c, b, d), (a, d, b, c)]

end Bench.boolean.meissner_body_round_a_corner
