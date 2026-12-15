"""A block from the origin to (40, 30, 20) bored right through along z by a hole of radius 4 about the
vertical line through (20, 6); then the edge where its front, y = 0, meets its top chamfered by 5 on
both faces, the chamfer running on across the bore's mouth."""
from blend import edges_where
from edit import box, drilled, middle_at
from rims import chamfered


def build():
    bored = drilled(box((0, 0, 0), (40, 30, 20)), 20, 6, 4, -1, 21)
    return chamfered(bored, 5, edges_where(bored, middle_at((20, 0, 20))), "the front edge")
