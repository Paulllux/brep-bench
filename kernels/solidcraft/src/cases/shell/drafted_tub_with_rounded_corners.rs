//! SolidCraft's Shell (`shell`) hollows a body inward to a wall of the thickness, opening the faces
//! picked by points on them. The tub is the block with its upright edges rounded, its eight sides
//! then drafted 5° outward about its floor by SolidCraft's Draft (`draft`).
use crate::solids::*;
use std::f64::consts::FRAC_1_SQRT_2;

pub fn build() -> R<Body> {
    let (a, b, h, r) = (20.0, 15.0, 15.0, 5.0);
    let foot = block((-a, -b, 0.0), (a, b, h))?;
    let corners = [(a, b), (-a, b), (-a, -b), (a, -b)];
    let uprights: Vec<Vec3> = corners.iter().map(|&(x, y)| v3(x, y, h / 2.0)).collect();
    let rounded = solidcraft_kernel::fillet(&foot, &uprights, r)?;
    // the middle of each plane side, and of each corner's quarter cylinder
    let mut sides = vec![v3(0.0, -b, h / 2.0), v3(a, 0.0, h / 2.0), v3(0.0, b, h / 2.0), v3(-a, 0.0, h / 2.0)];
    for &(x, y) in &corners {
        let (sx, sy) = (x.signum(), y.signum());
        let (cx, cy) = (x - sx * r, y - sy * r);
        sides.push(v3(cx + sx * r * FRAC_1_SQRT_2, cy + sy * r * FRAC_1_SQRT_2, h / 2.0));
    }
    // a negative angle leans the sides out as they rise
    let tub = solidcraft_kernel::draft(&rounded, &sides, &Plane::XY, Vec3::Z, -5f64.to_radians())?;
    solidcraft_kernel::shell(&tub, &[v3(1.0, 1.0, h)], 2.0)
}
