//! One extruded rational circle, three analytic cylinders.
use crate::{
    params::param,
    shared::{e, swept::level},
};
use springrep::{
    boolean::{difference, union},
    math::{Frame, Vec2, Vec3},
    primitive::cylinder,
    profile::{NamedSegment, Profile, Segment},
    sweep::extrude,
    topo::Brep,
};
use std::f64::consts::FRAC_1_SQRT_2;

pub fn build() -> Result<Brep, String> {
    let (s, c) = param("angle", 37.).to_radians().sin_cos();
    let axis = Vec3::new(s, 0., c);
    let tilted = Frame::from_axis(axis * -30., axis).map_err(e)?;
    let upright = level(-30., param("seam", 0.).to_radians());
    let ends = [
        Vec2::new(6., 0.),
        Vec2::new(0., 6.),
        Vec2::new(-6., 0.),
        Vec2::new(0., -6.),
    ];
    let profile = Profile::outline(
        (0..4)
            .map(|i| {
                let (a, b) = (ends[i], ends[(i + 1) % 4]);
                NamedSegment::new(
                    Segment::Bezier {
                        ctrl: vec![a, a + b, b],
                        weights: vec![1., FRAC_1_SQRT_2, 1.],
                    },
                    "wall",
                )
            })
            .collect(),
    );
    let outer = extrude(&profile, &upright, 60., "upright").map_err(e)?;
    let mut cross = union(&outer, &cylinder(&tilted, 6., 60., "tilted").map_err(e)?).map_err(e)?;
    for frame in [upright, tilted] {
        cross = difference(&cross, &cylinder(&frame, 4., 60., "bore").map_err(e)?).map_err(e)?;
    }
    Ok(cross)
}
