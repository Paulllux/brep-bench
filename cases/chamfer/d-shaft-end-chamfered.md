+++
title = "A D-shaft's end chamfered"
tags = ["chamfer", "cone", "planar", "corner", "curved-edge"]

[volume]
value = 8424.37608108784
exact = "A(R, h)(30 − c) + ∫ A(R − c + u, h − c + u) du from 0 to c, A(ρ, η) = πρ² − ρ²·acos(η/ρ) + η√(ρ² − η²), the disk of radius ρ cut by y ≤ η, R = 10, h = 7, c = 2"
tex = 'A(R, h)(30 - c) + \int_0^c A(R - c + u,\ h - c + u)\,du,\quad A(\rho, \eta) = \pi\rho^2 - \rho^2\arccos\tfrac{\eta}{\rho} + \eta\sqrt{\rho^2 - \eta^2},\ R = 10,\ h = 7,\ c = 2'

[area]
value = 2328.4237452812386
exact = "(L(R, h) + 2√(R² − h²))(30 − c) + A(R, h) + A(R − c, h − c) + √2[A(R, h) − A(R − c, h − c)], L(R, h) = 2R(π − acos(h/R)) the arc: the side and the flat, the floor, the end, and the chamfer at 45°"
tex = '\left(L + 2\sqrt{R^2 - h^2}\right)(30 - c) + A(R, h) + A(R - c, h - c) + \sqrt2\left[A(R, h) - A(R - c, h - c)\right],\quad L = 2R\left(\pi - \arccos\tfrac{h}{R}\right)'
+++

A shaft of radius 10 on the z axis from z = 0 to z = 30, flattened where y > 7: a D-flat 3 deep
along its whole length. Chamfer its end at z = 30 by 2 on both faces all round its rim: the arc,
where the end meets the round side, and the straight edge, where it meets the flat.

On the arc the chamfer is a cone at 45° about the axis, from radius 10 at z = 28 to radius 8 at the
end; on the straight edge a plane at 45°, from y = 7 at z = 28 to y = 5 at the end. At each end of
the straight edge the shaft's edge between its side and its flat, left sharp, runs into the rim at
an angle of arccos(7/10) between their normals, and there the cone and the plane meet each other in
a curve: the plane is parallel to one of the cone's rulings, so the mitre is an arc of a parabola,
over x² = 6y + 9 in plan. Each level section through the chamfer is the D-shape of the shaft shrunk
by the same amount on its arc and its flat.

**As a set:**

$$\{\,\rho \le 10,\ y \le 7,\ 0 \le z \le 30\,\} \cap \{\,z \le 28 + \min(10 - \rho,\ 7 - y)\,\}$$
