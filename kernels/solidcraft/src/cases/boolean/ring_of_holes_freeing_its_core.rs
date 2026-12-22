//! The disk of radius 30 on the z axis from z = 0 to z = 5, six holes of radius 10 cut through it one
//! after another, 16 from the axis and 60° apart, each overlapping the last: the sixth closes the
//! ring and leaves two pieces, the ring and the core.
use crate::solids::*;

pub fn build() -> R<Body> {
    let mut disk = zcyl(0.0, 0.0, 30.0, 0.0, 5.0)?;
    for k in 0..6 {
        let (s, c) = (60.0 * k as f64).to_radians().sin_cos();
        disk = cut(&disk, &zcyl(16.0 * c, 16.0 * s, 10.0, -1.0, 6.0)?)?;
    }
    Ok(disk)
}
