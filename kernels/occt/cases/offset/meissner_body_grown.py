"""A Meissner body grown by 1. The body of boolean/meissner-body-round-a-corner (the Reuleaux
tetrahedron of side 10 with its three edges at (0, 0, 0) rounded by lemons) grown by 1, its
faces joined by arcs."""
from bench import other_case
from offset import offset


def build():
    body = other_case("boolean/meissner-body-round-a-corner").build()
    return offset(body, 1)
