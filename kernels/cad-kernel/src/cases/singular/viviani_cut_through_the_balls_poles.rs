//! A ball of radius 10 at the origin and a cylinder of radius 5 on the line x = 0, y = 5 from
//! z = −12 to 12, tangent inside the ball at (0, 10, 0): the cylinder cut from the ball. Their
//! curve, Viviani's, runs through the ball's poles at (0, 0, ±10), leaving each along its seam.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, sphere, Profile, ProfileEdge};
use cad_kernel::geom::Frame;
use cad_kernel::topo::Brep;

const RADIUS: f64 = 10.;
const CYLINDER_RADIUS: f64 = RADIUS / 2.;
const HALF_HEIGHT: f64 = 12.;

pub fn build() -> Result<Brep, String> {
    // the ball, its poles on the z axis and its seam through (10, 0, 0), as the case asks
    let ball = sphere([0., 0., 0.], [0., 0., 1.], RADIUS)?;
    // the cylinder: its circle starting from the side towards −y, so its seam is on the z axis
    let foot = [0., CYLINDER_RADIUS, -HALF_HEIGHT];
    let frame = Frame::new(foot, [0., 0., 1.], [0., -1., 0.]);
    let circle = ProfileEdge::Arc { frame, r: CYLINDER_RADIUS, span: None };
    let disc = Profile { origin: foot, normal: [0., 0., 1.], loops: vec![vec![circle]], names: Vec::new() };
    let cylinder = prism(&disc, 0., 2. * HALF_HEIGHT)?;
    Ok(combined(&ball, &cylinder, Op::Cut, 0.)?)
}
