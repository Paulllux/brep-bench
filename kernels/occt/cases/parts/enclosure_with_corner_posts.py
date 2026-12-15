"""A block 80 by 50 by 25, its upright edges rounded to radius 6, shelled to a wall 2 thick, open at its top;
then in each corner a round post of radius 4 on the axis of the corner's round, from the floor up to
z = 20, united with it, and a blind hole of radius 1.5 down each post to z = 10."""
from blend import edges_where, rounded
from edit import box, cylinder, drilled, united
from shell import face_through, shell

AXES = [(-34, -19), (34, -19), (34, 19), (-34, 19)]


def build():
    block = box((-40, -25, 0), (40, 25, 25))
    upright = edges_where(block, lambda p: abs(p.Z() - 12.5) < 1e-7)
    block = rounded(block, 6, upright, "the upright edges")
    part = shell(block, [face_through(block, (0, 0, 25))], 2)
    for x, y in AXES:
        part = united(part, cylinder((x, y, 2), 4, 18))
    for x, y in AXES:
        part = drilled(part, x, y, 1.5, 10, 21)
    return part
