+++
title = "A variable rolling-ball round on a hollow spherical octant"
tags = ["fillet", "variable-radius", "cone", "sphere", "rolling-ball"]

[volume]
value = 249.80520325878905
exact = "168Ω, Ω = π − √3 β, β = acos(1/√3)"
tex = '168\Omega,\quad\Omega=\pi-\sqrt3\,\beta,\quad\beta=\arccos(1/\sqrt3)'

[area]
value = 234.21401532551496
exact = "68Ω + 30P, P = 3π/2 − 2 atan(1/√2) + β"
tex = '68\Omega+30P,\quad P=3\pi/2-2\arctan(1/\sqrt2)+\beta'
+++

Take the positive octant of the spherical wall $2\leq\|p\|\leq8$. Round the radial edge along +z
between the planes $x=0$ and $y=0$. The rolling ball has center $\lambda c$ and radius
$\lambda/2$ for every $\lambda>0$, with $c=(1/2,1/2,1/\sqrt2)$. Run the round out to both
spheres, keeping the spherical ends sharp.

To specify which part of the cone survives, work first on the unit sphere. Replace the corner at
the north pole by the short arc of $c\cdot p=\sqrt3/2$ between its tangencies with the two
bounding meridians. Remove the region between that arc and the pole. Take all radial copies of
the remaining spherical patch from radius 2 through 8.

<details>
<summary>Derivation</summary>

The rolling balls generate a cone of half angle $\alpha=\pi/6$ about $c$. Join the pole $N$, $c$
and one tangency $T$ by great-circle arcs. Triangle $NcT$ has angles $\pi/4,\beta,\pi/2$,
respectively. Since $Nc=\pi/4$ and $cT=\alpha$, the spherical right triangle gives

$$NT=\delta=\arctan(1/\sqrt2),\qquad \cos\beta=1/\sqrt3.$$

The two triangles have total area $2(\beta-\pi/4)$. Subtract the small-circle sector of area
$2\beta(1-\cos\alpha)$ to find the removed corner. What remains of the octant has solid angle
$\Omega=\pi-2\beta\cos\alpha$. Its perimeter is $P=3\pi/2-2\delta+2\beta\sin\alpha$.

Integrating $r^2\Omega$ from 2 to 8 gives $168\Omega$. The spherical ends give $68\Omega$ and
integrating $rP$ gives the remaining $30P$.

</details>
