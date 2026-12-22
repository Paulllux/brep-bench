"""Unite two annular dies tangent to second order along their crossing circle."""
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakeRevol
from OCP.Geom import Geom_BezierCurve
from OCP.collections import Array1_gp_Pnt
from OCP.gp import gp, gp_Pnt

from edit import united


def die(sign):
    # The given polynomials in the degree-five Bernstein basis on [-1,1].
    radii = [16/5, 16/5, 4, 4, 24/5, 24/5]
    offsets = [-10, 2, 2, -2, -2, 10]
    poles = Array1_gp_Pnt(1, 6)
    for i, (r, dz) in enumerate(zip(radii, offsets), 1):
        poles.SetValue(i, gp_Pnt(r, 0, 2 + sign*dz/15))
    curve = Geom_BezierCurve(poles)
    # The two roofs have third-order contact. Put a vertex on each
    # meridian at t=0 so the intersection is already an edge of both dies.
    rim = BRepBuilderAPI_MakeWire()
    for lo, hi in [(0., .5), (.5, 1.)]:
        rim.Add(BRepBuilderAPI_MakeEdge(curve, lo, hi).Edge())
    corners = [curve.EndPoint(), gp_Pnt(24/5, 0, 0), gp_Pnt(16/5, 0, 0), curve.StartPoint()]
    for a, b in zip(corners, corners[1:]):
        rim.Add(BRepBuilderAPI_MakeEdge(a, b).Edge())
    return BRepPrimAPI_MakeRevol(BRepBuilderAPI_MakeFace(rim.Wire(), True).Face(), gp.OZ_s()).Shape()


def build():
    return united(die(-1), die(1))
