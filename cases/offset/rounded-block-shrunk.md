+++
title = "A block with every edge rounded, shrunk to its rounds and past them"
tags = ["offset", "shrink", "analytic", "torus", "sphere", "vanishing-face", "parameterized"]
origin = "offset/rounded-puck-shrunk-past-its-rounds, for a block, stated over its five numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The round is under half the least side, so every face keeps some flat; the shrink is under half
# the least side, so something is left.
[params]
length = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 8, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 6, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
round = {value = 1, range = [0, "min(length, width, height)/2"], closed = "low", keep = 0.1}
shrink = {value = 2, range = [0, "min(length, width, height)/2"]}

# where the rounds vanish: the shrink as deep as the round, the rounds' cylinders shrunk to the
# edges of a sharp block and their balls to its corners
[boundaries]
sharp = {zero = "shrink - round", along = "shrink", from = {round = "min(length, width, height)/4"}}

[let]
s = "max(round - shrink, 0)"
a = "length - 2*max(round, shrink)"
b = "width - 2*max(round, shrink)"
c = "height - 2*max(round, shrink)"

[volume]
value = 48.0
formula = "a*b*c + 2*s*(a*b + b*c + c*a) + pi*s**2*(a + b + c) + 4*pi*s**3/3"
exact = "abc + 2(ab + bc + ca)s + π(a + b + c)s² + 4πs³/3, a = L − 2max(r, t), b = W − 2max(r, t), c = H − 2max(r, t), s = max(r − t, 0)"
tex = 'abc + 2(ab + bc + ca)s + \pi(a + b + c)s^2 + \tfrac{4}{3}\pi s^3,\quad a = L - 2\max(r, t),\ b = W - 2\max(r, t),\ c = H - 2\max(r, t),\ s = \max(r - t, 0)'

[area]
value = 88.0
formula = "2*(a*b + b*c + c*a) + 2*pi*s*(a + b + c) + 4*pi*s**2"
exact = "2(ab + bc + ca) + 2π(a + b + c)s + 4πs², with a, b, c, s as for the volume"
tex = '2(ab + bc + ca) + 2\pi(a + b + c)s + 4\pi s^2'
+++

A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`), its
twelve edges rounded to radius `round`. Shrink it by `shrink`: the solid of every point at least
`shrink` inside it.

Its implementations read their numbers from `BREP_BENCH_PARAMS` (SPEC.md, "A parameterized
case"). The public instance is a block 10 × 8 × 6 with its edges rounded to 1, shrunk by 2,
past its rounds: the sharp block 6 × 4 × 2 from (2, 2, 2) to (8, 6, 4).

The rounded block is its core, the block `length` − 2·`round` × `width` − 2·`round` ×
`height` − 2·`round` in its middle, grown by `round`: every point within `round` of the core. So
shrinking it by t less than `round` leaves the core grown by `round` − t, the same block with its
edges rounded to `round` − t: its flat faces each moved in by t and no smaller, its rounds' quarter
cylinders and eighth balls thinner. At t = `round` the rounds are gone and what is left is the core
itself, with sharp edges. Past that, every point of the core at least t − `round` inside it: the
block `length` − 2t × `width` − 2t × `height` − 2t, square-edged.

Just short of t = `round` the rounds are a hair thin, and just past it there are none: a kernel
that shrinks each face and trims its neighbours must let the rounds' faces vanish, and the planes'
faces, moved in, meet along the edges and corners the rounds had taken off.

**As a set:**

$$\{\,p : \operatorname{dist}(p, \mathbb{R}^3 \setminus B_r) \ge t\,\},\quad B_r = \{\,p : \operatorname{dist}(p, C) \le r\,\},\quad C = [r, L - r]\times[r, W - r]\times[r, H - r]$$

with L, W, H, r and t the `length`, `width`, `height`, `round` and `shrink`.
