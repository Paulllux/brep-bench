+++
title = "A catenoid thickened half a unit along both normals"
tags = ["thicken", "catenoid", "revolution", "offset", "saddle"]

[volume]
value = 282.03931358595685
exact = "S + K/12, S = 32π(1 + sinh(2)/2), K = −4π tanh(1)"
tex = 'S+K/12,\quad S=32\pi(1+\sinh(2)/2),\quad K=-4\pi\tanh(1)'

[area]
value = 638.4521616111396
exact = "2S + K/2 + 16π cosh(1)"
tex = '2S+K/2+16\pi\cosh(1)'
+++

Turn the meridian $\rho=4\cosh u,\ z=4u$, $-1\leq u\leq1$, once about z. Thicken the resulting
sheet by $1/2$ on each side, measured along its unit normals. Close the two rims by the straight
normal segments at the ends of the sheet. Each rim is a conical frustum.

The meridian of the solid is the image of $-1\leq u\leq1,\ -1/2\leq s\leq1/2$ under

$$(\rho,z)=(4\cosh u+s/\cosh u,\ 4u-s\tanh u).$$

<details>
<summary>Derivation</summary>

The middle surface has area element $16\cosh^2u\,du\,d\phi$ and principal curvatures
$\pm1/(4\cosh^2u)$. Its area and integrated Gaussian curvature are

$$S=32\pi\int_{-1}^1\cosh^2u\,du=32\pi(1+\sinh(2)/2),\qquad K=-2\pi\int_{-1}^1\frac{du}{\cosh^2u}=-4\pi\tanh(1).$$

At distance $s$ the two principal stretches multiply to $1-s^2/(16\cosh^4u)$. The shifted
meridian stays increasing in height and clear of the axis. Its area is $S+s^2K$. Integration from
$-1/2$ to $1/2$ gives volume $S+K/12$. Both skins give $2S+K/2$. Each rim has slant length 1 and
mean radius $4\cosh(1)$.

</details>
