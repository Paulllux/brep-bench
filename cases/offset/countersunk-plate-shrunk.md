+++
title = "A plate with a countersunk hole, shrunk by 1"
tags = ["offset", "shrink", "cone", "cylinder", "analytic"]

[volume]
value = 10698.898626175842
exact = "38 · 38 · 8 − π[25(6 − √2) + ((7 + √2)³ − 125)/3]: the shrunk box less the hole grown by 1, its bore of radius 5 up to z = 7 − √2 and its countersink ρ = z − 2 + √2 above"
tex = '38 \cdot 38 \cdot 8 - \pi\left[25(6 - \sqrt 2) + \tfrac{1}{3}\left((7 + \sqrt 2)^3 - 125\right)\right]'

[area]
value = 4150.584877719394
exact = "2(38·38 + 2·38·8) − 25π − π(7 + √2)² + 10π(6 − √2) + π(12 + √2)(2 + 2√2)"
tex = '2(38\cdot 38 + 2\cdot 38\cdot 8) - 25\pi - \pi(7 + \sqrt 2)^2 + 10\pi(6 - \sqrt 2) + \pi(12 + \sqrt 2)(2 + 2\sqrt 2)'
+++

The plate of `offset/countersunk-plate-grown`, from (−20, −20, 0) to (20, 20, 10), with a hole on
the z axis: a bore of diameter 8 from the bottom up to z = 6, then a 90° countersink widening to
diameter 16 at the top. Shrink it by 1: the solid of every point at least 1 inside it.

A point is at least 1 inside the plate with its hole when it is at least 1 inside the plate and at
least 1 from the hole: the shrunk box from (−19, −19, 1) to (19, 19, 9) less the hole grown by 1.
The hole's edge where its bore meets its countersink is convex to the hole, so the grown hole
rounds it, but that round lies inside the moved bore and countersink, which meet in a sharp edge at
z = 7 − √2: the bore grows to radius 5 and the countersink's cone moves √2 outward along the level.
The shrunk plate's hole is a bore of radius 5 from z = 1 to z = 7 − √2 and a cone from there to the
shrunk top, where its radius is 7 + √2.

**As a set:**

$$\bigl([-20,20]^2\times[0,10] \setminus H\bigr) \ominus B_{1},\quad H = \{\,\rho < \max(4,\ z - 2)\,\}$$
