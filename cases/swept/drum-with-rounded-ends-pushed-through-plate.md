+++
title = "A slot punched by a drum with some of its ends rounded"
tags = ["swept", "solid-sweep", "slide", "cylinder", "closed-characteristic", "boolean", "cut", "oblique", "parameterized"]
origin = "swept/drum-pushed-through-plate, stated over its eight numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# Angles are in degrees. `rounded` is a whole number: how many of the drum's two ends have their
# rims rounded, the one at +x first. `flat` is the radius of the flat left in the middle of a
# rounded end, so that the round's radius is `radius` − `flat`, and at 0, where a secret instance
# often has it, a rounded end is a hemisphere. The ranges keep the slot's two mouths inside the
# plate's top and bottom, and the drum's side longer than nothing between its rounds (`radius`
# under half of `length`, so that there is such a `span` at any numbers before it).
[params]
length = {value = 20, range = [0, 400], closed = "high", draw = {log = [10, 150]}}
width = {value = 10, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
thickness = {value = 4, range = [0, 100], closed = "high", draw = {log = [1.5, 30]}}
tilt = {value = 0, range = ["-min(45, 0.8*degrees(atan(width/thickness)))", "min(45, 0.8*degrees(atan(width/thickness)))"]}
radius = {value = 2, range = [0, "min(length, (width - thickness*abs(tand(tilt)))*cosd(tilt))/2"], draw = {uniform = ["0.05*min(length, (width - thickness*abs(tand(tilt)))*cosd(tilt))", "0.45*min(length, (width - thickness*abs(tand(tilt)))*cosd(tilt))"]}}
rounded = {value = 0, range = [0, 2], closed = "both", whole = true}
flat = {value = 0, range = [0, "radius"], closed = "low", keep = 0.4, draw = {uniform = [0, "0.9*radius"]}}
span = {value = 8, range = ["rounded*(radius - flat)", "length"], draw = {uniform = ["0.9*rounded*(radius - flat) + 0.1*length", "0.1*rounded*(radius - flat) + 0.9*length"]}}

# where a round's radius is half the drum's, as the flat's is: a round is a quarter of the tube of
# a torus about the drum's axis, the tube's circle centered `flat` from the axis. With a wider
# flat that is a ring torus; with a narrower one a torus whose tube crosses its own axis, of
# which the round is the outer part; and here the tube touches the axis. With one end rounded and
# with both
[boundaries]
horn_at_one_end = {zero = "2*flat - radius", along = "flat", from = {rounded = 1}}
horn_at_both_ends = {zero = "2*flat - radius", along = "flat", from = {rounded = 2}}

# rho the radius a rounded end's rim is rounded to; S the area and P the perimeter of the drum's
# outline seen along the push, its meridian: the rectangle `span` by 2 · `radius` with both
# corners of each rounded end rounded to rho
[let]
rho = "radius - flat"
S = "2*radius*span - rounded*(2 - pi/2)*rho**2"
P = "2*span + 4*radius - rounded*(4 - pi)*rho"

[volume]
value = 672.0
formula = "length*width*thickness - thickness*S/cosd(tilt)"
exact = "LWT − TS/cos τ, S = 2rs − k(2 − π/2)ρ², ρ = r − f"
tex = 'LWT - \frac{TS}{\cos\tau},\quad S = 2rs - k\left(2 - \tfrac{\pi}{2}\right)\rho^2,\ \rho = r - f'

[area]
value = 672.0
formula = "2*(length*width + width*thickness + thickness*length) - 2*S/cosd(tilt) + P*thickness/cosd(tilt)"
exact = "2(LW + WT + TL) − 2S/cos τ + PT/cos τ, P = 2s + 4r − k(4 − π)ρ, with S and ρ as for the volume"
tex = '2(LW + WT + TL) - \frac{2S}{\cos\tau} + \frac{PT}{\cos\tau},\quad P = 2s + 4r - k(4 - \pi)\rho'
+++

A plate, the box from (0, −`width`/2, 0) to (`length`, `width`/2, `thickness`), with a slot
punched through it by a drum, some of whose ends are rounded, pushed through it.

The drum is a solid cylinder of radius `radius` lying on its side, its axis along x and `span`
long from end to end. `rounded` of its two ends have their rims rounded: none (a plain drum, both
ends flat with sharp rims), the end at +x alone, or both. A rounded end keeps a flat disk of
radius `flat` about the axis, and the rim around it is rounded to radius `radius` − `flat`: the
round is tangent to that disk along its circle, and to the drum's side along the circle
`radius` − `flat` short of the end. It is a quarter of the tube of a torus about the drum's axis,
the tube's circle centered `flat` from the axis: a ring torus where `flat` is more than half of
`radius`, and where it is less a torus whose tube crosses its own axis, the round the outer part
of it. With `flat` 0 nothing flat is left of a rounded end, which is a hemisphere. An end not
rounded is flat right across, whatever `flat` is.

The drum slides without turning along (0, sin `tilt`, cos `tilt`), the direction `tilt` degrees
from +z toward +y, square to its axis. The middle of its axis, halfway between its ends, passes
through the middle of the plate, (`length`/2, 0, `thickness`/2). It starts where its axis is
2.5 · `radius` below the plate's underside and stops where it is 3.5 · `radius` above the plate's
top, so it goes from wholly below the plate to wholly above it. Cut from the plate everything the
drum passes through.

The public instance is `swept/drum-pushed-through-plate`: the plate from (0, −5, 0) to (20, 5, 4),
and the drum of radius 2 about the line y = 0, z = −5 from x = 6 to x = 14, neither end rounded
(`rounded` 0, so that `flat` says nothing), pushed straight up (`tilt` 0) by 16. Its numbers are
graded as that case is; the case is graded at other numbers too (SPEC.md, "A parameterized
case"), and its implementations read them from `BREP_BENCH_PARAMS`. `rounded` is a whole number,
from 0 to 2, given as any number is.

Within the plate, what the drum passes through is its shadow along the push, carried along the
push: the same at every height, and moved by the push from one height to the next. The drum is a
body of revolution, and the push is square to its axis: seen along the push each of its round
sections is a line as long as the section is wide, so its outline is its meridian, the rectangle
`span` by 2 · `radius` with both corners of each rounded end rounded to `radius` − `flat`. The
slot is the oblique prism over that outline, leaning with `tilt`. Its two long walls are flat, in
the planes tangent to the drum's side along the two lines where the push runs along it. A flat
end, or the flat left of a rounded one, slides in its own plane and leaves a flat wall across the
slot's end; and each round leaves two quarters of a round cylinder of radius `radius` − `flat`
about a line along the push, tangent to the walls either side of it, which a hemisphere joins
into one half cylinder with no flat between. The ranges keep both of the slot's mouths inside the
plate's top and bottom: each mouth reaches `span`/2 along x and `radius`/cos `tilt` along y from
its middle, and the two middles are `thickness` · tan `tilt` apart along y. They keep `span` more
than the rounds take of the drum's length, a round's radius for each rounded end, so that its
side is there at any numbers.

The outline's area S is the rectangle's less (1 − π/4)(`radius` − `flat`)² for each rounded
corner, and its perimeter P the rectangle's less (2 − π/2)(`radius` − `flat`) for each. The
outline is square to the push, so each mouth, its shadow on a level plane, is S/cos `tilt`, and
the slot is `thickness`/cos `tilt` long along the push. The volume is the plate's less a mouth's
area through the thickness, and the area is the plate's less the two mouths, with the slot's
walls, P by `thickness`/cos `tilt`.

**As a set:**

$$\bigl([0,L]\times[-\tfrac{W}{2},\tfrac{W}{2}]\times[0,T]\bigr) \setminus \bigl(D \oplus \{\,t\,d : t \in \mathbb{R}\,\}\bigr), \quad D = \Bigl\{\,|x - \tfrac{L}{2}| \le \tfrac{s}{2},\ \sqrt{y^2 + (z - \tfrac{T}{2})^2} \le f + \sqrt{\rho^2 - \max(0,\ \rho - e)^2}\,\Bigr\},\ d = (0,\ \sin\tau,\ \cos\tau)$$

with L, W, T, τ, r, k, f and s the `length`, `width`, `thickness`, `tilt`, `radius`, `rounded`,
`flat` and `span`, ρ = r − f, and e how far the point is, along x, from the drum's nearest rounded
end: e = L/2 + s/2 − x where k = 1, e = s/2 − |x − L/2| where k = 2, and e = ρ where k = 0, no
end rounded. Within the plate, the drum's passage from below it to above it is its passage along
the whole line.
