//! The block on the rectangle from (−12, −8, 0) to (12, 8, 0), 20 tall, its four sides leaning 15°
//! in as they rise; all twelve of its edges rounded to 4, a radius at which no ball touches the
//! top: the top is rounded away, and the long sides' rounds meet along a ridge 8 long.
use crate::sketch::named;
use cad_kernel::build::hull;
use cad_kernel::geom::tolerance;
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let k = 20. * 15f64.to_radians().tan();
    let mut corners = Vec::new();
    for (z, a, b) in [(0., 12., 8.), (20., 12. - k, 8. - k)] {
        for (sx, sy) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            corners.push([sx * a, sy * b, z]);
        }
    }
    // each face named apart: a round reads faces of one name as pieces of one face
    let block = named(hull(&corners)?);
    let every: Vec<usize> = (0..block.edges().len()).collect();
    Ok(rounded(&block, &every, 4., tolerance(block.size()))?)
}
