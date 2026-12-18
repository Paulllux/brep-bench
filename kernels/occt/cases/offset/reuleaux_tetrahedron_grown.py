"""A Reuleaux tetrahedron grown by 1. The common part of four balls of radius 10 about the
corners of the regular tetrahedron of side 10 (boolean/reuleaux-tetrahedron), grown by 1, its
faces joined by arcs."""
from bench import other_case
from offset import offset


def build():
    return offset(other_case("boolean/meissner-body-round-a-corner").reuleaux(), 1)
