use crate::helpers::*;
use crate::Refusal;
use occt_gp::{Ax1, Dir, Pnt};
use occt_topo::Shape;
use std::f64::consts::PI;

const BORE: f64 = 6.0;
const HUB: f64 = 12.0;
const RIM: f64 = 28.0;
const HUB_HALF: f64 = 14.0;
const RIM_HALF: f64 = 9.0;
const GROOVE: [(f64, f64); 3] = [(22.0, 0.0), (29.0, -5.0), (29.0, 5.0)];

fn revolved(outline: &[(f64, f64)]) -> Result<Shape, Refusal> {
    let pts: Vec<Pnt> = outline.iter().map(|&(x, z)| Pnt::new(x, 0.0, z)).collect();
    let section = polygon_face(&pts)?;
    revolve(
        section.as_shape(),
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::DZ),
        2.0 * PI,
    )
}

pub fn build() -> Result<Shape, Refusal> {
    let body = revolved(&[
        (BORE, -HUB_HALF),
        (HUB, -HUB_HALF),
        (HUB, -RIM_HALF),
        (RIM, -RIM_HALF),
        (RIM, RIM_HALF),
        (HUB, RIM_HALF),
        (HUB, HUB_HALF),
        (BORE, HUB_HALF),
    ])?;
    let groove = revolved(&GROOVE)?;
    cut(&body, &groove)
}
