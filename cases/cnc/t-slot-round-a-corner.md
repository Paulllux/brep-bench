+++
title = "A T-slot milled round a square corner"
tags = ["cnc", "toolpath", "swept", "solid-sweep", "slide", "corner", "cylinder", "boolean", "cut"]

[volume]
value = 145132.7079934123
exact = "100·80·20 − 5G(8) − 7G(4) = 145472 − 108π, G(r) = 2r·110 − (1 − π/4)r² the area within r of the path, inside the plate"
tex = '100\cdot 80\cdot 20 - 5G(8) - 7G(4) = 145472 - 108\pi,\quad G(r) = 220r - \left(1 - \tfrac{\pi}{4}\right)r^2'

[area]
value = 27278.21237390821
exact = "23200 − G(4) − 2(16·5 + 8·7) + 5P(8) + 7P(4) + G(8) + (G(8) − G(4)) = 27096 + 58π, P(r) = 220 − 2r + πr/2 the length of the two walls r from the path, inside the plate: the plate, less the slot's mouths in its top and two sides, and the slot's walls, floor and ceilings"
tex = '23200 - G(4) - 2(16\cdot 5 + 8\cdot 7) + 5P(8) + 7P(4) + G(8) + \left(G(8) - G(4)\right) = 27096 + 58\pi,\quad P(r) = 220 - 2r + \tfrac{\pi r}{2}'
+++

A plate with a T-slot milled into it, in at one side, round a square corner and out at another. The
cutter is wider at its end than above it, so the slot is undercut: about half of its floor lies
under a ceiling, and the mill can only come in and go out through the plate's sides.

The plate is the box from (0, 0, −20) to (100, 80, 0).

The cutter is a **T-slot mill**, two cylinders on one axis, which stays upright (along z)
throughout: from its *tip*, the middle of its flat end, a head of radius 8 up to 5 above the tip,
and on it a neck of radius 4 from there up to 30 above the tip.

The program moves the tip through these positions in order. Each move is straight, and the mill only
slides: it never tilts.

1. The tip starts at (−15, 50, −12), the mill clear of the plate, and runs along +x to (60, 50, −12).
2. From there it runs along −y to (60, −15, −12), where the mill is clear of the plate again.

The solid is the plate less everything the mill passes through.

The slot is 12 deep: a groove 16 wide from z = −12 to z = −7 under a groove 8 wide from z = −7 to
the top. The path turns through a right angle at one point, not along an arc. On the outside of the
turn the mill leaves its own radius: the slot's walls there are quarter cylinders about the vertical
line through (60, 50), of radius 8 below and 4 above. On the inside of the turn its walls meet in
sharp upright edges, at (52, 42) below and (56, 46) above.

**As a set:** with $C$ the path in the plane, from (−15, 50) to (60, 50) to (60, −15),

$$\bigl([0,100]\times[0,80]\times[-20,0]\bigr) \setminus \bigl(\{\,d((x,y), C) \le 8,\ -12 \le z \le
-7\,\} \cup \{\,d((x,y), C) \le 4,\ z \ge -7\,\}\bigr)$$
