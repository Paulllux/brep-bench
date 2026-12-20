//! A block `length` × `width` × `height` at the origin, drilled through from top to bottom by a
//! hole of radius `radius` whose axis passes through (`x`, `y`, `height`/2) and leans `tilt`
//! degrees from z toward the direction `turn` degrees from +x; the hole's wall then deleted, the
//! top and the bottom closing over the ellipses its two ends are. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given (`edit/hole-deleted`).
//!
//! The drilled block is the box, a `prism`, cut by the drill, a `prism` of a `disc`; the wall is
//! picked by a point on it and deleted (`defeature::deleted`).

use crate::params::param;
use crate::sketch::{block, deleted_through};
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 20.), param("width", 10.), param("height", 10.));
    let (tilt, turn) = (param("tilt", 0.).to_radians(), param("turn", 0.).to_radians());
    let (radius, x, y) = (param("radius", 3.), param("x", 10.), param("y", 5.));
    let solid = block([0., 0., 0.], [length, width, height])?;
    let along = [tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos()];
    // the drill runs past both faces: each end's disc wholly beyond its face, and 1 more
    let reach = (height / 2. + radius * tilt.sin()) / tilt.cos() + 1.;
    let from = [x - reach * along[0], y - reach * along[1], height / 2. - reach * along[2]];
    let drill = prism(&disc(from, along, radius), 0., 2. * reach)?;
    let drilled = combined(&solid, &drill, Op::Cut, 0.)?;
    // a point on the wall at mid-height: `radius` from the axis, level, square to the lean
    deleted_through(&drilled, &[[x - radius * turn.sin(), y + radius * turn.cos(), height / 2.]])
}
