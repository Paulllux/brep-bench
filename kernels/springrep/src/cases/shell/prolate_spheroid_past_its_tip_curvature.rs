//! Shell a closed spheroid inward through the polar curvature limit.
use crate::{
    params::param,
    shared::shell::{line, shelled, turned_whole},
};
use springrep::{
    edit::Wall,
    math::Vec2,
    profile::{NamedSegment, Segment},
    topo::Brep,
};
use std::f64::consts::{FRAC_PI_2, PI};

pub fn build() -> Result<Brep, String> {
    let arc = Segment::Ellipse {
        center: Vec2::ZERO,
        rotation: FRAC_PI_2,
        major: 10.,
        minor: 4.,
        start: PI,
        sweep: PI,
    };
    let body = turned_whole(
        vec![
            NamedSegment::new(arc, "skin"),
            line([0., 10.], [0., -10.], "axis"),
        ],
        "spheroid",
    )?;
    shelled(&body, &[], param("thickness", 2.), Wall::Inward, "shell")
}
