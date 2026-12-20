+++
title = "A round run over the end of a larger round"
tags = ["fillet", "torus", "tangent-chain", "corner"]

[volume]
value = 7082.622882576709
exact = "30·20·12 − (1 − π/4)·R²·30 − (1 − π/4)r²·[(20 − R) + (12 − R) + (π/2)(R − kr)] (Pappus over the torus), k = (10 − 3π)/(3(4 − π)), R = 4, r = 3/2"
tex = '30\cdot 20\cdot 12 - \left(1 - \tfrac{\pi}{4}\right)\left[30R^2 + r^2\left((20 - R) + (12 - R) + \tfrac{\pi}{2}(R - kr)\right)\right],\quad k = \tfrac{10 - 3\pi}{3(4 - \pi)},\ R = 4,\ r = \tfrac32'

[area]
value = 2320.915895751426
exact = "the box's faces less what the rounds take, with the round of R along x (πR/2)(30 − r), the round of r along the straight edges (πr/2)(20 − R + 12 − R) and over the quarter circle (π/2)·r((R − r)π/2 + r)"
tex = '\textstyle\sum \text{faces} + \tfrac{\pi R}{2}(30 - r) + \tfrac{\pi r}{2}(32 - 2R) + \tfrac{\pi}{2}\,r\left(\tfrac{\pi}{2}(R - r) + r\right)'
+++

The box from the origin to (30, 20, 12). Round its edge along x at y = 0, z = 12 to R = 4: a
quarter cylinder about the line y = 4, z = 8 from x = 0 to x = 30, ending on the box's two ends in
quarter circles. Then round the rim of its end at x = 30 where the end meets the top, the round
and the front: the edge along y at z = 12 from y = 4 to y = 20, the quarter circle of radius 4
where the end meets the first round, and the edge along z at y = 0 from z = 0 to z = 8, one chain
tangent throughout, to r = 3/2.

Along the straight edges the second round is a quarter cylinder of radius 3/2. Over the quarter
circle the ball rolls between the end face and the first round's cylinder, square to each other
along it, so it sweeps a quarter of a torus about the first round's axis, its middle circle of
radius R − r = 5/2 in the plane x = 30 − 3/2. The material it removes there is the section of a
square round's spandrel, of area (1 − π/4)r², turned a quarter turn about that axis at the radius
R − kr of its centroid. The chain ends square on the back at y = 20 and the floor at z = 0.

**As a set:**

$$\text{the box rounded along } (x, 0, 12) \text{ to } 4, \text{ then its end's rim at } x = 30 \text{ to } \tfrac32$$
