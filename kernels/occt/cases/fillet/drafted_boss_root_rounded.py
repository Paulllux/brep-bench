"""A drafted boss's root rounded. The plate from (−30, −25, 0) to (30, 25, 5), and on it a boss on
the rectangle from (−15, −10) to (15, 10) with its corners rounded to 5, 12 tall, its sides leaning
5° in as they rise; the rim where the boss meets the plate, four straight edges and four arcs, one
tangent chain, rounded to 2."""
from blend import edges_where, rounded
from boss import boss


def build():
    solid = boss()
    root = edges_where(solid, lambda p: abs(p.Z() - 5) < 1e-6 and abs(p.X()) < 16 and abs(p.Y()) < 11)
    return rounded(solid, 2, root, "the boss's root")
