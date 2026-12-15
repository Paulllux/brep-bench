"""A tube about the z axis, 20 high, of outside radius 12 and bore 8, united with an arm, the box from
(0, -5, 5) to (40, 5, 15), that reaches into the bore; then bored again by the same radius 8."""
from edit import box, cylinder, drilled, united


def build():
    tube = drilled(cylinder((0, 0, 0), 12, 20), 0, 0, 8, -1, 21)
    return drilled(united(tube, box((0, -5, 5), (40, 5, 15))), 0, 0, 8, -1, 21)
