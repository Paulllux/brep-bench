+++
title = "A closed circular pipe tied in a trefoil knot"
tags = ["sweep", "pipe", "knot", "periodic", "rational-curve"]

[volume]
value = 594.228874254911
exact = "πL = 5π²√145"
tex = '5\pi^2\sqrt{145}'

[area]
value = 1188.457748509822
exact = "2πL = 10π²√145"
tex = '10\pi^2\sqrt{145}'
+++

Sweep a filled disk of radius 1 along the following closed centerline, keeping its center on the
curve and its plane normal to the tangent. The parameter $t$ is in radians.

$$C(t)=10\,\frac{(4\cos(2t),\,4\sin(2t),\,3\cos(3t))}{5-3\sin(3t)},\qquad 0\leq t\leq2\pi.$$

Close the sweep across the join at $t=0$ with no end disks. The centerline is a trefoil. Its
three coordinates are rational functions of $\tan(t/2)$ on intervals where that parameter is
finite.

**As a set:**

$$\{p:d(p,C)\leq1\}.$$

<details>
<summary>Derivation</summary>

Differentiating and using $\sin^2 u+\cos^2 u=1$ gives speed $10\sqrt{145}/(5-3\sin(3t))$. The
three periods give the same integral as one period with argument $t$. Thus

$$L=10\sqrt{145}\int_0^{2\pi}\frac{dt}{5-3\sin t}=\frac{20\pi\sqrt{145}}{\sqrt{25-9}}=5\pi\sqrt{145}.$$

For a nonoverlapping tube of radius 1 the normal disk area and its circumference multiply the
length. The curvature term in the sweep Jacobian integrates to zero by symmetry, giving $\pi L$
and $2\pi L$.

**Why the tube fits.** The normal tube can first fail at a center of curvature or at half the
length of a chord perpendicular to the curve at both ends. Both limits exceed 1 here.

For the local bound write $C=10X/(1-w)$ where $(X,w)=(4\cos(2t),4\sin(2t),3\cos(3t),3\sin(3t))/5$
and $v=\sqrt{145}/5$. Then $\|C'\|=10v/(1-w)$ and the unit tangent is $(X'+Cw'/10)/v$. Using
$\|X''\|\leq3v$, $\|C\|\leq20$, $|w'|\leq1.8$, $|w''|\leq5.4$ and $0.4\leq1-w\leq1.6$ bounds the
curvature by

$$\frac{1.6}{10v}\left(3+\frac{1.8}{0.4}+\frac{2\cdot5.4}{v}\right)<0.8.$$

For the other bound take the shorter parameter separation $0<s\leq\pi$. Put $D(t)=5-3\sin(3t)$.
Direct subtraction gives

$$\|C(t+s)-C(t)\|=20\sqrt{\frac{16\sin^2 s+9\sin^2(3s/2)}{D(t)D(t+s)}}.$$

The denominator under the root is at most 64. For $\pi/12\leq s\leq11\pi/12$ the first sine term
alone gives distance greater than 2. For larger $s$ the second does. For smaller $s$ the
logarithmic derivative in $s$ of the square root of the numerator is at least $1.5\cot(\pi/8)$,
whereas that of the square root of the denominator is at most $9/4$. The distance is then
strictly increasing, ruling out a perpendicular chord at that end.

</details>
