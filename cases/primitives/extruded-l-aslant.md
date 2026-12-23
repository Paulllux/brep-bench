+++
title = "An L with a window, extruded aslant"
tags = ["primitive", "extrude", "oblique", "planar", "genus"]

[volume]
value = 2784
exact = "(24·8 + 6·12 − 8·4)·12 = 232·12: the section's area by the height it rises, not by the length it is carried"
tex = '(24\cdot 8 + 6\cdot 12 - 8\cdot 4)\cdot 12 = 232\cdot 12'

[area]
value = 2048
exact = "2·232 + 64·√(9² + 12²) + 48·√(5² + 12²) = 464 + 64·15 + 48·13: the edges along x are 64 long in all, the window's among them, and those along y 48"
tex = '2\cdot 232 + 64\sqrt{9^2 + 12^2} + 48\sqrt{5^2 + 12^2} = 464 + 64\cdot 15 + 48\cdot 13'
+++

In the xy plane, take the L-shaped polygon with corners (0, 0), (24, 0), (24, 8), (6, 8), (6, 20)
and (0, 20), with a rectangular window in its long arm, the rectangle from (12, 2) to (20, 6).
Extrude it aslant, along the vector (5, 9, 12): the solid is everything the region passes through as
it slides from where it lies to where that vector takes it, without turning.

So the floor is the region itself, in the plane z = 0, and the top is the same region moved by (5,
9), level, in the plane z = 12: the ends are not square to the direction of the extrusion. The six
outer walls and the window's four are flat parallelograms, all leaning, and the window goes right
through.

**As a set:**

$$\bigl(\mathrm{poly}\bigl((0,0), (24,0), (24,8), (6,8), (6,20), (0,20)\bigr) \setminus
[12,20]\times[2,6]\bigr) \times \{0\} \oplus \{\,s\,(5, 9, 12) : 0 \le s \le 1\,\}$$
