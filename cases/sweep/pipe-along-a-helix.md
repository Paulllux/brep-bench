+++
title = "A pipe along a helix"
tags = ["sweep", "helix", "parameterized"]
origin = "sweep/helical-pipe, stated over its four numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The section's range keeps the pipe clear of itself: its radius no more than a quarter of the
# distance between one turn of the helix and the next, and half the helix's radius of curvature.
[params]
radius = {value = 10, range = [0, 200], closed = "high", draw = {log = [1, 20]}}
pitch = {value = 5, range = ["radius/20", "20*radius"], draw = {log = ["radius/5", "8*radius"]}}
turns = {value = 3, range = [0, 6], closed = "high", draw = {uniform = [0.2, 6]}}
section = {value = 1, range = [0, "min(0.25*pitch*radius/hypot(radius, pitch/(2*pi)), 0.5*(radius + (pitch/(2*pi))**2/radius))"], draw = {uniform = ["0.1*min(0.25*pitch*radius/hypot(radius, pitch/(2*pi)), 0.5*(radius + (pitch/(2*pi))**2/radius))", "min(0.25*pitch*radius/hypot(radius, pitch/(2*pi)), 0.5*(radius + (pitch/(2*pi))**2/radius))"]}}

# where the pipe makes whole turns, its two ends facing the same way, one above the other; and
# where the pipe, about a helix steep enough to let it, is as thick as the helix is wide, and
# its side passes through the helix's axis
[boundaries]
whole = {zero = "sin(pi*turns)", along = "turns"}
axis = {zero = "section - radius", along = "section", from = {pitch = "8*radius"}}

[let]
L = "turns*hypot(2*pi*radius, pitch)"

[volume]
value = 594.048305033062
formula = "pi*section**2*L"
exact = "πr²L, L = n√((2πR)² + p²)"
tex = '\pi r^2 L,\quad L = n\sqrt{(2\pi R)^2 + p^2}'

[area]
value = 1194.3797953733035
formula = "2*pi*section*L + 2*pi*section**2"
exact = "2πrL + 2πr²"
tex = '2\pi r L + 2\pi r^2'
+++

A pipe of circular section, radius `section`, following a helix about the z axis. The helix has
radius `radius` and rises `pitch` per turn. It starts at (`radius`, 0, 0), turns right-handed
(from +x toward +y) and makes `turns` turns, which need not be a whole number: it ends at the
angle 360° · `turns`, at the height `pitch` · `turns`. The section stays square to the path, and
the pipe's ends are flat.

The public instance is `sweep/helical-pipe`: a pipe of radius 1 along three whole turns of the
helix of radius 10 and pitch 5. Its numbers are graded as that case is; the case is graded at
other numbers too (SPEC.md, "A parameterized case"), and its implementations read them from
`BREP_BENCH_PARAMS`.

The pipe is the discs of radius `section` square to the helix, one about each of its points, and
the measures are the section's area and its perimeter by the helix's length L, with the two end
discs: each disc is centered on the path, so the turning of the path adds as much on its outer
side as it takes from its inner side. That holds while no two of the discs meet, which the
range of `section` keeps. Discs about neighboring points meet only at the helix's radius of
curvature from it, R + (p/2π)²/R, and `section` is at most half of that. Discs a turn apart are
nearest where a turn of the helix passes over the turn before it; the two turns are there never
nearer than 0.98 p cos α, α the helix's lead angle, tan α = p/(2πR), and `section` is at most a
quarter of p cos α, so that between one turn of the pipe and the next there is nearly the pipe's
own width. A helix steep enough (p > 2πR) lets the pipe's radius pass the helix's (`section` more
than `radius`): the pipe then holds the helix's axis within it, and is still the same discs.

**As a set:**

$$\bigl\{\,c(\theta) + u : 0 \le \theta \le 360^\circ n,\ u \perp c'(\theta),\ \lVert u \rVert \le r\,\bigr\}, \quad c(\theta) = \bigl(R\cos\theta,\ R\sin\theta,\ p\,\tfrac{\theta}{360^\circ}\bigr)$$

with R, p, n and r the `radius`, `pitch`, `turns` and `section`.
