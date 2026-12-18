"""A Meissner body: the Reuleaux tetrahedron with the three edges of a face rounded. The body of
boolean/meissner-body-round-a-corner with the edges AB, BC and CA rounded in place of AB, AC and
AD, each as that case rounds one."""
from bench import other_case


def build():
    return other_case("boolean/meissner-body-round-a-corner").meissner([(0, 1), (1, 2), (2, 0)])
