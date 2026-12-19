+++
title = "A block with any number of its upright edges rounded"
tags = ["fillet", "parameterized"]
origin = "fillet/box-one-edge, stated over its five numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# `count` is a whole number: how many of the four upright edges are rounded. The round goes up to
# where a face it runs along is used up, and may equal it: a face with a round along one of its
# edges at the round as wide as the face, one with a round along both at half that
[params]
length = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
count = {value = 1, range = [1, 4], closed = "both", whole = true}
round = {value = 2, range = [0, "min(length/(1 + (count >= 2)), width/(1 + (count >= 3)))"], closed = "high"}

# where a face vanishes, each at the top of the round's range. Two edges rounded: the two rounds
# meeting in the middle of the face between them, a half cylinder (`half`); or each as wide as the
# face it shares with no other, both ends of the block consumed (`ends`). Three: the rounds
# meeting on the shorter of the two faces between them (`corner`). Four: the rounds meeting on the
# two shorter sides, the section a stadium (`stadium`), and on all four, on a block as long as it
# is wide, a cylinder (`cylinder`)
[boundaries]
half = {zero = "round - length/2", along = "round", from = {count = 2, width = "max(width, 1.25*length)"}}
ends = {zero = "round - width", along = "round", from = {count = 2, width = "min(width, 0.4*length)"}}
corner = {zero = "round - min(length, width)/2", along = "round", from = {count = 3, width = "max(width, 1.25*length)"}}
stadium = {zero = "round - min(length, width)/2", along = "round", from = {count = 4, width = "max(width, 1.25*length)"}}
cylinder = {zero = "width - length", along = "width", from = {count = 4, round = "min(length, width)/2"}}

[let]
q = "1 - pi/4"

[volume]
value = 991.4159265358979
formula = "length*width*height - count*q*round**2*height"
exact = "LWH − n(1 − π/4)r²H"
tex = 'LWH - n\left(1 - \tfrac{\pi}{4}\right)r^2 H'

[area]
value = 589.6991118430775
formula = "2*(length*width + width*height + height*length) - count*(2*round*height - pi*round*height/2 + 2*q*round**2)"
exact = "2(LW + WH + HL) − n(2rH − (π/2)rH + 2(1 − π/4)r²)"
tex = '2(LW + WH + HL) - n\left(2rH - \tfrac{\pi}{2}rH + 2\left(1 - \tfrac{\pi}{4}\right)r^2\right)'
+++

A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`). Its
four upright edges, taken in this order, stand at (x, y) = (`length`, `width`), (0, `width`),
(0, 0) and (`length`, 0). Round the first `count` of them, each to radius `round`.

The public instance is `fillet/box-one-edge`: the cube of side 10, one edge rounded, the one where
its faces x = 10 and y = 10 meet, to radius 2. Its numbers are graded as that case is; the case is
graded at other numbers too (SPEC.md, "A parameterized case"), and its implementations read them
from `BREP_BENCH_PARAMS`. `count` is a whole number, from 1 to 4, given as any number is.

Each round is a quarter of a cylinder of radius `round` about the upright line `round` inside both
faces of its edge, the whole height of the block. It takes away the corner between that quarter
cylinder and the edge, whose section is a square of side `round` less a quarter disc:
(1 − π/4)·`round`². So for each round the two faces it joins each lose a strip `round` wide and
`height` long, the round adds a quarter of a cylinder's side, and the top and the bottom each lose
the corner's section.

The rounds have room while each side face is as wide as the rounds along its edges together: the
faces y = 0 and y = `width` are `length` wide and the faces x = 0 and x = `length` are `width`
wide. With one edge rounded each of its two faces carries one round, and `round` goes up to the
lesser of `length` and `width`. With two, the face y = `width` carries both and the two ends one
each: up to the lesser of `length`/2 and `width`. With three or four, a face `length` wide and a
face `width` wide each carry two: up to half the lesser of `length` and `width`. `round` may
equal that. There a face vanishes: between two rounds that meet in its middle, tangent to one
another, as one half cylinder; or under one round as wide as it, which meets the face beyond
square. With four edges rounded on a block as long as it is wide, all four side faces vanish and
the solid is a cylinder of radius `round`.

**As a set:**

$$[0,L]\times[0,W]\times[0,H] \setminus \bigcup_{k=1}^{n} \{\,|x - e_k| \le r,\ |y - f_k| \le r,\ (|x - e_k| - r)^2 + (|y - f_k| - r)^2 \ge r^2\,\}$$

with L, W, H, n and r the `length`, `width`, `height`, `count` and `round`, and (e, f) the edges
in their order: (L, W), (0, W), (0, 0), (L, 0).
