+++
title = "A block drilled through aslant, shrunk"
tags = ["offset", "shrink", "cylinder", "oblique", "ellipse"]

[volume]
value = 15117.507353885107
exact = "37 · 27 · 17 − πρ²h/cos θ, ρ = 4 + d, h = 20 − 2d, θ = 30°, d = 3/2"
tex = '37 \cdot 27 \cdot 17 - \frac{\pi\rho^2 h}{\cos\theta},\quad \rho = 4 + d,\ h = 20 - 2d,\ \theta = 30^\circ,\ d = \tfrac{3}{2}'

[area]
value = 4632.891239151257
exact = "2(37·27 + 37·17 + 27·17) − 2πρ²/cos θ + 2πρh/cos θ: the shrunk box less two elliptic mouths, with the hole's wall between them"
tex = '2(37\cdot 27 + 37\cdot 17 + 27\cdot 17) - \frac{2\pi\rho^2}{\cos\theta} + \frac{2\pi\rho h}{\cos\theta}'
+++

The box from the origin to (40, 30, 20), drilled through from its top to its bottom by a hole of
diameter 8 whose axis passes through (20, 15, 10) leaning 30° from the z axis toward +x: a passage
drilled at an angle, its mouths ellipses on the top and the bottom. Shrink the drilled block by
3/2.

Shrinking a solid with a hole through it shrinks the solid and grows the hole: a point is at least
3/2 inside the drilled block when it is at least 3/2 inside the box and at least 3/2 from the hole.
So the solid is the box from (3/2, 3/2, 3/2) to (77/2, 57/2, 37/2), 37 × 27 × 17, less the
cylinder of radius 11/2 about the same slanted axis. Between two parallel planes h = 17 apart the
cylinder's slanted piece has the volume πρ²h/cos θ and its wall the area 2πρh/cos θ, and each mouth
is an ellipse of semi-axes ρ/cos θ and ρ. Each edge where the wall meets the top or bottom is an
ellipse, and the dihedral angle along it runs from 60° to 120°.

**As a set:**

$$\bigl([0,40]\times[0,30]\times[0,20] \setminus C\bigr) \ominus B_{3/2},\quad C = \{\,p : |(p - (20, 15, 10)) \times (\sin 30^\circ, 0, \cos 30^\circ)| < 4\,\}$$
