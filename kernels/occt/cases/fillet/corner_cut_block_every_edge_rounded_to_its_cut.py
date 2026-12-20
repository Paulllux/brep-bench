"""A block with a corner cut off aslant, every edge rounded until the cut closes to a point. The box from the origin to (20, 14, 10),
its corner at the origin cut off by the plane through (6, 0, 0), (0, 4, 0) and (0, 0, 2), all
fifteen of its edges rounded to 3: the union of every ball of radius 3 inside it."""
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

from polytope import corner_cut_block
from rims import rounded

RADIUS = 3


def build():
    block = corner_cut_block((20, 14, 10), (6, 4, 2))
    edges, found = [], TopExp_Explorer(block, TopAbs_EDGE)
    while found.More():
        edge = TopoDS.Edge(found.Current())
        if not any(edge.IsSame(e) for e in edges):
            edges.append(edge)
        found.Next()
    return rounded(block, RADIUS, edges, "the block's fifteen edges")
