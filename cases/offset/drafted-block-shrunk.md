+++
title = "A drafted block shrunk by a half"
tags = ["offset", "shrink", "planar", "oblique", "draft"]

[volume]
value = 20160.218167732277
exact = "4[pqz − (p + q)tz²/2 + t²z³/3] from z = d to H − d, H = 20, p = 20 − d/cos α, q = 15 − d/cos α, t = tan α, α = 3°, d = 1/2"
tex = '4\left[pqz - \tfrac{1}{2}(p + q)tz^2 + \tfrac{1}{3}t^2z^3\right]_{d}^{H - d},\quad p = 20 - \tfrac{d}{\cos\alpha},\ q = 15 - \tfrac{d}{\cos\alpha},\ t = \tan\alpha,\ \alpha = 3^\circ,\ d = \tfrac{1}{2},\ H = 20'

[area]
value = 4631.122801718739
exact = "4p′q′ + 4p″q″ + (4/cos α)[(p + q)z − tz²] from z = d to H − d, p′ = p − td, q′ = q − td, p″ = p − t(H − d), q″ = q − t(H − d), with p, q, t, α and d as for the volume"
tex = '4p^{\prime}q^{\prime} + 4p^{\prime\prime}q^{\prime\prime} + \tfrac{4}{\cos\alpha}\left[(p + q)z - tz^2\right]_{d}^{H - d},\quad p^{\prime} = p - td,\ q^{\prime} = q - td,\ p^{\prime\prime} = p - t(H - d),\ q^{\prime\prime} = q - t(H - d)'
+++

The block on the rectangle from (−20, −15, 0) to (20, 15, 0), 20 tall, its four sides drafted 3°:
each leans in toward the block's middle as it rises, turned about its edge on the floor. Shrink it
by 1/2: the solid of every point at least 1/2 inside it. This is the undersize of an electrode for
sinking a drafted pocket by spark erosion, its spark gap a half.

The block is convex, the meet of seven half spaces, so shrunk it is the meet of the same half
spaces each moved 1/2 inward: the floor to z = 1/2, the top to z = 39/2, each side 1/2 along its
own normal, which moves its trace on a level plane d/cos α in. Each level section is a rectangle,
half length p − tz and half width q − tz, and every face keeps its shape.

**As a set:**

$$\bigl\{\,|x| \le 20 - z\tan 3^\circ,\ |y| \le 15 - z\tan 3^\circ,\ 0 \le z \le 20\,\bigr\} \ominus B_{1/2}$$
