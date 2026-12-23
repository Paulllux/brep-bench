+++
title = "A post extruded up to a gabled ceiling, across its ridge"
tags = ["feature", "extrude", "up-to-face", "cylinder", "ellipse", "analytic"]

[volume]
value = 13330.77486055276
exact = "20·618 + ∫ h over the disk = 12360 + 2920π/9 − 28√3: the frame's section 36·30 − 462 = 618, and h = 39/2 + 3u/4 the post's height at u = x − 18, less 7(u − 2)/6 where u > 2, past the ridge"
tex = '20\cdot 618 + \int_{u^2 + v^2 \le 16}\left(\tfrac{39}{2} + \tfrac{3u}{4} - \tfrac{7}{6}\max(u - 2,\ 0)\right)du\,dv = 12360 + \tfrac{2920\pi}{9} - 28\sqrt3'

[area]
value = 5961.845017243305
exact = "2·618 + 20(132 + 86) − 16π − (5/4)(16π − s) − (13/12)s + (1460π/9 − 56√3/3) = 5596 + 1144π/9 − 58√3/3, s = 16π/3 − 4√3 the part of the disk past the ridge; the last bracket is the post's side"
tex = '2\cdot 618 + 20\,(132 + 86) - 16\pi - \tfrac{5}{4}(16\pi - s) - \tfrac{13}{12}s + \left(\tfrac{1460\pi}{9} - \tfrac{56\sqrt3}{3}\right) = 5596 + \tfrac{1144\pi}{9} - \tfrac{58\sqrt3}{3},\quad s = \tfrac{16\pi}{3} - 4\sqrt3'
+++

A frame with a gabled opening, and a round post standing on the opening's floor and reaching up to
its ceiling, where it meets both slopes.

The frame: the box from (0, 0, 0) to (36, 20, 30), with an opening right through it along y. The
opening's section, in x and z, is the pentagon (4, 4), (32, 4), (32, 20), (20, 25), (4, 13): a floor
at z = 4, two upright walls, and a ceiling of two slopes that meet in a ridge at x = 20, z = 25. The
slope on the left rises 3 in 4 and the one on the right falls 5 in 12, so they lean differently.

The post: the disk of radius 4 about (x, y) = (18, 10) on the opening's floor, z = 4, extruded up
(along +z) until it meets the ceiling, and joined to the frame. The ridge passes over the disk, 2
from its center, so the post ends on both slopes, joined to them over two pieces of ellipses that
meet along the ridge, on the plane z = 25 − 3(20 − x)/4 where x < 20 and on z = 25 − 5(x − 20)/12
where x > 20. It fills the space between the disk and the ceiling, no more and no less; it does not
stop where it first touches a slope, nor at the height of the ceiling over its center.

**As a set:**

$$\bigl([0,36]\times[0,20]\times[0,30] \setminus W\bigr) \cup \bigl(W \cap \{\,(x-18)^2 + (y-10)^2
\le 4^2\,\}\bigr)$$

with W the opening, $\{\,4 \le x \le 32,\ 0 \le y \le 20,\ 4 \le z \le 25 - \max\bigl(\tfrac34(20 -
x),\ \tfrac{5}{12}(x - 20)\bigr)\,\}$.
