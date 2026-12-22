use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::brep::tool as bt;
use occt_topo::top_exp::{self, Explorer};
use occt_topo::{Edge, Shape, ShapeEnum, Shell};

const CORNER_RADIUS: f64 = 2.0;
const FLOOR: f64 = 4.0;
const GROWTH: f64 = 3.0;

fn rounded_box(lo: Pnt, hi: Pnt, radius: f64) -> Result<Shape, Refusal> {
    let b = box_corners(lo, hi)?;
    let vertical: Vec<Edge> = all_edges(&b)
        .into_iter()
        .filter(|e| {
            let (v1, v2) = top_exp::vertices(e, false);
            let p1 = bt::pnt(&v1);
            let p2 = bt::pnt(&v2);
            (p1.x() - p2.x()).abs() < 1e-9 && (p1.y() - p2.y()).abs() < 1e-9
        })
        .collect();
    fillet_edges(&b, &vertical, radius)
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
    let block = box_corners(Pnt::new(-20.0, -15.0, 0.0), Pnt::new(20.0, 15.0, 10.0))?;
    let cutter = rounded_box(
        Pnt::new(-10.0, -7.0, FLOOR),
        Pnt::new(10.0, 7.0, 11.0),
        CORNER_RADIUS,
    )?;
    let pocketed = unwrap_single_solid(cut(&block, &cutter)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &pocketed,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the pocketed block past its corners".into());
    }
    ensure_solid(maker.shape().clone())
}
