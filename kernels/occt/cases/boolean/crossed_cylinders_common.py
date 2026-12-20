"""Two cylinders crossed at an angle, their common part. Two cylinders of radius `radius` and
length `length`, whose axes cross at the origin, the middle of each, at `angle` degrees. The first
lies along the x axis; the second along the direction in the xy plane that is `angle` degrees from
+x toward +y. Make the solid common to both. Its numbers from `BREP_BENCH_PARAMS`, the public
instance's where not given (`boolean/steinmetz-common`)."""
from math import cos, radians, sin

from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp, gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused
from params import param


def build():
    radius, angle, length = param("radius", 5), radians(param("angle", 90)), param("length", 30)
    turned = (cos(angle), sin(angle), 0)
    along_x = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(-length / 2, 0, 0), gp.DX_s()),
                                       radius, length).Shape()
    end = gp_Pnt(-length / 2 * turned[0], -length / 2 * turned[1], 0)
    aslant = BRepPrimAPI_MakeCylinder(gp_Ax2(end, gp_Dir(*turned)), radius, length).Shape()
    common = BRepAlgoAPI_Common(along_x, aslant)
    if not common.IsDone():
        raise Refused("BRepAlgoAPI_Common declined the crossed cylinders")
    return common.Shape()
