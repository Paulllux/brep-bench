use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{Circle, Curve, Plane, Surface};
use occt_gp::{Ax1, Ax2, Ax3, Dir, Pnt, D};
use occt_topo::{Edge, Shape};
use std::f64::consts::PI;
use std::sync::Arc;

fn seg(r0: f64, z0: f64, r1: f64, z1: f64) -> Result<Edge, Refusal> {
    Ok(MakeEdge::from_points(&Pnt::new(r0, 0.0, z0), &Pnt::new(r1, 0.0, z1))?
        .edge()?
        .clone())
}

fn arc(cr: f64, cz: f64, radius: f64, a0_deg: f64, a1_deg: f64) -> Result<Edge, Refusal> {
    let ax = Ax2::from_pnt_d_d(Pnt::new(cr, 0.0, cz), D::NY, D::X);
    let c = Arc::new(Curve::Circle(Circle::new(ax, radius)?));
    Ok(MakeEdge::curve_params(&c, a0_deg.to_radians(), a1_deg.to_radians())?
        .edge()?
        .clone())
}

pub fn build() -> Result<Shape, Refusal> {
    let edges = [
        seg(0.0, -3.0, 10.0, -3.0)?,
        arc(10.0, 0.0, 3.0, 270.0, 360.0)?,
        seg(13.0, 0.0, 13.0, 8.0)?,
        arc(10.0, 8.0, 3.0, 0.0, 90.0)?,
        seg(10.0, 11.0, 5.0, 11.0)?,
        arc(5.0, 8.0, 3.0, 90.0, 180.0)?,
        seg(2.0, 8.0, 2.0, 5.0)?,
        seg(2.0, 5.0, 0.0, 5.0)?,
        seg(0.0, 5.0, 0.0, -3.0)?,
    ];
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::new(Ax3::from_ax2(
        &Ax2::from_pnt_d_d(Pnt::new(0.0, 0.0, 0.0), D::NY, D::X),
    ))));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let mut solid = revolve(
        face.as_shape(),
        Ax1::new(Pnt::new(0.0, 0.0, 0.0), Dir::from_d(D::Z)),
        2.0 * PI,
    )?;
    if occt_gprop::volume_properties(&solid, false, false)?.mass() < 0.0 {
        solid = solid.reversed();
    }
    Ok(solid)
}
