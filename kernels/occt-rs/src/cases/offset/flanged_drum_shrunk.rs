use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Ax2, Pnt, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

const RADIUS: f64 = 8.0;
const HEIGHT: f64 = 6.0;
const FLANGE_BOTTOM: f64 = 2.2;
const FLANGE_TOP: f64 = 3.8;
const FLANGE_RADIUS: f64 = 11.0;
const SHRINKAGE: f64 = 1.0;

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
    let drum = cylinder_z(RADIUS, HEIGHT)?;
    let flange = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, FLANGE_BOTTOM), D::Z, D::X),
        FLANGE_RADIUS,
        FLANGE_TOP - FLANGE_BOTTOM,
    )?;
    let fused = unwrap_single_solid(fuse(&drum, &flange)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &fused,
        -SHRINKAGE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the flanged drum".into());
    }
    ensure_solid(maker.shape().clone())
}
