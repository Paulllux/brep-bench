use crate::solids::*;
use std::f64::consts::FRAC_PI_4;

/// The plate from (−30, −25, 0) to (30, 25, 5) and on it the boss: the rectangle from (−15, −10)
/// to (15, 10), its corners rounded to 5, rising from z = 5 to 17, its eight sides drafted 5° in
/// about its foot as they rise.
fn plate_and_boss() -> R<Body> {
    let plate = block((-30.0, -25.0, 0.0), (30.0, 25.0, 5.0))?;
    let upright = block((-15.0, -10.0, 5.0), (15.0, 10.0, 17.0))?;
    let corners = [v3(15.0, 10.0, 11.0), v3(-15.0, 10.0, 11.0), v3(-15.0, -10.0, 11.0), v3(15.0, -10.0, 11.0)];
    let rounded = solidcraft_kernel::fillet(&upright, &corners, 5.0)?;
    // the middle of each side: the four planes and the four quarter cylinders about (±10, ±5)
    let d = 5.0 * FRAC_PI_4.cos();
    let sides = [
        v3(0.0, -10.0, 11.0),
        v3(10.0 + d, -5.0 - d, 11.0),
        v3(15.0, 0.0, 11.0),
        v3(10.0 + d, 5.0 + d, 11.0),
        v3(0.0, 10.0, 11.0),
        v3(-10.0 - d, 5.0 + d, 11.0),
        v3(-15.0, 0.0, 11.0),
        v3(-10.0 - d, -5.0 - d, 11.0),
    ];
    let foot = Plane { origin: v3(0.0, 0.0, 5.0), x: Vec3::X, y: Vec3::Y };
    let boss = solidcraft_kernel::draft(&rounded, &sides, &foot, Vec3::Z, 5f64.to_radians())?;
    union(&plate, &boss)
}

pub fn build() -> R<Body> {
    let part = plate_and_boss()?;
    // the top's rim, picked on its south side, 12 tan 5° in from the foot's, and followed all round
    let y = 10.0 - 12.0 * 5f64.to_radians().tan();
    let rim = solidcraft_kernel::tangent_chain(&part, &[v3(0.0, -y, 17.0)])?;
    solidcraft_kernel::fillet(&part, &rim, 1.5)
}
