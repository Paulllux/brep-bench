import cases.util
open LeanKernel Solid Bench

namespace Bench.scale.plate_drilled_with_ten_thousand_holes

def solid (_ : Unit) : Res Solid := .ok <|
  let at_ := fun (i : Nat) => Surd.ofRat (2 + 4 * (i : Rat))
  cuts (block o (vec 400 400 2))
    ((List.range 100).flatMap fun i => (List.range 100).map fun j => drill (at_ i) (at_ j) 1.5 (-1) 3)

end Bench.scale.plate_drilled_with_ten_thousand_holes
