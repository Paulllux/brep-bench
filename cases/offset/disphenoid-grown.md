+++
title = "A disphenoid grown"
tags = ["offset", "grow", "planar", "corner", "oblique", "parameterized"]
origin = "offset/tetrahedron-grown, stated over its four numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case")
[params]
half_length = {value = 3, range = [0, 100], closed = "high", draw = {log = [2, 20]}}
half_width = {value = 3, range = [0, 100], closed = "high", draw = {log = [2, 20]}}
half_height = {value = 3, range = [0, 100], closed = "high", draw = {log = [2, 20]}}
growth = {value = 1, range = [0, 100], closed = "high", draw = {log = ["min(half_length, half_width, half_height)/8", "2*max(half_length, half_width, half_height)"]}}

# where the two faces at each of the edges that cross the x axis stand square to each other: the
# round over each of those two edges a quarter of a cylinder, between less than a quarter (the
# tetrahedron flatter along x) and more; from a tetrahedron whose other two half sides differ, its
# half width made 4/3 as much and its half height 5/3 (the public one's, 4 and 5)
[boundaries]
square = {zero = "b*c - a*ex", along = "half_length", from = {half_width = "half_width*4/3", half_height = "half_height*5/3"}}

[let]
a = "half_length"
b = "half_width"
c = "half_height"
ex = "sqrt(b**2 + c**2)"
ey = "sqrt(c**2 + a**2)"
ez = "sqrt(a**2 + b**2)"
tx = "2*atan2(a*ex, b*c)"
ty = "2*atan2(b*ey, c*a)"
tz = "2*atan2(c*ez, a*b)"
V0 = "8*a*b*c/3"
S = "8*sqrt((a*b)**2 + (b*c)**2 + (c*a)**2)"
M = "2*(ex*tx + ey*ty + ez*tz)"

[volume]
value = 249.53323018738044
formula = "V0 + S*growth + M*growth**2 + 4*pi*growth**3/3"
exact = "V₀ + Sg + Mg² + 4πg³/3, V₀ = 8abc/3, S = 8√(a²b² + b²c² + c²a²), M = 2(e₁θ₁ + e₂θ₂ + e₃θ₃), e₁ = √(b² + c²), e₂ = √(c² + a²), e₃ = √(a² + b²), θ₁ = 2·atan(ae₁/(bc)), θ₂ = 2·atan(be₂/(ca)), θ₃ = 2·atan(ce₃/(ab))"
tex = 'V_0 + Sg + Mg^2 + \tfrac{4}{3}\pi g^3,\quad V_0 = \tfrac{8}{3}abc,\ S = 8\sqrt{a^2b^2 + b^2c^2 + c^2a^2},\ M = 2\left(e_1\theta_1 + e_2\theta_2 + e_3\theta_3\right),\quad e_1 = \sqrt{b^2 + c^2},\ \theta_1 = 2\arctan\tfrac{a e_1}{bc},\quad e_2 = \sqrt{c^2 + a^2},\ \theta_2 = 2\arctan\tfrac{b e_2}{ca},\quad e_3 = \sqrt{a^2 + b^2},\ \theta_3 = 2\arctan\tfrac{c e_3}{ab}'

[area]
value = 234.54759243458807
formula = "S + 2*M*growth + 4*pi*growth**2"
exact = "S + 2Mg + 4πg², with S and M as for the volume"
tex = 'S + 2Mg + 4\pi g^2'
+++

A disphenoid: the tetrahedron with corners (`half_length`, `half_width`, `half_height`),
(`half_length`, −`half_width`, −`half_height`), (−`half_length`, `half_width`, −`half_height`)
and (−`half_length`, −`half_width`, `half_height`), four corners of the box from
(−`half_length`, −`half_width`, −`half_height`) to (`half_length`, `half_width`, `half_height`),
no two of them joined by an edge of the box. Grow it by `growth`: the solid of every point within
`growth` of the tetrahedron.

The public instance is `offset/tetrahedron-grown`: the regular tetrahedron in the cube of half
side 3, grown by 1. Its numbers are graded as that case is; the case is graded at other numbers
too (SPEC.md, "A parameterized case"), and its implementations read them from
`BREP_BENCH_PARAMS`.

Each of the tetrahedron's six edges is a diagonal of a face of the box, so its edges come in three
opposite pairs, each pair crossing one axis: the two that cross the x axis are 2√(b² + c²) long,
and likewise the others. Its four faces are congruent triangles, each of area
2√(a²b² + b²c² + c²a²), and their outward normals are (±1/a, ±1/b, ±1/c), with one or three minus
signs, made unit. The two faces at an edge that crosses the x axis have normals that differ in
their y and z parts alone, so the angle θ₁ between those normals has tan(θ₁/2) = a√(b² + c²)/(bc),
and likewise at the others. Where a√(b² + c²) = bc those two faces stand square to each other;
flatter along x they meet at more than a right angle, and otherwise at less. Where the three half
sides differ, the three pairs of edges differ in length and in the angle between their faces, and
the tetrahedron has no plane of symmetry, only the half turns about the three axes.

The tetrahedron is convex, so it grows as any convex polyhedron does (Steiner's formula): each
face moves `growth` outward, each edge becomes a piece of a cylinder of radius `growth` about it,
turning through the angle between its two faces' normals, and each corner becomes a piece of a
ball of radius `growth` about it, bounded by three arcs; the four pieces together make the whole
ball. That holds at any numbers, however flat or slender the tetrahedron and however far it is
grown.

**As a set:**

$$\operatorname{conv}\bigl\{(a,b,c),\ (a,-b,-c),\ (-a,b,-c),\ (-a,-b,c)\bigr\} \oplus B_{g}$$

with a, b, c and g the `half_length`, `half_width`, `half_height` and `growth`.
