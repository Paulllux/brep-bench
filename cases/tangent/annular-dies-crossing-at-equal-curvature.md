+++
title = "Two annular dies crossing at a circle of equal curvature"
tags = ["tangent", "boolean", "union", "revolution", "spline", "high-order"]

[volume]
value = 84.6135621366851
exact = "16π(8/5 + 1/12) = 404π/15"
tex = '16\pi(8/5+1/12)=404\pi/15'

[area]
value = 234.5722514680379
exact = "16π(4/5 + 2 + 2/3 + 6/5) = 224π/3"
tex = '16\pi(4/5+2+2/3+6/5)=224\pi/3'
+++

Two annular solids of revolution about z have flat bases at $z=0$. Their top meridians, one for
each sign, are

$$\rho=4+t-t^5/5,\qquad z=2\pm2t^3/3,\qquad -1\leq t\leq1.$$

Close each profile to the base at both ends along vertical lines. Unite the solids. The minus
sign gives the exposed top for $t<0$ and the plus sign for $t>0$. The profiles agree through
second order at $\rho=4$, where they cross.

<details>
<summary>Derivation</summary>

The radius increases from $4-u$ to $4+u$ with $u=4/5$. The upper height is $2+2|t|^3/3$. In the
integral of $2\pi\rho z\,d\rho$ the odd part of $\rho$ cancels, leaving

$$V=16\pi\int_0^1(2+2t^3/3)(1-t^4)\,dt=16\pi(8/5+1/12).$$

The meridian speed is $\sqrt{(1-t^4)^2+4t^4}=1+t^4$. The same symmetry gives top area
$16\pi\int_0^1(1+t^4)\,dt=16\pi(6/5)$. Add the base annulus of area $16\pi u$ and the two
cylindrical walls, both of height $8/3$ and combined circumference $16\pi$.

</details>
