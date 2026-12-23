//! A base with two rounded ears, united, and a pin hole through both ears.
use std::f64::consts::TAU;

use crate::shared::{
    Refusal, Solid, block, cut, cylinder, extrude_xy_wire, rotated, translated, union,
};
use truck_craft::modeling::{Point3, Wire, builder};

pub fn build() -> Result<Solid, Refusal> {
    let base = block([-20.0, -12.0, 0.0], [20.0, 12.0, 8.0])?;
    let verts = builder::vertices([
        Point3::new(-12.0, 8.0, 0.0),
        Point3::new(12.0, 8.0, 0.0),
        Point3::new(12.0, 30.0, 0.0),
        Point3::new(-12.0, 30.0, 0.0),
    ]);
    let dome = builder::circle_arc(&verts[2], &verts[3], Point3::new(0.0, 42.0, 0.0));
    let wire: Wire = Wire::from(vec![
        builder::line(&verts[0], &verts[1]),
        builder::line(&verts[1], &verts[2]),
        dome,
        builder::line(&verts[3], &verts[0]),
    ]);
    let slab = extrude_xy_wire(&wire, 6.0)?;
    let turned = rotated(&slab, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], TAU / 3.0)?;
    let left_ear = translated(&turned, [-12.0, 0.0, 0.0]);
    let right_ear = translated(&turned, [6.0, 0.0, 0.0]);
    let body = union(&base, &left_ear)?;
    let body = union(&body, &right_ear)?;
    let pin = cylinder([-13.0, 0.0, 30.0], [1.0, 0.0, 0.0], 5.0, 26.0)?;
    cut(&body, &pin)
}
