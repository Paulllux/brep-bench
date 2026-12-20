"""A plate drilled with ten thousand holes. The plate from (0, 0, 0) to (400, 400, 2), drilled
right through by a 100 × 100 grid of holes of radius 1.5 centred at (2 + 4i, 2 + 4j): every hole
a cylinder from z = −1 to 3, all cut from the plate in one Boolean of many tools, run in
parallel."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.collections import List_TopoDS_Shape
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused


def build():
    plate = List_TopoDS_Shape()
    plate.Append(BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(400, 400, 2)).Shape())
    drills = List_TopoDS_Shape()
    for i in range(100):
        for j in range(100):
            axis = gp_Ax2(gp_Pnt(2 + 4 * i, 2 + 4 * j, -1), gp.DZ_s())
            drills.Append(BRepPrimAPI_MakeCylinder(axis, 1.5, 4).Shape())
    cut = BRepAlgoAPI_Cut()
    cut.SetArguments(plate)
    cut.SetTools(drills)
    cut.SetRunParallel(True)
    cut.Build()
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the ten thousand drills")
    return cut.Shape()
