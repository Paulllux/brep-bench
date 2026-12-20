+++
title = "A tapered block with every edge rounded past its top"
tags = ["fillet", "vanishing-face", "sphere", "cylinder", "corner", "planar", "oblique", "draft"]

[volume]
value = 3344.06032934243
exact = "V′ + S′r + M′r² + 4πr³/3 (Steiner), r = 4, over K′, the block shrunk by r: a hip roof from z = r to its ridge at z = q/t, V′ = F(q/t) − F(r), F(z) = 4[pqz − (p + q)tz²/2 + t²z³/3], p = 12 − r/cos β, q = 8 − r/cos β, t = tan β, β = 15°; M′ = Σ each edge's length × half its turning angle: 7π/12 on the base's edges, 4(p′ + q′) long, arccos(sin²β) on the four hips, each q′√(2 + cot²β), 5π/6 on the ridge, 8 long; p′ = p − rt, q′ = q − rt"
tex = 'V^{\prime} + S^{\prime}r + M^{\prime}r^2 + \tfrac43\pi r^3,\quad V^{\prime} = \Bigl[4\bigl(pqz - \tfrac12(p + q)tz^2 + \tfrac13t^2z^3\bigr)\Bigr]_r^{q/t},\ M^{\prime} = \tfrac12\Bigl[\tfrac{7\pi}{12}\cdot 4(p^{\prime} + q^{\prime}) + 4q^{\prime}\sqrt{2 + \cot^2\beta}\,\arccos(\sin^2\beta) + \tfrac{5\pi}{6}\cdot 8\Bigr],\ p = 12 - \tfrac{r}{\cos\beta},\ q = 8 - \tfrac{r}{\cos\beta},\ p^{\prime} = p - rt,\ q^{\prime} = q - rt,\ t = \tan\beta,\ \beta = 15^\circ,\ r = 4'

[area]
value = 1201.2106123401998
exact = "S′ + 2M′r + 4πr², S′ the hip roof's area: 4p′q′ + (4/cos β)[(p + q)z − tz²] from z = r to q/t"
tex = 'S^{\prime} + 2M^{\prime}r + 4\pi r^2,\quad S^{\prime} = 4p^{\prime}q^{\prime} + \tfrac{4}{\cos\beta}\Bigl[(p + q)z - tz^2\Bigr]_r^{q/t}'
+++

The block on the rectangle from (−12, −8, 0) to (12, 8, 0), 20 tall, its four sides leaning 15° in
toward its middle as they rise: a frustum, its top the rectangle 24 − 40 tan 15° by
16 − 40 tan 15°, about 13.3 by 5.3. Round all twelve of its edges to radius 4.

The block is convex, so rounding every edge to r is the union of every ball of radius r inside it:
the block shrunk by r and grown again by r. Shrunk by 4 its two long sides meet at
z = (8 − 4/cos 15°)/tan 15° ≈ 14.40, below the top moved down to z = 16, so the top face is
rounded away altogether: no ball of radius 4 inside the block touches it. What the block shrinks
to is a hip roof, its ridge 8 long along x, and grown again the rounds of the two long sides meet
along a round about that ridge, an edge the block does not have, closed at each end by a patch of
sphere where the ball touches both long sides and a short one. A kernel that rounds the top's four
edges as edges of a face still there builds a solid with a face of negative width.

**As a set:**

$$\Bigl(\bigl\{\,|x| \le 12 - z\tan 15^\circ,\ |y| \le 8 - z\tan 15^\circ,\ 0 \le z \le 20\,\bigr\} \ominus B_4\Bigr) \oplus B_4$$
