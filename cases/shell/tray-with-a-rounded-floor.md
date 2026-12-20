+++
title = "A tray rounded at its floor and its corners, shelled thinner or thicker than its rounds"
tags = ["shell", "inward", "round", "torus", "sphere", "vanishing-face", "parameterized"]
origin = "shell/rounded-tray, its floor's edges rounded too, stated over its five numbers"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The round leaves every face some flat; the wall leaves a cavity.
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 14, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
round = {value = 2, range = [0, "min(length/2, width/2, height)"]}
thickness = {value = 1, range = [0, "min(length/2, width/2, height)"]}

# where the cavity's rounds vanish: the wall as thick as the round, the inside's quarter cylinders
# and eighth balls shrunk to sharp edges and corners
[boundaries]
sharp = {zero = "thickness - round", along = "thickness", from = {round = "min(length/2, width/2, height)/3"}}

[let]
a = "length - 2*round"
b = "width - 2*round"
m = "max(round, thickness)"
s = "max(round - thickness, 0)"
p = "length - 2*m"
q = "width - 2*m"
Vo = "a*b*round + pi*round**2*(a + b)/2 + 2*pi*round**3/3 + (a*b + 2*round*(a + b) + pi*round**2)*(height - round)"
Vi = "p*q*s + pi*s**2*(p + q)/2 + 2*pi*s**3/3 + (p*q + 2*s*(p + q) + pi*s**2)*(height - m)"
Ao = "a*b + pi*round*(a + b) + 2*pi*round**2 + (2*(a + b) + 2*pi*round)*(height - round)"
Ai = "p*q + pi*s*(p + q) + 2*pi*s**2 + (2*(p + q) + 2*pi*s)*(height - m)"
To = "a*b + 2*round*(a + b) + pi*round**2"
Ti = "p*q + 2*s*(p + q) + pi*s**2"

[volume]
value = 788.5811028929095
formula = "Vo - Vi"
exact = "V(r; a, b, r) − V(s; p, q, m), V(ρ; a, b, z₀) = abρ + πρ²(a + b)/2 + 2πρ³/3 + (ab + 2ρ(a + b) + πρ²)(H − z₀), a = L − 2r, b = W − 2r, m = max(r, t), s = max(r − t, 0), p = L − 2m, q = W − 2m"
tex = 'V(r; a, b, r) - V(s; p, q, m),\quad V(\rho; a, b, z_0) = ab\rho + \tfrac{\pi}{2}\rho^2(a + b) + \tfrac{2}{3}\pi\rho^3 + \left(ab + 2\rho(a + b) + \pi\rho^2\right)(H - z_0)'

[area]
value = 1640.6813788489812
formula = "Ao + Ai + To - Ti"
exact = "S(r; a, b, r) + S(s; p, q, m) + T(r; a, b) − T(s; p, q): S(ρ; a, b, z₀) = ab + πρ(a + b) + 2πρ² + (2(a + b) + 2πρ)(H − z₀) a skin's floor, rounds and walls, T(ρ; a, b) = ab + 2ρ(a + b) + πρ² its outline at the top, the rim the outline of the outside less that of the inside"
tex = 'S(r; a, b, r) + S(s; p, q, m) + T(r; a, b) - T(s; p, q),\quad S(\rho; a, b, z_0) = ab + \pi\rho(a + b) + 2\pi\rho^2 + \left(2(a + b) + 2\pi\rho\right)(H - z_0),\quad T(\rho; a, b) = ab + 2\rho(a + b) + \pi\rho^2'
+++

A block `length` × `width` × `height` between the origin and (`length`, `width`, `height`), its
four upright edges and the four edges of its floor, z = 0, rounded to radius `round`; the four
edges of its top are left sharp. Shell it inward to a wall `thickness` thick, open at its top face,
z = `height`: the outside of the wall is the block's other faces, its rounds among them, unmoved,
and the inside is each of them moved `thickness` inward along its normal. The moved faces are
extended or trimmed where they meet one another, and run on up to the plane of the opening, where
the wall ends in a flat rim.

The case is `shell/rounded-tray` with the floor's edges rounded as well, so that each of the
tray's four bottom corners is an eighth of a ball where three rounds meet. Its implementations
read their numbers from `BREP_BENCH_PARAMS` (SPEC.md, "A parameterized case"); its public instance
is that tray's block, 20 × 14 × 10, rounded to 2, its wall 1 thick.

The rounded block is every point within `round` of its core, the upright prism over the rectangle
from (`round`, `round`) to (`length` − `round`, `width` − `round`) standing from z = `round` up
past the top, cut off at the top. So with t the thickness, while t is less than `round` the cavity
is every point within `round` − t of the same core, cut off at the top: the same tray inside,
its rounds `round` − t, concentric with the outside's, and its floor at z = t. At t = `round` the
inside's rounds are gone: its upright edges and the edges of its floor are sharp, and its bottom
corners are points. Past that the cavity is the box from (t, t, t) to (`length` − t, `width` − t,
`height`), square-edged, inside a wall that is round outside and sharp inside.

The rim is the top's outline, the rectangle `length` × `width` with its corners rounded to
`round`, less the cavity's, the rectangle `length` − 2t × `width` − 2t with its corners rounded to
`round` − t (sharp once t reaches `round`).

**As a set:**

$$\{\,p : \operatorname{dist}(p, C) \le r,\ z \le H\,\} \setminus \{\,p : \operatorname{dist}(p, C_t) \le \max(r - t, 0),\ z \le H\,\}$$

with C = [r, L − r] × [r, W − r] × [r, ∞), C_t = [m, L − m] × [m, W − m] × [m, ∞), m =
max(r, t), and L, W, H, r and t the `length`, `width`, `height`, `round` and `thickness`.
