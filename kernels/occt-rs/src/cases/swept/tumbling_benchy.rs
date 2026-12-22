//! #3DBenchy tumbled along a spline.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no continuous solid sweep under simultaneous roll, pitch and yaw along a \
         spline: its prism, revolution and pipe operations cannot construct the envelope of a \
         tumbling solid"
            .into(),
    ))
}
