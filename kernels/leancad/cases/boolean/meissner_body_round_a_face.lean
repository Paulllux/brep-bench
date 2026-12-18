import cases.boolean.meissner_body_round_a_corner
open LeanKernel Solid Bench Bench.boolean.meissner_body_round_a_corner

namespace Bench.boolean.meissner_body_round_a_face

def solid (_ : Unit) : Res Solid := meissner [(a, b, c, d), (b, c, a, d), (c, a, b, d)]

end Bench.boolean.meissner_body_round_a_face
