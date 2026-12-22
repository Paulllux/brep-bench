//! Continuous torus tumble: near orthogonal thick.

use crate::Refusal;
use occt_topo::Shape;

pub fn build() -> Result<Shape, Refusal> {
    Err(Refusal(
        "occt has no continuous solid sweep under two turns about different axes; its prism, \
         revolution and pipe operations do not construct this torus envelope"
            .into(),
    ))
}
