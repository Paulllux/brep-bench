+++
title = "A hole drilled aslant across a step"
tags = ["feature", "hole", "cut", "cylinder", "oblique", "ellipse", "analytic"]

[volume]
value = 16694.76905627775
exact = "18000 − (2/√3)(375π − 150α + 100β + 36√21 − 472/3), α = arcsin(3/5), β = arcsin(2/5): the block 30(20·20 + 20·10) less the hole, whose length over a point of its section, u from its axis toward +x, is 1/cos 30° times 20 where u < −3, 14 − 2u from −3 to 2, and 10 where u > 2"
tex = '18000 - \tfrac{2}{\sqrt3}\left(375\pi - 150\alpha + 100\beta + 36\sqrt{21} - \tfrac{472}{3}\right),\quad \alpha = \arcsin\tfrac{3}{5},\ \beta = \arcsin\tfrac{2}{5}'

[area]
value = 5110.451922754947
exact = "4800 − (2/√3)(50π − D) − 2D + (20/√3)(15π − 6α + 4β + 2√21 − 8), D = 25(α + β) + 2√21 + 12 the part of the hole's section that comes out through the riser, α and β as above: the block, less the mouths in the floor and the treads, less the mouth in the riser, and the hole's wall"
tex = '4800 - \tfrac{2}{\sqrt3}(50\pi - D) - 2D + \tfrac{20}{\sqrt3}\left(15\pi - 6\alpha + 4\beta + 2\sqrt{21} - 8\right),\quad D = 25(\alpha + \beta) + 2\sqrt{21} + 12'
+++

A stepped block with a hole drilled through it at an angle, its mouth lying across the step.

The block: the polygon through (x, z) = (0, 0), (40, 0), (40, 10), (20, 10), (20, 20), (0, 20) in
the plane y = 0, extruded along +y to y = 30. So it has an upper tread at z = 20 where x < 20, a
lower tread at z = 10 where x > 20, and between them the riser, the face x = 20 from z = 10 to z =
20.

The hole: radius 5, its axis through the point (20, 15, 14) of the riser, leaning 30° from the z
direction toward +x, along (sin 30°, 0, cos 30°). It runs right through the block, from its floor z
= 0 up until it is out of it everywhere. If you cut it with a cylinder, make it run past the floor
and past the upper tread.

The mouth at the top is on three faces: the hole takes a piece of the upper tread, a piece of the
lower one, and the whole height of the riser between them, so that both the step's edge at (x, z) =
(20, 20) and the inside edge at (20, 10) are cut in two, and the riser is left as two faces. The
mouth in the floor is a whole ellipse, its center at x = 20 − 14·tan 30° ≈ 11.917. The hole comes
out through no other face.

**As a set:**

$$\{\,0 \le x \le 40,\ 0 \le y \le 30,\ 0 \le z \le 20,\ \min(x - 20,\ z - 10) \le 0\,\} \setminus
\{\,\bigl((x - 20)\cos 30^\circ - (z - 14)\sin 30^\circ\bigr)^2 + (y - 15)^2 \le 5^2\,\}$$

<details>
<summary>Derivation</summary>

Cut the hole square to its axis: its section is the disk u² + v² ≤ 25, with u = (x − 20)cos 30° − (z
− 14)sin 30° and v = y − 15. The step's edge lies at u = −3 and the inside edge at u = 2. The line
of the hole at (u, v) leaves the block at the height z = 20 where u < −3, at z = 14 − 2u on the
riser where −3 < u < 2, and at z = 10 where u > 2, and it is z/cos 30° long inside the block.

**The volume.** With $S(u) = u\sqrt{25 - u^2} + 25\arcsin\tfrac{u}{5}$, whose differences are the
areas of the disk's strips, S(−3) = −12 − 25α and S(2) = 2√21 + 25β, and the hole's volume times cos
30° is

$$20\left(S(-3) + \tfrac{25\pi}{2}\right) + 14\left(S(2) - S(-3)\right) - 2\int_{-3}^{2} 2u\sqrt{25 - u^2}\,du +
10\left(\tfrac{25\pi}{2} - S(2)\right)$$

$$= 375\pi + 6S(-3) + 4S(2) + \tfrac{4}{3}\left(21\sqrt{21} - 64\right) = 375\pi - 150\alpha + 100\beta +
36\sqrt{21} - \tfrac{472}{3}$$

**The area.** A piece of the disk of area a comes out as a/cos 30° on a level face and as a/sin 30°
on the riser. The riser's is D = S(2) − S(−3), the treads' together are 25π − D, and the floor's is
25π. The wall is the same length integrated round the circle, u = 5 sin θ:

$$\tfrac{2\cdot 5}{\cos 30^\circ}\left(20\left(\tfrac{\pi}{2} - \alpha\right) + \int_{-\alpha}^{\beta}(14 - 10\sin\theta)\,d\theta +
10\left(\tfrac{\pi}{2} - \beta\right)\right) = \tfrac{20}{\sqrt3}\left(15\pi - 6\alpha + 4\beta + 2\sqrt{21} - 8\right)$$

</details>
