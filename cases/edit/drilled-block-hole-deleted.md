+++
title = "A block drilled through aslant, its hole deleted: the block is whole again"
tags = ["edit", "delete-face", "cylinder", "planar", "hole", "analytic", "oblique", "off-axis", "parameterized"]
origin = "edit/hole-deleted, stated over its eight numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The hole is `boolean/block-drilled-through-aslant`'s, its numbers and their ranges that case's.
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
tilt = {value = 0, range = [0, "min(60, 0.8*degrees(atan(min(length, width)/height)))"], closed = "low", keep = 0.25}
turn = {value = 0, range = [0, 360], closed = "low"}
radius = {value = 3, range = [0, "(min(length, width)/2 - height/2*tand(tilt))*cosd(tilt)"]}
x = {value = 10, range = ["height/2*tand(tilt) + radius/cosd(tilt)", "length - height/2*tand(tilt) - radius/cosd(tilt)"]}
y = {value = 5, range = ["height/2*tand(tilt) + radius/cosd(tilt)", "width - height/2*tand(tilt) - radius/cosd(tilt)"]}

# where the hole leans along a side of the block: the long axes of its two mouths parallel to y
[boundaries]
square = {zero = "turn - 90", along = "turn", from = {tilt = "0.4*degrees(atan(min(length, width)/height))"}}

[volume]
value = 2000.0
formula = "length*width*height"
exact = "LWH"
tex = 'LWH'

[area]
value = 1000.0
formula = "2*(length*width + width*height + height*length)"
exact = "2(LW + WH + HL)"
tex = '2(LW + WH + HL)'
+++

A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`),
drilled straight through from its top to its bottom by a round hole of radius `radius`. The
hole's axis passes through the point (`x`, `y`, `height`/2), at the block's mid-height, and leans
`tilt` degrees from the z direction toward the direction in the xy plane that is `turn` degrees
from +x toward +y: it runs along (sin `tilt` · cos `turn`, sin `tilt` · sin `turn`, cos `tilt`).
If you cut the hole with a cylinder, make it run past both faces.

Then edit the block directly: delete the hole's wall. Deleting a face takes it out of the solid and
closes the gap it leaves with the faces round it, each run on along its own surface until they meet.
The wall's two ends are the whole of an ellipse in the top and an ellipse in the bottom, so those
two faces close over the openings and nothing else changes.

The result is the block between the origin and (`length`, `width`, `height`), whatever the hole
was.

The public instance is `edit/hole-deleted`: the block 20 × 10 × 10, drilled along z (`tilt` 0) by
a hole of radius 3 about the vertical line through (10, 5). Its numbers are graded as that case
is; the case is graded at other numbers too (SPEC.md, "A parameterized case"), and its
implementations read them from `BREP_BENCH_PARAMS`.

The hole is the one `boolean/block-drilled-through-aslant` drills, and its numbers have that
case's ranges: it leaves the block through its top and its bottom alone, never through a side or
an edge. Each mouth is an ellipse, `radius` across and `radius`/cos `tilt` along the lean, its
center `height`/2 · tan `tilt` from the point above or below (`x`, `y`), and the ranges of
`radius`, `x` and `y` keep both mouths inside their faces. So the drilled block has eight faces at
any numbers, the wall is one face whose two ends are whole ellipses, each inside one flat face, and
the block left when it is deleted has its six faces and the volume and the area of a block.

**As a set:**

$$[0,L]\times[0,W]\times[0,H]$$

with L, W and H the `length`, `width` and `height`. The hole deleted from it was

$$\bigl\{\,p : \lVert (p - q) - ((p - q)\cdot a)\,a \rVert \le r\,\bigr\}, \quad q = (x, y, \tfrac{H}{2}),\ a = (\sin\theta\cos\varphi,\ \sin\theta\sin\varphi,\ \cos\theta)$$

with θ, φ and r the `tilt`, `turn` and `radius`.
