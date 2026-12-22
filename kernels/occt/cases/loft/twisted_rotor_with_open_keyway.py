"""Sweep the keyed rotor with a helical guide and cut its stationary bore."""
from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakePolygon,
                                BRepBuilderAPI_MakeWire)
from OCP.BRepFill import BRepFill_TypeOfContact
from OCP.BRepOffsetAPI import BRepOffsetAPI_MakePipeShell
from OCP.gp import gp_Pnt

from bench import Refused
from edit import drilled
from sweep import thread_path


def build():
    rim = BRepBuilderAPI_MakePolygon()
    for x, y in [(-4, -3), (4, -3), (4, 3), (1, 3), (1, 2), (-1, 2), (-1, 3), (-4, 3)]:
        rim.Add(gp_Pnt(x, y, 0))
    rim.Close()
    spine = BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(gp_Pnt(), gp_Pnt(0, 0, 12)).Edge())
    sweep = BRepOffsetAPI_MakePipeShell(spine.Wire())
    guide = thread_path(16, 0, 0, 270, radius=5)
    sweep.SetMode(guide, False, BRepFill_TypeOfContact.BRepFill_NoContact)
    sweep.SetTolerance(1e-8, 1e-8, 1e-7)
    sweep.SetMaxDegree(14)
    sweep.Add(rim.Wire(), False, False)
    sweep.Build()
    if not sweep.IsDone() or not sweep.MakeSolid():
        raise Refused("OCCT could not close the helix-guided sweep of the notched section")
    return drilled(sweep.Shape(), 0, 0, 1, -1, 13)
