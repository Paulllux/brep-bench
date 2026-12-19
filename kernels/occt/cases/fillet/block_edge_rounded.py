"""A block with one edge rounded, up to a whole face. A block `length` × `width` × `height`
between the origin and (`length`, `width`, `height`). Round the edge where its faces x = `length`
and y = `width` meet, to radius `round`. Its numbers from `BREP_BENCH_PARAMS`, the public
instance's where not given (`fillet/box-one-edge`)."""
from OCP.BRep import BRep_Tool
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp, TopExp_Explorer
from OCP.TopoDS import TopoDS

from bench import Refused
from params import param

TOLERANCE = 1e-7


def build():
    length, width, height = param("length", 10), param("width", 10), param("height", 10)
    round_ = param("round", 2)

    def on_both_faces(point):
        """Whether a point lies on the face x = length and on the face y = width."""
        return (abs(point.X() - length) < TOLERANCE * length
                and abs(point.Y() - width) < TOLERANCE * width)

    block = BRepPrimAPI_MakeBox(length, width, height).Shape()
    fillet = BRepFilletAPI_MakeFillet(block)
    # The edge where the faces x = length and y = width meet is the one whose two ends lie on both.
    edges = TopExp_Explorer(block, TopAbs_EDGE)
    while edges.More():
        edge = TopoDS.Edge(edges.Current())
        first, last = TopExp.FirstVertex_s(edge), TopExp.LastVertex_s(edge)
        if on_both_faces(BRep_Tool.Pnt_s(first)) and on_both_faces(BRep_Tool.Pnt_s(last)):
            fillet.Add(round_, edge)
        edges.Next()
    # The explorer meets the edge once from each of its faces; MakeFillet holds it once.
    assert fillet.NbContours() == 1, f"{fillet.NbContours()} edges at x = {length}, y = {width}"
    fillet.Build()
    if not fillet.IsDone():
        raise Refused("BRepFilletAPI_MakeFillet could not round the edge")
    return fillet.Shape()
