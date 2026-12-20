+++
title = "A block with a corner cut off aslant, shrunk until the cut closes to a point"
tags = ["offset", "shrink", "planar", "oblique", "vanishing-face", "singular"]

[volume]
value = 576
exact = "18 × 8 × 4: the box from the origin to (30, 20, 16) shrunk by 6, the cut gone"
tex = '18 \times 8 \times 4'

[area]
value = 496
exact = "2(18·8 + 8·4 + 4·18)"
tex = '2(18\cdot 8 + 8\cdot 4 + 4\cdot 18)'
+++

The box from the origin to (30, 20, 16), its corner at the origin cut off by the plane through
(12, 0, 0), (0, 8, 0) and (0, 0, 4), x/12 + y/8 + z/4 = 1. Shrink it by 6.

Shrunk, the block is the meet of its seven half spaces each moved 6 inward. As in
`offset/corner-cut-block-shrunk`, measured from the shrunk box's corner at (6, 6, 6) the moved plane
cuts the triangle at s = 1 − 6/6 = 0 times its size: it passes through that corner and touches the
shrunk box nowhere else. Four planes meet in one point, three of them the box's faces moved 6 in
and the fourth the cut moved 6 along its slanted normal, and the slanted face has shrunk to that
point. The solid is the box from (6, 6, 6) to (24, 14, 10), with no trace of the cut.

**As a set:**

$$\bigl([0,30]\times[0,20]\times[0,16] \cap \{\,x/12 + y/8 + z/4 \ge 1\,\}\bigr) \ominus B_{6}$$
