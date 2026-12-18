import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.cone_along_a_cylinders_wall_common

def solid (_ : Unit) : Res Solid := .ok (drill 0 0 10 0 10 ∩ frustum (vec (-10) 0 0) (vec (-10) 0 10) 5 0)

end Bench.singular.cone_along_a_cylinders_wall_common
