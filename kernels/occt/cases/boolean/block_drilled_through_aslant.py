"""A block drilled through aslant. A block `length` × `width` × `height` between the origin and
(`length`, `width`, `height`), with a round hole of radius `radius` drilled straight through it
from its top to its bottom. The hole's axis passes through (`x`, `y`, `height`/2) and leans `tilt`
degrees from the z direction toward the direction `turn` degrees from +x toward +y. Its numbers
from `BREP_BENCH_PARAMS`, the public instance's where not given
(`boolean/box-minus-through-cylinder`). The cutting cylinder runs past both faces."""
from math import cos, radians, sin

from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused
from params import param


def build():
    length, width, height = param("length", 10), param("width", 10), param("height", 10)
    tilt, turn = radians(param("tilt", 0)), radians(param("turn", 0))
    radius, x, y = param("radius", 3), param("x", 5), param("y", 5)
    block = BRepPrimAPI_MakeBox(length, width, height).Shape()
    along = (sin(tilt) * cos(turn), sin(tilt) * sin(turn), cos(tilt))
    # the drill runs past both faces: each end's disc wholly beyond its face, and 1 more
    reach = (height / 2 + radius * sin(tilt)) / cos(tilt) + 1
    start = gp_Pnt(x - reach * along[0], y - reach * along[1], height / 2 - reach * along[2])
    drill = BRepPrimAPI_MakeCylinder(gp_Ax2(start, gp_Dir(*along)), radius, 2 * reach).Shape()
    cut = BRepAlgoAPI_Cut(block, drill)
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the hole")
    return cut.Shape()
