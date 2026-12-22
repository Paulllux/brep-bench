use crate::helpers::{box_corners, common};
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::Pnt;
use occt_topo::{Builder, Shape};
use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

const A: f64 = 6.0;
const B: f64 = 4.0;
const C: f64 = 3.0;

const H: f64 = FRAC_1_SQRT_2;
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
const CIRCLE_W: [f64; 9] = [1.0, H, 1.0, H, 1.0, H, 1.0, H, 1.0];
const MERIDIAN: [(f64, f64); 5] = [(0.0, -1.0), (1.0, -1.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
const MERIDIAN_W: [f64; 5] = [1.0, H, 1.0, H, 1.0];

fn ellipsoid() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(CIRCLE.len() * MERIDIAN.len());
    let mut weights = Vec::with_capacity(CIRCLE.len() * MERIDIAN.len());
    for (&(cx, cy), &wi) in CIRCLE.iter().zip(CIRCLE_W.iter()) {
        for (&(rho, z), &wj) in MERIDIAN.iter().zip(MERIDIAN_W.iter()) {
            poles.push(Pnt::new(A * rho * cx, B * rho * cy, C * z));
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
    let b = Builder;
    let shell = b.make_shell();
    b.add(shell.as_shape(), face.as_shape())?;
    shell.set_closed(true);
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let solid = ellipsoid()?;
    let above = box_corners(Pnt::new(-10.0, -10.0, 0.0), Pnt::new(10.0, 10.0, 10.0))?;
    common(&solid, &above)
}
