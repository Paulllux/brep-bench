+++
title = "A block drilled by a row of holes, some of them deleted"
tags = ["edit", "delete-face", "cylinder", "planar", "hole", "analytic", "parameterized"]
origin = "edit/hole-deleted, stated over its seven numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# `count` and `deleted` are whole numbers: how many holes are drilled, and how many of them are
# deleted again. With one hole `pitch` places nothing
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [10, 80]}}
width = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
count = {value = 1, range = [1, 4], closed = "both", whole = true}
deleted = {value = 1, range = [1, "count"], closed = "both", whole = true}
radius = {value = 3, range = [0, "min(width, length/count)/2"], draw = {uniform = ["0.1*min(width, length/count)", "0.45*min(width, length/count)"]}}
pitch = {value = 8, range = ["2*radius", "2*radius + (length - 2*count*radius)/max(count - 1, 1)"], draw = {uniform = ["2*radius + 0.15*(length - 2*count*radius)/max(count - 1, 1)", "2*radius + 0.85*(length - 2*count*radius)/max(count - 1, 1)"]}}

[let]
left = "count - deleted"

[volume]
value = 2000.0
formula = "length*width*height - left*pi*radius**2*height"
exact = "LWH − (n − m)πr²H"
tex = 'LWH - (n - m)\,\pi r^2 H'

[area]
value = 1000.0
formula = "2*(length*width + width*height + height*length) + left*(2*pi*radius*height - 2*pi*radius**2)"
exact = "2(LW + WH + HL) + (n − m)(2πrH − 2πr²)"
tex = '2(LW + WH + HL) + (n - m)\left(2\pi r H - 2\pi r^2\right)'
+++

A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`),
drilled right through along z by `count` round holes of radius `radius`. The holes stand in a row
along x, `pitch` apart, the row centered on the block's middle: the k-th (k = 0 … `count` − 1) is
about the vertical line through (`length`/2 + (k − (`count` − 1)/2) · `pitch`, `width`/2). Cut them
one after another, each hole its own cut. If you cut a hole with a cylinder, make it run past both
faces of the block.

Then edit the block directly: delete the walls of the first `deleted` of the holes, those of
lowest x (k = 0 … `deleted` − 1). Deleting a face takes it out of the solid and closes the gap it
leaves with the faces round it, each run on along its own surface until they meet. Each wall's
two ends are the whole of a circle in the top and a circle in the bottom, so those two faces close
over the openings of each deleted hole and nothing else changes: the other `count` − `deleted`
holes stay as they were drilled.

The result is the block drilled by the last `count` − `deleted` holes of the row alone; where
`deleted` is `count`, the block whole again.

The public instance is `edit/hole-deleted`: the block 20 × 10 × 10, drilled by one hole of radius
3 about the vertical line through (10, 5), and that hole deleted. Its numbers are graded as that
case is; the case is graded at other numbers too (SPEC.md, "A parameterized case"), and its
implementations read them from `BREP_BENCH_PARAMS`. `count` is a whole number from 1 to 4, and
`deleted` a whole number from 1 to `count`, each given as any number is. With one hole `pitch`
places nothing.

The holes stay apart from one another and inside the block's sides: neighbours' axes are `pitch`
apart, more than two radii, the row's two end holes reach (`count` − 1) · `pitch`/2 + `radius` from
the block's middle, less than `length`/2, and `radius` is less than `width`/2. So the drilled block
has `count` + 6 faces at any numbers, each hole's wall one face whose two ends are whole circles,
one in the top and one in the bottom; and the block left when `deleted` of them are deleted has
the other `count` − `deleted` walls and the block's six faces, the top and the bottom each with
that many round holes in it.

**As a set:**

$$[0,L]\times[0,W]\times[0,H] \setminus \bigcup_{k=m}^{n-1} \bigl\{\,(x - \tfrac{L}{2} - (k - \tfrac{n-1}{2})\,p)^2 + (y - \tfrac{W}{2})^2 \le r^2\,\bigr\}$$

with L, W, H, n, m, r and p the `length`, `width`, `height`, `count`, `deleted`, `radius` and
`pitch`. The holes deleted from it were those of k = 0 … m − 1.
