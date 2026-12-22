use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeSolid, MakeVertex, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_brepfill::api::ThruSections;
use occt_geom::{Circle, Curve};
use occt_gp::{Ax2, Pnt, D};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Face, Shape, ShapeEnum, Shell};
use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

const HALF: f64 = 60.0;
const RADIUS: f64 = 45.0;
const HEIGHT: f64 = 90.0;

fn cone_piece(apex: Pnt, start: f64) -> Result<Face, Refusal> {
    let ax = Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, HEIGHT), D::Z, D::X);
    let circ = Arc::new(Curve::Circle(Circle::new(ax, RADIUS)?));
    let arc = MakeEdge::curve_params(&circ, start, start + FRAC_PI_2)?
        .edge()?
        .clone();
    let wire = MakeWire::from_edges(&[arc])?.wire()?.clone();

    let mut loft = ThruSections::new(false, true, 1e-6);
    let v = MakeVertex::new(&apex);
    loft.add_vertex(&v)?;
    loft.add_wire(&wire);
    loft.build()?;
    if !loft.is_done() {
        return Err("ThruSections could not loft a corner to its quarter circle".into());
    }
    let ex = Explorer::find(loft.shape(), ShapeEnum::Face);
    if !ex.more() {
        return Err("ThruSections produced no face".into());
    }
    Ok(Face::from_shape_unchecked(ex.current().clone()))
}

pub fn build() -> Result<Shape, Refusal> {
    let h = HALF;
    let corners = [
        Pnt::new(h, -h, 0.0),
        Pnt::new(h, h, 0.0),
        Pnt::new(-h, h, 0.0),
        Pnt::new(-h, -h, 0.0),
    ];
    let mut faces = Vec::with_capacity(10);
    let bottom: Vec<Pnt> = corners.iter().copied().rev().collect();
    faces.push(polygon_face(&bottom)?);

    let top_ax = Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, HEIGHT), D::Z, D::X);
    faces.push(circle_face(top_ax, RADIUS)?);

    for k in 0..4 {
        let corner = corners[k];
        let start = -FRAC_PI_2 + (k as f64) * FRAC_PI_2;
        faces.push(cone_piece(corner, start)?);
        let near = Pnt::new(RADIUS * start.cos(), RADIUS * start.sin(), HEIGHT);
        faces.push(polygon_face(&[corners[(k + 3) % 4], corner, near])?);
    }

    let mut sewing = Sewing::new(1e-6, true, true, true, false);
    for face in &faces {
        sewing.add(face.as_shape())?;
    }
    sewing.perform()?;
    let shells = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !shells.more() {
        return Err("Sewing made no shell of the faces".into());
    }
    let shell = Shell::from_shape_unchecked(shells.current().clone());
    let make = MakeSolid::from_shells(&[shell])?;
    let mut solid = make.solid().clone();
    if orient_closed_solid(&mut solid).is_err() {
        let vp = occt_gprop::volume_properties(solid.as_shape(), false, false)?;
        if vp.mass() < 0.0 {
            solid = occt_topo::Solid::from_shape_unchecked(solid.as_shape().reversed());
        }
    }
    Ok(solid.into_shape())
}
