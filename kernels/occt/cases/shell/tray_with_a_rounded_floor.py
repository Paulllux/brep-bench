"""A tray rounded at its floor and its corners, shelled. A block `length` x `width` x `height` at
the origin, its four upright edges and the four edges of its floor rounded to `round`, shelled
inward to a wall `thickness` thick, open at its top. Its numbers from BREP_BENCH_PARAMS, the public
instance's where not given."""
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt

from bench import Refused
from params import param
from shell import face_through, shell

LENGTH = param("length", 20)
WIDTH = param("width", 14)
HEIGHT = param("height", 10)
ROUND = param("round", 2)
THICKNESS = param("thickness", 1)


def lower(edge):
    """An edge not in the top: one of the four upright edges or the four of the floor."""
    curve = BRepAdaptor_Curve(edge)
    a, b = curve.Value(curve.FirstParameter()), curve.Value(curve.LastParameter())
    return min(a.Z(), b.Z()) < HEIGHT / 2


def build():
    box = BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(LENGTH, WIDTH, HEIGHT)).Shape()
    fillet = BRepFilletAPI_MakeFillet(box)
    edges = TopExp_Explorer(box, TopAbs_EDGE)
    while edges.More():
        edge = TopoDS.Edge(edges.Current())
        if lower(edge):
            fillet.Add(ROUND, edge)
        edges.Next()
    fillet.Build()
    if not fillet.IsDone():
        raise Refused("BRepFilletAPI_MakeFillet could not round the upright and floor edges")
    solid = fillet.Shape()
    return shell(solid, [face_through(solid, (LENGTH / 2, WIDTH / 2, HEIGHT))], THICKNESS)
