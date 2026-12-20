+++
title = "An L-prism with every convex edge rounded and its inside edge left sharp"
tags = ["fillet", "corner", "concave", "torus", "sphere", "conformance"]
origin = "brep-conformance 2.0.2: fillets/l-prism-convex-edges, which cad-kernel 0.26.0 refused on all 20"

[volume]
value = 177.42388661871328
exact = "h(A + Pr + πr²) + 2(Ar + πPr²/4 + 2πr³/3) (Steiner), A = 11 + (1 − π/4) = 12 − π/4 and P = 24 − 2 + π/2 = 22 + π/2 the area and perimeter of the L shrunk by r: the hexagon of area 11 and perimeter 24, its inside corner rounded to radius r; h = 5 − 2r = 3, r = 1: 126 + 187π/12 + π²/4"
tex = 'h\left(A + Pr + \pi r^2\right) + 2\left(Ar + \tfrac{\pi}{4}Pr^2 + \tfrac{2}{3}\pi r^3\right) = 126 + \tfrac{187\pi}{12} + \tfrac{\pi^2}{4},\quad A = 12 - \tfrac{\pi}{4},\ P = 22 + \tfrac{\pi}{2},\quad h = 3,\ r = 1'

[area]
value = 198.60735976900786
exact = "h(P + 2πr) + 2(A + πPr/2 + 2πr²), A, P, h and r as above (the volume's derivative in r, A, P and h held): 90 + 33π + π²/2"
tex = 'h\left(P + 2\pi r\right) + 2\left(A + \tfrac{\pi}{2}Pr + 2\pi r^2\right) = 90 + 33\pi + \tfrac{\pi^2}{2}'
+++

A prism 5 high, from z = 0 to z = 5, on the L-shaped hexagon (0, 0), (9, 0), (9, 3), (3, 3), (3, 7),
(0, 7): an arm 9 by 3 along x and an arm 3 by 7 along y. Its one concave edge is the upright edge
from (3, 3, 0) to (3, 3, 5). Round every other edge to radius 1 in one operation, the five convex
upright edges and the six edges of the top and the six of the bottom, and leave the concave edge
sharp.

At each end of the concave edge two convex rounds, along the top (or bottom) edges on y = 3 and on
x = 3, meet the sharp concave edge: three edges meet there and not every one is rounded. The
corner is the one a ball makes. The solid is every point of the prism that a ball of radius 1
lying inside the prism reaches: the prism shrunk by 1, where such a ball's center may stand, grown
by 1.

The prism shrunk by 1 runs from z = 1 to z = 4, and its plan is more than the hexagon (1, 1),
(8, 1), (8, 2), (2, 2), (2, 6), (1, 6). A center may stand anywhere 1 or more from the concave
edge's line, so the plan's inside corner is not sharp at (2, 2) but round: the quarter circle of
radius 1 about (3, 3), from (2, 3) to (3, 2). The plan is the hexagon and, beyond its corner
(2, 2), the part of the square from (2, 2) to (3, 3) outside that circle. A and P are its area and
perimeter, 12 − π/4 and 22 + π/2, and the solid's flat top and bottom are that plan.

Away from the concave edge's ends the solid is the two arms, each with every edge rounded, united,
and the concave edge stays sharp from (3, 3, 1) to (3, 3, 4). Where a top or bottom round reaches
the concave edge, the balls whose centers stand on that quarter circle swing round the edge's
line: the surface joining the two rounds there is a quarter of a horn torus, of major and minor
radius 1, about the concave edge's line, its tube's center circle at z = 4 (or z = 1). It touches
the line only at (3, 3, 4) (or (3, 3, 1)), where the sharp edge ends.

The corner is not a miter. The two arms, each with every edge rounded, united, which is the
hexagon's prism grown by 1, is a smaller solid: there the rounds along y = 3 and x = 3 run on until
they meet in a crease from (3, 3, 4) to (2, 2, 5), and at each end of the concave edge the sliver
between that crease and the horn torus, of volume (1 − π/4)(5/3 − π/2), is missing. Its volume and
area are 368/3 + 209π/12 = 177.3827 and 84 + 73π/2 = 198.6681.

**As a set:**

$$(K \ominus B_1) \oplus B_1,\quad K = \mathrm{poly}\bigl((0,0), (9,0), (9,3), (3,3), (3,7),
(0,7)\bigr) \times [0, 5]$$

<details>
<summary>Derivation</summary>

**The plan.** A ball of radius 1 lies inside the prism when its center is between z = 1 and z = 4
and the disc of radius 1 about its center, in the plane, lies inside the L. The disc does when its
center is 1 or more from everything outside the L. Beside a side of the L that is 1 or more from
the side, which gives the hexagon's sides. Inside the corner (3, 3), where x < 3 and y < 3, the
nearest point outside the L is the corner itself, so the center may come to within 1 of (3, 3) and
no nearer: the quarter circle. The hexagon has area 11 and perimeter 24. The piece beyond its
corner adds 1 − π/4 to the area, and its quarter circle, π/2 long, stands in place of the two
sides from (2, 3) to (2, 2) to (3, 2), 2 long:

$$A = 11 + \left(1 - \tfrac{\pi}{4}\right) = 12 - \tfrac{\pi}{4}, \qquad
P = 24 - 2 + \tfrac{\pi}{2} = 22 + \tfrac{\pi}{2}$$

**A section.** The solid is every point within r = 1 of the plan's prism, so its section at
height z is the plan grown in the plane by ρ: ρ = r where 1 ≤ z ≤ 4, and ρ = √(r² − t²) at a height
t above z = 4 or below z = 1. The plan grown by ρ ≤ 1 gains a strip ρ wide along its boundary, a
quarter disc of radius ρ at each of its five corners, and along the quarter circle, which curves
the other way, (π/4)ρ² less than a strip of its length, since the strip there narrows to the
radius 1 − ρ. Its area is

$$A + P\rho + \tfrac{5\pi}{4}\rho^2 - \tfrac{\pi}{4}\rho^2 = A + P\rho + \pi\rho^2$$

which is Steiner's formula. It holds up to ρ = 1, the quarter circle's radius, where the grown
plan's inside corner closes to the point (3, 3).

**The volume.** Over the h = 3 between z = 1 and z = 4 the section is constant, and over each end
it is integrated in t, with ∫ρ dt = πr²/4 and ∫ρ² dt = 2r³/3 from 0 to r:

$$
\begin{aligned}
V &= h\left(A + Pr + \pi r^2\right) + 2\int_0^r \left(A + P\rho + \pi\rho^2\right)dt \\
  &= h\left(A + Pr + \pi r^2\right) + 2\left(Ar + \tfrac{\pi}{4}Pr^2 + \tfrac{2}{3}\pi r^3\right) \\
  &= 3\left(34 + \tfrac{5\pi}{4}\right) + 2\left(12 + \tfrac{71\pi}{12} + \tfrac{\pi^2}{8}\right)
   = 126 + \tfrac{187\pi}{12} + \tfrac{\pi^2}{4}
\end{aligned}
$$

**The area.** With the plan's prism held and r left free, V(r) is the volume within r of it, and
its derivative in r is the area of the surface at the distance r:

$$
\begin{aligned}
S &= h\left(P + 2\pi r\right) + 2\left(A + \tfrac{\pi}{2}Pr + 2\pi r^2\right) \\
  &= 3\left(22 + \tfrac{5\pi}{2}\right) + 2\left(12 + \tfrac{51\pi}{4} + \tfrac{\pi^2}{4}\right)
   = 90 + 33\pi + \tfrac{\pi^2}{2}
\end{aligned}
$$

**The miter, for comparison.** Take the hexagon alone as the plan and its section is

$$11 + 24\rho + \left(\tfrac{5\pi}{4} - 1\right)\rho^2$$

the hexagon's inside corner taking away the square ρ by ρ where the strips of its two sides
overlap. That is less than the section above by (1 − π/4)(1 − ρ)², which is nothing where ρ = 1,
between z = 1 and z = 4, and over the two ends comes to

$$2\left(1 - \tfrac{\pi}{4}\right)\int_0^1 \left(1 - \rho\right)^2 dt = 2\left(1 - \tfrac{\pi}{4}\right)\left(\tfrac{5}{3} - \tfrac{\pi}{2}\right) = 0.0411$$

of volume. A point tells the two solids apart: the ball of radius 1 about (3 − √½, 3 − √½, 4) lies
inside the prism, touching the concave edge at (3, 3, 4) and the top, and it holds (2.6, 2.6, 4.9),
which is 1.08 from the hexagon's prism.

</details>
