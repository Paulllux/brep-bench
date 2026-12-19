"""Two balls, their common part. Balls of radius `radius` at the origin and `other` at
(`x`, `y`, `z`); the solid common to both. Its numbers from `BREP_BENCH_PARAMS`, the public
instance's where not given (`boolean/unequal-lens-aslant`)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeSphere
from OCP.gp import gp_Pnt

from bench import Refused
from params import param


def build():
    radius, other = param("radius", 5.511), param("other", 3.317)
    center = gp_Pnt(param("x", 4.231), param("y", 3.467), param("z", 2.653))
    first = BRepPrimAPI_MakeSphere(gp_Pnt(0, 0, 0), radius).Shape()
    second = BRepPrimAPI_MakeSphere(center, other).Shape()
    common = BRepAlgoAPI_Common(first, second)
    if not common.IsDone():
        raise Refused("BRepAlgoAPI_Common declined the two balls")
    return common.Shape()
