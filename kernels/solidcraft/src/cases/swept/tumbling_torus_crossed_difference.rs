//! Refused. The torus moves by two turns about skew axes at once, so no line of it stays fixed and
//! its sweep's boundary is an envelope of no simpler kind; this case takes one such sweep from
//! another. The kernel's sweeps of a solid take one slide, turn or screw at a time, or carry a ball
//! or an upright solid of revolution along a curve without turning it, and an envelope computed
//! here would be geometry made outside the kernel.
use crate::Refusal;
use crate::solids::Body;

pub fn build() -> Result<Body, Refusal> {
    Err("no layer (solidcraft-kernel, solidcore-ops, solidcore) sweeps a solid under this \
         motion (their sweeps of one take one slide, turn or screw at a time, or carry a ball \
         or an upright solid of revolution along a curve without turning it) or has an \
         envelope: the tumbling torus's sweep is bounded by the envelope of its places, which \
         no sweep of a profile makes"
        .into())
}
