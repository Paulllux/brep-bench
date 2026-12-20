+++
title = "A block with a corner cut off aslant, shrunk by 3"
tags = ["offset", "shrink", "planar", "oblique"]

[volume]
value = 2008
exact = "(30 − 2d)(20 − 2d)(12 − 2d) − 64s³, s = 1 − d/6, d = 3: 24 × 14 × 6 − 8"
tex = '(30 - 2d)(20 - 2d)(12 - 2d) - 64s^3,\quad s = 1 - \tfrac{d}{6},\ d = 3'

[area]
value = 1120
exact = "2(24·14 + 14·6 + 6·24) − 88s² + 56s², s = 1/2: the shrunk box's faces, less the three triangles of the cut corner, with its slanted triangle"
tex = '2(24\cdot 14 + 14\cdot 6 + 6\cdot 24) - 88s^2 + 56s^2,\quad s = \tfrac{1}{2}'
+++

The box from the origin to (30, 20, 12), its corner at the origin cut off by the plane through
(12, 0, 0), (0, 8, 0) and (0, 0, 4), x/12 + y/8 + z/4 = 1: the corner's tetrahedron removed, a
slanted triangular face in its place, square to none of the axes. Shrink it by 3.

The block is convex, so shrunk it is the meet of its seven half spaces each moved 3 inward. The
plane's unit normal is (2, 3, 6)/7, and moved 3 inward it is x/12 + y/8 + z/4 = 1 + 3 · 7/24.
Measured from the shrunk box's corner at (3, 3, 3), where the three box faces moved inward meet, it
is x/12 + y/8 + z/4 = s, s = 1 − 3(11 − 7)/24 = 1/2: the cut is the same triangle at half its
size, legs 6, 4 and 2. The shrunk box is 24 × 14 × 6; the corner tetrahedron, 64s³ = 8 in volume,
is gone from it, and the slanted triangle, 56s² = 14 in area, stands for three right triangles of
area 22 on the box's faces.

**As a set:**

$$\bigl([0,30]\times[0,20]\times[0,12] \cap \{\,x/12 + y/8 + z/4 \ge 1\,\}\bigr) \ominus B_{3}$$
