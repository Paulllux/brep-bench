+++
title = "A box slid any way"
tags = ["swept", "solid-sweep", "slide", "polyhedron", "zonotope", "parameterized"]
origin = "swept/box-slid-aslant, stated over its six numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# Angles are in degrees; the public slide is (8, 5, 3): √98 long, leaning acos(3/√98) from +z,
# turned atan(5/8) from +x.
[params]
length = {value = 10, range = [0, 200], closed = "high", draw = {log = [2, 60]}}
width = {value = 6, range = [0, 200], closed = "high", draw = {log = [2, 60]}}
height = {value = 4, range = [0, 200], closed = "high", draw = {log = [2, 60]}}
distance = {value = 9.899494936611665, range = [0, 200], closed = "high", draw = {log = [1, 80]}}
lean = {value = 72.35936908636698, range = [0, 180], closed = "both"}
turn = {value = 32.005383208083494, range = [0, 360], closed = "low"}

# where the slide lies in the plane of two of the box's faces, and they slide within themselves:
# level (no z), and square to x, to y and to x again as it turns (no x, no y, no x)
[boundaries]
level = {zero = "lean - 90", along = "lean"}
quarter = {zero = "turn - 90", along = "turn"}
half = {zero = "turn - 180", along = "turn"}
three_quarters = {zero = "turn - 270", along = "turn"}

[let]
dx = "distance*sind(lean)*cosd(turn)"
dy = "distance*sind(lean)*sind(turn)"
dz = "distance*cosd(lean)"

[volume]
value = 812.0
formula = "length*width*height + abs(dx)*width*height + abs(dy)*height*length + abs(dz)*length*width"
exact = "abc + |dx|bc + |dy|ca + |dz|ab, d = s(sin θ cos φ, sin θ sin φ, cos θ)"
tex = 'abc + |d_x|\,bc + |d_y|\,ca + |d_z|\,ab,\quad d = s\,(\sin\theta\cos\varphi,\ \sin\theta\sin\varphi,\ \cos\theta)'

[area]
value = 542.6189318971692
formula = "2*(length*width + width*height + height*length) + 2*(length*hypot(dy, dz) + width*hypot(dz, dx) + height*hypot(dx, dy))"
exact = "2(ab + bc + ca) + 2(a√(dy² + dz²) + b√(dz² + dx²) + c√(dx² + dy²))"
tex = '2(ab + bc + ca) + 2\left(a\sqrt{d_y^2 + d_z^2} + b\sqrt{d_z^2 + d_x^2} + c\sqrt{d_x^2 + d_y^2}\right)'
+++

The solid a box fills as it slides along a straight line without turning. The box starts as the box
from (0, 0, 0) to (`length`, `width`, `height`) and slides `distance` along the direction that
leans `lean` degrees from +z toward the direction in the xy plane that is `turn` degrees from +x
toward +y: along the vector `distance` · (sin `lean` · cos `turn`, sin `lean` · sin `turn`,
cos `lean`). Make the solid of everything the box passes through.

The public instance is `swept/box-slid-aslant`: the box from (0, 0, 0) to (10, 6, 4) slid along
(8, 5, 3), which is √98 long, leans acos(3/√98) ≈ 72.36° from +z and is turned atan(5/8) ≈ 32.01°
from +x. Its numbers are graded as that case is; the case is graded at other numbers too (SPEC.md,
"A parameterized case"), and its implementations read them from `BREP_BENCH_PARAMS`.

The solid is convex at any numbers: the box's faces in three parallel pairs, and a pair of
parallelograms for each direction of the box's edges that the slide is not along, each with an edge
of the box and the slide's vector as its sides. A slide with all three of its components is in
general position, toward any of the eight octants, and the solid has twelve faces. Where one
component is zero (`lean` 90, or `turn` 0, 90, 180 or 270) the slide lies in the plane of two of
the box's faces, which slide within themselves, each joined by two parallelograms in its plane: a
prism over a hexagon, with eight faces (`swept/box-slid-along-its-face`). Where two are zero
(`lean` 0 or 180, or `lean` 90 with `turn` a quarter turn) the box slides along its own edges,
and the solid is a longer box. The measures are the same formulas throughout: the volume the box's
with what each pair of faces sweeps, the area the box's with the six parallelograms'.

**As a set:**

$$\bigl([0,a]\times[0,b]\times[0,c]\bigr) \oplus \{\,t\,d : 0 \le t \le 1\,\}, \quad d = s\,(\sin\theta\cos\varphi,\ \sin\theta\sin\varphi,\ \cos\theta)$$

with a, b, c, s, θ and φ the `length`, `width`, `height`, `distance`, `lean` and `turn`.
