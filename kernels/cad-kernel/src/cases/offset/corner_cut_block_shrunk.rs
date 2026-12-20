//! The box from the origin to (30, 20, 12), its corner at the origin cut off by the plane through
//! (12, 0, 0), (0, 8, 0) and (0, 0, 4), shrunk by 3: the cut the same triangle at half its size.
use cad_kernel::build::hull;
use cad_kernel::offset::{shrunk, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let ([x, y, z], [a, b, c]) = ([30., 20., 12.], [12., 8., 4.]);
    // the box's corners but the one at the origin, and the cut's three
    let block = hull(&[[a, 0., 0.], [0., b, 0.], [0., 0., c], [x, 0., 0.], [0., y, 0.], [0., 0., z],
                       [x, y, 0.], [x, 0., z], [0., y, z], [x, y, z]])?;
    Ok(shrunk(&block, 3., Join::Round)?)
}
