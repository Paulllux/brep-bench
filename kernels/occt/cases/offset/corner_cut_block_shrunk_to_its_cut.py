"""A block with a corner cut off aslant, shrunk until the cut closes to a point. The box from the
origin to (30, 20, 16), its corner at the origin cut off by the plane through (12, 0, 0),
(0, 8, 0) and (0, 0, 4), shrunk by 6."""
from offset import offset
from polytope import corner_cut_block


def build():
    return offset(corner_cut_block((30, 20, 16), (12, 8, 4)), -6)
