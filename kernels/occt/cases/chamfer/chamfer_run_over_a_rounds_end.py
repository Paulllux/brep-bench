"""A chamfer run over a round's end. The box from the origin to (30, 20, 12), its edge along x at y = 0,
z = 12 rounded to 4; then the rim of its end at x = 30 where it meets the top, the round and the
front (the edge along y at z = 12, the round's quarter circle and the edge along z at y = 0, one
chain tangent throughout) chamfered by 3/2."""
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox

from blend import edges_where
from rims import chamfered, rounded


def build():
    box = BRepPrimAPI_MakeBox(30, 20, 12).Shape()
    box = rounded(box, 4, edges_where(box, lambda p: abs(p.Y()) < 1e-6 and abs(p.Z() - 12) < 1e-6),
                  "the edge along x")
    rim = edges_where(box, lambda p: abs(p.X() - 30) < 1e-6
                      and (abs(p.Z() - 12) < 1e-6 or abs(p.Y()) < 1e-6
                           or (p.Y() < 4 and p.Z() > 8)))
    return chamfered(box, 1.5, rim, "the end's rim")
