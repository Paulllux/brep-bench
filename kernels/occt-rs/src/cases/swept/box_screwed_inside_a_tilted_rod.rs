//! A sealed helical tunnel in a tilted rod: a box screwed inside it.

use crate::sweep::moved;
use crate::Refusal;
use occt_gp::{Ax3, Dir, Pnt, Trsf, D};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let upright = super::r#box_screwed_inside_a_rod::build()?;
    let from = Ax3::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::Z, D::X);
    let to = Ax3::new(
        Pnt::new(0.0, 0.0, 0.0),
        Dir::new(1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0)?,
        Dir::new(2.0 / 3.0, -2.0 / 3.0, 1.0 / 3.0)?,
    )?;
    let mut placing = Trsf::new();
    placing.set_displacement(&from, &to);
    moved(&upright, &placing)
}
