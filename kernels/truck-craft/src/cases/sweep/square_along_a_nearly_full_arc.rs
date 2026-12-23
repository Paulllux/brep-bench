//! A 2 x 2 square swept 350 degrees along an arc of radius 10 about z.
use crate::shared::{Refusal, Solid, revolve_xz_wire_partial};
use truck_craft::modeling::{builder, Point3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let verts = builder::vertices([
        Point3::new(9.0, 0.0, -1.0),
        Point3::new(9.0, 0.0, 1.0),
        Point3::new(11.0, 0.0, 1.0),
        Point3::new(11.0, 0.0, -1.0),
    ]);
    let wire: Wire = Wire::from(vec![
        builder::line(&verts[0], &verts[1]),
        builder::line(&verts[1], &verts[2]),
        builder::line(&verts[2], &verts[3]),
        builder::line(&verts[3], &verts[0]),
    ]);
    revolve_xz_wire_partial(&wire, 350.0_f64.to_radians(), 16)
}
