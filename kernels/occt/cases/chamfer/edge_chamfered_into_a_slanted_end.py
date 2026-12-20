"""An edge chamfered into a slanted end. The box from the origin to (40, 20, 12), its end at x = 40
cut aslant by the plane x = 40 − y tan 20° − z tan 15°; the edge along x where its front y = 0
meets its top z = 12 chamfered 3 back along both faces, the chamfer running out on the slanted
end."""
from blend import edges_where
from rims import chamfered
from slanted import block, front_top


def build():
    solid = block()
    return chamfered(solid, 3, edges_where(solid, front_top), "the edge along x")
