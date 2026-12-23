+++
title = "A square lofted to the same square, each corner joined to the next one round"
tags = ["loft", "ruled", "twisted", "saddle", "hyperbolic-paraboloid"]

[volume]
value = 5333.333333333333
exact = "∫ 400((1 − t)² + t²)·20 dt = (2/3)·20³ = 16000/3: the section at z = 20t is a square whose corners divide the sides of the square 20 × 20 in the ratio t to 1 − t"
tex = '20\int_0^1 400\left((1 - t)^2 + t^2\right)dt = \tfrac{2}{3}\cdot 20^3 = \tfrac{16000}{3}'

[area]
value = 2241.139550074905
exact = "2·20² + 400J, J = (2/3)((1 + 5√2)/3 + 2 ln(1 + √2) + (5/(3√3)) ln((√2 + √3)(1 + √3)/√2) − π/4): each wall is 100J, J = ∬ √(1 + p² + q²) dp dq over the parallelogram (−1, 0), (1, −√2), (1, 0), (−1, √2)"
tex = '2\cdot 20^2 + 400J,\quad J = \iint\sqrt{1 + p^2 + q^2}\,dp\,dq = \tfrac{2}{3}\left(\tfrac{1 + 5\sqrt2}{3} + 2\ln\left(1 + \sqrt2\right) + \tfrac{5}{3\sqrt3}\ln\tfrac{(\sqrt2 + \sqrt3)(1 + \sqrt3)}{\sqrt2} - \tfrac{\pi}{4}\right)'
+++

A loft between two equal squares, one straight above the other, with their corners paired one step
round: a cube wrung a quarter turn, drawn in to a waist halfway up.

The lower square is −10 ≤ x ≤ 10, −10 ≤ y ≤ 10 in the plane z = 0, and the upper one is the same
square in the plane z = 20. Each corner of the lower square is joined by a straight line to the
corner of the upper square a quarter turn further round, from +x toward +y:

- (10, −10, 0) to (10, 10, 20);
- (10, 10, 0) to (−10, 10, 20);
- (−10, 10, 0) to (−10, −10, 20);
- (−10, −10, 0) to (10, −10, 20).

At every height between, the section is the quadrilateral through the four points those lines reach
there, taken in that order. It is a square, turning as it rises: at z = 10 it is the square with
corners (10, 0), (0, 10), (−10, 0) and (0, −10), half the area of the ends.

Each of the four walls is swept by one side of that square, the straight level segment between two
neighboring lines at the same height. So it is a ruled surface, a piece of a hyperbolic paraboloid,
bounded by four straight edges: a side of the lower square, a side of the upper one and two of the
lines. The two ends are flat. The turn is made by straight lines and not by helices, which would
keep the section the same size. Joined corner to corner without the step round, the two squares
would make the cube, of volume 8000.

**As a set:**

$$\bigcup_{t \in [0,1]} \operatorname{conv}\{A_t,\ B_t,\ C_t,\ D_t\}, \quad X_t = X + t\,(X^\prime -
X)$$

with A, B, C, D the lower square's corners in the order listed and A′, B′, C′, D′ the upper corners
they are joined to.

<details>
<summary>Derivation</summary>

**A wall's area.** Take the wall between the first two lines, with t = z/20 and u from 0 to 1 along
the segment from the first line to the second:

$$P(u, t) = \left(10 - 20tu,\ -10 + 20t + 20u(1 - t),\ 20t\right)$$

The cross product of its two derivatives is 400(1 − t, t, u − t), so with p = 2t − 1 and q = √2(u −
t) the element of area is

$$400\sqrt{(1 - t)^2 + t^2 + (u - t)^2}\,du\,dt = 100\sqrt{1 + p^2 + q^2}\,dp\,dq$$

over the parallelogram (−1, 0), (1, −√2), (1, 0), (−1, √2), whose center is the origin.

**The integral.** Over the right triangle with corners (0, 0), (d, 0) and (d, s) the integral of
√(1 + p² + q²) is, in polar coordinates,

$$T(d, s) = \tfrac{1}{3}\left(\tfrac{1}{2}dsE + \tfrac{1}{2}d(3 + d^2)\operatorname{arsinh}\frac{s}{\sqrt{1 + d^2}} +
\arctan\frac{s}{dE} - \arctan\frac{s}{d}\right),\quad E = \sqrt{1 + d^2 + s^2}$$

Lines from the origin to its corners cut the parallelogram into two pairs of equal triangles. The
two on the sides p = ±1 are T(1, √2) each. The two on the slanted sides, at 1/√3 from the origin,
are each cut by the perpendicular to the side into two right triangles, 2√(2/3) and √(2/3) long. So

$$J = 2\left(T\left(1, \sqrt2\right) + T\left(\tfrac{1}{\sqrt3}, 2\sqrt{\tfrac23}\right) + T\left(\tfrac{1}{\sqrt3},
\sqrt{\tfrac23}\right)\right) = 3.6028$$

in which the arctangents come to −π/4 in all.

</details>
