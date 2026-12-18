import cases.util
open LeanKernel Solid Bench

namespace Bench.tangent.equal_tori_side_by_side_common

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 10 2 ∩ ring (vec 6 0 0) zAxis 10 2)

end Bench.tangent.equal_tori_side_by_side_common
