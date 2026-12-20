+++
title = "A box shelled open at any number of its faces"
tags = ["shell", "inward", "planar", "parameterized"]
origin = "shell/box-open-top, stated over its five numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# `open` is a whole number: how many of the box's faces are open
[params]
length = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 8, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 6, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
open = {value = 1, range = [1, 5], closed = "both", whole = true}
thickness = {value = 1, range = [0, "min(length, width, height)/2"], draw = {uniform = ["min(length, width, height)/20", "min(length, width, height)/2"]}}

# u and v: how many of the two faces across x, and of the two across y, are left as walls; a, b
# and c: the cavity's extents along x, y and z
[let]
u = "2 - (open >= 3) - (open >= 5)"
v = "2 - (open >= 2) - (open >= 4)"
a = "length - u*thickness"
b = "width - v*thickness"
c = "height - thickness"

[volume]
value = 240
formula = "length*width*height - a*b*c"
exact = "LWH − abc, a = L − ut, b = W − vt, c = H − t; u, v the walls left across x and across y"
tex = 'LWH - abc,\quad a = L - ut,\ b = W - vt,\ c = H - t'

[area]
value = 516
formula = "2*(length*width + width*height + height*length) + 2*(u - 1)*b*c + 2*(v - 1)*c*a"
exact = "2(LW + WH + HL) + 2(u − 1)bc + 2(v − 1)ca"
tex = '2(LW + WH + HL) + 2(u - 1)\,bc + 2(v - 1)\,ca'
+++

The box from the origin to (`length`, `width`, `height`). Shell it inward to a wall `thickness`
thick, open at the first `open` of these five of its faces, in this order: its top, z = `height`;
its front, y = 0; its right, x = `length`; its back, y = `width`; its left, x = 0. Its bottom,
z = 0, is never open. The outside of the wall is the box's other faces, unmoved, and the inside is
each of them moved `thickness` inward along its normal, onto the surface offset `thickness` from
it. The moved faces are extended or trimmed where they meet one another, and run on until they
meet the surface of an opening, which is left as a rim between the outside and the inside.

The public instance is `shell/box-open-top`: the box from the origin to (10, 8, 6), its wall 1
thick, open at one face, its top. Its numbers are graded as that case is; the case is graded at
other numbers too (SPEC.md, "A parameterized case"), and its implementations read them from
`BREP_BENCH_PARAMS`. `open` is a whole number, from 1 to 5, given as any number is. Open at two
faces the same box is `shell/box-open-top-and-front`, and at five `shell/box-five-faces-open`.

The result is the box less a cavity, itself a box: `thickness` inside the box at each face left
as a wall, and running out to the box's own face at each open one. So the cavity always starts
`thickness` above the bottom and reaches the top; along x it is `thickness` short of the box at
the left and at the right while each is a wall, and along y at the front and at the back. With u
and v the number of walls left across x and across y (2, 1 or 0), the cavity is a = `length` −
u · `thickness` by b = `width` − v · `thickness` by c = `height` − `thickness`. `thickness` is
less than half the least of the box's three dimensions, so the cavity has room at any count, and
the walls left are joined along the bottom: the solid is one piece. (`shell/box-walls-meeting` is
the box shelled to half its width, where the cavity closes.)

Its surface is the box's, less the cavity's section at each open face, and the cavity's own faces
at each wall. The top's opening and the cavity's floor are both a × b and cancel. Across x each
wall adds an inside face b × c and each open face loses one from the outside, 2(u − 1)bc in all,
and across y likewise 2(v − 1)ca.

What the solid is changes with the count: a tray with four walls at one, three walls at two, two
walls meeting at a corner at three, the bottom and one wall at four, and at five the bottom alone,
a slab `thickness` thick.

**As a set:**

$$K \setminus \bigl([\,t\,[n < 5],\ L - t\,[n < 3]\,]\times[\,t\,[n < 2],\ W - t\,[n < 4]\,]\times[\,t,\ H\,]\bigr), \quad K = [0,L]\times[0,W]\times[0,H]$$

with L, W, H, n and t the `length`, `width`, `height`, `open` and `thickness`, and [·] 1 where the
statement in it holds and 0 where it does not.
