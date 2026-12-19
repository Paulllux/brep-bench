"""A plate with a row of holes and posts, grown. The plate `length` × `width` × `thickness` from
(−length/2, −width/2, 0), with a row of `bores` + `posts` round features of radius `radius` along
y = 0, `pitch` apart and centered on the plate's center: the first `bores` holes drilled through
along z, the others posts standing `rise` high on the plate's top; the whole grown by `growth`:
every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the public instance's
where not given (`offset/drilled-plate-grown`)."""
from OCP.BRepAlgoAPI import BRepAlgoAPI_Cut, BRepAlgoAPI_Fuse
from OCP.BRepPrimAPI import BRepPrimAPI_MakeBox, BRepPrimAPI_MakeCylinder
from OCP.gp import gp, gp_Ax2, gp_Pnt

from bench import Refused
from offset import offset
from params import param


def build():
    length, width, thickness = param("length", 20), param("width", 20), param("thickness", 4)
    bores, posts = round(param("bores", 1)), round(param("posts", 0))
    radius, pitch, rise = param("radius", 3), param("pitch", 12), param("rise", 2)
    part = BRepPrimAPI_MakeBox(gp_Pnt(-length / 2, -width / 2, 0),
                               gp_Pnt(length / 2, width / 2, thickness)).Shape()
    for k in range(bores + posts):
        # Where the k-th feature's axis stands along x: the row centered on the plate's center.
        x = (k - (bores + posts - 1) / 2) * pitch
        if k < bores:
            # A hole: the drill runs 1 past both faces of the plate.
            drill = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(x, 0, -1), gp.DZ_s()), radius,
                                             thickness + 2).Shape()
            cut = BRepAlgoAPI_Cut(part, drill)
            if not cut.IsDone():
                raise Refused(f"BRepAlgoAPI_Cut declined hole {k}")
            part = cut.Shape()
        else:
            # A post: a cylinder standing on the plate's top, united with it.
            post = BRepPrimAPI_MakeCylinder(gp_Ax2(gp_Pnt(x, 0, thickness), gp.DZ_s()), radius,
                                            rise).Shape()
            union = BRepAlgoAPI_Fuse(part, post)
            if not union.IsDone():
                raise Refused(f"BRepAlgoAPI_Fuse declined post {k}")
            part = union.Shape()
    return offset(part, param("growth", 1))
