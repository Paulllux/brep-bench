use crate::helpers::*;
use crate::Refusal;
use occt_brepbuilder::{MakeEdge, MakeFace, MakeWire};
use occt_geom::{BezierCurve, Curve, Plane, Surface};
use occt_gp::{gp, Pnt, Vec3};
use occt_topo::Shape;
use std::sync::Arc;

pub fn build() -> Result<Shape, Refusal> {
    let y = -1.0;
    let poles = vec![
        Pnt::new(17.0, y, 10.0),
        Pnt::new(18.5, y, 10.0),
        Pnt::new(20.0, y, 10.0),
        Pnt::new(20.0, y, 8.5),
        Pnt::new(20.0, y, 7.0),
    ];
    let curve = Arc::new(Curve::Bezier(BezierCurve::new(poles)?));
    let mut edges = vec![MakeEdge::curve(&curve)?.edge()?.clone()];
    let corners = [
        Pnt::new(20.0, y, 7.0),
        Pnt::new(21.0, y, 7.0),
        Pnt::new(21.0, y, 11.0),
        Pnt::new(17.0, y, 11.0),
        Pnt::new(17.0, y, 10.0),
    ];
    for w in corners.windows(2) {
        edges.push(MakeEdge::from_points(&w[0], &w[1])?.edge()?.clone());
    }
    let wire = MakeWire::from_edges(&edges)?.wire()?.clone();
    let pl = Arc::new(Surface::Plane(Plane::from_pnt_dir(Pnt::new(17.0, y, 10.0), gp::DY)));
    let face = MakeFace::surface_wire(&pl, &wire, true)?.face_result()?.clone();
    let corner = extrude(face.as_shape(), Vec3::new(0.0, 12.0, 0.0))?;
    let block = box_from_origin(20.0, 10.0, 10.0)?;
    cut(&block, &corner)
}
