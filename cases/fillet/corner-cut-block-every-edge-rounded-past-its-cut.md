+++
title = "A block with a corner cut off aslant, every edge rounded past its cut"
tags = ["fillet", "corner", "sphere", "planar", "oblique", "vanishing-face"]

[volume]
value = 2281.3922222550627
exact = "V′ + S′r + M′r² + 4πr³/3 (Steiner) over K′, the block shrunk by r: the box 12 × 6 × 2 less its corner tetrahedron of legs 6s, 4s and 2s, s = 0; V′ = abc − 8s³, S′ = 2(ab + bc + ca) − 8s², M′ = π(a + b + c) − 3πs + s(√5·acos(2/7) + √10·acos(3/7) + √13·acos(6/7)), r = 4: the box rounded by 4"
tex = 'V^{\prime} + S^{\prime}r + M^{\prime}r^2 + \tfrac{4}{3}\pi r^3,\quad V^{\prime} = abc - 8s^3,\ S^{\prime} = 2(ab + bc + ca) - 8s^2,\ M^{\prime} = \pi(a + b + c) - 3\pi s + s\left(\sqrt5\arccos\tfrac27 + \sqrt{10}\arccos\tfrac37 + \sqrt{13}\arccos\tfrac67\right),\ a = 12,\ b = 6,\ c = 2,\ s = 0,\ r = 4'

[area]
value = 919.7167544041137
exact = "S′ + 2M′r + 4πr², S′ and M′ as for the volume"
tex = 'S^{\prime} + 2M^{\prime}r + 4\pi r^2'
+++

The box from the origin to (20, 14, 10), its corner at the origin cut off by the plane through
(6, 0, 0), (0, 4, 0) and (0, 0, 2), x/6 + y/4 + z/2 = 1, its unit normal (2, 3, 6)/7: a slanted
triangular face in place of the corner, meeting the three box faces at angles arccos(2/7),
arccos(3/7) and arccos(6/7) between normals, none of them square. Round all fifteen of its edges,
the box's twelve and the triangle's three, to radius 4.

Rounding every edge of a convex solid gives the union of every ball of radius 4 inside it: the
solid shrunk by 4, K′, grown by 4 (Steiner's formula over K′). Each round is a cylinder about an
edge of K′ and each corner a patch of sphere about a corner of K′. Shrunk by r the slanted plane,
measured from the shrunk box's corner, cuts the triangle at s = 1 − r/3 times its size.

At r = 4, s would be −1/3: the slanted plane moved 4 inward misses the shrunk box altogether, and
the ball of radius 4 that closes the corner stands 32/7 − 4 = 4/7 clear of the cut. The rounds
swallow the slanted face and its three edges whole: the solid is the box from the origin to
(20, 14, 10) with every edge rounded to 4, the same as if it had never been cut.

**As a set:**

$$\bigl(K \ominus B_{4}\bigr) \oplus B_{4},\quad K = [0,20]\times[0,14]\times[0,10] \cap \{\,x/6 + y/4 + z/2 \ge 1\,\}$$
