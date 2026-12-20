"""A drafted pocket's floor rounded. The block from (−30, −25, 0) to (30, 25, 20) less a pocket
whose floor, at z = 8, is the rectangle from (−15, −10) to (15, 10) with its corners rounded to 5,
its walls leaning 5° out as they rise to the top; the rim of its floor, four straight edges and
four arcs, one tangent chain, rounded to 2."""
from blend import edges_where, rounded
from boss import pocket


def build():
    solid = pocket()
    return rounded(solid, 2, edges_where(solid, lambda p: abs(p.Z() - 8) < 1e-6),
                   "the pocket's floor")
