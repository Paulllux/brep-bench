"""A spheroid shelled by offsetting and trimming its meridian before revolution."""
from math import acos, pi, sqrt

from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepPrimAPI import BRepPrimAPI_MakeRevol
from OCP.Geom import Geom_Ellipse, Geom_OffsetCurve, Geom_TrimmedCurve
from OCP.GeomAbs import GeomAbs_C2
from OCP.GeomConvert import GeomConvert_ApproxCurve
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused
from edit import less
from params import param


def turned(arc):
    rim = BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(arc).Edge())
    rim.Add(BRepBuilderAPI_MakeEdge(arc.EndPoint(), arc.StartPoint()).Edge())
    return BRepPrimAPI_MakeRevol(BRepBuilderAPI_MakeFace(rim.Wire(), True).Face(), gp.OZ_s()).Shape()


def build():
    t = param("thickness", 2)
    meridian = Geom_Ellipse(gp_Ax2(gp_Pnt(), gp.DY_s(), gp.DZ_s()), 10, 4)
    outside = turned(Geom_TrimmedCurve(meridian, 0, pi))

    # After the focal event the inward parallel crosses the axis before
    # the pole. Keep only its first, non-folded branch. Approximate that
    # OCCT offset curve for STEP, which has no 3D offset-of-ellipse entity.
    start = acos(min(1., sqrt((100 - (2.5*t)**2)/84)))
    parallel = Geom_OffsetCurve(meridian, -t, gp.DY_s())
    branch = Geom_TrimmedCurve(parallel, start, pi - start)
    fit = GeomConvert_ApproxCurve(branch, 1e-9, GeomAbs_C2, 100, 14)
    if not fit.IsDone():
        raise Refused("OCCT could not convert the trimmed inner parallel to a B-spline")
    return less(outside, turned(fit.Curve()))
