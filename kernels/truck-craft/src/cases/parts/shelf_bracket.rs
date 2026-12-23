//! An L-shaped plate bracket whose inside corner is rounded to radius 8.
use std::f64::consts::FRAC_PI_2;

use crate::shared::{Refusal, Solid, extrude_xy_wire, rotated, translated};
use truck_craft::modeling::{builder, Point3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let sqrt2 = 2.0_f64.sqrt();
    let verts = builder::vertices([
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(20.0, 0.0, 0.0),
        Point3::new(20.0, 92.0, 0.0),
        Point3::new(28.0, 100.0, 0.0),
        Point3::new(100.0, 100.0, 0.0),
        Point3::new(100.0, 120.0, 0.0),
        Point3::new(0.0, 120.0, 0.0),
    ]);
    let corner = builder::circle_arc(
        &verts[2],
        &verts[3],
        Point3::new(28.0 - 4.0 * sqrt2, 92.0 + 4.0 * sqrt2, 0.0),
    );
    let wire: Wire = Wire::from(vec![
        builder::line(&verts[0], &verts[1]),
        builder::line(&verts[1], &verts[2]),
        corner,
        builder::line(&verts[3], &verts[4]),
        builder::line(&verts[4], &verts[5]),
        builder::line(&verts[5], &verts[6]),
        builder::line(&verts[6], &verts[0]),
    ]);
    let along_z = extrude_xy_wire(&wire, 10.0)?;
    let along_y = rotated(&along_z, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], FRAC_PI_2)?;
    Ok(translated(&along_y, [0.0, 5.0, 0.0]))
}
