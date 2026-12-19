"""A ball cut by a plane and shelled open at the cut. The part of the ball of radius `radius`
centered on the origin below the plane `height` above its lowest point, z = `height` − `radius`.
Shell it inward to a wall `thickness` thick, open at its flat face. The outside of the wall is its
sphere, unmoved, and the inside is the sphere moved `thickness` inward along its normal, onto the
surface offset `thickness` from it. The moved faces are extended or trimmed where they meet one
another, and run on until they meet the surface of an opening, which is left as a rim between the
outside and the inside. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
(`shell/sphere-open-at-a-cap`)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut
from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace
from OCP.BRepPrimAPI import BRepPrimAPI_MakeHalfSpace, BRepPrimAPI_MakeSphere
from OCP.gp import gp, gp_Pln, gp_Pnt

from bench import Refused
from params import param
from shell import face_through, shell


def ball_below(radius, cut):
    """The ball less everything above the plane z = cut."""
    ball = BRepPrimAPI_MakeSphere(gp_Pnt(0, 0, 0), radius).Shape()
    plane = BRepBuilderAPI_MakeFace(gp_Pln(gp_Pnt(0, 0, cut), gp.DZ_s())).Face()
    above = BRepPrimAPI_MakeHalfSpace(plane, gp_Pnt(0, 0, cut + 1)).Solid()
    less = BRepAlgoAPI_Cut(ball, above)
    if not less.IsDone():
        raise Refused("BRepAlgoAPI_Cut declined the half-space")
    return less.Shape()


def build():
    radius, height, thickness = param("radius", 5), param("height", 8), param("thickness", 1)
    cut = height - radius
    solid = ball_below(radius, cut)
    return shell(solid, [face_through(solid, (0, 0, cut))], thickness)
