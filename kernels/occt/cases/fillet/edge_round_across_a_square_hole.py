"""A block from the origin to (40, 30, 20) with a square hole right through it along z, from (16, 2) to
(24, 10); then the edge where its front, y = 0, meets its top rounded to radius 6, the round running
on across the hole's mouth."""
from blend import edges_where, rounded
from edit import box, less, middle_at


def build():
    holed = less(box((0, 0, 0), (40, 30, 20)), box((16, 2, -1), (24, 10, 21)))
    return rounded(holed, 6, edges_where(holed, middle_at((20, 0, 20))), "the front edge")
