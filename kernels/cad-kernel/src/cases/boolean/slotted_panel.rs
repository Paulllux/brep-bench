//! A panel, the box from the origin to (200, 120, 3), with 108 slots right through it in 12
//! columns and 9 rows, cut one after another: slot (i, j) centred at (12 + 16i, 12 + 12j), 12 long
//! in x and 4 wide, the points within 2 of the line 8 long between its round ends' centres.
use crate::sketch::block;
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{prism, Profile, ProfileEdge};
use cad_kernel::geom::Frame;
use cad_kernel::topo::Brep;
use std::f64::consts::{FRAC_PI_2, PI};

const HALF_RUN: f64 = 4.;
const RADIUS: f64 = 2.;

/// The slot centred at (x, y) in the plane z = −1, facing +z: two lines and two half circles.
fn slot(x: f64, y: f64) -> Profile {
    let (a, r) = (HALF_RUN, RADIUS);
    let end = |cx: f64, from: f64| {
        let frame = Frame::new([cx, y, -1.], [0., 0., 1.], [1., 0., 0.]);
        ProfileEdge::Arc { frame, r, span: Some([from, from + PI]) }
    };
    let edges = vec![
        ProfileEdge::Line { a: [x - a, y - r, -1.], b: [x + a, y - r, -1.] },
        end(x + a, -FRAC_PI_2),
        ProfileEdge::Line { a: [x + a, y + r, -1.], b: [x - a, y + r, -1.] },
        end(x - a, FRAC_PI_2),
    ];
    Profile { origin: [x, y, -1.], normal: [0., 0., 1.], loops: vec![edges], names: Vec::new() }
}

pub fn build() -> Result<Brep, String> {
    let mut panel = block([0., 0., 0.], [200., 120., 3.])?;
    // each cutter runs from z = −1 to 4, past both faces of the panel
    for i in 0..12 {
        for j in 0..9 {
            let cutter = prism(&slot(12. + 16. * i as f64, 12. + 12. * j as f64), 0., 5.)?;
            panel = combined(&panel, &cutter, Op::Cut, 0.)?;
        }
    }
    Ok(panel)
}
