//! Refused. Seen from the gear the tapered worm turns about its axis while that axis turns about
//! the gear's, and the teeth's flanks are the envelope of the worm's thread over that motion. The
//! kernel's sweeps of a solid take one slide, turn or screw at a time, or carry a ball or an
//! upright solid of revolution along a curve without turning it, and its sweeps of a profile follow
//! a line, a screw, a revolve or a path's own frame, none of which is this motion; an envelope
//! computed here would be geometry made outside the kernel.
use crate::Refusal;
use crate::solids::Body;

pub fn build() -> Result<Body, Refusal> {
    Err("no layer (solidcraft-kernel, solidcore-ops, solidcore) sweeps a solid under this \
         motion (their sweeps of one take one slide, turn or screw at a time, or carry a ball \
         or an upright solid of revolution along a curve without turning it) or has an \
         envelope: the face gear's flanks are the envelope of the tapered worm's thread turning \
         about two skew axes at once, which no sweep of a profile along a line, a screw, a \
         revolve or a path makes"
        .into())
}
