use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_gp::Pnt;
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

const LENGTH: f64 = 30.0;
const WIDTH: f64 = 10.0;
const DRAFT_DEG: f64 = 30.0;

pub fn build() -> Result<Shape, Refusal> {
    let half = WIDTH / 2.0;
    let ridge_z = half / DRAFT_DEG.to_radians().tan();

    let p00 = Pnt::new(0.0, 0.0, 0.0);
    let p10 = Pnt::new(LENGTH, 0.0, 0.0);
    let p11 = Pnt::new(LENGTH, WIDTH, 0.0);
    let p01 = Pnt::new(0.0, WIDTH, 0.0);
    let r0 = Pnt::new(half, half, ridge_z);
    let r1 = Pnt::new(LENGTH - half, half, ridge_z);

    let faces = [
        polygon_face(&[p00, p01, p11, p10])?,
        polygon_face(&[p00, p10, r1, r0])?,
        polygon_face(&[p11, p01, r0, r1])?,
        polygon_face(&[p01, p00, r0])?,
        polygon_face(&[p10, p11, r1])?,
    ];

    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for f in &faces {
        sewing.add(f.as_shape())?;
    }
    sewing.perform()?;
    let shells = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !shells.more() {
        return Err("Sewing made no shell of the hip roof".into());
    }
    let shell = Shell::from_shape_unchecked(shells.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}
