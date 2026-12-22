+++
title = "A prolate spheroid shelled through the curvature limit at its tips"
tags = ["shell", "offset", "ellipsoid", "singular", "cavity", "parameterized"]

[params]
thickness = {value = 2, range = [0.5, 3.5], closed = "both"}

[boundaries]
tip = {zero = "thickness-1.6", along = "thickness"}

[let]
t = "thickness"
D = 84
U = "min(1,sqrt((100-25*t*t/4)/D))"
W = "sqrt(100-D*U*U)"
q = "sqrt(D)*U/10"
Im2 = "2*(100*U-28*U**3)"
Im1 = "U*W+100*asin(q)/sqrt(D)"
I0 = "2*U"
I1 = "2*asin(q)/sqrt(D)"
I2 = "log((1+q)/(1-q))/(10*sqrt(D))"
I3 = "2*U/(100*W)"
I4 = "(2*U/W**2+I2)/200"
I5 = "(2*U/W**3+2*I3)/300"
J0 = "(Im2-16*I0)/D"
J1 = "(Im1-16*I1)/D"
J2 = "(I0-16*I2)/D"
J3 = "(I1-16*I3)/D"
J4 = "(I2-16*I4)/D"
J5 = "(I3-16*I5)/D"
F = "10*pi*(16*(J0-40*t*J3)-80*t*(J1-40*t*J4)+100*t*t*(J2-40*t*J5))"
S0 = "8*pi*(4+100*asin(sqrt(D)/10)/sqrt(D))"
S = "2*pi*(4*Im1-10*t*I0-160*t*I2+400*t*t*I3)"

[volume]
value = 550.2989825525024
formula = "640*pi/3-F"
exact = "640π/3 − F(t), F(t) = 10π Σ cₙ(Jₙ − 40t Jₙ₊₃) for n = 0,1,2, c = (16,−80t,100t²), J as in the derivation"
tex = '\frac{640\pi}{3}-10\pi\sum_{n=0}^2 c_n(J_n-40tJ_{n+3})'

[area]
value = 567.0667712545484
formula = "S0+S"
exact = "S(0) + S(t), S(t) = 2π(4I₋₁ − 10t I₀ − 160t I₂ + 400t² I₃), I at each offset as in the derivation"
tex = 'S(0)+S(t),\quad S(t)=2\pi(4I_{-1}-10tI_0-160tI_2+400t^2 I_3)'
+++

Shell a solid prolate spheroid inward, leaving it closed. Its center is the origin, its polar
radius 10 along z and its equatorial radius 4. Take the wall thickness $t$ to be `thickness`,
publicly 2.

The cavity consists of the points at least $t$ inside the spheroid. At $t>8/5$ the inward normals
from a whole latitude meet on the axis at each end of the cavity. Trim the offset there, leaving
two pointed ends. Discard the sheets that would fold back past the axis.

**As a set:** With $K=\{(x^2+y^2)/16+z^2/100\leq1\}$,

$$K\setminus(K\ominus B_t).$$

<details>
<summary>Derivation</summary>

Write the meridian as $(4\sqrt{1-u^2},10u)$. Its outward unit normal is
$(10\sqrt{1-u^2},4u)/w(u)$ with $w(u)=\sqrt{100-84u^2}$. Moving inward by $t$ gives

$$\rho=\sqrt{1-u^2}(4-10t/w),\qquad z=u(10-4t/w).$$

Each normal first meets its reflected mate on the axis at distance $4w/10$. Until then the
shifted meridian is ordered in height, since $dz/du=10(1-40t/w^3)$ and $w\geq4$. The surviving
range is $|u|\leq U$ with

$$U=\min\left(1,\sqrt{(100-25t^2/4)/84}\right).$$

Put $W=w(U)$ and $f=\arcsin(\sqrt{84}U/10)$. For $I_n=\int_{-U}^U w(u)^{-n}\,du$, the starting
values are

$$\begin{aligned}
I_{-2}&=2(100U-28U^3), & I_{-1}&=UW+100f/\sqrt{84},\\
I_0&=2U, & I_1&=2f/\sqrt{84},\\
I_2&=\frac{2}{10\sqrt{84}}\operatorname{atanh}(\sqrt{84}U/10).
\end{aligned}$$

Integrating the derivative of $uw^{2-n}$ gives the three remaining terms. Also
$1-u^2=(w^2-16)/84$, so

$$I_n=\frac{2UW^{2-n}+(n-3)I_{n-2}}{100(n-2)}\quad(n=3,4,5),\qquad J_n=\frac{I_{n-2}-16I_n}{84}.$$

Expand $(4-10t/w)^2$ with coefficients $(c_0,c_1,c_2)=(16,-80t,100t^2)$ in powers of $1/w$.
Integrating $\pi\rho^2\,dz$ gives the cavity volume

$$F(t)=10\pi\sum_{n=0}^2 c_n(J_n-40tJ_{n+3}).$$

The shifted arc element is $w(1-40t/w^3)\,du/\sqrt{1-u^2}$. Integrating $2\pi\rho$ against it
gives $S(t)=2\pi(4I_{-1}-10t I_0-160t I_2+400t^2I_3)$. Subtract $F(t)$ from the original
$640\pi/3$ and add the two boundary areas. For $S(0)$ use $U=1$.

</details>
