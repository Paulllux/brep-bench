//! Two half-round ears flush with the sides of the base, drilled in one pass.
use std::f64::consts::PI;

use springrep::boolean::{difference, union};
use springrep::math::Vec2;
use springrep::profile::{NamedSegment, Profile};
use springrep::sweep::extrude;
use springrep::topo::Brep;

use crate::shared::boolean::{between, rod};
use crate::shared::{e, frame, parts::line};

pub fn build() -> Result<Brep, String> {
    let mut fork = between([-20., -12., 0.], [20., 12., 8.], "base")?;
    let ear = Profile::outline(vec![
        line((-12., 8.), (12., 8.), "foot"),
        line((12., 8.), (12., 30.), "right"),
        NamedSegment::arc(Vec2::new(0., 30.), 12., 0., PI, "crown"),
        line((-12., 30.), (-12., 8.), "left"),
    ]);
    for (x, name) in [(-12., "first"), (6., "second")] {
        let yz = frame([x, 0., 0.], [1., 0., 0.], [0., 1., 0.])?;
        let plate = extrude(&ear, &yz, 6., name).map_err(e)?;
        fork = union(&fork, &plate).map_err(e)?;
    }
    let drill = rod([-13., 0., 30.], [1., 0., 0.], 5., 26., "pin")?;
    difference(&fork, &drill).map_err(e)
}
