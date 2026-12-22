//! Move the shaft's annular shoulder down to the groove center.
use crate::shared::{at, e, edit::faces};
use springrep::{
    boolean::{difference, union},
    edit::move_faces_by,
    math::{Frame, Transform, Vec3},
    primitive::{cylinder, torus},
    topo::Brep,
};

pub fn build() -> Result<Brep, String> {
    let base = cylinder(&at([0., 0., -10.]), 10., 14., "base").map_err(e)?;
    let tip = cylinder(&at([0., 0., 4.]), 6., 6., "tip").map_err(e)?;
    let groove = torus(&Frame::WORLD, 10., 2., "groove").map_err(e)?;
    let part = difference(&union(&base, &tip).map_err(e)?, &groove).map_err(e)?;
    move_faces_by(
        &part,
        &faces(&part, &["base.end"])?,
        &Transform::translation(Vec3::Z * -4.),
    )
    .map_err(e)
}
