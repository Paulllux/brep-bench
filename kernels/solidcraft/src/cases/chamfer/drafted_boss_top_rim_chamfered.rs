//! The plate from (−30, −25, 0) to (30, 25, 5) and on it a boss on the rectangle from (−15, −10)
//! to (15, 10), its corners rounded to 5, rising to z = 17 with its sides, planes and corner
//! rounds alike, drafted 5° in about its foot; the rim of the boss's top, one chain tangent all
//! round, chamfered by 3/2 on both faces.
use crate::solids::*;
use std::f64::consts::FRAC_PI_4;

pub fn build() -> R<Body> {
    let plate = block((-30.0, -25.0, 0.0), (30.0, 25.0, 5.0))?;
    let boss = block((-15.0, -10.0, 5.0), (15.0, 10.0, 17.0))?;
    let corners = [(15.0, -10.0), (15.0, 10.0), (-15.0, 10.0), (-15.0, -10.0)];
    let verticals: Vec<Vec3> = corners.iter().map(|&(x, y)| v3(x, y, 11.0)).collect();
    let rounded = solidcraft_kernel::fillet(&boss, &verticals, 5.0)?;
    // its eight sides at mid-height: the middle of each plane and of each quarter cylinder
    let d = 5.0 - 5.0 * FRAC_PI_4.cos();
    let sides = [
        v3(0.0, -10.0, 11.0),
        v3(15.0 - d, -10.0 + d, 11.0),
        v3(15.0, 0.0, 11.0),
        v3(15.0 - d, 10.0 - d, 11.0),
        v3(0.0, 10.0, 11.0),
        v3(-15.0 + d, 10.0 - d, 11.0),
        v3(-15.0, 0.0, 11.0),
        v3(-15.0 + d, -10.0 + d, 11.0),
    ];
    let foot = Plane { origin: v3(0.0, 0.0, 5.0), x: Vec3::X, y: Vec3::Y };
    let drafted = solidcraft_kernel::draft(&rounded, &sides, &foot, Vec3::Z, 5f64.to_radians())?;
    let part = union(&plate, &drafted)?;
    // the top rim: picked on its front edge, which the draft has moved in by 12 tan 5°, and
    // followed tangentially all round
    let front = -10.0 + 12.0 * 5f64.to_radians().tan();
    let rim = solidcraft_kernel::tangent_chain(&part, &[v3(0.0, front, 17.0)])?;
    solidcraft_kernel::chamfer(&part, &rim, 1.5)
}
