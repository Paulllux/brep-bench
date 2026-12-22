//! A hollow pipe elbow of radii 3 and 4 about the circle of radius 20 about z, from +x round toward
//! +y to within `gap` of closing, sewn from separate faces: each sheet in two halves of its turn,
//! each half in four patches round the tube, the second half's cuts 45° on from the first's; and a
//! ring at each end, its circles starting 22.5° round. Its numbers from `BREP_BENCH_PARAMS`.
use crate::params::param;
use cad_kernel::build::{face, revolve, Profile, ProfileEdge};
use cad_kernel::geom::{tolerance, Frame, Rigid, Surface, V};
use cad_kernel::offset::sheet_of;
use cad_kernel::sew::sewn;
use cad_kernel::topo::Brep;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, TAU};

const UP: V = [0., 0., 1.];
/// The centre of the tube's section where it starts, in the plane y = 0.
const CENTRE: V = [20., 0., 0.];
const RADII: [f64; 2] = [3., 4.];

/// The section's plane where the pipe starts, its angle `v` round the tube from +x toward +z.
fn section(v: f64) -> Frame {
    Frame::new(CENTRE, [0., -1., 0.], [v.cos(), 0., v.sin()])
}

/// The patch of the torus of tube radius `q` from `u` on by `turn` about z and from `v` on by a
/// quarter round the tube: the round face of the quarter disk turned.
fn patch(q: f64, u: f64, turn: f64, v: f64) -> Result<Brep, String> {
    let frame = section(v);
    let quarter = Profile { origin: CENTRE, normal: frame.z, names: vec![], loops: vec![vec![
        ProfileEdge::Line { a: CENTRE, b: frame.at([q, 0., 0.]) },
        ProfileEdge::Arc { frame, r: q, span: Some([0., FRAC_PI_2]) },
        ProfileEdge::Line { a: frame.at([0., q, 0.]), b: CENTRE },
    ]] };
    let wedge = revolve(&quarter.moved(&Rigid::turn([0.; 3], UP, u)), [0.; 3], UP, turn)?;
    let round = wedge.faces().iter().position(|f| matches!(f.surface, Surface::Torus(..)))
        .ok_or("a quarter disk turned with no round face")?;
    Ok(sheet_of(&wedge, &[round])?)
}

pub fn build() -> Result<Brep, String> {
    let end = TAU - param("gap", 0.001);
    let mut pieces = Vec::new();
    for q in RADII {
        for (u, cut) in [(0., 0.), (end / 2., FRAC_PI_4)] {
            for j in 0..4 {
                pieces.push(patch(q, u, end / 2., cut + FRAC_PI_2 * j as f64)?);
            }
        }
    }
    let frame = section(FRAC_PI_8);
    let ring = Profile { origin: CENTRE, normal: frame.z, names: vec![],
        loops: RADII.map(|r| vec![ProfileEdge::Arc { frame, r, span: None }]).into_iter().rev().collect() };
    for u in [0., end] {
        pieces.push(face(&ring.moved(&Rigid::turn([0.; 3], UP, u)))?);
    }
    Ok(sewn(&pieces, tolerance(48.))?)
}
