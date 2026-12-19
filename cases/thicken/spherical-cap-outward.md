+++
title = "A spherical cap of any width thickened outward, its rim a cone"
tags = ["thicken", "sheet", "analytic", "sphere", "cone", "parameterized"]
origin = "thicken/spherical-cap, stated over its three numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# Angles are in degrees; the public half angle is acos(3/5). The half angle starts at 1: a cap is
# stated by the height of its rim, radius · cos(half angle), which loses the angle's digits as the
# angle goes to 0.
[params]
radius = {value = 10, range = [0, 100], closed = "high", draw = {log = [2, 40]}}
half_angle = {value = 53.13010235415598, range = [1, 150], closed = "both", draw = {uniform = [10, 150]}}
thickness = {value = 2, range = [0, 100], closed = "high", draw = {log = ["radius/20", "radius"]}}

# where the sheet is a hemisphere: the rim's cone flat, an annulus in the plane z = 0, between a
# cone opening upward (the cap less than a hemisphere) and one opening downward (more)
[boundaries]
hemisphere = {zero = "half_angle - 90", along = "half_angle"}

# v is 1 − cos α, written as 2 sin²(α/2) so that it keeps its digits at a small angle
[let]
R = "radius"
Ro = "radius + thickness"
v = "2*sind(half_angle/2)**2"
s = "sind(half_angle)"

[volume]
value = 609.8878538168984
formula = "2*pi*v*(Ro**3 - R**3)/3"
exact = "2π(1 − cos α)((R + t)³ − R³)/3"
tex = '\tfrac{2\pi}{3}(1 - \cos\alpha)\left((R + t)^3 - R^3\right)'

[area]
value = 723.8229473870883
formula = "2*pi*v*(Ro**2 + R**2) + pi*s*(Ro**2 - R**2)"
exact = "2π(1 − cos α)((R + t)² + R²) + π sin α((R + t)² − R²)"
tex = '2\pi(1 - \cos\alpha)\left((R + t)^2 + R^2\right) + \pi\sin\alpha\left((R + t)^2 - R^2\right)'
+++

A sheet: the cap of the sphere of radius `radius` about the origin within `half_angle` (in
degrees) of the z axis, as seen from the origin: where z ≥ `radius` · cos `half_angle`, one face
bounded by the circle of radius `radius` · sin `half_angle` at that height. Thicken it by
`thickness` away from the sphere's center.

The public instance is `thicken/spherical-cap`: the cap of the sphere of radius 10 where z ≥ 6,
cos α = 3/5 (the half angle about 53.13°), thickened by 2. Its numbers are graded as that case
is; the case is graded at other numbers too (SPEC.md, "A parameterized case"), and its
implementations read them from `BREP_BENCH_PARAMS`.

Every point of the sheet moves along the radius through it, so the rim's circle sweeps part of a
cone, not a cylinder: the cone with its apex at the origin, about the z axis, of half angle
`half_angle`, from `radius` to `radius` + `thickness` along its side. The thickened sheet is the
solid between the spheres of radius `radius` and `radius` + `thickness` within `half_angle` of
the z axis, (1 − cos `half_angle`)/2 of the whole spherical shell, with the two spheres' caps and
the cone's band, `thickness` wide, for its faces. Moving outward the sheet's points spread
apart, so the solid never meets itself, however thick.

Less than a hemisphere (`half_angle` < 90), the cap is above the origin and the rim's cone opens
upward. At a hemisphere the rim is the flat annulus between the two radii in the plane z = 0.
More than a hemisphere, the cap reaches below the origin and the rim's cone opens downward, about
the −z axis with half angle 180 − `half_angle`; the solid is still what lies between the spheres
within `half_angle` of the +z axis, and the same formulas hold. The half angle runs from 1 to 150
degrees, from a cap about a thirtieth of the radius across to a sphere with a hole 60 degrees wide.

**As a set:**

$$\{\,R \le \lVert p \rVert \le R + t,\ z \ge \lVert p \rVert\cos\alpha\,\}$$

with R, α and t the `radius`, `half_angle` and `thickness`.
