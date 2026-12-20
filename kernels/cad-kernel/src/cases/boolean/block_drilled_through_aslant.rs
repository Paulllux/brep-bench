//! A block `length` × `width` × `height` at the origin, drilled through from top to bottom by a
//! hole of radius `radius` whose axis passes through (`x`, `y`, `height`/2) and leans `tilt`
//! degrees from z toward the direction `turn` degrees from +x. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's where not given
//! (`boolean/box-minus-through-cylinder`).

use crate::params::param;
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 10.), param("width", 10.), param("height", 10.));
    let (tilt, turn) = (param("tilt", 0.).to_radians(), param("turn", 0.).to_radians());
    let (radius, x, y) = (param("radius", 3.), param("x", 5.), param("y", 5.));
    let solid = block([0., 0., 0.], [length, width, height])?;
    let along = [tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos()];
    // the drill runs past both faces: each end's disc wholly beyond its face, and 1 more
    let reach = (height / 2. + radius * tilt.sin()) / tilt.cos() + 1.;
    let from = [x - reach * along[0], y - reach * along[1], height / 2. - reach * along[2]];
    let drill = prism(&disc(from, along, radius), 0., 2. * reach)?;
    Ok(combined(&solid, &drill, Op::Cut, 0.)?)
}
