"""Sew a split toroidal pipe wall with unmatched seam subdivisions at mid-bend."""
from math import cos, pi, sin

from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakeFace,
                                BRepBuilderAPI_MakeWire)
from OCP.Geom import Geom_ToroidalSurface
from OCP.TopoDS import TopoDS
from OCP.gp import gp, gp_Ax2, gp_Ax3, gp_Circ, gp_Dir, gp_Pnt

from params import param
from sweep import sewn


def annulus(u):
    # With normal -e_phi the circle's second basis vector is +z at v=0.
    c, s = cos(u), sin(u)
    axes = gp_Ax2(gp_Pnt(20*c, 20*s, 0), gp_Dir(s, -c, 0),
                  gp_Dir(c*cos(pi/8), s*cos(pi/8), sin(pi/8)))

    def rim(r):
        return BRepBuilderAPI_MakeWire(BRepBuilderAPI_MakeEdge(gp_Circ(axes, r)).Edge()).Wire()

    cap = BRepBuilderAPI_MakeFace(rim(4), True)
    cap.Add(TopoDS.Wire(rim(3).Reversed()))
    return cap.Face()


def build():
    end = 2*pi - param("gap", .001)
    faces = [annulus(0), annulus(end).Reversed()]
    for r in (3, 4):
        torus = Geom_ToroidalSurface(gp_Ax3(gp.XOY_s()), 20, r)
        for lo, hi, start in [(0, end/2, 0), (end/2, end, pi/4)]:
            for j in range(4):
                v = start + j*pi/2
                f = BRepBuilderAPI_MakeFace(torus, lo, hi, v, v + pi/2, 1e-8).Face()
                faces.append(f if r == 4 else f.Reversed())
    return sewn(faces)
