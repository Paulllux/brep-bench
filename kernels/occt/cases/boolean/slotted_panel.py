"""A panel from the origin to (200, 120, 3) with 108 slots right through it, 12 columns 16 apart and 9 rows 12
apart, each slot 12 long and 4 wide with round ends; cut one after another."""
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism
from OCP.GC import GC_MakeArcOfCircle
from OCP.gp import gp_Pnt, gp_Vec

from edit import box, less


def slot(x, y):
    """The slot centered at (x, y), from z = -1 to z = 4."""
    at = lambda u, v: gp_Pnt(x + u, y + v, -1)
    arc = lambda a, b, c: BRepBuilderAPI_MakeEdge(GC_MakeArcOfCircle(a, b, c).Value()).Edge()
    line = lambda a, b: BRepBuilderAPI_MakeEdge(a, b).Edge()
    wire = BRepBuilderAPI_MakeWire(line(at(-4, -2), at(4, -2)), arc(at(4, -2), at(6, 0), at(4, 2)),
                                   line(at(4, 2), at(-4, 2)), arc(at(-4, 2), at(-6, 0), at(-4, -2)))
    return BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(wire.Wire(), True).Face(), gp_Vec(0, 0, 5)).Shape()


def build():
    panel = box((0, 0, 0), (200, 120, 3))
    for i in range(12):
        for j in range(9):
            panel = less(panel, slot(12 + 16 * i, 12 + 12 * j))
    return panel
