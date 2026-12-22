+++
title = "An annular sector screwed into its own path"
tags = ["swept", "solid-sweep", "screw", "helicoid", "self-overlap"]

[volume]
value = 718.4829019198218
exact = "21M/2, M = 2π(5 + 3π) − (3π/2)²"
tex = '21M/2,\quad M=2\pi(5+3\pi)-(3\pi/2)^2'

[area]
value = 643.4121677171734
exact = "7M + 21π/2 + 9π + 3π(F(5) − F(2)), F(x) = (x√(x² + 1) + asinh x)/2"
tex = '7M+\tfrac{39\pi}{2}+3\pi(F(5)-F(2)),\quad F(x)=\tfrac12(x\sqrt{x^2+1}+\operatorname{arsinh}x)'
+++

A quarter of a hollow cylinder about z runs from $z=0$ to 5, between radii 2 and 5 in the first
quadrant. Turn it about +z through a turn and a half while raising it one unit per radian. Take
the union over the continuous motion. Where it overlaps itself keep the material once and discard
the buried faces.

**As a set:** Let $Q=\{2\leq\rho\leq5,\ x,y\geq0,\ 0\leq z\leq5\}$. Measure $s$ in radians.

$$\bigcup_{0\leq s\leq3\pi}\left(R_z(s)Q+(0,0,s)\right).$$

<details>
<summary>Derivation</summary>

At height $z$ the positions present have angles $\max(0,z-5)\leq s\leq\min(3\pi,z)$. Each
occupies a further $w=\pi/2$ of angle. Let $d=2\pi-w=3\pi/2$ and $T=5+3\pi$. Since both 5 and
$3\pi$ exceed $d$, the section is a full annulus on $[d,T-d]$. At either end its angular width
shrinks linearly from $2\pi$ to $w$ over height $d$.

The angular width integrated over height is $M=2\pi T-d^2$. Multiplication by $(5^2-2^2)/2$ gives
volume and by $5+2$ gives cylindrical area. The two ends add $21w$. Each end region also has one
fixed radial plane of area $3d$ and one helicoid. The helicoid element is
$\sqrt{1+\rho^2}\,d\rho\,ds$, so both helicoids add

$$2d[F(5)-F(2)],\qquad F(x)=\tfrac12(x\sqrt{1+x^2}+\operatorname{arsinh}x).$$

This counts only the portions exposed before the annulus fills in.

</details>
