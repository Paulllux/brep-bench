+++
title = "A panel with 108 slots cut one after another"
tags = ["boolean", "cut", "pattern", "sequence", "slot", "planar", "cylinder", "analytic"]

[volume]
value = 57560.49592094762
exact = "3(24000 − 108(32 + 4π)) = 61632 − 1296π"
tex = '3\left(24000-108\,(32+4\pi)\right) = 61632-1296\pi'

[area]
value = 49549.16802635079
exact = "2(24000 − 108(32 + 4π)) + 3·640 + 3·108(16 + 4π) = 48192 + 432π"
tex = '2\left(24000-108\,(32+4\pi)\right)+3\cdot 640+3\cdot 108\,(16+4\pi) = 48192+432\pi'
+++

A flat panel, the box from the origin to (200, 120, 3), with 108 slots right through it along z, in
12 columns and 9 rows. Slot (i, j), for i from 0 to 11 and j from 0 to 8, is centered at
(12 + 16i, 12 + 12j). Each is 12 long in x and 4 wide: the points within 2 of the straight line 8 long
between the centers of its two round ends.

Cut them one after another, each slot its own cut, so that each cut is made in a panel that has all
the slots before it. If you cut a slot with a solid, make it run past both faces of the panel.
