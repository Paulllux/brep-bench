"""A solid cylinder of radius 10 on the z axis from z = 0 to z = 10, and a solid cone whose axis is
the line x = −10, y = 0, a line of the cylinder's wall: its base of radius 5 in the plane z = 0
centred on the bottom rim at (−10, 0, 0), its apex on the top rim at (−10, 0, 10). The solid common to both."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCone, BRepPrimAPI_MakeCylinder
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused

RADIUS = 10
HEIGHT = 10
CONE_RADIUS = 5


def build():
    # each seam on the side toward +x, as the case asks
    cylinder = BRepPrimAPI_MakeCylinder(gp_Ax2(gp.Origin_s(), gp.DZ_s(), gp.DX_s()), RADIUS,
                                        HEIGHT).Shape()
    spike = BRepPrimAPI_MakeCone(gp_Ax2(gp_Pnt(-RADIUS, 0, 0), gp.DZ_s(), gp.DX_s()), CONE_RADIUS,
                                 0, HEIGHT).Shape()
    result = BRepAlgoAPI_Common(cylinder, spike)
    if not result.IsDone():
        raise Refused("BRepAlgoAPI_Common declined the cylinder and the cone")
    return result.Shape()
