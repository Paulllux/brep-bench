//! A solid hyperboloid of one sheet between z = -6 and z = 6.
use crate::shared::{Refusal, Solid, conic_edge, revolve_xz_wire};
use truck_craft::modeling::{builder, Point3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let bottom_axis = builder::vertex(Point3::new(0.0, 0.0, -6.0));
    let top_axis = builder::vertex(Point3::new(0.0, 0.0, 6.0));
    let r = 4.0 * 2.0_f64.sqrt();
    let top_rim = builder::vertex(Point3::new(r, 0.0, 6.0));
    let bottom_rim = builder::vertex(Point3::new(r, 0.0, -6.0));
    let axis = builder::line(&bottom_axis, &top_axis);
    let top = builder::line(&top_axis, &top_rim);
    let side = conic_edge(
        &top_rim,
        &bottom_rim,
        Point3::new(2.0 * 2.0_f64.sqrt(), 0.0, 0.0),
        2.0_f64.sqrt(),
    );
    let bottom = builder::line(&bottom_rim, &bottom_axis);
    let wire: Wire = Wire::from(vec![axis, top, side, bottom]);
    revolve_xz_wire(&wire, 16)
}
