+++
title = "An oloid: the convex hull of two circles, each through the other's centre"
tags = ["geometry", "developable", "ruled", "hull", "elliptic-integral"]

[volume]
value = 3052.4184684243749
exact = "(2/3)(2E(3/4) + K(3/4))·r³, r = 10, with K and E the complete elliptic integrals of the first and second kinds in the parameter m = k² = 3/4"
tex = '\tfrac{2}{3}\bigl(2E(\tfrac34) + K(\tfrac34)\bigr)\,r^3,\quad r = 10'

[area]
value = 1256.6370614359173
exact = "4πr², the area of a sphere of the same radius"
tex = '4\pi r^2'
+++

The oloid of Paul Schatz: the convex hull of two circles of radius r = 10 in perpendicular planes,
each passing through the other's centre. One lies in the xy plane, centred on the origin. The
other lies in the xz plane, centred on (10, 0, 0).

Its surface is developable: every point of it lies on a straight segment that joins a point of one
circle to a point of the other and lies wholly in the surface, and the tangent plane is the same
all along each segment. A segment joins the two circles at points where one plane touches both,
so its two ends do not run round their circles at the same rate. A loft or ruled surface that joins
points of equal parameter on the two circles is a different surface, and so is not this solid.
The two circles are its only edges: two arcs of 240° each, which the surface folds over at a
sharp angle. The rest of each circle, the 120° arc that lies inside the hull, is not on the
surface. The oloid rolls along a table on all of its surface, and its area is exactly that of a
ball of radius r.

**As a set:**

$$\operatorname{conv}\Bigl(\{\,x^2 + y^2 = 10^2,\ z = 0\,\} \cup
\{\,(x - 10)^2 + z^2 = 10^2,\ y = 0\,\}\Bigr)$$
