"""Extrude the exact polynomial blend profile along the whole upright edge."""
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism
from OCP.Geom import Geom_BezierCurve
from OCP.collections import Array1_gp_Pnt
from OCP.gp import gp_Pnt, gp_Vec


def build():
    # The placed (X,Y) polynomials in degree-seven Bernstein form, times 35.
    xy = [(284, 0), (299, 0), (314, 0), (329, 6), (344, 21), (350, 45), (350, 75), (350, 105)]
    poles = Array1_gp_Pnt(1, 8)
    for i, (x, y) in enumerate(xy, 1):
        poles.SetValue(i, gp_Pnt(x/35, y/35, 0))
    arc = Geom_BezierCurve(poles)
    wire = BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(arc).Edge())
    rest = [arc.EndPoint(), gp_Pnt(10, 8, 0), gp_Pnt(0, 8, 0), gp_Pnt(), arc.StartPoint()]
    for a, b in zip(rest, rest[1:]):
        wire.Add(BRepBuilderAPI_MakeEdge(a, b).Edge())
    return BRepPrimAPI_MakePrism(BRepBuilderAPI_MakeFace(wire.Wire(), True).Face(),
                                 gp_Vec(0, 0, 6)).Shape()
