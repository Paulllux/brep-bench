//! A plate, the box from (−15, −15, 0) to (15, 15, 4), with a hole punched through it by a coil
//! spring slid without turning along (3, 1, 18). The spring is everything a ball of radius 0.4
//! passes through as its centre runs along the helix of radius 2 about the z axis from (2, 0, −12),
//! right-handed and rising 1.5 a turn, for three turns.
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it: it cannot take in the
//! spring, built as the helical pipe its ball fills with a ball at each end, whose tube is a
//! sweep's surface. Nor does it slide such a face: of curved ones it takes a cylinder, cone, sphere
//! or torus. The hole is bounded by the silhouettes of the spring's coils, and those computed here
//! would be geometry made outside the kernel.
use crate::bench::{cut, fuse_all};
use crate::shared::sweep::pipe_along_helix;
use crate::Refusal;
use solidcore_ops::swept_volume::{swept_volume, Motion};
use solidcore_ops::{make_box, make_sphere, Body};

pub fn build() -> Result<Body, Refusal> {
    let plate = make_box([-15.0, -15.0, 0.0], [30.0, 30.0, 4.0])?;
    // the helix ends three turns up, 4.5 above its start
    let ends = [make_sphere([2.0, 0.0, -12.0], 0.4)?, make_sphere([2.0, 0.0, -7.5], 0.4)?];
    let spring = fuse_all([pipe_along_helix(0.4, 2.0, -12.0, 1.5, 3.0)?].into_iter().chain(ends))?;
    cut(plate, swept_volume(&spring, &Motion::Slide { by: [3.0, 1.0, 18.0] })?)
}
