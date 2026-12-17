//! The upper semicircle turns into a half torus. Move its annular face down 2.
use std::f64::consts::PI;

use springrep::edit::move_faces_by;
use springrep::math::{Transform, Vec3};
use springrep::topo::Brep;

use crate::shared::shell::{arc, line, turned_whole};
use crate::shared::{e, edit::faces};

pub fn build() -> Result<Brep, String> {
    let half = turned_whole(
        vec![
            line([6., 0.], [14., 0.], "flat"),
            arc([10., 0.], 4., 0., PI, "tube"),
        ],
        "ring",
    )?;
    let flat = faces(&half, &["ring.flat"])?;
    move_faces_by(&half, &flat, &Transform::translation(Vec3::Z * -2.)).map_err(e)
}
