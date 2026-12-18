"""Two tori of major radius 10 and minor radius 2 lying in the plane z = 0, their axes upright, one
centred on the origin and the other on (6, 0, 0): the solid common to both. Both touch the planes z = ±2,
along circles that cross at (3, ±√91, ±2), where the two surfaces are tangent."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeTorus
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused

MAJOR = 10
MINOR = 2
APART = 6


def build():
    first = BRepPrimAPI_MakeTorus(gp_Ax2(gp.Origin_s(), gp.DZ_s()), MAJOR, MINOR).Shape()
    second = BRepPrimAPI_MakeTorus(gp_Ax2(gp_Pnt(APART, 0, 0), gp.DZ_s()), MAJOR, MINOR).Shape()
    result = BRepAlgoAPI_Common(first, second)
    if not result.IsDone():
        raise Refused("BRepAlgoAPI_Common declined the two tori")
    return result.Shape()
