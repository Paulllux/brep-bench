"""A block drilled through aslant, its hole deleted: the block is whole again. A block `length` ×
`width` × `height` between the origin and (`length`, `width`, `height`), drilled straight through
from its top to its bottom by a round hole of radius `radius`. The hole's axis passes through
(`x`, `y`, `height`/2) and leans `tilt` degrees from the z direction toward the direction `turn`
degrees from +x toward +y. The cutting cylinder runs past both faces.

Then edit the block directly: delete the hole's wall. Deleting a face takes it out of the solid and
closes the gap it leaves with the faces round it, each run on along its own surface until they meet.
The wall's two ends are the whole of an ellipse in the top and an ellipse in the bottom, so those
two faces close over the openings and nothing else changes.

The result is the block between the origin and (`length`, `width`, `height`). Its numbers from
`BREP_BENCH_PARAMS`, the public instance's where not given (`edit/hole-deleted`)."""
from math import cos, radians, sin

from OCP.BRepPrimAPI import BRepPrimAPI_MakeCylinder
from OCP.gp import gp_Ax2, gp_Dir, gp_Pnt

from bench import face_through
from edit import box, deleted, less
from params import param


def build():
    length, width, height = param("length", 20), param("width", 10), param("height", 10)
    tilt, turn = radians(param("tilt", 0)), radians(param("turn", 0))
    radius, x, y = param("radius", 3), param("x", 10), param("y", 5)
    along = (sin(tilt) * cos(turn), sin(tilt) * sin(turn), cos(tilt))
    # the drill runs past both faces: each end's disc wholly beyond its face, and 1 more
    reach = (height / 2 + radius * sin(tilt)) / cos(tilt) + 1
    start = gp_Pnt(x - reach * along[0], y - reach * along[1], height / 2 - reach * along[2])
    drill = BRepPrimAPI_MakeCylinder(gp_Ax2(start, gp_Dir(*along)), radius, 2 * reach).Shape()
    block = less(box((0, 0, 0), (length, width, height)), drill)
    # a point on the wall at mid-height: `radius` from the axis, level, square to the lean
    wall = face_through(block, (x - radius * sin(turn), y + radius * cos(turn), height / 2))
    return deleted(block, [wall])
