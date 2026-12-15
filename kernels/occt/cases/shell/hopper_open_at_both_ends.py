"""A loft from the square 40 by 40 at z = 0 to the rectangle 30 by 10 at z = 30, both centered on the z
axis, shelled inward to a wall 2 thick, open at both ends."""
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakePolygon
from OCP.BRepOffsetAPI import BRepOffsetAPI_ThruSections
from OCP.GeomAbs import GeomAbs_Intersection
from OCP.gp import gp_Pnt

from bench import Refused
from shell import face_through, shell


def rectangle(x, y, z):
    poly = BRepBuilderAPI_MakePolygon()
    for a, b in [(-x, -y), (x, -y), (x, y), (-x, y)]:
        poly.Add(gp_Pnt(a, b, z))
    poly.Close()
    return poly.Wire()


def build():
    loft = BRepOffsetAPI_ThruSections(True, True)  # a solid, its walls ruled
    loft.AddWire(rectangle(20, 20, 0))
    loft.AddWire(rectangle(15, 5, 30))
    loft.Build()
    if not loft.IsDone():
        raise Refused("BRepOffsetAPI_ThruSections could not loft the hopper")
    hopper = loft.Shape()
    ends = [face_through(hopper, (0, 0, z)) for z in (0, 30)]
    return shell(hopper, ends, 2, join=GeomAbs_Intersection)
