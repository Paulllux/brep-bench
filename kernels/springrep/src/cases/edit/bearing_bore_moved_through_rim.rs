//! Translate the bore wall across the disk's breakout threshold.
use crate::params::param;
use crate::shared::{at, e, edit::faces};
use springrep::{
    boolean::difference,
    edit::move_faces_by,
    math::{Frame, Transform, Vec3},
    primitive::cylinder,
    topo::Brep,
};

pub fn build() -> Result<Brep, String> {
    let d = 6. + (2. * param("breakout", 1.) - 1.) * param("step", 1.);
    let disk = cylinder(&Frame::WORLD, 10., 6., "disk").map_err(e)?;
    let bore = cylinder(&at([4., 0., -1.]), 4., 8., "bore").map_err(e)?;
    let part = difference(&disk, &bore).map_err(e)?;
    move_faces_by(
        &part,
        &faces(&part, &["bore.side"])?,
        &Transform::translation(Vec3::X * (d - 4.)),
    )
    .map_err(e)
}
