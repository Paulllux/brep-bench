//! SolidCraft's Shell (`shell`) hollows a body inward to a wall of the thickness, opening the faces
//! picked by points on them.
use crate::solids::*;

pub fn build() -> R<Body> {
    let outline = [(0.0, 0.0), (60.0, 0.0), (60.0, 20.0), (20.0, 20.0), (20.0, 40.0), (0.0, 40.0)];
    let block = extrude(&Plane::XY, polygon(&outline), 0.0, 20.0)?;
    // the six upright edges, the inside one at (20, 20) among them, each picked by its middle
    let uprights = outline.map(|(x, y)| v3(x, y, 10.0));
    let rounded = solidcraft_kernel::fillet(&block, &uprights, 5.0)?;
    // the bottom's rim, now one tangent chain: picked on one side and followed all round
    let rim = solidcraft_kernel::tangent_chain(&rounded, &[v3(30.0, 0.0, 0.0)])?;
    let floored = solidcraft_kernel::fillet(&rounded, &rim, 4.0)?;
    solidcraft_kernel::shell(&floored, &[v3(10.0, 10.0, 20.0)], 2.0)
}
