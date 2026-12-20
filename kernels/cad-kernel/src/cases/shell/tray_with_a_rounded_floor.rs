//! A block `length` × `width` × `height` at the origin, its four upright edges and the four edges
//! of its floor rounded to `round`, shelled inward to a wall `thickness` thick, open at its top.
//! Its numbers from `BREP_BENCH_PARAMS`, the public instance's where not given.
//!
//! The eight edges, each found by its middle, rounded in one call; then the top named as the
//! opening and the rest shelled in.
use crate::params::param;
use crate::sketch::{block, faces_through};
use cad_kernel::geom::tolerance;
use cad_kernel::offset::{shelled, Join, Side};
use cad_kernel::query::Located;
use cad_kernel::rounds::rounded;
use cad_kernel::topo::Brep;

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 20.), param("width", 14.), param("height", 10.));
    let (round, thickness) = (param("round", 2.), param("thickness", 1.));
    let body = block([0., 0., 0.], [length, width, height])?;
    let tol = tolerance(body.size());
    let located = Located::new(&body, tol);
    let through = |at: [f64; 3]| {
        (0..body.edges().len() as u32)
            .find(|&e| located.edge_gap(e, at) <= tol && located.nearest(e, at).1 <= tol)
            .map(|e| e as usize)
            .ok_or_else(|| format!("no edge through {at:?}"))
    };
    let (x, y, z) = (length / 2., width / 2., height / 2.);
    let middles = [[0., 0., z], [length, 0., z], [0., width, z], [length, width, z],
                   [x, 0., 0.], [x, width, 0.], [0., y, 0.], [length, y, 0.]];
    let edges = middles.iter().map(|&m| through(m)).collect::<Result<Vec<_>, _>>()?;
    let tray = rounded(&body, &edges, round, tol)?;
    let open = faces_through(&tray, &[[x, y, height]])?;
    Ok(shelled(&tray, &open, thickness, Side::In, Join::Round)?)
}
