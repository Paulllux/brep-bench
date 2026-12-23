//! The half torus y >= 0 shelled inward to wall 0.5, open at both ends.
use std::f64::consts::PI;

use crate::shared::{
    Refusal, Solid, collect_face_ids, revolve_xz_wire_partial, shell_open,
};
use truck_craft::modeling::{Point3, Surface, Vector3, Wire, builder};

pub fn build() -> Result<Solid, Refusal> {
    let center = Point3::new(6.0, 0.0, 0.0);
    let seed = builder::vertex(Point3::new(6.0, 0.0, 2.0));
    let profile: Wire = builder::revolve(
        &seed,
        center,
        Vector3::unit_y(),
        builder::SweepAngle::Closed,
        4,
    );
    let half = revolve_xz_wire_partial(&profile, PI, 8)?;
    let open = collect_face_ids(&half, |face| {
        matches!(face.surface(), Surface::Plane(_))
            && face
                .vertex_iter()
                .all(|vertex| vertex.point().y.abs() < 1.0e-6)
    })?;
    shell_open(&half, &open, 0.5)
}
