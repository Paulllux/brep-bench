"""A disphenoid grown. The tetrahedron with corners (a, b, c), (a, −b, −c), (−a, b, −c) and
(−a, −b, c), with a, b and c the `half_length`, `half_width` and `half_height`, grown by `growth`.
Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
(`offset/tetrahedron-grown`)."""
from itertools import combinations

from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon,
                                BRepBuilderAPI_MakeSolid, BRepBuilderAPI_Sewing)
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt

from bench import Refused
from offset import offset
from params import param


def build():
    a, b, c = param("half_length", 3), param("half_width", 3), param("half_height", 3)
    corners = [(a, b, c), (a, -b, -c), (-a, b, -c), (-a, -b, c)]
    # Each three of the corners make a face; sewn, the four faces close into a shell.
    sewing = BRepBuilderAPI_Sewing()
    for triangle in combinations(corners, 3):
        polygon = BRepBuilderAPI_MakePolygon(*(gp_Pnt(*p) for p in triangle), True)
        sewing.Add(BRepBuilderAPI_MakeFace(polygon.Wire()).Face())
    sewing.Perform()
    solid = BRepBuilderAPI_MakeSolid(TopoDS.Shell(sewing.SewedShape()))
    if not solid.IsDone():
        raise Refused("BRepBuilderAPI_MakeSolid could not close the tetrahedron")
    return offset(solid.Shape(), param("growth", 1))
