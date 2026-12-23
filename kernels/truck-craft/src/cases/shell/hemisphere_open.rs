//! The lower half of a radius-5 ball shelled to wall 1, open at z = 0.
use crate::shared::{Refusal, Solid, find_face_id, revolve_xz_wire, shell_open};
use truck_craft::modeling::{builder, Point3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let top = builder::vertex(Point3::new(0.0, 0.0, 0.0));
    let rim = builder::vertex(Point3::new(5.0, 0.0, 0.0));
    let bottom = builder::vertex(Point3::new(0.0, 0.0, -5.0));
    let radius = 5.0 / 2.0_f64.sqrt();
    let diameter = builder::line(&top, &rim);
    let dome = builder::circle_arc(&rim, &bottom, Point3::new(radius, 0.0, -radius));
    let axis = builder::line(&bottom, &top);
    let wire: Wire = Wire::from(vec![diameter, dome, axis]);
    let native = revolve_xz_wire(&wire, 16)?;
    let flat = find_face_id(&native, |face| {
        face.vertex_iter().all(|vertex| vertex.point().z.abs() < 1.0e-6)
    })?;
    shell_open(&native, &[flat], 1.0)
}
