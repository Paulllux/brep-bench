//! A plate, the box from (−15, −15, 0) to (15, 15, 4), with a hole punched through it by a tilted
//! box: everything (−2, −1, −8) + a e₁ + b e₂ + c e₃ with |a| ≤ 2, |b| ≤ 1.5 and |c| ≤ 1, its edges
//! along e₁ = (2, 1, 2)/3, e₂ = (−2, 2, 1)/3 and e₃ = (1, 2, −2)/3, slid without turning along (4,
//! 2, 18).
//!
//! Built with the kernel's sweep of a solid (`swept_volume`): the plate less everything the box
//! passes through under the slide. The box is drawn on a plane along its own edges, its section in
//! (a, b) extruded along c.
use crate::solids::*;

pub fn build() -> R<Body> {
    let plate = block((-15.0, -15.0, 0.0), (15.0, 15.0, 4.0))?;
    let e1 = v3(2.0, 1.0, 2.0) * (1.0 / 3.0);
    let e2 = v3(-2.0, 2.0, 1.0) * (1.0 / 3.0);
    // the plane's normal is e₁ × e₂ = −e₃, and the box reaches 1 either side of its middle
    let middle = Plane { origin: v3(-2.0, -1.0, -8.0), x: e1, y: e2 };
    let tilted = extrude(&middle, rect(-2.0, -1.5, 2.0, 1.5), -1.0, 1.0)?;
    cut(&plate, &slid(&tilted, v3(4.0, 2.0, 18.0))?)
}
