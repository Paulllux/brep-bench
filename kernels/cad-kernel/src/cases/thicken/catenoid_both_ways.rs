//! The catenoid turned about z from the meridian ρ = 4 cosh u, z = 4u, −1 ≤ u ≤ 1, thickened by 1/2
//! to each side along its normals, its rims the straight normal segments' cones.
use cad_kernel::build::grid_sheet;
use cad_kernel::nurbs::{interpolate, Net};
use cad_kernel::offset::{thickened, Join};
use cad_kernel::topo::Brep;
use std::f64::consts::FRAC_1_SQRT_2;

const SCALE: f64 = 4.;
/// How many spans the catenary, no spline itself, is interpolated over in degree 7.
const SPANS: usize = 8;
/// The unit circle as a rational quadratic of four quarters: its control polygon, the square round
/// it from +x, the square's corners weighted 1/√2.
const SQUARE: [[f64; 2]; 9] = [[1., 0.], [1., 1.], [0., 1.], [-1., 1.], [-1., 0.], [-1., -1.],
                               [0., -1.], [1., -1.], [1., 0.]];

pub fn build() -> Result<Brep, String> {
    let us: Vec<f64> = (0..=SPANS).map(|i| 2. * i as f64 / SPANS as f64 - 1.).collect();
    let points: Vec<[f64; 3]> = us.iter().map(|u| [SCALE * u.cosh(), 0., SCALE * u]).collect();
    let catenary = interpolate(&points, &us, 7).ok_or("the catenary not interpolated")?;
    // the meridian turned about z as one B-spline sheet, whose offsets the kernel reads (a
    // `revolve`d spline's it does not): each of its poles carried round the circle's
    let poles = SQUARE.iter()
        .map(|[x, y]| catenary.poles.iter().map(|p| [p[0] * x, p[0] * y, p[2]]).collect()).collect();
    let weights = (0..SQUARE.len())
        .map(|i| vec![if i % 2 == 1 { FRAC_1_SQRT_2 } else { 1. }; catenary.poles.len()]).collect();
    let round = vec![0., 0., 0., 1., 1., 2., 2., 3., 3., 4., 4., 4.];
    let net = Net::of(2, 7, round, catenary.knots.clone(), poles, Some(weights));
    let names = ["catenoid", "catenoid"].map(String::from);
    let sheet = grid_sheet(&net, &[0., 2., 4.], &[-1., 1.], &names, [true, false])?;
    Ok(thickened(&sheet, [-0.5, 0.5], Join::Round)?)
}
