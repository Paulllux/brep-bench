//! A stepped shaft with a rounded shoulder, revolved about z.
use crate::shared::{Refusal, Solid, revolve_xz_wire};
use truck_craft::modeling::{builder, Point3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let sqrt2 = 2.0_f64.sqrt();
    let verts = builder::vertices([
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 0.0, 160.0),
        Point3::new(12.0, 0.0, 160.0),
        Point3::new(12.0, 0.0, 64.0),
        Point3::new(16.0, 0.0, 60.0),
        Point3::new(20.0, 0.0, 60.0),
        Point3::new(20.0, 0.0, 0.0),
    ]);
    let round = builder::circle_arc(
        &verts[3],
        &verts[4],
        Point3::new(16.0 - 2.0 * sqrt2, 0.0, 64.0 - 2.0 * sqrt2),
    );
    let wire: Wire = Wire::from(vec![
        builder::line(&verts[0], &verts[1]),
        builder::line(&verts[1], &verts[2]),
        builder::line(&verts[2], &verts[3]),
        round,
        builder::line(&verts[4], &verts[5]),
        builder::line(&verts[5], &verts[6]),
        builder::line(&verts[6], &verts[0]),
    ]);
    revolve_xz_wire(&wire, 32)
}
