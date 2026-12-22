use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_geom::{Curve, Ellipse, Plane, Surface};
use occt_gp::{Ax2, Ax3, Pnt, Vec3, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::{Shape, ShapeEnum, Shell};
use std::sync::Arc;

const A: f64 = 5.0;
const B: f64 = 3.0;
const HEIGHT: f64 = 10.0;
const SHRINKAGE: f64 = 2.5;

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
    let ax = Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::Z, D::X);
    let el = Arc::new(Curve::Ellipse(Ellipse::new(ax, A, B)?));
    let edge = MakeEdge::curve(&el)?.edge()?.clone();
    let wire = MakeWire::from_edges(&[edge])?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&ax))));
    let end = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let cyl = extrude(end.as_shape(), Vec3::new(0.0, 0.0, HEIGHT))?;

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &cyl,
        -SHRINKAGE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the elliptic cylinder past its curvature".into());
    }
    ensure_solid(maker.shape().clone())
}
