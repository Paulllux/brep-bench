use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Ax2, Pnt, D};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Shape, ShapeEnum, Shell};

const DISTANCE: f64 = 1.0;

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
    let plate = cylinder(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, -2.0), D::Z, D::X),
        8.0,
        2.0,
    )?;
    let boss = cone(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::Z, D::X),
        4.0,
        1.0,
        6.0,
    )?;
    let joined = unwrap_single_solid(fuse(&plate, &boss)?);
    let root = edges_on_circle(&joined, [0.0, 0.0, 0.0], 4.0);
    let solid = unwrap_single_solid(fillet_edges(&joined, &root, 1.0)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        DISTANCE,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the filleted cone boss".into());
    }
    ensure_solid(maker.shape().clone())
}
