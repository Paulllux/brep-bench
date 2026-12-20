//! The block on the rectangle from (−20, −15, 0) to (20, 15, 0), 20 tall, its four sides drafted 3°
//! in toward its middle as they rise, shrunk by 1/2: every point at least 1/2 inside it.
use cad_kernel::build::hull;
use cad_kernel::offset::{shrunk, Join};
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (a, b, h, lean, d) = (20., 15., 20., 3f64.to_radians().tan(), 0.5);
    // the block: the convex hull of its floor's corners and its top's, each side leaning in
    let k = h * lean;
    let corners: Vec<[f64; 3]> = [(0., a, b), (h, a - k, b - k)].iter()
        .flat_map(|&(z, x, y)| [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]]).collect();
    Ok(shrunk(&hull(&corners)?, d, Join::Round)?)
}
