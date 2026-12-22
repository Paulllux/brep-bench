+++
title = "All translations bringing two skew rounded boxes into contact or overlap"
tags = ["offset", "minkowski-sum", "collision", "oblique", "zonotope"]

[volume]
value = 2071.4149841585854
exact = "9278/9 + 3A₀/2 + 135π/2, A₀ = 270 + 64√2/9 + 12√17 + 40√65/3 + 464√5/9"
tex = '\frac{9278}{9}+\frac32 A_0+\frac{135\pi}{2},\quad A_0=270+\frac{64\sqrt2}9+12\sqrt{17}+\frac{40\sqrt{65}}3+\frac{464\sqrt5}9'

[area]
value = 844.4805108854412
exact = "A₀ + 93π"
tex = 'A_0+93\pi'
+++

Two boxes are centered on the origin. The first has full side lengths 8, 6 and 4 along x, y and
z. The second has full side lengths 5, 3 and 2 along these respective unit vectors

$$u=(1,8,-4)/9,\qquad v=(8,1,4)/9,\qquad w=(4,-4,-7)/9.$$

Grow the first box outward by 1 and the second by $1/2$, by Euclidean distance, rounding edges
and corners. Keep both orientations fixed. The solid sought consists of all positions of the
second center for which the grown boxes have at least one point in common, the first center
staying at the origin.

**As a set:** Let $P,Q$ be the original boxes. Both are centrally symmetric.

$$\{p:(P\oplus B_1)\cap(p+(Q\oplus B_{1/2}))\ne\varnothing\}=P\oplus Q\oplus B_{3/2}.$$

<details>
<summary>Derivation</summary>

Every translation giving contact or overlap is a point of the first body minus one of the second.
Reflection leaves the second unchanged. The two balls therefore add to a ball of radius $t=3/2$.

Before adding the ball the sum is a zonotope with full generators $g_i$ equal to
$(8,0,0),(0,6,0),(0,0,4),5u,3v,2w$. Adding a segment sweeps out its length times the projected
area of the earlier sum. Each pair of projected generators contributes one parallelogram to that
area. Thus each triple contributes one absolute determinant to the volume. Opposite facets
contribute twice each parallelogram area.

$$V_0=\sum_{i<j<k}|\det(g_i,g_j,g_k)|=\frac{9278}{9},$$

$$A_0=2\sum_{i<j}\|g_i\times g_j\|=270+\frac{64\sqrt2}9+12\sqrt{17}+\frac{40\sqrt{65}}3+\frac{464\sqrt5}9.$$

In the volume of the parallel body the quadratic coefficient is $\pi\sum_i\|g_i\|=28\pi$. Indeed,
each added segment sweeps the projected body grown by a radius-$t$ disk, whose planar area has
quadratic term $\pi t^2$. With the initial ball this gives

$$V(t)=V_0+A_0t+28\pi t^2+4\pi t^3/3,\qquad A(t)=V'(t)=A_0+56\pi t+4\pi t^2.$$

Substitute $t=3/2$.

</details>
