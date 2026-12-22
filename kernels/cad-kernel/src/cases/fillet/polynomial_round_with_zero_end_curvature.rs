//! The block from the origin to (10, 8, 6), its upright edge at (10, 0) blended over its whole
//! height by the curve (10 − 3X(1) + 3X(t), 3Y(t)), X = t − 9/5 t⁵ + 2t⁶ − 4/7 t⁷ and Y = 2t³ − t⁴,
//! from the side y = 0 to the side x = 10, tangent to both and of no curvature at either end.
//!
//! Built round the kernel's lack of a curvature-continuous blend: cad-kernel blends an edge only by
//! a ball (`fillet::roll`, a circular section) or a flat (`fillet::flat_along`). The blend is the
//! same at every height, so the solid is its section swept up: the rectangle with its corner at
//! (10, 0) replaced by the curve, a profile edge the kernel holds exactly. (The piece the blend
//! takes off, cut from the block, is refused: the curve leaves the side x = 10 so nearly along it
//! that the Boolean reads the two faces as one near their edge.)
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::sync::Arc;

const SIZE: [f64; 3] = [10., 8., 6.];
const SCALE: f64 = 3.;
/// X and Y by their coefficients of 1, t, t², … t⁷.
const X: [f64; 8] = [0., 1., 0., 0., 0., -9. / 5., 2., -4. / 7.];
const Y: [f64; 8] = [0., 0., 0., 2., -1., 0., 0., 0.];

/// The Bézier ordinates of the polynomial of degree 7 with the coefficients `a`: the `i`th is
/// Σ C(i, j) / C(7, j) aⱼ over j ≤ i.
fn bezier(a: [f64; 8]) -> [f64; 8] {
    let choose = |n: usize, k: usize| (0..k).fold(1., |c, m| c * (n - m) as f64 / (m + 1) as f64);
    std::array::from_fn(|i| (0..=i).map(|j| choose(i, j) / choose(7, j) * a[j]).sum())
}

pub fn build() -> Result<Brep, String> {
    let (x, y) = (bezier(X), bezier(Y));
    // the curve placed: it ends on the side x = 10
    let poles: Vec<[f64; 3]> =
        (0..8).map(|i| [SIZE[0] - SCALE * (x[7] - x[i]), SCALE * y[i], 0.]).collect();
    let (from, to) = (poles[0], poles[7]);
    let curve = BSpline::new(7, [[0.; 8], [1.; 8]].concat(), poles)?;
    // the section: along y = 0 to where the blend starts, round it, and back by the other sides
    let [right, back] = [[SIZE[0], SIZE[1], 0.], [0., SIZE[1], 0.]];
    let section = Profile { origin: [0.; 3], normal: [0., 0., 1.], names: vec![], loops: vec![vec![
        ProfileEdge::Line { a: [0.; 3], b: from },
        ProfileEdge::Spline(Arc::new(curve)),
        ProfileEdge::Line { a: to, b: right },
        ProfileEdge::Line { a: right, b: back },
        ProfileEdge::Line { a: back, b: [0.; 3] },
    ]] };
    Ok(prism(&section, 0., SIZE[2])?)
}
