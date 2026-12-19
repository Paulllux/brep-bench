"""A disc with any number of holes indexed around it. A round disc of radius `radius` on the z
axis, from z = −`thickness` to z = 0. `count` round holes of radius `hole` go straight through it
along z, their axes on the circle of radius `circle` about the z axis: the first at (`circle`, 0),
and each of the others the first turned about the z axis by one more `count`-th of a turn. Cut
them one after another, each hole its own cut, each cutting cylinder running past both faces of
the disc. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
(`boolean/indexed-pattern`)."""
import math

from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepBuilderAPI import BRepBuilderAPI_Transform
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp, gp_Ax2, gp_Pnt, gp_Trsf

from bench import Refused
from params import param


def build():
    radius, thickness = param("radius", 20), param("thickness", 5)
    count = round(param("count", 6))
    circle, hole = param("circle", 12), param("hole", 2)
    disc = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(0, 0, -thickness), gp.DZ_s()),
                                    radius, thickness).Shape()
    # The first drill, at (circle, 0), runs 1 past both faces.
    first = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(circle, 0, -thickness - 1), gp.DZ_s()),
                                     hole, thickness + 2).Shape()
    for i in range(count):
        turn = gp_Trsf()
        turn.SetRotation(gp.OZ_s(), math.radians(i * 360 / count))
        drill = BRepBuilderAPI_Transform(first, turn, True).Shape()
        cut = BRepAlgoAPI_Cut(disc, drill)
        if not cut.IsDone():
            raise Refused(f"BRepAlgoAPI_Cut declined hole {i}")
        disc = cut.Shape()
    return disc
