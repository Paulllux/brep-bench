+++
title = "A plate drilled with ten thousand holes"
tags = ["boolean", "cut", "cylinder", "analytic", "pattern", "scale"]

[volume]
value = 178628.3305884593
exact = "LWt − Nπr²t = 320000 − 45000π, L = W = 400, t = 2, N = 100², r = 1.5"
tex = 'LWt - N\pi r^2 t = 320000 - 45000\pi,\quad L = W = 400,\ t = 2,\ N = 100^2,\ r = 1.5'

[area]
value = 370323.8898038469
exact = "2(LW − Nπr²) + 2(L + W)t + N·2πrt = 323200 + 15000π"
tex = '2\left(LW - N\pi r^2\right) + 2(L + W)t + 2N\pi r t = 323200 + 15000\pi'
+++

A perforated plate, a sieve: the plate from (0, 0, 0) to (400, 400, 2), drilled right through by a
square grid of 100 × 100 holes of radius 1.5, ten thousand in all. The holes run along z, centred
at (2 + 4i, 2 + 4j) for i, j = 0 … 99, 4 apart, so a web 1 wide is left between neighbouring holes,
and one 0.5 wide between the outer holes and the plate's edges.

The case is about Booleans at scale: drill the holes, each a cylinder cut from the plate,
one after another or all at once in one Boolean of many tools, as a pattern of holes is drilled in
a part. Make each cylinder run past both faces of the plate.

The result is one solid of 10,006 faces: the two faces of the plate, each with ten thousand holes
in it, its four sides, and a cylindrical wall to each hole.

**As a set:**

$$[0, 400] \times [0, 400] \times [0, 2] \;\setminus\; \bigcup_{i,j=0}^{99}
\bigl\{\,(x - 2 - 4i)^2 + (y - 2 - 4j)^2 \le 1.5^2\,\bigr\}$$
