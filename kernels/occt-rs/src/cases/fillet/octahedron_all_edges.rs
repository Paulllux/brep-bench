use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_sewing::Sewing;
use occt_topo::{Explorer, Shape, ShapeEnum, Shell};

const SIZE: f64 = 10.0;

fn octahedron() -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for &sx in &[1.0_f64, -1.0] {
        for &sy in &[1.0_f64, -1.0] {
            for &sz in &[1.0_f64, -1.0] {
                let pts = [
                    Pnt::new(sx * SIZE, 0.0, 0.0),
                    Pnt::new(0.0, sy * SIZE, 0.0),
                    Pnt::new(0.0, 0.0, sz * SIZE),
                ];
                sewing.add(polygon_face(&pts)?.as_shape())?;
            }
        }
    }
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let shell = if sewed.shape_type() == ShapeEnum::Shell {
        Shell::from_shape_unchecked(sewed)
    } else {
        let ex = Explorer::find(&sewed, ShapeEnum::Shell);
        if !ex.more() {
            return Err("Sewing produced no shell for octahedron".into());
        }
        Shell::from_shape_unchecked(ex.current().clone())
    };
    let ms = MakeSolid::from_shells(&[shell])?;
    let mut solid = ms.solid().clone();
    let _ = occt_brepbuilder2::brep_lib::orient_closed_solid(&mut solid);
    Ok(solid.into_shape())
}

fn offset_arc(solid: &Shape, distance: f64) -> Result<Shape, Refusal> {
    let mut target = solid.clone();
    if target.shape_type() == ShapeEnum::Compound {
        let mut ex = Explorer::find(&target, ShapeEnum::Solid);
        if ex.more() {
            let only = ex.current().clone();
            ex.next();
            if !ex.more() {
                target = only;
            }
        }
    }
    let mut os = MakeOffsetShape::new();
    os.perform_by_join(
        &target,
        distance,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !os.is_done() {
        return Err(Refusal(format!(
            "MakeOffsetShape declined to offset by {distance}"
        )));
    }
    let res = os.shape().clone();
    if res.is_null() {
        return Err(Refusal(format!(
            "MakeOffsetShape made no shape for offset {distance}"
        )));
    }
    Ok(res)
}


pub fn build() -> Result<Shape, Refusal> {
    let oct = octahedron()?;
    let shrunk = offset_arc(&oct, -2.0)?;
    offset_arc(&shrunk, 2.0)
}
