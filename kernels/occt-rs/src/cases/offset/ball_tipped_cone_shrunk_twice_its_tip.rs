use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax2, Pnt, D};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let height = 12.0 - 2.0 * 5.0_f64.sqrt() - 2.0;
    cone(
        Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, 2.0), D::Z, D::X),
        height / 2.0,
        0.0,
        height,
    )
}
