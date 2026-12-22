use crate::helpers::{box_corners, cut};
use crate::Refusal;
use occt_gp::Pnt;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let mut sink = box_corners(Pnt::new(0.0, 0.0, 0.0), Pnt::new(60.0, 40.0, 14.0))?;
    for i in 0..16 {
        let x = 4.0 * i as f64;
        let channel = box_corners(Pnt::new(x - 1.0, -1.0, 4.0), Pnt::new(x + 1.0, 41.0, 15.0))?;
        sink = cut(&sink, &channel)?;
    }
    for j in 0..11 {
        let y = 4.0 * j as f64;
        let channel = box_corners(Pnt::new(-1.0, y - 1.0, 4.0), Pnt::new(61.0, y + 1.0, 15.0))?;
        sink = cut(&sink, &channel)?;
    }
    Ok(sink)
}
