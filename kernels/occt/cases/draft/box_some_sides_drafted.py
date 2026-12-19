"""A box with some of its sides drafted about a level. The box from the origin to (`length`,
`width`, `height`). Draft the first `count` of its four sides, taken in the order front (y = 0),
right (x = `length`), back (y = `width`), left (x = 0), with the pull direction +z and the neutral
plane z = `neutral`: each drafted side turns about the line where it meets that plane until it
makes `slope` degrees with the floor, measured inside the solid, so that it leans 90 − `slope`
degrees from the z direction, inward as it rises (outward past a slope of 90). The other sides
stay upright, and the floor and the top are not drafted: each is trimmed or grown to meet the
drafted sides. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
(`draft/box-four-sides`).

The result has six flat faces. Its section at height z is the box's own rectangle with each
drafted side moved in by (z − `neutral`)·cot `slope`."""
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox

from bench import face_through
from draft import drafted
from params import param


def build():
    length, width, height = param("length", 20), param("width", 12), param("height", 10)
    count = round(param("count", 4))  # how many of the sides are drafted
    neutral = param("neutral", 0)  # the neutral plane's height
    draft = 90 - param("slope", 85)  # degrees, inward as the sides rise; negative, outward
    box = BRepPrimAPI_MakeBox(length, width, height).Shape()
    # The sides in their order, front, right, back and left, each picked by its middle.
    middles = [(length / 2, 0, height / 2), (length, width / 2, height / 2),
               (length / 2, width, height / 2), (0, width / 2, height / 2)]
    sides = [face_through(box, middle) for middle in middles[:count]]
    return drafted(box, sides, draft, neutral=(0, 0, neutral))
