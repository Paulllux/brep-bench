//! The outside of a pipe elbow whose bend is tighter than the pipe is thick: the disk of radius 20
//! about (0, 0, 18) in the plane x = 0 turned a quarter turn about the y axis, +z to +x, with a
//! straight leg of length 40 at each end, the cylinders of radius 20 about the line y = 0, z = 18
//! from x = −40 to 0 and about the line x = 18, y = 0 from z = −40 to 0, all joined.
use std::f64::consts::FRAC_PI_2;

use springrep::math::{Vec2, Vec3};
use springrep::profile::Profile;
use springrep::sweep::{Leg, along};
use springrep::topo::Brep;

use crate::shared::{e, frame};

pub fn build() -> Result<Brep, String> {
    // Turn the frame at the origin. Its sketch y points along +z at the start,
    // so the disk's centre follows the bend from (0, 0, 18) to (18, 0, 0).
    let start = frame([-40., 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
    let disk = Profile::circle(Vec2::new(0., 18.), 40.);
    let path = [
        Leg::Line { length: 40. },
        Leg::Turn { angle: FRAC_PI_2, axis: Vec3::Y },
        Leg::Line { length: 40. },
    ];
    along(&disk, &start, &path, "elbow").map_err(e)
}
