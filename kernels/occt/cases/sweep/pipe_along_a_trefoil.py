"""A trefoil built as a closed circular pipe on exact rational sextic arcs."""
from cmath import exp
from math import comb, pi

from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeWire
from OCP.BRepOffsetAPI import BRepOffsetAPI_MakePipeShell
from OCP.Geom import Geom_BezierCurve
from OCP.collections import Array1_gp_Pnt, Array1_double
from OCP.gp import gp_Ax2, gp_Circ, gp_Dir, gp_Pnt, gp_Vec

from bench import Refused
from sweep import sewn


def segment(a, b):
    # For linear complex Z from exp(ia/2) to exp(ib/2), exp(it)=Z/conj(Z).
    # Multiply the given trefoil by |Z|^6 to obtain homogeneous polynomials.
    # Coefficient i of Z^m * conj(Z)^(6-m) in degree-six Bernstein form:
    u, v = exp(.5j*a), exp(.5j*b)

    def power(m, i):
        return sum(comb(m, j)*comb(6-m, i-j) * u**(m-j) * v**j
                   * u.conjugate()**(6-m-i+j) * v.conjugate()**(i-j)
                   for j in range(max(0, i+m-6), min(m, i)+1)) / comb(6, i)

    poles, weights = Array1_gp_Pnt(1, 7), Array1_double(1, 7)
    for i in range(7):
        xy, z = 40*power(5, i), power(6, i)
        w = 5*power(3, i).real - 3*z.imag
        poles.SetValue(i+1, gp_Pnt(xy.real/w, xy.imag/w, 30*z.real/w))
        weights.SetValue(i+1, w)
    return Geom_BezierCurve(poles, weights)


def sheet(curve):
    # The initial circle's seam follows the Frenet normal. Adjacent spans
    # then have matching rims, including the last and first.
    p, tangent, accel = gp_Pnt(), gp_Vec(), gp_Vec()
    curve.D2(0, p, tangent, accel)
    axis = gp_Ax2(p, gp_Dir(tangent), gp_Dir(accel))
    circle = BRepBuilderAPI_MakeEdge(gp_Circ(axis, 1)).Edge()
    spine = BRepBuilderAPI_MakeEdge(curve).Edge()
    pipe = BRepOffsetAPI_MakePipeShell(BRepBuilderAPI_MakeWire(spine).Wire())
    pipe.SetMode(True)
    pipe.SetMaxDegree(14)
    pipe.SetMaxSegments(100)
    pipe.SetTolerance(1e-8, 1e-8, 1e-8)
    pipe.Add(BRepBuilderAPI_MakeWire(circle).Wire())
    pipe.Build()
    if not pipe.IsDone():
        raise Refused("OCCT could not sweep the trefoil arc")
    return pipe.Shape()


def build():
    step = pi/6
    return sewn([sheet(segment(i*step, (i+1)*step)) for i in range(12)])
