"""A slot punched by a drum with some of its ends rounded. A plate, the box from (0, −`width`/2, 0)
to (`length`, `width`/2, `thickness`), with a slot punched through it by a drum pushed through it.

The drum is a solid cylinder of radius `radius` lying on its side, its axis along x and `span`
long from end to end. `rounded` of its two ends have their rims rounded: none, the end at +x
alone, or both. A rounded end keeps a flat disc of radius `flat` about the axis, and the rim
round it is rounded to radius `radius` − `flat`; with `flat` 0 a rounded end is a hemisphere.

It slides without turning along (0, sin `tilt`, cos `tilt`), `tilt` degrees from +z toward +y,
square to its axis. The middle of its axis passes through the middle of the plate. It starts where
its axis is 2.5 · `radius` below the plate's underside and stops where it is 3.5 · `radius` above
the plate's top. Cut from the plate everything the drum passes through. Its numbers from
`BREP_BENCH_PARAMS`, the public instance's where not given (`swept/drum-pushed-through-plate`)."""
from math import cos, radians, sin

from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.GeomAbs import GeomAbs_CurveType
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopoDS import TopoDS
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused
from params import param
from sweep import cut, found, plane, slid


def rims_rounded(drum, ends, radius):
    """`drum`, a cylinder along x, with the rims of its ends at the heights `ends` along x rounded
    to `radius`: each rim the circle about the axis in its end's plane."""
    if not ends:
        return drum
    fillet = BRepFilletAPI_MakeFillet(drum)
    for edge in found(drum, TopAbs_EDGE):
        curve = BRepAdaptor_Curve(TopoDS.Edge(edge))
        if (curve.GetType() == GeomAbs_CurveType.GeomAbs_Circle
                and any(abs(curve.Circle().Location().X() - x) < 1e-9 * (1 + abs(x))
                        for x in ends)):
            fillet.Add(radius, TopoDS.Edge(edge))
    assert fillet.NbContours() == len(ends), f"{fillet.NbContours()} rims for {len(ends)} ends"
    fillet.Build()
    if not fillet.IsDone():
        raise Refused(f"BRepFilletAPI_MakeFillet could not round the drum's rim to {radius:g}, "
                      "the drum's own radius or under it")
    return fillet.Shape()


def build():
    length, width, thickness = param("length", 20), param("width", 10), param("thickness", 4)
    tilt = radians(param("tilt", 0))
    radius, span = param("radius", 2), param("span", 8)
    rounded = round(param("rounded", 0))  # how many of the ends are rounded, the one at +x first
    rim = radius - param("flat", 0)  # the radius a rounded end's rim is rounded to
    along = (0, sin(tilt), cos(tilt))
    # The drum where it starts, its axis 2.5 radii below the plate's underside: back along the
    # push from the middle of the plate. `start` is the middle of its end nearer x = 0.
    back = (thickness / 2 + 2.5 * radius) / along[2]
    start = (length / 2 - span / 2, -back * along[1], -2.5 * radius)
    drum = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(*start), gp.DX_s()), radius, span).Shape()
    tool = rims_rounded(drum, [start[0] + span, start[0]][:rounded], rim)
    # The slide, until the drum's axis is 3.5 radii above the plate's top.
    travel = (thickness + 6 * radius) / along[2]
    push = tuple(travel * c for c in along)
    # The drum is a body of revolution about its axis, and the push is square to that axis. At a
    # point of its side or of a round the normal lies in the plane through the axis and the point
    # (or, where a round meets the flat left of its end, along the axis), so it is square to the
    # push where that plane is: on the plane through the axis square to the push, which cuts the
    # side along two of its lines and each round along two arcs of its tube's circles (a
    # hemisphere along half a great circle). The flat ends slide in their own planes.
    across = plane(start, along, reach=span + radius)
    swept = slid(tool, push, [across])
    plate = BRepPrimAPI_MakeBox(gp_Pnt(0, -width / 2, 0), gp_Pnt(length, width / 2, thickness))
    return cut(plate.Shape(), swept)
