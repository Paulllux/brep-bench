"""A quarter ring swept a turn and a half by a screw of unit rise per radian."""
from math import pi

from sweep import ring_sector, screwed, united


def build():
    # The top and forward radial end lead. A span shorter than 270 degrees
    # cannot reenter the same angular sector, so these faces can travel together.
    sector = ring_sector(2, 5, 0, 5, 0, 90)
    return united(screwed(sector, 2*pi, 0, 540, span=180, whole=True))
