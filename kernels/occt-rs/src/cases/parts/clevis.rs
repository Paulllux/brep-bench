use crate::helpers::{box_corners, cut, cylinder, fuse};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

fn rod(x: f64, radius: f64, length: f64) -> Result<Shape, Refusal> {
    cylinder(
        Ax2::from_pnt_dir(Pnt::new(x, 0.0, 30.0), gp::DX),
        radius,
        length,
    )
}

pub fn build() -> Result<Shape, Refusal> {
    let mut part = box_corners(Pnt::new(-20.0, -12.0, 0.0), Pnt::new(20.0, 12.0, 8.0))?;
    for &x in &[-12.0, 6.0] {
        let ear_rect = box_corners(Pnt::new(x, -12.0, 8.0), Pnt::new(x + 6.0, 12.0, 30.0))?;
        let ear_top = rod(x, 12.0, 6.0)?;
        let ear = fuse(&ear_rect, &ear_top)?;
        part = fuse(&part, &ear)?;
    }
    cut(&part, &rod(-13.0, 5.0, 26.0)?)
}
