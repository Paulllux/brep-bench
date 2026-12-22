"""All translations at which two skew rounded boxes meet."""
from itertools import product

from offset import offset
from polytope import hull


def build():
    # Both cores are centrally symmetric. Their Minkowski sum is the
    # convex hull of the pairwise vertex sums. The two growth radii add.
    points = []
    for x, y, z in product((-4, 4), (-3, 3), (-2, 2)):
        for u, v, w in product((-2.5, 2.5), (-1.5, 1.5), (-1, 1)):
            points.append((x + (u + 8*v + 4*w)/9, y + (8*u + v - 4*w)/9,
                           z + (-4*u + 4*v - 7*w)/9))
    return offset(hull(points), 1.5)
