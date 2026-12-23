//! A radius-2 circle swept a quarter turn along an arc of radius 10 about z.
use std::f64::consts::FRAC_PI_2;

use crate::shared::{Refusal, Solid, revolve_xz_wire_partial};
use truck_craft::modeling::{builder, Point3, Vector3, Wire};

pub fn build() -> Result<Solid, Refusal> {
    let center = Point3::new(10.0, 0.0, 0.0);
    let seed = builder::vertex(Point3::new(10.0, 0.0, 2.0));
    let wire: Wire = builder::revolve(
        &seed,
        center,
        Vector3::unit_y(),
        builder::SweepAngle::Closed,
        4,
    );
    revolve_xz_wire_partial(&wire, FRAC_PI_2, 4)
}
