"""A block drilled by a row of holes, some of them deleted. A block, the box from the origin to
(`length`, `width`, `height`), drilled right through along z by `count` holes of radius `radius`
in a row along x, `pitch` apart, the row centered on the block's middle, each hole its own cut.

Then edit the block directly: delete the walls of the first `deleted` of the holes, those of
lowest x. Deleting a face takes it out of the solid and closes the gap it leaves with the faces
round it, each run on along its own surface until they meet. Each wall's two ends are the whole
of a circle in the top and a circle in the bottom, so those two faces close over the openings and
nothing else changes: the other holes stay.

Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
(`edit/hole-deleted`)."""
from bench import face_through
from edit import box, deleted, drilled
from params import param


def build():
    length, width, height = param("length", 20), param("width", 10), param("height", 10)
    count, gone = round(param("count", 1)), round(param("deleted", 1))
    radius, pitch = param("radius", 3), param("pitch", 8)

    def at(k):
        # Where the k-th hole's axis stands along x: the row centered on the block's middle.
        return length / 2 + (k - (count - 1) / 2) * pitch

    block = box((0, 0, 0), (length, width, height))
    for k in range(count):
        # Each drill runs 1 past the floor and the top.
        block = drilled(block, at(k), width / 2, radius, -1, height + 1)
    # Each wall to delete is picked by the point of it farthest along x, at mid-height.
    walls = [face_through(block, (at(k) + radius, width / 2, height / 2)) for k in range(gone)]
    return deleted(block, walls)
