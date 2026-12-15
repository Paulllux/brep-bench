+++
title = "An edge rounded across the mouth of a square hole"
tags = ["fillet", "round", "hole", "cylinder", "planar", "analytic"]

[volume]
value = 22426.338397515647
exact = "40·30·20 − (1 − π/4)·6²·40 − 8(56 + Q + 80), Q = 4√5 + 18·asin(2/3) the area under the round over the hole"
tex = '24000 - 1440\left(1-\tfrac{\pi}{4}\right) - 8\,(136 + Q),\quad Q = 4\sqrt5 + 18\arcsin\tfrac23'

[area]
value = 5574.448685780663
exact = "2(600 − 36(1 − π/4)) + 40·14 + 40·20 + (40·30 − 64) + (40·24 − 32) + (120π − 48·asin(2/3)) + 2(136 + Q) + 8(14 + 2√5) + 160"
tex = '2\left(600-36\left(1-\tfrac{\pi}{4}\right)\right)+3424+120\pi-48\arcsin\tfrac23+2(136+Q)+8\left(14+2\sqrt5\right)+160'
+++

A block, the box from the origin to (40, 30, 20), with a square hole right through it along z: the
square from (16, 2) to (24, 10).

Round the edge where the block's front, y = 0, meets its top, z = 20, to radius 6, along its whole
length. The round is a quarter of the cylinder of radius 6 about the line y = 6, z = 14, tangent to
the top along y = 6. The hole's front wall is the plane y = 2, so the round is wider than the strip
of top between the edge and the hole: it runs on across the hole's mouth, taking the whole of the
mouth's front edge and part of its two sides, and the hole's walls end on it there. In front of the
hole and beyond it to either side it is one unbroken face.

The result is the block with that edge rounded, less the square hole.

**As a set:**

$$\bigl([0,40]\times[0,30]\times[0,20]\bigr) \setminus \bigl(\{\,y \le 6,\ z \ge 14,\ (y-6)^2 +
(z-14)^2 \ge 6^2\,\} \cup \{\,16 \le x \le 24,\ 2 \le y \le 10\,\}\bigr)$$
