//! A pipe of circular section, radius `section`, along the helix of radius `radius` about the z
//! axis that rises `pitch` a turn, starting at (`radius`, 0, 0) and turning right-handed for
//! `turns` turns (not necessarily whole), square to the path, its ends flat. Its numbers from
//! `BREP_BENCH_PARAMS`, the public instance's (`sweep/helical-pipe`) where not given.
//!
//! SolidCraft's coil, as `sweep/helical-pipe`: its helical sweep of a disc drawn square to the
//! helix where it starts. The sweep is a screw motion about the z axis, which carries the helix's
//! tangent along with the section, so the section stays square to the helix and the ends are flat.
use crate::params::param;
use crate::solids::*;
use solidcraft_kernel::sweep_helix;
use std::f64::consts::TAU;

pub fn build() -> R<Body> {
    let radius = param("radius", 10.0);
    let pitch = param("pitch", 5.0);
    let turns = param("turns", 3.0);
    let section = param("section", 1.0);
    let tangent = v3(0.0, TAU * radius, pitch);
    let plane = Plane::from_normal(v3(radius, 0.0, 0.0), tangent)
        .ok_or_else(|| KernelError::Invalid("the section's plane".into()))?;
    sweep_helix(&plane, &disc((0.0, 0.0), section), Vec3::ZERO, Vec3::Z, pitch, turns)
}
