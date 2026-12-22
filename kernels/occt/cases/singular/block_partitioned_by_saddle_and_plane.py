"""Partition a box simultaneously by a bilinear saddle and its tangent plane."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Splitter
from OCP.BRepBuilderAPI import BRepBuilderAPI_Copy, BRepBuilderAPI_MakeFace
from OCP.Geom import Geom_BezierSurface
from OCP.TopAbs import TopAbs_SOLID
from OCP.collections import Array2_gp_Pnt
from OCP.gp import gp_Pnt

from bench import Refused
from edit import box
from sweep import compound, found, plane, shapes


def build():
    poles = Array2_gp_Pnt(1, 2, 1, 2)
    for i, x in enumerate((-2, 2), 1):
        for j, y in enumerate((-2, 2), 1):
            poles.SetValue(i, j, gp_Pnt(x, y, x*y))
    saddle = BRepBuilderAPI_MakeFace(Geom_BezierSurface(poles), 1e-8).Face()
    block = box((-1, -1, -2), (1, 1, 2))
    splitter = BRepAlgoAPI_Splitter()
    splitter.SetArguments(shapes(block))
    splitter.SetTools(shapes(saddle, plane((0, 0, 0), (0, 0, 1))))
    splitter.Build()
    if not splitter.IsDone():
        raise Refused("OCCT could not partition the block with the two sheets")
    cells = splitter.Shape()
    # Each cell owns its two-sided interfaces independently in the STEP file.
    return compound([BRepBuilderAPI_Copy(s).Shape() for s in found(cells, TopAbs_SOLID)])
