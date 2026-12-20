+++
title = "A Meissner body: the Reuleaux tetrahedron with the three edges of a face rounded"
tags = ["boolean", "common", "analytic", "sphere", "torus", "tangent", "curve-contact", "constant-width"]

[volume]
value = 419.86004596508013
exact = "(2/3 − (√3/4)·acos(1/3))·π·s³, s = 10"
tex = '\Bigl(\tfrac{2}{3} - \tfrac{\sqrt3}{4}\arccos\tfrac13\Bigr)\,\pi s^3,\quad s = 10'

[area]
value = 293.4115194323356
exact = "(2 − (√3/2)·acos(1/3))·π·s²"
tex = '\Bigl(2 - \tfrac{\sqrt3}{2}\arccos\tfrac13\Bigr)\,\pi s^2'
+++

A Meissner body, the solid of constant width 10 made from the Reuleaux tetrahedron of
`boolean/reuleaux-tetrahedron` by rounding three of its six edges: the three that bound one
face.

Start from the common part of four balls of radius s = 10 centred at the corners of a regular
tetrahedron of side 10:

- A = (0, 0, 0);
- B = (10, 0, 0);
- C = (5, 5√3, 0);
- D = (5, 5√3/3, 10√(2/3)).

Its edges are six circular arcs, one joining each pair of corners. Round the three that bound the
face across from D: the edges AB, BC and CA.

Each edge XY is rounded by a *lemon* about the line XY. Call the other two corners Z and W. The
lemon is the solid of revolution about the line XY of the plane region bounded by the segment
XY and by an arc of a circle of radius 10 through X and Y. The arc bulges away from its centre,
which lies on the far side of the line XY, 5√3 from the midpoint of XY. So the lemon is the inner
part of a spindle torus about XY whose tube circle has radius 10 and whose centre circle has radius
5√3. It is widest at its middle, 10 − 5√3 ≈ 1.34 from the axis. The centre circle is the circle
through Z and W about the line XY: the lemon is the set of points within 10 of every point of that
circle.

The edge's neighbourhood that is rounded is the wedge about the line XY opposite the edge ZW. It
is the set of points on the far side of the plane XYZ from W, and also on the far side of the plane
XYW from Z. Within that wedge, keep only what lies in the lemon; leave everything else as it was.
The lemon's surface meets the two spheres centred on Z and on W tangentially, along the two
meridian arcs on which the wedge's faces cut it. So the result has no edge there: each rounded edge
becomes a smooth spindle-shaped face. The three edges not rounded (AD, BD and CD), which meet at D, stay sharp.

This body and the one with the three edges at a corner rounded (`boolean/meissner-body-round-a-corner`)
are Meissner's two bodies of constant width. Their volume and area are the same, and are the least
known for a body of constant width 10. Constant width ties the two measures together:
V = wA/2 − πw³/3 (Blaschke), w = 10.

**As a set:** with RT the Reuleaux tetrahedron, and for each edge XY rounded, L_XY its lemon and
W_XY its wedge,

$$RT \cap \bigcap_{XY \in \{AB,\ BC,\ CA\}} \bigl(L_{XY} \cup \overline{W_{XY}}\bigr),\qquad
L_{XY} = \{\,p : \lVert p - q\rVert \le 10\ \text{for every } q \text{ on the circle through Z and W about } XY\,\}$$
