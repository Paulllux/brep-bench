use crate::helpers::{cut, cylinder};
use crate::Refusal;
use occt_gp::{gp, Ax2, Pnt};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let body = cylinder(Ax2::from_pnt_dir(gp::ORIGIN, gp::DZ), 5.0, 10.0)?;
    let drill = cylinder(
        Ax2::from_pnt_dir(Pnt::new(0.999999, 0.0, -1.0), gp::DZ),
        4.0,
        12.0,
    )?;
    cut(&body, &drill)
}
