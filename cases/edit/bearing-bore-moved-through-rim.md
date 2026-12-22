+++
title = "A bearing bore moved up to the rim or out through it"
tags = ["edit", "move-face", "cylinder", "hole", "off-axis", "parameterized"]

[params]
breakout = {value = 1, range = [0, 1], whole = true, closed = "both"}
step = {value = 1, range = [0.0001, 1.9], closed = "both", draw = {log = [0.0001, 1.9]}}

[let]
d = "6+(2*breakout-1)*step"
p = "acos(min(1,(d*d+84)/(20*d)))"
q = "acos(max(-1,(d*d-84)/(8*d)))"
B = "100*pi-100*p-16*q+10*d*sin(p)"

[volume]
value = 1609.9552180110643
formula = "6*B"
exact = "6B, B = 100π − 100p − 16q + 10d sin p, p and q the half angles in the derivation"
tex = '6B,\quad B=100\pi-100p-16q+10d\sin p'

[area]
value = 983.3401435199467
formula = "2*B+12*(10*(pi-p)+4*q)"
exact = "2B + 12(10(π − p) + 4q)"
tex = '2B+12[10(\pi-p)+4q]'
+++

A disk of radius 10 about z, from $z=0$ to $z=6$, has a through bore of radius 4 parallel to z at
$(4,0)$. Move the entire cylindrical bore wall by $d-4$ along +x. Keep both end planes and the
outside cylinder on their supports, trimming them to the relocated bore. Close over the space
vacated by the old wall.

Set $d=6+(2m-1)s$, with $m$ equal to `breakout` and $s$ equal to `step`. With $m=0$ the narrowest
web has thickness $s$. With $m=1$ the bore breaks out, leaving an open notch. The public instance
takes $m=1,s=1$, so the bore moves 3.

**As a set:**

$$\{0\leq z\leq6,\ x^2+y^2\leq100,\ (x-d)^2+y^2\geq16\}.$$

<details>
<summary>Derivation</summary>

For $d>6$ draw the triangle joining the two centers to a circle intersection. Its angles at the
disk and bore centers in radians are

$$p=\arccos\frac{d^2+84}{20d},\qquad q=\arccos\frac{d^2-84}{8d}.$$

The lens cut away has sector areas $100p$ and $16q$ less twice the triangle area, $10d\sin p$.
The remaining section has area $B=100\pi-100p-16q+10d\sin p$ and perimeter $2[10(\pi-p)+4q]$. For
$d<6$ the whole bore lies inside. Set $p=0,q=\pi$ and both formulas still hold. Extrude the
section by 6 and add the two ends.

</details>
