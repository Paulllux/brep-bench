"""A drafted boss's top rim chamfered. The plate from (−30, −25, 0) to (30, 25, 5), and on it a
boss on the rectangle from (−15, −10) to (15, 10) with its corners rounded to 5, 12 tall, its sides
leaning 5° in as they rise; the rim of its top, four straight edges and four arcs, one tangent
chain, chamfered 3/2 back along both faces."""
from blend import edges_where
from boss import boss
from rims import chamfered


def build():
    solid = boss()
    return chamfered(solid, 1.5, edges_where(solid, lambda p: abs(p.Z() - 17) < 1e-6),
                     "the boss's top rim")
