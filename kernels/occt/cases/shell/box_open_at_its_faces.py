"""A box shelled open at any number of its faces. The box from the origin to (`length`, `width`,
`height`). Shell it inward to a wall `thickness` thick, open at the first `open` of these five of
its faces: its top, z = `height`; its front, y = 0; its right, x = `length`; its back, y = `width`;
its left, x = 0. The outside of the wall is the box's other faces, unmoved, and the inside is each
of them moved `thickness` inward along its normal. Its numbers from `BREP_BENCH_PARAMS`, the public
instance's where not given (`shell/box-open-top`)."""
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox

from params import param
from shell import face_through, shell


def build():
    length, width, height = param("length", 10), param("width", 8), param("height", 6)
    open_ = round(param("open", 1))
    thickness = param("thickness", 1)
    box = BRepPrimAPI_MakeBox(length, width, height).Shape()
    # a point in the middle of each face that may be open, in the order they open: the top, the
    # front, the right, the back, the left
    middles = [
        (length / 2, width / 2, height),
        (length / 2, 0, height / 2),
        (length, width / 2, height / 2),
        (length / 2, width, height / 2),
        (0, width / 2, height / 2),
    ]
    return shell(box, [face_through(box, p) for p in middles[:open_]], thickness)
