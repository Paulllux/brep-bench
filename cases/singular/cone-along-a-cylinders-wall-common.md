+++
title = "A cylinder and a cone along its wall, from rim to rim: their common part"
tags = ["singular", "apex", "boolean", "common", "ssi", "coincident", "cone", "cylinder", "analytic", "adversarial"]

[volume]
value = 120.4389549151182
exact = "∫₀¹⁰ L(ρ) dz over the lens L(ρ) = ρ²·acos(ρ/2a) + 2a²·asin(ρ/2a) − (ρ/2)√(4a² − ρ²) of the cone's section, of radius ρ = 5 − z/2, and the cylinder's, a = 10, apart by a: 125π/3 + (5750/3)·asin(1/4) + (5125/3)√15 − 64000/9"
tex = '\int_0^{10} L(\rho)\,dz = \tfrac{125\pi}{3} + \tfrac{5750}{3}\arcsin\tfrac14 + \tfrac{5125}{3}\sqrt{15} - \tfrac{64000}{9}'

[area]
value = 163.7758999340897
exact = "A₁ + A₂ + L: the cylinder's wall inside the cone, A₁ = ∫ 4a·asin(ρ/2a) dz = 400(asin(1/4) + √15 − 4); the cone's wall inside the cylinder, A₂ = (√5/2)∫ 2ρ·acos(ρ/2a) dz = 25√5·acos(1/4) + 200√5·asin(1/4) − 125√3/2; and the lens at their feet, L(5) = 25π/2 + 175·asin(1/4) − 25√15/2: 25(1 + √5)π/2 + (575 + 175√5)·asin(1/4) + 775√15/2 − 125√3/2 − 1600"
tex = 'A_1 + A_2 + L = \tfrac{25(1+\sqrt5)\pi}{2} + (575 + 175\sqrt5)\arcsin\tfrac14 + \tfrac{775\sqrt{15}}{2} - \tfrac{125\sqrt3}{2} - 1600'
+++

A solid cylinder of radius 10 standing on the plane z = 0, its axis the z axis, from z = 0 to
z = 10; and a solid cone whose axis is the line x = −10, y = 0, a line of the cylinder's wall: its
base, a disk of radius 5 in the plane z = 0, is centred on the cylinder's bottom rim at
(−10, 0, 0), and its apex is on the top rim at (−10, 0, 10). Make the solid common to both.

The common part is the part of the cone inside the cylinder, a little under half of it: a wedge
standing on the lens where the two feet overlap, between the two walls, narrowing to nothing at
the apex.

The two walls cross along a curve that rises from the points where the feet's circles cross,
(−35/4, ±5√15/4, 0), and closes at the apex, which sits on the cylinder's top edge, where its wall
meets its top face. The two feet lie in one plane. If the cylinder you make has a seam, put it on
the line x = 10, y = 0, away from the cone; if the cone has one, put it on its side toward +x,
through (−5, 0, 0) on its foot.

**As a set:**

$$\{\,x^2 + y^2 \le 10^2\,\} \cap \{\,(x+10)^2 + y^2 \le \bigl(5 - \tfrac{z}{2}\bigr)^2,\ 0 \le z \le 10\,\}$$
