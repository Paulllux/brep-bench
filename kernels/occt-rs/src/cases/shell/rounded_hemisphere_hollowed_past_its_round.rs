use crate::helpers::*;
use crate::Refusal;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_topo::top_exp::Explorer;
use occt_topo::{Builder, Edge, Shape, ShapeEnum, Shell};
use std::f64::consts::FRAC_PI_2;

fn only_shell(shape: &Shape) -> Result<Shell, Refusal> {
    let mut ex = Explorer::find(shape, ShapeEnum::Shell);
    if !ex.more() {
        return Err("no shell".into());
    }
    let found = Shell::from_shape_unchecked(ex.current().clone());
    ex.next();
    if ex.more() {
        return Err("more than one shell".into());
    }
    Ok(found)
}

pub fn build() -> Result<Shape, Refusal> {
    let half = MakeOneAxis::sphere_lat(5.0, 0.0, FRAC_PI_2)?
        .solid()?
        .into_shape();
    let rim: Vec<Edge> = all_edges(&half)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e)
                .is_some_and(|p| p.z().abs() < 1e-6 && (p.x().hypot(p.y()) - 5.0).abs() < 1e-6)
        })
        .collect();
    let solid = fillet_edges(&half, &rim, 1.0)?;
    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        -2.0,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeOffsetShape declined to shrink the rounded hemisphere".into());
    }
    let outer = only_shell(&solid)?;
    let inner = only_shell(maker.shape())?.reversed();
    let result = Builder.make_solid();
    Builder.add(result.as_shape(), outer.as_shape())?;
    Builder.add(result.as_shape(), inner.as_shape())?;
    Ok(result.into_shape())
}
