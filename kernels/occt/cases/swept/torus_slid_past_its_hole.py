"""Sweep a ring through at least its diameter by sliding and turning its section."""
from math import pi

from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism, BRepPrimAPI_MakeRevol
from OCP.GC import GC_MakeArcOfCircle
from OCP.gp import gp, gp_Pnt, gp_Vec

from params import param
from sweep import shift, turn, unified, united


def build():
    R, r, length = param("major", 10), param("minor", 3), param("travel", 24)
    # Every horizontal annulus has inner diameter <= travel. Its slide
    # fills the gap, giving two semicircles and a straight middle strip.
    a, b = gp_Pnt(0, R, -r), gp_Pnt(0, R, r)
    arc = GC_MakeArcOfCircle(a, gp_Pnt(0, R + r, 0), b).Value()
    wire = BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(arc).Edge())
    p, q = gp_Pnt(0, 0, r), gp_Pnt(0, 0, -r)
    for start, stop in [(b, p), (p, q), (q, a)]:
        wire.Add(BRepBuilderAPI_MakeEdge(start, stop).Edge())
    half = BRepBuilderAPI_MakeFace(wire.Wire(), True).Face()
    left = BRepPrimAPI_MakeRevol(half, gp.OZ_s(), pi).Shape()
    right = shift(turn(left, gp.OZ_s(), 180), (length, 0, 0))
    side = BRepPrimAPI_MakePrism(half, gp_Vec(length, 0, 0)).Shape()
    return unified(united([left, right, side, turn(side, gp.OX_s(), 180)]))
