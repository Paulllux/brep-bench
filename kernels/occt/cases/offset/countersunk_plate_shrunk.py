"""A plate with a countersunk hole, shrunk by 1. The plate from (-20, -20, 0) to (20, 20, 10) with a
hole on the z axis: a bore of diameter 8 from the bottom up to z = 6, then a 90° countersink
widening to diameter 16 at the top. Shrunk by 1: every point at least 1 inside it."""
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.gp import gp_Pnt

from offset import less, offset, revolved


def plate():
    """The plate with its countersunk hole."""
    block = BRepPrimAPI_MakeBox(gp_Pnt(-20, -20, 0), gp_Pnt(20, 20, 10)).Shape()
    # the hole's half section, run past the plate's faces: the bore, the countersink, past the top
    hole = revolved([('to', 0, -1), ('to', 4, -1), ('to', 4, 6), ('to', 9, 11), ('to', 0, 11)],
                    "the countersunk hole")
    return less(block, hole, "the countersunk hole")


def build():
    return offset(plate(), -1)
