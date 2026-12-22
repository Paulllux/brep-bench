//! An oloid: the convex hull of two circles, each through the other's centre.
use crate::shared::e;
use springrep::loft::{Section, loft_developable};
use springrep::math::{Frame, Vec2, Vec3};
use springrep::profile::Profile;
use springrep::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let circle = Profile::circle(Vec2::ZERO, 20.);
    let other = Frame::new(Vec3::X * 10., Vec3::Y, Vec3::X).map_err(e)?;
    let sections = [
        Section::new(circle.clone(), Frame::WORLD),
        Section::new(circle, other),
    ];
    loft_developable(&sections, "oloid").map_err(e)
}
