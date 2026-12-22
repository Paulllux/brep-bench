+++
title = "A block in six pieces cut by a saddle and its tangent plane"
tags = ["singular", "split", "saddle", "tangent", "multi-body"]

[volume]
value = 16.0
exact = "2(15/2) + 4(1/4) = 16"
tex = '2(15/2)+4(1/4)=16'

[area]
value = 58.24631420218723
exact = "48 + 8I, I = (√3 + 4 asinh(1/√2) − π/6)/3, counting both sides of each cut"
tex = '48+8I,\quad I=\frac{\sqrt3+4\operatorname{arsinh}(1/\sqrt2)-\pi/6}{3}'
+++

Split the block $[-1,1]\times[-1,1]\times[-2,2]$ by both $z=xy$ and $z=0$. Keep the six pieces in
place as separate closed solids, each with its own faces on the cuts. The two large pieces lie
above both sheets and below both sheets. In each open quadrant of the xy plane take the region
between the two sheets and close it. These are the other four pieces.

Report the sum of the six volumes and the sum of their six complete boundary areas. The faces of
a cut occur once on each neighboring solid with opposite orientations.

<details>
<summary>Derivation</summary>

Each wedge has volume $\int_0^1\int_0^1 xy\,dx\,dy=1/4$. Each large piece is half the block less
two wedges, of volume $8-1/2=15/2$. The block has volume 16.

For the saddle area $I$ over the unit square write $f=\sqrt{1+x^2+y^2}$. The divergence of
$(xf,yf)$ is $3f-1/f$. Hence

$$3I=2\int_0^1\sqrt{2+x^2}\,dx+\int_0^1\int_0^1\frac{dx\,dy}{f}.$$

The first term is $\sqrt3+2\operatorname{arsinh}(1/\sqrt2)$. For the second, integration in x
gives $\operatorname{arsinh}(1/\sqrt{1+y^2})$. Integrate by parts in y to get
$2\operatorname{arsinh}(1/\sqrt2)-\arctan(1/\sqrt3)$.

The outside of the block has area 40. Count both sides of the plane of area 4 and the saddle of
area $4I$, giving $48+8I$. Each small piece has area $2+I$ from its flat square, two vertical
triangles and saddle. Each large piece therefore has area $20+2I$.

</details>
