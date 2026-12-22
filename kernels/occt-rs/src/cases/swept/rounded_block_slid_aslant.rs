//! A block with every edge rounded, slid aslant.

use crate::helpers::box_corners;
use crate::sweep::{slid, unified, united};
use crate::Refusal;
use occt_gp::Pnt;
use occt_offset::{JoinType, MakeOffsetShape, OffsetMode};
use occt_topo::Shape;

const ROUND: f64 = 1.0;
const SLIDE: (f64, f64, f64) = (8.0, 5.0, 3.0);

pub fn build() -> Result<Shape, Refusal> {
    let core = box_corners(Pnt::new(1.0, 1.0, 1.0), Pnt::new(9.0, 5.0, 3.0))?;
    let swept = unified(&united(&slid(&core, SLIDE, &[])?)?);
    let mut grown = MakeOffsetShape::new();
    grown.perform_by_join(
        &swept,
        ROUND,
        1e-7,
        OffsetMode::Skin,
        false,
        false,
        JoinType::Arc,
        false,
    );
    if !grown.is_done() {
        return Err(Refusal(
            "MakeOffsetShape could not grow the box's sweep by 1".into(),
        ));
    }
    Ok(grown.shape().clone())
}
