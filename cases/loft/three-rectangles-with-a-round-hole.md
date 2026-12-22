+++
title = "A waisted loft through three rectangles, a round hole in each"
tags = ["loft", "ruled", "hollow", "hole", "planar", "cone", "analytic"]

[volume]
value = 34221.487401110644
exact = "Σ (h/6)(2ab + 2AB + aB + Ab) − Σ (πh/3)(r² + rs + s²) over the two spans, from the rectangle a × b with its hole of radius r to A × B with s: (13200 + 28976) − (700π + 1832π) = 42176 − 2532π"
tex = '\sum\tfrac{h}{6}\left(2ab + 2AB + aB + Ab\right) - \sum\tfrac{\pi h}{3}\left(r^2 + rs + s^2\right) = (13200 + 28976) - (700\pi + 1832\pi) = 42176 - 2532\pi'

[area]
value = 10009.238837749763
exact = "(40·40 − 100π) + (44·42 − 144π) + 62·13 + 70·15 + 64·25 + 74·26 + π·15·13 + π·17·25 = 8828 + 376π: the ends, the lower and the upper four trapezoids in pairs, and the hole's two cones, every slant height a whole number (13, 15, 25, 26; 13, 25)"
tex = '(40\cdot 40 - 100\pi) + (44\cdot 42 - 144\pi) + 62\cdot 13 + 70\cdot 15 + 64\cdot 25 + 74\cdot 26 + 15\cdot 13\pi + 17\cdot 25\pi = 8828 + 376\pi'
+++

A loft through three sections, narrow at the middle one, each section a rectangle with a round hole
in it: a duct drawn in to a waist and let out again.

The sections lie in level planes and are all centered on the z axis, the rectangles' sides parallel
to the x and y axes:

| plane | rectangle, x by y | hole's radius |
| --- | --- | --- |
| z = 0 | 40 × 40 | 10 |
| z = 12 | 30 × 22 | 5 |
| z = 36 | 44 × 42 | 12 |

The loft is ruled, from each section to the next and not smoothly through all three: each corner of
a rectangle is joined by a straight line to the same corner of the next, the one in the same quarter
of the plane, and each point of a hole's circle to the point of the next circle at the same angle
about the z axis. So the outside is eight flat trapezoids, four from z = 0 to z = 12 and four from
there to z = 36, creased all round the middle rectangle; the hole is two cone frustums meeting in
the circle of radius 5 at z = 12; and the two ends are flat, each with its round hole. The hole runs
right through, and stays inside the rectangle at every height.

**As a set:**

$$\{\,|x| \le a(z),\ |y| \le b(z),\ \rho \ge r(z),\ 0 \le z \le 36\,\}$$

with a, b and r linear in z from 0 to 12 and from 12 to 36: a = 20, 15, 22, b = 20, 11, 21 and
r = 10, 5, 12 at z = 0, 12, 36.
