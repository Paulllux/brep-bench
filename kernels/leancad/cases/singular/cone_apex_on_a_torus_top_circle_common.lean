import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.cone_apex_on_a_torus_top_circle_common

def solid (_ : Unit) : Res Solid := .ok (ring o zAxis 30 10 ∩ frustum (vec 0 10 10) (vec 0 30 10) 10 0)

end Bench.singular.cone_apex_on_a_torus_top_circle_common
