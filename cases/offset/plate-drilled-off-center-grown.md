+++
title = "A plate drilled off its center, grown"
tags = ["offset", "grow", "analytic", "torus", "saddle", "vanishing-face", "off-axis", "parameterized"]
origin = "offset/drilled-plate-grown, stated over its seven numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case")
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
thickness = {value = 4, range = [0, 100], closed = "high", draw = {log = [1, 30]}}
radius = {value = 3, range = [0, "min(length, width)/2"], draw = {uniform = ["0.05*min(length, width)", "0.4*min(length, width)"]}}
x = {value = 0, range = ["radius - length/2", "length/2 - radius"], draw = {uniform = ["0.9*(radius - length/2)", "0.9*(length/2 - radius)"]}}
y = {value = 0, range = ["radius - width/2", "width/2 - radius"], draw = {uniform = ["0.9*(radius - width/2)", "0.9*(width/2 - radius)"]}}
growth = {value = 1, range = [0, 100], closed = "high", draw = {log = ["radius/8", "radius*3"]}}

# where the hole closes: its wall grown onto its axis, the tube over each rim a horn torus; from a
# hole off the center, moved half of the way that is left to it toward +x and a quarter toward −y
# (the public one's to x = 3.5, y = −1.75)
[boundaries]
closing = {zero = "growth - radius", along = "growth", from = {x = "x + (length/2 - radius - x)/2", y = "y - (width/2 - radius + y)/4"}}

[let]
r = "radius"
g = "growth"
u = "min(r, g)"
q = "sqrt((g - u)*(g + u))"
phi = "asin(u/g)"
V0 = "length*width*thickness + 2*g*(length*width + width*thickness + thickness*length) + pi*g**2*(length + width + thickness) + 4*pi*g**3/3"
A0 = "2*(length*width + width*thickness + thickness*length) + 2*pi*g*(length + width + thickness) + 4*pi*g**2"

[volume]
value = 2781.0247397391663
formula = "V0 - pi*(r - u)**2*thickness - 2*pi*(r**2*g - r*(u*q + g**2*phi) + 2*(g**3 - q**3)/3)"
exact = "V₀ − π(r − u)²T − 2π(r²g − r(uq + g²φ) + 2(g³ − q³)/3), V₀ = LWT + 2(LW + WT + TL)g + π(L + W + T)g² + 4πg³/3, u = min(r, g), q = √(g² − u²), φ = asin(u/g)"
tex = 'V_0 - \pi (r - u)^2\,T - 2\pi\left(r^2 g - r\left(uq + g^2\varphi\right) + \tfrac{2}{3}\left(g^3 - q^3\right)\right),\quad V_0 = LWT + 2(LW + WT + TL)\,g + \pi(L + W + T)\,g^2 + \tfrac{4}{3}\pi g^3,\quad u = \min(r, g),\ q = \sqrt{g^2 - u^2},\ \varphi = \arcsin\tfrac{u}{g}'

[area]
value = 1449.3945946152583
formula = "A0 - 2*pi*r**2 + 2*pi*(r - u)*thickness + 4*pi*g*(r*phi - (g - q))"
exact = "A₀ − 2πr² + 2π(r − u)T + 2·2πg(rφ − (g − q)), A₀ = 2(LW + WT + TL) + 2π(L + W + T)g + 4πg², with u, q and φ as for the volume"
tex = 'A_0 - 2\pi r^2 + 2\pi (r - u)\,T + 2\cdot 2\pi g\left(r\varphi - (g - q)\right),\quad A_0 = 2(LW + WT + TL) + 2\pi(L + W + T)\,g + 4\pi g^2'
+++

A plate `length` × `width` × `thickness`, from (−`length`/2, −`width`/2, 0) to (`length`/2,
`width`/2, `thickness`), with a hole of radius `radius` drilled through it along the z direction,
its axis through (`x`, `y`, 0), off the plate's center. Grow it by `growth`: the solid of every
point within `growth` of the drilled plate.

The public instance is `offset/drilled-plate-grown`: the plate from (−10, −10, 0) to (10, 10, 4),
drilled along the z axis (`x` and `y` both 0) by a hole of radius 3, grown by 1. Its numbers are
graded as that case is; the case is graded at other numbers too (SPEC.md, "A parameterized
case"), and its implementations read them from `BREP_BENCH_PARAMS`. Two more of its instances are
cases of their own: `offset/drilled-plate-grown-by-its-hole`, the same plate grown by 3, and
`offset/drilled-plate-grown-past-its-hole`, grown by 4.

The hole's two mouths lie inside the plate's two large faces, clear of its sides
(`radius` < `length`/2 − |`x`| and `radius` < `width`/2 − |`y`|), so the hole has a whole wall.
Away from the center the hole's axis is not an axis of symmetry of the plate: the hole stands
nearer some of the plate's sides than others.

The plate grows as a box does: each face moves `growth` outward, each outer edge becomes a
quarter of a cylinder of radius `growth`, each corner an eighth of a ball. A point inside the
hole's column is nearest the hole's wall, between the plate's faces, or one of its two rims,
beyond them, wherever the hole stands in the plate; so what the hole leaves of the grown box does
not depend on `x` and `y`, and neither do the measures.

While `growth` is less than `radius` the hole stays open, narrowed to radius
`radius` − `growth`, and each of its rims becomes the inner quarter of a torus's tube: a tube of
radius `growth` about the rim's circle, on the side toward the hole's axis, a saddle, so that the
hole flares out to radius `radius` at the grown plate's faces and meets them tangentially. At
`growth` = `radius` the wall reaches the axis and the hole closes. From there on the hole is
filled, and over each of its ends the grown face dips in a dimple: the part of a spindle torus (at
`growth` = `radius`, a horn torus) inside the rim's circle, coming down to a point on the hole's
axis, √(`growth`² − `radius`²) beyond the plate's face, where it meets itself. The two dimples
are on opposite sides of the plate and never meet. In the formulas u is how far the tube reaches
in from the rim's circle, q how far beyond the plate's face the tube's surface stands on the
circle of radius `radius` − u, and φ the angle of the tube's arc.

**As a set:**

$$\Bigl(\bigl([-\tfrac{L}{2},\tfrac{L}{2}]\times[-\tfrac{W}{2},\tfrac{W}{2}]\times[0,T]\bigr) \setminus \bigl\{\,(p_x - x)^2 + (p_y - y)^2 \le r^2\,\bigr\}\Bigr) \oplus B_{g}$$

with L, W, T, r and g the `length`, `width`, `thickness`, `radius` and `growth`, and (x, y) where
the hole's axis stands.
