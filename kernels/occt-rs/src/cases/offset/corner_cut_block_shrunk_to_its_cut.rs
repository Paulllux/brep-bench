use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

fn corner_cut_block(size: (f64, f64, f64), cut: (f64, f64, f64)) -> Result<Shape, Refusal> {
    let (x, y, z) = size;
    let (a, b, c) = cut;
    let faces = [
        polygon_face(&[
            Pnt::new(a, 0.0, 0.0),
            Pnt::new(0.0, b, 0.0),
            Pnt::new(0.0, y, 0.0),
            Pnt::new(x, y, 0.0),
            Pnt::new(x, 0.0, 0.0),
        ])?,
        polygon_face(&[
            Pnt::new(0.0, 0.0, z),
            Pnt::new(x, 0.0, z),
            Pnt::new(x, y, z),
            Pnt::new(0.0, y, z),
        ])?,
        polygon_face(&[
            Pnt::new(a, 0.0, 0.0),
            Pnt::new(x, 0.0, 0.0),
            Pnt::new(x, 0.0, z),
            Pnt::new(0.0, 0.0, z),
            Pnt::new(0.0, 0.0, c),
        ])?,
        polygon_face(&[
            Pnt::new(x, y, 0.0),
            Pnt::new(0.0, y, 0.0),
            Pnt::new(0.0, y, z),
            Pnt::new(x, y, z),
        ])?,
        polygon_face(&[
            Pnt::new(0.0, y, 0.0),
            Pnt::new(0.0, b, 0.0),
            Pnt::new(0.0, 0.0, c),
            Pnt::new(0.0, 0.0, z),
            Pnt::new(0.0, y, z),
        ])?,
        polygon_face(&[
            Pnt::new(x, 0.0, 0.0),
            Pnt::new(x, y, 0.0),
            Pnt::new(x, y, z),
            Pnt::new(x, 0.0, z),
        ])?,
        polygon_face(&[
            Pnt::new(a, 0.0, 0.0),
            Pnt::new(0.0, 0.0, c),
            Pnt::new(0.0, b, 0.0),
        ])?,
    ];
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for f in &faces {
        sewing.add(f.as_shape())?;
    }
    sewing.perform()?;
    let shells = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !shells.more() {
        return Err("Sewing made no shell of the corner-cut block".into());
    }
    let shell = Shell::from_shape_unchecked(shells.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

fn ensure_solid(shape: Shape) -> Result<Shape, Refusal> {
    if shape.shape_type() == ShapeEnum::Shell {
        let mut solid = MakeSolid::from_shells(&[Shell::from_shape_unchecked(shape)])?
            .solid()
            .clone();
        if let Ok(vp) = occt_gprop::volume_properties(solid.as_shape(), false, false) {
            if vp.mass() < 0.0 {
                solid = solid.reversed();
            }
        }
        return Ok(solid.into_shape());
    }
    Ok(shape)
}

pub fn build() -> Result<Shape, Refusal> {
    let solid = corner_cut_block((30.0, 20.0, 16.0), (12.0, 8.0, 4.0))?;
    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        -6.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the corner-cut block to its cut".into());
    }
    ensure_solid(maker.shape().clone())
}
