use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};

const WIDTH: f64 = 10.0;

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
    let s3 = 3.0_f64.sqrt();
    let corners = [
        Pnt::new(0.0, 0.0, 0.0),
        Pnt::new(10.0, 0.0, 0.0),
        Pnt::new(5.0, 5.0 * s3, 0.0),
        Pnt::new(5.0, 5.0 * s3 / 3.0, 10.0 * (2.0_f64 / 3.0).sqrt()),
    ];
    let mut solid = sphere(corners[0], WIDTH)?;
    for &c in &corners[1..] {
        solid = common(&solid, &sphere(c, WIDTH)?)?;
    }
    let reuleaux = unwrap_single_solid(solid);

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &reuleaux,
        1.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the Reuleaux tetrahedron".into());
    }
    ensure_solid(maker.shape().clone())
}
