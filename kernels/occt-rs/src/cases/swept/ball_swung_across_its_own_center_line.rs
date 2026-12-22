//! A ball swung about an axis that passes through it.

use crate::helpers::sphere;
use crate::sweep::{plane, turned, united, SplitCut, SPAN};
use crate::Refusal;
use occt_gp::{Ax1, Pnt, D};
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    let ball = sphere(Pnt::new(1.0, 0.0, 0.0), 2.0)?;
    let cuts = [
        SplitCut::from(plane((0.0, 0.0, 0.0), (0.0, 1.0, 0.0))?),
        SplitCut::from(plane((0.0, 0.0, 0.0), (1.0, 0.0, 0.0))?),
    ];
    united(&turned(&ball, Ax1::from_d(D::Z), 120.0, &cuts, SPAN)?)
}
