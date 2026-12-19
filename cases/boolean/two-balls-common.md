+++
title = "Two balls, their common part"
tags = ["boolean", "common", "analytic", "off-axis", "parameterized"]
origin = "boolean/unequal-lens-aslant, stated over its five numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The second ball's center stays less than the two radii from the first's, so the balls overlap.
[params]
radius = {value = 5.511, range = [0, 100], closed = "high", draw = {log = [1, 40]}}
other = {value = 3.317, range = [0, 100], closed = "high", draw = {log = ["radius/3", "min(radius*3, 100)"]}}
x = {value = 4.231, range = ["-(radius + other)", "radius + other"]}
y = {value = 3.467, range = ["-sqrt((radius + other)**2 - x**2)", "sqrt((radius + other)**2 - x**2)"]}
z = {value = 2.653, range = ["-sqrt((radius + other)**2 - x**2 - y**2)", "sqrt((radius + other)**2 - x**2 - y**2)"]}

# where the smaller ball's sphere touches the larger's from inside: nearer, the smaller ball is
# wholly inside the larger and the spheres do not meet; farther, they meet in a circle
[boundaries]
inside = {zero = "d - abs(radius - other)", along = "z", from = {x = "0.3*(radius - other)", y = "0.4*(radius - other)"}}

# t is the distance from the origin to the plane of the circle the spheres meet in, along the
# line of centers; its divisor is kept off zero for balls about one center, where the heights
# kept between nothing and a diameter are the same whatever t's size
[let]
d = "hypot(x, y, z)"
t = "(d**2 + radius**2 - other**2)/(2*max(d, 1e-12))"
h1 = "min(max(radius - t, 0), 2*radius)"
h2 = "min(max(other - (d - t), 0), 2*other)"

[volume]
value = 42.245011348187795
formula = "pi*h1**2*(3*radius - h1)/3 + pi*h2**2*(3*other - h2)/3"
exact = "πh₁²(3r₁ − h₁)/3 + πh₂²(3r₂ − h₂)/3, h₁ = clamp(r₁ − t, 0, 2r₁), h₂ = clamp(r₂ − (d − t), 0, 2r₂), t = (d² + r₁² − r₂²)/2d, d² = x² + y² + z²"
tex = '\tfrac{\pi}{3}h_1^2(3r_1 - h_1) + \tfrac{\pi}{3}h_2^2(3r_2 - h_2),\quad h_1 = \min(\max(r_1 - t, 0), 2r_1),\ h_2 = \min(\max(r_2 - (d - t), 0), 2r_2),\ t = \frac{d^2 + r_1^2 - r_2^2}{2d},\ d^2 = x^2 + y^2 + z^2'

[area]
value = 69.39098850747226
formula = "2*pi*radius*h1 + 2*pi*other*h2"
exact = "2πr₁h₁ + 2πr₂h₂"
tex = '2\pi r_1 h_1 + 2\pi r_2 h_2'
+++

Two balls: one of radius `radius` centered on the origin, and one of radius `other` centered at
(`x`, `y`, `z`), less than `radius` + `other` from it, so that they overlap. Make the solid common
to both.

The public instance is `boolean/unequal-lens-aslant`: a ball of radius 5.511 and one of radius
3.317 at (4.231, 3.467, 2.653), about 6.08 from it, neither holding the other. Its numbers are
graded as that case is; the case is graded at other numbers too (SPEC.md, "A parameterized
case"), and its implementations read them from `BREP_BENCH_PARAMS`.

Let d be the distance between the centers. Where d is more than the difference of the radii, the
two spheres meet in a circle, in the plane square to the line of centers at
t = (d² + `radius`² − `other`²)/2d from the origin along it, and the common part is a lens of
two faces: the cap of the first ball beyond that plane, `radius` − t high, and the cap of the
second ball on the near side of it, `other` − (d − t) high. Either cap may be more than half its
ball, where the plane lies beyond a center. Where d is the difference of the radii or less, the
smaller ball is inside the larger, the spheres touching at one point or not at all, and the common
part is the smaller ball whole: there the cap of the smaller ball is its whole sphere, as high as
its diameter, and the larger ball's has no height, which is what the two heights are when kept
between nothing and a diameter. The volume and the area are the two caps', and they change
continuously as the smaller ball passes through the larger's sphere.

**As a set:**

$$B_{r_1}(0,0,0) \cap B_{r_2}(x,\ y,\ z)$$

with r₁ and r₂ the `radius` and `other`.
