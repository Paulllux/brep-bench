//! A disk of radius `radius` on the z axis from z = −`thickness` to 0, with `count` holes of
//! radius `hole` through it on the circle of radius `circle`, the first at (`circle`, 0), cut one
//! after another. Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`boolean/indexed-pattern`).
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (radius, thickness) = (param("radius", 20.0), param("thickness", 5.0));
    let count = param("count", 6.0).round() as usize;
    let (circle, hole) = (param("circle", 12.0), param("hole", 2.0));
    let mut disc = zcyl(0.0, 0.0, radius, -thickness, 0.0)?;
    for i in 0..count {
        let a = (360.0 * i as f64 / count as f64).to_radians();
        // each drill runs past both faces
        let drill = zcyl(circle * a.cos(), circle * a.sin(), hole, -thickness - 1.0, 1.0)?;
        disc = cut(&disc, &drill)?;
    }
    Ok(disc)
}
