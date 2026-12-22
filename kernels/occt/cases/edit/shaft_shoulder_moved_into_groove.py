"""Move a stepped shaft's shoulder onto a toroidal groove."""
from OCP.BRepAdaptor import BRepAdaptor_Surface
from OCP.BRepPrimAPI import BRepPrimAPI_MakeTorus

from bench import face_through
from edit import cylinder, drilled, less, united


def build():
    blank = united(cylinder((0, 0, -10), 10, 14), cylinder((0, 0, 4), 6, 6))
    shaft = less(blank, BRepPrimAPI_MakeTorus(10, 2).Shape())
    # The face offset returns a null shape as the intervening wall is
    # consumed. Cut the retreating shoulder's annulus from the actual shaft.
    shoulder = BRepAdaptor_Surface(face_through(shaft, (0, 8, 4))).Plane()
    stem = BRepAdaptor_Surface(face_through(shaft, (0, 6, 7))).Cylinder()
    z = shoulder.Location().Z() - 4
    tool = drilled(cylinder((0, 0, z), 11, 5), 0, 0, stem.Radius(), z - 1, z + 6)
    return less(shaft, tool)
