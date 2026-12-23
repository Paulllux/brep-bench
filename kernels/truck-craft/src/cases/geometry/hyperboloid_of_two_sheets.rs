//! A solid inside the upper sheet of a hyperboloid of two sheets, z in [3, 6].
use crate::shared::{Refusal, Solid, conic_edge, revolve_xz_wire};
use truck_craft::modeling::{builder, Point3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let vertex = builder::vertex(Point3::new(0.0, 0.0, 3.0));
    let top_axis = builder::vertex(Point3::new(0.0, 0.0, 6.0));
    let rim = builder::vertex(Point3::new(4.0 * 3.0_f64.sqrt(), 0.0, 6.0));
    let axis = builder::line(&vertex, &top_axis);
    let top = builder::line(&top_axis, &rim);
    let side = conic_edge(
        &rim,
        &vertex,
        Point3::new(4.0 / 3.0_f64.sqrt(), 0.0, 3.0),
        (1.5_f64).sqrt(),
    );
    let wire: Wire = Wire::from(vec![axis, top, side]);
    revolve_xz_wire(&wire, 16)
}
