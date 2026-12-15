//! The box [−2, 2] × [−2, 2] × [0, 1] bored through by the square [−1, 1]², united with a plug of
//! height 1 on the diamond with corners (±3/2, 0) and (0, ±3/2), which leaves four triangular
//! openings through the full height.
use crate::solids::*;

pub fn build() -> R<Body> {
    let stock = block((-2.0, -2.0, 0.0), (2.0, 2.0, 1.0))?;
    let bored = cut(&stock, &block((-1.0, -1.0, -1.0), (1.0, 1.0, 2.0))?)?;
    let diamond = polygon(&[(1.5, 0.0), (0.0, 1.5), (-1.5, 0.0), (0.0, -1.5)]);
    let plug = extrude(&Plane::XY, diamond, 0.0, 1.0)?;
    union(&bored, &plug)
}
