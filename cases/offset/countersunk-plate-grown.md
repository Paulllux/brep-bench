+++
title = "A plate with a countersunk hole, grown by 1"
tags = ["offset", "grow", "cone", "torus", "cylinder", "analytic"]

[volume]
value = 20442.665452728663
exact = "V₀ + S₀d + 90πd² + 4πd³/3 − π∫ρ(z)² dz from z = −d to 10 + d (Pappus), V₀ = 16000, S₀ = 4800, d = 1, ρ(z) the grown hole's radius: 4 − √(d² − z²) below z = 0, 4 − d to z = 6, 4 − √(d² − (z − 6)²) to z = 6 + d/√2, z − 2 − d√2 to z = 10 + d/√2, 8 − √(d² − (z − 10)²) to z = 10 + d"
tex = 'V_0 + S_0 d + 90\pi d^2 + \tfrac{4}{3}\pi d^3 - \pi\int_{-d}^{10 + d}\rho(z)^2\,dz,\quad V_0 = 16000,\ S_0 = 4800,\ d = 1'

[area]
value = 5514.078284701989
exact = "S₀ + 180πd + 4πd² − 16π − 64π + 2π∫ρ ds over the grown hole's wall (Pappus): the bottom round about (4, 0) gives d(2π − d), the bore 3 · 6, the round about (4, 6) d(π − d/√2), the countersink 4√2(6 − d/√2), the top round about (8, 10) d(2π − d(1 − 1/√2))"
tex = 'S_0 + 180\pi d + 4\pi d^2 - 80\pi + 2\pi\left[d(2\pi - d) + 18 + d\left(\pi - \tfrac{d}{\sqrt 2}\right) + 4\sqrt 2\left(6 - \tfrac{d}{\sqrt 2}\right) + d\left(2\pi - d\left(1 - \tfrac{1}{\sqrt 2}\right)\right)\right]'
+++

The plate from (−20, −20, 0) to (20, 20, 10) with a countersunk hole on the z axis: a bore of
diameter 8 from the bottom up to z = 6, then a 90° countersink, a cone widening from diameter 8 at
z = 6 to diameter 16 at the top. Grow it by 1: the solid of every point within 1 of it.

The plate grows to the box rounded by 1 (Steiner's formula). Near the hole the solid is turned
about the z axis, and every edge of the hole is convex: the bottom rim, square; the edge where the
bore meets the countersink, 135° through the plate; and the top rim, 135°. So in each half plane
through the axis the grown hole's wall is the hole's outline moved 1 into the hole: the bore's
wall to radius 3, the countersink to the cone 1 inside it, and about each of the three edges a
quarter or an eighth of a circle of radius 1, which turns to a torus. Its volume and its wall are
taken from the rounded box by Pappus's theorems, and the grown top and bottom lose the disks of
radius 8 and 4 the hole leaves open.

**As a set:**

$$\bigl([-20,20]^2\times[0,10] \setminus H\bigr) \oplus B_{1},\quad H = \{\,\rho < \max(4,\ z - 2)\,\}$$
