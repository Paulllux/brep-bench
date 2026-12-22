//! A pipe along a helix.
use crate::params::param;
use crate::shared::e;
use springrep::math::{Frame, Vec2, Vec3};
use springrep::profile::Profile;
use springrep::sweep::{Helix, helix};
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let radius = param("radius", 10.0);
    let pitch = param("pitch", 5.0);
    let turns = param("turns", 3.0);
    let section = param("section", 1.0);

    let tau = std::f64::consts::TAU;
    let screw = Helix {
        origin: Vec3::ZERO,
        axis: Vec3::Z,
        rise: pitch / tau,
        sign: 1.,
    };
    let start = Frame::new(
        Vec3::new(radius, 0., 0.),
        Vec3::new(0., radius, screw.rise),
        Vec3::X,
    )
    .map_err(e)?;
    helix(
        &Profile::circle(Vec2::ZERO, 2. * section),
        &start,
        &screw,
        tau * turns,
        "pipe",
    )
    .map_err(e)
}
