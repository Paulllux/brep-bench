+++
title = "A slot punched by a drum pushed aslant"
tags = ["swept", "solid-sweep", "slide", "cylinder", "closed-characteristic", "boolean", "cut", "oblique", "parameterized"]
origin = "swept/drum-pushed-through-plate, stated over its seven numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# Angles are in degrees. The ranges keep the slot's two mouths inside the plate's top and bottom.
[params]
length = {value = 20, range = [0, 400], closed = "high", draw = {log = [10, 150]}}
width = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
thickness = {value = 4, range = [0, 100], closed = "high", draw = {log = [1.5, 30]}}
tilt = {value = 0, range = ["-min(45, 0.8*degrees(atan(width/thickness)))", "min(45, 0.8*degrees(atan(width/thickness)))"]}
radius = {value = 2, range = [0, "(width - thickness*abs(tand(tilt)))*cosd(tilt)/2"], draw = {uniform = ["0.05*(width - thickness*abs(tand(tilt)))*cosd(tilt)", "0.45*(width - thickness*abs(tand(tilt)))*cosd(tilt)"]}}
lean = {value = 90, range = ["90 - min(45, 0.8*degrees(atan(length*cosd(tilt)/(2*radius + thickness))))", "90 + min(45, 0.8*degrees(atan(length*cosd(tilt)/(2*radius + thickness))))"], keep = 0.25}
span = {value = 8, range = [0, "length - (2*radius + thickness)*abs(cosd(lean))/(sind(lean)*cosd(tilt))"], draw = {uniform = ["0.1*(length - (2*radius + thickness)*abs(cosd(lean))/(sind(lean)*cosd(tilt)))", "0.9*(length - (2*radius + thickness)*abs(cosd(lean))/(sind(lean)*cosd(tilt)))"]}}

# where the push is square to the drum's axis: its flat ends slide in their own planes, and the
# slot's two ends are flat; off it each end is half an oblique elliptic cylinder
[boundaries]
square = {zero = "lean - 90", along = "lean"}

# q the cosine of the push's angle with the drum's axis, uz the push's rise per unit length, w the
# slot's width across, mouth the area of each of its mouths. P is the perimeter of the ellipse of
# semi-axes r and rq, 4rE(1 − q²), by the arithmetic–geometric mean, a₀ = 1, g₀ = q, aₙ₊₁ =
# (aₙ + gₙ)/2, gₙ₊₁ = √(aₙgₙ): P = 2πr(1 − S)/M(1, q), S = Σ 2ⁿ⁻¹cₙ², c₀² = 1 − q², cₙ₊₁ =
# (aₙ − gₙ)/2. Nine steps reach the last bit at every q of the ranges, down to cos 90° in doubles.
[let]
q = "abs(cosd(lean))"
uz = "sind(lean)*cosd(tilt)"
w = "2*radius/cosd(tilt)"
mouth = "span*w + pi*radius**2*q/uz"
a1 = "(1 + q)/2"
g1 = "sqrt(q)"
a2 = "(a1 + g1)/2"
g2 = "sqrt(a1*g1)"
a3 = "(a2 + g2)/2"
g3 = "sqrt(a2*g2)"
a4 = "(a3 + g3)/2"
g4 = "sqrt(a3*g3)"
a5 = "(a4 + g4)/2"
g5 = "sqrt(a4*g4)"
a6 = "(a5 + g5)/2"
g6 = "sqrt(a5*g5)"
a7 = "(a6 + g6)/2"
g7 = "sqrt(a6*g6)"
a8 = "(a7 + g7)/2"
g8 = "sqrt(a7*g7)"
a9 = "(a8 + g8)/2"
S = "(1 - q**2)/2 + (1 - q)**2/4 + (a1 - g1)**2/2 + (a2 - g2)**2 + 2*(a3 - g3)**2 + 4*(a4 - g4)**2 + 8*(a5 - g5)**2 + 16*(a6 - g6)**2 + 32*(a7 - g7)**2 + 64*(a8 - g8)**2"
P = "2*pi*radius*(1 - S)/a9"

[volume]
value = 672.0
formula = "length*width*thickness - thickness*mouth"
exact = "LWT − T(sw + πr²q/u), w = 2r/cos τ, q = |cos λ|, u = sin λ cos τ"
tex = 'LWT - T\left(sw + \frac{\pi r^2 q}{u}\right),\quad w = \frac{2r}{\cos\tau},\ q = |\cos\lambda|,\ u = \sin\lambda\cos\tau'

[area]
value = 672.0
formula = "2*(length*width + width*thickness + thickness*length) - 2*mouth + 2*span*thickness/cosd(tilt) + P*thickness/uz"
exact = "2(LW + WT + TL) − 2(sw + πr²q/u) + 2sT/cos τ + PT/u, P = 4rE(e²), e² = 1 − q², the perimeter of the ellipse of semi-axes r and rq (4r where q = 0), with w, q, u as for the volume"
tex = '2(LW + WT + TL) - 2\left(sw + \frac{\pi r^2 q}{u}\right) + \frac{2sT}{\cos\tau} + \frac{PT}{u},\quad P = 4r\,E\!\left(1 - q^2\right),\ E(m) = \int_0^{\pi/2}\!\sqrt{1 - m\sin^2 t}\;dt'
+++

A plate, the box from (0, −`width`/2, 0) to (`length`, `width`/2, `thickness`), with a slot
punched through it by a drum pushed through it aslant.

The drum is a solid cylinder of radius `radius` lying on its side, its axis along x and `span`
long, its ends flat. It slides without turning along the direction that makes `lean` degrees with
its axis (with +x), the part of that direction square to the axis turned `tilt` degrees from +z
toward +y: along (cos `lean`, sin `lean` · sin `tilt`, sin `lean` · cos `tilt`). The middle of its
axis passes through the middle of the plate, (`length`/2, 0, `thickness`/2). It starts where its
axis is 2.5 · `radius` below the plate's underside and stops where it is 3.5 · `radius` above the
plate's top, so it goes from wholly below the plate to wholly above it. Cut from the plate
everything the drum passes through.

The public instance is `swept/drum-pushed-through-plate`: the plate from (0, −5, 0) to (20, 5, 4),
and the drum of radius 2 about the line y = 0, z = −5 from x = 6 to x = 14, pushed straight up
(`lean` 90, `tilt` 0) by 16. Its numbers are graded as that case is; the case is graded at other
numbers too (SPEC.md, "A parameterized case"), and its implementations read them from
`BREP_BENCH_PARAMS`.

Within the plate, what the drum passes through is its shadow along the push, carried along the
push: the same at every height, and moved by the push from one height to the next. The shadow of
the drum on a level plane is the shadow of one of its flat ends, an ellipse, slid `span` along x.
So the slot has two flat walls, in the planes tangent to the drum along the two lines of its side
where the push runs along the side, 2 · `radius` apart and `span` long; and two ends, each half of
the oblique cylinder a flat end's rim sweeps, which meets the flat walls tangent to them. Square
to the push that cylinder is an ellipse, `radius` by `radius` · |cos `lean`|. Where the push is
square to the drum's axis (`lean` 90) the flat ends slide in their own planes and the slot's ends
are flat: the slot is a prism over a rectangle, leaning with `tilt`. The ranges keep both of the
slot's mouths inside the plate's top and bottom: each mouth reaches `span`/2 + `radius` · |cos
`lean`|/u along x and `radius`/cos `tilt` along y from its middle, u = sin `lean` · cos `tilt`
the push's rise per unit of its length, and the two middles are `thickness`/u apart along the
push.

The volume is the plate's less the mouth's area through the thickness, the mouth a rectangle
`span` by 2 · `radius`/cos `tilt` and the two halves of the flat end's shadow. The area is the
plate's less the two mouths, with the two flat walls, each `span` by `thickness`/cos `tilt`, and
the oblique cylinder's side, its ellipse's perimeter by its length `thickness`/u along the push.
That perimeter is a complete elliptic integral of the second kind, 4 · `radius` · E(sin² `lean`),
and 4 · `radius` where the push is square to the axis.

**As a set:**

$$\bigl([0,L]\times[-\tfrac{W}{2},\tfrac{W}{2}]\times[0,T]\bigr) \setminus \bigl(D \oplus \{\,t\,d : t \in \mathbb{R}\,\}\bigr), \quad D = \bigl\{\,|x - \tfrac{L}{2}| \le \tfrac{s}{2},\ y^2 + (z - \tfrac{T}{2})^2 \le r^2\,\bigr\},\ d = (\cos\lambda,\ \sin\lambda\sin\tau,\ \sin\lambda\cos\tau)$$

with L, W, T, τ, r, λ and s the `length`, `width`, `thickness`, `tilt`, `radius`, `lean` and
`span`: within the plate, the drum's passage from below it to above it is its passage along the
whole line.
