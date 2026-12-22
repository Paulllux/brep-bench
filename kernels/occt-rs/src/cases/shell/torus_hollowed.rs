use crate::Refusal;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_prim::api::MakeOneAxis;
use occt_topo::top_exp::Explorer;
use occt_topo::{Builder, Shape, ShapeEnum, Shell};

const MAJOR: f64 = 6.0;
const MINOR: f64 = 2.0;
const THICKNESS: f64 = 0.5;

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
    let solid = MakeOneAxis::torus(MAJOR, MINOR).solid()?.into_shape();
    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &solid,
        -THICKNESS,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() {
        return Err("MakeOffsetShape declined to shrink the torus".into());
    }
    let outer = only_shell(&solid)?;
    let inner = only_shell(maker.shape())?.reversed();
    let result = Builder.make_solid();
    Builder.add(result.as_shape(), outer.as_shape())?;
    Builder.add(result.as_shape(), inner.as_shape())?;
    Ok(result.into_shape())
}
