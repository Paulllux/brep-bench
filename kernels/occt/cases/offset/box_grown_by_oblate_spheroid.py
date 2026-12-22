"""A box grown by an oblate spheroid, by an affine change of coordinates."""
from OCP.BRepBuilderAPI import BRepBuilderAPI_GTransform
from OCP.gp import gp_GTrsf, gp_Mat, gp_XYZ

from edit import box
from offset import offset


def build():
    # A linear map distributes over a Minkowski sum. Stretch z first so
    # the required spheroid becomes a ball, then undo the stretch.
    grown = offset(box((-6, -4, -3.75), (6, 4, 3.75)), 3)
    flatten = gp_GTrsf(gp_Mat(1, 0, 0, 0, 1, 0, 0, 0, 2/3), gp_XYZ(0, 0, 0))
    return BRepBuilderAPI_GTransform(grown, flatten, True).Shape()
