use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Ax1, Dir, Pnt, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};
use std::f64::consts::PI;

fn unwrap_single_solid(shape: Shape) -> Shape {
    if shape.shape_type() == ShapeEnum::Compound {
        let mut ex = Explorer::find(&shape, ShapeEnum::Solid);
        if ex.more() {
            let only = ex.current().clone();
            ex.next();
            if !ex.more() {
                return only;
            }
        }
    }
    shape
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
    let block = box_corners(Pnt::new(-20.0, -20.0, 0.0), Pnt::new(20.0, 20.0, 10.0))?;
    let section = polygon_face(&[
        Pnt::new(0.0, 0.0, -1.0),
        Pnt::new(4.0, 0.0, -1.0),
        Pnt::new(4.0, 0.0, 6.0),
        Pnt::new(9.0, 0.0, 11.0),
        Pnt::new(0.0, 0.0, 11.0),
    ])?;
    let mut hole = revolve(
        section.as_shape(),
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::from_d(D::Z)),
        2.0 * PI,
    )?;
    if occt_gprop::volume_properties(&hole, false, false)?.mass() < 0.0 {
        hole = hole.reversed();
    }
    let plate = unwrap_single_solid(cut(&block, &hole)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &plate,
        -1.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the countersunk plate".into());
    }
    ensure_solid(maker.shape().clone())
}
