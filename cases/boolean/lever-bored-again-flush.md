+++
title = "A lever whose bore is cut again, flush"
tags = ["boolean", "union", "cut", "coincident", "cylinder", "sequence", "analytic"]

[volume]
value = 7862.236018933363
exact = "π(12² − 8²)·20 + 10(400 − 5√119 − 144·asin(5/12))"
tex = '\pi\,(12^2-8^2)\cdot 20 + 10\left(400-5\sqrt{119}-144\arcsin\tfrac5{12}\right)'

[area]
value = 4161.746156278339
exact = "160π + 320π + 480π − 240·asin(5/12) + 2(400 − 5√119 − 144·asin(5/12)) + 20(40 − √119) + 100"
tex = '960\pi-240\arcsin\tfrac5{12}+2\left(400-5\sqrt{119}-144\arcsin\tfrac5{12}\right)+20\left(40-\sqrt{119}\right)+100'
+++

A lever: a hub with an arm. The hub is a tube about the z axis from z = 0 to z = 20, of outside radius 12
and bore radius 8. The arm is the box from (0, −5, 5) to (40, 5, 15), which starts on the hub's axis.

Unite the arm with the hub. It runs through the tube's wall and into the bore, as arms drawn from a
hub's center do. Then bore the hub again, right through along z, with the same radius 8 about the
same axis. This cuts away what stands in the bore, and its cutter's side lies exactly on what is left
of the first bore's wall.

The result is the tube, with the part of the arm outside the tube joined to it, and a clean bore of
radius 8.

**As a set:**

$$\{\,8 \le \rho \le 12,\ 0 \le z \le 20\,\} \cup \{\,\rho \ge 8,\ 0 \le x \le 40,\ |y|
\le 5,\ 5 \le z \le 15\,\}$$
