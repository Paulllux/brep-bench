+++
title = "Six overlapping holes round a disk, its core cut loose"
tags = ["boolean", "cut", "pattern", "sequence", "cylinder", "lumps", "analytic"]

[volume]
value = 5693.395633144393
exact = "5(π·30² − 6(π·10² − ℓ)) = 1500π + 6000β − 2880, ℓ = 200β − 96 the lens two neighboring holes share, β = arccos(4/5)"
tex = '5\left(30^2\pi - 6\left(10^2\pi - \ell\right)\right) = 1500\pi + 6000\beta - 2880,\quad \ell = 200\beta - 96,\ \beta = \arccos\tfrac{4}{5}'

[area]
value = 4332.59031093663
exact = "2(300π + 1200β − 576) + 5(60π + 6·10(2π − 4β)) = 1500π + 1200β − 1152: the two ends, and the rim and what is left of each hole's wall, 2π − 4β of its turn"
tex = '2\left(300\pi + 1200\beta - 576\right) + 5\left(60\pi + 60(2\pi - 4\beta)\right) = 1500\pi + 1200\beta - 1152'
+++

A round disk of radius 30 on the z axis, from z = 0 to z = 5. Six round holes of radius 10 go
straight through it along z, their axes on the circle of radius 16 about the z axis: the first at
(16, 0), and each of the others the first turned about the z axis by 60°, 120°, 180°, 240° and 300°.
Cut them one after another, each hole its own cut. If you cut a hole with a cylinder, make it run
past both faces of the disk.

Neighboring holes' axes are 16 apart, less than the holes are wide, so each hole overlaps the one
before it, and the sixth overlaps the first as well and closes the ring. That last cut parts the
disk in two, and the solid is both pieces, which do not touch:

- the outer ring, its outside the disk's rim and its inside six arcs of the holes' walls, meeting in
  inward-pointing edges about 19.856 from the z axis, at 30°, 90°, 150°, 210°, 270° and 330° from
  +x;
- the core about the z axis, a six-pointed star with hollow sides: six arcs of the holes' walls, 6
  from the axis at their middles, meeting in edges about 7.856 from it, at the same angles.

**As a set:**

$$\{\,\rho \le 30,\ 0 \le z \le 5\,\} \setminus \bigcup_{k=0}^{5} \{\,(x - 16\cos 60^\circ k)^2 +
(y - 16\sin 60^\circ k)^2 \le 10^2\,\}$$
