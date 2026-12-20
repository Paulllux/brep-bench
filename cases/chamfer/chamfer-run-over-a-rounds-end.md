+++
title = "A chamfer run over the end of a round"
tags = ["chamfer", "cone", "tangent-chain", "corner"]

[volume]
value = 7063.80610789402
exact = "30·20·12 − (1 − π/4)·R²·30 − (c²/2)·[(20 − R) + (12 − R) + (π/2)(R − c/3)] (Pappus over the cone), R = 4, c = 3/2"
tex = '30\cdot 20\cdot 12 - \left(1 - \tfrac{\pi}{4}\right)30R^2 - \tfrac{c^2}{2}\left[(20 - R) + (12 - R) + \tfrac{\pi}{2}\left(R - \tfrac{c}{3}\right)\right],\quad R = 4,\ c = \tfrac32'

[area]
value = 2312.037105797404
exact = "the box's faces less what the round and the chamfer take, with the round (πR/2)(30 − c), the chamfer's planes c√2(20 − R + 12 − R) and its cone (π/2)c√2(R − c/2)"
tex = '\textstyle\sum \text{faces} + \tfrac{\pi R}{2}(30 - c) + c\sqrt2\,(32 - 2R) + \tfrac{\pi}{2}\,c\sqrt2\left(R - \tfrac{c}{2}\right)'
+++

The box from the origin to (30, 20, 12), its edge along x at y = 0, z = 12 rounded to R = 4, as in
`fillet/round-run-over-a-rounds-end`. Then chamfer the rim of its end at x = 30 where the end meets
the top, the round and the front, one chain tangent throughout, by c = 3/2 on both faces.

Along the straight edges the chamfer is a plane at 45°, its section a right triangle of legs 3/2.
Over the quarter circle each section in a plane through the round's axis is the same triangle, 3/2
in along the end and 3/2 along the round's cylinder, so the chamfer there is a quarter of a cone
about the round's axis, from the circle of radius 4 at x = 30 − 3/2 to the circle of radius 5/2 at
x = 30, and the three pieces meet tangent to one another.

**As a set:**

$$\text{the box rounded along } (x, 0, 12) \text{ to } 4, \text{ then its end's rim at } x = 30 \text{ chamfered } \tfrac32$$
