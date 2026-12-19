"""A pipe along a helix. A pipe of circular section, radius `section`, following a helix about
the z axis. The helix has radius `radius` and rises `pitch` per turn. It starts at (`radius`, 0,
0), turns right-handed (from +x toward +y) and makes `turns` turns, which need not be a whole
number. The section stays square to the path, and the pipe's ends are flat. Its numbers from
`BREP_BENCH_PARAMS`, the public instance's where not given (`sweep/helical-pipe`)."""
import math

from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeWire
from OCP.BRepLib import BRepLib
from OCP.BRepOffsetAPI import BRepOffsetAPI_MakePipeShell
from OCP.Geom import Geom_CylindricalSurface
from OCP.Geom2d import Geom2d_Line
from OCP.gp import gp, gp_Ax2, gp_Ax3, gp_Circ, gp_Dir, gp_Dir2d, gp_Pnt, gp_Pnt2d, gp_Vec

from bench import Refused
from params import param


def helix(radius, pitch, turns):
    """The helix as OCCT draws one: a straight line in the (angle, height) parameters of a
    cylinder. The cylinder's frame is gp.XOY, so angle 0 is +x and the angle turns toward +y;
    each turn, the line climbs 2π in angle and `pitch` in height."""
    cylinder = Geom_CylindricalSurface(gp_Ax3(gp.XOY_s()), radius)
    line = Geom2d_Line(gp_Pnt2d(0, 0), gp_Dir2d(2 * math.pi, pitch))
    length = turns * math.hypot(2 * math.pi, pitch)  # of the line, in the parameter plane
    edge = BRepBuilderAPI_MakeEdge(line, cylinder, 0, length).Edge()
    BRepLib.BuildCurves3d_s(edge, 1e-9)  # the helix in space, from the line on the cylinder
    return edge


def build():
    path = helix(param("radius", 10), param("pitch", 5), param("turns", 3))
    # The section where the helix starts: a circle centered on the helix, square to it.
    start, tangent = gp_Pnt(), gp_Vec()
    curve = BRepAdaptor_Curve(path)
    curve.D1(curve.FirstParameter(), start, tangent)
    circle = gp_Circ(gp_Ax2(start, gp_Dir(tangent)), param("section", 1))
    section = BRepBuilderAPI_MakeEdge(circle).Edge()

    pipe = BRepOffsetAPI_MakePipeShell(BRepBuilderAPI_MakeWire(path).Wire())
    pipe.SetMode(True)  # Frenet: the section keeps square to the helix
    pipe.Add(BRepBuilderAPI_MakeWire(section).Wire())
    pipe.Build()
    if not pipe.IsDone():
        raise Refused("BRepOffsetAPI_MakePipeShell could not sweep the circle along the helix")
    if not pipe.MakeSolid():  # close the ends with flat discs
        raise Refused("the swept pipe did not close into a solid")
    return pipe.Shape()
