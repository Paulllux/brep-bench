+++
title = "A vent drilled aslant into a sealed round void and no further"
tags = ["feature", "hole", "cut", "up-to-face", "sphere", "cylinder", "void", "oblique", "analytic"]

[volume]
value = 53965.6998588725
exact = "a³ − (4/3)πR³ − πr²h/cos 30° + (2/3)π(R³ − q³), a = 40, R = 13, r = 5, h = 20, q = √(R² − r²) = 12: = 64000 − 7850π/3 − 1000π/√3"
tex = 'a^3 - \tfrac{4}{3}\pi R^3 - \frac{\pi r^2 h}{\cos 30^\circ} + \tfrac{2}{3}\pi\left(R^3 - q^3\right) = 64000 - \tfrac{7850\pi}{3} - \tfrac{1000\pi}{\sqrt3},\quad a = 40,\ R = 13,\ r = 5,\ h = 20,\ q = \sqrt{R^2 - r^2} = 12'

[area]
value = 11899.873883884567
exact = "6a² − πr²/cos 30° + 4πR² − 2πR(R − q) + 2πr(h/cos 30° − q) = 9600 + 530π + 350π/√3"
tex = '6a^2 - \frac{\pi r^2}{\cos 30^\circ} + 4\pi R^2 - 2\pi R(R - q) + 2\pi r\left(\frac{h}{\cos 30^\circ} - q\right) = 9600 + 530\pi + \tfrac{350\pi}{\sqrt3}'
+++

A block with a round void sealed inside it, and a vent drilled into the void from the top at an
angle.

The block is the cube from (−20, −20, −20) to (20, 20, 20). The void is the ball of radius 13 about
the origin, wholly inside the block and touching none of its faces.

The vent: a hole of radius 5 whose axis passes through the void's center, the origin, leaning 30°
from the z direction toward +x, along (sin 30°, 0, cos 30°). Drill it from the block's top, the face
z = 20, until it comes out into the void, and no further: the void's far side is not touched.

So the vent's mouth in the top is an ellipse centered at (20·tan 30°, 0, 20) ≈ (11.547, 0, 20),
which stays clear of the top's edges. Its wall is a cylinder from there to the circle of radius 5
where it meets the void's sphere, 12 from the origin along the axis, and the cap of the sphere
inside that circle is gone. The void is open to the outside: the solid has one boundary, not an
outer one and an inner one.

**As a set:**

$$[-20,20]^3 \setminus \bigl(B_{13} \cup \{\,\lVert p - (p\cdot a)\,a\rVert \le 5,\ p\cdot a \ge
0\,\}\bigr), \quad a = (\sin 30^\circ,\ 0,\ \cos 30^\circ)$$
