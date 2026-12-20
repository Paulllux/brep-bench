"""A D-shaft's end chamfered. A shaft of radius 10 on the z axis from z = 0 to z = 30, flattened
where y > 7 (a D-flat 3 deep), its end at z = 30 chamfered by 2 on both faces round its whole rim:
the arc and the flat's straight edge."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Pnt

from bench import Refused
from rims import chamfered, edges_at_height


def build():
    shaft = BRepPrimAPI_MakeCylinder(10, 30).Shape()
    keep = BRepPrimAPI_MakeBox(gp_Pnt(-20, -20, -1), gp_Pnt(20, 7, 31)).Shape()
    common = BRepAlgoAPI_Common(shaft, keep)
    if not common.IsDone():
        raise Refused("BRepAlgoAPI_Common could not cut the flat")
    d = common.Shape()
    return chamfered(d, 2, edges_at_height(d, 30), "the end's rim")
