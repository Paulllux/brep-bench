//! The stepped block, the polygon (0, 0), (40, 0), (40, 10), (20, 10), (20, 20), (0, 20) in x and z
//! from y = 0 to y = 30, less the hole of radius 5 about the axis through (20, 15, 14) leaning 30°
//! from z toward +x: a cylinder run 30 either way along it, past the floor and the upper tread.
use crate::solids::*;

pub fn build() -> R<Body> {
    let step = polygon(&[(0.0, 0.0), (40.0, 0.0), (40.0, 10.0), (20.0, 10.0), (20.0, 20.0), (0.0, 20.0)]);
    // the plane of `xz` has its normal along −y: from y = 30 to y = 0
    let block = extrude(&xz(), step, -30.0, 0.0)?;
    let (s, c) = 30f64.to_radians().sin_cos();
    let axis = v3(s, 0.0, c);
    cut(&block, &solidcraft_kernel::cylinder(v3(20.0, 15.0, 14.0) - axis * 30.0, axis, 5.0, 60.0)?)
}
