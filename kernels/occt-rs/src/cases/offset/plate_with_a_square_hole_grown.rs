use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_geom::{Plane, Surface};
use occt_gp::{Ax2, Ax3, Pnt, Vec3, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::{Shape, ShapeEnum, Shell};
use std::sync::Arc;

const THICKNESS: f64 = 2.0;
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
    let outer = polygon_wire(&[
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(10.0, 0.0, 0.0),
        Pnt::new(10.0, 10.0, 0.0),
        Pnt::new(0.0, 10.0, 0.0),
    ])?;
    let hole = polygon_wire(&[
        Pnt::new(3.0, 3.0, 0.0),
        Pnt::new(3.0, 7.0, 0.0),
        Pnt::new(7.0, 7.0, 0.0),
        Pnt::new(7.0, 3.0, 0.0),
    ])?;
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(
        &Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::Z, D::X),
    ))));
    let mut mf = MakeFace::surface_wire(&pl, &outer, true)?;
    mf.add(&hole)?;
    let face = mf.face_result()?.clone();
    let plate = extrude(face.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))?;

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &plate,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the plate with a square hole".into());
    }
    ensure_solid(maker.shape().clone())
}
