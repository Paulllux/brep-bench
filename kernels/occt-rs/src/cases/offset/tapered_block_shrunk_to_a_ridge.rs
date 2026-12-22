use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeSolid;
use occt_brepfill::api::ThruSections;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::{Shape, ShapeEnum, Shell, Wire};

fn rect_wire(hx: f64, hy: f64, z: f64) -> Result<Wire, Refusal> {
    polygon_wire(&[
        Pnt::new(-hx, -hy, z),
        Pnt::new(hx, -hy, z),
        Pnt::new(hx, hy, z),
        Pnt::new(-hx, hy, z),
    ])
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
    let k = 20.0 * 15.0_f64.to_radians().tan();
    let w_bot = rect_wire(12.0, 8.0, 0.0)?;
    let w_top = rect_wire(12.0 - k, 8.0 - k, 20.0)?;
    let mut loft = ThruSections::new(true, true, 1e-6);
    loft.check_compatibility(false);
    loft.add_wire(&w_bot);
    loft.add_wire(&w_top);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not build the tapered block".into());
    }

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        loft.shape(),
        -4.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to shrink the tapered block to a ridge".into());
    }
    ensure_solid(maker.shape().clone())
}
