use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Pnt, Vec3};
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::Shape;

const OUTER: f64 = 10.0;
const INNER: f64 = 5.0;
const THICKNESS: f64 = 2.0;
const GROWTH: f64 = 0.5;

pub fn build() -> Result<Shape, Refusal> {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let radius = if i % 2 == 0 { OUTER } else { INNER };
        let turn = (90.0 + 36.0 * i as f64).to_radians();
        pts.push(Pnt::new(radius * turn.cos(), radius * turn.sin(), 0.0));
    }
    let outline = polygon_face(&pts)?;
    let star = extrude(outline.as_shape(), Vec3::new(0.0, 0.0, THICKNESS))?;

    let mut maker = MakeOffsetShape::new();
    maker.perform_by_join(
        &star,
        GROWTH,
        1e-7,
        OffsetMode::Skin,
        true,
        false,
        JoinType::Arc,
        false,
    );
    if !maker.is_done() || maker.shape().is_null() {
        return Err("MakeOffsetShape declined to grow the star prism".into());
    }
    Ok(maker.shape().clone())
}
