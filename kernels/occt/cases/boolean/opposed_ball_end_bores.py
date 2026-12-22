"""Opposed ball-end bores with a small throat or a thin web."""
from math import pi

from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakeSphere
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from edit import box, less, united
from params import param


def build():
    gap = 8 + (1 - 2 * param("connected", 1)) * param("step", .01)
    block = box((-20, -15, -15), (20, 15, 15))
    for sign in (1, -1):
        # Point the seam away from the small, oblique lens of intersection.
        axes = gp_Ax2(gp_Pnt(-3 * sign, 0, gap * sign / 2),
                      gp_Dir(0, 0, sign), gp_Dir(0, 1, 0))
        tip = BRepPrimAPI_MakeSphere(axes, 5, -pi / 2, 0).Shape()
        shank = BRepPrimAPI_MakeCylinder(axes, 5, 16).Shape()
        block = less(block, united(tip, shank))
    return block
