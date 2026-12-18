//! The wall is every point of the plate within 1.5 of its faces other than the top: the plate
//! less what lies farther than 1.5 from them. That is the plate carried on past its open top,
//! offset 1.5 inward with its concave edges rounded (SolidCraft's `offset_solid`, `round`: the
//! points 1.5 or more inside it), the inset cut from the plate. Where the neck's walls are less
//! than 3 apart the inset has no material, so the neck stays solid; at the neck's mouths the
//! inset's corners are the arcs of radius 1.5 about the neck's concave edges.
use crate::solids::*;

pub fn build() -> R<Body> {
    let outline = [
        (0.0, 0.0), (10.0, 0.0), (10.0, 4.0), (14.0, 4.0), (14.0, 0.0), (24.0, 0.0),
        (24.0, 10.0), (14.0, 10.0), (14.0, 6.0), (10.0, 6.0), (10.0, 10.0), (0.0, 10.0),
    ];
    let plate = extrude(&Plane::XY, polygon(&outline), 0.0, 6.0)?;
    // the plate carried on past its top, so that the inset runs out through the opening
    let past_top = extrude(&Plane::XY, polygon(&outline), 0.0, 9.0)?;
    let inset = solidcraft_kernel::offset_solid(&past_top, -1.5, true)?;
    cut(&plate, &inset)
}
