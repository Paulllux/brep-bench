//! A washer: the xz rectangle x in [6, 10], z in [0, 4] revolved a full turn about z.
use crate::shared::{Refusal, Solid};
use truck_craft::modeling::{builder, Face, Point3, Vector3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let verts = builder::vertices([
        Point3::new(6.0, 0.0, 0.0),
        Point3::new(10.0, 0.0, 0.0),
        Point3::new(10.0, 0.0, 4.0),
        Point3::new(6.0, 0.0, 4.0),
    ]);
    let wire: Wire = Wire::from(vec![
        builder::line(&verts[3], &verts[2]),
        builder::line(&verts[2], &verts[1]),
        builder::line(&verts[1], &verts[0]),
        builder::line(&verts[0], &verts[3]),
    ]);
    let face: Face = builder::try_attach_plane(&[wire]).map_err(|e| Refusal::new(format!("profile: {e}")))?;
    let mut solid: Solid = builder::revolve(
        &face,
        Point3::new(0.0, 0.0, 0.0),
        Vector3::unit_z(),
        builder::SweepAngle::Closed,
        4,
    );
    solid.not();
    Ok(solid)
}
