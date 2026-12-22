use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_geom::{Curve, Ellipse, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

const HALF_SIDE: f64 = 10.0;
const EQUATOR: f64 = 6.0;
const POLE: f64 = 3.0;
const SHRINKAGE: f64 = 1.0;

fn oblate_spheroid() -> Result<Shape, Refusal> {
    let frame = Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::NY, D::X);
    let el = Arc::new(Curve::Ellipse(Ellipse::new(frame, EQUATOR, POLE)?));
    let arc = MakeEdge::curve_params(&el, -FRAC_PI_2, FRAC_PI_2)?.edge()?.clone();
    let axis = MakeEdge::from_points(&Pnt::new(0.0, 0.0, POLE), &Pnt::new(0.0, 0.0, -POLE))?
        .edge()?
        .clone();
    let wire = MakeWire::from_edges(&[arc, axis])?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&frame))));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let mut solid = revolve(
        face.as_shape(),
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::from_d(D::Z)),
        2.0 * PI,
    )?;
    if occt_gprop::volume_properties(&solid, false, false)?.mass() < 0.0 {
        solid = solid.reversed();
    }
    Ok(solid)
}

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
    let cube = box_corners(
        Pnt::new(-HALF_SIDE, -HALF_SIDE, -HALF_SIDE),
        Pnt::new(HALF_SIDE, HALF_SIDE, HALF_SIDE),
    )?;
    let cavity = oblate_spheroid()?;
    let hollow = unwrap_single_solid(cut(&cube, &cavity)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &hollow,
        -SHRINKAGE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the box with a spheroidal cavity".into());
    }
    ensure_solid(maker.shape().clone())
}
