"""A torus about the z axis of major radius 30 and minor radius 10, and a solid cone on the line
x = 0, z = 10, its base a disk of radius 10 in the plane y = 10 and its apex at (0, 30, 10), on the
torus's top circle: the solid common to both."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCone, BRepPrimAPI_MakeTorus
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused

MAJOR = 30
MINOR = 10
CONE_RADIUS = 10
CONE_HEIGHT = 20


def build():
    ring = BRepPrimAPI_MakeTorus(gp_Ax2(gp.Origin_s(), gp.DZ_s()), MAJOR, MINOR).Shape()
    # the cone's base at y = 10, its apex CONE_HEIGHT further along +y, on the top circle
    spike = BRepPrimAPI_MakeCone(gp_Ax2(gp_Pnt(0, MAJOR - CONE_HEIGHT, MINOR), gp.DY_s()),
                                 CONE_RADIUS, 0, CONE_HEIGHT).Shape()
    result = BRepAlgoAPI_Common(ring, spike)
    if not result.IsDone():
        raise Refused("BRepAlgoAPI_Common declined the torus and the cone")
    return result.Shape()
