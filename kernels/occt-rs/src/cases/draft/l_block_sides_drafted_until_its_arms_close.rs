use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_gp::Pnt;
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

const DRAFT_DEG: f64 = 30.0;

fn hip_roof(x0: f64, y0: f64, x1: f64, y1: f64, degrees: f64) -> Result<Shape, Refusal> {
    let w = x1 - x0;
    let d = y1 - y0;
    let lean = degrees.to_radians().tan();
    let p00 = Pnt::new(x0, y0, 0.0);
    let p10 = Pnt::new(x1, y0, 0.0);
    let p11 = Pnt::new(x1, y1, 0.0);
    let p01 = Pnt::new(x0, y1, 0.0);

    let faces = if d < w {
        let half = d / 2.0;
        let rz = half / lean;
        let r0 = Pnt::new(x0 + half, y0 + half, rz);
        let r1 = Pnt::new(x1 - half, y0 + half, rz);
        vec![
            polygon_face(&[p00, p01, p11, p10])?,
            polygon_face(&[p00, p10, r1, r0])?,
            polygon_face(&[p11, p01, r0, r1])?,
            polygon_face(&[p01, p00, r0])?,
            polygon_face(&[p10, p11, r1])?,
        ]
    } else {
        let half = w / 2.0;
        let rz = half / lean;
        let r0 = Pnt::new(x0 + half, y0 + half, rz);
        let r1 = Pnt::new(x0 + half, y1 - half, rz);
        vec![
            polygon_face(&[p00, p01, p11, p10])?,
            polygon_face(&[p01, p00, r0, r1])?,
            polygon_face(&[p10, p11, r1, r0])?,
            polygon_face(&[p00, p10, r0])?,
            polygon_face(&[p11, p01, r1])?,
        ]
    };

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

pub fn build() -> Result<Shape, Refusal> {
    let foot = hip_roof(0.0, 0.0, 20.0, 5.0, DRAFT_DEG)?;
    let upright = hip_roof(0.0, 0.0, 5.0, 15.0, DRAFT_DEG)?;
    let fused = fuse(&foot, &upright)?;
    unify(&fused)
}
