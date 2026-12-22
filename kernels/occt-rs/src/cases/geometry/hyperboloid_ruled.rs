use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeSolid, MakeWire};
use occt_brepbuilder2::brep_lib::orient_closed_solid;
use occt_brepfill::brep_fill;
use occt_geom::{Circle, Curve, HCurve, HSurface, Plane, Surface};
use occt_gp::{gp, Ax2, Ax3, Dir, Pnt};
use occt_sewing::Sewing;
use occt_topo::top_exp::Explorer;
use occt_topo::{Edge, Shape, ShapeEnum, Shell};
use std::sync::Arc;

const RADIUS: f64 = 5.0;
const H: f64 = 5.0;
const TWIST_DEG: f64 = 90.0;

fn rim(z: f64, start_deg: f64) -> Result<(Edge, Ax2), Refusal> {
    let a = start_deg.to_radians();
    let frame = Ax2::new(Pnt::new(0.0, 0.0, z), gp::DZ, Dir::new(a.cos(), a.sin(), 0.0)?)?;
    let circ: HCurve = Arc::new(Curve::Circle(Circle::new(frame, RADIUS)?));
    let edge = MakeEdge::curve(&circ)?.edge()?.clone();
    Ok((edge, frame))
}

pub fn build() -> Result<Shape, Refusal> {
    let (lower, lower_frame) = rim(-H, 0.0)?;
    let (upper, upper_frame) = rim(H, TWIST_DEG)?;
    let side = brep_fill::face(&lower, &upper)?;
    let lower_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&lower_frame))));
    let upper_plane: HSurface = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(&upper_frame))));
    let lower_end = MakeFace::surface_wire(
        &lower_plane,
        MakeWire::from_edges(&[lower])?.wire()?,
        true,
    )?
    .face_result()?
    .clone();
    let upper_end = MakeFace::surface_wire(
        &upper_plane,
        MakeWire::from_edges(&[upper])?.wire()?,
        true,
    )?
    .face_result()?
    .clone();

    let mut sewing = Sewing::new(1e-7, true, true, true, false);
    sewing.add(side.as_shape())?;
    sewing.add(lower_end.as_shape())?;
    sewing.add(upper_end.as_shape())?;
    sewing.perform()?;
    let shells = Explorer::find(sewing.sewed_shape(), ShapeEnum::Shell);
    if !shells.more() {
        return Err("Sewing made no shell of the ruled side and its ends".into());
    }
    let shell = Shell::from_shape_unchecked(shells.current().clone());
    let mut solid = MakeSolid::from_shells(&[shell])?.solid().clone();
    orient_closed_solid(&mut solid)?;
    Ok(solid.into_shape())
}
