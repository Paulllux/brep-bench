"""A block with every edge rounded, shrunk. A block `length` x `width` x `height` at the origin, its
twelve edges rounded to `round`, shrunk by `shrink`: every point at least `shrink` inside it. Its
numbers from BREP_BENCH_PARAMS, the public instance's where not given."""
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt

from bench import Refused
from offset import offset
from params import param

LENGTH = param("length", 10)
WIDTH = param("width", 8)
HEIGHT = param("height", 6)
ROUND = param("round", 1)
SHRINK = param("shrink", 2)


def build():
    block = BRepPrimAPI_MakeBox(gp_Pnt(0, 0, 0), gp_Pnt(LENGTH, WIDTH, HEIGHT)).Shape()
    if ROUND > 0:
        rounds = BRepFilletAPI_MakeFillet(block)
        edges = TopExp_Explorer(block, TopAbs_EDGE)
        while edges.More():
            rounds.Add(ROUND, TopoDS.Edge(edges.Current()))
            edges.Next()
        rounds.Build()
        if not rounds.IsDone():
            raise Refused("BRepFilletAPI_MakeFillet could not round the block's edges")
        block = rounds.Shape()
    return offset(block, -SHRINK)
