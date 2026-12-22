use crate::Refusal;
use occt_prim::api::MakeOneAxis;
use occt_topo::{Builder, Shape};

const RADIUS: f64 = 5.0;
const THICKNESS: f64 = 1.0;

pub fn build() -> Result<Shape, Refusal> {
    let outer = MakeOneAxis::sphere(RADIUS + THICKNESS).shell()?;
    let inner = MakeOneAxis::sphere(RADIUS).shell()?.reversed();
    let result = Builder.make_solid();
    Builder.add(result.as_shape(), outer.as_shape())?;
    Builder.add(result.as_shape(), inner.as_shape())?;
    Ok(result.into_shape())
}
