"""A slot punched by a drum pushed aslant. A plate, the box from (0, −`width`/2, 0) to (`length`,
`width`/2, `thickness`), with a slot punched through it by a drum pushed through it aslant.

The drum is a solid cylinder of radius `radius` lying on its side, its axis along x and `span`
long, its ends flat. It slides without turning along the direction that makes `lean` degrees with
its axis (with +x), the part of that direction square to the axis turned `tilt` degrees from +z
toward +y. The middle of its axis passes through the middle of the plate. It starts where its axis
is 2.5 · `radius` below the plate's underside and stops where it is 3.5 · `radius` above the
plate's top. Cut from the plate everything the drum passes through. Its numbers from
`BREP_BENCH_PARAMS`, the public instance's where not given (`swept/drum-pushed-through-plate`)."""
from math import cos, radians, sin

from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp, gp_Ax2, gp_Pnt

from params import param
from sweep import cut, plane, slid


def build():
    length, width, thickness = param("length", 20), param("width", 10), param("thickness", 4)
    lean, tilt = radians(param("lean", 90)), radians(param("tilt", 0))
    radius, span = param("radius", 2), param("span", 8)
    along = (cos(lean), sin(lean) * sin(tilt), sin(lean) * cos(tilt))
    # The drum where it starts, its axis 2.5 radii below the plate's underside: back along the
    # push from the middle of the plate. `start` is the middle of its end nearer x = 0.
    back = (thickness / 2 + 2.5 * radius) / along[2]
    start = (length / 2 - span / 2 - back * along[0], -back * along[1], -2.5 * radius)
    drum = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(*start), gp.DX_s()), radius, span).Shape()
    # The slide, until the drum's axis is 3.5 radii above the plate's top.
    travel = (thickness + 6 * radius) / along[2]
    push = tuple(travel * c for c in along)
    # The drum's side, at angle t about its axis, has normal (0, cos t, sin t), square to the push
    # where cos t · push_y + sin t · push_z = 0: its two lines in the plane through its axis
    # square to (0, push_y, push_z), the push's part across the axis. Its flat ends lead or trail
    # all over where the push leans along the axis, and slide in their own planes where it does
    # not.
    across = plane(start, (0, along[1], along[2]), reach=span + radius)
    swept = slid(drum, push, [across])
    plate = BRepPrimAPI_MakeBox(gp_Pnt(0, -width / 2, 0), gp_Pnt(length, width / 2, thickness))
    return cut(plate.Shape(), swept)
