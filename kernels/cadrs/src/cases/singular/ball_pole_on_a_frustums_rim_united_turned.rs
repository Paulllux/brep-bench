//! A solid frustum about the z axis, from radius 30 at z = 0 to radius 10 at z = 10, and a ball
//! of radius 10 centred on (0, −10, 0) on its foot, its top pole at (0, −10, 10) on the
//! frustum's top rim: the two united (`singular/ball-pole-on-a-frustums-rim-united` turned a
//! quarter turn clockwise about z, its seams left where they were).
//! The ball is cadrs's sphere primitive, its poles on the line through its centre along z and its
//! seam toward +x, along the frustum's top rim; the frustum its outline sketched on the Front
//! plane and revolved a whole turn about z (how cadrs's cone primitive is made, whose seam would
//! be toward +y, where the ball is not), so that its seam is on its side toward +x, as the case
//! asks.
use crate::bench::{ball, p3, revolve, union, v3};
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, DefaultKernel, Loop, Plane, Profile};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let outline = Loop::polygon(&[[0.0, 0.0], [30.0, 0.0], [10.0, 10.0], [0.0, 10.0]]);
    let s = Profile::of(Plane::xz(0.0), vec![outline]);
    let frustum = revolve(k, &s, Axis::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0)), None)?;
    let b = ball(k, p3(0.0, -10.0, 0.0), 10.0)?;
    union(k, frustum, b)
}
