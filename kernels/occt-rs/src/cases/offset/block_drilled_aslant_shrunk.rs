use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Ax2, Dir, Pnt};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

const LEAN_DEG: f64 = 30.0;
const SHRINKAGE: f64 = 1.5;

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
    let block = box_from_origin(40.0, 30.0, 20.0)?;
    let (s, c) = LEAN_DEG.to_radians().sin_cos();
    let start = Pnt::new(20.0 - 30.0 * s, 15.0, 10.0 - 30.0 * c);
    let ax = Ax2::new(start, Dir::new(s, 0.0, c)?, Dir::new(c, 0.0, -s)?)?;
    let drill = cylinder(ax, 4.0, 60.0)?;
    let drilled = unwrap_single_solid(cut(&block, &drill)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &drilled,
        -SHRINKAGE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the block drilled aslant".into());
    }
    ensure_solid(maker.shape().clone())
}
