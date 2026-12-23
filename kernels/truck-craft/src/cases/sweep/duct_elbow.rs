//! A hollow square duct bent through a quarter turn about z.
use std::f64::consts::FRAC_PI_2;

use crate::shared::{Refusal, Solid};
use truck_craft::modeling::{Face, Point3, Rad, Vector3, Wire, builder, profile};

fn square_profile(x0: f64, x1: f64, z0: f64, z1: f64) -> Wire {
    let verts = builder::vertices([
        Point3::new(x0, 0.0, z0),
        Point3::new(x0, 0.0, z1),
        Point3::new(x1, 0.0, z1),
        Point3::new(x1, 0.0, z0),
    ]);
    Wire::from(vec![
        builder::line(&verts[0], &verts[1]),
        builder::line(&verts[1], &verts[2]),
        builder::line(&verts[2], &verts[3]),
        builder::line(&verts[3], &verts[0]),
    ])
}

pub fn build() -> Result<Solid, Refusal> {
    let outer = square_profile(21.0, 39.0, -9.0, 9.0);
    let inner = square_profile(23.0, 37.0, -7.0, 7.0);
    let face: Face = profile::attach_plane_normalized(vec![outer, inner])
        .map_err(|error| Refusal::new(format!("duct profile: {error}")))?;
    Ok(builder::revolve(
        &face,
        Point3::new(0.0, 0.0, 0.0),
        Vector3::unit_z(),
        builder::SweepAngle::Partial(Rad(FRAC_PI_2)),
        4,
    ))
}
