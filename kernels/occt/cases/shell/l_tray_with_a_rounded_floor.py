"""An L-shaped block 20 high, arms 60 and 40 long and 20 wide, all six corners of its outline rounded to
radius 5 and the rim of its bottom rounded to radius 4; shelled inward to a wall 2 thick, open at its
top."""
from blend import edges_where, rounded
from edit import extruded
from rims import edges_at_height
from shell import face_through, shell

CORNERS = [(0, 0), (60, 0), (60, 20), (20, 20), (20, 40), (0, 40)]


def rounded_l(height):
    """The L from z = 0 to `height`, its six upright edges rounded to radius 5."""
    sharp = extruded([(x, y, 0) for x, y in CORNERS], (0, 0, height))
    upright = edges_where(sharp, lambda p: abs(p.Z() - height / 2) < 1e-7)
    return rounded(sharp, 5, upright, "the upright edges")


def build():
    block = rounded_l(20)
    block = rounded(block, 4, edges_at_height(block, 0)[:1], "the bottom rim")  # its tangent chain
    return shell(block, [face_through(block, (10, 10, 20))], 2)
