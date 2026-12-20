"""A block drilled through aslant, shrunk. The box from the origin to (40, 30, 20), drilled through
from top to bottom by a hole of diameter 8 whose axis passes through (20, 15, 10) leaning 30° from
the z axis toward +x, shrunk by 3/2."""
import math

from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from offset import less, offset

LEAN = math.radians(30)


def build():
    block = BRepPrimAPI_MakeBox(40, 30, 20).Shape()
    axis = (math.sin(LEAN), 0, math.cos(LEAN))
    start = gp_Pnt(20 - 30 * axis[0], 15, 10 - 30 * axis[2])
    drill = BRepPrimAPI_MakeCylinder(gp_Ax2(start, gp_Dir(*axis)), 4, 60).Shape()
    return offset(less(block, drill, "the hole"), -1.5)
