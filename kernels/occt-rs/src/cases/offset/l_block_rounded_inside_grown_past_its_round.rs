use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Shape, ShapeEnum, Shell};

const OUTLINE: [[f64; 2]; 6] = [
    [0.0, 0.0],
    [20.0, 0.0],
    [20.0, 5.0],
    [5.0, 5.0],
    [5.0, 15.0],
    [0.0, 15.0],
];
const THICKNESS: f64 = 8.0;
const INSIDE_X: f64 = 5.0;
const INSIDE_Y: f64 = 5.0;
const ROUND: f64 = 4.0;
const GROWTH: f64 = 5.0;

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
    let pts: Vec<Pnt> = OUTLINE.iter().map(|&[x, y]| Pnt::new(x, y, 0.0)).collect();
    let base = polygon_face(&pts)?;
    let plate = extrude(base.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))?;
    let corner: Vec<Edge> = all_edges(&plate)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| (p.x() - INSIDE_X).abs() < 1e-9 && (p.y() - INSIDE_Y).abs() < 1e-9)
        })
        .collect();
    let rounded = unwrap_single_solid(fillet_edges(&plate, &corner, ROUND)?);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &rounded,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the rounded L-block past its round".into());
    }
    ensure_solid(maker.shape().clone())
}
