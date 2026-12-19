+++
title = "A disk with any number of holes indexed around it"
tags = ["boolean", "cut", "analytic", "pattern", "sequence", "parameterized"]
origin = "boolean/indexed-pattern, stated over its five numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# `count` is a whole number
[params]
radius = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
thickness = {value = 5, range = [0, 100], closed = "high", draw = {log = [1, 20]}}
count = {value = 6, range = [1, 24], closed = "both", whole = true}
circle = {value = 12, range = [0, "radius"], draw = {uniform = ["radius/4", "radius*9/10"]}}
hole = {value = 2, range = [0, "min(radius - circle, circle*sin(pi/max(count, 2)))"]}

[volume]
value = 5906.194188748813
formula = "pi*thickness*(radius**2 - count*hole**2)"
exact = "πt(R² − nr²)"
tex = '\pi t\left(R^2 - n r^2\right)'

[area]
value = 3367.7873246482577
formula = "2*pi*(radius**2 - count*hole**2) + 2*pi*radius*thickness + count*2*pi*hole*thickness"
exact = "2π(R² − nr²) + 2πRt + n·2πrt"
tex = '2\pi\left(R^2 - n r^2\right) + 2\pi R t + n\cdot 2\pi r t'
+++

A round disk of radius `radius` on the z axis, from z = −`thickness` to z = 0. `count` round holes
of radius `hole` go straight through it along z, their axes on the circle of radius `circle` about
the z axis: the first at (`circle`, 0), and each of the others the first turned about the z axis
by one more `count`-th of a turn, 360°/`count`. Cut them one after another, each hole its own cut.
If you cut a hole with a cylinder, make it run past both faces of the disk.

The public instance is `boolean/indexed-pattern`: the disk of radius 20 and thickness 5, six holes
of radius 2 on the circle of radius 12. Its numbers are graded as that case is; the case is graded
at other numbers too (SPEC.md, "A parameterized case"), and its implementations read them from
`BREP_BENCH_PARAMS`. `count` is a whole number, from 1 to 24, given as any number is.

The holes stay apart from one another and inside the disk's rim: neighbours' axes are
2 · `circle` · sin(180°/`count`) apart, more than two radii, and `circle` + `hole` is less than
`radius`. With one hole there is no neighbour, and with two they are opposite. So the solid has
`count` + 3 faces at any numbers: the two flat faces, each with `count` round holes in it, the rim
and each hole's wall.

**As a set:**

$$\{\,\rho \le R,\ -t \le z \le 0\,\} \setminus \bigcup_{k=0}^{n-1} \bigl\{\,(x - c\cos\tfrac{360^\circ k}{n})^2 + (y - c\sin\tfrac{360^\circ k}{n})^2 \le r^2\,\bigr\}$$

with R, t, n, c and r the `radius`, `thickness`, `count`, `circle` and `hole`.
