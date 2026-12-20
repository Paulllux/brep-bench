//! The block on the rectangle from (−12, −8, 0) to (12, 8, 0), 20 tall, its four sides leaning 15° in
//! toward its middle as they rise, shrunk by 4: its top closes to a ridge 8 long.
use cad_kernel::build::hull;
use cad_kernel::offset::{shrunk, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (a, b, h, lean, d) = (12., 8., 20., 15f64.to_radians().tan(), 4.);
    // the block: the convex hull of its floor's corners and its top's, each side leaning in
    let k = h * lean;
    let corners: Vec<[f64; 3]> = [(0., a, b), (h, a - k, b - k)].iter()
        .flat_map(|&(z, x, y)| [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]]).collect();
    Ok(shrunk(&hull(&corners)?, d, Join::Round)?)
}
