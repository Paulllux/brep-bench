//! Carry the notched section and its bore through three quarters of a turn.
use crate::shared::swept::{polygon, twisted};
use springrep::{math::Vec2, profile::Profile, topo::Brep};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let section = polygon(
        &[
            (-4., -3.),
            (4., -3.),
            (4., 3.),
            (1., 3.),
            (1., 2.),
            (-1., 2.),
            (-1., 3.),
            (-4., 3.),
        ],
        "rotor",
    )
    .with_holes(Profile::circle(Vec2::ZERO, 2.).loops);
    twisted(&section, 0., 0., 16., 0.75 * TAU, "rotor")
}
