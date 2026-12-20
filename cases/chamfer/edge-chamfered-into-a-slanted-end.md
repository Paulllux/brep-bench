+++
title = "An edge chamfered into an end slanted at a compound angle"
tags = ["chamfer", "planar", "oblique"]

[volume]
value = 8175.525951739836
exact = "V₀ − (c²/2)·x(c/3, 12 − c/3), c = 3, V₀ = 40·20·12 − 2400 tan γ − 1440 tan β, x(y, z) = 40 − y tan γ − z tan β, γ = 20°, β = 15°"
tex = 'V_0 - \tfrac{c^2}{2}\,x\!\left(\tfrac{c}{3}, 12 - \tfrac{c}{3}\right),\quad c = 3,\ V_0 = 40\cdot 20\cdot 12 - 2400\tan\gamma - 1440\tan\beta,\ x(y, z) = 40 - y\tan\gamma - z\tan\beta,\ \gamma = 20^\circ,\ \beta = 15^\circ'

[area]
value = 2653.2798241002793
exact = "A₀ − T(c) − (c²/2)(1 + K) + c√2·x(c/2, 12 − c/2), A₀ = (800 − 200 tan γ) + (20x(0, 12) − 200 tan γ) + (480 − 72 tan β) + (12x(20, 0) − 72 tan β) + 240 + 240K, the floor, the top, the front, the back, the end at x = 0 and the slanted end, K = √(1 + tan²γ + tan²β); T(d) = d·x(0, 12) − d² tan γ/2 + 40d − (12² − (12 − d)²) tan β/2, what the top and the front lose to a strip d wide"
tex = 'A_0 - T(c) - \tfrac{c^2}{2}(1 + K) + c\sqrt2\,x\!\left(\tfrac{c}{2}, 12 - \tfrac{c}{2}\right),\quad A_0 = (800 - 200\tan\gamma) + (20x(0, 12) - 200\tan\gamma) + (480 - 72\tan\beta) + (12x(20, 0) - 72\tan\beta) + 240(1 + K),\ K = \sqrt{1 + \tan^2\gamma + \tan^2\beta},\ T(d) = d\,x(0, 12) - \tfrac{d^2}{2}\tan\gamma + 40d - \tfrac{12^2 - (12 - d)^2}{2}\tan\beta'
+++

The box from the origin to (40, 20, 12) with its end at x = 40 cut aslant by the plane
x = 40 − y tan 20° − z tan 15°: a compound angle, the end leaning back both across the block and
down it, so the end face is square to none of the faces it meets. Chamfer the edge along x where the front y = 0 meets the top z = 12, 3 back along both faces.

The chamfer, a plane at 45° through the lines y = 3, z = 12 and y = 0, z = 9, runs straight along x and ends where it meets the slanted end, cut off by its plane:
its edge there lies in a plane oblique to its axis, a line oblique to all three of the chamfer's own. Nothing about it changes along its
length, so what it removes is its section times the length of the block over that section, and
that length, x(y, z) = 40 − y tan 20° − z tan 15°, is linear in y and z: the removed volume is the
section's area times the length over its centroid, and the chamfer's area its width times the
length over its centroid. The slanted end loses the section, stretched by
K = √(1 + tan²20° + tan²15°), the factor by which that plane's area exceeds its shadow on x = 0.

**As a set:**

$$\text{the box} \cap \{x \le 40 - y\tan 20^\circ - z\tan 15^\circ\} \cap \{y - z \ge -9\}$$
