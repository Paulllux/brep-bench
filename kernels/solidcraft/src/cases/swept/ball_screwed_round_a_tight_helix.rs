//! The solid a ball of radius 2 fills as its centre runs along the helix of radius 1.5 about the z
//! axis from (1.5, 0, 0), right-handed and rising 3 a turn, for two turns: a ball has no
//! orientation to keep, so the ball screwed about the z axis.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it does not
//! certify a ball's leading face clear of itself along a screw, and here it is not. The helix turns
//! tighter than the ball, so the screw sweep of the ball's forward-moving great disc runs through
//! itself, and the solid's boundary is that sweep's envelope trimmed where it meets itself. What it
//! lacks computed here would be geometry made outside the kernel.
use crate::solids::*;

pub fn build() -> R<Body> {
    screwed_ball(1.0)
}

/// The ball's sweep with every length `s` times as long.
pub fn screwed_ball(s: f64) -> R<Body> {
    let ball = solidcraft_kernel::sphere(v3(1.5 * s, 0.0, 0.0), 2.0 * s)?;
    screwed_z(&ball, 3.0 * s, 0.0, 720.0)
}
