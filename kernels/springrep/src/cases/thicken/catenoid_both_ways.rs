//! Interpolate the catenary, revolve the open curve and thicken on both sides.
use crate::shared::{e, offset::xz, thicken::thickened_sheet};
use springrep::{
    geom::BSpline,
    math::Vec3,
    profile::{NamedSegment, Segment},
    sheet,
    topo::Brep,
};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let params: Vec<_> = (0..=256).map(|i| i as f64 / 128. - 1.).collect();
    let points: Vec<_> = params
        .iter()
        .map(|u| Vec3::new(4. * u.cosh(), 4. * u, 0.))
        .collect();
    let curve = BSpline::interpolate_at(&points, &params).map_err(e)?;
    let run = [NamedSegment::new(
        Segment::Spline {
            curve,
            reversed: false,
        },
        "meridian",
    )];
    let middle = sheet::revolve(&run, &xz()?, Vec3::ZERO, Vec3::Z, TAU, "catenoid").map_err(e)?;
    thickened_sheet(&middle, 0.5, 0.5)
}
