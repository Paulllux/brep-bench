"""A box slid any way. The solid a box fills as it slides along a straight line without turning.
The box starts as the box from (0, 0, 0) to (`length`, `width`, `height`) and slides `distance`
along the direction that leans `lean` degrees from +z toward the direction in the xy plane that is
`turn` degrees from +x toward +y. Its numbers from `BREP_BENCH_PARAMS`, the public instance's
where not given (`swept/box-slid-aslant`: the box (10, 6, 4) slid along (8, 5, 3))."""
from math import acos, atan, cos, degrees, radians, sin, sqrt

from OCP.BRepAlgoAPI import BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakePrism
from OCP.TopAbs import TopAbs_SHELL, TopAbs_SOLID
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.collections import List_TopoDS_Shape
from OCP.gp import gp_Pnt, gp_Vec

from bench import Refused
from params import param


def build():
    far_corner = (param("length", 10), param("width", 6), param("height", 4))
    distance = param("distance", sqrt(98))
    lean = radians(param("lean", degrees(acos(3 / sqrt(98)))))
    turn = radians(param("turn", degrees(atan(5 / 8))))
    slide = (distance * sin(lean) * cos(turn), distance * sin(lean) * sin(turn),
             distance * cos(lean))
    start = BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(*far_corner)).Shape()
    end = BRepPrimAPI_MakeBox(gp_Pnt(*slide),
                              gp_Pnt(*(c + d for c, d in zip(far_corner, slide)))).Shape()

    # OCCT's prism sweeps no solid ("Solids are not Processed"), but it sweeps a shell: each of
    # its faces to the solid that face passes through, the six together a CompSolid. A flat face
    # slid along a vector out of its plane never folds over itself, so each of those solids is
    # exactly what its face passes through.
    shell = TopoDS.Shell(TopExp_Explorer(start, TopAbs_SHELL).Current())
    prism = BRepPrimAPI_MakePrism(shell, gp_Vec(*slide))
    if not prism.IsDone():
        raise Refused("BRepPrimAPI_MakePrism could not slide the box's faces")

    # Everything the box passes through is the box where it starts, the box where it ends, and
    # everything its faces pass through: a point the box covers at some instant that no face
    # ever crosses stays inside the box all the way, so it is in the box at both ends.
    tools = List_TopoDS_Shape()
    swept = TopExp_Explorer(prism.Shape(), TopAbs_SOLID)
    while swept.More():
        tools.Append(swept.Current())
        swept.Next()
    tools.Append(end)
    arguments = List_TopoDS_Shape()
    arguments.Append(start)
    fuse = BRepAlgoAPI_Fuse()
    fuse.SetArguments(arguments)
    fuse.SetTools(tools)
    fuse.Build()
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse declined the faces' sweeps and the box at each end")
    return fuse.Shape()
