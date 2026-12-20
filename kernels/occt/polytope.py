"""What the OCCT implementations of the cases on convex polyhedra share: the convex hull of a few
points, sewn from its faces."""
import math

from OCP.BRepBuilderAPI import (BRepBuilderAPI_MakeFace, BRepBuilderAPI_MakePolygon,
                                BRepBuilderAPI_MakeSolid, BRepBuilderAPI_Sewing)
from OCP.BRepLib import BRepLib
from OCP.TopoDS import TopoDS
from OCP.gp import gp_Pnt


def _sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def _cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def _dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def hull_faces(points, eps=1e-9):
    """The faces of the convex hull of `points` (no three of a face's corners in a line), each its
    corners in order counterclockwise seen from outside."""
    faces, seen = [], set()
    n = len(points)
    for i in range(n):
        for j in range(i + 1, n):
            for k in range(j + 1, n):
                normal = _cross(_sub(points[j], points[i]), _sub(points[k], points[i]))
                size = math.sqrt(_dot(normal, normal))
                if size < eps:
                    continue
                normal = tuple(x / size for x in normal)
                side = [_dot(normal, _sub(p, points[i])) for p in points]
                if max(side) > eps and min(side) < -eps:
                    continue
                if max(side) > eps:
                    normal = tuple(-x for x in normal)
                on = tuple(sorted(m for m in range(n) if abs(side[m]) <= eps))
                if on in seen:
                    continue
                seen.add(on)
                middle = tuple(sum(points[m][a] for m in on) / len(on) for a in range(3))
                u = _sub(points[on[0]], middle)
                u = tuple(x / math.sqrt(_dot(u, u)) for x in u)
                v = _cross(normal, u)
                ring = sorted(on, key=lambda m: math.atan2(_dot(_sub(points[m], middle), v),
                                                           _dot(_sub(points[m], middle), u)))
                faces.append([points[m] for m in ring])
    return faces


def hull(points):
    """The convex hull of `points`, a solid sewn from its planar faces."""
    sewing = BRepBuilderAPI_Sewing()
    for corners in hull_faces(points):
        wire = BRepBuilderAPI_MakePolygon()
        for c in corners:
            wire.Add(gp_Pnt(*c))
        wire.Close()
        sewing.Add(BRepBuilderAPI_MakeFace(wire.Wire()).Face())
    sewing.Perform()
    solid = BRepBuilderAPI_MakeSolid(TopoDS.Shell(sewing.SewedShape())).Solid()
    BRepLib.OrientClosedSolid_s(solid)
    return solid


def frustum(half_length, half_width, height, degrees):
    """The block on the rectangle from (−`half_length`, −`half_width`, 0) to (`half_length`,
    `half_width`, 0), `height` tall, its four sides leaning `degrees` in toward its middle."""
    k = height * math.tan(math.radians(degrees))
    return hull([(sx * a, sy * b, z) for z, a, b in [(0, half_length, half_width),
                                                      (height, half_length - k, half_width - k)]
                 for sx in (-1, 1) for sy in (-1, 1)])


def corner_cut_block(size, cut):
    """The box from the origin to `size`, its corner at the origin cut off by the plane through
    (cut[0], 0, 0), (0, cut[1], 0) and (0, 0, cut[2])."""
    (x, y, z), (a, b, c) = size, cut
    return hull([(a, 0, 0), (0, b, 0), (0, 0, c), (x, 0, 0), (0, y, 0), (0, 0, z),
                 (x, y, 0), (x, 0, z), (0, y, z), (x, y, z)])
