use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::MakeFace;
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::Pnt;
use occt_topo::{Builder, Shape};
use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

const R: f64 = 5.0;
const CIRCLE: [(f64, f64); 9] = [
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
    (1.0, 0.0),
];
const CIRCLE_W: [f64; 9] = [
    1.0,
    FRAC_1_SQRT_2,
    1.0,
    FRAC_1_SQRT_2,
    1.0,
    FRAC_1_SQRT_2,
    1.0,
    FRAC_1_SQRT_2,
    1.0,
];
const MERIDIAN: [(f64, f64); 5] = [(0.0, -R), (R, -R), (R, 0.0), (R, R), (0.0, R)];
const MERIDIAN_W: [f64; 5] = [1.0, FRAC_1_SQRT_2, 1.0, FRAC_1_SQRT_2, 1.0];

fn nurbs_sphere() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(CIRCLE.len() * MERIDIAN.len());
    let mut weights = Vec::with_capacity(CIRCLE.len() * MERIDIAN.len());
    for (&(cx, cy), &wi) in CIRCLE.iter().zip(CIRCLE_W.iter()) {
        for (&(rho, z), &wj) in MERIDIAN.iter().zip(MERIDIAN_W.iter()) {
            poles.push(Pnt::new(rho * cx, rho * cy, z));
            weights.push(wi * wj);
        }
    }
    let surf: HSurface = Arc::new(Surface::BSpline(BSplineSurface::new_rational(
        &poles,
        &weights,
        MERIDIAN.len(),
        &[0.0, 0.25, 0.5, 0.75, 1.0],
        &[0.0, 0.5, 1.0],
        &[3, 2, 2, 2, 3],
        &[3, 2, 3],
        2,
        2,
        false,
        false,
    )?));
    let face = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let shell = Builder.make_shell();
    Builder.add(shell.as_shape(), face.as_shape())?;
    shell.set_closed(true);
    let mut solid = Builder.make_solid();
    Builder.add(solid.as_shape(), shell.as_shape())?;
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let b1 = translate(&nurbs_sphere()?, -3.0, 0.0, 0.0)?;
    let b2 = translate(&nurbs_sphere()?, 3.0, 0.0, 0.0)?;
    common(&b1, &b2)
}
