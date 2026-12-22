"""Two crossing pipes. The vertical outside has four rational quadratic spans."""
from math import cos, radians, sin, sqrt

from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakePrism
from OCP.Geom import Geom_BSplineCurve
from OCP.collections import Array1_double, Array1_gp_Pnt, Array1_int
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt, gp_Vec

from edit import cylinder, less, united
from params import param


def array(kind, values):
    result = kind(1, len(values))
    for i, value in enumerate(values, 1):
        result.SetValue(i, value)
    return result


def outside(angle):
    xy = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1), (1, 0)]
    c, s = cos(angle), sin(angle)
    poles = [gp_Pnt(6 * (x*c - y*s), 6 * (x*s + y*c), -30) for x, y in xy]
    curve = Geom_BSplineCurve(array(Array1_gp_Pnt, poles),
                              array(Array1_double, [1, sqrt(.5)] * 4 + [1]),
                              array(Array1_double, [0, 1, 2, 3, 4]),
                              array(Array1_int, [3, 2, 2, 2, 3]), 2)
    # Give each quarter its own edge on the same rational curve. With a single
    # closed edge the union loses a pipe end for some seam rotations.
    wire = BRepBuilderAPI_MakeWire()
    for i in range(4):
        wire.Add(BRepBuilderAPI_MakeEdge(curve, i, i+1).Edge())
    base = BRepBuilderAPI_MakeFace(wire.Wire(), True).Face()
    return BRepPrimAPI_MakePrism(base, gp_Vec(0, 0, 60)).Shape()


def build():
    angle = radians(param("angle", 37))
    x, z = sin(angle), cos(angle)

    def inclined(radius, half):
        axes = gp_Ax2(gp_Pnt(-half*x, 0, -half*z), gp_Dir(x, 0, z), gp_Dir(0, 1, 0))
        return BRepPrimAPI_MakeCylinder(axes, radius, 2 * half).Shape()

    blank = united(outside(radians(param("seam", 0))), inclined(6, 30))
    return less(less(blank, cylinder((0, 0, -31), 4, 62)), inclined(4, 31))
