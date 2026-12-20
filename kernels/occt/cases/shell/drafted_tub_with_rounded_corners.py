"""A drafted tub with rounded corners, shelled open at its top. The block on the rectangle from
(-20, -15, 0) to (20, 15, 0), its four upright edges rounded to 5, 15 tall, its sides drafted 5°
outward as they rise (its corner rounds turned to cones), shelled 2 thick inward, open at its
top."""
from draft import box_sides, drafted, rounded_box
from shell import face_through, shell

LO, HI = (-20, -15, 0), (20, 15, 15)


def build():
    box = rounded_box(LO, HI, 5)
    tub = drafted(box, box_sides(box, LO, HI, 5), -5)
    return shell(tub, [face_through(tub, (0, 0, 15))], 2)
