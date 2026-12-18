import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.viviani_common_through_the_balls_poles

def solid (_ : Unit) : Res Solid := .ok (ball o 10 ∩ drill 0 5 5 (-12) 12)

end Bench.singular.viviani_common_through_the_balls_poles
