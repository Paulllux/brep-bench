//! Shell the ruled transition between two rectangles, removing both caps.
use springrep::edit::Wall;
use springrep::loft::{Section, loft};
use springrep::math::Vec2;
use springrep::profile::Profile;
use springrep::topo::Brep;

use crate::shared::{at, e, shell::shelled};

pub fn build() -> Result<Brep, String> {
    let sections = [
        Section::new(Profile::rect(Vec2::ZERO, 40., 40.), at([0., 0., 0.])),
        Section::new(Profile::rect(Vec2::ZERO, 30., 10.), at([0., 0., 30.])),
    ];
    let hopper = loft(&sections, true, "hopper").map_err(e)?;
    shelled(
        &hopper,
        &["hopper.start", "hopper.end"],
        2.,
        Wall::Inward,
        "shell",
    )
}
