use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_geom::{BSplineSurface, CylindricalSurface, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Pnt, D};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, Shell};
use std::f64::consts::{FRAC_1_SQRT_2, TAU};
use std::sync::Arc;

const DRUM_RADIUS: f64 = 5.0;
const DRUM_HEIGHT: f64 = 10.0;
const BORE: f64 = 5.0;
const OUTER: f64 = 7.0;
const LOW: f64 = 2.0;
const HIGH: f64 = 8.0;
const CIRCLE: [(f64, f64); 9] = [
    (0.0, 5.0),
    (-5.0, 5.0),
    (-5.0, 0.0),
    (-5.0, -5.0),
    (0.0, -5.0),
    (5.0, -5.0),
    (5.0, 0.0),
    (5.0, 5.0),
    (0.0, 5.0),
];
const WEIGHTS: [f64; 9] = [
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

fn bore() -> Result<Face, Refusal> {
    let mut poles = Vec::with_capacity(CIRCLE.len() * 2);
    let mut weights = Vec::with_capacity(CIRCLE.len() * 2);
    for (&(x, y), &w) in CIRCLE.iter().zip(WEIGHTS.iter()) {
        for &z in &[LOW, HIGH] {
            poles.push(Pnt::new(x, y, z));
            weights.push(w);
        }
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
    Ok(MakeFace::surface(&surf, 1e-9)?.face_result()?.clone())
}

fn sleeve() -> Result<Shape, Refusal> {
    let outer_cyl: HSurface = Arc::new(Surface::Cylinder(CylindricalSurface::new(
        Ax3::from_ax2(&gp::XOY),
        OUTER,
    )?));
    let outer = MakeFace::surface_bounds(&outer_cyl, 0.0, TAU, LOW, HIGH, 1e-9)?
        .face_result()?
        .clone();

    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    sewing.add(bore()?.as_shape())?;
    sewing.add(outer.as_shape())?;
    for &z in &[LOW, HIGH] {
        let ax = Ax2::from_pnt_d(Pnt::new(0.0, 0.0, z), D::Z);
        let pl: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&ax))));
        let mut annulus = MakeFace::surface_wire(&pl, &circle_wire(ax, OUTER)?, true)?;
        annulus.add(&circle_wire(ax, BORE)?.reversed())?;
        sewing.add(annulus.face_result()?.as_shape())?;
    }
    sewing.perform()?;

    let ex = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !ex.more() {
        return Err("Sewing made no shell of the sleeve's faces".into());
    }
    let shell = Shell::from_shape_unchecked(ex.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}

pub fn build() -> Result<Shape, Refusal> {
    let drum = cylinder_z(DRUM_RADIUS, DRUM_HEIGHT)?;
    let slv = sleeve()?;
    fuse(&drum, &slv)
}
