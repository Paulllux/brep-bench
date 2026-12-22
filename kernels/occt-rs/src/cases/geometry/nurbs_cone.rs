use crate::helpers::circle_face;
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BSplineSurface, HSurface, Surface};
use occt_gp::{gp, Pnt};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Shape, ShapeEnum, Shell};
use std::f64::consts::FRAC_1_SQRT_2;
use std::sync::Arc;

const R: f64 = 5.0;
const HEIGHT: f64 = 10.0;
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

pub fn build() -> Result<Shape, Refusal> {
    let mut poles = Vec::with_capacity(CIRCLE.len() * 2);
    let mut weights = Vec::with_capacity(CIRCLE.len() * 2);
    for (&(cx, cy), &w) in CIRCLE.iter().zip(CIRCLE_W.iter()) {
        poles.push(Pnt::new(R * cx, R * cy, 0.0));
        poles.push(Pnt::new(0.0, 0.0, HEIGHT));
        weights.push(w);
        weights.push(w);
    }
    let surf: HSurface = Arc::new(Surface::BSpline(BSplineSurface::new_rational(
        &poles,
        &weights,
        2,
        &[0.0, 0.25, 0.5, 0.75, 1.0],
        &[0.0, 1.0],
        &[3, 2, 2, 2, 3],
        &[2, 2],
        2,
        1,
        false,
        false,
    )?));
    let side = MakeFace::surface(&surf, 1e-9)?.face_result()?.clone();
    let base = circle_face(gp::XOY, R)?;

    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    sewing.add(side.as_shape())?;
    sewing.add(base.as_shape())?;
    sewing.perform()?;
    let shells = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !shells.more() {
        return Err("Sewing made no shell of the side and its base".into());
    }
    let shell = Shell::from_shape_unchecked(shells.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}
