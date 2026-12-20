"""What the OCCT implementations of the slanted-end cases share: the box from the origin to
(40, 20, 12) with its end at x = 40 cut aslant, by the plane x = 40 − y tan 20° − z tan 15°."""
import math

from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeHalfSpace
from OCP.gp import gp_Dir, gp_Pln, gp_Pnt

from bench import Refused

TG, TB = math.tan(math.radians(20)), math.tan(math.radians(15))


def block():
    box = BRepPrimAPI_MakeBox(40, 20, 12).Shape()
    plane = gp_Pln(gp_Pnt(40, 0, 0), gp_Dir(1, TG, TB))
    inside = BRepPrimAPI_MakeHalfSpace(BRepBuilderAPI_MakeFace(plane).Face(), gp_Pnt(0, 0, 0)).Solid()
    common = BRepAlgoAPI_Common(box, inside)
    if not common.IsDone():
        raise Refused("BRepAlgoAPI_Common could not cut the end aslant")
    return common.Shape()


def front_top(p):
    """The edge along x where the front y = 0 meets the top z = 12, at its middle."""
    return abs(p.Y()) < 1e-6 and abs(p.Z() - 12) < 1e-6
