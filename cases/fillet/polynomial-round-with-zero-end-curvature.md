+++
title = "An edge blended to zero curvature at both ends of its section"
tags = ["fillet", "blend", "spline", "polynomial", "g2"]

[volume]
value = 475.6636363636364
exact = "6B, B = 80 − 9(53/660) = 17441/220"
tex = '6B,\quad B=80-9\cdot\frac{53}{660}=\frac{17441}{220}'

[area]
value = 369.925974025974
exact = "2B + 6P, P = 36 − 27/35"
tex = '2B+6(36-27/35)'
+++

On the block $[0,10]\times[0,8]\times[0,6]$, blend the upright edge at $(10,0)$ over its full
height. In each horizontal section replace the corner by the curve

$$\begin{aligned}
X(t)&=t-\tfrac95t^5+2t^6-\tfrac47t^7,\qquad Y(t)=2t^3-t^4,\\
(x,y)&=(10-3X(1)+3X(t),\,3Y(t)),\qquad 0\leq t\leq1.
\end{aligned}$$

The curve goes from the bottom edge of the rectangle to its right edge. Keep the side containing
$(0,8)$. The section is constant along z and the two ends remain plane.

<details>
<summary>Derivation</summary>

With $v=3t^2-2t^3$ the derivative pair is $(1-v^2,2v)$. Its direction turns from +x to +y, with
zero curvature at both ends since $v'$ vanishes there. Its speed before scaling is $1+v^2$. Put
$a=X(1)=22/35$.

The corner area removed before scaling is the integral of height against horizontal displacement,

$$\int_0^1(2t^3-t^4)[1-(3t^2-2t^3)^2]\,dt=\frac{53}{660}.$$

The new arc has length $3(2-a)$ since $1+v^2=2-X'$. It replaces lengths $3a$ and 3. Thus
$B=80-9(53/660)$ and $P=36+3(2-a-a-1)$. The volume is $6B$ and the area $2B+6P$.

</details>
