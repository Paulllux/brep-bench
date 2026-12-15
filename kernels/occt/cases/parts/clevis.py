"""A base from (-20, -12, 0) to (20, 12, 8) with two ears 6 thick standing on it, their tops half disks of radius
12 about the line y = 0, z = 30, and a hole of radius 5 through both along that line."""
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from edit import box, less, united


def rod(x, radius, length):
    """The cylinder of `radius` about the line y = 0, z = 30, from `x` on."""
    return BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(x, 0, 30), gp_Dir(1, 0, 0)), radius, length).Shape()


def build():
    part = box((-20, -12, 0), (20, 12, 8))
    for x in (-12, 6):
        part = united(part, united(box((x, -12, 8), (x + 6, 12, 30)), rod(x, 12, 6)))
    return less(part, rod(-13, 5, 26))
