+++
title = "A box with its four sides drafted about a level"
tags = ["draft", "planar", "analytic", "parameterized"]
origin = "draft/box-four-sides, stated over its five numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The slope is in degrees, 90 less the draft angle (the public draft of 5° is a slope of 85): it
# stays above 45 and the slope at which the top would close to a ridge, and below 135 and the
# slope at which the floor would.
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 12, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
neutral = {value = 0, range = [0, "height"], closed = "both", keep = 0.25}
slope = {value = 85, range = ["max(45, degrees(atan2(2*(height - neutral), min(length, width))))", "180 - max(45, degrees(atan2(2*neutral, min(length, width))))"]}

# where the sides stand upright, between leaning inward as they rise and leaning outward: no
# draft at all, the box itself, and either side of it a draft of next to nothing
[boundaries]
upright = {zero = "slope - 90", along = "slope"}

[let]
t = "cosd(slope)/sind(slope)"
u = "height - neutral"

[volume]
value = 2130.2419650444463
formula = "length*width*height - (length + width)*t*(u**2 - neutral**2) + 4*t**2*(u**3 + neutral**3)/3"
exact = "abH − (a + b)t(u² − n²) + 4t²(u³ + n³)/3, t = cot σ, u = H − n"
tex = 'abH - (a + b)\,t\left(u^2 - n^2\right) + \tfrac{4}{3}t^2\left(u^3 + n^3\right),\quad t = \cot\sigma,\ u = H - n'

[area]
value = 1034.384515466381
formula = "(length + 2*neutral*t)*(width + 2*neutral*t) + (length - 2*u*t)*(width - 2*u*t) + (2*(length + width)*height - 4*t*height*(height - 2*neutral))/sind(slope)"
exact = "(a + 2nt)(b + 2nt) + (a − 2ut)(b − 2ut) + (2(a + b)H − 4tH(H − 2n))/sin σ, with t and u as for the volume"
tex = '(a + 2nt)(b + 2nt) + (a - 2ut)(b - 2ut) + \frac{2(a + b)H - 4tH(H - 2n)}{\sin\sigma}'
+++

The box from the origin to (`length`, `width`, `height`). Draft its four sides, with the pull
direction +z and the neutral plane z = `neutral`, a level between the floor and the top or at
either: each side turns about the line where it meets that plane until it makes `slope` degrees
with the floor, measured inside the solid. So the draft angle, the side's lean from the z
direction, is 90 − `slope` degrees: at a slope of 85 the sides lean 5° inward as they rise; at 90
they stand upright, nothing is drafted, and the solid is the box; and past 90 they lean outward
as they rise, a negative draft. Above the neutral plane a side leaning inward moves in, and below
it out; one leaning outward, the reverse. The floor and the top are not drafted: each is trimmed
or grown to meet the drafted sides, and the sides meet one another along new edges, where their
planes cross.

The public instance is `draft/box-four-sides`: the box from the origin to (20, 12, 10), its sides
drafted 5° inward (`slope` 85) about its floor's plane (`neutral` 0). Its numbers are graded as
that case is; the case is graded at other numbers too (SPEC.md, "A parameterized case"), and its
implementations read them from `BREP_BENCH_PARAMS`.

The result is a frustum of a rectangular pyramid, with six faces at any numbers. Its section at
height z is the box's own rectangle, from (0, 0) to (`length`, `width`), inset
(z − `neutral`) · cot `slope` on every side (outset where that is negative): the box's own at the
neutral plane, and a rectangle at every height, since the range of `slope` keeps the inset at the
top (leaning inward) and at the floor (leaning outward) less than half the box's shorter side.
The volume is the section's area summed over the height, and the area is the floor's rectangle,
the top's, and four trapezoids, each 1/sin `slope` times its shadow on its own side of the box.

**As a set:**

$$\{\,s \le x \le a - s,\ s \le y \le b - s,\ 0 \le z \le H\,\}, \quad s = (z - n)\cot\sigma$$

with a, b, H, n and σ the `length`, `width`, `height`, `neutral` and `slope`.
