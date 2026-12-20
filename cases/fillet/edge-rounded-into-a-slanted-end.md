+++
title = "An edge rounded into an end slanted at a compound angle"
tags = ["fillet", "cylinder", "ellipse", "planar", "oblique"]

[volume]
value = 8269.702472668923
exact = "V₀ − (1 − π/4)r²·x(kr, 12 − kr), k = (10 − 3π)/(3(4 − π)), r = 3, V₀ = 40·20·12 − 2400 tan γ − 1440 tan β, x(y, z) = 40 − y tan γ − z tan β, γ = 20°, β = 15°"
tex = 'V_0 - \left(1 - \tfrac{\pi}{4}\right)r^2\,x(kr, 12 - kr),\quad k = \tfrac{10 - 3\pi}{3(4 - \pi)},\ r = 3,\ V_0 = 40\cdot 20\cdot 12 - 2400\tan\gamma - 1440\tan\beta,\ x(y, z) = 40 - y\tan\gamma - z\tan\beta,\ \gamma = 20^\circ,\ \beta = 15^\circ'

[area]
value = 2676.064458413092
exact = "A₀ − T(r) − (1 − π/4)r²(1 + K) + (πr/2)·x(r(1 − 2/π), 12 − r(1 − 2/π)), A₀ = (800 − 200 tan γ) + (20x(0, 12) − 200 tan γ) + (480 − 72 tan β) + (12x(20, 0) − 72 tan β) + 240 + 240K, the floor, the top, the front, the back, the end at x = 0 and the slanted end, K = √(1 + tan²γ + tan²β); T(d) = d·x(0, 12) − d² tan γ/2 + 40d − (12² − (12 − d)²) tan β/2, what the top and the front lose to a strip d wide"
tex = 'A_0 - T(r) - \left(1 - \tfrac{\pi}{4}\right)r^2(1 + K) + \tfrac{\pi r}{2}\,x\!\left(r\left(1 - \tfrac{2}{\pi}\right), 12 - r\left(1 - \tfrac{2}{\pi}\right)\right),\quad A_0 = (800 - 200\tan\gamma) + (20x(0, 12) - 200\tan\gamma) + (480 - 72\tan\beta) + (12x(20, 0) - 72\tan\beta) + 240(1 + K),\ K = \sqrt{1 + \tan^2\gamma + \tan^2\beta},\ T(d) = d\,x(0, 12) - \tfrac{d^2}{2}\tan\gamma + 40d - \tfrac{12^2 - (12 - d)^2}{2}\tan\beta'
+++

The box from the origin to (40, 20, 12) with its end at x = 40 cut aslant by the plane
x = 40 − y tan 20° − z tan 15°: a compound angle, the end leaning back both across the block and
down it, so the end face is square to none of the faces it meets. Round the edge along x where the front y = 0 meets the top z = 12 to radius 3.

The round, a quarter cylinder about the line y = 3, z = 9, runs straight along x and ends where it meets the slanted end, cut off by its plane:
its edge there lies in a plane oblique to its axis, a quarter of an ellipse. Nothing about it changes along its
length, so what it removes is its section times the length of the block over that section, and
that length, x(y, z) = 40 − y tan 20° − z tan 15°, is linear in y and z: the removed volume is the
section's area times the length over its centroid, and the round's area its arc's length times the
length over its centroid. The slanted end loses the section, stretched by
K = √(1 + tan²20° + tan²15°), the factor by which that plane's area exceeds its shadow on x = 0.

**As a set:**

$$\text{the box} \cap \{x \le 40 - y\tan 20^\circ - z\tan 15^\circ\},\ \text{its edge } (x, 0, 12) \text{ rounded to } 3$$
