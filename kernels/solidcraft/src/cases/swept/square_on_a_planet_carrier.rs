//! Refused. The bar moves by two turns at once, about the z axis and about its own centre carried
//! round it, so no line of it stays fixed: its section sweeps a region bounded by the envelopes of
//! its sides and the trochoids its corners trace. The kernel's sweeps of a solid take one slide,
//! turn or screw at a time, or carry a ball or an upright solid of revolution along a curve without
//! turning it, and it has no envelope and no trochoid; those computed here would be geometry made
//! outside the kernel.
use crate::Refusal;
use crate::solids::Body;

pub fn build() -> Result<Body, Refusal> {
    Err("no layer (solidcraft-kernel, solidcore-ops, solidcore) sweeps a solid under this \
         motion (their sweeps of one take one slide, turn or screw at a time, or carry a ball \
         or an upright solid of revolution along a curve without turning it) or has an \
         envelope: the bar turns about its own centre as that is carried round the z axis, so \
         its sweep is bounded by the envelopes of its sides and the trochoids of its corners"
        .into())
}
