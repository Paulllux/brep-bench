"""A frustum about the z axis from radius 30 at z = 0 to radius 10 at z = 10, and a ball of radius
10 centred on (0, −10, 0), on the frustum's base, its top pole at (0, −10, 10) on the frustum's top rim:
the two united."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCone, BRepPrimAPI_MakeSphere
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused

FOOT = 30
RIM = 10
HEIGHT = 10
BALL = 10


def build():
    frustum = BRepPrimAPI_MakeCone(gp_Ax2(gp.Origin_s(), gp.DZ_s(), gp.DX_s()), FOOT, RIM,
                                   HEIGHT).Shape()
    # the ball's poles upright, its seam toward +x, as the case asks
    ball = BRepPrimAPI_MakeSphere(gp_Ax2(gp_Pnt(0, -RIM, 0), gp.DZ_s(), gp.DX_s()), BALL).Shape()
    result = BRepAlgoAPI_Fuse(frustum, ball)
    if not result.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the frustum and the ball")
    return result.Shape()
