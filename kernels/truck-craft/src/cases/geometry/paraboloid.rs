//! A solid paraboloid of revolution x^2 + y^2 <= 8z up to z = 8.
use crate::shared::{Refusal, Solid, revolve_xz_wire};
use truck_craft::modeling::{builder, Point3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let vertex = builder::vertex(Point3::new(0.0, 0.0, 0.0));
    let top_axis = builder::vertex(Point3::new(0.0, 0.0, 8.0));
    let rim = builder::vertex(Point3::new(8.0, 0.0, 8.0));
    let axis = builder::line(&vertex, &top_axis);
    let top = builder::line(&top_axis, &rim);
    let side = builder::bezier(&rim, &vertex, vec![Point3::new(4.0, 0.0, 0.0)]);
    let wire: Wire = Wire::from(vec![axis, top, side]);
    revolve_xz_wire(&wire, 16)
}
