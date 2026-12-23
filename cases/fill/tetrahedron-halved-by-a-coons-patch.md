+++
title = "A tetrahedron halved by the Coons patch of four of its edges"
tags = ["fill", "coons", "ruled", "saddle", "tangent-edge", "analytic"]

[volume]
value = 1333.3333333333333
exact = "half the tetrahedron's 20³/3: ∫∫ (xy/10 − (|x + y| − 10)) dx dy over [−10, 10]² = 4000/3"
tex = '\int_{-10}^{10}\!\!\int_{-10}^{10}\left(\tfrac{xy}{10} - |x + y| + 10\right)dx\,dy = \tfrac{1}{2}\cdot\tfrac{20^3}{3} = \tfrac{4000}{3}'

[area]
value = 1205.1360331369124
exact = "2·(√3/4)(20√2)² + 400·I = 400√3 + 400·I, I = ∫∫ √(1 + u² + v²) du dv over [0, 1]² = √3/3 + (2/3)ln(2 + √3) − π/18: two of the tetrahedron's faces and the patch"
tex = '400\sqrt3 + 400 I,\quad I = \int_0^1\!\!\int_0^1\sqrt{1 + u^2 + v^2}\,du\,dv = \tfrac{\sqrt3}{3} + \tfrac{2}{3}\ln\left(2 + \sqrt3\right) - \tfrac{\pi}{18}'
+++

The regular tetrahedron with corners A (10, 10, 10), B (10, −10, −10), C (−10, 10, −10) and D (−10,
−10, 10), cut in half by a curved surface through four of its six edges.

The four edges are A to B, B to D, D to C and C back to A, a closed loop of straight lines that lies
in no plane. Fill the loop with a surface: the bilinearly blended Coons patch of the four edges, the
sum of the blends between opposite edges less the blend of the four corners, every blend linear, its
blending functions 1 − t and t. With straight edges it is the hyperbolic paraboloid z = xy/10 over
the square from (−10, −10) to (10, 10), which is also the ruled surface between the edges AB and CD,
A joined to C and B to D, so it may be built as either. A fill by another rule may make a different
surface: the one of least area halves the tetrahedron too, but its area is smaller.

The solid is the half below the patch. It has three faces: the patch and the tetrahedron's two flat
faces that share the edge BC, its bottom edge, the triangles ABC and BCD. The half above, which
holds the edge AD, is not part of it.

The patch is tangent to the plane of ABC at A and to the plane of BCD at D: the solid thins to
nothing toward those two corners, and is thickest over the middle of BC, 10 from (0, 0, −10) up to
the patch at the origin.

**As a set:**

$$\{\,|x + y| - 10 \le z \le \tfrac{xy}{10},\ |x| \le 10,\ |y| \le 10\,\}$$
