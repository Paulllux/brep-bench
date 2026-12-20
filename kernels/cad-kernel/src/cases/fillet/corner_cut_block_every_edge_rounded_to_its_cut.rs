//! The box from the origin to (20, 14, 10), its corner at the origin cut off by the plane through
//! (6, 0, 0), (0, 4, 0) and (0, 0, 2), all fifteen of its edges rounded to 3.:
//! the cut's triangle shrinks to the point where the corner's ball touches it.
use cad_kernel::build::hull;
use cad_kernel::geom::tolerance;
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let block = hull(&[[6., 0., 0.], [0., 4., 0.], [0., 0., 2.], [20., 0., 0.], [0., 14., 0.],
                       [0., 0., 10.], [20., 14., 0.], [20., 0., 10.], [0., 14., 10.], [20., 14., 10.]])?;
    let every: Vec<usize> = (0..block.edges().len()).collect();
    Ok(rounded(&block, &every, 3., tolerance(block.size()))?)
}
