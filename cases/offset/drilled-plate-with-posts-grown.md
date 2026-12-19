+++
title = "A plate with a row of holes and posts, grown"
tags = ["offset", "grow", "analytic", "torus", "saddle", "vanishing-face", "parameterized"]
origin = "offset/drilled-plate-grown, stated over its nine numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# `bores` and `posts` are whole numbers: how many of the row's round features are holes through
# the plate, and how many are posts standing on it. With one feature or none `pitch` places
# nothing, and with no post `rise` raises nothing
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [20, 100]}}
width = {value = 20, range = [0, 200], closed = "high", draw = {log = [10, 80]}}
thickness = {value = 4, range = [0, 100], closed = "high", draw = {log = [1, 20]}}
bores = {value = 1, range = [0, 3], closed = "both", whole = true}
posts = {value = 0, range = [0, 3], closed = "both", whole = true}
radius = {value = 3, range = [0, "min(width, length/max(bores + posts, 1))/4"], draw = {uniform = ["0.075*min(width, length/max(bores + posts, 1))", "0.225*min(width, length/max(bores + posts, 1))"]}}
growth = {value = 1, range = [0, "radius"], draw = {uniform = ["0.15*radius", "0.85*radius"]}}
pitch = {value = 12, range = ["2*(radius + growth)", "2*(radius + growth) + (length - 2*(bores + posts)*(radius + growth))/max(bores + posts - 1, 1)"], draw = {uniform = ["2*(radius + growth) + 0.15*(length - 2*(bores + posts)*(radius + growth))/max(bores + posts - 1, 1)", "2*(radius + growth) + 0.85*(length - 2*(bores + posts)*(radius + growth))/max(bores + posts - 1, 1)"]}}
rise = {value = 2, range = [0, 100], closed = "high", draw = {log = ["growth/3", "growth*6"]}}

# where a grown post's wall vanishes: the post no higher than the plate is grown, so that the
# round over its top's rim comes down to the plate's grown face and meets it at a sharp edge; from
# an instance with a post at least (the public one given one, beside its hole)
[boundaries]
buried = {zero = "growth - rise", along = "rise", from = {posts = "max(posts, 1)"}}

[let]
r = "radius"
g = "growth"
h = "rise"
T = "thickness"
d = "max(g - h, 0)"
s = "sqrt(g**2 - d**2)"
theta = "asin(d/g)"
c = "g**2/2*(pi/2 - theta) - d*s/2"
V0 = "length*width*T + 2*g*(length*width + width*T + T*length) + pi*g**2*(length + width + T) + 4*pi*g**3/3"
A0 = "2*(length*width + width*T + T*length) + 2*pi*g*(length + width + T) + 4*pi*g**2"
bore_volume = "pi*(r - g)**2*T + 2*pi*(r**2*g - pi*r*g**2/2 + 2*g**3/3)"
bore_area = "2*pi*(r - g)*T - 2*pi*r**2 + 4*pi*g*(pi*r/2 - g)"
post_volume = "pi*(r + g)**2*max(h - g, 0) + pi*r**2*(g - d) + pi*(2*r*c + g**2*(g - d) - (g**3 - d**3)/3)"
post_area = "2*pi*(r + g)*max(h - g, 0) + pi*r**2 + 2*pi*g*(r*(pi/2 - theta) + g - d) - pi*(r + s)**2"

[volume]
value = 2781.0247397391663
formula = "V0 - bores*bore_volume + posts*post_volume"
exact = "V₀ − m(π(r − g)²T + 2π(r²g − πrg²/2 + 2g³/3)) + n(π(r + g)²·max(h − g, 0) + πr²(g − d) + π(2rc + g²(g − d) − (g³ − d³)/3)), V₀ = LWT + 2(LW + WT + TL)g + π(L + W + T)g² + 4πg³/3, d = max(g − h, 0), θ = asin(d/g), s = √(g² − d²), c = g²(π/2 − θ)/2 − ds/2"
tex = 'V_0 - m\left(\pi (r - g)^2\,T + 2\pi\left(r^2 g - \tfrac{\pi}{2}rg^2 + \tfrac{2}{3}g^3\right)\right) + n\left(\pi (r + g)^2\max(h - g, 0) + \pi r^2 (g - d) + \pi\left(2rc + g^2 (g - d) - \tfrac{g^3 - d^3}{3}\right)\right),\quad V_0 = LWT + 2(LW + WT + TL)\,g + \pi(L + W + T)\,g^2 + \tfrac{4}{3}\pi g^3,\quad d = \max(g - h, 0),\ \theta = \arcsin\tfrac{d}{g},\ s = \sqrt{g^2 - d^2},\ c = \tfrac{g^2}{2}\left(\tfrac{\pi}{2} - \theta\right) - \tfrac{ds}{2}'

[area]
value = 1449.3945946152583
formula = "A0 + bores*bore_area + posts*post_area"
exact = "A₀ + m(2π(r − g)T − 2πr² + 2·2πg(πr/2 − g)) + n(2π(r + g)·max(h − g, 0) + πr² + 2πg(r(π/2 − θ) + g − d) − π(r + s)²), A₀ = 2(LW + WT + TL) + 2π(L + W + T)g + 4πg², with d, θ and s as for the volume"
tex = 'A_0 + m\left(2\pi (r - g)\,T - 2\pi r^2 + 2\cdot 2\pi g\left(\tfrac{\pi}{2}r - g\right)\right) + n\left(2\pi (r + g)\max(h - g, 0) + \pi r^2 + 2\pi g\left(r\left(\tfrac{\pi}{2} - \theta\right) + g - d\right) - \pi (r + s)^2\right),\quad A_0 = 2(LW + WT + TL) + 2\pi(L + W + T)\,g + 4\pi g^2'
+++

A plate `length` × `width` × `thickness`, from (−`length`/2, −`width`/2, 0) to (`length`/2,
`width`/2, `thickness`), with a row of `bores` + `posts` round features of radius `radius` along
the line y = 0, `pitch` apart, the row centered on the plate's center: with n = `bores` + `posts`,
the k-th (k = 0 … n − 1) is about the vertical line through ((k − (n − 1)/2) · `pitch`, 0). The
first `bores` of them, those of lowest x, are holes drilled through the plate along z. The other
`posts` are posts: solid cylinders standing on the plate's top, from z = `thickness` up to
z = `thickness` + `rise`, one with the plate. Grow the whole by `growth`: the solid of every point
within `growth` of the plate with its holes and posts.

The public instance is `offset/drilled-plate-grown`: the plate from (−10, −10, 0) to (10, 10, 4),
with one hole of radius 3 along the z axis and no post, grown by 1. Its numbers are graded as that
case is; the case is graded at other numbers too (SPEC.md, "A parameterized case"), and its
implementations read them from `BREP_BENCH_PARAMS`. `bores` and `posts` are whole numbers, each
from 0 to 3, given as any number is. With one feature or none `pitch` places nothing, and with no
post `rise` raises nothing; with neither a hole nor a post the solid is the plate grown.

`growth` is less than `radius`, so no hole closes (`offset/plate-drilled-off-center-grown` grows a
plate past its hole). The features, grown, stay clear of one another and of the plate's sides:
neighbours' axes are `pitch` apart, more than 2 · (`radius` + `growth`), and the row's two end
features reach (n − 1) · `pitch`/2 + `radius` + `growth` from the plate's center, less than
`length`/2, with `radius` + `growth` less than `width`/2. So each feature adds to the grown
plate's measures what it would alone, wherever it stands.

The plate grows as a box does: each face moves `growth` outward, each outer edge becomes a
quarter of a cylinder of radius `growth`, each corner an eighth of a ball. Each hole narrows to
radius `radius` − `growth`, and each of its rims becomes the inner quarter of a torus's tube: a
tube of radius `growth` about the rim's circle, on the side toward the hole's axis, a saddle, so
that the hole flares out to radius `radius` at the grown plate's faces and meets them
tangentially.

Each post grows to a wall of radius `radius` + `growth`, a top `growth` higher, and between them
the outer quarter of a torus's tube of radius `growth` about the top's rim. Under the plate's
grown top face, z = `thickness` + `growth`, the grown post is inside the grown plate; so the post
adds what of it stands above that plane, and takes from the face the disk it stands on. While
`rise` is more than `growth` the wall stands `rise` − `growth` high above the face and meets it
at a right angle. At `rise` = `growth` the wall vanishes. Below that the plane cuts the tube
itself, d = `growth` − `rise` above its circle: the round over the post's rim comes down to the
plate's grown face and meets it at a sharp edge, on a circle of radius `radius` + s. In the
formulas θ is the angle of the tube's arc that the plane cuts off, and c the area of the tube's
quarter disk above the plane.

**As a set:**

$$\Bigl(\bigl([-\tfrac{L}{2},\tfrac{L}{2}]\times[-\tfrac{W}{2},\tfrac{W}{2}]\times[0,T]\bigr) \setminus \bigcup_{k=0}^{m-1}\bigl\{\,(x - x_k)^2 + y^2 \le r^2\,\bigr\} \;\cup\; \bigcup_{k=m}^{m+n-1}\bigl\{\,(x - x_k)^2 + y^2 \le r^2,\ T \le z \le T + h\,\bigr\}\Bigr) \oplus B_{g}, \quad x_k = \bigl(k - \tfrac{m+n-1}{2}\bigr)\,p$$

with L, W, T, m, n, r, g, p and h the `length`, `width`, `thickness`, `bores`, `posts`, `radius`,
`growth`, `pitch` and `rise`.
