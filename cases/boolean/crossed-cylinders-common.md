+++
title = "Two cylinders crossed at an angle, their common part"
tags = ["boolean", "common", "analytic", "ssi", "parameterized"]
origin = "boolean/steinmetz-common, stated over its three numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The angle is in degrees. The length's low end is where a cylinder's end would reach the common
# part.
[params]
radius = {value = 5, range = [0, 100], closed = "high", draw = {log = [1, 40]}}
angle = {value = 90, range = [20, 160]}
length = {value = 30, range = ["2*radius*max(tand(angle/2), 1/tand(angle/2))", "2*radius*max(tand(angle/2), 1/tand(angle/2)) + 20*radius"]}

# where the cylinders cross at right angles: the two ellipses their surfaces meet in lie in planes
# square to each other, and are equal
[boundaries]
right = {zero = "angle - 90", along = "angle"}

[let]
s = "sind(angle)"

[volume]
value = 666.6666666666666
formula = "16*radius**3/(3*s)"
exact = "16r³/(3 sin α)"
tex = '\frac{16r^3}{3\sin\alpha}'

[area]
value = 400
formula = "16*radius**2/s"
exact = "16r²/sin α"
tex = '\frac{16r^2}{\sin\alpha}'
+++

Two cylinders of radius `radius` and length `length`, whose axes cross at the origin, the middle
of each, at `angle` degrees. The first lies along the x axis, from x = −`length`/2 to `length`/2;
the second along the direction in the xy plane that is `angle` degrees from +x toward +y,
(cos `angle`, sin `angle`, 0), from `length`/2 behind the origin to `length`/2 ahead of it. Make
the solid common to both. Their surfaces meet in two ellipses, which cross each other at two
points, (0, 0, ±`radius`).

The public instance is `boolean/steinmetz-common`: radius 5, the axes at right angles (`angle`
90, the second cylinder along y), each cylinder 30 long. Its numbers are graded as that case is;
the case is graded at other numbers too (SPEC.md, "A parameterized case"), and its implementations
read them from `BREP_BENCH_PARAMS`.

The plane at height z cuts each cylinder in a strip 2√(`radius`² − z²) wide about its axis, and
the two strips, crossing at `angle`, share a rhombus of that width both ways, its area the
width squared over sin `angle`. The volume is those areas summed over z. On each cylinder, the
straight line of its surface at height z is inside the other cylinder for the length of that
rhombus's side, the width over sin `angle`, and the area is those lengths summed round both
cylinders. The rhombus is largest at z = 0, where its corners are `radius`/sin(`angle`/2) and
`radius`/cos(`angle`/2) from the origin, along the two lines that bisect the axes; they reach
`radius` · cot(`angle`/2) and `radius` · tan(`angle`/2) along each axis. The range of `length`
keeps half of it more than both, so neither cylinder's ends take part, and the solid has four
faces at any numbers: two pieces of each cylinder, each bounded by half of each ellipse.

**As a set:**

$$\{\,y^2 + z^2 \le r^2,\ |x| \le \tfrac{l}{2}\,\} \cap \{\,(y\cos\alpha - x\sin\alpha)^2 + z^2 \le r^2,\ |x\cos\alpha + y\sin\alpha| \le \tfrac{l}{2}\,\}$$

with r, α and l the `radius`, `angle` and `length`.
