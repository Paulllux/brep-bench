+++
title = "A ball on a frustum's foot, its pole on the frustum's top rim, united"
tags = ["singular", "pole", "boolean", "union", "ssi", "sphere", "cone", "adversarial"]

[volume]
value = 15748.214227926823
exact = "no closed form (the curve where the sphere meets the cone's wall): OCCT and cad-kernel, built independently from this description, agree to 7e-12 (their mean)"

[area]
value = 6270.491310598427
exact = "no closed form: OCCT and cad-kernel, built independently from this description, agree to 1.5e-12 (their mean)"
+++

A solid frustum of a cone about the z axis, its foot a disk of radius 30 in the plane z = 0 and its
top a disk of radius 10 in the plane z = 10; and a ball of radius 10 centred on (10, 0, 0), on the
frustum's foot. Unite them. Put the ball's poles on the line through its centre along z, and its
seam, if it has one, on the side toward +x; if the frustum has a seam, put it on its side toward
+x too.

The ball's top pole, (10, 0, 10), lies on the frustum's top rim, where the ball touches the plane
of the top face from below. The ball stands half below the foot. Above it, the ball is inside the
frustum up to z = 6, where its outermost point, (18, 0, 6), reaches the wall; from there up it
bulges out through the wall on its side toward +x, and back in to its pole on the rim. The curve
where the sphere meets the wall is a loop through the pole: the pole is a point of the rim, of the
ball's surface and of the curve, and the top face is tangent to the sphere there.

**As a set:**

$$\{\,\rho \le 30 - 2z,\ 0 \le z \le 10\,\} \cup B_{10}\bigl((10, 0, 0)\bigr)$$
