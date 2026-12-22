"""Move the bore transversely, trimming its replacement against the original rim."""
from OCP.BRepAdaptor import BRepAdaptor_Surface

from bench import face_through
from edit import cylinder, deleted, drilled
from params import param


def build():
    disk = drilled(cylinder((0, 0, 0), 10, 6), 4, 0, 4, -1, 7)
    wall = face_through(disk, (4, 4, 3))
    # A normal face offset changes radius. For a lateral move take the bore off
    # with defeaturing and cut its own cylinder back at the translated axis.
    bore = BRepAdaptor_Surface(wall).Cylinder()
    shift = 2 + (2 * param("breakout", 1) - 1) * param("step", 1)
    center = bore.Location()
    return drilled(deleted(disk, [wall]), center.X() + shift, center.Y(), bore.Radius(), -1, 7)
