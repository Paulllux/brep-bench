//! A block `length` × `width` × `height` from the origin, drilled through from top to bottom by a
//! hole of radius `radius` whose axis passes through (`x`, `y`, `height`/2) and leans `tilt`
//! degrees from z toward `turn` degrees from +x. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`boolean/box-minus-through-cylinder`).
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, height) = (param("length", 10.0), param("width", 10.0), param("height", 10.0));
    let (tilt, turn) = (param("tilt", 0.0).to_radians(), param("turn", 0.0).to_radians());
    let (radius, x, y) = (param("radius", 3.0), param("x", 5.0), param("y", 5.0));
    let block = block((0.0, 0.0, 0.0), (length, width, height))?;
    let axis = v3(tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos());
    // the drill reaches past both mouths: their far rims are (height/2 + radius·sin tilt)/cos tilt
    // along the axis from the middle; it runs height/2 farther each way
    let half = (height / 2.0 + radius * tilt.sin()) / tilt.cos() + height / 2.0;
    let start = v3(x, y, height / 2.0) - axis * half;
    let drill = solidcraft_kernel::cylinder(start, axis, radius, 2.0 * half)?;
    cut(&block, &drill)
}
