"""A spherical cap of any width thickened outward, its rim a cone. The cap of the sphere of radius
`radius` about the origin within `half_angle` (degrees) of the z axis, thickened by `thickness`
away from the sphere's center. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where
not given (`thicken/spherical-cap`: cos α = 3/5)."""
from math import acos, degrees, pi, radians

from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace
from OCP.gp import gp_Ax3, gp_Sphere

from params import param
from thicken import thicken


def build():
    radius, thickness = param("radius", 10), param("thickness", 2)
    alpha = radians(param("half_angle", degrees(acos(3 / 5))))
    # latitude v from the rim, `half_angle` from the pole, to the pole
    sphere = gp_Sphere(gp_Ax3(), radius)
    sheet = BRepBuilderAPI_MakeFace(sphere, 0, 2 * pi, pi / 2 - alpha, pi / 2).Face()
    return thicken(sheet, thickness)
