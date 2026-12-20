"""A block with any number of its upright edges rounded. A block `length` × `width` × `height`
between the origin and (`length`, `width`, `height`). Its four upright edges, in order, stand at
(x, y) = (`length`, `width`), (0, `width`), (0, 0) and (`length`, 0). Round the first `count` of
them, each to radius `round`. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not
given (`fillet/box-one-edge`)."""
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
    count = round(param("count", 1))
    round_ = param("round", 2)
    # the upright edges in the order they are rounded, each where it stands in x and y
    stands = [(length, width), (0, width), (0, 0), (length, 0)][:count]

    def on(point, stand):
        """Whether a point lies on the upright edge that stands at `stand`, an (x, y)."""
        return (abs(point.X() - stand[0]) < TOLERANCE * length
                and abs(point.Y() - stand[1]) < TOLERANCE * width)

    block = BRepPrimAPI_MakeBox(length, width, height).Shape()
    fillet = BRepFilletAPI_MakeFillet(block)
    # An upright edge to round is one whose two ends both lie where one of them stands.
    edges = TopExp_Explorer(block, TopAbs_EDGE)
    while edges.More():
        edge = TopoDS.Edge(edges.Current())
        first = BRep_Tool.Pnt_s(TopExp.FirstVertex_s(edge))
        last = BRep_Tool.Pnt_s(TopExp.LastVertex_s(edge))
        if any(on(first, stand) and on(last, stand) for stand in stands):
            fillet.Add(round_, edge)
        edges.Next()
    # The explorer meets each edge once from each of its faces; MakeFillet holds it once.
    assert fillet.NbContours() == count, f"{fillet.NbContours()} upright edges, of {count}"
    fillet.Build()
    if not fillet.IsDone():
        raise Refused("BRepFilletAPI_MakeFillet could not round the edges")
    return fillet.Shape()
