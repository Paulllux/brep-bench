use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Ax2, Pnt, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

const HALF_SIDE: f64 = 10.0;
const HEIGHT: f64 = 10.0;
const BORE_RADIUS: f64 = 3.0;
const FLOOR: f64 = 2.0;
const GROWTH: f64 = 4.0;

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
    let block = box_corners(
        Pnt::new(-HALF_SIDE, -HALF_SIDE, 0.0),
        Pnt::new(HALF_SIDE, HALF_SIDE, HEIGHT),
    )?;
    let drill = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, FLOOR), D::Z, D::X),
        BORE_RADIUS,
        HEIGHT - FLOOR + 1.0,
    )?;
    let bored = unwrap_single_solid(cut(&block, &drill)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &bored,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the blind-bored block past its bore".into());
    }
    ensure_solid(maker.shape().clone())
}
