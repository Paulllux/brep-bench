"""A ball of radius 10 centred on the origin, and a solid cylinder of radius 5 whose axis is the
line x = 0, y = 5, parallel to the z axis, from z = −12 to z = 12: the solid common to both.
The cylinder touches the sphere from inside at (0, 10, 0), and Viviani's curve runs through the
ball's poles at (0, 0, ±10)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakeSphere
from OCP.gp import gp, gp_Ax2, gp_Dir, gp_Pnt

from bench import Refused

RADIUS = 10
CYLINDER_RADIUS = RADIUS / 2
HALF_HEIGHT = 12


def build():
    # the sphere's poles on the z axis and its seam through (10, 0, 0), as the case asks
    ball = BRepPrimAPI_MakeSphere(gp_Ax2(gp.Origin_s(), gp.DZ_s(), gp.DX_s()), RADIUS).Shape()
    # the cylinder's seam on the z axis, the side of its wall away from (0, 10, 0)
    foot = gp_Pnt(0, CYLINDER_RADIUS, -HALF_HEIGHT)
    cylinder = BRepPrimAPI_MakeCylinder(gp_Ax2(foot, gp.DZ_s(), gp_Dir(0, -1, 0)), CYLINDER_RADIUS,
                                        2 * HALF_HEIGHT).Shape()
    result = BRepAlgoAPI_Common(ball, cylinder)
    if not result.IsDone():
        raise Refused("BRepAlgoAPI_Common declined the ball and the cylinder")
    return result.Shape()
