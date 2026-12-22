"""Unite two concentric windowed sleeves across a nearly closed port."""
from math import degrees

from edit import cylinder, drilled, less, united
from params import param
from sweep import ring_sector


def sleeve(a, b, start):
    tube = drilled(cylinder((0, 0, 0), b, 12), 0, 0, a, -1, 13)
    return less(tube, ring_sector(a - 1, b + 1, 3, 9, start, start + 60))


def build():
    shift = (1 - 2 * param("open_port", 1)) * degrees(param("shift", .001))
    return united(sleeve(8, 11, 0), sleeve(11, 14, 60 + shift))
