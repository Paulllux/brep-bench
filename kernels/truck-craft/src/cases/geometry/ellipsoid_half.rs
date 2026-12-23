//! The upper half of the ellipsoid x^2/36 + y^2/16 + z^2/9 <= 1.
use crate::shared::{Refusal, Solid, scale};
use truck_craft::modeling::{builder, Face, Point3, Vector3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let axis_origin = builder::vertex(Point3::new(0.0, 0.0, 0.0));
    let rim = builder::vertex(Point3::new(1.0, 0.0, 0.0));
    let pole = builder::vertex(Point3::new(0.0, 0.0, 1.0));
    let through = Point3::new(
        0.5_f64.sqrt(),
        0.0,
        0.5_f64.sqrt(),
    );
    let base = builder::line(&axis_origin, &rim);
    let dome = builder::circle_arc(&rim, &pole, through);
    let axis = builder::line(&pole, &axis_origin);
    let wire: Wire = Wire::from(vec![base, dome, axis]);
    let face: Face = builder::try_attach_plane(&[wire])
        .map_err(|error| Refusal::new(format!("profile: {error}")))?;
    let mut half: Solid = builder::revolve(
        &face,
        Point3::new(0.0, 0.0, 0.0),
        Vector3::unit_z(),
        builder::SweepAngle::Closed,
        4,
    );
    half.not();
    Ok(scale(&half, [0.0, 0.0, 0.0], [6.0, 4.0, 3.0]))
}
