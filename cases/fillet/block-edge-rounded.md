+++
title = "A block with one edge rounded, up to a whole face"
tags = ["fillet", "parameterized"]
origin = "fillet/box-one-edge, stated over its four numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The round goes up to the lesser of the block's length and its width, and may equal it.
[params]
length = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
round = {value = 2, range = [0, "min(length, width)"], closed = "high"}

# where a face vanishes, each at the top of the round's range: the round as wide as the narrower
# of the two faces it joins, which it consumes, on a block longer one way than the other; and as
# wide as both, on a block as long as it is wide, a quarter of a cylinder
[boundaries]
consumed = {zero = "round - min(length, width)", along = "round", from = {width = "1.5*width"}}
quarter = {zero = "width - length", along = "width", from = {round = "min(length, width)"}}

[let]
q = "1 - pi/4"

[volume]
value = 991.4159265358979
formula = "length*width*height - q*round**2*height"
exact = "LWH − (1 − π/4)r²H"
tex = 'LWH - \left(1 - \tfrac{\pi}{4}\right)r^2 H'

[area]
value = 589.6991118430775
formula = "2*(length*width + width*height + height*length) - 2*round*height + pi*round*height/2 - 2*q*round**2"
exact = "2(LW + WH + HL) − 2rH + (π/2)rH − 2(1 − π/4)r²"
tex = '2(LW + WH + HL) - 2rH + \tfrac{\pi}{2}rH - 2\left(1 - \tfrac{\pi}{4}\right)r^2'
+++

A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`).
Round the edge where its faces x = `length` and y = `width` meet, to radius `round`.

The public instance is `fillet/box-one-edge`: the cube of side 10, that edge rounded to radius
2. Its numbers are graded as that case is; the case is graded at other numbers too (SPEC.md, "A
parameterized case"), and its implementations read them from `BREP_BENCH_PARAMS`.

The round is a quarter of the cylinder of radius `round` about the line x = `length` − `round`,
y = `width` − `round`, the whole height of the block. It takes away the corner between that
quarter cylinder and the edge, whose section is a square of side `round` less a quarter disc:
(1 − π/4)·`round`². So the two faces the round joins each lose a strip `round` wide and
`height` long, the round adds a quarter of a cylinder's side, and the top and the bottom each
lose the corner's section.

The round has room while `round` is no more than `length` and no more than `width`, and it may
equal either. At `round` = `length` the face y = `width` is consumed: the round reaches the face
x = 0 and meets it square. At `round` = `width` the face x = `length` is consumed likewise. With
both, on a block as long as it is wide, the solid is a quarter of a cylinder of radius `round`
about the z axis.

**As a set:**

$$[0,L]\times[0,W]\times[0,H] \setminus \{\,x \ge L - r,\ y \ge W - r,\ (x - (L - r))^2 + (y - (W - r))^2 \ge r^2\,\}$$

with L, W, H and r the `length`, `width`, `height` and `round`.
