//! A closed pipe of radius 1 along the trefoil C(t) = 10 (4 cos 2t, 4 sin 2t, 3 cos 3t) /
//! (5 − 3 sin 3t), 0 ≤ t ≤ 2π: its disc square to the curve all the way round, with no ends.
use cad_kernel::geom::{tolerance, Surface, V};
use cad_kernel::sew::sewn;
use cad_kernel::topo::Brep;
use cad_kernel::util::space::{cross, scale, sub, unit};
use cad_kernel::{family, Run, Sheet, Stations, Wall, NODES};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const RADIUS: f64 = 1.;
/// How many pieces half the curve's parameter is read in, six stations each: between them the
/// disc's centre and its two radius vectors are the degree-five polynomials through their values.
const PIECES: usize = 72;

/// The curve's point at `t` and its derivative there.
fn trefoil(t: f64) -> (V, V) {
    let ((s2, c2), (s3, c3)) = ((2. * t).sin_cos(), (3. * t).sin_cos());
    let (over, d_over) = (5. - 3. * s3, -9. * c3);
    let point = scale([40. * c2, 40. * s2, 30. * c3], 1. / over);
    let d = sub([-80. * s2, 80. * c2, -90. * s3], scale(point, d_over));
    (point, scale(d, 1. / over))
}

/// The pipe's wall over `from` to `from` + π: the disc's circle carried along the curve, a face
/// family over its parameter, its two end discs left off.
fn wall(from: f64) -> Result<Brep, String> {
    let step = PI / PIECES as f64;
    let spans: Vec<[f64; 2]> =
        (0..PIECES).map(|j| [from + step * j as f64, from + step * (j + 1) as f64]).collect();
    let at = spans.iter().map(|&[a, b]| NODES.map(|t| (a + b) / 2. + t * (b - a) / 2.)).collect();
    let stations = Arc::new(Stations::new(spans, at)?);
    // at each station the whole circle, from its level radius vector round: the curve is nowhere
    // upright, so that vector comes back to where it started
    let nodes = stations.at.iter().flatten().map(|&t| {
        let (centre, d) = trefoil(t);
        let along = unit(d);
        let first = scale(unit(cross([0., 0., 1.], along)), RADIUS);
        [centre, first, cross(along, first)].concat().into_iter().chain([TAU]).collect()
    }).collect();
    let sheet = Sheet::new(Run::Round, stations, nodes, true)?;
    let tube = family(&[vec![Wall { sheet: Arc::new(sheet), name: "pipe".into() }]], 0., None)?;
    Ok(tube.filter_faces(|_, f| !matches!(f.surface, Surface::Plane(..))))
}

pub fn build() -> Result<Brep, String> {
    // two halves sewn at the circles they share, so the pipe closes on itself with no discs
    Ok(sewn(&[wall(0.)?, wall(PI)?], tolerance(50.))?)
}
