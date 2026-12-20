+++
title = "A block with a blind bore, shrunk"
tags = ["offset", "shrink", "analytic", "torus", "vanishing-face", "parameterized"]
origin = "offset/blind-bored-block-grown turned inward: the same block and bore, shrunk"

# the case's numbers, in order: each its public value and its range, whose bounds are formulas of
# the numbers before it; and how a secret instance draws it (SPEC.md, "A parameterized case").
# The shrink stops short of a quarter of the block's narrower side less half its round, and of half
# its height, so that there is room for a bore; the bore's mouth, widened by the shrink, stays in
# the flat of the top, and its floor, lowered by it, above the flat of the bottom.
[params]
length = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
width = {value = 20, range = [0, 200], closed = "high", draw = {log = [5, 80]}}
height = {value = 10, range = [0, 100], closed = "high", draw = {log = [2.5, 40]}}
fillet = {value = 0, range = [0, "min(length, width, height)/2"], closed = "low", keep = 0.5}
shrink = {value = 1, range = [0, "min(min(length, width)/4 - fillet/2, height/2)"]}
diameter = {value = 6, range = [0, "min(length, width) - 2*max(fillet, shrink) - 2*shrink"]}
depth = {value = 7, range = [0, "height - 2*shrink"]}

# where the solid's make-up changes: the block's rounds shrunk away to sharp edges, and the bore's
# floor lowered so far that its rounded rim reaches the shrunk top, the bore's straight wall gone
[boundaries]
sharp = {zero = "shrink - fillet", along = "shrink", from = {fillet = "min(length, width, height)/8"}}
level = {zero = "depth - shrink", along = "depth"}

[let]
r = "diameter/2"
s = "max(fillet - shrink, 0)"
a = "length - 2*max(fillet, shrink)"
b = "width - 2*max(fillet, shrink)"
c = "height - 2*max(fillet, shrink)"
m = "min(depth, shrink)"
e = "shrink - m"
phi = "acos(e/shrink)"
rho = "r + shrink*sin(phi)"
I1 = "pi*shrink**2/4 - (e*sqrt(shrink**2 - e**2) + shrink**2*asin(e/shrink))/2"
I2 = "shrink**2*m - (shrink**3 - e**3)/3"
V0 = "a*b*c + 2*s*(a*b + b*c + c*a) + pi*s**2*(a + b + c) + 4*pi*s**3/3"
A0 = "2*(a*b + b*c + c*a) + 2*pi*s*(a + b + c) + 4*pi*s**2"

[volume]
value = 2245.2339696690447
formula = "V0 - pi*(r**2*m + 2*r*I1 + I2) - pi*(r + shrink)**2*(depth - m)"
exact = "V₀ − π(r²m + 2r·I₁ + I₂) − π(r + t)²(h − m), V₀ = abc + 2(ab + bc + ca)s + π(a + b + c)s² + 4πs³/3, a = L − 2max(f, t), b = W − 2max(f, t), c = H − 2max(f, t), s = max(f − t, 0), r = D/2, m = min(h, t), e = t − m, I₁ = πt²/4 − (e√(t² − e²) + t²asin(e/t))/2, I₂ = t²m − (t³ − e³)/3"
tex = 'V_0 - \pi\left(r^2 m + 2rI_1 + I_2\right) - \pi(r + t)^2(h - m),\quad V_0 = abc + 2(ab + bc + ca)s + \pi(a + b + c)s^2 + \tfrac{4}{3}\pi s^3,\quad s = \max(f - t, 0),\ m = \min(h, t),\ e = t - m,\ I_1 = \tfrac{\pi t^2}{4} - \tfrac{1}{2}\left(e\sqrt{t^2 - e^2} + t^2\arcsin\tfrac{e}{t}\right),\ I_2 = t^2 m - \tfrac{t^3 - e^3}{3}'

[area]
value = 1388.697297307629
formula = "A0 - pi*rho**2 + pi*r**2 + 2*pi*shrink*(r*phi + shrink*(1 - cos(phi))) + 2*pi*(r + shrink)*(depth - m)"
exact = "A₀ − πρ² + πr² + 2πt(rφ + t(1 − cos φ)) + 2π(r + t)(h − m), A₀ = 2(ab + bc + ca) + 2π(a + b + c)s + 4πs², φ = acos(e/t), ρ = r + t sin φ, with a, b, c, s, r, m, e as for the volume"
tex = 'A_0 - \pi\rho^2 + \pi r^2 + 2\pi t\left(r\varphi + t(1 - \cos\varphi)\right) + 2\pi(r + t)(h - m),\quad A_0 = 2(ab + bc + ca) + 2\pi(a + b + c)s + 4\pi s^2,\quad \varphi = \arccos\tfrac{e}{t},\ \rho = r + t\sin\varphi'
+++

A block `length` × `width` × `height`, from (−length/2, −width/2, 0) to (length/2, width/2,
height), its twelve edges rounded to radius `fillet`, with a blind bore of diameter `diameter`
down its z axis from the top, `depth` deep, to a flat floor. Shrink it by `shrink`: the solid of
every point at least `shrink` inside the bored block.

The case is `offset/blind-bored-block-grown` turned the other way. Its implementations read their
numbers from `BREP_BENCH_PARAMS` (SPEC.md, "A parameterized case"); its public instance is the
grown case's block, unrounded, bored 6 across and 7 deep, shrunk by 1.

Shrinking the bored block is shrinking the block and widening the bore: a point is at least
`shrink` inside the bored block where it is at least `shrink` inside the block and at least
`shrink` from the bore. So, with t the shrink:

- **The block** shrinks to its core, `length` − 2·`fillet` and so on, grown by `fillet` − t: a
  block with its edges rounded to `fillet` − t, while t is less than `fillet`. Once t reaches
  `fillet` its rounds are gone, and it is the block `length` − 2t × `width` − 2t × `height` − 2t
  with sharp edges.
- **The bore** widens to every point within t of it: its wall moves out to radius `diameter`/2 +
  t, its floor down by t, and the edge round its floor, where the bore's wall meets its floor
  inside the block, becomes a round of radius t (a quarter of a torus about the z axis), joining
  the widened wall to the lowered floor, still of radius `diameter`/2. The bore's mouth, a sharp
  convex edge of the block, stays sharp: the shrunk block's top, `shrink` lower, meets the widened
  wall square.

The widened bore is still `depth` deep below the shrunk top. While `depth` is more than t, its
wall runs straight from the top down to its rounded rim. At `depth` = t the straight wall is gone
and the rim's torus meets the top along its equator, radius `diameter`/2 + t, square; with
`depth` less than t the top cuts the torus below its equator, so the mouth is narrower than
`diameter`/2 + t, and the top meets the torus at a slant. The numbers' ranges keep the widened
mouth inside the flat of the shrunk top, and the lowered floor above the flat of its bottom, so
that the bore and the block's rounds never meet.

**As a set:**

$$\{\,p : \operatorname{dist}(p, \mathbb{R}^3 \setminus S) \ge t\,\},\quad S = B_f \setminus \{\,x^2 + y^2 < r^2,\ z > H - h\,\}$$

with B_f the block with its edges rounded to f = `fillet`, r = `diameter`/2, h = `depth`, H =
`height` and t = `shrink`.
