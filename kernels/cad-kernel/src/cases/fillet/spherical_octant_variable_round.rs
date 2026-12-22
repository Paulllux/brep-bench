//! The positive octant of the spherical wall between the radii 2 and 8 about the origin, its edge
//! along +z rounded by the ball centred at λc of radius λ/2, c = (1/2, 1/2, 1/√2), for every λ: the
//! cone of half angle 30° about c, from where it touches the plane x = 0 to where it touches y = 0,
//! run out to both spheres.
//!
//! Built round the kernel's own varying round (`fillet::roll_varying`), whose section square to the
//! edge is an arc of the ball: a cone about c's is not, the ball touching its envelope along a
//! circle that leans. So the round is made of the cone itself: the corner it takes is the octant's
//! part past the plane through the two lines it touches along, z = √2 (x + y); the octant is cut
//! there and the cone's part of the corner put back.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{cone, kept, revolve, Profile, ProfileEdge};
use cad_kernel::geom::{Frame, V};
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{scale, unit};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_6, SQRT_2};

const RADII: [f64; 2] = [2., 8.];
/// Longer than the cone's axis runs in the wall.
const REACH: f64 = 10.;

pub fn build() -> Result<Brep, String> {
    // the quarter ring in the plane y = 0 from +x up to +z, turned a quarter about z to +y
    let frame = Frame::new([0.; 3], [0., -1., 0.], [1., 0., 0.]);
    let arc = |r: f64| ProfileEdge::Arc { frame, r, span: Some([0., FRAC_PI_2]) };
    let [a, b] = RADII;
    let section = Profile { origin: [0.; 3], normal: [0., -1., 0.], names: vec![], loops: vec![vec![
        ProfileEdge::Line { a: [a, 0., 0.], b: [b, 0., 0.] }, arc(b),
        ProfileEdge::Line { a: [0., 0., b], b: [0., 0., a] }, arc(a),
    ]] };
    let octant = revolve(&section, [0.; 3], [0., 0., 1.], FRAC_PI_2)?;
    let above: V = unit([-SQRT_2, -SQRT_2, 1.]);
    let round = cone([0.; 3], unit([0.5, 0.5, 1. / SQRT_2]), 0., REACH * FRAC_PI_6.tan(), REACH)?;
    let corner = combined(&kept(&octant, [0.; 3], above, 0.)?, &round, Op::Common, 0.)?;
    let below = kept(&octant, [0.; 3], scale(above, -1.), 0.)?;
    Ok(combined(&below, &corner, Op::Union, 0.)?)
}
