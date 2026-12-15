"""The upper half of a torus of ring radius 10 and tube radius 4 about the z axis; then its flat face, the
ring in the plane z = 0, moved 2 out of the solid to z = -2, the torus running on to meet it."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Common
from OCP.BRepPrimAPI import BRepPrimAPI_MakeTorus

from bench import Refused, face_through
from edit import box, moved


def build():
    half = BRepAlgoAPI_Common(BRepPrimAPI_MakeTorus(10, 4).Shape(), box((-20, -20, 0), (20, 20, 10)))
    if not half.IsDone():
        raise Refused("BRepAlgoAPI_Common could not halve the torus")
    solid = half.Shape()
    return moved(solid, [(face_through(solid, (0, -10, 0)), 2)])
