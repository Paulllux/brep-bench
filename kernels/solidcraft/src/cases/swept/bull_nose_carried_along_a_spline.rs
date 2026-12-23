//! Refused. The bull-nose mill leans 30° from upright and is carried by a frame that turns with the
//! curve's tangent, so it turns relative to its own axis as it goes: no screw or turn about its
//! axis carries it, and the groove's walls are the envelope of the leaning mill's side and round
//! over the motion, touching it along a curve that moves on it from instant to instant. The
//! kernel's sweeps of a solid take one slide, turn or screw at a time, or carry a ball or an
//! upright solid of revolution along a curve without turning it, and its sweeps of a profile carry
//! a plane section along the path, none of which is that envelope; computed here it would be
//! geometry made outside the kernel.
use crate::Refusal;
use crate::solids::Body;

pub fn build() -> Result<Body, Refusal> {
    Err("no layer (solidcraft-kernel, solidcore-ops, solidcore) sweeps a solid under this \
         motion (their sweeps of one take one slide, turn or screw at a time, or carry a ball \
         or an upright solid of revolution along a curve without turning it) or has an \
         envelope: the leaning mill turns with the curve, so the groove's walls are the \
         envelope of its side and round over the motion, which no plane section of it swept \
         along the curve makes"
        .into())
}
