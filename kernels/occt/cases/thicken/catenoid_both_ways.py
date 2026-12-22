"""Thicken a catenoid with two normal offsets of its meridian."""
from math import cosh

from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakeRevol
from OCP.Geom import Geom_OffsetCurve
from OCP.GeomAbs import GeomAbs_C2
from OCP.GeomAPI import GeomAPI_PointsToBSpline
from OCP.GeomConvert import GeomConvert_ApproxCurve
from OCP.collections import Array1_double, Array1_gp_Pnt
from OCP.gp import gp, gp_Pnt

from bench import Refused


def build():
    # Fit only the supplied catenary. Both offset curves are made by OCCT.
    points = Array1_gp_Pnt(1, 65)
    params = Array1_double(1, 65)
    for i in range(65):
        u = i/32 - 1
        points.SetValue(i + 1, gp_Pnt(4*cosh(u), 0, 4*u))
        params.SetValue(i + 1, u)
    mid = GeomAPI_PointsToBSpline(points, params, 8, 12, GeomAbs_C2, 1e-10).Curve()

    def parallel(distance):
        curve = Geom_OffsetCurve(mid, distance, gp.DY_s())
        fit = GeomConvert_ApproxCurve(curve, 1e-9, GeomAbs_C2, 80, 14)
        if not fit.IsDone():
            raise Refused("could not approximate the catenary's normal offset for STEP")
        return fit.Curve()

    inner, outer = parallel(.5), parallel(-.5)
    rim = BRepBuilderAPI_MakeWire()
    for edge in [BRepBuilderAPI_MakeEdge(outer),
                 BRepBuilderAPI_MakeEdge(outer.EndPoint(), inner.EndPoint()),
                 BRepBuilderAPI_MakeEdge(inner),
                 BRepBuilderAPI_MakeEdge(inner.StartPoint(), outer.StartPoint())]:
        rim.Add(edge.Edge())
    face = BRepBuilderAPI_MakeFace(rim.Wire(), True).Face()
    return BRepPrimAPI_MakeRevol(face, gp.OZ_s()).Shape()
