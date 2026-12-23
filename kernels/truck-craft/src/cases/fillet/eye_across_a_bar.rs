//! A bar with a crosswise cylindrical eye, its four concave roots rounded to radius 3.
use crate::shared::{Refusal, Solid, block, cylinder, fillet_selected, union};
use truck_craft::modeling::Point3;

pub fn build() -> Result<Solid, Refusal> {
    let bar = block([-40.0, -8.0, -5.0], [40.0, 8.0, 5.0])?;
    let eye = cylinder([0.0, -8.0, 0.0], [0.0, 1.0, 0.0], 14.0, 16.0)?;
    let joined = union(&bar, &eye)?;
    let root_x = 171.0_f64.sqrt();
    fillet_selected(&joined, 3.0, |a, b| {
        let on_root = |p: Point3| {
            (p.y.abs() - 8.0).abs() < 1.0e-6
                && (p.x.abs() - root_x).abs() < 1.0e-4
                && (p.z.abs() - 5.0).abs() < 1.0e-6
        };
        on_root(a) && on_root(b)
    })
}
