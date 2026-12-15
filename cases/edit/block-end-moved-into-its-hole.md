+++
title = "A block's end moved back into its hole"
tags = ["edit", "move-face", "hole", "planar", "cylinder", "analytic"]

[volume]
value = 8201.831643717265
exact = "10(840 − G), G = 25α − 2√21, α = acos(2/5), the part of the disk with x ≤ 28"
tex = '10\,(840-G),\quad G = 25\alpha-2\sqrt{21},\ \alpha=\arccos\tfrac25'

[area]
value = 2824.6427629170767
exact = "2(840 − G) + 10(116 − 2√21) + 100α, G = 25α − 2√21, α = acos(2/5)"
tex = '2\,(840-G)+10\left(116-2\sqrt{21}\right)+100\alpha,\quad G = 25\alpha-2\sqrt{21},\ \alpha=\arccos\tfrac25'
+++

A block, the box from the origin to (40, 30, 10), drilled right through along z by a hole of radius
5 whose axis is the vertical line through (30, 15).

Then edit it directly: move its end face, the plane x = 40, 12 back into the block, along −x, to the
plane x = 28. The plane now crosses the hole, 2 short of its axis, so what was a hole becomes a notch
open through the end: the end face is left as two rectangles, either side of the notch, and the part
of the hole's wall beyond x = 28 goes with the end of the block.

The result is the box from the origin to (28, 30, 10), less the cylinder of radius 5 about the
vertical line through (30, 15).

**As a set:**

$$\bigl([0,28]\times[0,30]\times[0,10]\bigr) \setminus \{\,(x-30)^2 + (y-15)^2 \le 5^2\,\}$$
