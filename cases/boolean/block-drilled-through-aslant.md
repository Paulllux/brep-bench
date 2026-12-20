+++
title = "A block drilled through aslant"
tags = ["boolean", "cut", "analytic", "oblique", "off-axis", "parameterized"]
origin = "boolean/box-minus-through-cylinder, stated over its eight numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case")
[params]
length = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
tilt = {value = 0, range = [0, "min(60, 0.8*degrees(atan(min(length, width)/height)))"], closed = "low", keep = 0.25}
turn = {value = 0, range = [0, 360], closed = "low"}
radius = {value = 3, range = [0, "(min(length, width)/2 - height/2*tand(tilt))*cosd(tilt)"]}
x = {value = 5, range = ["height/2*tand(tilt) + radius/cosd(tilt)", "length - height/2*tand(tilt) - radius/cosd(tilt)"]}
y = {value = 5, range = ["height/2*tand(tilt) + radius/cosd(tilt)", "width - height/2*tand(tilt) - radius/cosd(tilt)"]}

# where the hole leans along a side of the block: the long axes of its two mouths parallel to y
[boundaries]
square = {zero = "turn - 90", along = "turn", from = {tilt = "0.4*degrees(atan(min(length, width)/height))"}}

[let]
c = "cosd(tilt)"

[volume]
value = 717.2566611769187
formula = "length*width*height - pi*radius**2*height/c"
exact = "LWH − πr²H/cos θ"
tex = 'LWH - \frac{\pi r^2 H}{\cos\theta}'

[area]
value = 731.9468914507713
formula = "2*(length*width + width*height + height*length) - 2*pi*radius**2/c + 2*pi*radius*height/c"
exact = "2(LW + WH + HL) − 2πr²/cos θ + 2πrH/cos θ"
tex = '2(LW + WH + HL) - \frac{2\pi r^2}{\cos\theta} + \frac{2\pi r H}{\cos\theta}'
+++

A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`), with
a round hole of radius `radius` drilled straight through it from its top to its bottom. The
hole's axis passes through the point (`x`, `y`, `height`/2), at the block's mid-height, and leans
`tilt` degrees from the z direction toward the direction in the xy plane that is `turn` degrees
from +x toward +y: it runs along (sin `tilt` · cos `turn`, sin `tilt` · sin `turn`, cos `tilt`).
If you cut the hole with a cylinder, make it run past both faces.

The public instance is `boolean/box-minus-through-cylinder`: the cube of side 10, drilled along z
(`tilt` 0) by a hole of radius 3 through its middle. Its numbers are graded as that case is; the
case is graded at other numbers too (SPEC.md, "A parameterized case"), and its implementations
read them from `BREP_BENCH_PARAMS`.

The hole leaves the block through its top and its bottom alone, never through a side or an edge:
each mouth is an ellipse, `radius` across and `radius`/cos `tilt` along the lean, its center
`height`/2 · tan `tilt` from the point above or below (`x`, `y`), and the ranges of `radius`, `x`
and `y` keep both mouths inside their faces. So the hole is a cylinder cut off by two parallel
planes aslant to it, and the solid has eight faces at any numbers: the block's six, two of them
with an elliptic hole, and the hole's wall.

**As a set:**

$$[0,L]\times[0,W]\times[0,H] \setminus \bigl\{\,p : \lVert (p - q) - ((p - q)\cdot a)\,a \rVert \le r\,\bigr\}, \quad q = (x, y, \tfrac{H}{2}),\ a = (\sin\theta\cos\varphi,\ \sin\theta\sin\varphi,\ \cos\theta)$$

with L, W, H, θ, φ and r the `length`, `width`, `height`, `tilt`, `turn` and `radius`.
