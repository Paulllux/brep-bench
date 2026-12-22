"""The variable round is the near side of a cone tangent to x=0 and y=0."""
from math import pi, sqrt

from OCP.BRepPrimAPI import BRepPrimAPI_MakeCone, BRepPrimAPI_MakeSphere
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from edit import extruded, less


def build():
    # The tangent rays lie in z=sqrt(2)*(x+y). Only the region above
    # that plane and outside the cone belongs to the discarded corner.
    outer = BRepPrimAPI_MakeSphere(8, 0, pi/2, pi/2).Shape()
    wall = less(outer, BRepPrimAPI_MakeSphere(2).Shape())
    axis = gp_Ax2(gp_Pnt(), gp_Dir(1, 1, sqrt(2)), gp_Dir(1, -1, 0))
    cone = BRepPrimAPI_MakeCone(axis, 0, 12/sqrt(3), 12).Shape()
    # The sloping base spans the entire corner inside the outer sphere.
    corner = extruded([(-1, -1, -2*sqrt(2)), (11, -1, 10*sqrt(2)), (-1, 11, 10*sqrt(2))],
                      (0, 0, 20))
    return less(wall, less(corner, cone))
