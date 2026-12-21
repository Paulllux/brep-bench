use crate::solids::*;
use solidcraft_kernel::HalfSpace;

pub fn build() -> R<Body> {
    // the box from the origin to (20, 14, 10), and its corner at the origin cut off by the plane
    // x/6 + y/4 + z/2 = 1: (2, 3, 6)/7 · p ≥ 12/7
    let mut faces = Vec::new();
    for (axis, size) in [(Vec3::X, 20.0), (Vec3::Y, 14.0), (Vec3::Z, 10.0)] {
        faces.push(HalfSpace { n: axis * -1.0, d: 0.0 });
        faces.push(HalfSpace { n: axis, d: size });
    }
    faces.push(HalfSpace { n: v3(-2.0 / 7.0, -3.0 / 7.0, -6.0 / 7.0), d: -12.0 / 7.0 });
    let cut_block = solidcraft_kernel::convex_polyhedron(&faces)?;
    // the middle of each of the fifteen edges: the nine box edges away from the cut corner, the
    // three it shortens, and the triangle's three
    let mut edges = vec![
        v3(10.0, 14.0, 0.0),
        v3(10.0, 0.0, 10.0),
        v3(10.0, 14.0, 10.0),
        v3(20.0, 7.0, 0.0),
        v3(0.0, 7.0, 10.0),
        v3(20.0, 7.0, 10.0),
        v3(20.0, 0.0, 5.0),
        v3(0.0, 14.0, 5.0),
        v3(20.0, 14.0, 5.0),
    ];
    edges.extend([v3(13.0, 0.0, 0.0), v3(0.0, 9.0, 0.0), v3(0.0, 0.0, 6.0)]);
    edges.extend([v3(3.0, 2.0, 0.0), v3(0.0, 2.0, 1.0), v3(3.0, 0.0, 1.0)]);
    solidcraft_kernel::fillet(&cut_block, &edges, 1.5)
}
