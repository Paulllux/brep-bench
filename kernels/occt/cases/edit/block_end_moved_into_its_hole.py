"""A block from the origin to (40, 30, 10) drilled right through along z by a hole of radius 5 about the
vertical line through (30, 15); then its end face, x = 40, moved 12 back into the block to x = 28,
across the hole, which becomes a notch."""
from bench import face_through
from edit import box, drilled, moved


def build():
    block = drilled(box((0, 0, 0), (40, 30, 10)), 30, 15, 5, -1, 11)
    return moved(block, [(face_through(block, (40, 15, 5)), -12)])
