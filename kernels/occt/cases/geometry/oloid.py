"""An oloid: the convex hull of two circles of radius 10, one in the xy plane about the origin,
the other in the xz plane about (10, 0, 0)."""
from bench import Refused


def build():
    raise Refused("OCCT has no convex hull of curves or solids, and no developable surface spanned "
                  "between two curves: BRepOffsetAPI_ThruSections, ruled or not, joins the circles "
                  "point for point by parameter, which is not the oloid's surface")
