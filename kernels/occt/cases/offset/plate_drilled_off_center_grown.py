"""A plate drilled off its center, grown. The plate `length` × `width` × `thickness` from
(−length/2, −width/2, 0), with a hole of radius `radius` through it along the z direction, its axis
through (`x`, `y`, 0), grown by `growth`: every point within `growth` of it. Its numbers from
`BREP_BENCH_PARAMS`, the public instance's where not given (`offset/drilled-plate-grown`)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused
from offset import offset
from params import param


def build():
    length, width, thickness = param("length", 20), param("width", 20), param("thickness", 4)
    radius, x, y = param("radius", 3), param("x", 0), param("y", 0)
    plate = BRepPrimAPI_MakeBox(gp_Pnt(-length / 2, -width / 2, 0),
                                gp_Pnt(length / 2, width / 2, thickness)).Shape()
    # The drill runs 1 past both faces of the plate.
    drill = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(x, y, -1), gp.DZ_s()), radius,
                                     thickness + 2).Shape()
    cut = BRepAlgoAPI_Cut(plate, drill)
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the hole")
    return offset(cut.Shape(), param("growth", 1))
