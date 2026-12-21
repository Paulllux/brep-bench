//! A block `length` × `width` × `height` from the origin, drilled through from top to bottom by a
//! hole of radius `radius` whose axis passes through (`x`, `y`, `height`/2) and leans `tilt`
//! degrees from z toward the direction `turn` degrees from +x; then the hole's wall deleted, the
//! top and the bottom closing over its two ends. Its numbers from `BREP_BENCH_PARAMS`, the public
//! instance's where not given (`edit/hole-deleted`).
use crate::params::param;
use crate::shared::edit::faces_nearest;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, height) = (param("length", 20.0), param("width", 10.0), param("height", 10.0));
    let (tilt, turn) = (param("tilt", 0.0).to_radians(), param("turn", 0.0).to_radians());
    let (radius, x, y) = (param("radius", 3.0), param("x", 10.0), param("y", 5.0));
    let along = v3(tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos());
    // the drill runs past both faces: each end's disc wholly beyond its face, and 1 more
    let reach = (height / 2.0 + radius * tilt.sin()) / tilt.cos() + 1.0;
    let from = v3(x - reach * along.x, y - reach * along.y, height / 2.0 - reach * along.z);
    let drill = solidcraft_kernel::cylinder(from, along, radius, 2.0 * reach)?;
    let drilled = cut(&block((0.0, 0.0, 0.0), (length, width, height))?, &drill)?;
    // the wall, by a point on it at mid-height: level, square to the lean
    let wall = v3(x - radius * turn.sin(), y + radius * turn.cos(), height / 2.0);
    solidcraft_kernel::delete_faces(&drilled, &faces_nearest(&drilled, &[wall])?)
}
