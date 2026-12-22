//! The common part of two vaults on the square |x| ≤ 3, |y| ≤ 3 of the plane z = 0, one under the
//! parabolic cylinder z = 5 − x²/3 and the other under z = 5 − y²/3: their roofs cross along both
//! diagonals, the four arms meeting at the crown (0, 0, 5) with one tangent plane.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::geom::{Rigid, V};
use cad_kernel::nurbs::BSpline;
use cad_kernel::topo::Brep;
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

const HALF: f64 = 3.;

pub fn build() -> Result<Brep, String> {
    // the first vault's section: the parabola from height 2 up to 5 and down again, its Bézier's
    // middle pole at 8, over the square's width
    let (l, r): (V, V) = ([-HALF, 0., 2.], [HALF, 0., 2.]);
    let roof = BSpline::new(2, vec![0., 0., 0., 1., 1., 1.], vec![l, [0., 0., 8.], r])?;
    let (a, b) = ([-HALF, 0., 0.], [HALF, 0., 0.]);
    let section = Profile { origin: a, normal: [0., 1., 0.], names: vec![], loops: vec![vec![
        ProfileEdge::Spline(Arc::new(roof)),
        ProfileEdge::Line { a: r, b },
        ProfileEdge::Line { a: b, b: a },
        ProfileEdge::Line { a, b: l },
    ]] };
    let vault = prism(&section, -HALF, HALF)?;
    // and the second is the first turned a quarter about z
    let across = vault.moved(&Rigid::turn([0.; 3], [0., 0., 1.], FRAC_PI_2));
    Ok(combined(&vault, &across, Op::Common, 0.)?)
}
