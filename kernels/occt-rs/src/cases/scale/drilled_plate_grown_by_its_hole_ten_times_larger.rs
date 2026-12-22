use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum};

const HALF_SIDE: f64 = 100.0;
const THICKNESS: f64 = 40.0;
const HOLE_RADIUS: f64 = 30.0;
const GROWTH: f64 = 30.0;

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

pub fn build() -> Result<Shape, Refusal> {
    let plate = box_corners(
        Pnt::new(-HALF_SIDE, -HALF_SIDE, 0.0),
        Pnt::new(HALF_SIDE, HALF_SIDE, THICKNESS),
    )?;
    let drill = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, -10.0), D::Z, D::X),
        HOLE_RADIUS,
        THICKNESS + 20.0,
    )?;
    let drilled = unwrap_single_solid(cut(&plate, &drill)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &drilled,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the drilled plate".into());
    }
    Ok(maker.shape().clone())
}
