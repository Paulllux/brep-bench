//! Refused. Seen from the blank the tooth turns about two skew axes at once, and the tooth space's
//! flanks are the envelope of its planar flanks over that motion. The kernel's sweeps of a solid
//! take one slide, turn or screw at a time, or carry a ball or an upright solid of revolution along
//! a curve without turning it, and its sweeps of a profile follow a line, a screw, a revolve or a
//! path's own frame, none of which is this motion; an envelope computed here would be geometry made
//! outside the kernel.
use crate::Refusal;
use crate::solids::Body;

pub fn build() -> Result<Body, Refusal> {
    Err("no layer (solidcraft-kernel, solidcore-ops, solidcore) sweeps a solid under this \
         motion (their sweeps of one take one slide, turn or screw at a time, or carry a ball \
         or an upright solid of revolution along a curve without turning it) or has an \
         envelope: the tooth space's flanks are the envelope of the pinion tooth's flanks under \
         turns about two skew axes at once, which no sweep of a profile along a line, a screw, \
         a revolve or a path makes"
        .into())
}
