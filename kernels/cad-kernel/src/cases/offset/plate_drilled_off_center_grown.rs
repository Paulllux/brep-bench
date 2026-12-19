//! The plate `length` × `width` × `thickness` from (−length/2, −width/2, 0), drilled through along
//! z with a hole of radius `radius` whose axis passes through (`x`, `y`, 0), grown by `growth`:
//! every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the public instance's
//! where not given (`offset/drilled-plate-grown`).
use crate::params::param;
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism};
use cad_kernel::offset::{grown, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width) = (param("length", 20.), param("width", 20.));
    let thickness = param("thickness", 4.);
    let (radius, x, y) = (param("radius", 3.), param("x", 0.), param("y", 0.));
    let plate = block([-length / 2., -width / 2., 0.], [length / 2., width / 2., thickness])?;
    // the drill runs 1 past both faces of the plate
    let drill = prism(&disc([x, y, -1.], [0., 0., 1.], radius), 0., thickness + 2.)?;
    Ok(grown(&combined(&plate, &drill, Op::Cut, 0.)?, param("growth", 1.), Join::Round)?)
}
