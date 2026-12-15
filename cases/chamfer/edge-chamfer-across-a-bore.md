+++
title = "An edge chamfered across the mouth of a bore"
tags = ["chamfer", "hole", "ellipse", "planar", "cylinder", "analytic"]

[volume]
value = 22516.2033105131
exact = "40·30·20 − (5²/2)·40 − (320π − M), M = 10√15 − G the part of the bore the chamfer cuts off, G = 16α − √15, α = acos(1/4)"
tex = '23500 - 320\pi + M,\quad M = 10\sqrt{15} - G,\ G = 16\alpha - \sqrt{15},\ \alpha=\arccos\tfrac14'

[area]
value = 5432.396171307952
exact = "2(600 − 25/2) + 600 + 800 + (1200 − 16π) + (1000 − 16π + G) + √2(200 − G) + 160π − 8(√15 − α)"
tex = '4775 + 128\pi + G + \sqrt2\,(200 - G) - 8\left(\sqrt{15} - \alpha\right)'
+++

A block, the box from the origin to (40, 30, 20), bored right through along z by a hole of radius 4
about the vertical line through (20, 6).

Chamfer the edge where the block's front, y = 0, meets its top, z = 20, along its whole length, by 5
on both faces: the chamfer is the plane z = y + 15, from z = 15 on the front to y = 5 on the top. The
bore comes as near the front as y = 2, so the chamfer is wider than the strip of top before it: it
cuts across the bore's mouth, whose rim is left part circle, on the top behind y = 5, and part
ellipse, on the chamfer. Round the bore's front the chamfer is one unbroken face.

The result is the block with that edge chamfered, less the bore.

**As a set:**

$$\{\,p \in [0,40]\times[0,30]\times[0,20] : y + 20 - z \ge 5,\ (x-20)^2 + (y-6)^2 \ge 4^2\,\}$$
