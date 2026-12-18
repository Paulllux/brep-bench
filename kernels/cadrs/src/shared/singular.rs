//! What the cadrs implementations of the singular cases share: cutting away everything on one
//! side of a plane; the ball and the cylinder of the three Viviani cases whose curve runs through
//! the ball's poles; the cylinder and the cone along its wall of the three cases that put one
//! there.
use crate::bench::{ball, cut, extrude, p3, revolve, v3, P3, V3};
use crate::Refusal;
use cadrs_kernel::{Axis, BodyId, DefaultKernel, Kernel, Loop, Plane, Primitive, Profile};

/// `body` less everything on the side `normal` points to of the plane through `point`: cut
/// with a block sketched as a square of side 60 on that plane, centred on `point`, and extruded
/// 30 along `normal` (the bodies cut here lie within 20 of the origin).
pub fn cut_beyond(
    k: &mut DefaultKernel,
    body: BodyId,
    point: P3,
    normal: V3,
) -> Result<BodyId, Refusal> {
    let s = Profile::of(Plane::square_to(point, normal), vec![Loop::rectangle(-30.0, -30.0, 30.0, 30.0)]);
    let tool = extrude(k, &s, 30.0)?;
    cut(k, body, tool)
}

/// The ball of `radius` about `center` with its poles on the axis through `center` along `dir`
/// (cadrs's sphere primitive, its seam on the side the sketch plane through that axis would put
/// it).
pub fn ball_about(
    k: &mut DefaultKernel,
    center: P3,
    dir: V3,
    radius: f64,
) -> Result<BodyId, Refusal> {
    Ok(k.primitive(&Primitive::ball_about(center, dir, radius))?.first()?)
}

/// The ball of radius 10 about the origin with its poles on the z axis, at (0, 0, ±10), and its
/// seam through (10, 0, 0): cadrs's sphere primitive as it comes.
pub fn viviani_ball_poled(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    ball(k, p3(0.0, 0.0, 0.0), 10.0)
}

/// The cylinder of radius 5 about the line x = 0, y = 5, from z = −12 to z = 12: the circle on
/// the plane z = −12, its sketch x axis along −y so that the circle's seam is on the line
/// x = 0, y = 0, extruded 24 up.
pub fn viviani_cylinder_poled(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let on = Plane::new(p3(0.0, 5.0, -12.0), v3(0.0, -1.0, 0.0), v3(0.0, 0.0, 1.0));
    extrude(k, &Profile::of(on, vec![Loop::circle([0.0, 0.0], 5.0)]), 24.0)
}

/// The cylinder of radius 10 about the z axis from z = 0 to z = 10: the circle on the Top plane,
/// its seam on the line x = 10, y = 0, extruded 10 up.
pub fn wall_cylinder(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    extrude(k, &Profile::of(Plane::xy(0.0), vec![Loop::circle([0.0, 0.0], 10.0)]), 10.0)
}

/// The cone on the line x = −10, y = 0, its base of radius 5 on the plane z = 0 and its apex at
/// (−10, 0, 10): the triangle (−10, 0), (−5, 0), (−10, 10) sketched on the Front plane and
/// revolved a whole turn about that line (as cadrs's cone primitive is made), so that its seam
/// is the ruling from (−5, 0, 0), on its side toward +x.
pub fn cone_along_the_wall(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let foot = Loop::polygon(&[[-10.0, 0.0], [-5.0, 0.0], [-10.0, 10.0]]);
    let s = Profile::of(Plane::xz(0.0), vec![foot]);
    revolve(k, &s, Axis::new(p3(-10.0, 0.0, 0.0), v3(0.0, 0.0, 1.0)), None)
}
