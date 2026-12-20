+++
title = "A tapered block shrunk until its top closes to a ridge"
tags = ["offset", "shrink", "planar", "oblique", "draft", "vanishing-face"]

[volume]
value = 339.6537525372212
exact = "4[pqz − (p + q)tz²/2 + t²z³/3] from z = d to q/t, where the sides on y = ±8 meet, p = 12 − d/cos α, q = 8 − d/cos α, t = tan α, α = 15°, d = 4"
tex = '4\left[pqz - \tfrac{1}{2}(p + q)tz^2 + \tfrac{1}{3}t^2z^3\right]_{d}^{q/t},\quad p = 12 - \tfrac{d}{\cos\alpha},\ q = 8 - \tfrac{d}{\cos\alpha},\ t = \tan\alpha,\ \alpha = 15^\circ,\ d = 4'

[area]
value = 368.0133193389869
exact = "4p′q′ + (4/cos α)[(p + q)z − tz²] from z = d to q/t, p′ = p − td, q′ = q − td, with p, q, t, α and d as for the volume"
tex = '4p^{\prime}q^{\prime} + \tfrac{4}{\cos\alpha}\left[(p + q)z - tz^2\right]_{d}^{q/t},\quad p^{\prime} = p - td,\ q^{\prime} = q - td'
+++

The block on the rectangle from (−12, −8, 0) to (12, 8, 0), 20 tall, its four sides leaning 15° in
toward its middle as they rise, turned about their edges on the floor: a frustum of a pyramid on a
rectangle, its top the rectangle 2(12 − 20 tan 15°) by 2(8 − 20 tan 15°). Shrink it by 4.

Shrunk, the block is the meet of its seven half spaces each moved 4 inward. The two sides on
y = ±8 move in to half width q − tz, q = 8 − 4/cos 15°, and meet at z = q/t ≈ 14.40, below the
moved top at z = 16: so the top vanishes, and the shrunk block is a hip roof. Its ridge runs along
x at that height, 8 long (the moved sides on x = ±12 stand 12 − 8 = 4 apart from those on y = ±8 at
every level), and the two sides on x = ±12 shrink to triangles that end at the ridge's ends, each
end a corner of three faces: the two long sides and one end. The top's four corners, where each
side met the top, are gone, and the ridge is an edge the block never had.

**As a set:**

$$\bigl\{\,|x| \le 12 - z\tan 15^\circ,\ |y| \le 8 - z\tan 15^\circ,\ 0 \le z \le 20\,\bigr\} \ominus B_{4}$$
