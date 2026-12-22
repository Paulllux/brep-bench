//! The catenoid turned about z from the meridian ρ = 4 cosh u, z = 4u, −1 ≤ u ≤ 1, thickened by 1/2
//! to each side along its normals, its rims the straight normal segments' cones.
use cad_kernel::build::grid_sheet;
use cad_kernel::geom::{tolerance, Frame, Rigid, Surface, V};
use cad_kernel::nurbs::{arc, interpolate, Net};
use cad_kernel::offset::{thickened, Join};
use cad_kernel::sew::sewn;
use cad_kernel::topo::Brep;
use std::f64::consts::{PI, TAU};

const SCALE: f64 = 4.;
/// How many spans the catenary, no spline itself, is interpolated over in degree 7.
const SPANS: usize = 8;

pub fn build() -> Result<Brep, String> {
    let us: Vec<f64> = (0..=SPANS).map(|i| 2. * i as f64 / SPANS as f64 - 1.).collect();
    let points: Vec<[f64; 3]> = us.iter().map(|u| [SCALE * u.cosh(), 0., SCALE * u]).collect();
    let catenary = interpolate(&points, &us, 7).ok_or("the catenary not interpolated")?;
    // the meridian turned about z as one B-spline sheet, whose offsets the kernel reads (a
    // `revolve`d spline's it does not): each of its poles carried round the circle's
    let circle = arc(&Frame::WORLD, 1., [0., TAU]);
    let turned = |c: &V| catenary.poles.iter().map(|p| [p[0] * c[0], p[0] * c[1], p[2]]).collect();
    let poles = circle.poles.iter().map(turned).collect();
    let weights = circle.weights.as_ref()
        .map(|w| w.iter().map(|&w| vec![w; catenary.poles.len()]).collect());
    let net = Net::of(2, 7, circle.knots.clone(), catenary.knots.clone(), poles, weights);
    // half of it thickened, a flat at each cut; the other half is that one turned half round z, and
    // the two are sewn along the cuts, the flats left off. (Thickened whole, the sheet's two halves
    // are united by the Boolean where they lie flush, which takes nearly all the time.)
    let half = grid_sheet(&net, &[0., PI], &[-1., 1.], &["catenoid".into()], [false, false])?;
    let open = thickened(&half, [-0.5, 0.5], Join::Round)?
        .filter_faces(|_, f| !matches!(f.surface, Surface::Plane(..)));
    let across = open.moved(&Rigid::turn([0.; 3], [0., 0., 1.], PI));
    Ok(sewn(&[open, across], tolerance(20.))?)
}
