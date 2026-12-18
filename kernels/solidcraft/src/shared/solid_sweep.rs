//! What the swept cases built with solidcore-ops' sweep of a solid share: a body placed at a
//! screw's starting turn, the screw itself, and a rigid frame for the cases turned off the
//! coordinate axes.
//!
//! solidcore-ops' `swept_volume` is the kernel's sweep of a solid: everything a body passes
//! through under a slide, a turn or a screw. `screw_cut` is the stock less that, the way a lathe
//! cuts a thread.
use crate::bench::{rotated, translated};
use crate::Refusal;
use solidcore_ops::swept_volume::Motion;
use solidcore_ops::Body;

/// `body`, drawn at a screw's turn of 0°, carried to its turn of `from` degrees along the screw
/// about the z axis that rises `per_turn` a turn.
pub fn at_turn(body: Body, from: f64, per_turn: f64) -> Result<Body, Refusal> {
    translated(rotated(body, [0.0; 3], [0.0, 0.0, 1.0], from)?, [0.0, 0.0, per_turn * from / 360.0])
}

/// The screw about the line through `point` along `axis`, right-handed, rising `per_turn` a turn,
/// from its turn of `from` degrees to that of `to`.
pub fn screw(point: [f64; 3], axis: [f64; 3], from: f64, to: f64, per_turn: f64) -> Motion {
    Motion::Screw { point, axis, angle: (to - from).to_radians(), rise: per_turn * (to - from) / 360.0 }
}

/// The screw about the z axis rising `per_turn` a turn, from `from` degrees to `to`.
pub fn z_screw(from: f64, to: f64, per_turn: f64) -> Motion {
    screw([0.0; 3], [0.0, 0.0, 1.0], from, to, per_turn)
}

/// The rigid motion that puts the point (x, y, z) at x·u + y·v + z·w, for unit `u`, `v`, `w`
/// square to one another and right-handed: the frame's rows, as the kernel's transforms take
/// them (a point is a row, moved by the matrix on its right).
pub fn frame(u: [f64; 3], v: [f64; 3], w: [f64; 3]) -> [[f64; 4]; 4] {
    [[u[0], u[1], u[2], 0.0], [v[0], v[1], v[2], 0.0], [w[0], w[1], w[2], 0.0], [0.0, 0.0, 0.0, 1.0]]
}

/// The rod about the z axis of radius 5 from z = 0 to z = 20 less everything the box from `a` to
/// `b` passes through along the screw about the z axis rising `per_turn` a turn, from its turn of
/// `from` degrees to that of `to`: solidcore-ops' `screw_cut`.
pub fn bar_cut(a: [f64; 3], b: [f64; 3], per_turn: f64, from: f64, to: f64) -> Result<Body, Refusal> {
    let rod = solidcore_ops::make_cylinder([0.0; 3], 5.0, 20.0)?;
    let bar = at_turn(solidcore_ops::make_box(a, [b[0] - a[0], b[1] - a[1], b[2] - a[2]])?, from, per_turn)?;
    Ok(solidcore_ops::swept_volume::screw_cut(&rod, &bar, &z_screw(from, to, per_turn))?)
}
