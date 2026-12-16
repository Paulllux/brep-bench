//! A clevis: the base, the box from (−20, −12, 0) to (20, 12, 8), and two ears standing on it, each
//! a plate 6 thick (x from −12 to −6 and from 6 to 12) whose outline in y and z is the rectangle
//! from y = −12 to 12 and z = 8 to 30 under the half disc of radius 12 about (y, z) = (0, 30); the
//! pin's hole, of radius 5, right through both ears along x about the line y = 0, z = 30.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, prism, Profile, ProfileEdge};
use cad_kernel::geom::Frame;
use cad_kernel::topo::Brep;
use std::f64::consts::PI;

const HALF_WIDTH: f64 = 12.;
const BASE: f64 = 8.;
const PIN_HEIGHT: f64 = 30.;
const PIN: f64 = 5.;

/// The ear's outline in the plane x = 0, anticlockwise seen from +x so it faces +x: up its side at
/// y = 12, over the half circle and down the other side.
fn ear() -> Profile {
    let (w, z0, zc) = (HALF_WIDTH, BASE, PIN_HEIGHT);
    // the arc's frame: its x along +y, so its y is +z, and it turns from +y over the top to −y
    let top = Frame::new([0., 0., zc], [1., 0., 0.], [0., 1., 0.]);
    let edges = vec![
        ProfileEdge::Line { a: [0., -w, z0], b: [0., w, z0] },
        ProfileEdge::Line { a: [0., w, z0], b: [0., w, zc] },
        ProfileEdge::Arc { frame: top, r: w, span: Some([0., PI]) },
        ProfileEdge::Line { a: [0., -w, zc], b: [0., -w, z0] },
    ];
    Profile { origin: [0., 0., z0], normal: [1., 0., 0.], loops: vec![edges], names: Vec::new() }
}

pub fn build() -> Result<Brep, String> {
    let base = block([-20., -HALF_WIDTH, 0.], [20., HALF_WIDTH, BASE])?;
    let outline = ear();
    let left = prism(&outline, -12., -6.)?;
    let right = prism(&outline, 6., 12.)?;
    let part = combined(&combined(&base, &left, Op::Union, 0.)?, &right, Op::Union, 0.)?;
    // the pin's drill runs past both ears
    let drill = prism(&disc([-13., 0., PIN_HEIGHT], [1., 0., 0.], PIN), 0., 26.)?;
    Ok(combined(&part, &drill, Op::Cut, 0.)?)
}
