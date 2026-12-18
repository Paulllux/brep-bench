import cases.boolean.meissner_body_round_a_corner
open LeanKernel Solid Bench

namespace Bench.offset.reuleaux_tetrahedron_grown

-- (The kernel refuses: "two surfaces touch too closely to be told apart" at a corner, on the crossing of a cone of
-- the corner's ball and a sphere. So too as the solid with what is `wrapped` round it.)
def solid (_ : Unit) : Res Solid := Bench.boolean.meissner_body_round_a_corner.reuleaux.grown 1

end Bench.offset.reuleaux_tetrahedron_grown
