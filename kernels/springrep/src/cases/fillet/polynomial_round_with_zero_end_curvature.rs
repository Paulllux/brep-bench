//! Extrude the specified section with its exact degree-seven Bézier corner.
use crate::shared::e;
use springrep::{
    math::{Frame, Vec2},
    profile::{NamedSegment, Profile, Segment},
    sweep::extrude,
    topo::Brep,
};

pub fn build() -> Result<Brep, String> {
    // X and Y in the common degree-seven Bernstein basis, scaled by 35.
    let ctrl = [
        (0., 0.),
        (5., 0.),
        (10., 0.),
        (15., 2.),
        (20., 7.),
        (22., 15.),
        (22., 25.),
        (22., 35.),
    ]
    .map(|(x, y)| Vec2::new(10. + 3. * (x - 22.) / 35., 3. * y / 35.));
    let section = Profile::outline(vec![
        NamedSegment::line(Vec2::ZERO, ctrl[0], "bottom"),
        NamedSegment::new(
            Segment::Bezier {
                ctrl: ctrl.to_vec(),
                weights: vec![1.; 8],
            },
            "round",
        ),
        NamedSegment::line(ctrl[7], Vec2::new(10., 8.), "right"),
        NamedSegment::line(Vec2::new(10., 8.), Vec2::new(0., 8.), "top"),
        NamedSegment::line(Vec2::new(0., 8.), Vec2::ZERO, "left"),
    ]);
    extrude(&section, &Frame::WORLD, 6., "block").map_err(e)
}
