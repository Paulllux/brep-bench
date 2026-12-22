use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

const GROWTH: f64 = 1.0;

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
    let corners = [
        Pnt::new(3.0, 3.0, 3.0),
        Pnt::new(3.0, -3.0, -3.0),
        Pnt::new(-3.0, 3.0, -3.0),
        Pnt::new(-3.0, -3.0, 3.0),
    ];
    let tris = [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]];

    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for [i, j, k] in tris {
        let f = polygon_face(&[corners[i], corners[j], corners[k]])?;
        sewing.add(f.as_shape())?;
    }
    sewing.perform()?;
    let shells = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !shells.more() {
        return Err("Sewing made no shell of the tetrahedron".into());
    }
    let shell = Shell::from_shape_unchecked(shells.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        solid.as_shape(),
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the tetrahedron".into());
    }
    ensure_solid(maker.shape().clone())
}
