"""What the OCCT implementations of the drafted boss and pocket cases share: a plate with a drafted
boss on it, and a block with a drafted pocket in it, each its rectangle's corners rounded to 5 and
its sides drafted 5°, so each corner is a piece of a cone."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox
from OCP.ShapeUpgrade import ShapeUpgrade_UnifySameDomain
from OCP.gp import gp_Pnt

from bench import Refused
from draft import box_sides, drafted, rounded_box

CORNER = 5
DRAFT = 5


def boss():
    """The plate from (−30, −25, 0) to (30, 25, 5), and on it the boss on the rectangle from
    (−15, −10) to (15, 10) at z = 5, its corners rounded to 5, up to z = 17, its sides leaning 5° in
    from upright as they rise."""
    lo, hi = (-15, -10, 5), (15, 10, 17)
    box = rounded_box(lo, hi, CORNER)
    stem = drafted(box, box_sides(box, lo, hi, CORNER), DRAFT, neutral=(0, 0, 5))
    plate = BRepPrimAPI_MakeBox(gp_Pnt(-30, -25, 0), gp_Pnt(30, 25, 5)).Shape()
    fuse = BRepAlgoAPI_Fuse(plate, stem)
    if not fuse.IsDone():
        raise Refused("BRepAlgoAPI_Fuse could not stand the boss on the plate")
    unify = ShapeUpgrade_UnifySameDomain(fuse.Shape(), True, True, False)
    unify.Build()
    return unify.Shape()


def pocket():
    """The block from (−30, −25, 0) to (30, 25, 20) less the pocket whose floor, at z = 8, is the
    rectangle from (−15, −10) to (15, 10) with its corners rounded to 5, its walls leaning 5° out
    from upright as they rise to the top."""
    lo, hi = (-15, -10, 8), (15, 10, 21)
    box = rounded_box(lo, hi, CORNER)
    cutter = drafted(box, box_sides(box, lo, hi, CORNER), -DRAFT, neutral=(0, 0, 8))
    block = BRepPrimAPI_MakeBox(gp_Pnt(-30, -25, 0), gp_Pnt(30, 25, 20)).Shape()
    cut = BRepAlgoAPI_Cut(block, cutter)
    if not cut.IsDone():
        raise Refused("BRepAlgoAPI_Cut could not cut the pocket")
    return cut.Shape()
