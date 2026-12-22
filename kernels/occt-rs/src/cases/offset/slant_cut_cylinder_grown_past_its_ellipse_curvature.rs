use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Ax2, Pnt, Vec3, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

const TILT_DEG: f64 = 45.0;
const GROWTH: f64 = 2.5;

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
    let t = TILT_DEG.to_radians().tan();
    let cyl = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, -10.0), D::Z, D::X),
        3.0,
        30.0,
    )?;
    let trace = polygon_face(&[
        Pnt::new(-20.0, -10.0, -20.0 * t),
        Pnt::new(20.0, -10.0, 20.0 * t),
        Pnt::new(20.0, -10.0, -40.0),
        Pnt::new(-20.0, -10.0, -40.0),
    ])?;
    let below = extrude(trace.as_shape(), Vec3::new(0.0, 20.0, 0.0))?;
    let slant = unwrap_single_solid(common(&cyl, &below)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &slant,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the slant-cut cylinder past its curvature".into());
    }
    ensure_solid(maker.shape().clone())
}
