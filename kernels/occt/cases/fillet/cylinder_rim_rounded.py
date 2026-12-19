"""A cylinder with its top rim rounded, up to a dome. A cylinder of radius `radius` on the z axis,
from z = 0 to z = `height`. Round the circular edge around its top face to radius `round`. Its
numbers from `BREP_BENCH_PARAMS`, the public instance's where not given (`fillet/cylinder-rim`)."""
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.GeomAbs import GeomAbs_CurveType
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

from bench import Refused
from params import param

TOLERANCE = 1e-7


def build():
    radius, height, round_ = param("radius", 5), param("height", 10), param("round", 1)
    cylinder = BRepPrimAPI_MakeCylinder(radius, height).Shape()
    fillet = BRepFilletAPI_MakeFillet(cylinder)
    # The rim is the circle at the top: an edge whose curve is a circle centered at z = height.
    # (The other edges are the bottom circle and the seam, a straight line.)
    edges = TopExp_Explorer(cylinder, TopAbs_EDGE)
    while edges.More():
        edge = TopoDS.Edge(edges.Current())
        curve = BRepAdaptor_Curve(edge)
        if (curve.GetType() == GeomAbs_CurveType.GeomAbs_Circle
                and abs(curve.Circle().Location().Z() - height) < TOLERANCE * height):
            fillet.Add(round_, edge)
        edges.Next()
    assert fillet.NbContours() == 1, f"{fillet.NbContours()} circles at z = {height}"
    fillet.Build()
    if not fillet.IsDone():
        raise Refused("BRepFilletAPI_MakeFillet could not round the rim")
    return fillet.Shape()
