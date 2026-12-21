use crate::solids::*;
use solidcraft_kernel::HalfSpace;

pub fn build() -> R<Body> {
    // the box from the origin to (40, 20, 12), its end cut by x = 40 − y tan 20° − z tan 15°:
    // (1, tan 20°, tan 15°)/K · p ≤ 40/K
    let (t20, t15) = (20f64.to_radians().tan(), 15f64.to_radians().tan());
    let k = (1.0 + t20 * t20 + t15 * t15).sqrt();
    let mut faces = vec![HalfSpace { n: v3(1.0 / k, t20 / k, t15 / k), d: 40.0 / k }];
    faces.push(HalfSpace { n: v3(-1.0, 0.0, 0.0), d: 0.0 });
    for (axis, size) in [(Vec3::Y, 20.0), (Vec3::Z, 12.0)] {
        faces.push(HalfSpace { n: axis * -1.0, d: 0.0 });
        faces.push(HalfSpace { n: axis, d: size });
    }
    let slanted = solidcraft_kernel::convex_polyhedron(&faces)?;
    // the edge along x where the front meets the top, at its middle
    solidcraft_kernel::fillet(&slanted, &[v3(20.0, 0.0, 12.0)], 3.0)
}
