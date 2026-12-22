+++
title = "A radial boss deleted across both seams of a torus"
tags = ["edit", "delete-face", "torus", "cylinder", "seam", "periodic"]

[volume]
value = 4737.410112522892
exact = "2π²Rr² = 480π², R = 15, r = 4"
tex = '2\pi^2Rr^2=480\pi^2'

[area]
value = 2368.705056261446
exact = "4π²Rr = 240π²"
tex = '4\pi^2Rr=240\pi^2'
+++

Start with a solid ring torus about z of major radius 15 and tube radius 4. Use the positive x
half of the xz plane for its longitudinal cut and the outer equator for the tube cut. A
cylindrical boss $15\leq x\leq24,\ y^2+z^2\leq4$ is united with the torus. Its footprint
straddles both cuts.

Delete the exposed cylindrical wall of the boss and its flat end at $x=24$, taking every piece of
those faces. Close the opening by extending the neighboring toroidal surface across the
footprint. The restored outside reaches $(19,0,0)$.

**As a set:**

$$\{(\sqrt{x^2+y^2}-15)^2+z^2\leq16\}.$$

<details>
<summary>Derivation</summary>

The buried end disk at $x=15$ lies wholly inside the tube. Removing the exposed boss faces and
continuing the toroidal support therefore restores a complete ring. The meridian disk has area
$16\pi$ and circumference $8\pi$. Both centroids travel a circle of length $30\pi$.
Multiplication gives $480\pi^2$ and $240\pi^2$ respectively.

</details>
