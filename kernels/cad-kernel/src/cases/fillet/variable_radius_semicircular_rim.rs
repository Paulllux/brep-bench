//! The top rim of the half cylinder x ≥ 0. Its radius grows from 1 to 2 as the
//! polar angle advances from −π/2 to π/2. Pick the rim clear of the cylinder's seam.
use cad_kernel::boolean::{combined, Op};
use cad_kernel::build::{disc, kept, prism};
use cad_kernel::fillet::roll_varying;
use cad_kernel::geom::tolerance;
use cad_kernel::topo::Brep;
use std::f64::consts::PI;

pub fn build() -> Result<Brep, String> {
    let cylinder = prism(&disc([0.; 3], [0., 0., 1.], 5.), 0., 6.)?;
    let half = kept(&cylinder, [0.; 3], [1., 0., 0.], 0.)?;
    let radius = |[x, y, _]: [f64; 3]| 1.5 + y.atan2(x) / PI;
    let round = roll_varying(&half, [4., 3., 6.], &radius, tolerance(half.size()))?;
    Ok(combined(&half, &round.piece, Op::Cut, 0.)?)
}
