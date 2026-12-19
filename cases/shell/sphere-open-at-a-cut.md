+++
title = "A ball cut by a plane and shelled open at the cut"
tags = ["shell", "inward", "analytic", "sphere", "oblique", "void", "parameterized"]
origin = "shell/sphere-open-at-a-cap, stated over its three numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case")
[params]
radius = {value = 5, range = [0, 100], closed = "high", draw = {log = [1, 40]}}
height = {value = 8, range = [0, "2*radius"], draw = {uniform = ["0.1*radius", "1.9*radius"]}}
thickness = {value = 1, range = [0, "min(height, radius)"], draw = {uniform = ["0.05*min(height, radius)", "0.9*min(height, radius)"]}}

# where the cut is the ball's equator, both spheres meeting the plane at right angles; and where
# the inside sphere just touches the plane from below, the opening closing to a point, between a
# cavity open at the cut (the cut lower) and one sealed under it (higher)
[boundaries]
equator = {zero = "height - radius", along = "height"}
sealed = {zero = "height + thickness - 2*radius", along = "height"}

[let]
ri = "radius - thickness"
hi = "min(height - thickness, 2*ri)"

[volume]
value = 212.58110289290934
formula = "pi*height**2*(3*radius - height)/3 - pi*hi**2*(3*ri - hi)/3"
exact = "πh²(3R − h)/3 − πk²(3ρ − k)/3: the ball of radius R below the plane, a cap h high, less the ball of radius ρ = R − t below it, a cap k = min(h − t, 2ρ) high (the whole ball where the plane is above it)"
tex = '\tfrac{\pi}{3}h^2(3R - h) - \tfrac{\pi}{3}k^2(3\rho - k),\quad \rho = R - t,\ k = \min(h - t,\ 2\rho)'

[area]
value = 455.53093477052
formula = "2*pi*radius*height + 2*pi*ri*hi + pi*(height*(2*radius - height) - hi*(2*ri - hi))"
exact = "2πRh + 2πρk + π(h(2R − h) − k(2ρ − k)): the outside sphere's zone, the inside sphere's, and the flat face, the disk of radius √(h(2R − h)) less the opening's, of radius √(k(2ρ − k)); with ρ and k as for the volume"
tex = '2\pi R h + 2\pi\rho k + \pi\left(h(2R - h) - k(2\rho - k)\right)'
+++

The part of the ball of radius `radius` centered on the origin below a plane square to the z axis,
`height` above the ball's lowest point: the plane z = `height` − `radius`. Shell it inward to a
wall `thickness` thick, open at its flat face. The outside of the wall is its sphere, unmoved, and
the inside is the sphere moved `thickness` inward along its normal, onto the surface offset
`thickness` from it. The moved faces are extended or trimmed where they meet one another, and run
on until they meet the surface of an opening, which is left as a rim between the outside and the
inside.

The public instance is `shell/sphere-open-at-a-cap`: the ball of radius 5 below z = 3, 8 high,
with a wall 1 thick. Its numbers are graded as that case is; the case is graded at other numbers
too (SPEC.md, "A parameterized case"), and its implementations read them from
`BREP_BENCH_PARAMS`. Three more of its instances are cases of their own, all of radius 5 with a
wall 1 thick: `shell/hemisphere-open` (5 high), `shell/sphere-pinhole-opening` (8.9999 high) and
`shell/sphere-opening-sealed` (9.5 high).

The sphere, moved `thickness` inward, is the sphere of radius `radius` − `thickness` about the
origin. The wall is thinner than the ball's radius, so there is such a sphere, and thinner than
the cut ball is high, so that sphere's lowest point is above the cut ball's and below the plane:
there is always a cavity.

Where the plane is lower than the inside sphere's top (`height` + `thickness` < 2·`radius`), the
inside sphere runs on until it meets the plane in a circle, and the cavity opens through it. The
result is the part of the ball of radius `radius` below the plane less the part of the ball of
radius `radius` − `thickness` below it, and its rim is the annulus in the plane between the two
spheres' circles, whose area is π(`radius`² − (`radius` − `thickness`)²) wherever the plane is.
Neither sphere meets the plane at right angles, and the inside one meets it at a different angle
from the outside one, except at the equator (`height` = `radius`), where both stand square to it
and the result is a bowl.

Where the plane is higher than the inside sphere's top (`height` + `thickness` > 2·`radius`), the
inside sphere lies wholly below the plane and never meets it, so the cavity cannot reach the
opening and no rim is made. The flat face stays as it was, every point of it within `thickness`
of the sphere, and the cavity is the closed ball of radius `radius` − `thickness`: the result is
the cut ball less that ball, one solid bounded by two shells. A kernel that cannot tell that the
opening is never reached may refuse; one that removes the flat face anyway, or opens a hole in it,
is wrong. Between the two the inside sphere touches the plane at one point, on the z axis.

**As a set:**

$$\{\,R - t \le \lVert p \rVert \le R,\ z \le h - R\,\}$$

with R, h and t the `radius`, `height` and `thickness`.
