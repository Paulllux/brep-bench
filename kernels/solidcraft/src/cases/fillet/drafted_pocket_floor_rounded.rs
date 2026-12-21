use crate::solids::*;
use std::f64::consts::FRAC_PI_4;

pub fn build() -> R<Body> {
    let b = block((-30.0, -25.0, 0.0), (30.0, 25.0, 20.0))?;
    // the pocket: the rectangle from (−15, −10) to (15, 10), its corners rounded to 5, cut from the
    // floor z = 8 out past the top
    let tool = block((-15.0, -10.0, 8.0), (15.0, 10.0, 21.0))?;
    let corners = [v3(15.0, 10.0, 14.0), v3(-15.0, 10.0, 14.0), v3(-15.0, -10.0, 14.0), v3(15.0, -10.0, 14.0)];
    let tool = solidcraft_kernel::fillet(&tool, &corners, 5.0)?;
    let pocketed = cut(&b, &tool)?;
    // its eight walls, at the middle of each, drafted 5° about the floor, leaning into the
    // material as they rise
    let d = 5.0 * FRAC_PI_4.cos();
    let walls = [
        v3(0.0, -10.0, 14.0),
        v3(10.0 + d, -5.0 - d, 14.0),
        v3(15.0, 0.0, 14.0),
        v3(10.0 + d, 5.0 + d, 14.0),
        v3(0.0, 10.0, 14.0),
        v3(-10.0 - d, 5.0 + d, 14.0),
        v3(-15.0, 0.0, 14.0),
        v3(-10.0 - d, -5.0 - d, 14.0),
    ];
    let floor = Plane { origin: v3(0.0, 0.0, 8.0), x: Vec3::X, y: Vec3::Y };
    let drafted = solidcraft_kernel::draft(&pocketed, &walls, &floor, Vec3::Z, 5f64.to_radians())?;
    // the floor's rim, picked on its south side and followed all round
    let rim = solidcraft_kernel::tangent_chain(&drafted, &[v3(0.0, -10.0, 8.0)])?;
    solidcraft_kernel::fillet(&drafted, &rim, 2.0)
}
