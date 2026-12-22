+++
title = "Two ball-end bores on opposite faces, just meeting or just missing"
tags = ["boolean", "cut", "sphere", "cylinder", "near-tangent", "parameterized"]

[params]
connected = {value = 1, range = [0, 1], whole = true, closed = "both"}
step = {value = 0.01, range = [0.0001, 2], closed = "both", draw = {log = [0.0001, 2]}}

[let]
g = "8 + (1-2*connected)*step"
length = "(30-g)/2"
cap = "max(0, 5-sqrt(36+g**2)/2)"

[volume]
value = 33747.74036905844
formula = "36000-50*pi*(length+10/3)+2*pi*cap**2*(5-cap/3)"
exact = "36000 − 2πr²(ℓ + 2r/3) + 2πe²(r − e/3), r = 5, ℓ = (30 − g)/2, e = max(0, r − √(36 + g²)/2)"
tex = '36000-2\pi r^2(\ell+2r/3)+2\pi e^2(r-e/3)'

[area]
value = 7448.292904916254
formula = "6600-50*pi+20*pi*(length+5-cap)"
exact = "6600 − 2πr² + 4πr(ℓ + r − e)"
tex = '6600-2\pi r^2+4\pi r(\ell+r-e)'
+++

A block 40 by 30 by 30 centered on the origin, its longest edges parallel to x. Bore down from
the top at $(-3,0)$ and up from the bottom at $(3,0)$. Each bore has radius 5 and a hemispherical
bottom. The centers of the hemispheres are $(-3,0,g/2)$ and $(3,0,-g/2)$ respectively.

Take $g=8+(1-2m)s$, where $m$ is `connected` (0 or 1) and $s$ is `step`. In the public instance
$m=1$, $s=0.01$ and $g=7.99$. The two bores then open into one another through a small circular
throat. With $m=0$ a web separates them.

**As a set:** Let $L$ be the segment from $(-3,0,g/2)$ to $(-3,0,15)$ and $-L$ its reflection in
the origin.

$$([-20,20]\times[-15,15]^2)\setminus((L\oplus B_5)\cup((-L)\oplus B_5)).$$

<details>
<summary>Derivation</summary>

The blank has volume 36000 and area 6600. Each bore removes a cylinder of length $\ell=(30-g)/2$
and a hemisphere of radius $r=5$. Throughout the range $g>r$, so only the two round ends can
overlap.

Their centers are $d=\sqrt{36+g^2}$ apart. The common lens consists of two caps of height
$e=\max(0,r-d/2)$. Each has volume $\pi e^2(r-e/3)$ and curved area $2\pi re$. Restore the
twice-subtracted lens once. On the boundary remove both mouth disks, add two cylindrical walls
and two hemispheres, then remove the two hidden caps. When $d<2r$ the throat radius is
$\sqrt{r^2-d^2/4}$.

</details>
