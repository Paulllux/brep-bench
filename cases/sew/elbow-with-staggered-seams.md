+++
title = "A nearly closed pipe elbow sewn from faces with staggered seams"
tags = ["sew", "torus", "seam", "periodic", "annulus", "parameterized"]

[params]
gap = {value = 0.001, range = [0.00001, 0.5], closed = "both", draw = {log = [0.00001, 0.5]}}

[let]
phi = "2*pi-gap"

[volume]
value = 2763.049409333518
formula = "140*pi*phi"
exact = "140πφ, φ = 2π − gap in radians"
tex = '140\pi\phi,\quad\phi=2\pi-\mathrm{gap}'

[area]
value = 5570.081115817293
formula = "280*pi*phi+14*pi"
exact = "280πφ + 14π"
tex = '280\pi\phi+14\pi'
+++

Sew the inside and outside sheets of a hollow pipe elbow and the two annular end faces into one
solid. The centerline is a circle of radius 20 about z in the xy plane, from +x toward +y through
$\phi=2\pi-g$. Here $g$ is `gap` in radians, publicly $0.001$. The tube radii are 3 and 4. Keep
the small opening between the two ends.

The separate sheets are patches of

$$P_q(u,v)=((20+q\cos v)\cos u,\ (20+q\cos v)\sin u,\ q\sin v),\qquad q=3,4.$$

Angles are in radians. For $0\leq u\leq\phi/2$ split each sheet at $v=j\pi/2$. For $\phi/2\leq
u\leq\phi$ split it at $v=\pi/4+j\pi/2$. In both halves $j=0,1,2,3$, with the last patch running
back to the first cut modulo $2\pi$. The inner sheet faces the lumen. At each end use one annulus
whose circular bounds start at $v=\pi/8$. Match the staggered edges where they meet.

**As a set:**

$$\{P_q(u,v):3\leq q\leq4,\ 0\leq u\leq\phi,\ 0\leq v\leq2\pi\}.$$

<details>
<summary>Derivation</summary>

The section is an annulus of area $7\pi$ with circumference sum $14\pi$. Its area centroid and
the centroids of both circles are at radius 20 from the axis. They travel $20\phi$. Pappus gives
volume $140\pi\phi$ and curved area $280\pi\phi$. The two exposed annuli add $14\pi$. The closest
rims are at centerline radius minus tube radius, so their separation is $32\sin(g/2)$.

</details>
