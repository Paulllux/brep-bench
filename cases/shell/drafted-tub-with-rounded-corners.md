+++
title = "A drafted tub with rounded corners, shelled open at its top"
tags = ["shell", "inward", "draft", "cone", "planar", "oblique"]

[volume]
value = 5767.3404971988875
exact = "∫ A(r(z)) dz from 0 to 15 − ∫ A(r(z) − T/cos α) dz from T to 15, A(r) = 4ab + 4(a + b)r + πr², a = 15, b = 10, r(z) = 5 + z tan α, α = 5°, T = 2"
tex = '\int_0^{15} A(r(z))\,dz - \int_T^{15} A\!\left(r(z) - \tfrac{T}{\cos\alpha}\right)dz,\quad A(r) = 4ab + 4(a + b)r + \pi r^2,\ a = 15,\ b = 10,\ r(z) = 5 + z\tan\alpha,\ \alpha = 5^\circ,\ T = 2'

[area]
value = 6046.658991164184
exact = "A(r(0)) + A(r(15)) − A(r(15) − T/cos α) + A(r(T) − T/cos α) + (1/cos α)[∫P(r(z)) dz from 0 to 15 + ∫P(r(z) − T/cos α) dz from T to 15], P(r) = 4(a + b) + 2πr: the outer floor, the rim, the inner floor, and the outer and inner walls"
tex = 'A(r_0) + A(r_{15}) - A\!\left(r_{15} - \tfrac{T}{\cos\alpha}\right) + A\!\left(r_T - \tfrac{T}{\cos\alpha}\right) + \tfrac{1}{\cos\alpha}\left[\int_0^{15}P(r(z))\,dz + \int_T^{15}P\!\left(r(z) - \tfrac{T}{\cos\alpha}\right)dz\right],\quad P(r) = 4(a + b) + 2\pi r'
+++

The block on the rectangle from (−20, −15, 0) to (20, 15, 0), its four upright edges rounded to 5,
15 tall, its sides drafted 5° outward as they rise, turned about their edges on the floor: the
planes lean out, and each corner's round, drafted with them, turns from a cylinder to a cone whose
radius at height z is 5 + z tan 5° about the same axis. Shell it 2 thick, inward, open at its top:
a molded tub, drafted to leave its mold.

The tub is convex and its floor and walls move 2 inward along their normals: the floor to z = 2,
each plane and each cone 2/cos 5° inward along the level, about the same corner axes, so each level
section of the cavity is the outer section's rounded rectangle with its corner radius less
2/cos 5° and its straight sides moved in as much. The cavity's corners are cones too, of radius
5 + z tan 5° − 2/cos 5°, and its edges along the floor are sharp.

**As a set:**

$$K \setminus \bigl((K \cup \{\,z \ge 15\,\}) \ominus B_{2}\bigr),\quad K = \{\,0 \le z \le 15,\ (x, y) \in R \oplus B_{z\tan 5^\circ}\,\}, R \text{ the rectangle from } (-20, -15) \text{ to } (20, 15) \text{ rounded to } 5$$
