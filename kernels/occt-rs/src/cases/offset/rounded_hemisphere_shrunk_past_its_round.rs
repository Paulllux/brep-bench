use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Shape, ShapeEnum, Shell};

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

fn edges_on_circle(shape: &Shape, center: [f64; 3], radius: f64) -> Vec<Edge> {
    all_edges(shape)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                let r = (p.x() - center[0]).hypot(p.y() - center[1]);
                (p.z() - center[2]).abs() < 1e-7 && (r - radius).abs() < 1e-7
            })
        })
        .collect()
}

pub fn build() -> Result<Shape, Refusal> {
    let above = box_corners(Pnt::new(-6.0, -6.0, 0.0), Pnt::new(6.0, 6.0, 6.0))?;
    let half = unwrap_single_solid(common(&sphere(Pnt::new(0.0, 0.0, 0.0), 5.0)?, &above)?);
    let rim = edges_on_circle(&half, [0.0, 0.0, 0.0], 5.0);
    let solid = unwrap_single_solid(fillet_edges(&half, &rim, 1.0)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        -1.5,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the rounded hemisphere".into());
    }
    ensure_solid(maker.shape().clone())
}
