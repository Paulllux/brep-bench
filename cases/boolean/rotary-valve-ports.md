+++
title = "A rotary valve with its two ports just open or just shut"
tags = ["boolean", "union", "cut", "coincident", "cylinder", "parameterized"]

[params]
open_port = {value = 1, range = [0, 1], whole = true, closed = "both"}
shift = {value = 0.001, range = [0.00001, 0.5], closed = "both", draw = {log = [0.00001, 0.5]}}

[let]
w = "pi/3"
phi = "w+(1-2*open_port)*shift"

[volume]
value = 4561.59253301238
formula = "132*(12*pi-3*w)"
exact = "132(12π − 3w), w = π/3"
tex = '132(12\pi-3w),\quad w=\pi/3'

[area]
value = 2698.239458401067
formula = "132*(2*pi+w)+22*(24*pi-6*w)+72+132*min(phi,w)"
exact = "132(2π+w) + 22(24π−6w) + 72 + 132 min(φ,w), φ in radians"
tex = '132(2\pi+w)+22(24\pi-6w)+72+132\min(\phi,w)'
+++

Two concentric sleeves run from $z=0$ to $z=12$. Their radial ranges are 8 to 11 and 11 to 14.
Each sleeve has a window right through its wall between $z=3$ and $z=9$, spanning 60°. Unite the
windowed sleeves, removing the buried common wall.

Measure angles here in radians from +x toward +y. Write $w=\pi/3$. The inner window spans $[0,w]$
and the outer $[\phi,\phi+w]$, with $\phi=w+(1-2m)s$. Here $m$ is `open_port` and $s$ is `shift`
in radians. In the public instance $m=1$ and $s=0.001$, giving a passage of area $66s$ on the
common cylinder. With $m=0$ the two windows miss each other.

**As a set:** Write $S(a,b)=\{a\leq\rho\leq b,0\leq z\leq12\}$ and $W(u)=\{3\leq
z\leq9,u\leq\arg(x+iy)\leq u+w\}$ using angles in $[0,2\pi)$.

$$(S(8,11)\setminus W(0))\cup(S(11,14)\setminus W(\phi)).$$

<details>
<summary>Derivation</summary>

The difference of squared extreme radii is $Q=14^2-8^2=132$. The volume removed is $6wQ/2$,
independent of the rotation. The end annuli and the horizontal window faces together have area
$(2\pi+w)Q$.

The bore and the outside contribute $(8+14)(24\pi-6w)$. The four radial walls contribute
$2\cdot6(14-8)=72$. At radius 11 material is exposed where exactly one window is present. The
angular measure of that symmetric difference is $2\min(\phi,w)$, giving the last
$132\min(\phi,w)$ of area.

</details>
