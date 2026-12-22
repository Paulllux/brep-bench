//! The block from (−1, −1, −2) to (1, 1, 2) split by the saddle z = xy and by its tangent plane z =
//! 0 at once: six solids side by side, the two large ones above and below both sheets and four
//! wedges between them, one a quadrant.
use crate::sketch::{block, rectangle};
use cad_kernel::boolean::split;
use cad_kernel::build::{face, sheet};
use cad_kernel::geom::tolerance;
use cad_kernel::nurbs::Net;
use cad_kernel::topo::Brep;

/// How far the sheets reach from the origin along x and y, past the block's sides.
const REACH: f64 = 2.;

pub fn build() -> Result<Brep, String> {
    let solid = block([-1., -1., -2.], [1., 1., 2.])?;
    // the saddle is bilinear: a B-spline patch of degree 1 each way on its four corners
    let (ends, linear) = ([-REACH, REACH], vec![0., 0., 1., 1.]);
    let corners = ends.map(|x| ends.map(|y| [x, y, x * y]).to_vec()).to_vec();
    let saddle = sheet(Net::of(1, 1, linear.clone(), linear, corners, None))?;
    let plane = face(&rectangle([-REACH; 2], [REACH; 2], 0.))?;
    let tol = tolerance(solid.size());
    let mut cells = Vec::new();
    for half in split(&solid, &plane, tol)? {
        cells.extend(split(&half, &saddle, tol)?);
    }
    if cells.len() != 6 {
        return Err(format!("the block split into {} pieces", cells.len()));
    }
    // the six kept as they lie, each with its own faces on the cuts
    Ok(cells[1..].iter().fold(cells[0].clone(), |all, cell| all.joined(cell)))
}
