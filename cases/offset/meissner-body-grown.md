+++
title = "A Meissner body grown by 1"
tags = ["offset", "grow", "analytic", "sphere", "torus", "tangent", "corner", "constant-width"]

[volume]
value = 780.2922086739981
exact = "V + Sd + 2πwd² + 4πd³/3, V = (2/3 − (√3/4)·acos(1/3))·πw³, S = (2 − (√3/2)·acos(1/3))·πw², w = 10, d = 1"
tex = 'V + Sd + 2\pi w d^2 + \tfrac{4}{3}\pi d^3,\quad V = \Bigl(\tfrac23 - \tfrac{\sqrt3}{4}\arccos\tfrac13\Bigr)\pi w^3,\ S = \Bigl(2 - \tfrac{\sqrt3}{2}\arccos\tfrac13\Bigr)\pi w^2,\ w = 10,\ d = 1'

[area]
value = 431.6415961902865
exact = "S + 4πwd + 4πd²"
tex = 'S + 4\pi w d + 4\pi d^2'
+++

The Meissner body of `boolean/meissner-body-round-a-corner` (the Reuleaux tetrahedron of side 10
with the three edges at the corner (0, 0, 0) rounded by lemons) grown by 1: the solid of every
point within 1 of it.

Each of its four spherical faces moves 1 outward onto the sphere of radius 11 about the same
centre. Each of its three lemon faces, parts of spindle tori whose tube circles have radius 10,
moves onto the spindle torus about the same axis whose tube circles have radius 11. Each moved
lemon still meets the two moved spheres beside it tangentially, along arcs. Each of the three edges
left sharp (BC, CD and DB) becomes a piece of a torus, the tube of radius 1 about the arc, turning
through 60°. The corners where faces meet at an angle become pieces of balls of radius 1. The grown
body is convex, smooth, and of constant width 12.

The measures follow from Steiner's formula for a convex body grown by d,
V(d) = V + Sd + Md² + 4πd³/3 and S(d) = S + 2Md + 4πd². For a body of constant width w, the
integrated mean curvature M is 2πw, because its mean width is w.

**As a set:** with M the Meissner body of `boolean/meissner-body-round-a-corner`,

$$M \oplus B_1$$
