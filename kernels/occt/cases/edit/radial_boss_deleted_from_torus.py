"""Delete the exposed boss across both seams of the neighboring torus."""
from OCP.BRepAdaptor import BRepAdaptor_Surface
from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder, BRepPrimAPI_MakeTorus
from OCP.GeomAbs import GeomAbs_Cylinder, GeomAbs_Plane
from OCP.ShapeFix import ShapeFix_Shape
from OCP.TopAbs import TopAbs_FACE
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from edit import deleted, united
from sweep import found


def build():
    ring = BRepPrimAPI_MakeTorus(15, 4).Shape()
    axis = gp_Ax2(gp_Pnt(15, 0, 0), gp_Dir(1, 0, 0))
    part = united(ring, BRepPrimAPI_MakeCylinder(axis, 2, 9).Shape())
    faces = [TopoDS.Face(f) for f in found(part, TopAbs_FACE)]
    boss = [f for f in faces if BRepAdaptor_Surface(f).GetType() in (GeomAbs_Cylinder, GeomAbs_Plane)]
    # Repair the periodic seam p-curves after closing the opening.
    repair = ShapeFix_Shape(deleted(part, boss))
    repair.Perform()
    return repair.Shape()
