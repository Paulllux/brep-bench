+++
title = "A heat sink of 150 pins"
tags = ["boolean", "cut", "pattern", "coplanar", "planar", "sequence", "analytic"]

[volume]
value = 15600
exact = "60·40·4 + 150·2·2·10 = 15600"
tex = '60\cdot 40\cdot 4 + 150\cdot 2\cdot 2\cdot 10 = 15600'

[area]
value = 17600
exact = "2·60·40 + 2(60 + 40)·4 + 150·4·2·10 = 17600"
tex = '2\cdot 60\cdot 40 + 2(60+40)\cdot 4 + 150\cdot 4\cdot 2\cdot 10 = 17600'
+++

A heat sink: a base, the box from the origin to (60, 40, 4), and standing on it 150 square pins, 2 by
2 and 10 tall, from z = 4 to z = 14, on a pitch of 4 both ways. Pin (i, j), for i from 0 to 14 and j
from 0 to 9, is the box from (4i + 1, 4j + 1, 4) to (4i + 3, 4j + 3, 14).

Mill it from one block, the box from the origin to (60, 40, 14), by channels cut down to the plane
z = 4 one after another, each its own cut: first those running along y, which clear x from 0 to 1, from
4i + 3 to 4i + 5 for i from 0 to 13, and from 59 to 60; then those running along x, which clear y from 0
to 1, from 4j + 3 to 4j + 5 for j from 0 to 8, and from 39 to 40. The floors of all 27 channels lie in the one plane z = 4, the crossing ones overlapping.
