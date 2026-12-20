+++
title = "A drafted boss's top rim chamfered, through its conical corners"
tags = ["chamfer", "tangent-chain", "draft", "cone", "planar", "oblique"]

[volume]
value = 21288.6381325899
exact = "V₀ − Aₛ[L + 2πρ₀] + 2πAₛ(2c/3)cos²h, Aₛ = (c²/2)cos α, h = 45° + α/2, V₀ = 60·50·5 + ∫ A(ρ(z)) dz from 5 to 17, ρ(z) = 5 − (z − 5) tan α, L = 4(a + b), ρ₀ = 5 − 12 tan α, c = 3/2, A(ρ) = 4ab + 4(a + b)ρ + πρ², P(ρ) = 4(a + b) + 2πρ, a = 10, b = 5, α = 5°"
tex = 'V_0 - A_s\left(L + 2\pi\rho_0\right) + 2\pi A_s\tfrac{2c}{3}\cos^2 h,\quad A_s = \tfrac{c^2}{2}\cos\alpha,\ h = 45^\circ + \tfrac{\alpha}{2},\ V_0 = 60\cdot 50\cdot 5 + \int_5^{17} A(\rho(z))\,dz,\quad \rho(z) = 5 - (z - 5)\tan\alpha,\ L = 4(a + b),\ \rho_0 = 5 - 12\tan\alpha,\ c = \tfrac32,\ A(\rho) = 4ab + 4(a + b)\rho + \pi\rho^2,\ P(\rho) = 4(a + b) + 2\pi\rho,\ a = 10,\ b = 5,\ \alpha = 5^\circ'

[area]
value = 7999.025707403918
exact = "A₀ + ℓ(L + 2πρ₀) − 2πm cos h, A₀ = 2·60·50 + 2·110·5 − A(5) + A(ρ(17)) + (1/cos α)∫ P(ρ(z)) dz from 5 to 17, the chamfer's chord less the two flats it replaces: ℓ = 2c sin h − 2c, m = 2c² sin h cos h − c² cos h"
tex = 'A_0 + \ell\left(L + 2\pi\rho_0\right) - 2\pi m\cos h,\quad A_0 = 2\cdot 60\cdot 50 + 2\cdot 110\cdot 5 - A(5) + A(\rho_{17}) + \tfrac{1}{\cos\alpha}\int_5^{17}P(\rho(z))\,dz,\ \ell = 2c\sin h - 2c,\ m = 2c^2\sin h\cos h - c^2\cos h'
+++

A plate from (−30, −25, 0) to (30, 25, 5), and standing on it a boss: on the rectangle from
(−15, −10) to (15, 10) at z = 5, its corners rounded to 5, rising to z = 17 with its sides drafted
5°, each leaning in toward the boss's middle as it rises. Drafted, each corner round becomes a
piece of a cone, its radius 5 at the foot and 5 − 12 tan 5° at the top, tangent to the planes on
either side of it. This is the commonest feature of a moulded part: a drafted boss with rounded
corners.

Chamfer the rim of the boss's top 3/2 back along both faces: back 3/2 across the top and 3/2 down
the drafted side, along four straight edges and four arcs, one chain tangent all the way round.
Along the straight edges the chamfer is a plane; at each corner it is a piece of a cone about the
corner's axis, the line from a point 3/2 in from the arc on the top to a point 3/2 down the cone
turned about that axis. Its section is the triangle cut off between those two points, the same all
the way round, and by Pappus the volume it takes away is that triangle carried along the straight
edges and turned about each corner's axis at the radius of its centroid.

**As a set:**

$$\text{the plate} \cup \text{the drafted boss, its top rim chamfered } \tfrac32$$
