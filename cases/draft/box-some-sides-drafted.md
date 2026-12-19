+++
title = "A box with some of its sides drafted about a level"
tags = ["draft", "planar", "analytic", "parameterized"]
origin = "draft/box-four-sides, stated over its six numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# `count` is a whole number: how many of the four sides are drafted, taken in the order front,
# right, back, left. The slope is in degrees, 90 less the draft angle (the public draft of 5° is a
# slope of 85): it stays above 45 and the slope at which the top would close to a ridge, and below
# 135 and the slope at which the floor would. The top is `length` across less (`height` −
# `neutral`) · cot `slope` for each drafted side that faces x, one from a count of 2 and two at 4,
# and `width` across less as much for each that faces y, one from a count of 1 and two from 3; the
# floor likewise, with −`neutral` for `height` − `neutral`.
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 12, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
count = {value = 4, range = [1, 4], closed = "both", whole = true}
neutral = {value = 0, range = [0, "height"], closed = "both", keep = 0.25}
slope = {value = 85, range = ["max(45, degrees(atan2((height - neutral)*max(((count >= 2) + (count >= 4))/length, ((count >= 1) + (count >= 3))/width), 1)))", "180 - max(45, degrees(atan2(neutral*max(((count >= 2) + (count >= 4))/length, ((count >= 1) + (count >= 3))/width), 1)))"]}

# where the drafted sides stand upright, between leaning inward as they rise and leaning outward:
# no draft at all, the box itself, and either side of it a draft of next to nothing
[boundaries]
upright = {zero = "slope - 90", along = "slope"}

# p and q how many of the drafted sides face x and y; a0 by b0 the floor, a1 by b1 the top
[let]
t = "cosd(slope)/sind(slope)"
u = "height - neutral"
p = "(count >= 2) + (count >= 4)"
q = "(count >= 1) + (count >= 3)"
a0 = "length + p*neutral*t"
a1 = "length - p*u*t"
b0 = "width + q*neutral*t"
b1 = "width - q*u*t"

[volume]
value = 2130.2419650444463
formula = "length*width*height - (p*width + q*length)*t*(u**2 - neutral**2)/2 + p*q*t**2*(u**3 + neutral**3)/3"
exact = "abH − (pb + qa)t(u² − n²)/2 + pqt²(u³ + n³)/3, t = cot σ, u = H − n, p = [k ≥ 2] + [k ≥ 4] and q = [k ≥ 1] + [k ≥ 3] the drafted sides that face x and y"
tex = 'abH - \tfrac{1}{2}(pb + qa)\,t\left(u^2 - n^2\right) + \tfrac{1}{3}pq\,t^2\left(u^3 + n^3\right),\quad t = \cot\sigma,\ u = H - n,\ p = [k \ge 2] + [k \ge 4],\ q = [k \ge 1] + [k \ge 3]'

[area]
value = 1034.384515466381
formula = "a0*b0 + a1*b1 + height*(b0 + b1)/2*(p/sind(slope) + 2 - p) + height*(a0 + a1)/2*(q/sind(slope) + 2 - q)"
exact = "a₀b₀ + a₁b₁ + ½H(b₀ + b₁)(p/sin σ + 2 − p) + ½H(a₀ + a₁)(q/sin σ + 2 − q), a₀ = a + pnt, a₁ = a − put, b₀ = b + qnt, b₁ = b − qut, with t, u, p and q as for the volume"
tex = 'a_0b_0 + a_1b_1 + \tfrac{1}{2}H(b_0 + b_1)\left(\frac{p}{\sin\sigma} + 2 - p\right) + \tfrac{1}{2}H(a_0 + a_1)\left(\frac{q}{\sin\sigma} + 2 - q\right),\quad a_0 = a + pnt,\ a_1 = a - put,\ b_0 = b + qnt,\ b_1 = b - qut'
+++

The box from the origin to (`length`, `width`, `height`). Draft the first `count` of its four
sides, taken in the order front (y = 0), right (x = `length`), back (y = `width`), left (x = 0),
with the pull direction +z and the neutral plane z = `neutral`, a level between the floor and the
top or at either: each drafted side turns about the line where it meets that plane until it makes
`slope` degrees with the floor, measured inside the solid. So the draft angle, the side's lean
from the z direction, is 90 − `slope` degrees: at a slope of 85 the drafted sides lean 5° inward
as they rise; at 90 they stand upright, nothing is drafted, and the solid is the box; and past 90
they lean outward as they rise, a negative draft. Above the neutral plane a side leaning inward
moves in, and below it out; one leaning outward, the reverse. The other sides are not drafted and
stay upright, and nor are the floor and the top: each of those is trimmed or grown to meet the
drafted sides, and two drafted sides meet along a new edge, where their planes cross.

The public instance is `draft/box-four-sides`: the box from the origin to (20, 12, 10), all four
of its sides (`count` 4) drafted 5° inward (`slope` 85) about its floor's plane (`neutral` 0). Its
numbers are graded as that case is; the case is graded at other numbers too (SPEC.md, "A
parameterized case"), and its implementations read them from `BREP_BENCH_PARAMS`. `count` is a
whole number, from 1 to 4, given as any number is.

The result has six flat faces at any numbers. Its section at height z is a rectangle: the box's
own, from (0, 0) to (`length`, `width`), with each drafted side moved in by
s = (z − `neutral`) · cot `slope` (out where that is negative) and each other side where it was.
One drafted side leaves a prism along x over a trapezoid; two, the front and the right, meet along
one leaning edge in place of the box's upright one; three leave only the left side upright; four
are the frustum of `draft/box-sides-drafted`. With p of the drafted sides facing x (the right from a
count of 2, the left at 4) and q facing y (the front from 1, the back from 3), the section is
`length` − p · s by `width` − q · s: the box's own at the neutral plane, and a rectangle at every
height, since the range of `slope` keeps p · s less than `length` and q · s less than `width` at
the top (leaning inward) and at the floor (leaning outward). The volume is the section's area
summed over the height. The area is the floor's rectangle, the top's, and four trapezoids: a
side's shadow on its own side of the box is as high as the box and as wide at each height as the
section is along it, and a drafted side is 1/sin `slope` times its shadow, an upright one its
shadow itself.

**As a set:**

$$\{\,[k \ge 4]\,s \le x \le a - [k \ge 2]\,s,\ [k \ge 1]\,s \le y \le b - [k \ge 3]\,s,\ 0 \le z \le H\,\}, \quad s = (z - n)\cot\sigma$$

with a, b, H, k, n and σ the `length`, `width`, `height`, `count`, `neutral` and `slope`, and
[·] 1 where what it holds is so and 0 where not.
