//! A pipe of radius `section` along `turns` turns of the helix of radius `radius` and pitch
//! `pitch` about z, from (`radius`, 0, 0); flat ends. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`sweep/helical-pipe`).
use crate::params::param;
use cad_kernel::build::{canal, cut_before};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{scale, unit};
use std::f64::consts::TAU;

pub fn build() -> Result<Brep, String> {
    let (radius, pitch, turns) = (param("radius", 10.), param("pitch", 5.), param("turns", 3.));
    let section = param("section", 1.);
    let (axis_at, axis) = ([0., 0., 0.], [0., 0., 1.]);
    let angle = turns * TAU;
    let start = [radius, 0., 0.];
    let end = [radius * angle.cos(), radius * angle.sin(), turns * pitch];
    // the ball swept along the helix: the disc square to the path screwed along it, with the half
    // ball the ball leaves beyond each end disc
    let rolled = canal(start, section, axis_at, axis, angle, turns * pitch, "pipe")?;
    // the path's tangent where it has turned by `a`: each end disc lies square to it
    let tangent = |a: f64| unit([-TAU * radius * a.sin(), TAU * radius * a.cos(), pitch]);
    // the half balls cut off at those discs, the cutters only as large as holds a half ball, and
    // clear of the next turn of the pipe
    let reach = 1.5 * section;
    let rolled = cut_before(&rolled, start, tangent(0.), reach, 0.)?;
    Ok(cut_before(&rolled, end, scale(tangent(angle), -1.), reach, 0.)?)
}
