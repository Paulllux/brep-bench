+++
title = "Two parabolic vaults meeting along four arms at the crown"
tags = ["singular", "boolean", "intersection", "parabola", "tangent"]

[volume]
value = 126.0
exact = "8∫₀³ x(5 − x²/3) dx = 126"
tex = '8\int_0^3 x(5-x^2/3)\,dx=126'

[area]
value = 145.0820393249937
exact = "84 + 8∫₀³ x√(1 + 4x²/9) dx = 78 + 30√5"
tex = '84+8\int_0^3 x\sqrt{1+4x^2/9}\,dx=78+30\sqrt5'
+++

Over the square $[-3,3]^2$ take the common part of two solids. Each stands on $z=0$. One ends at
the parabolic cylinder $z=5-x^2/3$, the other at $z=5-y^2/3$. The roof changes support along both
diagonals of the square. All four arms meet at $(0,0,5)$ with a common tangent plane.

**As a set:**

$$\{ |x|\leq3,\ |y|\leq3,\ 0\leq z\leq5-\max(x^2,y^2)/3\}.$$

<details>
<summary>Derivation</summary>

Divide the plan into eight congruent triangles. On $0\leq y\leq x\leq3$ the height depends only
on $x$ and the strip width is $x$. Eight such triangles give

$$V=8\int_0^3 x(5-x^2/3)\,dx=126.$$

The bottom has area 36. Each side is 6 wide and 2 high. The roof element above the triangle is
$\sqrt{1+4x^2/9}\,dx\,dy$, giving

$$A=36+48+6(5^{3/2}-1)=78+30\sqrt5.$$

</details>
