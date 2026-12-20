import cases.boolean.meissner_body_round_a_corner
open LeanKernel Solid Bench Bench.boolean.meissner_body_round_a_corner

namespace Bench.offset.meissner_body_grown

-- (The kernel refuses: "a torus's face between no two circles about its axis", the lemons' faces being bounded by
-- meridian arcs. So too grown piece by piece, the lemons in their wedges and the rest, and united.)
def solid (_ : Unit) : Res Solid := do (← Bench.boolean.meissner_body_round_a_corner.solid ()).grown 1

end Bench.offset.meissner_body_grown
