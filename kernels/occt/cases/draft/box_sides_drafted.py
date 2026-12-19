"""A box with its four sides drafted about a level. The box from the origin to (`length`, `width`,
`height`). Draft its four sides, with the pull direction +z and the neutral plane z = `neutral`:
each side turns about the line where it meets that plane until it makes `slope` degrees with the
floor, measured inside the solid, so that it leans 90 − `slope` degrees from the z direction,
inward as it rises (outward past a slope of 90). The floor and the top are not drafted: each is
trimmed or grown to meet the drafted sides. Its numbers from `BREP_BENCH_PARAMS`, the public
instance's where not given (`draft/box-four-sides`).

The result is a frustum of a rectangular pyramid, with six faces. Its section at height z is the
box's own rectangle inset (z − `neutral`)·cot `slope` on every side."""
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox

from draft import box_sides, drafted
from params import param


def build():
    size = (param("length", 20), param("width", 12), param("height", 10))
    neutral = param("neutral", 0)  # the neutral plane's height
    draft = 90 - param("slope", 85)  # degrees, inward as the sides rise; negative, outward
    box = BRepPrimAPI_MakeBox(*size).Shape()
    return drafted(box, box_sides(box, (0, 0, 0), size), draft, neutral=(0, 0, neutral))
