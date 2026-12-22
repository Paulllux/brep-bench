use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeFace, MakeSolid};
use occt_geom::{BSplineSurface, Surface};
use occt_gp::{gp, Ax2, Pnt};
use occt_sewing::Sewing;
use occt_topo::brep::tool as bt;
use occt_topo::{top_exp, Explorer, Face, Shape, ShapeEnum, Shell};
use std::sync::Arc;

const R: f64 = 5.0;
const H: f64 = 10.0;

fn side() -> Result<Face, Refusal> {
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let circle = [
        (1.0, 0.0, 1.0),
        (1.0, 1.0, w),
        (0.0, 1.0, 1.0),
        (-1.0, 1.0, w),
        (-1.0, 0.0, 1.0),
        (-1.0, -1.0, w),
        (0.0, -1.0, 1.0),
        (1.0, -1.0, w),
        (1.0, 0.0, 1.0),
    ];
    let mut poles = Vec::with_capacity(circle.len() * 2);
    let mut weights = Vec::with_capacity(circle.len() * 2);
    for &(cx, cy, wt) in &circle {
        for &z in &[0.0, H] {
            poles.push(Pnt::new(R * cx, R * cy, z));
            weights.push(wt);
        }
    }
    let uknots = [0.0, 0.25, 0.5, 0.75, 1.0];
    let vknots = [0.0, 1.0];
    let umults = [3, 2, 2, 2, 3];
    let vmults = [2, 2];
    let surf = Arc::new(Surface::BSpline(BSplineSurface::new_rational(
        &poles, &weights, 2, &uknots, &vknots, &umults, &vmults, 2, 1, false, false,
    )?));
    Ok(MakeFace::surface(&surf, 1e-9)?.face_result()?.clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    sewing.add(side()?.as_shape())?;
    sewing.add(circle_face(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, 0.0), gp::DZ), R)?.as_shape())?;
    sewing.add(circle_face(Ax2::from_pnt_dir(Pnt::new(0.0, 0.0, H), gp::DZ), R)?.as_shape())?;
    sewing.perform()?;
    let sewed = sewing.sewed_shape().clone();
    let shell = if sewed.shape_type() == ShapeEnum::Shell {
        Shell::from_shape_unchecked(sewed)
    } else {
        let ex = Explorer::find(&sewed, ShapeEnum::Shell);
        if !ex.more() {
            return Err("Sewing produced no shell".into());
        }
        Shell::from_shape_unchecked(ex.current().clone())
    };
    let ms = MakeSolid::from_shells(&[shell])?;
    let mut solid = ms.solid().clone();
    let _ = occt_brepbuilder2::brep_lib::orient_closed_solid(&mut solid);
    let shape = solid.into_shape();
    let top: Vec<_> = all_edges(&shape)
        .into_iter()
        .filter(|e| {
            let (v1, v2) = top_exp::vertices(e, false);
            !v1.is_null()
                && !v2.is_null()
                && (bt::pnt(&v1).z() - H).abs() < 1e-9
                && (bt::pnt(&v2).z() - H).abs() < 1e-9
        })
        .collect();
    fillet_edges(&shape, &top, 1.0)
}
