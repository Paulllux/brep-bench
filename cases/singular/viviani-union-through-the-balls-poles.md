+++
title = "A ball and a cylinder tangent inside it united, their curve through the ball's poles"
tags = ["singular", "pole", "tangent", "boolean", "union", "ssi", "singular-curve", "sphere", "cylinder", "analytic", "adversarial"]

[volume]
value = 4868.23958343596
exact = "4πR³/3 + π(R/2)²·24 − V₀ = 3800π/3 + 8000/9, R = 10, V₀ = 2000π/3 − 8000/9 the common part (singular/viviani-common-through-the-balls-poles)"
tex = '\tfrac{4\pi R^3}{3} + 24\pi\left(\tfrac{R}{2}\right)^2 - V_0 = \tfrac{3800\pi}{3} + \tfrac{8000}{9},\quad V_0 = \tfrac{2000\pi}{3} - \tfrac{8000}{9},\ R = 10'

[area]
value = 1539.3804002589986
exact = "490π: the sphere outside the cylinder, 4πR² − 2R²(π − 2) = 200π + 400, the wall outside the ball, 2π(R/2)·24 − 4R² = 240π − 400, and the two end disks, 2π(R/2)² = 50π, R = 10"
tex = '\left(4\pi R^2 - 2R^2(\pi - 2)\right) + \left(2\pi\tfrac{R}{2}\cdot 24 - 4R^2\right) + 2\pi\left(\tfrac{R}{2}\right)^2 = 490\pi,\quad R = 10'
+++

A ball of radius 10 centered on the origin, and a solid cylinder of radius 5 whose axis is the line
x = 0, y = 5, parallel to the z axis, running from z = −12 to z = 12. Unite them:
`tangent/viviani-union` turned a quarter turn about the z axis, so that the cylinder touches the
sphere from inside at (0, 10, 0).

The sphere and the cylinder's wall meet in Viviani's curve, (10 sin t cos t, 10 sin²t, 10 cos t),
which crosses itself at (0, 10, 0) and passes through (0, 0, 10) and (0, 0, −10). This case is
about those two points. Put the ball's poles there, on the z axis, and its seam, if it has one, on
the half plane y = 0, x > 0, through (10, 0, 0). The curve then runs through both poles, and at
each it leaves along the seam on one side and along the meridian opposite it on the other. If the
cylinder you make has a seam, put it on the line x = 0, y = 0, through the ball's center, on the
side of its wall away from (0, 10, 0).

**As a set:**

$$B_{10} \cup \{\,x^2 + (y-5)^2 \le 5^2,\ |z| \le 12\,\}$$
