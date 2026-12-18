+++
title = "A ball bored by a cylinder tangent inside it, its curve through the ball's poles"
tags = ["singular", "pole", "tangent", "boolean", "cut", "ssi", "singular-curve", "sphere", "cylinder", "analytic", "adversarial"]

[volume]
value = 2983.2839912820846
exact = "4πR³/3 − V₀ = 2000π/3 + 8000/9, R = 10, V₀ = 2000π/3 − 8000/9 the common part (singular/viviani-common-through-the-balls-poles)"
tex = '\tfrac{4\pi R^3}{3} - V_0 = \tfrac{2000\pi}{3} + \tfrac{8000}{9},\quad V_0 = \tfrac{2000\pi}{3} - \tfrac{8000}{9},\ R = 10'

[area]
value = 1428.3185307179585
exact = "2πR² + 8R² = 200π + 800: the sphere outside the cylinder, 4πR² − 2R²(π − 2), and the wall inside the ball, 4R², R = 10"
tex = '\left(4\pi R^2 - 2R^2(\pi - 2)\right) + 4R^2 = 2\pi R^2 + 8R^2 = 200\pi + 800,\quad R = 10'
+++

A ball of radius 10 centered on the origin, bored by a solid cylinder of radius 5 whose axis is the
line x = 0, y = 5, parallel to the z axis, running from z = −12 to z = 12: `tangent/viviani-cut`
turned a quarter turn about the z axis. The cylinder touches the sphere from inside at
(0, 10, 0): at z = 0 the ball's section is a crescent whose horns close on that point. Around it
what is left is two slivers, one toward +x and one toward −x, each between the wall and the
sphere, thinning to nothing as they reach it. The result is one solid, pinched to that point.

The sphere and the cylinder's wall meet in Viviani's curve, (10 sin t cos t, 10 sin²t, 10 cos t),
which crosses itself at (0, 10, 0) and passes through (0, 0, 10) and (0, 0, −10). This case is
about those two points. Put the ball's poles there, on the z axis, and its seam, if it has one, on
the half plane y = 0, x > 0, through (10, 0, 0). The curve then runs through both poles, and at
each it leaves along the seam on one side and along the meridian opposite it on the other. If the
cylinder you make has a seam, put it on the line x = 0, y = 0, through the ball's center, on the
side of its wall away from (0, 10, 0).

**As a set:**

$$B_{10} \setminus \{\,x^2 + (y-5)^2 \le 5^2,\ |z| \le 12\,\}$$
