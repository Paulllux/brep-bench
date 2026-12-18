"""A Meissner body: the Reuleaux tetrahedron with the three edges at a corner rounded. The common
part of four balls of radius 10 about A = (0, 0, 0), B = (10, 0, 0), C = (5, 5√3, 0) and
D = (5, 5√3/3, 10√(2/3)), with its edges AB, AC and AD rounded: each edge XY (its other corners Z
and W) cut back, within the wedge about the line XY opposite the edge ZW, to the lemon about XY,
the segment of the disc of radius 10 whose centre is 5√3 across XY from its midpoint, turned a
whole turn about XY. The wedge is a triangle drawn square to XY, its sides along the half-planes
XYZ and XYW continued past XY, extruded along XY; the wedge less the lemon is cut away."""
import math

from OCP.BRepAlgoAPI import BRepAlgoAPI_Common, BRepAlgoAPI_Cut
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakePolygon, BRepBuilderAPI_MakeWire)
from OCP.BRepGProp import BRepGProp
from OCP.BRepPrimAPI import BRepPrimAPI_MakePrism, BRepPrimAPI_MakeRevol, BRepPrimAPI_MakeSphere
from OCP.GC import GC_MakeArcOfCircle
from OCP.GProp import GProp_GProps
from OCP.gp import gp_Ax1, gp_Dir, gp_Pnt, gp_Vec

from bench import Refused

WIDTH = 10
CORNERS = [(0, 0, 0), (10, 0, 0), (5, 5 * math.sqrt(3), 0),
           (5, 5 * math.sqrt(3) / 3, 10 * math.sqrt(2 / 3))]


def _sub(p, q):
    return tuple(a - b for a, b in zip(p, q))


def _add(p, q, s=1.0):
    return tuple(a + s * b for a, b in zip(p, q))


def _dot(p, q):
    return sum(a * b for a, b in zip(p, q))


def _unit(v):
    n = math.sqrt(_dot(v, v))
    return tuple(a / n for a in v)


def _square_to(v, axis):
    """The part of `v` square to the unit `axis`, made a unit."""
    return _unit(_add(v, axis, -_dot(v, axis)))


def _done(op, what):
    if not op.IsDone():
        raise Refused(f"{type(op).__name__} declined {what}")
    return op.Shape()


def reuleaux():
    """The four balls of radius 10, their common part."""
    solid = BRepPrimAPI_MakeSphere(gp_Pnt(*CORNERS[0]), WIDTH).Shape()
    for c in CORNERS[1:]:
        solid = _done(BRepAlgoAPI_Common(solid, BRepPrimAPI_MakeSphere(gp_Pnt(*c), WIDTH).Shape()),
                      "the Reuleaux tetrahedron's balls")
    return solid


def lemon(x, y, z):
    """The lemon about the line XY: the chord XY and the arc of radius 10 through X and Y bulging
    10 − 5√3 from it (drawn on the side toward `z`), turned a whole turn about XY."""
    along = _unit(_sub(y, x))
    out = _square_to(_sub(z, x), along)
    crest = _add(_add(x, _sub(y, x), 0.5), out, WIDTH - WIDTH * math.sqrt(3) / 2)
    arc = GC_MakeArcOfCircle(gp_Pnt(*x), gp_Pnt(*crest), gp_Pnt(*y)).Value()
    wire = BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(arc).Edge(),
                                   BRepBuilderAPI_MakeEdge(gp_Pnt(*y), gp_Pnt(*x)).Edge()).Wire()
    face = BRepBuilderAPI_MakeFace(wire).Face()
    solid = _done(BRepPrimAPI_MakeRevol(face, gp_Ax1(gp_Pnt(*x), gp_Dir(*along))),
                  "the lemon's revolution")
    # The revolution of a face turned the other way about the axis comes out inside out.
    props = GProp_GProps()
    BRepGProp.VolumeProperties_s(solid, props)
    return solid.Reversed() if props.Mass() < 0 else solid


def wedge(x, y, z, w):
    """The wedge about the line XY opposite the edge ZW: a triangle square to XY, from XY 40 out
    away from Z and away from W, extruded from 30 before X to 30 past Y."""
    along = _unit(_sub(y, x))
    away_z = _square_to(_sub(x, z), along)
    away_w = _square_to(_sub(x, w), along)
    start = _add(x, along, -30)
    triangle = BRepBuilderAPI_MakePolygon(gp_Pnt(*start), gp_Pnt(*_add(start, away_z, 40)),
                                          gp_Pnt(*_add(start, away_w, 40)), True).Wire()
    face = BRepBuilderAPI_MakeFace(triangle).Face()
    return BRepPrimAPI_MakePrism(face, gp_Vec(*(70 * a for a in along))).Shape()


def meissner(edges):
    """The Reuleaux tetrahedron with `edges` (pairs of indices into CORNERS) rounded."""
    solid = reuleaux()
    for i, j in edges:
        z, w = (CORNERS[n] for n in range(4) if n not in (i, j))
        x, y = CORNERS[i], CORNERS[j]
        bite = _done(BRepAlgoAPI_Cut(wedge(x, y, z, w), lemon(x, y, z)), "the wedge less the lemon")
        solid = _done(BRepAlgoAPI_Cut(solid, bite), "the edge's bite")
    return solid


def build():
    return meissner([(0, 1), (0, 2), (0, 3)])
