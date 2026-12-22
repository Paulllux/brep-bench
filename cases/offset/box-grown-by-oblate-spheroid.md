+++
title = "A box grown by an oblate spheroid"
tags = ["offset", "minkowski-sum", "ellipsoid", "corner", "blend"]

[volume]
value = 2057.761011528471
exact = "1464 + 189π"
tex = '1464+189\pi'

[area]
value = 892.5573087654469
exact = "392 + 240E(5/9) + 30π + 18π(1 + (4/9) atanh(e)/e), e = √5/3, E in parameter convention"
tex = '392+240E(5/9)+30\pi+18\pi\left(1+\frac{4\operatorname{atanh}e}{9e}\right),\quad e=\sqrt5/3'
+++

Grow a box of sides 12, 8 and 5 along x, y and z, centered on the origin, by a solid oblate
spheroid. Its semiaxes along x, y and z are 3, 3 and 2. The result is the union of the translated
spheroids centered at every point of the box, all with the same orientation.

**As a set:**

$$([-6,6]\times[-4,4]\times[-5/2,5/2])\oplus\{(x^2+y^2)/9+z^2/4\leq1\}.$$

<details>
<summary>Derivation</summary>

Group points by the nearest point of the box. The box and the six slabs on its faces give volume
$480+2(12\cdot8\cdot2+20\cdot5\cdot3)=1464$. Each family of four parallel edges contributes one
cylinder, elliptical for the horizontal edges. These add $\pi(20\cdot6+5\cdot9)=165\pi$. The
eight corners give a whole spheroid of volume $24\pi$.

The planes have area $2(96+60+40)=392$. The vertical edges give $30\pi$. The horizontal edges
contribute 20 times the perimeter $12E(5/9)$ of an ellipse with semiaxes 3 and 2. Here the
argument of the complete elliptic integral is the parameter

$$E(m)=\int_0^{\pi/2}\sqrt{1-m\sin^2u}\,du.$$

On the spheroid put $z=2u$ and $\rho=3\sqrt{1-u^2}$. The corner area is

$$6\pi\int_{-1}^1\sqrt{4+5u^2}\,du=18\pi\left(1+\frac{4}{9e}\operatorname{atanh}e\right),\qquad e=\sqrt5/3.$$

</details>
