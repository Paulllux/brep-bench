+++
title = "A block with a corner cut off aslant, every edge rounded"
tags = ["fillet", "corner", "sphere", "planar", "oblique"]

[volume]
value = 2714.364633511656
exact = "V′ + S′r + M′r² + 4πr³/3 (Steiner) over K′, the block shrunk by r: the box 17 × 11 × 7 less its corner tetrahedron of legs 6s, 4s and 2s, s = 1/2; V′ = abc − 8s³, S′ = 2(ab + bc + ca) − 8s², M′ = π(a + b + c) − 3πs + s(√5·acos(2/7) + √10·acos(3/7) + √13·acos(6/7)), r = 3/2"
tex = 'V^{\prime} + S^{\prime}r + M^{\prime}r^2 + \tfrac{4}{3}\pi r^3,\quad V^{\prime} = abc - 8s^3,\ S^{\prime} = 2(ab + bc + ca) - 8s^2,\ M^{\prime} = \pi(a + b + c) - 3\pi s + s\left(\sqrt5\arccos\tfrac27 + \sqrt{10}\arccos\tfrac37 + \sqrt{13}\arccos\tfrac67\right),\ a = 17,\ b = 11,\ c = 7,\ s = \tfrac12,\ r = \tfrac32'

[area]
value = 1120.5776226429768
exact = "S′ + 2M′r + 4πr², S′ and M′ as for the volume"
tex = 'S^{\prime} + 2M^{\prime}r + 4\pi r^2'
+++

The box from the origin to (20, 14, 10), its corner at the origin cut off by the plane through
(6, 0, 0), (0, 4, 0) and (0, 0, 2), x/6 + y/4 + z/2 = 1, its unit normal (2, 3, 6)/7: a slanted
triangular face in place of the corner, meeting the three box faces at angles arccos(2/7),
arccos(3/7) and arccos(6/7) between normals, none of them square. Round all fifteen of its edges,
the box's twelve and the triangle's three, to radius 3/2.

Rounding every edge of a convex solid gives the union of every ball of radius 3/2 inside it: the
solid shrunk by 3/2, K′, grown by 3/2 (Steiner's formula over K′). Each round is a cylinder about an
edge of K′ and each corner a patch of sphere about a corner of K′. Shrunk by r the slanted plane,
measured from the shrunk box's corner, cuts the triangle at s = 1 − r/3 times its size.

At r = 3/2, s = 1/2: the slanted face survives as a smaller triangle, and each of its three corners
is closed by a ball touching it and two of the box's faces at angles none of them square, while
the round along each of its edges is a cylinder whose cross-section is an arc of other than a
quarter turn.

**As a set:**

$$\bigl(K \ominus B_{3/2}\bigr) \oplus B_{3/2},\quad K = [0,20]\times[0,14]\times[0,10] \cap \{\,x/6 + y/4 + z/2 \ge 1\,\}$$
