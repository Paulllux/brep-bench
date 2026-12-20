"""A tapered block with every edge rounded past its top. The block on the rectangle from
(−12, −8, 0) to (12, 8, 0), 20 tall, its four sides leaning 15° in as they rise; all twelve of its
edges rounded to 4, a radius at which no ball of it reaches the top: the top face is rounded away,
and the rounds of the two long sides meet along a ridge the block does not have."""
from OCP.TopAbs import TopAbs_EDGE
from OCP.TopExp import TopExp_Explorer
from OCP.TopoDS import TopoDS

from polytope import frustum
from rims import rounded


def build():
    block = frustum(12, 8, 20, 15)
    edges, found = [], TopExp_Explorer(block, TopAbs_EDGE)
    while found.More():
        edge = TopoDS.Edge(found.Current())
        if not any(edge.IsSame(e) for e in edges):
            edges.append(edge)
        found.Next()
    return rounded(block, 4, edges, "the block's twelve edges")
