+++
title = "Viviani's solid, its curve through the ball's poles"
tags = ["singular", "pole", "tangent", "boolean", "common", "ssi", "singular-curve", "sphere", "cylinder", "analytic", "adversarial"]

[volume]
value = 1205.5062135043065
exact = "2R³(π − 4/3)/3 = 2000π/3 − 8000/9, R = 10 (tangent/viviani-common)"
tex = '\tfrac{2R^3}{3}\left(\pi - \tfrac{4}{3}\right) = \tfrac{2000\pi}{3} - \tfrac{8000}{9},\quad R = 10'

[area]
value = 628.3185307179587
exact = "2πR² = 200π: the sphere inside the cylinder, 2R²(π − 2), and the wall inside the ball, 4R², R = 10 (tangent/viviani-common)"
tex = '2R^2(\pi - 2) + 4R^2 = 2\pi R^2 = 200\pi,\quad R = 10'
+++

A ball of radius 10 centered on the origin, and a solid cylinder of radius 5 whose axis is the line
x = 0, y = 5, parallel to the z axis, running from z = −12 to z = 12. Make the solid common to
both: `tangent/viviani-common` turned a quarter turn about the z axis, so that the cylinder
touches the sphere from inside at (0, 10, 0).

The sphere and the cylinder's wall meet in Viviani's curve, (10 sin t cos t, 10 sin²t, 10 cos t):
a figure eight that crosses itself at (0, 10, 0) and passes through (0, 0, 10) and (0, 0, −10).
This case is about those two points. Put the ball's poles there, on the z axis, and its seam, if
it has one, on the half plane y = 0, x > 0, through (10, 0, 0). The curve then runs through both
poles, and at each it leaves along the seam on one side, toward +x, and along the meridian
opposite it on the other, toward −x: near a pole, the wall is the plane y = 0 bent by a hair.
If the cylinder you make has a seam, put it on the line x = 0, y = 0, through the ball's center,
on the side of its wall away from (0, 10, 0).

**As a set:**

$$B_{10} \cap \{\,x^2 + (y-5)^2 \le 5^2,\ |z| \le 12\,\}$$
