import cases.util
open LeanKernel Solid Bench

namespace Bench.singular.ball_pole_on_a_frustums_rim_united_turned

def solid (_ : Unit) : Res Solid := .ok (frustum o (vec 0 0 10) 30 10 ∪ ball (vec 0 (-10) 0) 10)

end Bench.singular.ball_pole_on_a_frustums_rim_united_turned
