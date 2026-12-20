+++
title = "A block with a corner cut off aslant, every edge rounded until the cut closes to a point"
tags = ["fillet", "corner", "sphere", "planar", "oblique", "vanishing-face", "singular"]

[volume]
value = 2496.230016469244
exact = "V′ + S′r + M′r² + 4πr³/3 (Steiner) over K′, the block shrunk by r: the box 14 × 8 × 4 less its corner tetrahedron of legs 6s, 4s and 2s, s = 0; V′ = abc − 8s³, S′ = 2(ab + bc + ca) − 8s², M′ = π(a + b + c) − 3πs + s(√5·acos(2/7) + √10·acos(3/7) + √13·acos(6/7)), r = 3: the box rounded by 3"
tex = 'V^{\prime} + S^{\prime}r + M^{\prime}r^2 + \tfrac{4}{3}\pi r^3,\quad V^{\prime} = abc - 8s^3,\ S^{\prime} = 2(ab + bc + ca) - 8s^2,\ M^{\prime} = \pi(a + b + c) - 3\pi s + s\left(\sqrt5\arccos\tfrac27 + \sqrt{10}\arccos\tfrac37 + \sqrt{13}\arccos\tfrac67\right),\ a = 14,\ b = 8,\ c = 4,\ s = 0,\ r = 3'

[area]
value = 1003.1857894892403
exact = "S′ + 2M′r + 4πr², S′ and M′ as for the volume"
tex = 'S^{\prime} + 2M^{\prime}r + 4\pi r^2'
+++

The box from the origin to (20, 14, 10), its corner at the origin cut off by the plane through
(6, 0, 0), (0, 4, 0) and (0, 0, 2), x/6 + y/4 + z/2 = 1, its unit normal (2, 3, 6)/7: a slanted
triangular face in place of the corner, meeting the three box faces at angles arccos(2/7),
arccos(3/7) and arccos(6/7) between normals, none of them square. Round all fifteen of its edges,
the box's twelve and the triangle's three, to radius 3.

Rounding every edge of a convex solid gives the union of every ball of radius 3 inside it: the
solid shrunk by 3, K′, grown by 3 (Steiner's formula over K′). Each round is a cylinder about an
edge of K′ and each corner a patch of sphere about a corner of K′. Shrunk by r the slanted plane,
measured from the shrunk box's corner, cuts the triangle at s = 1 − r/3 times its size.

At r = 3, s = 0: the shrunk block K′ is the plain box, its corner on the moved slanted plane. The
ball of radius 3 that closes that corner touches the three box faces and, at one point, the slanted
face: the triangle has shrunk to a single point of tangency, and every other point of it is cut
away by the rounds. The solid is the box rounded by 3 everywhere, whose sphere at that corner just
touches the plane of the cut.

**As a set:**

$$\bigl(K \ominus B_{3}\bigr) \oplus B_{3},\quad K = [0,20]\times[0,14]\times[0,10] \cap \{\,x/6 + y/4 + z/2 \ge 1\,\}$$
