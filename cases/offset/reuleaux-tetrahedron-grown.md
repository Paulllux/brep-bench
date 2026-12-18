+++
title = "A Reuleaux tetrahedron grown by 1"
tags = ["offset", "grow", "analytic", "sphere", "torus", "corner"]

[volume]
value = 787.1391132734597
exact = "V + Sd + Md² + 4πd³/3, M = S/s + π·h·θ, V = s³(3√2 + 32π − 81θ)/12, S = s²(8π − 18θ), h = s√3/2, θ = acos(1/3), s = 10, d = 1"
tex = 'V + Sd + Md^2 + \tfrac{4}{3}\pi d^3,\quad M = \tfrac{S}{s} + \pi h\theta,\quad V = \tfrac{s^3(3\sqrt2 + 32\pi - 81\theta)}{12},\ S = s^2(8\pi - 18\theta),\ h = \tfrac{\sqrt3}{2}s,\ \theta = \arccos\tfrac13,\ s = 10,\ d = 1'

[area]
value = 436.6043788616119
exact = "S + 2Md + 4πd²"
tex = 'S + 2Md + 4\pi d^2'
+++

The Reuleaux tetrahedron of `boolean/reuleaux-tetrahedron` (the common part of four balls of
radius s = 10 centred at (0, 0, 0), (10, 0, 0), (5, 5√3, 0) and (5, 5√3/3, 10√(2/3))) grown by 1:
the solid of every point within 1 of it.

Each of its four spherical faces moves 1 outward, onto the sphere of radius 11 about the same
centre. Each of its six edges is an arc of a circle of radius h = 5√3 about the line through the
two centres not on it, and each becomes a piece of a torus about that line: the tube of radius 1
about the arc, turning through the angle between the two faces' normals there, 60° all along the
edge. Each corner becomes a piece of a ball of radius 1 about it. The grown solid is convex and
its surface is smooth: every face meets its neighbours tangentially.

The measures follow from Steiner's formula for a convex body grown by d,
V(d) = V + Sd + Md² + 4πd³/3 and S(d) = S + 2Md + 4πd², where M is the body's integrated mean
curvature. On the sphere faces the mean curvature is 1/s, so they give S/s. Each edge gives half its
length times the turn between its faces' normals: (1/2)·hθ·(π/3) for each of the six edges, where
θ = acos(1/3) is the angle the arc turns through.

**As a set:**

$$\Bigl(B_{10}(0,0,0) \cap B_{10}(10,0,0) \cap B_{10}\bigl(5,\,5\sqrt3,\,0\bigr) \cap
B_{10}\bigl(5,\,\tfrac{5\sqrt3}{3},\,10\sqrt{\tfrac23}\bigr)\Bigr) \oplus B_{1}$$
