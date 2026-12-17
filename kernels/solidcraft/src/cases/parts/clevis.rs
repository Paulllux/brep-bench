use crate::solids::*;
use solidcore_record::Seg2;
use std::f64::consts::PI;

pub fn build() -> R<Body> {
    let line = |a: (f64, f64), b: (f64, f64)| Seg2::Line { a: v2(a.0, a.1), b: v2(b.0, b.1) };
    // an ear's outline in y and z: the rectangle up to z = 30 and the half disk on it
    let outline = Loop2 {
        segs: vec![
            line((-12.0, 8.0), (12.0, 8.0)),
            line((12.0, 8.0), (12.0, 30.0)),
            Seg2::Arc { center: v2(0.0, 30.0), radius: 12.0, start: 0.0, sweep: PI },
            line((-12.0, 30.0), (-12.0, 8.0)),
        ],
    };
    // the plane of sketch x +y and sketch y +z, its normal +x
    let yz = Plane { origin: Vec3::ZERO, x: Vec3::Y, y: Vec3::Z };
    let mut clevis = block((-20.0, -12.0, 0.0), (20.0, 12.0, 8.0))?;
    for x in [-12.0, 6.0] {
        let ear = extrude(&yz, Region2 { outer: outline.clone(), holes: vec![] }, x, x + 6.0)?;
        clevis = union(&clevis, &ear)?;
    }
    // the pin's hole, running past both ears
    let pin = solidcraft_kernel::cylinder(v3(-13.0, 0.0, 30.0), Vec3::X, 5.0, 26.0)?;
    cut(&clevis, &pin)
}
