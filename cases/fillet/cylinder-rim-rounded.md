+++
title = "A cylinder with its top rim rounded, up to a dome"
tags = ["fillet", "parameterized"]
origin = "fillet/cylinder-rim, stated over its three numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The round goes up to the lesser of the cylinder's radius and its height, and may equal it.
[params]
radius = {value = 5, range = [0, 100], closed = "high", draw = {log = [1, 40]}}
height = {value = 10, range = [0, 200], closed = "high", draw = {log = ["radius/4", "4*radius"]}}
round = {value = 1, range = [0, "min(radius, height)"], closed = "high"}

# where a face vanishes, each at the top of the round's range: the top's flat closing to a point
# under a dome, on a cylinder taller than it is wide; the side closing to the floor's rim, on one
# shorter; and both at once, a half ball
[boundaries]
dome = {zero = "round - radius", along = "round", from = {height = "max(height, 1.25*radius)"}}
sideless = {zero = "round - height", along = "round", from = {height = "min(height, 0.8*radius)"}}
hemisphere = {zero = "height - radius", along = "height", from = {round = "min(radius, height)"}}

[let]
q = "1 - pi/4"
d = "round*(10 - 3*pi)/(12 - 3*pi)"

[volume]
value = 778.957433419712
formula = "pi*radius**2*height - 2*pi*(radius - d)*q*round**2"
exact = "πR²h − 2π(R − d)(1 − π/4)r², d = r(10 − 3π)/(12 − 3π) (Pappus)"
tex = '\pi R^2 h - 2\pi(R - d)\left(1 - \tfrac{\pi}{4}\right)r^2,\quad d = \frac{r(10 - 3\pi)}{12 - 3\pi}'

[area]
value = 457.31024053179993
formula = "pi*radius**2 + 2*pi*radius*(height - round) + pi*(radius - round)**2 + 2*pi*(radius - round + 2*round/pi)*(pi*round/2)"
exact = "πR² + 2πR(h − r) + π(R − r)² + 2π(R − r + 2r/π)(πr/2) (Pappus)"
tex = '\pi R^2 + 2\pi R(h - r) + \pi(R - r)^2 + 2\pi\left(R - r + \tfrac{2r}{\pi}\right)\tfrac{\pi r}{2}'
+++

A cylinder of radius `radius` on the z axis, from z = 0 to z = `height`. Round the circular edge
around its top face to radius `round`.

The public instance is `fillet/cylinder-rim`: a cylinder of radius 5 and height 10, its rim
rounded to radius 1. Its numbers are graded as that case is; the case is graded at other numbers
too (SPEC.md, "A parameterized case"), and its implementations read them from
`BREP_BENCH_PARAMS`.

The ball that rolls around the rim touches the top and the side, its center `round` below the
top and `round` inside the side, so the round is a quarter of a torus's tube: in the plane
through the z axis, the quarter circle of radius `round` about (`radius` − `round`,
`height` − `round`), from the side at z = `height` − `round` up to the top at `radius` − `round`
from the axis. What the round takes away is the corner between that quarter circle and the rim,
turned about the axis; its volume, and the round's area, are Pappus's: the corner's area
(1 − π/4)·`round`² and the arc's length π·`round`/2, each times the circle its centroid runs
around.

The round has room while `round` is no more than `radius` and no more than `height`, and it may
equal either. At `round` = `radius` the top face closes to the point (0, 0, `height`) and the
round is half a ball, a dome (`fillet/cylinder-rim-to-dome`). At `round` = `height` the side
closes to the floor's rim, and the round stands on the floor square to it. With both, the solid
is a half ball on its flat.

**As a set:**

$$\{\,\rho \le R,\ 0 \le z \le h\,\} \setminus \{\,\rho \ge R - r,\ z \ge h - r,\ (\rho - (R - r))^2 + (z - (h - r))^2 \ge r^2\,\}$$

with ρ = √(x² + y²), and R, h and r the `radius`, `height` and `round`.
