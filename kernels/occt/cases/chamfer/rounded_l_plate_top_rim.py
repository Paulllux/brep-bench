"""An L-shaped plate 12 thick, arms 60 and 40 long and 20 wide, all six corners of its outline rounded to
radius 5; the rim of its top, twelve edges each tangent to the next, chamfered by 2."""
from blend import edges_where, rounded
from edit import extruded
from rims import edges_at_height, chamfered

CORNERS = [(0, 0), (60, 0), (60, 20), (20, 20), (20, 40), (0, 40)]


def rounded_l(height):
    """The L from z = 0 to `height`, its six upright edges rounded to radius 5."""
    sharp = extruded([(x, y, 0) for x, y in CORNERS], (0, 0, height))
    upright = edges_where(sharp, lambda p: abs(p.Z() - height / 2) < 1e-7)
    return rounded(sharp, 5, upright, "the upright edges")


def build():
    plate = rounded_l(12)
    return chamfered(plate, 2, edges_at_height(plate, 12)[:1], "the top rim")  # its tangent chain
