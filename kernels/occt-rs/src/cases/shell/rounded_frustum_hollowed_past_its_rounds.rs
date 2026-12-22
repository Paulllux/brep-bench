use crate::helpers::*;
use crate::Refusal;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_topo::top_exp::Explorer;
use occt_topo::{Builder, Edge, Shape, ShapeEnum, Shell};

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
    let solid = MakeOneAxis::cone(6.0, 3.0, 6.0)?.solid()?.into_shape();
    let rims: Vec<Edge> = all_edges(&solid)
        .into_iter()
        .filter(|e| {
            edge_midpoint(e).is_some_and(|p| {
                (p.z().abs() < 1e-6 && (p.x().hypot(p.y()) - 6.0).abs() < 1e-6)
                    || ((p.z() - 6.0).abs() < 1e-6 && (p.x().hypot(p.y()) - 3.0).abs() < 1e-6)
            })
        })
        .collect();
    let solid = fillet_edges(&solid, &rims, 1.5)?;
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
        return Err("MakeOffsetShape declined to shrink the rounded frustum".into());
    }
    let outer = only_shell(&solid)?;
    let inner = only_shell(maker.shape())?.reversed();
    let result = Builder.make_solid();
    Builder.add(result.as_shape(), outer.as_shape())?;
    Builder.add(result.as_shape(), inner.as_shape())?;
    Ok(result.into_shape())
}
