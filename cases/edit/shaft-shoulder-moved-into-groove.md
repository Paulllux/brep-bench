+++
title = "A shaft shoulder moved halfway through a round groove"
tags = ["edit", "move-face", "torus", "cylinder", "groove"]

[volume]
value = 4091.9290816794773
exact = "1360π − 2π(10π − 8/3) = 4096π/3 − 20π²"
tex = '\frac{4096\pi}{3}-20\pi^2'

[area]
value = 1567.126484986937
exact = "2π(80 + 60) + π(100 + 64) + 4π(5π − 2) = 436π + 20π²"
tex = '436\pi+20\pi^2'
+++

A shaft about z is of radius 10 from $z=-10$ to 4 and radius 6 from 4 to 10. A groove goes all
the way around the larger diameter, cut by the torus $(\rho-10)^2+z^2\leq4$, where
$\rho=\sqrt{x^2+y^2}$.

Move the shoulder at $z=4$ down by 4. Extend the smaller cylinder down to meet it and trim away
the upper half of the groove and the short length of radius-10 wall above it. The shoulder now
runs from radius 6 to radius 8.

**As a set:**

$$\left(\{\rho\leq10,-10\leq z\leq0\}\setminus\{(\rho-10)^2+z^2\leq4\}\right)\cup\{\rho\leq6,0\leq z\leq10\}.$$

<details>
<summary>Derivation</summary>

Without the groove the two cylinders would have volume $1360\pi$. In the meridian the groove
removes a quarter disk of radius 2. Its area is $\pi$ and its centroid is $8/(3\pi)$ inward from
radius 10. By Pappus it removes $2\pi(10\pi-8/3)$.

The straight walls have lengths 8 and 10 at radii 10 and 6. The ends and shoulder together have
area $\pi(100+36+64-36)$. On the groove the meridian has $\rho=10-2\cos u$ and arc element
$2\,du$ for $0\leq u\leq\pi/2$. Its area is $4\pi\int_0^{\pi/2}(10-2\cos u)\,du=4\pi(5\pi-2)$.

</details>
