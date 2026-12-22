+++
title = "A ring torus slid in its plane until every section fills in"
tags = ["swept", "solid-sweep", "translation", "torus", "envelope", "parameterized"]

[params]
major = {value = 10, range = [3, 30], closed = "both"}
minor = {value = 3, range = ["major/20", "0.95*major"], closed = "both"}
travel = {value = 24, range = ["2*major", "5*major"], closed = "both"}

[let]
R = "major"
r = "minor"
L = "travel"

[volume]
value = 6444.901336956546
formula = "2*pi*r*R**2+pi**2*R*r**2+4*pi*r**3/3+4*L*R*r+pi*L*r**2"
exact = "2πrR² + π²Rr² + 4πr³/3 + 4LRr + πLr²"
tex = '2\pi rR^2+\pi^2Rr^2+\tfrac43\pi r^3+4LRr+\pi Lr^2'

[area]
value = 2745.981472429483
formula = "2*(pi*R**2+2*L*R)+2*pi*r*(pi*R+2*r)+2*pi*L*r"
exact = "2(πR² + 2LR) + 2πr(πR + 2r) + 2πLr"
tex = '2(\pi R^2+2LR)+2\pi r(\pi R+2r)+2\pi Lr'
+++

A solid ring torus of major radius $R$ (`major`) and tube radius $r$ (`minor`) is centered at the
origin about z. Slide it without rotation a distance $L$ (`travel`) along +x. Take everything the
solid passes through, including the two end positions. The public radii are 10 and 3 and the
travel is 24. Throughout the family $L\geq2R$.

**As a set:**

$$\{(\sqrt{x^2+y^2}-R)^2+z^2\leq r^2\}\oplus\{(s,0,0):0\leq s\leq L\}.$$

<details>
<summary>Derivation</summary>

At height $|z|\leq r$ the original section has outer radius $R+q$ and inner radius $R-q$, where
$q=\sqrt{r^2-z^2}$. On every line parallel to the slide the gap between the two arms is at most
$2(R-q)\leq L$. The slide fills the gap. The swept section is a stadium, two semicircles and a
rectangle, of area $\pi(R+q)^2+2L(R+q)$.

Integrate from $-r$ to $r$ using $\int q\,dz=\pi r^2/2$ and $\int q^2\,dz=4r^3/3$ over that
interval. For the curved boundary put $z=r\sin u$ with $-\pi/2\leq u\leq\pi/2$. The perimeter
advances by arc length $r\,du$, so its area is

$$\int_{-\pi/2}^{\pi/2}[2\pi(R+r\cos u)+2L]r\,du=2\pi r(\pi R+2r)+2\pi Lr.$$

At each of $z=\pm r$ even the single limiting circle sweeps a filled stadium. The two flat faces
add $2(\pi R^2+2LR)$.

</details>
