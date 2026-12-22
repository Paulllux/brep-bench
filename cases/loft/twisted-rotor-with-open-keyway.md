+++
title = "A rotor twisted through three quarters of a turn with an open keyway and a bore"
tags = ["loft", "twist", "helix", "concave", "hole"]

[volume]
value = 514.3008881569225
exact = "12(46 − π)"
tex = '12(46-\pi)'

[area]
value = 621.4361742704834
exact = "2(46 − π) + 12(2π + 4G(4) + 6G(3) − 2G(2)), G(x) = (x√(1+k²x²) + asinh(kx)/k)/2, k = π/8"
tex = '2(46-\pi)+12[2\pi+4G(4)+6G(3)-2G(2)]'
+++

At $z=0$ take the polygon through these vertices in order, closing back to the first,

$$(-4,-3),\ (4,-3),\ (4,3),\ (1,3),\ (1,2),\ (-1,2),\ (-1,3),\ (-4,3).$$

Remove the disk of radius 1 about the origin. At every height $0\leq z\leq12$ use this whole
section turned about +z by $22.5^\circ z$, from +x toward +y. The open notch winds through 270°.
The bore stays cylindrical. Cap both ends with the respective sections.

**As a set:** Writing $P$ for the polygonal region with the disk removed,

$$\{(x,y,z):0\leq z\leq12,\ R_z(-\pi z/8)(x,y)\in P\}.$$

The rotation in the formula is in radians.

<details>
<summary>Derivation</summary>

The section has area $8\cdot6-2\cdot1-\pi=46-\pi$ throughout. The two caps contribute twice that
area, and the bore contributes $24\pi$.

Let a straight edge have starting point $p$, unit direction $e$ and length $\ell$. Put $u=p\cdot
e$ and $k=\pi/8$ radians per unit height. A point on the twisted edge has horizontal coordinates
$R_z(kz)(p+se)$ at height $z$. The cross product of the two parameter derivatives has length
$\sqrt{1+k^2(u+s)^2}$. Thus the area of its sheet is $12[G(u+\ell)-G(u)]$, where

$$G(x)=\tfrac12\left(x\sqrt{1+k^2x^2}+\frac{\operatorname{arsinh}(kx)}{k}\right).$$

The horizontal edges together cover the projected interval $[-4,4]$ twice, giving $4G(4)$. The
two outside upright edges of the plan give $4G(3)$ and the two inside the notch give
$2[G(3)-G(2)]$. Add the caps and bore.

</details>
