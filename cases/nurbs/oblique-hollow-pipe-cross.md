+++
title = "Two hollow pipes crossing aslant, one with a NURBS outside"
tags = ["nurbs", "boolean", "cylinder", "oblique", "pipe", "seam", "parameterized"]

[params]
angle = {value = 37, range = [25, 90], closed = "both"}
seam = {value = 0, range = [0, 90], closed = "low"}

[let]
s = "sind(angle)"

[volume]
value = 6192.786094212211
formula = "120*pi*(36-16)-16*(216-64)/(3*s)"
exact = "U(6) − U(4), U(q) = 120πq² − 16q³/(3 sin θ)"
tex = 'U(6)-U(4),\quad U(q)=120\pi q^2-\frac{16q^3}{3\sin\theta}'

[area]
value = 6408.665183488782
formula = "240*pi*10-16*(36+16)/s+80*pi"
exact = "C(6) + C(4) + 80π, C(q) = 240πq − 16q²/sin θ"
tex = 'C(6)+C(4)+80\pi,\quad C(q)=240\pi q-\frac{16q^2}{\sin\theta}'
+++

Two pipes 60 long centered on the origin, each of outside radius 6 and inside radius 4. The first
runs along z, the second along $(\sin\theta,0,\cos\theta)$, where $\theta$ is `angle` in degrees.
Each end is square to its own axis. Unite the two outsides and bore both passages through that
union, so all four mouths communicate.

The first outside wall is a rational quadratic circle extruded along z, four quarter spans with
the first starting at `seam` degrees from +x toward +y. Each arc has its middle pole at the
intersection of the end tangents and weights $1,1/\sqrt2,1$. The other three cylindrical walls
are analytic. The public crossing is 37° and the seam starts at 0°.

**As a set:** Write $C_q(u)$ for the radius-$q$ cylinder of length 60 centered at the origin
along $u$, and $U_q$ for the union of the two such cylinders.

$$U_6\setminus U_4.$$

<details>
<summary>Derivation</summary>

In a plane of constant $y$ the two cylinders of radius $q$ intersect in a parallelogram. Its area
is $4(q^2-y^2)/\sin\theta$. The greatest axial reach of this crossing is $q\cot(\theta/2)$, less
than 30 even at $q=6,\theta=25^\circ$.

Integrating from $-q$ to $q$ gives $16q^3/(3\sin\theta)$. Subtract that from two cylinder volumes
to obtain $U(q)$. Increasing both radii moves the exposed curved walls at unit normal speed and
leaves the end planes fixed. Their area is therefore $C(q)=U'(q)$. Count both sets of walls and
the four end annuli of area $20\pi$ each.

</details>
