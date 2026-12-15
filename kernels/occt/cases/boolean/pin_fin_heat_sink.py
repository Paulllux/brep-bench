"""A block from the origin to (60, 40, 14) milled down to a base 4 thick with 150 square pins, 2 by 2, on it:
16 channels along y cut one after another, then 11 along x, all to the plane z = 4."""
from edit import box, less


def build():
    sink = box((0, 0, 0), (60, 40, 14))
    # the channels between the pins are 2 wide; those at the edges run 1 past the block
    for i in range(16):
        sink = less(sink, box((4 * i - 1, -1, 4), (4 * i + 1, 41, 15)))
    for j in range(11):
        sink = less(sink, box((-1, 4 * j - 1, 4), (61, 4 * j + 1, 15)))
    return sink
