//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a helical groove
//! ground by a wheel carried along the screw about the z axis that rises 30 a turn, from a turn of
//! −90° to one of 330°. The wheel is the spheroid about (10.5, 0, 0) of semi-axes 6, 6 and 1.5, its
//! short axis along (0, cos h, −sin h), h = atan(2π·4.75/30).
//!
//! Asked of the kernel's sweep of a solid (`swept_volume`), which refuses it by name: it takes
//! planes, cylinders, cones, spheres and tori only, and the spheroid (the ball of radius 1
//! stretched) is a NURBS surface. The groove's wall is its envelope over the screw, touching it
//! along none of its plane sections. What it lacks computed here would be geometry made outside the
//! kernel.
use crate::solids::*;

pub fn build() -> R<Body> {
    let rod = zcyl(0.0, 0.0, 5.0, 0.0, 20.0)?;
    let (sin_h, cos_h) = (std::f64::consts::TAU * 4.75 / 30.0).atan().sin_cos();
    let along = v3(0.0, cos_h, -sin_h);
    let across = along.cross(Vec3::X);
    // where x, y and z go, then the move: x stretched 6, y to 6 across, z to 1.5 along the axis
    let stretch = [
        [6.0, 0.0, 0.0, 0.0],
        [6.0 * across.x, 6.0 * across.y, 6.0 * across.z, 0.0],
        [1.5 * along.x, 1.5 * along.y, 1.5 * along.z, 0.0],
        [10.5, 0.0, 0.0, 1.0],
    ];
    let wheel = solidcraft_kernel::transform_matrix(&solidcraft_kernel::sphere(Vec3::ZERO, 1.0)?, stretch)?;
    cut(&rod, &screwed_z(&wheel, 30.0, -90.0, 330.0)?)
}
