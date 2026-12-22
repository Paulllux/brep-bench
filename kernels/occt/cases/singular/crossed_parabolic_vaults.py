"""Intersect parabolic barrel vaults. Each quadratic Bezier runs from height 2 to 5 to 2."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism
from OCP.Geom import Geom_BezierCurve
from OCP.collections import Array1_gp_Pnt
from OCP.gp import gp_Pnt, gp_Vec

from bench import Refused


def vault(across):
    def point(x, z):
        return gp_Pnt(-4, x, z) if across else gp_Pnt(x, -4, z)

    poles = Array1_gp_Pnt(1, 3)
    for i, p in enumerate([point(-3, 2), point(0, 8), point(3, 2)], 1):
        poles.SetValue(i, p)
    rim = BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(Geom_BezierCurve(poles)).Edge())
    corners = [point(3, 2), point(3, 0), point(-3, 0), point(-3, 2)]
    for a, b in zip(corners, corners[1:]):
        rim.Add(BRepBuilderAPI_MakeEdge(a, b).Edge())
    face = BRepBuilderAPI_MakeFace(rim.Wire(), True).Face()
    return BRepPrimAPI_MakePrism(face, gp_Vec(8, 0, 0) if across else gp_Vec(0, 8, 0)).Shape()


def build():
    crossing = BRepAlgoAPI_Common(vault(False), vault(True))
    if not crossing.IsDone():
        raise Refused("the common of the two roofs failed at their shared crown")
    return crossing.Shape()
