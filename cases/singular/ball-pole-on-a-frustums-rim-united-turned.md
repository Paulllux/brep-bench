+++
title = "A ball on a frustum's foot, its pole on the frustum's top rim, united, turned a quarter turn"
tags = ["singular", "pole", "boolean", "union", "ssi", "sphere", "cone", "adversarial"]

[volume]
value = 15748.214227926823
exact = "no closed form (the curve where the sphere meets the cone's wall): OCCT and cad-kernel, built independently from the description of singular/ball-pole-on-a-frustums-rim-united, agree to 7e-12 (their mean), and this solid is that one turned a quarter turn about the z axis"

[area]
value = 6270.491310598427
exact = "no closed form: OCCT and cad-kernel, built independently from the description of singular/ball-pole-on-a-frustums-rim-united, agree to 1.5e-12 (their mean), and this solid is that one turned a quarter turn about the z axis"
+++

The solid of `singular/ball-pole-on-a-frustums-rim-united` turned a quarter turn clockwise about
the z axis, seen from above, so that the ball is on the side toward −y: a solid frustum of a cone
about the z axis, its foot a disk of radius 30 in the plane z = 0 and its top a disk of radius 10
in the plane z = 10; and a ball of radius 10 centred on (0, −10, 0), on the frustum's foot. Unite
them. Put the ball's poles on the line through its centre along z. This case is about where the
seams lie: they stay where they were, the ball's, if it has one, on its side toward +x, and the
frustum's, if it has one, on its side toward +x too, so that the ball now stands a quarter turn
round from the frustum's seam, and its own seam faces along the frustum's top rim, not across it.

The ball's top pole, (0, −10, 10), lies on the frustum's top rim, where the ball touches the plane
of the top face from below. The ball stands half below the foot. Above it, the ball is inside the
frustum up to z = 6, where its outermost point, (0, −18, 6), reaches the wall; from there up it
bulges out through the wall on its side toward −y, and back in to its pole on the rim. The curve
where the sphere meets the wall is a loop through the pole.

**As a set:**

$$\{\,\rho \le 30 - 2z,\ 0 \le z \le 10\,\} \cup B_{10}\bigl((0, -10, 0)\bigr)$$
