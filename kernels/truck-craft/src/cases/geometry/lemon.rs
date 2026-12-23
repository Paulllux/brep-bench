//! A lemon: the x >= 0 circular segment of the radius-5 circle about (-3, 0) revolved about z.
use crate::shared::{Refusal, Solid, revolve_xz_wire};
use truck_craft::modeling::{builder, Point3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let top = builder::vertex(Point3::new(0.0, 0.0, 4.0));
    let bottom = builder::vertex(Point3::new(0.0, 0.0, -4.0));
    let arc = builder::circle_arc(&top, &bottom, Point3::new(2.0, 0.0, 0.0));
    let chord = builder::line(&bottom, &top);
    let wire: Wire = Wire::from(vec![arc, chord]);
    revolve_xz_wire(&wire, 16)
}
